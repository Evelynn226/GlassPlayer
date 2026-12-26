param([string]$script='',[string]$video='',[int]$seconds=4,[string]$name='check',[string]$exe='target/release/GlassPlayer.exe')
$env:GLASSPLAYER_TEST=(New-Item -Force -Type Directory "runtime/$name").FullName
Set-Content "$env:GLASSPLAYER_TEST/test.js" -Value ($script+";setTimeout(()=>action('quit'),"+(1000*$seconds)+")")
$opt=@{FilePath=$exe;PassThru=$true}
if($video){$opt.ArgumentList='"'+(Resolve-Path $video).Path+'"'}
$proc=Start-Process @opt
if(!$proc.WaitForExit(10000+$seconds*1000)){Write-Error "timeout $($proc.Id)"}
if($proc.HasExited -and $proc.ExitCode -ne 0){throw "Playback process exited with $($proc.ExitCode)"}
Get-Content "$env:GLASSPLAYER_TEST/trace.jsonl" | Where-Object {$_ -notmatch '"event":"(init|size|tick)"'} | Select-Object -Last 8
Get-Content "$env:GLASSPLAYER_TEST/trace.jsonl" | Select-String '"event":"tick"' | Select-Object -Last 1

