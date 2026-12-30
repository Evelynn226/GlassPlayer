// Native fixed-function VFG graph. Implements the subset of VSScript 4 that
// mpv uses for frame delivery. No Python interpreter and no script execution.
#define NOMINMAX
#include <windows.h>
#include <cstdio>
#include <cmath>
#include <atomic>
#include <emmintrin.h>
#include <string>
#include <stdexcept>
#include <memory>
#include <array>
#include <cstdint>
#include <filesystem>
#include <algorithm>
#include <mutex>
#include <vector>
#define getVSScriptAPI unusedVSScriptAPI
#include "VSScript4.h"
#undef getVSScriptAPI
#include "kernel.inc"

namespace fs=std::filesystem;
using Ptr=void*;
static fs::path home(){
    wchar_t name[32768];
    auto n=GetModuleFileNameW(nullptr,name,32768);
    return fs::path(std::wstring(name,n)).parent_path();
}
static HMODULE load(const fs::path &path) {
    HMODULE mod=LoadLibraryExW(path.c_str(),nullptr,LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
    if(!mod)throw std::runtime_error("Missing "+path.filename().string()+" ("+std::to_string(GetLastError())+")");
    return mod;
}
template<class T> static T func(HMODULE lib,const char *name) {
    auto proc=GetProcAddress(lib,name);
    if(!proc)throw std::runtime_error(std::string("Unavailable API: ")+name);
    return reinterpret_cast<T>(proc);
}
static void check(int code,const char* label) {
    if(code)throw std::runtime_error(std::string(label)+" ("+std::to_string(code)+")");
}
#define CHECK(call) check((call),#call)
#define BIND(dll,fn,...) int (*fn)(__VA_ARGS__)=func<decltype(fn)>(dll,#fn)
struct Runtime {
    fs::path dir=home()/L"Components"/L"VFG-1.3.1";
    HMODULE driver=load([](){wchar_t sys[MAX_PATH];GetSystemDirectoryW(sys,MAX_PATH);return fs::path(sys)/"nvcuda.dll";}());
    HMODULE cu=load(dir/"cudart64_12.dll"),im=load(dir/"NVCVImage.dll"),fx=load(dir/"NVVideoEffects.dll");
    HMODULE model=load(dir/"nvVFXVideoFrameGeneration.dll");
    BIND(cu,cudaSetDevice,int);
    BIND(cu,cudaDeviceGetAttribute,int*,int,int);
    BIND(cu,cudaMalloc,Ptr*,size_t);
    BIND(cu,cudaFree,Ptr);
    BIND(cu,cudaMallocHost,Ptr*,size_t);
    BIND(cu,cudaFreeHost,Ptr);
    BIND(cu,cudaMemcpyAsync,Ptr,const void*,size_t,int,Ptr);
    BIND(cu,cudaStreamCreate,Ptr*);
    BIND(cu,cudaStreamDestroy,Ptr);
    BIND(cu,cudaStreamSynchronize,Ptr);
    BIND(cu,cudaMemcpy2DAsync,Ptr,size_t,const void*,size_t,size_t,size_t,int,Ptr);
    BIND(driver,cuModuleLoadData,Ptr*,const void*);
    BIND(driver,cuModuleGetFunction,Ptr*,Ptr,const char*);
    BIND(driver,cuModuleUnload,Ptr);
    BIND(driver,cuLaunchKernel,Ptr,unsigned,unsigned,unsigned,unsigned,unsigned,unsigned,unsigned,Ptr,Ptr*,Ptr*);
    BIND(im,NvCVImage_Init,Ptr,unsigned,unsigned,int,Ptr,int,int,unsigned,unsigned);
    BIND(fx,NvVFX_CreateEffect,const char*,Ptr*);
    BIND(fx,NvVFX_SetCudaStream,Ptr,const char*,Ptr);
    BIND(fx,NvVFX_SetImage,Ptr,const char*,Ptr);
    BIND(fx,NvVFX_SetU32,Ptr,const char*,unsigned);
    BIND(fx,NvVFX_Load,Ptr);
    BIND(fx,NvVFX_Run,Ptr,int);
    void (*destroy)(Ptr)=func<decltype(destroy)>(fx,"NvVFX_DestroyEffect");
};
static Runtime& runtime(){static Runtime rt;return rt;}

static const VSAPI *vs=nullptr;
// The VFG bridge already has a CPU copy of each source frame. Sample a
// low-resolution color field here rather than reading back a UHD swap chain.
static std::atomic<bool> requested{false};
static std::mutex gridLock;
using Grid=std::array<uint8_t,160*90*4>;
static Grid grid;
static bool fresh=false;
VS_EXTERNAL_API(int) glassVfgBackdrop(uint8_t *dst,size_t len) noexcept {
    std::lock_guard guard(gridLock);
    requested.store(dst!=nullptr);
    if(!dst){fresh=false;return 0;}
    if(!fresh || len!=grid.size())return 0;
    std::copy(grid.begin(),grid.end(),dst);
    fresh=false;
    return 1;
}
static void sample(const VSFrame *frame,const VSVideoInfo& vi){
    if(!requested.exchange(false))return;
    Grid pixels{};
    const auto &f=vi.format;
    const uint8_t *plane[3];
    ptrdiff_t stride[3];
    for(int c=0;c<3;c++){
        plane[c]=vs->getReadPtr(frame,c);
        stride[c]=vs->getStride(frame,c);
    }
    auto props=vs->getFramePropertiesRO(frame);
    int err=0;
    bool wide=vs->mapGetInt(props,"_ColorSpace",0,&err)==9;
    bool limited=vs->mapGetInt(props,"_ColorRange",0,&err)!=0||err;
    auto byte=[](float v){return uint8_t(std::clamp(v,0.f,255.f));};
    for(int j=0;j<90;j++)for(int i=0;i<160;i++){
        int x=(2*i+1)*vi.width/320,y=(2*j+1)*vi.height/180;
        auto read=[&](int c){
            auto row=plane[c]+stride[c]*(y>>(c?f.subSamplingH:0));
            int col=x>>(c?f.subSamplingW:0);
            return f.bitsPerSample==10?reinterpret_cast<const uint16_t*>(row)[col]*.25f:float(row[col]);
        };
        float l=read(0),u=read(1)-128,v=read(2)-128;
        if(limited){l=(l-16)*1.16438f;u*=1.1384f;v*=1.1384f;}
        auto p=pixels.data()+4*(160*j+i);
        p[0]=byte(l+v*(wide?1.4746f:1.5748f));
        p[1]=byte(l-u*(wide?.16455f:.18732f)-v*(wide?.57135f:.46812f));
        p[2]=byte(l+u*(wide?1.8814f:1.8556f));
    }
    std::lock_guard guard(gridLock);
    grid=pixels;
    fresh=true;
}
struct Params{Ptr plane,rgb;int w,h,sx,sy,ten,limited;float kr,kb;};
static_assert(sizeof(Params)==48);
struct Effect{
    Runtime &r=runtime();
    Ptr cuda=nullptr,mod=nullptr,kernel=nullptr,fx=nullptr;
    Params p{};
    Ptr rgb[3]={};
    Ptr staging[2]={};
    int boundMultiplier=0;
    std::mutex slots[2];
    size_t bytes=0;
    // NvCVImage_Init attaches to caller-owned CUDA memory. The SDK fills
    // opaque descriptors whose addresses remain stable until effect teardown.
    alignas(16) unsigned char descriptors[3][256]={};
    int multiplier=2;
    bool matches(const VSVideoInfo &vi,int m)const{
        const auto &f=vi.format;
        return m==multiplier && vi.width==p.w && vi.height==p.h &&
               f.colorFamily==cfYUV && f.sampleType==stInteger &&
               f.bitsPerSample==(p.ten?10:8) && f.subSamplingW==p.sx && f.subSamplingH==p.sy;
    }
    void init(const VSVideoInfo& vi,int m){
        multiplier=m;
        auto &f=vi.format;
        if(f.colorFamily!=cfYUV || f.sampleType!=stInteger ||
           (f.bitsPerSample!=8 && f.bitsPerSample!=10) || f.subSamplingW>2 || f.subSamplingH>2 ||
           vi.width<=0 || vi.height<=0 || vi.width>8192 || vi.height>8192)
            throw std::runtime_error("VFG requires 8/10-bit YUV input");
        p.w=vi.width;p.h=vi.height;p.sx=f.subSamplingW;p.sy=f.subSamplingH;p.ten=f.bitsPerSample==10;
        CHECK(r.cudaSetDevice(0));
        CHECK(r.cudaStreamCreate(&cuda));
        CHECK(r.cuModuleLoadData(&mod,ptx));
        CHECK(r.cuModuleGetFunction(&kernel,mod,"convert"));
        CHECK(r.NvVFX_CreateEffect("VideoFrameGeneration",&fx));
        CHECK(r.NvVFX_SetCudaStream(fx,"CudaStream",cuda));
        size_t pixels=size_t(p.w)*p.h;
        bytes=(pixels+2*(pixels>>(p.sx+p.sy)))*(1+p.ten);
        CHECK(r.cudaMalloc(&p.plane,bytes));
        // Two bounded, page-locked buffers let the next pair stage its input
        // while CUDA works on the current pair. Fall back to per-plane copies.
        if(std::max(p.w,p.h)>=3840 && bytes<=32*1024*1024){
            for(auto& buffer:staging){
                Ptr ptr=nullptr;
                if(!r.cudaMallocHost(&ptr,bytes))buffer=ptr;
            }
        }
        const char* names[]={"SrcImage0","SrcImage1","DstImage0"};
        for(int i=0;i<3;++i){
            CHECK(r.cudaMalloc(&rgb[i],pixels*4));
            // NVCV_RGB10A2/P32 or NVCV_RGBA/U8, interleaved, CUDA device.
            CHECK(r.NvCVImage_Init(descriptors[i],p.w,p.h,p.w*4,rgb[i],p.ten?13:6,p.ten?11:1,0,1));
            CHECK(r.NvVFX_SetImage(fx,names[i],descriptors[i]));
        }
        CHECK(r.NvVFX_SetU32(fx,"InputWidth",p.w));
        CHECK(r.NvVFX_SetU32(fx,"InputHeight",p.h));
        CHECK(r.NvVFX_SetU32(fx,"Mode",1));
        CHECK(r.NvVFX_SetU32(fx,"FrameMultiplier",multiplier));
        boundMultiplier=multiplier;
        CHECK(r.NvVFX_Load(fx));
    }
    ~Effect(){
        if(!cuda)return;
        r.cudaSetDevice(0);
        r.cudaStreamSynchronize(cuda);
        if(fx)r.destroy(fx);
        for(auto ptr:rgb)if(ptr)r.cudaFree(ptr);
        for(auto ptr:staging)if(ptr)r.cudaFreeHost(ptr);
        if(p.plane)r.cudaFree(p.plane);
        if(mod)r.cuModuleUnload(mod);
        r.cudaStreamDestroy(cuda);
    }
    void transfer(const VSFrame* input,VSFrame* output){
        auto dev=static_cast<unsigned char*>(p.plane);
        for(int i=0;i<3;i++){
            size_t width=(p.w>>(i?p.sx:0))*(1+p.ten), height=p.h>>(i?p.sy:0);
            if(input)
                CHECK(r.cudaMemcpy2DAsync(dev,width,vs->getReadPtr(input,i),vs->getStride(input,i),width,height,1,cuda));
            else
                CHECK(r.cudaMemcpy2DAsync(vs->getWritePtr(output,i),vs->getStride(output,i),dev,width,width,height,2,cuda));
            dev+=width*height;
        }
    }
    void stage(const VSFrame* input,VSFrame* output,Ptr pinned){
        auto host=static_cast<unsigned char*>(pinned);
        for(int i=0;i<3;i++){
            size_t width=(p.w>>(i?p.sx:0))*(1+p.ten), height=p.h>>(i?p.sy:0);
            size_t stride=vs->getStride(input?input:output,i);
            auto src=input?vs->getReadPtr(input,i):host;
            auto dst=input?host:vs->getWritePtr(output,i);
            if(stride==width)memcpy(dst,src,width*height);
            else for(size_t y=0;y<height;y++)memcpy(dst+y*(input?width:stride),src+y*(input?stride:width),width);
            host+=width*height;
        }
    }
    void launch(int i){
        p.rgb=rgb[i];
        int inverse=i==2;
        Ptr args[]={&p,&inverse};
        CHECK(r.cuLaunchKernel(kernel,(p.w+15)/16,(p.h+15)/16,1,16,16,1,0,cuda,args,nullptr));
    }
    void interpolate(const VSFrame *a,const VSFrame *b,VSFrame *out,int step,int count,int distance,Ptr pinned){
        CHECK(r.cudaSetDevice(0));
        auto props=vs->getFramePropertiesRO(a);
        int err=0;
        auto cs=vs->mapGetInt(props,"_ColorSpace",0,&err);
        p.limited=vs->mapGetInt(props,"_ColorRange",0,&err)!=0||err;
        p.kr=0.2126f;p.kb=0.0722f;
        if(cs==9){p.kr=.2627f;p.kb=.0593f;}
        if(cs==5||cs==6){p.kr=.299f;p.kb=.114f;}
        // Only the CUDA work is serialized. Never assume that asynchronous
        // requests reached the effect in presentation order.
        if(distance!=0){
            if(distance==1)CHECK(r.cudaMemcpy2DAsync(rgb[0],p.w*4,rgb[1],p.w*4,p.w*4,p.h,3,cuda));
            else {transfer(a,nullptr);launch(0);}
            if(pinned)CHECK(r.cudaMemcpyAsync(p.plane,pinned,bytes,1,cuda));
            else transfer(b,nullptr);
            launch(1);
        }
        if(count!=boundMultiplier){
            CHECK(r.NvVFX_SetU32(fx,"FrameMultiplier",count));
            boundMultiplier=count;
        }
        CHECK(r.NvVFX_SetU32(fx,"FrameIndex",step));
        CHECK(r.NvVFX_Run(fx,1));
        launch(2);
        if(pinned)CHECK(r.cudaMemcpyAsync(pinned,p.plane,bytes,2,cuda));
        else transfer(nullptr,out);
        CHECK(r.cudaStreamSynchronize(cuda));
    }
};
static void report(const char* message)noexcept{
    wchar_t dir[32768];
    auto n=GetEnvironmentVariableW(L"GLASSPLAYER_TEST",dir,32768);
    if(n && n<32768){
        try{
            FILE *f=nullptr;
            if(!_wfopen_s(&f,(fs::path(dir)/"native-vfg.log").c_str(),L"a")){
                fprintf(f,"%s\n",message);fclose(f);
            }
        }catch(...){}
    }
}
// mpv tears down the entire VS graph on every seek. Retain just one
// compatible CUDA effect, never the old frame graph or any mpv frame.
static std::atomic<Effect*> idle{nullptr};
VS_EXTERNAL_API(void) glassVfgRelease() noexcept {delete idle.exchange(nullptr);}
static std::atomic<int> active{0};
static std::atomic<bool> seeking{false};
VS_EXTERNAL_API(void) glassVfgSeeking(int flag) noexcept {seeking.store(flag!=0);}
VS_EXTERNAL_API(int) glassVfgActive() noexcept {return active.load();}
// Extra frames per 1000 source intervals. A change applies only to new
// pairs, never to frames already promised to the host.
static std::atomic<int> budget{7000};
VS_EXTERNAL_API(void) glassVfgBudget(int extra) noexcept {
    budget.store(std::clamp(extra,0,7000));
}
struct Plan { int index,step,count; };
struct VSScript {
    VSCore *core=nullptr;
    VSNode *src=nullptr,*out=nullptr;
    bool rife=false, mv=false, automatic=false;
    std::array<VSNode*,6> converted{};
    std::atomic<bool> generated{false};
    VSVideoInfo info{};
    std::unique_ptr<Effect> effect;
    std::string error;
    bool reported=false;
    std::atomic<bool> failed{false};
    std::mutex gpu;
    std::mutex lock;
    // mpv asks for a contiguous window of at most eight frames, but the
    // callbacks within it can run out of order. Plan in presentation order.
    std::array<Plan,32> plans{};
    int next=0, source=0, fraction=0;
    // Use a common time grid for both the requested rate and exact half-frames.
    int gridSize() const {return (!automatic || mv) ? multiplier : multiplier==4 ? 12 : multiplier==3 ? 6 : 2;}
    bool plan(int n,Plan& result){
        std::lock_guard guard(lock);
        if(n<0 || n<next-int(plans.size()) || n>=next+8)return false;
        while(next<=n){
            int count=1;
            if(!seeking.load()){
                int extra=std::min(budget.load(),(multiplier-1)*1000);

                fraction+=extra;
                count+=fraction/1000;
                fraction%=1000;
            }
            for(int step=0;step<count;++step){
                plans[next%plans.size()]={source,step,count};
                ++next;
            }
            ++source;
        }
        result=plans[n%plans.size()];
        return true;
    }
    int lastPair=-2;
    int multiplier=2, qualityCap=1280;
    // user-data carries numeric settings only. Nonpositive targets mean
    // refresh rate (0) or half refresh when >=100 Hz (-1).
    void configure(const VSMap* vars){
        int err=0,limit=-1,height=2160,target=2,hz=60;
        auto opts=vs->mapGetData(vars,"user_data",0,&err);
        int engine=0;
        if(!err&&opts)sscanf_s(opts,"%d_%d_%d_%d_%d_%d",&limit,&height,&target,&hz,&engine,&qualityCap);
        if(qualityCap!=960 && qualityCap!=1920)qualityCap=1280;
        rife=engine==1;
        mv=engine==2;
        automatic=target<=0;
        const int maxFactor=(rife||mv)?4:8;
        double fps=vs->mapGetFloat(vars,"container_fps",0,&err);
        auto refresh=vs->mapGetFloat(vars,"display_fps",0,&err);
        if(!(refresh>1))refresh=hz>1?hz:60;
        auto vi=vs->getVideoInfo(src);
        int low=std::min(vi->width,vi->height),high=std::max(vi->width,vi->height);
        if(height>0 && (low>height || high>(height==2160?4096:height*16/9)))multiplier=-2;
        else if((limit!=0||target<=0)&&!(fps>0))multiplier=-3;
        else if(limit!=0 && fps>(limit<0?refresh/2:limit)+0.06)multiplier=-1;
        else if(target>0) multiplier=std::clamp(target,2,maxFactor);
        else{
            auto cap=(target==-1 && refresh>=99.9)?refresh/2:refresh;
            multiplier=int(std::min(double(maxFactor),std::floor((cap+0.15)/fps)));
            if(multiplier<2)multiplier=-4;
        }
    }
};
struct Frame {
    const VSFrame* ptr;
    ~Frame(){if(ptr)vs->freeFrame(ptr);}
};
static const VSFrame* VS_CC getFrame(int n,int reason,void* data,void**,VSFrameContext* ctx,VSCore* core,const VSAPI*) {
    auto *s=static_cast<VSScript*>(data);
    if(reason!=arInitial && reason!=arAllFramesReady)return nullptr;
    Plan plan{};
    if(!s->plan(n,plan)){
        vs->setFilterError("VFG request outside the playback queue",ctx);
        return nullptr;
    }
    auto [index,step,count]=plan;
    if(reason==arInitial){
        vs->requestFrameFilter(index,s->src,ctx);
        if(step)vs->requestFrameFilter(index+1,s->src,ctx);
        return nullptr;
    }
    Frame a{vs->getFrameFilter(index,s->src,ctx)},b{step?vs->getFrameFilter(index+1,s->src,ctx):nullptr};
    if(!a.ptr || (step && !b.ptr))return nullptr;
    auto& vi=s->info;
    if(count==1){
        sample(a.ptr,vi);
        return vs->addFrameRef(a.ptr);
    }
    VSFrame *out=b.ptr ? vs->newVideoFrame(&vi.format,vi.width,vi.height,a.ptr,core):vs->copyFrame(a.ptr,core);
    try{
        if(!out)throw std::runtime_error("No memory for VFG frame");
        if(b.ptr){
            auto& effect=*s->effect;
            std::unique_lock slot(effect.slots[index%2]);
            auto buf=effect.staging[index%2];
            if(buf)effect.stage(b.ptr,nullptr,buf);
            std::unique_lock gpu(s->gpu);
            if(s->failed)throw std::runtime_error("VFG stopped");
            try {
                effect.interpolate(a.ptr,b.ptr,out,step,count,index-s->lastPair,buf);
            }catch(...){
                s->failed=true;
                effect.r.cudaStreamSynchronize(effect.cuda);
                throw;
            }
            s->lastPair=index;
            if(!s->reported){
                report(vi.format.bitsPerSample==10?"NvVFX_Run OK RGB10A2":"NvVFX_Run OK RGBA8");
                s->reported=true;active.store(s->multiplier);
            }
            gpu.unlock();
            if(buf)effect.stage(nullptr,out,buf);
        }else sample(a.ptr,vi);
        auto props=vs->getFramePropertiesRW(out);
        int err=0;
        auto den=vs->mapGetInt(props,"_DurationDen",0,&err);
        if(!err&&den>0)vs->mapSetInt(props,"_DurationDen",den*count,maReplace);
        return out;
    }catch(const std::exception& e){
        s->failed=true;
        if(out)vs->freeFrame(out);
        report(e.what());vs->setFilterError(e.what(),ctx);return nullptr;
    }
}

// Use the C API directly: no Python, script files or plugin directory search.
// The plugin adjusts durations on its RGB output. Only its pixel planes are
// used below; the original mpv frame supplies metadata and presentation time.
struct NodeDrop { void operator()(VSNode* n)const{vs->freeNode(n);} };
struct MapDrop { void operator()(VSMap* m)const{vs->freeMap(m);} };
using Node=std::unique_ptr<VSNode,NodeDrop>;
using Map=std::unique_ptr<VSMap,MapDrop>;
static Node invoke(VSCore *core,const char *ns,const char *name,VSNode *clip,
                   std::initializer_list<std::pair<const char*,int>> params,
                   const char* key=nullptr,const std::string &text={},
                   std::initializer_list<std::pair<const char*,VSNode*>> nodes={}){
    auto plugin=vs->getPluginByNamespace(ns,core);
    if(!plugin)throw std::runtime_error(std::string("Missing VS namespace: ")+ns);
    Map args(vs->createMap());
    if(clip)vs->mapSetNode(args.get(),strcmp(name,"Analyse")==0?"super":"clip",clip,maReplace);
    for(auto [k,v]:nodes)vs->mapSetNode(args.get(),k,v,maReplace);
    for(auto [k,v]:params)vs->mapSetInt(args.get(),k,v,maReplace);
    if(key)vs->mapSetData(args.get(),key,text.c_str(),int(text.size()),dtUtf8,maReplace);
    Map result(vs->invoke(plugin,name,args.get()));
    if(auto err=vs->mapGetError(result.get()))throw std::runtime_error(std::string(ns)+" / "+name+": "+err);
    if(!clip)return {};
    int err=0;
    Node output(vs->mapGetNode(result.get(),"clip",0,&err));
    if(err||!output)throw std::runtime_error(std::string("Missing output: ")+name);
    return output;
}
struct Color {
    int matrix, full;
    int slot() const {return (matrix==9?4:matrix==6?2:0)+full;}
};
static Color sourceColor(const VSFrame* frame){
    const auto props=vs->getFramePropertiesRO(frame);
    int err=0;
    auto matrix=vs->mapGetInt(props,"_Matrix",0,&err);
    if(err||matrix==2)matrix=vs->mapGetInt(props,"_ColorSpace",0,&err);
    if(err||matrix==2)matrix=vs->getFrameHeight(frame,0)<=576?6:1;
    // mpv uses the legacy _ColorRange (0=full), whereas R82 resize
    // and _Range use 0=limited, 1=full. Use the same values in both directions.
    auto range=vs->mapGetInt(props,"_ColorRange",0,&err);
    return {matrix==9?9:matrix==5||matrix==6?6:1,!err && range==0};
}
static const VSFrame* VS_CC rifeInput(int n,int reason,void* data,void**,
                                     VSFrameContext* ctx,VSCore* core,const VSAPI*){
    auto src=static_cast<VSScript*>(data)->src;
    if(reason==arInitial)vs->requestFrameFilter(n,src,ctx);
    if(reason!=arAllFramesReady)return nullptr;
    Frame f{vs->getFrameFilter(n,src,ctx)};
    if(!f.ptr)return nullptr;
    const auto color=sourceColor(f.ptr);
    auto tagged=vs->copyFrame(f.ptr,core);
    if(!tagged){vs->setFilterError("RIFE input allocation failed",ctx);return nullptr;}
    auto props=vs->getFramePropertiesRW(tagged);
    vs->mapSetInt(props,"_Matrix",color.matrix,maReplace);
    vs->mapSetInt(props,"_Range",color.full,maReplace);
    return tagged;
}
// An embedded caption can share a block with a moving background. Keep
// individual stable luma samples only when the same contrasting stroke
// exists at the same location and with the same polarity in both frames.
template<bool ten>
static inline __m128i stationaryEdges(__m128i u,__m128i v,__m128i diff,
                                     const uint8_t* p,const uint8_t* q,ptrdiff_t sa,ptrdiff_t sb){
    auto low=[](__m128i a,__m128i b){return ten?_mm_min_epi16(a,b):_mm_min_epu8(a,b);};
    auto high=[](__m128i a,__m128i b){return ten?_mm_max_epi16(a,b):_mm_max_epu8(a,b);};
    auto sub=[](__m128i a,__m128i b){return ten?_mm_subs_epu16(a,b):_mm_subs_epu8(a,b);};
    auto eq=[](__m128i a,__m128i b){return ten?_mm_cmpeq_epi16(a,b):_mm_cmpeq_epi8(a,b);};
    auto level=[](int a){return ten?_mm_set1_epi16(short(a*4)):_mm_set1_epi8(char(a));};
    auto stable=eq(sub(diff,level(4)),_mm_setzero_si128());
    if(!_mm_movemask_epi8(stable))return stable;
    auto centerLow=low(u,v),centerHigh=high(u,v);
    auto contrast=[&](ptrdiff_t i,ptrdiff_t j){
        auto a=_mm_loadu_si128((const __m128i*)(p+i));
        auto b=_mm_loadu_si128((const __m128i*)(q+j));
        return high(sub(centerLow,high(a,b)),sub(low(a,b),centerHigh));
    };
    constexpr int d=ten?4:2;
    auto edge=high(high(contrast(-d,-d),contrast(d,d)),
                   high(contrast(-2*sa,-2*sb),contrast(2*sa,2*sb)));
    return _mm_andnot_si128(eq(sub(edge,level(24)),_mm_setzero_si128()),stable);
}
// Keep static text, edges and letterboxing at source resolution. A low-res
// reconstruction alternating with the original would shimmer even at rest.
// Compare small groups, not isolated matching pixels in a moving object.
static void restoreStill(const VSFrame *a,const VSFrame *b,const VSFrame *ai,VSFrame *out,bool ten){
    const auto tolerance=ten?_mm_set1_epi16(8):_mm_set1_epi8(2);
    const auto zero=_mm_setzero_si128();
    for(int c=0;c<3;c++){
        int bytes=vs->getFrameWidth(out,c)*(ten?2:1);
        auto p=vs->getReadPtr(a,c),q=vs->getReadPtr(b,c),r=vs->getReadPtr(ai,c);
        auto dst=vs->getWritePtr(out,c);
        auto sa=vs->getStride(a,c),sb=vs->getStride(b,c),sr=vs->getStride(ai,c),sd=vs->getStride(out,c);
        const int height=vs->getFrameHeight(out,c);
        for(int y=0;y<height;y++,p+=sa,q+=sb,r+=sr,dst+=sd){
            const bool edges=c==0 && y>=2 && y+2<height;
            int x=0;
            for(;x+16<=bytes;x+=16){
                auto u=_mm_loadu_si128((const __m128i*)(p+x)),v=_mm_loadu_si128((const __m128i*)(q+x));
                auto g=_mm_loadu_si128((const __m128i*)(r+x));
                auto diff=ten?_mm_sub_epi16(_mm_max_epi16(u,v),_mm_min_epi16(u,v)):
                              _mm_sub_epi8(_mm_max_epu8(u,v),_mm_min_epu8(u,v));
                auto motion=ten?_mm_subs_epu16(diff,tolerance):_mm_subs_epu8(diff,tolerance);
                auto still=_mm_cmpeq_epi32(motion,zero);
                still=_mm_and_si128(still,_mm_shuffle_epi32(still,_MM_SHUFFLE(2,3,0,1)));
                if(edges && x>=4 && x+20<=bytes && _mm_movemask_epi8(still)!=0xffff){
                    auto ink=ten?stationaryEdges<true>(u,v,diff,p+x,q+x,sa,sb)
                                :stationaryEdges<false>(u,v,diff,p+x,q+x,sa,sb);
                    still=_mm_or_si128(still,ink);
                }
                _mm_storeu_si128((__m128i*)(dst+x),_mm_or_si128(_mm_and_si128(still,u),_mm_andnot_si128(still,g)));
            }
            if(x<bytes)memcpy(dst+x,(memcmp(p+x,q+x,bytes-x)?r:p)+x,bytes-x);
        }
    }
}
static const VSFrame* VS_CC interpolatedFrame(int n,int reason,void* data,void** stage,
                                     VSFrameContext* ctx,VSCore* core,const VSAPI*){
    auto s=static_cast<VSScript*>(data);
    if(reason!=arInitial && reason!=arAllFramesReady)return nullptr;
    Plan plan{};
    if(!s->plan(n,plan)){
        vs->setFilterError("Interpolation request outside the playback queue",ctx);
        return nullptr;
    }
    const auto [index,step,count]=plan;
    if(reason==arInitial){
        vs->requestFrameFilter(index,s->src,ctx);
        if(step)vs->requestFrameFilter(index+1,s->src,ctx);
        return nullptr;
    }
    Frame src{vs->getFrameFilter(index,s->src,ctx)};
    if(!src.ptr)return nullptr;
    const auto& vi=s->info;
    VSFrame *out=nullptr;
    if(!step){
        sample(src.ptr,vi);
        if(count==1)return vs->addFrameRef(src.ptr);
        out=vs->copyFrame(src.ptr,core);
    }else{
        // MVTools probes frame zero during construction. Its stream has
        // two private leading frames that never reach the renderer.
        int pos=(index+(s->mv?2:0))*s->gridSize()+step*s->gridSize()/count;
        if(!*stage){
            auto node=s->converted[s->mv?0:sourceColor(src.ptr).slot()];
            *stage=node;
            vs->requestFrameFilter(pos,node,ctx);
            return nullptr;
        }
        Frame next{vs->getFrameFilter(index+1,s->src,ctx)};
        Frame generated{vs->getFrameFilter(pos,static_cast<VSNode*>(*stage),ctx)};
        if(!generated.ptr||!next.ptr)return nullptr;
        out=vs->newVideoFrame(&vi.format,vi.width,vi.height,src.ptr,core);
        if(out)restoreStill(src.ptr,next.ptr,generated.ptr,out,vi.format.bitsPerSample==10);
        if(out && !s->generated.exchange(true)){
            active.store(s->multiplier);
            report(s->mv?"MVTools BlockFPS generated intermediate frame":"RIFE Vulkan generated intermediate frame");
        }
    }
    if(!out){vs->setFilterError("Intermediate frame allocation failed",ctx);return nullptr;}
    auto props=vs->getFramePropertiesRW(out);
    int err=0;
    auto den=vs->mapGetInt(props,"_DurationDen",0,&err);
    if(!err && den>0)vs->mapSetInt(props,"_DurationDen",den*count,maReplace);
    return out;
}
// MVTools inspects Super(0) and the first motion vectors synchronously.
// mpv cannot supply input until evaluateFile returns. Prefix the private
// analysis stream with a pair of blank frames and offset all real requests.
static const VSFrame* VS_CC mvInput(int n,int reason,void* data,void**,
                                   VSFrameContext* ctx,VSCore* core,const VSAPI*){
    auto s=static_cast<VSScript*>(data);
    if(n<2 && reason==arInitial){
        auto &vi=s->info;
        auto frame=vs->newVideoFrame(&vi.format,vi.width,vi.height,nullptr,core);
        if(!frame){vs->setFilterError("MVTools probe allocation failed",ctx);return nullptr;}
        for(int c=0;c<3;c++)
            memset(vs->getWritePtr(frame,c),0,vs->getStride(frame,c)*vs->getFrameHeight(frame,c));
        return frame;
    }
    if(reason==arInitial)vs->requestFrameFilter(n-2,s->src,ctx);
    if(reason!=arAllFramesReady)return nullptr;
    return vs->getFrameFilter(n-2,s->src,ctx);
}
static void makeMv(VSScript* s){
    auto core=s->core;
    auto &vi=s->info;
    const auto &f=vi.format;
    if(f.colorFamily!=cfYUV || f.sampleType!=stInteger || (f.bitsPerSample!=8 && f.bitsPerSample!=10)
       || f.subSamplingW>1 || f.subSamplingH>1 || std::min(vi.width,vi.height)<64)
        throw std::runtime_error("MVTools requires 8/10-bit YUV with both dimensions >=64");
    if(!vs->getPluginByNamespace("mv",core))
        invoke(core,"std","LoadPlugin",nullptr,{},"path",(home()/"Components"/"mvtools-29"/"mvtools.dll").generic_u8string());
    auto clock=*vs->getVideoInfo(s->src);
    // Only the ratio matters to BlockFPS. mpv supplies variable per-frame
    // durations; interpolatedFrame restores them from the original YUV frame.
    clock.fpsNum=1;clock.fpsDen=1;
    clock.numFrames+=2;
    VSFilterDependency dep{s->src,rpGeneral};
    Node input(vs->createVideoFilter2("GlassMVInput",&clock,mvInput,nullptr,fmParallel,&dep,1,s,core));
    if(!input)throw std::runtime_error("Cannot create MVTools input");
    const double scale=std::min(1.,double(s->qualityCap)/std::max(vi.width,vi.height));
    int w=std::max(64,int(vi.width*scale/2+.5)*2);
    int h=std::max(64,int(vi.height*scale/2+.5)*2);
    auto clip=invoke(core,"resize","Bilinear",input.get(),{{"width",w},{"height",h}});
    auto super=invoke(core,"mv","Super",clip.get(),{{"pel",1},{"hpad",16},{"vpad",16}});
    auto analyse=[&](int backward){
        return invoke(core,"mv","Analyse",super.get(),{{"isb",backward},{"blksize",16},
            {"chroma",0},{"search",4},{"searchparam",2},{"overlap",4}});
    };
    auto bw=analyse(1),fw=analyse(0);
    auto frames=invoke(core,"mv","BlockFPS",clip.get(),{{"num",s->multiplier},{"den",1},
        {"mode",3},{"blend",0},{"thscd1",400},{"thscd2",110}},nullptr,{},
        {{"super",super.get()},{"mvbw",bw.get()},{"mvfw",fw.get()}});
    auto scaled=invoke(core,"resize","Bilinear",frames.get(),{{"width",vi.width},{"height",vi.height}});
    s->converted[0]=scaled.release();
    VSFilterDependency deps[]={{s->src,rpGeneral},{s->converted[0],rpGeneral}};
    s->out=vs->createVideoFilter2("GlassMVTools",&vi,interpolatedFrame,nullptr,fmParallel,deps,2,s,core);
    if(!s->out)throw std::runtime_error("Cannot start MVTools graph");
    report("MVTools 29 CPU initialized");
}
static void makeRife(VSScript* s){
    auto core=s->core;
    auto &vi=s->info;
    auto &f=vi.format;
    if(f.colorFamily!=cfYUV || f.sampleType!=stInteger || (f.bitsPerSample!=8 && f.bitsPerSample!=10))
        throw std::runtime_error("RIFE requires 8/10-bit YUV input");
    auto dir=home()/"Components"/"rife-v4.22-lite";
    if(!vs->getPluginByNamespace("rife",core))
        invoke(core,"std","LoadPlugin",nullptr,{},"path",(dir/"rife.dll").generic_u8string());
    // Bound GPU memory and compute for the experimental real-time path.
    // The source stays at native resolution, only AI frames use a proxy.
    const int longest=std::max(vi.width,vi.height);
    const double scale=std::min(1.,double(s->qualityCap)/longest);
    auto scaled=[scale](int size,int shift){
        int unit=1<<shift;
        return std::max(unit,int(size*scale/unit+.5)*unit);
    };
    const int w=scaled(vi.width,f.subSamplingW),h=scaled(vi.height,f.subSamplingH);
    VSFilterDependency dep{s->src,rpGeneral};
    Node tagged(vs->createVideoFilter2("GlassColor",vs->getVideoInfo(s->src),rifeInput,nullptr,fmParallel,&dep,1,s,core));
    if(!tagged)throw std::runtime_error("Cannot tag RIFE source color");
    auto rgb=invoke(core,"resize","Bilinear",tagged.get(),{{"width",w},{"height",h},{"format",pfRGBS}});
    auto ai=invoke(core,"rife","RIFE",rgb.get(),{{"model",65},{"factor_num",s->gridSize()},{"gpu_thread",s->multiplier>=3?3:2}},
                   "model_path",dir.generic_u8string());
    int id=vs->queryVideoFormatID(f.colorFamily,f.sampleType,f.bitsPerSample,f.subSamplingW,f.subSamplingH,core);
    std::vector<VSFilterDependency> deps={{s->src,rpGeneral}};
    int i=0;
    // These nodes are lazy. Request only the source matrix/range, and only
    // for synthesized frames. Pass original YUV frames through losslessly.
    for(int matrix:{1,6,9})for(int full:{0,1}){
        auto yuv=invoke(core,"resize","Bilinear",ai.get(),{{"format",id},{"matrix",matrix},{"range",full}});
        auto converted=invoke(core,"resize","Bilinear",yuv.get(),{{"width",vi.width},{"height",vi.height}});
        deps.push_back({converted.get(),rpGeneral});
        s->converted[i++]=converted.release();
    }
    s->out=vs->createVideoFilter2("GlassRIFE",&vi,interpolatedFrame,nullptr,fmParallel,deps.data(),int(deps.size()),s,core);
    if(!s->out)throw std::runtime_error("Cannot start RIFE frame graph");
    report("RIFE 4.22 Lite initialized");
}
static VSSCRIPTAPI make_api() {
    VSSCRIPTAPI api{};
    api.getAPIVersion=[]()noexcept{return VS_MAKE_VERSION(4,1);};
    api.getVSAPI=[](int)noexcept{return vs;};
    api.createScript=[](VSCore* core)noexcept->VSScript*{
        auto s=new(std::nothrow) VSScript();
        if(!s)return nullptr;
        s->core=core?core:vs->createCore(ccfDisableAutoLoading);
        if(!s->core){delete s;return nullptr;}
        vs->setThreadCount(5,s->core);
        return s;
    };
    api.getCore=[](VSScript* s)noexcept{return s->core;};
    api.setVariables=[](VSScript* s,const VSMap *vars)noexcept{
        int err=0;s->src=vs->mapGetNode(vars,"video_in",0,&err);
        if(!err && s->src)s->configure(vars);
        return err;
    };
    api.evaluateFile=[](VSScript *s,const char*)noexcept{
        try{
            if(!s->src)throw std::runtime_error("Missing mpv video input");
            s->info=*vs->getVideoInfo(s->src);
            active.store(0);
            s->effect.reset(idle.exchange(nullptr));
            if(s->multiplier<2){
                s->effect.reset();
                s->out=vs->addNodeRef(s->src);
                active.store(s->multiplier);
                report("VFG bypass");
                return 0;
            }
            if(s->info.numFrames>INT_MAX/(s->rife?s->gridSize():s->multiplier))throw std::runtime_error("Too many frames");
            s->info.numFrames*=s->multiplier;
            if(s->mv){
                s->effect.reset();
                makeMv(s);
                return 0;
            }
            if(s->rife){
                s->effect.reset();
                makeRife(s);
                return 0;
            }
            if(s->effect && s->effect->matches(s->info,s->multiplier)){
                report("VFG cache hit");
            }else{
                s->effect.reset();
                s->effect=std::make_unique<Effect>();
                s->effect->init(s->info,s->multiplier);
                report("VFG initialized");
            }
            VSFilterDependency dep{s->src,rpGeneral};
            s->out=vs->createVideoFilter2("GlassVFG",&s->info,getFrame,nullptr,fmParallel,&dep,1,s,s->core);
            if(!s->out)throw std::runtime_error("Cannot initialize frame graph");
            return 0;
        }catch(const std::exception& e){s->error=e.what();report(e.what());return 1;}
    };
    api.getError=[](VSScript* s)noexcept->const char*{return s->error.empty()?nullptr:s->error.c_str();};
    api.getOutputNode=[](VSScript* s,int idx)noexcept->VSNode*{return idx==0&&s->out?vs->addNodeRef(s->out):nullptr;};
    api.freeScript=[](VSScript *s)noexcept{
        if(s->out)vs->freeNode(s->out);
        for(auto n:s->converted)if(n)vs->freeNode(n);
        if(s->src)vs->freeNode(s->src);
        vs->freeCore(s->core);
        active.store(0);
        if(s->effect && !s->failed)delete idle.exchange(s->effect.release());
        delete s;
    };
    return api;
}
VS_EXTERNAL_API(const VSSCRIPTAPI*) getVSScriptAPI(int version) noexcept {
    try{
        if((version>>16)!=4)return nullptr;
        static auto api=[](){
            auto core=load(home()/L"libvapoursynth.dll");
            auto get=func<const VSAPI*(*)(int)>(core,"getVapourSynthAPI");
            vs=get(VAPOURSYNTH_API_VERSION);
            if(!vs)throw std::runtime_error("VapourSynth API 4 not available");
            return make_api();
        }();
        return &api;
    }catch(const std::exception& e){report(e.what());return nullptr;}
}

