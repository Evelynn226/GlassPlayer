use anyhow::{Context, Result, bail, ensure};
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Playlist {
    pub entries: Vec<String>,
    pub last_played: Option<String>,
    pub resume: Option<f64>,
    pub skipped: usize,
}

#[derive(Default)]
struct RawPlaylist {
    entries: Vec<String>,
    last_played: Option<String>,
    resume: Option<f64>,
    skipped: usize,
}

fn utf16(bytes: &[u8], little_endian: bool) -> Result<String> {
    ensure!(bytes.len() % 2 == 0, "UTF-16 播放列表长度不是偶数");
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            if little_endian {
                u16::from_le_bytes([pair[0], pair[1]])
            } else {
                u16::from_be_bytes([pair[0], pair[1]])
            }
        })
        .collect();
    String::from_utf16(&units).context("UTF-16 播放列表包含无效字符")
}

#[cfg(windows)]
fn ansi(bytes: &[u8]) -> Result<String> {
    use windows_sys::Win32::Globalization::{CP_ACP, MultiByteToWideChar};
    let len = i32::try_from(bytes.len()).context("播放列表文件过大")?;
    let needed =
        unsafe { MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), len, std::ptr::null_mut(), 0) };
    ensure!(needed > 0, "无法识别播放列表的文本编码");
    let mut wide = vec![0u16; needed as usize];
    let written =
        unsafe { MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), len, wide.as_mut_ptr(), needed) };
    ensure!(written > 0, "无法识别播放列表的文本编码");
    Ok(String::from_utf16_lossy(&wide[..written as usize]))
}

#[cfg(not(windows))]
fn ansi(_: &[u8]) -> Result<String> {
    anyhow::bail!("无法识别播放列表的文本编码")
}

fn decode(bytes: &[u8]) -> Result<String> {
    if bytes.is_empty() {
        anyhow::bail!("播放列表为空");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
        return utf16(rest, true);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xfe, 0xff]) {
        return utf16(rest, false);
    }
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => Ok(text.to_owned()),
        Err(_) => ansi(bytes),
    }
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            )
        {
            out.push((hi * 16 + lo) as u8);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_owned())
}

fn is_drive_path(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

fn file_uri(raw: &str) -> Option<String> {
    if !raw
        .get(..5)
        .is_some_and(|s| s.eq_ignore_ascii_case("file:"))
    {
        return None;
    }
    let rest = &raw[5..];
    let rest = rest.strip_prefix("//").unwrap_or(rest);
    let rest = if rest
        .get(..9)
        .is_some_and(|s| s.eq_ignore_ascii_case("localhost"))
    {
        &rest[9..]
    } else {
        rest
    };
    let decoded = percent_decode(rest);
    let slashes = decoded.replace('/', "\\");
    let path = if slashes.starts_with("\\\\") {
        slashes
    } else if let Some(rest) = slashes.strip_prefix('\\') {
        if is_drive_path(rest) {
            rest.to_owned()
        } else {
            slashes
        }
    } else if is_drive_path(&slashes) {
        slashes
    } else {
        format!("\\\\{}", slashes.trim_start_matches('\\'))
    };
    Some(path)
}

fn resolve(raw: &str, base: &Path, uri: bool) -> Option<PathBuf> {
    let raw = raw.trim().trim_matches('"').trim();
    if raw.is_empty() {
        return None;
    }
    let decoded = file_uri(raw).or_else(|| uri.then(|| percent_decode(raw)));
    let text = decoded.as_deref().unwrap_or(raw);
    let path = Path::new(text);
    let candidate = if path.is_absolute() {
        path.to_owned()
    } else {
        base.join(path)
    };
    let candidate = std::path::absolute(candidate).ok()?;
    fs::metadata(&candidate)
        .ok()
        .filter(|meta| meta.is_file())
        .map(|_| candidate)
}

fn finish(raw: RawPlaylist, base: &Path, uri: bool) -> Playlist {
    let mut playlist = Playlist {
        skipped: raw.skipped,
        ..Default::default()
    };
    let mut seen = HashSet::new();
    for item in raw.entries {
        let Some(path) = resolve(&item, base, uri) else {
            playlist.skipped += 1;
            continue;
        };
        let Some(path) = path.into_os_string().into_string().ok() else {
            playlist.skipped += 1;
            continue;
        };
        if seen.insert(crate::key(&path)) {
            playlist.entries.push(path);
        }
    }
    if let Some(playname) = raw.last_played
        && let Some(path) =
            resolve(&playname, base, false).and_then(|p| p.into_os_string().into_string().ok())
    {
        let played = crate::key(&path);
        playlist.last_played = playlist
            .entries
            .iter()
            .find(|entry| crate::key(entry) == played)
            .cloned();
    }
    if let Some(resume) = raw.resume.filter(|t| t.is_finite() && *t > 0.) {
        playlist.resume = Some(resume);
    }
    playlist
}

fn parse_dpl(text: &str, base: &Path) -> Result<Playlist> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    let first = lines.next().unwrap_or_default().trim();
    ensure!(
        first == "DAUMPLAYLIST",
        "不是 PotPlayer 播放列表（首行应为 DAUMPLAYLIST）"
    );
    let mut rows: BTreeMap<u32, Option<String>> = BTreeMap::new();
    let mut playname = None;
    let mut playtime_ms = None;
    let mut saveplaypos = false;
    let mut skipped = 0usize;
    for line in lines {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        if let Some((index, rest)) = line.split_once('*')
            && let Ok(index) = index.trim().parse::<u32>()
        {
            let Some((key, value)) = rest.split_once('*') else {
                skipped += 1;
                continue;
            };
            if key.trim() == "file" {
                rows.insert(index, Some(value.to_owned()));
            } else {
                rows.entry(index).or_insert(None);
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            skipped += 1;
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "playname" => playname = (!value.is_empty()).then(|| value.to_owned()),
            "playtime" => playtime_ms = value.parse::<f64>().ok(),
            "saveplaypos" => {
                saveplaypos = matches!(value.to_ascii_lowercase().as_str(), "1" | "true")
            }
            _ => {}
        }
    }
    let mut entries = Vec::new();
    for file in rows.into_values() {
        match file {
            Some(file) if !file.trim().is_empty() => entries.push(file),
            _ => skipped += 1,
        }
    }
    ensure!(!entries.is_empty(), "DPL 播放列表中没有可读取的条目");
    let raw = RawPlaylist {
        entries,
        last_played: playname,
        resume: saveplaypos
            .then_some(playtime_ms)
            .flatten()
            .filter(|ms| ms.is_finite() && *ms > 0.)
            .map(|ms| ms / 1000.),
        skipped,
    };
    Ok(finish(raw, base, false))
}

fn parse_m3u(text: &str, base: &Path) -> Result<Playlist> {
    let mut raw = RawPlaylist::default();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        raw.entries.push(line.to_owned());
    }
    ensure!(!raw.entries.is_empty(), "M3U 播放列表中没有可读取的条目");
    Ok(finish(raw, base, false))
}

fn parse_pls(text: &str, base: &Path) -> Result<Playlist> {
    let mut files: BTreeMap<u32, String> = BTreeMap::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with('[')
            || line.starts_with(';')
            || line.starts_with('#')
        {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("file"))
            && let Some(index) = key.get(4..).and_then(|s| s.parse::<u32>().ok())
        {
            let value = value.trim().trim_matches('"').trim();
            if !value.is_empty() {
                files.insert(index, value.to_owned());
            }
        }
    }
    ensure!(!files.is_empty(), "PLS 播放列表中没有可读取的条目");
    let raw = RawPlaylist {
        entries: files.into_values().collect(),
        ..Default::default()
    };
    Ok(finish(raw, base, false))
}

#[derive(Debug, Default)]
struct XmlNode {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<XmlNode>,
    text: String,
}

impl XmlNode {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    fn visit<'a>(&'a self, out: &mut Vec<&'a XmlNode>) {
        out.push(self);
        for child in &self.children {
            child.visit(out);
        }
    }
}

fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let Some(j) = after.find(';') else {
            out.push_str(&rest[i..]);
            return out;
        };
        let entity = &after[..j];
        let replacement = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => {
                entity[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(ch) = replacement {
            out.push(ch);
            rest = &after[j + 1..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

fn local_name(name: &str) -> String {
    name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase()
}

fn find_tag_end(s: &str) -> Option<usize> {
    let mut quote = None;
    for (i, ch) in s.char_indices() {
        match ch {
            '"' | '\'' if quote == Some(ch) => quote = None,
            '"' | '\'' if quote.is_none() => quote = Some(ch),
            '>' if quote.is_none() => return Some(i),
            _ => {}
        }
    }
    None
}

type XmlAttrs = Vec<(String, String)>;
type ParsedTag = (String, XmlAttrs, bool);

fn parse_tag(inner: &str) -> Result<ParsedTag> {
    let mut s = inner.trim();
    let mut self_closing = false;
    if let Some(stripped) = s.strip_suffix('/') {
        self_closing = true;
        s = stripped.trim_end();
    }
    let name_end = s.find(char::is_whitespace).unwrap_or(s.len());
    let raw_name = &s[..name_end];
    ensure!(!raw_name.is_empty(), "XML 标签缺少名称");
    let name = local_name(raw_name);
    let mut attrs = Vec::new();
    let mut rest = &s[name_end..];
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        let Some(eq) = rest.find('=') else {
            bail!("XML 属性格式无效: {rest}");
        };
        let attr_name = rest[..eq].trim();
        ensure!(!attr_name.is_empty(), "XML 属性缺少名称");
        rest = rest[eq + 1..].trim_start();
        let Some(first) = rest.chars().next() else {
            bail!("XML 属性缺少值");
        };
        let (value, consumed) = if first == '"' || first == '\'' {
            let after = &rest[first.len_utf8()..];
            let Some(end) = after.find(first) else {
                bail!("XML 属性值未闭合");
            };
            (&after[..end], first.len_utf8() + end + first.len_utf8())
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            (&rest[..end], end)
        };
        attrs.push((local_name(attr_name), decode_entities(value)));
        rest = &rest[consumed..];
    }
    Ok((name, attrs, self_closing))
}

fn attach_xml(stack: &mut [XmlNode], root: &mut Option<XmlNode>, node: XmlNode) -> Result<()> {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else if root.is_none() {
        *root = Some(node);
    } else {
        bail!("XML 包含多个根节点");
    }
    Ok(())
}

fn parse_xml(text: &str) -> Result<XmlNode> {
    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;
    let mut pos = 0usize;
    while pos < text.len() {
        let Some(rel) = text[pos..].find('<') else {
            if let Some(top) = stack.last_mut() {
                top.text.push_str(&decode_entities(&text[pos..]));
            }
            break;
        };
        let start = pos + rel;
        if start > pos
            && let Some(top) = stack.last_mut()
        {
            top.text.push_str(&decode_entities(&text[pos..start]));
        }
        let rest = &text[start..];
        if rest.starts_with("<!--") {
            let Some(end) = rest.find("-->") else {
                bail!("XML 注释未闭合");
            };
            pos = start + end + 3;
            continue;
        }
        if rest.starts_with("<![CDATA[") {
            let Some(end) = rest.find("]]>") else {
                bail!("XML CDATA 未闭合");
            };
            if let Some(top) = stack.last_mut() {
                top.text.push_str(&rest[9..end]);
            }
            pos = start + end + 3;
            continue;
        }
        if rest.starts_with("<?") {
            let Some(end) = rest.find("?>") else {
                bail!("XML 处理指令未闭合");
            };
            pos = start + end + 2;
            continue;
        }
        if rest.starts_with("<!") {
            let Some(end) = rest.find('>') else {
                bail!("XML 声明未闭合");
            };
            pos = start + end + 1;
            continue;
        }
        let Some(end) = find_tag_end(rest) else {
            bail!("XML 标签未闭合");
        };
        let inner = &rest[1..end];
        pos = start + end + 1;
        if let Some(close) = inner.strip_prefix('/') {
            let name = local_name(close.trim());
            ensure!(!name.is_empty(), "XML 结束标签缺少名称");
            let Some(node) = stack.pop() else {
                bail!("XML 结束标签多余: {name}");
            };
            ensure!(node.name == name, "XML 标签不匹配: {} 与 {name}", node.name);
            attach_xml(&mut stack, &mut root, node)?;
            continue;
        }
        let (name, attrs, self_closing) = parse_tag(inner)?;
        let node = XmlNode {
            name,
            attrs,
            children: Vec::new(),
            text: String::new(),
        };
        if self_closing {
            attach_xml(&mut stack, &mut root, node)?;
        } else {
            stack.push(node);
        }
    }
    ensure!(stack.is_empty(), "XML 标签未闭合");
    root.context("XML 缺少根节点")
}

fn xml_root(text: &str, expected: &str, label: &str) -> Result<XmlNode> {
    let root = parse_xml(text).with_context(|| format!("不是有效的 {label} 文件"))?;
    ensure!(
        root.name == expected,
        "不是有效的 {label} 文件（根元素为 {}）",
        root.name
    );
    Ok(root)
}

fn parse_xspf(text: &str, base: &Path) -> Result<Playlist> {
    let root = xml_root(text, "playlist", "XSPF 播放列表")?;
    let mut nodes = Vec::new();
    root.visit(&mut nodes);
    let mut raw = RawPlaylist::default();
    for node in nodes {
        if node.name != "track" {
            continue;
        }
        for child in &node.children {
            if child.name == "location" {
                let location = child.text.trim();
                if !location.is_empty() {
                    raw.entries.push(location.to_owned());
                }
            }
        }
    }
    ensure!(!raw.entries.is_empty(), "XSPF 播放列表中没有可读取的条目");
    Ok(finish(raw, base, true))
}

fn parse_wpl(text: &str, base: &Path) -> Result<Playlist> {
    let root = xml_root(text, "smil", "WPL 播放列表")?;
    let mut nodes = Vec::new();
    root.visit(&mut nodes);
    let mut raw = RawPlaylist::default();
    for node in nodes {
        if node.name == "media"
            && let Some(src) = node.attr("src")
        {
            let src = src.trim();
            if !src.is_empty() {
                raw.entries.push(src.to_owned());
            }
        }
    }
    ensure!(!raw.entries.is_empty(), "WPL 播放列表中没有可读取的条目");
    Ok(finish(raw, base, true))
}

fn parse_asx(text: &str, base: &Path) -> Result<Playlist> {
    let root = xml_root(text, "asx", "ASX 播放列表")?;
    let mut nodes = Vec::new();
    root.visit(&mut nodes);
    let mut raw = RawPlaylist::default();
    for node in nodes {
        if matches!(node.name.as_str(), "ref" | "entryref")
            && let Some(href) = node.attr("href")
        {
            let href = href.trim();
            if !href.is_empty() {
                raw.entries.push(href.to_owned());
            }
        }
    }
    ensure!(!raw.entries.is_empty(), "ASX 播放列表中没有可读取的条目");
    Ok(finish(raw, base, true))
}

pub fn load(path: &Path) -> Result<Playlist> {
    let bytes = fs::read(path).with_context(|| format!("无法读取 {}", path.display()))?;
    let text = decode(&bytes).with_context(|| format!("无法解析 {}", path.display()))?;
    let absolute = std::path::absolute(path)?;
    let base = absolute.parent().unwrap_or(Path::new(""));
    let ext = path
        .extension()
        .and_then(OsStr::to_str)
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let playlist = match ext.as_str() {
        "dpl" => parse_dpl(&text, base),
        "m3u" | "m3u8" => parse_m3u(&text, base),
        "pls" => parse_pls(&text, base),
        "xspf" => parse_xspf(&text, base),
        "wpl" => parse_wpl(&text, base),
        "asx" | "wax" | "wvx" => parse_asx(&text, base),
        _ => bail!("不支持的播放列表格式: .{ext}"),
    };
    playlist.with_context(|| format!("无法解析 {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(dir: &Path, name: &str, content: &[u8]) -> PathBuf {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, content).unwrap();
        path
    }

    fn file_url(path: &Path) -> String {
        let raw = path.to_string_lossy().replace('\\', "/");
        let encoded = raw
            .replace('%', "%25")
            .replace(' ', "%20")
            .replace('&', "%26");
        format!("file:///{encoded}")
    }

    #[test]
    fn parses_order_relative_paths_and_progress() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::create_dir_all(dir.join("sub")).unwrap();
        let first = fixture(dir, "第一集.MP4", b"a");
        let second = fixture(&dir.join("sub"), "第二集.mkv", b"b");
        let dpl = fixture(
            dir,
            "中文 列表.dpl",
            format!(
                "\u{feff}DAUMPLAYLIST\r\nplayname=sub\\第二集.mkv\r\nplaytime=83450\r\ntopindex=1\r\nsaveplaypos=1\r\n2*file*{}\r\n2*title*标题不影响路径\r\n1*file*第一集.MP4\r\n1*duration2*1000\r\n",
                second.display()
            )
            .as_bytes(),
        );
        let list = load(&dpl).unwrap();
        assert_eq!(list.entries.first().unwrap(), &first.to_string_lossy());
        assert_eq!(list.entries.get(1).unwrap(), &second.to_string_lossy());
        assert_eq!(
            list.last_played.as_deref(),
            Some(second.to_string_lossy().as_ref())
        );
        assert_eq!(list.resume, Some(83.45));
        assert_eq!(list.skipped, 0);
    }

    #[test]
    fn does_not_trust_progress_when_potplayer_disabled_it() {
        let tmp = tempfile::tempdir().unwrap();
        let video = fixture(tmp.path(), "a.mp4", b"x");
        let dpl = fixture(
            tmp.path(),
            "a.dpl",
            b"DAUMPLAYLIST\nplayname=a.mp4\nplaytime=60000\nsaveplaypos=0\n1*file*a.mp4\n",
        );
        let list = load(&dpl).unwrap();
        assert_eq!(list.entries, [video.to_string_lossy().to_string()]);
        assert_eq!(
            list.last_played.as_deref(),
            Some(video.to_string_lossy().as_ref())
        );
        assert_eq!(list.resume, None);
    }

    #[test]
    fn skips_missing_entries_and_deduplicates_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let video = fixture(tmp.path(), "a.mp4", b"x");
        let dpl = fixture(
            tmp.path(),
            "mixed.dpl",
            b"DAUMPLAYLIST\n10*file*a.mp4\n11*file*missing.mp4\n12*file*.\\a.mp4\n13*played*1\nnot a valid line\n",
        );
        let list = load(&dpl).unwrap();
        assert_eq!(list.entries, [video.to_string_lossy().to_string()]);
        assert_eq!(list.skipped, 3);
        assert_eq!(list.last_played, None);
    }

    #[test]
    fn decodes_utf8_utf16_and_system_ansi() {
        let tmp = tempfile::tempdir().unwrap();
        fixture(tmp.path(), "café 看片.mp4", b"x");
        let text = "DAUMPLAYLIST\r\n1*file*café 看片.mp4\r\n";
        let utf8 = fixture(tmp.path(), "utf8.dpl", text.as_bytes());
        assert_eq!(load(&utf8).unwrap().entries.len(), 1);

        let mut utf16: Vec<u8> = vec![0xff, 0xfe];
        for unit in text.encode_utf16() {
            utf16.extend(unit.to_le_bytes());
        }
        let wide = fixture(tmp.path(), "utf16.dpl", &utf16);
        assert_eq!(load(&wide).unwrap().entries.len(), 1);

        #[cfg(windows)]
        {
            use windows_sys::Win32::Globalization::{CP_ACP, WideCharToMultiByte};
            let wide_text: Vec<u16> = text.encode_utf16().collect();
            let needed = unsafe {
                WideCharToMultiByte(
                    CP_ACP,
                    0,
                    wide_text.as_ptr(),
                    wide_text.len() as i32,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                )
            };
            assert!(needed > 0);
            let mut bytes = vec![0u8; needed as usize];
            let written = unsafe {
                WideCharToMultiByte(
                    CP_ACP,
                    0,
                    wide_text.as_ptr(),
                    wide_text.len() as i32,
                    bytes.as_mut_ptr(),
                    needed,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                )
            };
            assert_eq!(written, needed);
            if ansi(&bytes).is_ok_and(|roundtrip| roundtrip == text) {
                let ansi_dpl = fixture(tmp.path(), "ansi.dpl", &bytes);
                assert_eq!(load(&ansi_dpl).unwrap().entries.len(), 1);
            }
        }
    }

    #[test]
    fn resolves_file_uris_and_percent_encoding() {
        assert_eq!(
            file_uri("file:///C:/dir/a%20b.mp4"),
            Some(r"C:\dir\a b.mp4".into())
        );
        assert_eq!(
            file_uri("file://localhost/C:/dir/a.mp4"),
            Some(r"C:\dir\a.mp4".into())
        );
        assert_eq!(
            file_uri("file://server/share/a.mp4"),
            Some(r"\\server\share\a.mp4".into())
        );
        assert_eq!(percent_decode("%E7%9C%8B%E7%89%87.mp4"), "看片.mp4");
    }

    #[test]
    fn parses_m3u_and_m3u8_in_order() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let first = fixture(dir, "第一集.mp4", b"a");
        let second = fixture(&dir.join("sub"), "第二集.mkv", b"b");
        let spaced = fixture(dir, "a b.mp4", b"c");
        let m3u = fixture(
            dir,
            "list.m3u",
            format!(
                "#EXTM3U\n#EXTINF:10,第一集\n第一集.mp4\n#EXTVLCOPT:http-user-agent=test\nsub\\第二集.mkv\n{}\nmissing.mp4\n",
                file_url(&spaced)
            )
            .as_bytes(),
        );
        let list = load(&m3u).unwrap();
        assert_eq!(
            list.entries,
            [
                first.to_string_lossy().to_string(),
                second.to_string_lossy().to_string(),
                spaced.to_string_lossy().to_string()
            ]
        );
        assert_eq!(list.skipped, 1);
        assert_eq!(list.last_played, None);
        assert_eq!(list.resume, None);

        let m3u8 = fixture(
            dir,
            "list.m3u8",
            format!(
                "\u{feff}{}",
                String::from_utf8_lossy(&fs::read(&m3u).unwrap())
            )
            .as_bytes(),
        );
        assert_eq!(load(&m3u8).unwrap().entries, list.entries);
    }

    #[test]
    fn parses_pls_in_numeric_order() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let one = fixture(dir, "1.mp4", b"a");
        let two = fixture(dir, "2.mp4", b"b");
        let ten = fixture(dir, "10.mp4", b"c");
        let pls = fixture(
            dir,
            "list.pls",
            b"[playlist]\nFile10=10.mp4\nTitle10=\xe5\x8d\x81\nFile2=2.mp4\nLength2=60\nFile1=1.mp4\nFile4=missing.mp4\nNumberOfEntries=4\nVersion=2\n",
        );
        let list = load(&pls).unwrap();
        assert_eq!(
            list.entries,
            [
                one.to_string_lossy().to_string(),
                two.to_string_lossy().to_string(),
                ten.to_string_lossy().to_string()
            ]
        );
        assert_eq!(list.skipped, 1);
    }

    #[test]
    fn parses_xspf_locations_with_entities_and_cdata() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let amp = fixture(dir, "a&b.mp4", b"a");
        let spaced = fixture(dir, "c d.mp4", b"b");
        let relative = fixture(dir, "relative.mp4", b"c");
        let xspf = fixture(
            dir,
            "list.xspf",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<playlist version=\"1\" xmlns=\"http://xspf.org/ns/0/\"><title>Test</title><trackList><track><location>{}</location><title>x</title></track><track><location><![CDATA[relative.mp4]]></location></track><track><location>{}</location></track><track><location>missing.mp4</location></track></trackList></playlist>",
                file_url(&amp),
                file_url(&spaced)
            )
            .as_bytes(),
        );
        let list = load(&xspf).unwrap();
        assert_eq!(
            list.entries,
            [
                amp.to_string_lossy().to_string(),
                relative.to_string_lossy().to_string(),
                spaced.to_string_lossy().to_string()
            ]
        );
        assert_eq!(list.skipped, 1);
    }

    #[test]
    fn parses_wpl_and_asx_entries() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let w1 = fixture(dir, "w1.mp4", b"a");
        let w2 = fixture(dir, "w2.mp4", b"b");
        let a1 = fixture(dir, "a1.mp4", b"c");
        let wpl = fixture(
            dir,
            "list.wpl",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?><smil><head><title>Test</title></head><body><seq><media src=\"w1.mp4\"/><media src=\"{}\"/><media src=\"missing.mp4\"/></seq></body></smil>",
                file_url(&w2)
            )
            .as_bytes(),
        );
        let list = load(&wpl).unwrap();
        assert_eq!(
            list.entries,
            [
                w1.to_string_lossy().to_string(),
                w2.to_string_lossy().to_string()
            ]
        );
        assert_eq!(list.skipped, 1);

        let asx = fixture(
            dir,
            "list.asx",
            b"<ASX version=\"3.0\"><TITLE>Test</TITLE><ENTRY><REF HREF=\"a1.mp4\"/></ENTRY><ENTRY><REF HREF=\"missing.mp4\"/></ENTRY></ASX>",
        );
        let list = load(&asx).unwrap();
        assert_eq!(list.entries, [a1.to_string_lossy().to_string()]);
        assert_eq!(list.skipped, 1);
        let wvx = fixture(
            dir,
            "list.wvx",
            b"<ASX version=\"3.0\"><ENTRY><REF HREF=\"a1.mp4\"/></ENTRY></ASX>",
        );
        assert_eq!(
            load(&wvx).unwrap().entries,
            [a1.to_string_lossy().to_string()]
        );
    }

    #[test]
    fn rejects_invalid_and_empty_playlists() {
        let tmp = tempfile::tempdir().unwrap();
        for (name, text) in [
            ("m3u.dpl", "#EXTM3U\n1*file*a.mp4\n"),
            ("empty.dpl", "DAUMPLAYLIST\nplayname=a.mp4\n"),
            ("blank.dpl", ""),
            ("empty.m3u", "#EXTM3U\n#EXTINF:1,Test\n"),
            ("empty.pls", "[playlist]\nTitle1=Test\n"),
            ("bad.xspf", "<playlist><trackList></playlist>"),
            ("wrong.wpl", "<playlist/>"),
            ("empty.asx", "<ASX version=\"3.0\"></ASX>"),
        ] {
            let path = fixture(tmp.path(), name, text.as_bytes());
            let err = format!("{:#}", load(&path).unwrap_err());
            assert!(
                err.contains("DAUMPLAYLIST")
                    || err.contains("没有可读取")
                    || err.contains("为空")
                    || err.contains("不是有效的")
                    || err.contains("标签不匹配"),
                "unexpected error for {name}: {err}"
            );
        }
    }
}
