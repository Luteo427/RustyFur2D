# Записи 462001–463000

[По модулям](README.md) · [Предыдущий том](symbols-0462.md) · [Следующий том](symbols-0464.md)

<a id="sym-462001"></a>

## NDIlib_recv_create_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 150 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED NDIlib_recv_instance_t NDIlib_recv_create_v2(const NDIlib_recv_create_t * p_create_settings NDILIB_CPP_DEFAULT_VALUE (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-462002"></a>

## NDIlib_recv_create2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 155 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED NDIlib_recv_instance_t NDIlib_recv_create2(const NDIlib_recv_create_t * p_create_settings NDILIB_CPP_DEFAULT_VALUE (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-462003"></a>

## NDIlib_recv_create

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 162 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED NDIlib_recv_instance_t NDIlib_recv_create(const NDIlib_recv_create_t * p_create_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-462004"></a>

## NDIlib_recv_capture

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 171 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED NDIlib_frame_type_e NDIlib_recv_capture(NDIlib_recv_instance_t p_instance,NDIlib_video_frame_t * p_video_data,NDIlib_audio_frame_t * p_audio_data,NDIlib_metadata_frame_t * p_metadata,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-462005"></a>

## NDIlib_recv_free_video

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 181 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_recv_free_video(NDIlib_recv_instance_t p_instance,const NDIlib_video_frame_t * p_video_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-462006"></a>

## NDIlib_recv_free_audio

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 185 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_recv_free_audio(NDIlib_recv_instance_t p_instance,const NDIlib_audio_frame_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-462007"></a>

## NDIlib_send_send_video

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 189 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_send_send_video(NDIlib_send_instance_t p_instance,const NDIlib_video_frame_t * p_video_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-462008"></a>

## NDIlib_send_send_video_async

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 206 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_send_send_video_async(NDIlib_send_instance_t p_instance,const NDIlib_video_frame_t * p_video_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-462009"></a>

## NDIlib_send_send_audio

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 210 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_send_send_audio(NDIlib_send_instance_t p_instance,const NDIlib_audio_frame_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-462010"></a>

## NDIlib_util_audio_to_interleaved_16s

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 215 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_util_audio_to_interleaved_16s(const NDIlib_audio_frame_t * p_src,NDIlib_audio_frame_interleaved_16s_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462011"></a>

## NDIlib_util_audio_from_interleaved_16s

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 220 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_util_audio_from_interleaved_16s(const NDIlib_audio_frame_interleaved_16s_t * p_src,NDIlib_audio_frame_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462012"></a>

## NDIlib_util_audio_to_interleaved_32f

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 225 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_util_audio_to_interleaved_32f(const NDIlib_audio_frame_t * p_src,NDIlib_audio_frame_interleaved_32f_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462013"></a>

## NDIlib_util_audio_from_interleaved_32f

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 230 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED void NDIlib_util_audio_from_interleaved_32f(const NDIlib_audio_frame_interleaved_32f_t * p_src,NDIlib_audio_frame_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462014"></a>

## NDIlib_source_t::NDIlib_source_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.structs.h, строка 203 · prototype

```
NDIlib_source_t::NDIlib_source_t(const char * p_ndi_name_=NULL,const char * p_url_address_=NULL)
```

[Разбор связанной реализации](symbols-0462.md#sym-461901)

<a id="sym-462015"></a>

## NDIlib_video_frame_v2_t::NDIlib_video_frame_v2_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.structs.h, строка 251 · prototype

```
NDIlib_video_frame_v2_t::NDIlib_video_frame_v2_t(int xres_=0,int yres_=0,NDIlib_FourCC_video_type_e FourCC_=NDIlib_FourCC_video_type_UYVY,int frame_rate_N_=30000,int frame_rate_D_=1001,float picture_aspect_ratio_=0.0f,NDIlib_frame_format_type_e frame_format_type_=NDIlib_frame_format_type_progressive,int64_t timecode_=NDIlib_send_timecode_synthesize,uint8_t * p_data_=NULL,int line_stride_in_bytes_=0,const char * p_metadata_=NULL,int64_t timestamp_=0)
```

[Разбор связанной реализации](symbols-0462.md#sym-461902)

<a id="sym-462016"></a>

## NDIlib_audio_frame_v2_t::NDIlib_audio_frame_v2_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.structs.h, строка 295 · prototype

```
NDIlib_audio_frame_v2_t::NDIlib_audio_frame_v2_t(int sample_rate_=48000,int no_channels_=2,int no_samples_=0,int64_t timecode_=NDIlib_send_timecode_synthesize,float * p_data_=NULL,int channel_stride_in_bytes_=0,const char * p_metadata_=NULL,int64_t timestamp_=0)
```

[Разбор связанной реализации](symbols-0462.md#sym-461903)

<a id="sym-462017"></a>

## NDIlib_audio_frame_v3_t::NDIlib_audio_frame_v3_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.structs.h, строка 344 · prototype

```
NDIlib_audio_frame_v3_t::NDIlib_audio_frame_v3_t(int sample_rate_=48000,int no_channels_=2,int no_samples_=0,int64_t timecode_=NDIlib_send_timecode_synthesize,NDIlib_FourCC_audio_type_e FourCC_=NDIlib_FourCC_audio_type_FLTP,uint8_t * p_data_=NULL,int channel_stride_in_bytes_=0,const char * p_metadata_=NULL,int64_t timestamp_=0)
```

[Разбор связанной реализации](symbols-0462.md#sym-461904)

<a id="sym-462018"></a>

## NDIlib_metadata_frame_t::NDIlib_metadata_frame_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.structs.h, строка 368 · prototype

```
NDIlib_metadata_frame_t::NDIlib_metadata_frame_t(int length_=0,int64_t timecode_=NDIlib_send_timecode_synthesize,char * p_data_=NULL)
```

[Разбор связанной реализации](symbols-0462.md#sym-461907)

<a id="sym-462019"></a>

## NDIlib_tally_t::NDIlib_tally_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.structs.h, строка 381 · prototype

```
NDIlib_tally_t::NDIlib_tally_t(bool on_program_=false,bool on_preview_=false)
```

[Разбор связанной реализации](symbols-0462.md#sym-461908)

<a id="sym-462020"></a>

## NDIlib_audio_frame_interleaved_16s_t::NDIlib_audio_frame_interleaved_16s_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 65 · prototype

```
NDIlib_audio_frame_interleaved_16s_t::NDIlib_audio_frame_interleaved_16s_t(int sample_rate_=48000,int no_channels_=2,int no_samples_=0,int64_t timecode_=NDIlib_send_timecode_synthesize,int reference_level_=0,int16_t * p_data_=NULL)
```

[Разбор связанной реализации](symbols-0462.md#sym-461917)

<a id="sym-462021"></a>

## NDIlib_audio_frame_interleaved_32s_t::NDIlib_audio_frame_interleaved_32s_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 100 · prototype

```
NDIlib_audio_frame_interleaved_32s_t::NDIlib_audio_frame_interleaved_32s_t(int sample_rate_=48000,int no_channels_=2,int no_samples_=0,int64_t timecode_=NDIlib_send_timecode_synthesize,int reference_level_=0,int32_t * p_data_=NULL)
```

[Разбор связанной реализации](symbols-0462.md#sym-461918)

<a id="sym-462022"></a>

## NDIlib_audio_frame_interleaved_32f_t::NDIlib_audio_frame_interleaved_32f_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 127 · prototype

```
NDIlib_audio_frame_interleaved_32f_t::NDIlib_audio_frame_interleaved_32f_t(int sample_rate_=48000,int no_channels_=2,int no_samples_=0,int64_t timecode_=NDIlib_send_timecode_synthesize,float * p_data_=NULL)
```

[Разбор связанной реализации](symbols-0462.md#sym-461919)

<a id="sym-462023"></a>

## NDIlib_util_send_send_audio_interleaved_16s

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 137 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_send_send_audio_interleaved_16s(NDIlib_send_instance_t p_instance,const NDIlib_audio_frame_interleaved_16s_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-462024"></a>

## NDIlib_util_send_send_audio_interleaved_32s

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 144 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_send_send_audio_interleaved_32s(NDIlib_send_instance_t p_instance,const NDIlib_audio_frame_interleaved_32s_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-462025"></a>

## NDIlib_util_send_send_audio_interleaved_32f

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 151 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_send_send_audio_interleaved_32f(NDIlib_send_instance_t p_instance,const NDIlib_audio_frame_interleaved_32f_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-462026"></a>

## NDIlib_util_audio_to_interleaved_16s_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 158 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_audio_to_interleaved_16s_v2(const NDIlib_audio_frame_v2_t * p_src,NDIlib_audio_frame_interleaved_16s_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462027"></a>

## NDIlib_util_audio_to_interleaved_16s_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 166 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_util_audio_to_interleaved_16s_v3(const NDIlib_audio_frame_v3_t * p_src,NDIlib_audio_frame_interleaved_16s_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462028"></a>

## NDIlib_util_audio_from_interleaved_16s_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 173 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_audio_from_interleaved_16s_v2(const NDIlib_audio_frame_interleaved_16s_t * p_src,NDIlib_audio_frame_v2_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462029"></a>

## NDIlib_util_audio_from_interleaved_16s_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 182 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_util_audio_from_interleaved_16s_v3(const NDIlib_audio_frame_interleaved_16s_t * p_src,NDIlib_audio_frame_v3_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462030"></a>

## NDIlib_util_audio_to_interleaved_32s_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 189 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_audio_to_interleaved_32s_v2(const NDIlib_audio_frame_v2_t * p_src,NDIlib_audio_frame_interleaved_32s_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462031"></a>

## NDIlib_util_audio_to_interleaved_32s_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 197 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_util_audio_to_interleaved_32s_v3(const NDIlib_audio_frame_v3_t * p_src,NDIlib_audio_frame_interleaved_32s_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462032"></a>

## NDIlib_util_audio_from_interleaved_32s_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 204 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_audio_from_interleaved_32s_v2(const NDIlib_audio_frame_interleaved_32s_t * p_src,NDIlib_audio_frame_v2_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462033"></a>

## NDIlib_util_audio_from_interleaved_32s_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 213 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_util_audio_from_interleaved_32s_v3(const NDIlib_audio_frame_interleaved_32s_t * p_src,NDIlib_audio_frame_v3_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462034"></a>

## NDIlib_util_audio_to_interleaved_32f_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 220 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_audio_to_interleaved_32f_v2(const NDIlib_audio_frame_v2_t * p_src,NDIlib_audio_frame_interleaved_32f_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462035"></a>

## NDIlib_util_audio_to_interleaved_32f_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 228 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_util_audio_to_interleaved_32f_v3(const NDIlib_audio_frame_v3_t * p_src,NDIlib_audio_frame_interleaved_32f_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462036"></a>

## NDIlib_util_audio_from_interleaved_32f_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 235 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_audio_from_interleaved_32f_v2(const NDIlib_audio_frame_interleaved_32f_t * p_src,NDIlib_audio_frame_v2_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462037"></a>

## NDIlib_util_audio_from_interleaved_32f_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 244 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_util_audio_from_interleaved_32f_v3(const NDIlib_audio_frame_interleaved_32f_t * p_src,NDIlib_audio_frame_v3_t * p_dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-462038"></a>

## NDIlib_util_V210_to_P216

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 253 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_V210_to_P216(const NDIlib_video_frame_v2_t * p_src_v210,NDIlib_video_frame_v2_t * p_dst_p216)
```

Реализация для этой записи пока не установлена.

<a id="sym-462039"></a>

## NDIlib_util_P216_to_V210

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.utilities.h, строка 258 · prototype

```
PROCESSINGNDILIB_API void NDIlib_util_P216_to_V210(const NDIlib_video_frame_v2_t * p_src_p216,NDIlib_video_frame_v2_t * p_dst_v210)
```

Реализация для этой записи пока не установлена.

<a id="sym-462040"></a>

## INVDECMethods::Get

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 93 · function

```
TSharedPtr<INVDECMethods,ESPMode::ThreadSafe> INVDECMethods::Get()
```

AST · строки 93–100

```
95 Если (!Self)
97   Записывает в Self значение MakeShared<INVDECMethods, ESPMode::ThreadSafe>()
99 Возвращает Self
```

<a id="sym-462041"></a>

## INVDECMethods::Initialize

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 101 · function

```
bool INVDECMethods::Initialize(void * InDllHandle)
```

AST · строки 101–141

```
103 Операция — #define LOAD_FROM_DLL(Name) \ Self->Name = (Name##Ptr)FPlatformProcess::GetDllExport(InDllHandle, TEXT(#Name)); \ if (Self->Name == nullptr) \ { \ UE_LOG(LogNVDECElectraDecoder, Error, TEXT("Failed to get dll export function: " #Name)); \ return false; \ }
111 Операция — #define LOAD_FROM_DLL64(Name) \ Self->Name = (Name##Ptr)FPlatformProcess::GetDllExport(InDllHandle, TEXT(#Name) "64"); \ if (Self->Name == nullptr) \ { \ UE_LOG(LogNVDECElectraDecoder, Error, TEXT("Failed to get dll export function: " #Name)); \ return false; \ }
119 Вызывает Get()
121 Вызывает LOAD_FROM_DLL(cuvidGetDecoderCaps)
122 Вызывает LOAD_FROM_DLL(cuvidCreateVideoParser)
123 Вызывает LOAD_FROM_DLL(cuvidDestroyVideoParser)
124 Вызывает LOAD_FROM_DLL(cuvidParseVideoData)
125 Вызывает LOAD_FROM_DLL(cuvidCreateDecoder)
126 Вызывает LOAD_FROM_DLL(cuvidDestroyDecoder)
127 Вызывает LOAD_FROM_DLL(cuvidDecodePicture)
128 Вызывает LOAD_FROM_DLL(cuvidGetDecodeStatus)
129 Вызывает LOAD_FROM_DLL(cuvidReconfigureDecoder)
130 Вызывает LOAD_FROM_DLL64(cuvidMapVideoFrame)
131 Вызывает LOAD_FROM_DLL64(cuvidUnmapVideoFrame)
132 Вызывает LOAD_FROM_DLL(cuvidCtxLockCreate)
133 Вызывает LOAD_FROM_DLL(cuvidCtxLockDestroy)
134 Вызывает LOAD_FROM_DLL(cuvidCtxLock)
135 Вызывает LOAD_FROM_DLL(cuvidCtxUnlock)
137 Записывает в Self->DllHandle значение InDllHandle
138 Возвращает true
139 Операция — #undef LOAD_FROM_DLL64
140 Операция — #undef LOAD_FROM_DLL
```

<a id="sym-462042"></a>

## INVDECMethods::Destroy

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 142 · function

```
void * INVDECMethods::Destroy()
```

AST · строки 142–147

```
144 Объявляет — void* dh = Self ? Self->DllHandle : nullptr;
145 Вызывает Self.Reset()
146 Возвращает dh
```

<a id="sym-462043"></a>

## INVDECMethods::INVDECMethods

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 149 · prototype

```
INVDECMethods::INVDECMethods()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462044"></a>

## INVDECMethods::~INVDECMethods

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 150 · prototype

```
INVDECMethods::~INVDECMethods()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462045"></a>

## INVDECMethods::FCUDAContextScope::FCUDAContextScope

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 203 · function

```
INVDECMethods::FCUDAContextScope::FCUDAContextScope(CUcontext InContext)
```

AST · строки 203–206

```
205 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(InContext)
```

<a id="sym-462046"></a>

## INVDECMethods::FCUDAContextScope::~FCUDAContextScope

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 208 · function

```
INVDECMethods::FCUDAContextScope::~FCUDAContextScope()
```

AST · строки 208–211

```
210 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(nullptr)
```

<a id="sym-462047"></a>

## FNVDECMethods::FNVDECMethods

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 221 · function

```
FNVDECMethods::FNVDECMethods(CUcontext InCudaContext)
```

AST · строки 221–224

```
222 Инициализирует — : Methods(INVDECMethods::Get().Get()) , Context(InCudaContext)
224 Вызывает check(Methods)
224 Вызывает check(Context)
```

<a id="sym-462048"></a>

## FNVDECMethods::NVDECGetDecoderCaps

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 226 · function

```
CUresult FNVDECMethods::NVDECGetDecoderCaps(CUVIDDECODECAPS * InOutCaps)
```

AST · строки 226–230

```
228 Объявляет — INVDECMethods::FCUDAContextScope cs(Context);
229 Возвращает Methods->cuvidGetDecoderCaps(InOutCaps)
```

<a id="sym-462049"></a>

## FNVDECMethods::NVDECCreateVideoParser

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 232 · function

```
CUresult FNVDECMethods::NVDECCreateVideoParser(CUvideoparser * OutParser,CUVIDPARSERPARAMS * InParams)
```

Возвращает результат Methods->cuvidCreateVideoParser с аргументами OutParser, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает Methods->cuvidCreateVideoParser(OutParser, InParams)
```

<a id="sym-462050"></a>

## FNVDECMethods::NVDECDestroyVideoParser

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 236 · function

```
CUresult FNVDECMethods::NVDECDestroyVideoParser(CUvideoparser InParser)
```

Возвращает результат Methods->cuvidDestroyVideoParser с аргументами InParser. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает Methods->cuvidDestroyVideoParser(InParser)
```

<a id="sym-462051"></a>

## FNVDECMethods::NVDECParseVideoData

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 240 · function

```
CUresult FNVDECMethods::NVDECParseVideoData(CUvideoparser InParser,CUVIDSOURCEDATAPACKET * InPacket)
```

Возвращает результат Methods->cuvidParseVideoData с аргументами InParser, InPacket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает Methods->cuvidParseVideoData(InParser, InPacket)
```

<a id="sym-462052"></a>

## FNVDECMethods::NVDECCreateDecoder

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 245 · function

```
CUresult FNVDECMethods::NVDECCreateDecoder(CUvideodecoder * OutDecoder,CUVIDDECODECREATEINFO * InInfo)
```

AST · строки 245–249

```
247 Объявляет — INVDECMethods::FCUDAContextScope cs(Context);
248 Возвращает Methods->cuvidCreateDecoder(OutDecoder, InInfo)
```

<a id="sym-462053"></a>

## FNVDECMethods::NVDECDestroyDecoder

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 250 · function

```
CUresult FNVDECMethods::NVDECDestroyDecoder(CUvideodecoder InDecoder)
```

AST · строки 250–254

```
252 Объявляет — INVDECMethods::FCUDAContextScope cs(Context);
253 Возвращает Methods->cuvidDestroyDecoder(InDecoder)
```

<a id="sym-462054"></a>

## FNVDECMethods::NVDECDecodePicture

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 255 · function

```
CUresult FNVDECMethods::NVDECDecodePicture(CUvideodecoder InDecoder,CUVIDPICPARAMS * InParams)
```

AST · строки 255–259

```
257 Объявляет — INVDECMethods::FCUDAContextScope cs(Context);
258 Возвращает Methods->cuvidDecodePicture(InDecoder, InParams)
```

<a id="sym-462055"></a>

## FNVDECMethods::NVDECGetDecodeStatus

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 260 · function

```
CUresult FNVDECMethods::NVDECGetDecodeStatus(CUvideodecoder InDecoder,int InPicIdx,CUVIDGETDECODESTATUS * OutStatus)
```

AST · строки 260–264

```
262 Объявляет — INVDECMethods::FCUDAContextScope cs(Context);
263 Возвращает Methods->cuvidGetDecodeStatus(InDecoder, InPicIdx, OutStatus)
```

<a id="sym-462056"></a>

## FNVDECMethods::NVDECReconfigureDecoder

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 265 · function

```
CUresult FNVDECMethods::NVDECReconfigureDecoder(CUvideodecoder InDecoder,CUVIDRECONFIGUREDECODERINFO * InInfo)
```

AST · строки 265–269

```
267 Объявляет — INVDECMethods::FCUDAContextScope cs(Context);
268 Возвращает Methods->cuvidReconfigureDecoder(InDecoder, InInfo)
```

<a id="sym-462057"></a>

## FNVDECMethods::NVDECMapVideoFrame

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 271 · function

```
CUresult FNVDECMethods::NVDECMapVideoFrame(CUvideodecoder InDecoder,int InPicIdx,CUdeviceptr * OutDevice,unsigned int * OutPitch,CUVIDPROCPARAMS * InParams)
```

Возвращает результат Methods->cuvidMapVideoFrame с аргументами InDecoder, InPicIdx, OutDevice, OutPitch, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает Methods->cuvidMapVideoFrame(InDecoder, InPicIdx, OutDevice, OutPitch, InParams)
```

<a id="sym-462058"></a>

## FNVDECMethods::NVDECUnmapVideoFrame

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 275 · function

```
CUresult FNVDECMethods::NVDECUnmapVideoFrame(CUvideodecoder InDecoder,CUdeviceptr InDevice)
```

Возвращает результат Methods->cuvidUnmapVideoFrame с аргументами InDecoder, InDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает Methods->cuvidUnmapVideoFrame(InDecoder, InDevice)
```

<a id="sym-462059"></a>

## FNVDECMethods::NVDECCtxLockCreate

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 280 · function

```
CUresult FNVDECMethods::NVDECCtxLockCreate(CUvideoctxlock * OutLock)
```

Возвращает результат Methods->cuvidCtxLockCreate с аргументами OutLock, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает Methods->cuvidCtxLockCreate(OutLock, Context)
```

<a id="sym-462060"></a>

## FNVDECMethods::NVDECCtxLockDestroy

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 284 · function

```
CUresult FNVDECMethods::NVDECCtxLockDestroy(CUvideoctxlock InLock)
```

Возвращает результат Methods->cuvidCtxLockDestroy с аргументами InLock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает Methods->cuvidCtxLockDestroy(InLock)
```

<a id="sym-462061"></a>

## FNVDECMethods::NVDECCtxLock

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 288 · function

```
CUresult FNVDECMethods::NVDECCtxLock(CUvideoctxlock InLock,unsigned int InFlags)
```

Возвращает результат Methods->cuvidCtxLock с аргументами InLock, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает Methods->cuvidCtxLock(InLock, InFlags)
```

<a id="sym-462062"></a>

## FNVDECMethods::NVDECCtxUnlock

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 292 · function

```
CUresult FNVDECMethods::NVDECCtxUnlock(CUvideoctxlock InLock,unsigned int InFlags)
```

Возвращает результат Methods->cuvidCtxUnlock с аргументами InLock, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает Methods->cuvidCtxUnlock(InLock, InFlags)
```

<a id="sym-462063"></a>

## FNVDECMethods::FScopedContext::FScopedContext

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 301 · function

```
FNVDECMethods::FScopedContext::FScopedContext(FNVDECMethods * InThis)
```

AST · строки 301–304

```
303 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(InThis->Context)
```

<a id="sym-462064"></a>

## FNVDECMethods::FScopedContext::Release

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 305 · function

```
void FNVDECMethods::FScopedContext::Release()
```

AST · строки 305–312

```
307 Если (!bReleased)
309   Записывает в bReleased значение true
310   Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(nullptr)
```

<a id="sym-462065"></a>

## FNVDECMethods::FScopedContext::~FScopedContext

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 313 · function

```
FNVDECMethods::FScopedContext::~FScopedContext()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает Release()
```

<a id="sym-462066"></a>

## FVideoDecoderOutputNVDECElectra::~FVideoDecoderOutputNVDECElectra

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 337 · function

```
FVideoDecoderOutputNVDECElectra::~FVideoDecoderOutputNVDECElectra()
```

AST · строки 337–338

```
338 Пустое тело функции.
```

<a id="sym-462067"></a>

## FVideoDecoderOutputNVDECElectra::GetPTS

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 340 · function

```
FTimespan FVideoDecoderOutputNVDECElectra::GetPTS() const
```

AST · строки 340–341

```
341 Возвращает PTS
```

<a id="sym-462068"></a>

## FVideoDecoderOutputNVDECElectra::GetUserValue

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 342 · function

```
uint64 FVideoDecoderOutputNVDECElectra::GetUserValue() const
```

AST · строки 342–343

```
343 Возвращает UserValue
```

<a id="sym-462069"></a>

## FVideoDecoderOutputNVDECElectra::GetOutputType

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 345 · function

```
EOutputType FVideoDecoderOutputNVDECElectra::GetOutputType() const
```

AST · строки 345–346

```
346 Возвращает EOutputType::Output
```

<a id="sym-462070"></a>

## FVideoDecoderOutputNVDECElectra::GetWidth

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 347 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetWidth() const
```

AST · строки 347–348

```
348 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-462071"></a>

## FVideoDecoderOutputNVDECElectra::GetHeight

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 349 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetHeight() const
```

AST · строки 349–350

```
350 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-462072"></a>

## FVideoDecoderOutputNVDECElectra::GetDecodedWidth

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 351 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetDecodedWidth() const
```

AST · строки 351–352

```
352 Возвращает DecodedWidth
```

<a id="sym-462073"></a>

## FVideoDecoderOutputNVDECElectra::GetDecodedHeight

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 353 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetDecodedHeight() const
```

AST · строки 353–354

```
354 Возвращает DecodedHeight
```

<a id="sym-462074"></a>

## FVideoDecoderOutputNVDECElectra::GetCropValues

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 355 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputNVDECElectra::GetCropValues() const
```

AST · строки 355–356

```
356 Возвращает Crop
```

<a id="sym-462075"></a>

## FVideoDecoderOutputNVDECElectra::GetAspectRatioW

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 357 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetAspectRatioW() const
```

AST · строки 357–358

```
358 Возвращает AspectW
```

<a id="sym-462076"></a>

## FVideoDecoderOutputNVDECElectra::GetAspectRatioH

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 359 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetAspectRatioH() const
```

AST · строки 359–360

```
360 Возвращает AspectH
```

<a id="sym-462077"></a>

## FVideoDecoderOutputNVDECElectra::GetFrameRateNumerator

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 361 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetFrameRateNumerator() const
```

AST · строки 361–362

```
362 Возвращает FrameRateN
```

<a id="sym-462078"></a>

## FVideoDecoderOutputNVDECElectra::GetFrameRateDenominator

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 363 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetFrameRateDenominator() const
```

AST · строки 363–364

```
364 Возвращает FrameRateD
```

<a id="sym-462079"></a>

## FVideoDecoderOutputNVDECElectra::GetNumberOfBits

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 365 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetNumberOfBits() const
```

AST · строки 365–366

```
366 Возвращает NumBits
```

<a id="sym-462080"></a>

## FVideoDecoderOutputNVDECElectra::GetExtraValues

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 367 · function

```
void FVideoDecoderOutputNVDECElectra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 367–368

```
368 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-462081"></a>

## FVideoDecoderOutputNVDECElectra::GetPlatformOutputHandle

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 369 · function

```
void * FVideoDecoderOutputNVDECElectra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 369–376

```
371 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
373   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputNVDECElectra*>(this))
375 Возвращает nullptr
```

<a id="sym-462082"></a>

## FVideoDecoderOutputNVDECElectra::CopyPlatformImage

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 377 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputNVDECElectra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 377–378

```
378 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-462083"></a>

## FVideoDecoderOutputNVDECElectra::GetCodec4CC

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 381 · function

```
uint32 FVideoDecoderOutputNVDECElectra::GetCodec4CC() const
```

AST · строки 381–382

```
382 Возвращает Codec4CC
```

<a id="sym-462084"></a>

## FVideoDecoderOutputNVDECElectra::GetNumberOfBuffers

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 383 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetNumberOfBuffers() const
```

AST · строки 383–386

```
385 Возвращает NumBuffers
```

<a id="sym-462085"></a>

## FVideoDecoderOutputNVDECElectra::GetBufferDataByIndex

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 387 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputNVDECElectra::GetBufferDataByIndex(int32 InBufferIndex) const
```

AST · строки 387–394

```
389 Если (InBufferIndex == 0)
391   Возвращает ColorBuffer
393 Возвращает nullptr
```

<a id="sym-462086"></a>

## FVideoDecoderOutputNVDECElectra::GetBufferTextureByIndex

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 395 · function

```
void * FVideoDecoderOutputNVDECElectra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 395–404

```
397 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
398   Если (InBufferIndex == 0)
400     Возвращает GPUBuffer.Resource.GetReference()
403 Возвращает nullptr
```

<a id="sym-462087"></a>

## FVideoDecoderOutputNVDECElectra::GetBufferTextureSyncByIndex

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 405 · function

```
bool FVideoDecoderOutputNVDECElectra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

AST · строки 405–415

```
407 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
408   Если (InBufferIndex == 0)
410     Записывает в SyncObject значение { GPUBuffer.Fence.GetReference(), GPUBuffer.FenceValue }
411     Возвращает true
414 Возвращает false
```

<a id="sym-462088"></a>

## FVideoDecoderOutputNVDECElectra::GetBufferFormatByIndex

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 416 · function

```
EPixelFormat FVideoDecoderOutputNVDECElectra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 416–423

```
418 Если (InBufferIndex == 0)
420   Возвращает ColorBufferFormat
422 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-462089"></a>

## FVideoDecoderOutputNVDECElectra::GetBufferEncodingByIndex

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 424 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputNVDECElectra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 424–431

```
426 Если (InBufferIndex == 0)
428   Возвращает ColorBufferEncoding
430 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-462090"></a>

## FVideoDecoderOutputNVDECElectra::GetBufferPitchByIndex

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 432 · function

```
int32 FVideoDecoderOutputNVDECElectra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 432–439

```
434 Если (InBufferIndex == 0)
436   Возвращает ColorPitch
438 Возвращает 0
```

<a id="sym-462091"></a>

## FVideoDecoderNVDECElectra::GetConfigurationOptions

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 472 · function

```
void FVideoDecoderNVDECElectra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 472–477

```
474 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
475 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
476 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
```

<a id="sym-462092"></a>

## FVideoDecoderNVDECElectra::FVideoDecoderNVDECElectra

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 479 · prototype

```
FVideoDecoderNVDECElectra::FVideoDecoderNVDECElectra(CUcontext InCudaContext,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0463.md#sym-462139)

<a id="sym-462093"></a>

## FVideoDecoderNVDECElectra::~FVideoDecoderNVDECElectra

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 480 · prototype

```
FVideoDecoderNVDECElectra::~FVideoDecoderNVDECElectra()
```

[Разбор связанной реализации](symbols-0463.md#sym-462140)

<a id="sym-462094"></a>

## FVideoDecoderNVDECElectra::GetType

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 482 · function

```
IElectraDecoder::EType FVideoDecoderNVDECElectra::GetType() const
```

AST · строки 482–483

```
483 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-462095"></a>

## FVideoDecoderNVDECElectra::GetFeatures

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 485 · prototype

```
void FVideoDecoderNVDECElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462141)

<a id="sym-462096"></a>

## FVideoDecoderNVDECElectra::GetError

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 487 · prototype

```
FError FVideoDecoderNVDECElectra::GetError() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462142)

<a id="sym-462097"></a>

## FVideoDecoderNVDECElectra::Close

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 489 · prototype

```
void FVideoDecoderNVDECElectra::Close()
```

[Разбор связанной реализации](symbols-0463.md#sym-462144)

<a id="sym-462098"></a>

## FVideoDecoderNVDECElectra::IsCompatibleWith

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 490 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderNVDECElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0463.md#sym-462145)

<a id="sym-462099"></a>

## FVideoDecoderNVDECElectra::ResetToCleanStart

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 491 · prototype

```
bool FVideoDecoderNVDECElectra::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0463.md#sym-462146)

<a id="sym-462100"></a>

## FVideoDecoderNVDECElectra::DecodeAccessUnit

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 493 · prototype

```
EDecoderError FVideoDecoderNVDECElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0463.md#sym-462147)

<a id="sym-462101"></a>

## FVideoDecoderNVDECElectra::SendEndOfData

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 494 · prototype

```
EDecoderError FVideoDecoderNVDECElectra::SendEndOfData()
```

[Разбор связанной реализации](symbols-0463.md#sym-462149)

<a id="sym-462102"></a>

## FVideoDecoderNVDECElectra::Flush

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 495 · prototype

```
EDecoderError FVideoDecoderNVDECElectra::Flush()
```

[Разбор связанной реализации](symbols-0463.md#sym-462150)

<a id="sym-462103"></a>

## FVideoDecoderNVDECElectra::HaveOutput

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 496 · prototype

```
EOutputStatus FVideoDecoderNVDECElectra::HaveOutput()
```

[Разбор связанной реализации](symbols-0463.md#sym-462151)

<a id="sym-462104"></a>

## FVideoDecoderNVDECElectra::GetOutput

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 497 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderNVDECElectra::GetOutput()
```

[Разбор связанной реализации](symbols-0463.md#sym-462152)

<a id="sym-462105"></a>

## FVideoDecoderNVDECElectra::CreateBitstreamProcessor

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 499 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderNVDECElectra::CreateBitstreamProcessor()
```

AST · строки 499–529

```
501 Объявляет — TMap<FString, FVariant> DecoderFeatures;
502 Вызывает GetFeatures(DecoderFeatures)
503 Выбор ветви — switch(InitialCodecFormat.FourCC)
505   Ветка ElectraDecodersUtil::Make4CC('a','v','c','1')
506   Ветка ElectraDecodersUtil::Make4CC('a','v','c','3')
508     Возвращает FElectraDecoderBitstreamProcessorH264::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
510   Ветка ElectraDecodersUtil::Make4CC('h','v','c','1')
511   Ветка ElectraDecodersUtil::Make4CC('h','e','v','1')
513     Возвращает FElectraDecoderBitstreamProcessorH265::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
515   Ветка ElectraDecodersUtil::Make4CC('v','p','0','8')
516   Ветка ElectraDecodersUtil::Make4CC('v','p','0','9')
518     Возвращает FElectraDecoderBitstreamProcessorVPx::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
520   Ветка ElectraDecodersUtil::Make4CC('a','v','0','1')
522     Возвращает FElectraDecoderBitstreamProcessorAV1::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
524   Ветка default
526     Возвращает FElectraDecoderBitstreamProcessorGenericVideo::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-462106"></a>

## FVideoDecoderNVDECElectra::Suspend

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 531 · function

```
void FVideoDecoderNVDECElectra::Suspend()
```

AST · строки 531–532

```
532 Пустое тело функции.
```

<a id="sym-462107"></a>

## FVideoDecoderNVDECElectra::Resume

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 533 · function

```
void FVideoDecoderNVDECElectra::Resume()
```

AST · строки 533–534

```
534 Пустое тело функции.
```

<a id="sym-462108"></a>

## FVideoDecoderNVDECElectra::PostError

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 550 · prototype

```
bool FVideoDecoderNVDECElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0463.md#sym-462143)

<a id="sym-462109"></a>

## FVideoDecoderNVDECElectra::InternalDecoderCreate

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 552 · prototype

```
bool FVideoDecoderNVDECElectra::InternalDecoderCreate(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0463.md#sym-462153)

<a id="sym-462110"></a>

## FVideoDecoderNVDECElectra::InternalDecoderDestroy

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 553 · prototype

```
void FVideoDecoderNVDECElectra::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0463.md#sym-462154)

<a id="sym-462111"></a>

## FVideoDecoderNVDECElectra::InternalDecoderDrain

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 554 · prototype

```
bool FVideoDecoderNVDECElectra::InternalDecoderDrain(bool bInFlushOnly)
```

[Разбор связанной реализации](symbols-0463.md#sym-462155)

<a id="sym-462112"></a>

## FVideoDecoderNVDECElectra::ConvertDecoderOutput

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 587 · prototype

```
EConvertResult FVideoDecoderNVDECElectra::ConvertDecoderOutput(const FOutputInfo & InOutputInfo)
```

[Разбор связанной реализации](symbols-0463.md#sym-462161)

<a id="sym-462113"></a>

## FVideoDecoderNVDECElectra::ConvertDecodedImageToNV12orP010

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 588 · prototype

```
bool FVideoDecoderNVDECElectra::ConvertDecodedImageToNV12orP010(FVideoDecoderOutputNVDECElectra * InNewOutput,const FOutputInfo & InFormat,CUdeviceptr InDeviceSrcFrame,unsigned int InSrcPitch)
```

[Разбор связанной реализации](symbols-0463.md#sym-462163)

<a id="sym-462114"></a>

## FVideoDecoderNVDECElectra::HandleVideoSequenceFN

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 608 · function

```
int CUDAAPI FVideoDecoderNVDECElectra::HandleVideoSequenceFN(void * InUserData,CUVIDEOFORMAT * InVideoFormat)
```

AST · строки 608–609

```
609 Возвращает reinterpret_cast<FVideoDecoderNVDECElectra* >(InUserData)->HandleVideoSequence(InVideoFormat)
```

<a id="sym-462115"></a>

## FVideoDecoderNVDECElectra::HandlePictureDecodeFN

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 610 · function

```
int CUDAAPI FVideoDecoderNVDECElectra::HandlePictureDecodeFN(void * InUserData,CUVIDPICPARAMS * InPicParams)
```

AST · строки 610–611

```
611 Возвращает reinterpret_cast<FVideoDecoderNVDECElectra* >(InUserData)->HandlePictureDecode(InPicParams)
```

<a id="sym-462116"></a>

## FVideoDecoderNVDECElectra::HandlePictureDisplayFN

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 612 · function

```
int CUDAAPI FVideoDecoderNVDECElectra::HandlePictureDisplayFN(void * InUserData,CUVIDPARSERDISPINFO * InDispInfo)
```

AST · строки 612–613

```
613 Возвращает reinterpret_cast<FVideoDecoderNVDECElectra* >(InUserData)->HandlePictureDisplay(InDispInfo)
```

<a id="sym-462117"></a>

## FVideoDecoderNVDECElectra::HandleOperatingPointFN

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 614 · function

```
int CUDAAPI FVideoDecoderNVDECElectra::HandleOperatingPointFN(void * InUserData,CUVIDOPERATINGPOINTINFO * InOPInfo)
```

AST · строки 614–615

```
615 Возвращает reinterpret_cast<FVideoDecoderNVDECElectra* >(InUserData)->HandleOperatingPoint(InOPInfo)
```

<a id="sym-462118"></a>

## FVideoDecoderNVDECElectra::HandleSEIMessagesFN

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 616 · function

```
int CUDAAPI FVideoDecoderNVDECElectra::HandleSEIMessagesFN(void * InUserData,CUVIDSEIMESSAGEINFO * InSEIMessageInfo)
```

AST · строки 616–617

```
617 Возвращает reinterpret_cast<FVideoDecoderNVDECElectra* >(InUserData)->HandleSEIMessages(InSEIMessageInfo)
```

<a id="sym-462119"></a>

## FVideoDecoderNVDECElectra::HandleVideoSequence

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 618 · prototype

```
int FVideoDecoderNVDECElectra::HandleVideoSequence(CUVIDEOFORMAT * InVideoFormat)
```

[Разбор связанной реализации](symbols-0463.md#sym-462156)

<a id="sym-462120"></a>

## FVideoDecoderNVDECElectra::HandlePictureDecode

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 619 · prototype

```
int FVideoDecoderNVDECElectra::HandlePictureDecode(CUVIDPICPARAMS * InPicParams)
```

[Разбор связанной реализации](symbols-0463.md#sym-462157)

<a id="sym-462121"></a>

## FVideoDecoderNVDECElectra::HandlePictureDisplay

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 620 · prototype

```
int FVideoDecoderNVDECElectra::HandlePictureDisplay(CUVIDPARSERDISPINFO * InDispInfo)
```

[Разбор связанной реализации](symbols-0463.md#sym-462158)

<a id="sym-462122"></a>

## FVideoDecoderNVDECElectra::HandleOperatingPoint

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 621 · prototype

```
int FVideoDecoderNVDECElectra::HandleOperatingPoint(CUVIDOPERATINGPOINTINFO * InOPInfo)
```

[Разбор связанной реализации](symbols-0463.md#sym-462159)

<a id="sym-462123"></a>

## FVideoDecoderNVDECElectra::HandleSEIMessages

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 622 · prototype

```
int FVideoDecoderNVDECElectra::HandleSEIMessages(CUVIDSEIMESSAGEINFO * InSEIMessageInfo)
```

[Разбор связанной реализации](symbols-0463.md#sym-462160)

<a id="sym-462124"></a>

## FNVDECElectraFactory::~FNVDECElectraFactory

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 632 · function

```
FNVDECElectraFactory::~FNVDECElectraFactory()
```

AST · строки 632–633

```
633 Пустое тело функции.
```

<a id="sym-462125"></a>

## FNVDECElectraFactory::GetListOfFactories

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 634 · function

```
void FNVDECElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 634–637

```
636 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-462126"></a>

## FNVDECElectraFactory::GetConfigurationOptions

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 639 · function

```
void FNVDECElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderNVDECElectra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает FVideoDecoderNVDECElectra::GetConfigurationOptions(OutOptions)
```

<a id="sym-462127"></a>

## FNVDECElectraFactory::SupportsDecoding

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 644 · function

```
int32 FNVDECElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 644–784

```
646 Если (bDisableNVDEC)
648   Возвращает 0
650 Если (!CudaContext)
652   Возвращает 0
654 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
656   Возвращает 0
658 Объявляет — const Electra::FCodecTypeFormat::FVideo& vi = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
660 Объявляет — uint32 Width = vi.Width;
661 Объявляет — uint32 Height = vi.Height;
664 Объявляет — CUVIDDECODECAPS decCaps;
665 Вызывает FMemory::Memzero(decCaps)
666 Если (InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('a','v','c','1') || InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('a','v','c','3'))
669   Если (vi.Profile.Profile > 100)
671     Возвращает 0
673   Записывает в decCaps.eCodecType значение cudaVideoCodec_H264
674   Записывает в decCaps.eChromaFormat значение cudaVideoChromaFormat_420
675   Записывает в decCaps.nBitDepthMinus8 значение 0
677 Иначе
677   Если (InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('h','v','c','1') || InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('h','e','v','1'))
680     Если (vi.Profile.Profile != 1 && vi.Profile.Profile != 2)
682       Возвращает 0
685     Если (vi.Profile.Level > 180)
687       Возвращает 0
689     Если (vi.BitDepth > 10)
691       Возвращает 0
693     Записывает в decCaps.eCodecType значение cudaVideoCodec_HEVC
694     Записывает в decCaps.eChromaFormat значение cudaVideoChromaFormat_420
695     Записывает в decCaps.nBitDepthMinus8 значение vi.BitDepth ? vi.BitDepth - 8 : 0
697   Иначе
697     Если (InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('a','v','0','1'))
700       Если (vi.Profile.Profile > 0)
702         Возвращает 0
705       Если (vi.Profile.Level > 16)
707         Возвращает 0
709       Записывает в decCaps.eCodecType значение cudaVideoCodec_AV1
710       Записывает в decCaps.eChromaFormat значение cudaVideoChromaFormat_420
711       Записывает в decCaps.nBitDepthMinus8 значение vi.BitDepth ? vi.BitDepth - 8 : 0
713     Иначе
713       Если (InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('v','p','0','9'))
716         Если (!vi.OptColorInfo.IsSet())
718           Возвращает 0
721         Если (vi.OptColorInfo.GetValue().chromaSubsampling != 0 && vi.OptColorInfo.GetValue().chromaSubsampling != 1)
723           Возвращает 0
726         Если (vi.Profile.Profile != 0 && vi.Profile.Profile != 2)
728           Возвращает 0
730         Записывает в decCaps.eCodecType значение cudaVideoCodec_VP9
731         Записывает в decCaps.eChromaFormat значение cudaVideoChromaFormat_420
732         Записывает в decCaps.nBitDepthMinus8 значение vi.BitDepth ? vi.BitDepth - 8 : 0
734       Иначе
734         Если (InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('v','p','0','8'))
736           Записывает в decCaps.eCodecType значение cudaVideoCodec_VP8
737           Записывает в decCaps.eChromaFormat значение cudaVideoChromaFormat_420
738           Записывает в decCaps.nBitDepthMinus8 значение vi.BitDepth ? vi.BitDepth - 8 : 0
740         Иначе
742           Возвращает 0
746 Объявляет — CUresult Result = CUDA_SUCCESS;
747 Вызывает SupportedFormatsLock.Lock()
748 Объявляет — int32 FmtIdx = SupportedFormats.IndexOfByPredicate([&decCaps](const CUVIDDECODECAPS& InCaps) { return decCaps.eCodecType == InCaps.eCodecType && decCaps.eChromaFormat == InCaps.eChromaFormat && decCaps.nBitDepthMinus8 == InCaps.nBitDepthMinus8;});
749 Если (FmtIdx != INDEX_NONE)
751   Записывает в decCaps значение SupportedFormats[FmtIdx]
753 Иначе
755   Объявляет — INVDECMethods::FCUDAContextScope cs(CudaContext);
756   Записывает в Result значение INVDECMethods::Get()->cuvidGetDecoderCaps(&decCaps)
757   Если (Result == CUDA_SUCCESS)
759     Вызывает SupportedFormats.Emplace(decCaps)
762 Вызывает SupportedFormatsLock.Unlock()
764 Если (Result == CUDA_SUCCESS)
766   Если (decCaps.bIsSupported)
768     Если ((Width && (Width < decCaps.nMinWidth || Width > decCaps.nMaxWidth)) || (Height && (Height < decCaps.nMinHeight || Height > decCaps.nMaxHeight)) || ((Width >> 4) * (Height >> 4) > decCaps.nMaxMBCount))
772       Вызывает UE_LOGF(LogNVDECElectraDecoder, VeryVerbose, "NVDEC does not support decoding of \"%ls\" at %u*%u on your GPU", *InCodecFormat.RFC6381, Width, Height)
773       Возвращает 0
776     Возвращает 100
778   Иначе
780     Вызывает UE_LOGF(LogNVDECElectraDecoder, VeryVerbose, "NVDEC does not support decoding of \"%ls\" on your GPU", *InCodecFormat.RFC6381)
783 Возвращает 0
```

<a id="sym-462128"></a>

## FNVDECElectraFactory::SupportsDecoding::__anonff612fad0102

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 748 · function

```
FNVDECElectraFactory::SupportsDecoding::__anonff612fad0102(const CUVIDDECODECAPS& InCaps)
```

Лямбда AST · строки 748–748

```
748 Захват лямбды — [&decCaps]
748 Возвращает decCaps.eCodecType == InCaps.eCodecType && decCaps.eChromaFormat == InCaps.eChromaFormat && decCaps.nBitDepthMinus8 == InCaps.nBitDepthMinus8
```

<a id="sym-462129"></a>

## FNVDECElectraFactory::CreateDecoder

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 786 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FNVDECElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 786–794

```
788 Если (bDisableNVDEC)
790   Возвращает nullptr
792 Вызывает UE_LOGF(LogNVDECElectraDecoder, Verbose, "Created an NVDEC decoder.")
793 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderNVDECElectra, ESPMode::ThreadSafe>(CudaContext, InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-462130"></a>

## FNVDECElectraFactory::GetProviderInformation

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 797 · function

```
const IProviderInformation & FNVDECElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 797–798

```
798 Возвращает *this
```

<a id="sym-462131"></a>

## FNVDECElectraFactory::GetName

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 799 · function

```
FString FNVDECElectraFactory::GetName() const
```

AST · строки 799–800

```
800 Возвращает FString(TEXT("NVDEC"))
```

<a id="sym-462132"></a>

## FNVDECElectraFactory::GetVersion

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 801 · function

```
FString FNVDECElectraFactory::GetVersion() const
```

AST · строки 801–802

```
802 Возвращает (FString())
```

<a id="sym-462133"></a>

## FNVDECElectraFactory::GetImplementation

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 803 · function

```
FString FNVDECElectraFactory::GetImplementation() const
```

AST · строки 803–804

```
804 Возвращает (FString())
```

<a id="sym-462134"></a>

## FNVDECElectraFactory::GetVendor

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 805 · function

```
FString FNVDECElectraFactory::GetVendor() const
```

AST · строки 805–806

```
806 Возвращает (FString(TEXT("Nvidia")))
```

<a id="sym-462135"></a>

## FNVDECElectraFactory::SetCUDAContext

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 809 · function

```
void FNVDECElectraFactory::SetCUDAContext(CUcontext InContext)
```

Выполняет присваивание CudaContext из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 809–812

```
811 Записывает в CudaContext значение InContext
```

<a id="sym-462136"></a>

## FElectraMediaNVDECDecoder::Startup

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 828 · function

```
void FElectraMediaNVDECDecoder::Startup()
```

AST · строки 828–880

```
830 Ветка препроцессора — #if ELECTRA_DECODER_HAVE_NVDEC
832   Если (!IsRHIDeviceNVIDIA())
834     Вызывает UE_LOGF(LogNVDECElectraDecoder, Log, "RHI device is not from NVIDIA, cannot use NVDEC acceleration.")
835     Завершает вызов без значения
837   Объявляет — const TCHAR* const MinimumDriverVersion = TEXT("531.61");
838   Объявляет — const TCHAR* const DllName = TEXT("nvcuvid.dll");
840   Если (FDriverVersion(GRHIAdapterUserDriverVersion) < FDriverVersion(FString(MinimumDriverVersion)))
842     Вызывает UE_LOGF(LogNVDECElectraDecoder, Log, "Driver version %ls is older than minimum required %ls. Cannot use NVDEC acceleration, please update your drivers.", *GRHIAdapterUserDriverVersion, MinimumDriverVersion)
843     Завершает вызов без значения
845   Объявляет — void* DllHandle = FPlatformProcess::GetDllHandle(DllName);
846   Если (!DllHandle)
848     Вызывает UE_LOGF(LogNVDECElectraDecoder, Log, "Failed to get NVDEC DLL handle from %ls. Cannot use NVDEC acceleration", DllName)
849     Завершает вызов без значения
851   Если (!INVDECMethods::Initialize(DllHandle))
853     Вызывает UE_LOGF(LogNVDECElectraDecoder, Warning, "Failed to get all required NVDEC method pointers. Cannot use NVDEC acceleration")
854     Вызывает FPlatformProcess::FreeDllHandle(DllHandle)
855     Завершает вызов без значения
859   Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
860   Объявляет — FCUDAModule& CUDAModule = FModuleManager::LoadModuleChecked<FCUDAModule>(TEXT("CUDA"));
861   Если (CUDAModule.IsAvailable())
866     Вызывает CUDAModule.OnPostCUDAInit.AddLambda([]() { FCUDAModule& CUDAModule = FModuleManager::GetModuleChecked<FCUDAModule>(TEXT("CUDA")); FNVDECElectraFactory::Self = MakeShared<FNVDECElectraFactory, ESPMode::ThreadSafe>(); FNVDECElectraFactory::Self->SetCUDAContext(CUDAModule.GetCudaContext()); // Register as modular feature. IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FNVDECElectraFactory::Self.Get()); })
875   Иначе
877     Вызывает UE_LOGF(LogNVDECElectraDecoder, Log, "CUDA is not available, cannot use NVDEC acceleration")
```

<a id="sym-462137"></a>

## FElectraMediaNVDECDecoder::Startup::__anonff612fad0202

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 867 · function

```
FElectraMediaNVDECDecoder::Startup::__anonff612fad0202()
```

Лямбда AST · строки 867–873

```
866 Захват лямбды — []
868 Объявляет — FCUDAModule& CUDAModule = FModuleManager::GetModuleChecked<FCUDAModule>(TEXT("CUDA"));
869 Записывает в FNVDECElectraFactory::Self значение MakeShared<FNVDECElectraFactory, ESPMode::ThreadSafe>()
870 Вызывает FNVDECElectraFactory::Self->SetCUDAContext(CUDAModule.GetCudaContext())
872 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FNVDECElectraFactory::Self.Get())
```

<a id="sym-462138"></a>

## FElectraMediaNVDECDecoder::Shutdown

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 882 · function

```
void FElectraMediaNVDECDecoder::Shutdown()
```

AST · строки 882–896

```
884 Ветка препроцессора — #if ELECTRA_DECODER_HAVE_NVDEC
885   Если (FNVDECElectraFactory::Self.Get())
887     Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FNVDECElectraFactory::Self.Get())
888     Вызывает FNVDECElectraFactory::Self.Reset()
890   Объявляет — void* DllHandle = INVDECMethods::Destroy();
891   Если (DllHandle)
893     Вызывает FPlatformProcess::FreeDllHandle(DllHandle)
```

<a id="sym-462139"></a>

## FVideoDecoderNVDECElectra::FVideoDecoderNVDECElectra

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 903 · function

```
FVideoDecoderNVDECElectra::FVideoDecoderNVDECElectra(CUcontext InCudaContext,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 903–947

```
904 Инициализирует — : FNVDECMethods(InCudaContext) , InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
909 Выбор ветви — switch(InitialCodecFormat.FourCC)
911   Ветка ElectraDecodersUtil::Make4CC('a','v','c','1')
912   Ветка ElectraDecodersUtil::Make4CC('a','v','c','3')
914     Записывает в CodecName значение TEXT("AVC")
915     Выходит из ближайшего цикла или switch — break;
917   Ветка ElectraDecodersUtil::Make4CC('h','e','v','1')
918   Ветка ElectraDecodersUtil::Make4CC('h','v','c','1')
920     Записывает в CodecName значение TEXT("HEVC")
921     Выходит из ближайшего цикла или switch — break;
923   Ветка ElectraDecodersUtil::Make4CC('v','p','0','8')
925     Записывает в CodecName значение TEXT("VP8")
926     Выходит из ближайшего цикла или switch — break;
928   Ветка ElectraDecodersUtil::Make4CC('v','p','0','9')
930     Записывает в CodecName значение TEXT("VP9")
931     Выходит из ближайшего цикла или switch — break;
933   Ветка ElectraDecodersUtil::Make4CC('a','v','0','1')
935     Записывает в CodecName значение TEXT("AV1")
936     Выходит из ближайшего цикла или switch — break;
938   Ветка default
940     Записывает в CodecName значение TEXT("unknown")
941     Выходит из ближайшего цикла или switch — break;
944 Записывает в MaxWidth значение (uint32)Align(ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_width"), 1920), 16)
945 Записывает в MaxHeight значение (uint32)Align(ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_height"), 1080), 16)
946 Записывает в MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), 5)
```

<a id="sym-462140"></a>

## FVideoDecoderNVDECElectra::~FVideoDecoderNVDECElectra

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 950 · function

```
FVideoDecoderNVDECElectra::~FVideoDecoderNVDECElectra()
```

AST · строки 950–956

```
953 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
955 Вызывает Close()
```

<a id="sym-462141"></a>

## FVideoDecoderNVDECElectra::GetFeatures

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 958 · function

```
void FVideoDecoderNVDECElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 958–961

```
960 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-462142"></a>

## FVideoDecoderNVDECElectra::GetError

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 963 · function

```
IElectraDecoder::FError FVideoDecoderNVDECElectra::GetError() const
```

AST · строки 963–966

```
965 Возвращает LastError
```

<a id="sym-462143"></a>

## FVideoDecoderNVDECElectra::PostError

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 968 · function

```
bool FVideoDecoderNVDECElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 968–974

```
970 Записывает в LastError.Code значение Code
971 Записывает в LastError.SdkCode значение ApiReturnValue
972 Записывает в LastError.Message значение MoveTemp(Message)
973 Возвращает false
```

<a id="sym-462144"></a>

## FVideoDecoderNVDECElectra::Close

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 976 · function

```
void FVideoDecoderNVDECElectra::Close()
```

AST · строки 976–981

```
978 Вызывает ResetToCleanStart()
980 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-462145"></a>

## FVideoDecoderNVDECElectra::IsCompatibleWith

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 983 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderNVDECElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 983–990

```
985 Если (!Decoder.Parser)
987   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
989 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-462146"></a>

## FVideoDecoderNVDECElectra::ResetToCleanStart

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 992 · function

```
bool FVideoDecoderNVDECElectra::ResetToCleanStart()
```

AST · строки 992–1000

```
994 Вызывает InternalDecoderDestroy()
995 Вызывает InDecoderInput.Empty()
996 Вызывает PendingInput.Empty()
997 Вызывает PendingOutput.Empty()
998 Записывает в DecodeState значение EDecodeState::Decoding
999 Возвращает !LastError.IsSet()
```

<a id="sym-462147"></a>

## FVideoDecoderNVDECElectra::DecodeAccessUnit

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1002 · function

```
IElectraDecoder::EDecoderError FVideoDecoderNVDECElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 1002–1110

```
1005 Если (LastError.IsSet())
1007   Возвращает IElectraDecoder::EDecoderError::Error
1011 Если (DecodeState == EDecodeState::Draining)
1013   Возвращает IElectraDecoder::EDecoderError::EndOfData
1016 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1018   Если (D3D12ResourcePool.IsValid() && !D3D12ResourcePool->BufferAvailable())
1020     Возвращает IElectraDecoder::EDecoderError::NoBuffer
1025 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
1028 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
1030   Возвращает IElectraDecoder::EDecoderError::None
1035 Если (PendingOutput.Num() >= (int32)MaxOutputBuffers-1)
1037   Возвращает IElectraDecoder::EDecoderError::NoBuffer
1041 Если (!Decoder.Parser && !InternalDecoderCreate(InInputAccessUnit, InAdditionalOptions))
1043   Возвращает IElectraDecoder::EDecoderError::Error
1047 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
1049   Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
1050   Записывает в In->AdditionalOptions значение InAdditionalOptions
1051   Записывает в In->bDropOutput значение (InInputAccessUnit.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::DoNotOutput
1052   Записывает в In->AccessUnit значение InInputAccessUnit
1053   Записывает в In->AccessUnit.Data значение nullptr
1054   Записывает в In->AccessUnit.DataSize значение 0
1056   Объявляет — void* AUData = nullptr;
1057   Объявляет — uint32 AUSize = InInputAccessUnit.DataSize;
1060   Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
1062     Объявляет — TArray<uint8> CSD = ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("csd"));
1063     Если (CSD.Num())
1065       Обновляет AUSize операцией += с CSD.Num()
1066       Записывает в AUData значение FMemory::Malloc(AUSize)
1067       Если (!AUData)
1069         Вызывает PostError(-1, TEXT("Out of memory, failed to decode video decoder input"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
1070         Возвращает IElectraDecoder::EDecoderError::Error
1072       Вызывает FMemory::Memcpy(AUData, CSD.GetData(), CSD.Num())
1073       Вызывает FMemory::Memcpy(ElectraDecodersUtil::AdvancePointer(AUData, CSD.Num()), InInputAccessUnit.Data, InInputAccessUnit.DataSize)
1077   Вызывает InDecoderInput.Emplace(MoveTemp(In))
1078   Вызывает InDecoderInput.StableSort([](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& a, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& b) { return a->AccessUnit.PTS < b->AccessUnit.PTS; })
1082   Объявляет — CUVIDSOURCEDATAPACKET dp {};
1085   Записывает в dp.flags значение CUvideopacketflags::CUVID_PKT_TIMESTAMP | CUvideopacketflags::CUVID_PKT_ENDOFPICTURE
1086   Записывает в dp.payload_size значение AUSize
1087   Записывает в dp.payload значение reinterpret_cast<const unsigned char *>(AUData ? AUData : InInputAccessUnit.Data)
1088   Записывает в dp.timestamp значение InInputAccessUnit.PTS.GetTicks()
1089   Объявляет — CUresult Result = NVDECParseVideoData(Decoder.Parser, &dp);
1090   Если (AUData)
1092     Вызывает FMemory::Free(AUData)
1093     Записывает в AUData значение nullptr
1095   Если (LastError.IsSet())
1097     Возвращает IElectraDecoder::EDecoderError::Error
1099   Иначе
1099     Если (Result == CUDA_SUCCESS)
1101       Возвращает IElectraDecoder::EDecoderError::None
1103     Иначе
1105       Вызывает PostError(Result, TEXT("Failed to decode video decoder input"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
1106       Возвращает IElectraDecoder::EDecoderError::Error
1109 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-462148"></a>

## FVideoDecoderNVDECElectra::DecodeAccessUnit::__anonff612fad0302

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1079 · function

```
FVideoDecoderNVDECElectra::DecodeAccessUnit::__anonff612fad0302(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& a, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& b)
```

Лямбда AST · строки 1079–1081

```
1078 Захват лямбды — []
1080 Возвращает a->AccessUnit.PTS < b->AccessUnit.PTS
```

<a id="sym-462149"></a>

## FVideoDecoderNVDECElectra::SendEndOfData

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1113 · function

```
IElectraDecoder::EDecoderError FVideoDecoderNVDECElectra::SendEndOfData()
```

AST · строки 1113–1137

```
1116 Если (LastError.IsSet())
1118   Возвращает IElectraDecoder::EDecoderError::Error
1122 Если (DecodeState == EDecodeState::Draining)
1124   Возвращает IElectraDecoder::EDecoderError::EndOfData
1128 Если (Decoder.Parser)
1130   Записывает в DecodeState значение EDecodeState::Draining
1131   Если (!InternalDecoderDrain(false))
1133     Возвращает IElectraDecoder::EDecoderError::Error
1136 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-462150"></a>

## FVideoDecoderNVDECElectra::Flush

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1139 · function

```
IElectraDecoder::EDecoderError FVideoDecoderNVDECElectra::Flush()
```

AST · строки 1139–1152

```
1142 Если (LastError.IsSet())
1144   Возвращает IElectraDecoder::EDecoderError::Error
1146 Вызывает InternalDecoderDrain(true)
1147 Вызывает InDecoderInput.Empty()
1148 Вызывает PendingInput.Empty()
1149 Вызывает PendingOutput.Empty()
1150 Записывает в DecodeState значение EDecodeState::Decoding
1151 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-462151"></a>

## FVideoDecoderNVDECElectra::HaveOutput

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1154 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderNVDECElectra::HaveOutput()
```

AST · строки 1154–1180

```
1157 Если (LastError.IsSet())
1159   Возвращает IElectraDecoder::EOutputStatus::Error
1163 Если (!PendingOutput.IsEmpty())
1165   Возвращает IElectraDecoder::EOutputStatus::Available
1171 Если (DecodeState == EDecodeState::Draining)
1173   Вызывает InDecoderInput.Empty()
1174   Вызывает PendingInput.Empty()
1175   Записывает в DecodeState значение EDecodeState::Decoding
1176   Возвращает IElectraDecoder::EOutputStatus::EndOfData
1179 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-462152"></a>

## FVideoDecoderNVDECElectra::GetOutput

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1182 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderNVDECElectra::GetOutput()
```

AST · строки 1182–1192

```
1184 Вызывает check(!PendingOutput.IsEmpty())
1185 Объявляет — TSharedPtr<FVideoDecoderOutputNVDECElectra, ESPMode::ThreadSafe> Out;
1186 Если (PendingOutput.Num())
1188   Записывает в Out значение PendingOutput[0]
1189   Вызывает PendingOutput.RemoveAt(0)
1191 Возвращает Out
```

<a id="sym-462153"></a>

## FVideoDecoderNVDECElectra::InternalDecoderCreate

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1194 · function

```
bool FVideoDecoderNVDECElectra::InternalDecoderCreate(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 1194–1267

```
1196 Объявляет — CUVIDPARSERPARAMS pp {};
1197 Выбор ветви — switch(InitialCodecFormat.FourCC)
1199   Ветка ElectraDecodersUtil::Make4CC('a','v','c','1')
1200   Ветка ElectraDecodersUtil::Make4CC('a','v','c','3')
1202     Записывает в pp.CodecType значение cudaVideoCodec_H264
1203     Выходит из ближайшего цикла или switch — break;
1205   Ветка ElectraDecodersUtil::Make4CC('h','v','c','1')
1206   Ветка ElectraDecodersUtil::Make4CC('h','e','v','1')
1208     Записывает в pp.CodecType значение cudaVideoCodec_HEVC
1209     Выходит из ближайшего цикла или switch — break;
1211   Ветка ElectraDecodersUtil::Make4CC('v','p','0','8')
1213     Записывает в pp.CodecType значение cudaVideoCodec_VP8
1214     Выходит из ближайшего цикла или switch — break;
1216   Ветка ElectraDecodersUtil::Make4CC('v','p','0','9')
1218     Записывает в pp.CodecType значение cudaVideoCodec_VP9
1219     Выходит из ближайшего цикла или switch — break;
1221   Ветка ElectraDecodersUtil::Make4CC('a','v','0','1')
1223     Записывает в pp.CodecType значение cudaVideoCodec_AV1
1224     Записывает в pp.bAnnexb значение 0
1225     Записывает в pp.pfnGetOperatingPoint значение HandleOperatingPointFN
1226     Выходит из ближайшего цикла или switch — break;
1228   Ветка default
1230     Возвращает PostError(0, TEXT("Failed to create decoder, unhandled 4CC"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1234 Объявляет — CUresult Result;
1236 Записывает в Result значение NVDECCtxLockCreate(&Decoder.ContextLock)
1237 Если (Result != CUDA_SUCCESS)
1239   Возвращает PostError(Result, TEXT("Failed to create decoder, could not create lock"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1242 Ветка препроцессора — #if USE_CUDA_STREAM
1243   Объявляет — FScopedContext sc(this);
1244   Записывает в Result значение FCUDAModule::CUDA().cuStreamCreate(&Decoder.CuvidStream, CU_STREAM_DEFAULT)
1245   Если (Result != CUDA_SUCCESS)
1247     Возвращает PostError(Result, TEXT("Failed to create decoder, could not create stream"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1249   Вызывает sc.Release()
1254 Записывает в pp.ulMaxNumDecodeSurfaces значение 1
1255 Записывает в pp.ulMaxDisplayDelay значение 1
1256 Записывает в pp.pUserData значение this
1257 Записывает в pp.pfnSequenceCallback значение HandleVideoSequenceFN
1258 Записывает в pp.pfnDecodePicture значение HandlePictureDecodeFN
1259 Записывает в pp.pfnDisplayPicture значение HandlePictureDisplayFN
1260 Записывает в Result значение NVDECCreateVideoParser(&Decoder.Parser, &pp)
1261 Если (Result != CUDA_SUCCESS)
1263   Возвращает PostError(Result, TEXT("Failed to create decoder, could not create parser"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1266 Возвращает true
```

<a id="sym-462154"></a>

## FVideoDecoderNVDECElectra::InternalDecoderDestroy

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1269 · function

```
void FVideoDecoderNVDECElectra::InternalDecoderDestroy()
```

AST · строки 1269–1294

```
1271 Если (Decoder.Decoder)
1273   Вызывает NVDECDestroyDecoder(Decoder.Decoder)
1274   Записывает в Decoder.Decoder значение nullptr
1276 Если (Decoder.Parser)
1278   Вызывает NVDECDestroyVideoParser(Decoder.Parser)
1279   Записывает в Decoder.Parser значение nullptr
1281 Если (Decoder.CuvidStream)
1283   Объявляет — FScopedContext sc(this);
1284   Вызывает FCUDAModule::CUDA().cuStreamDestroy(Decoder.CuvidStream)
1285   Записывает в Decoder.CuvidStream значение nullptr
1287 Если (Decoder.ContextLock)
1289   Вызывает NVDECCtxLockDestroy(Decoder.ContextLock)
1290   Записывает в Decoder.ContextLock значение nullptr
1292 Вызывает FMemory::Memzero(Decoder.CreateInfo)
1293 Вызывает FMemory::Memzero(Decoder.CurrentFormat)
```

<a id="sym-462155"></a>

## FVideoDecoderNVDECElectra::InternalDecoderDrain

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1296 · function

```
bool FVideoDecoderNVDECElectra::InternalDecoderDrain(bool bInFlushOnly)
```

AST · строки 1296–1311

```
1298 Если (Decoder.Parser)
1300   Объявляет — CUVIDSOURCEDATAPACKET dp {};
1301   Записывает в dp.flags значение CUvideopacketflags::CUVID_PKT_ENDOFSTREAM | CUvideopacketflags::CUVID_PKT_NOTIFY_EOS
1302   Записывает в bFlushOutput значение bInFlushOnly
1303   Объявляет — CUresult Result = NVDECParseVideoData(Decoder.Parser, &dp);
1304   Записывает в bFlushOutput значение false
1305   Если (Result != CUDA_SUCCESS)
1307     Возвращает PostError(Result, TEXT("Failed to send EOS packet"), ERRCODE_INTERNAL_FAILED_TO_FLUSH_DECODER)
1310 Возвращает true
```

<a id="sym-462156"></a>

## FVideoDecoderNVDECElectra::HandleVideoSequence

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1314 · function

```
int FVideoDecoderNVDECElectra::HandleVideoSequence(CUVIDEOFORMAT * InVideoFormat)
```

AST · строки 1314–1448

```
1318 Объявляет — CUVIDDECODECAPS DecodeCaps {};
1319 Записывает в DecodeCaps.eCodecType значение InVideoFormat->codec
1320 Записывает в DecodeCaps.eChromaFormat значение InVideoFormat->chroma_format
1321 Записывает в DecodeCaps.nBitDepthMinus8 значение InVideoFormat->bit_depth_luma_minus8
1322 Объявляет — CUresult Result = NVDECGetDecoderCaps(&DecodeCaps);
1323 Если (Result != CUDA_SUCCESS || !DecodeCaps.bIsSupported)
1325   Вызывает PostError(Result, TEXT("Codec not supported on this GPU"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1326   Возвращает 0
1328 Если ((InVideoFormat->coded_width < DecodeCaps.nMinWidth) || (InVideoFormat->coded_height < DecodeCaps.nMinHeight))
1330   Вызывает PostError(Result, FString::Printf(TEXT("Resolution of %ux%u is less than minimum resolution of %ux%u required by this GPU"), InVideoFormat->coded_width, InVideoFormat->coded_height, DecodeCaps.nMinWidth, DecodeCaps.nMinHeight), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1331   Возвращает 0
1333 Если ((InVideoFormat->coded_width > DecodeCaps.nMaxWidth) || (InVideoFormat->coded_height > DecodeCaps.nMaxHeight))
1335   Вызывает PostError(Result, FString::Printf(TEXT("Resolution of %ux%u exceeds max resolution of %ux%u supported by this GPU"), InVideoFormat->coded_width, InVideoFormat->coded_height, DecodeCaps.nMaxWidth, DecodeCaps.nMaxHeight), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1336   Возвращает 0
1338 Если ((InVideoFormat->coded_width >> 4) * (InVideoFormat->coded_height >> 4) > DecodeCaps.nMaxMBCount)
1340   Вызывает PostError(Result, FString::Printf(TEXT("Exceeding max macroblock count of %u supported by this GPU"), DecodeCaps.nMaxMBCount), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1341   Возвращает 0
1343 Если (InVideoFormat->bit_depth_luma_minus8 == 0 && (DecodeCaps.nOutputFormatMask & (1 << cudaVideoSurfaceFormat_NV12)) == 0)
1345   Вызывает PostError(Result, FString::Printf(TEXT("NV12 output format for 8 bit content is not supported by this GPU")), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1346   Возвращает 0
1348 Если (InVideoFormat->bit_depth_luma_minus8 > 0 && (DecodeCaps.nOutputFormatMask & (1 << cudaVideoSurfaceFormat_P016)) == 0)
1350   Вызывает PostError(Result, FString::Printf(TEXT("P016 output format for 10/12 bit content is not supported by this GPU")), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1351   Возвращает 0
1355 Если (Decoder.Decoder)
1368   Если (Decoder.CurrentFormat.bit_depth_luma_minus8 != InVideoFormat->bit_depth_luma_minus8 || Decoder.CurrentFormat.bit_depth_chroma_minus8 != InVideoFormat->bit_depth_chroma_minus8 || Decoder.CurrentFormat.chroma_format != InVideoFormat->chroma_format)
1373     Записывает в Result значение NVDECDestroyDecoder(Decoder.Decoder)
1374     Записывает в Decoder.Decoder значение nullptr
1376   Иначе
1378     Объявляет — bool bResolutionsChanged = Decoder.CurrentFormat.coded_width != InVideoFormat->coded_width || Decoder.CurrentFormat.coded_height != InVideoFormat->coded_height;
1383     Объявляет — bool bDPBSizeChanged = Decoder.CurrentFormat.min_num_decode_surfaces < InVideoFormat->min_num_decode_surfaces;
1384     Объявляет — bool bReconfNeeded = bResolutionsChanged || bDPBSizeChanged;
1385     Если (bReconfNeeded)
1387       Объявляет — CUVIDRECONFIGUREDECODERINFO rp {};
1388       Записывает в rp.ulWidth значение InVideoFormat->coded_width
1389       Записывает в rp.ulHeight значение InVideoFormat->coded_height
1390       Записывает в rp.ulTargetWidth значение InVideoFormat->coded_width
1391       Записывает в rp.ulTargetHeight значение InVideoFormat->coded_height
1392       Записывает в rp.ulNumDecodeSurfaces значение bDPBSizeChanged ? InVideoFormat->min_num_decode_surfaces : Decoder.CurrentFormat.min_num_decode_surfaces
1394       Записывает в Result значение NVDECReconfigureDecoder(Decoder.Decoder, &rp)
1395       Если (Result == CUDA_SUCCESS)
1397         Записывает в Decoder.CurrentFormat значение *InVideoFormat
1398         Возвращает InVideoFormat->min_num_decode_surfaces
1400       Иначе
1402         Вызывает PostError(Result, FString::Printf(TEXT("Failed to reconfigure decoder on mid-stream resolution change!")), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
1403         Возвращает 0
1406     Иначе
1409       Записывает в Decoder.CurrentFormat значение *InVideoFormat
1410       Возвращает 1
1414 Записывает в Decoder.CurrentFormat значение *InVideoFormat
1417 Если (Decoder.Decoder == nullptr)
1419   Операция — CUVIDDECODECREATEINFO& ci(Decoder.CreateInfo)
1420   Вызывает FMemory::Memzero(ci)
1421   Записывает в ci.ulWidth значение InVideoFormat->coded_width
1422   Записывает в ci.ulHeight значение InVideoFormat->coded_height
1423   Записывает в ci.ulNumDecodeSurfaces значение InVideoFormat->min_num_decode_surfaces
1424   Записывает в ci.CodecType значение InVideoFormat->codec
1425   Записывает в ci.ChromaFormat значение InVideoFormat->chroma_format
1426   Записывает в ci.ulCreationFlags значение cudaVideoCreateFlags::cudaVideoCreate_PreferCUVID
1427   Записывает в ci.bitDepthMinus8 значение InVideoFormat->bit_depth_luma_minus8
1428   Записывает в ci.ulMaxWidth значение MaxWidth
1429   Записывает в ci.ulMaxHeight значение MaxHeight
1430   Записывает в ci.OutputFormat значение InVideoFormat->bit_depth_luma_minus8 ? cudaVideoSurfaceFormat_P016 : cudaVideoSurfaceFormat_NV12
1431   Записывает в ci.DeinterlaceMode значение cudaVideoDeinterlaceMode::cudaVideoDeinterlaceMode_Weave
1432   Записывает в ci.ulTargetWidth значение InVideoFormat->coded_width
1433   Записывает в ci.ulTargetHeight значение InVideoFormat->coded_height
1434   Записывает в ci.ulNumOutputSurfaces значение 1
1435   Записывает в ci.vidLock значение Decoder.ContextLock
1436   Записывает в Result значение NVDECCreateDecoder(&Decoder.Decoder, &ci)
1437   Если (Result == CUDA_SUCCESS)
1439     Возвращает InVideoFormat->min_num_decode_surfaces
1441   Иначе
1443     Вызывает PostError(Result, FString::Printf(TEXT("Failed to create decoder")), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1444     Возвращает 0
1447 Возвращает 0
```

<a id="sym-462157"></a>

## FVideoDecoderNVDECElectra::HandlePictureDecode

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1450 · function

```
int FVideoDecoderNVDECElectra::HandlePictureDecode(CUVIDPICPARAMS * InPicParams)
```

AST · строки 1450–1466

```
1452 Вызывает check(DecodeState != EDecodeState::Draining)
1454 Объявляет — CUresult Result = NVDECDecodePicture(Decoder.Decoder, InPicParams);
1455 Если (Result == CUDA_SUCCESS)
1458   Объявляет — FPendingInput pi;
1459   Записывает в pi.Format значение Decoder.CurrentFormat
1460   Записывает в pi.PicParams значение *InPicParams
1461   Вызывает PendingInput.Add(InPicParams->CurrPicIdx, MoveTemp(pi))
1462   Возвращает 1
1464 Вызывает PostError(Result, FString::Printf(TEXT("Failed to decode frame")), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
1465 Возвращает 0
```

<a id="sym-462158"></a>

## FVideoDecoderNVDECElectra::HandlePictureDisplay

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1468 · function

```
int FVideoDecoderNVDECElectra::HandlePictureDisplay(CUVIDPARSERDISPINFO * InDispInfo)
```

AST · строки 1468–1496

```
1471 Если (InDispInfo == nullptr)
1473   Возвращает 1
1475 Иначе
1475   Если (bFlushOutput)
1477     Вызывает PendingInput.Remove(InDispInfo->picture_index)
1478     Возвращает 1
1480   Иначе
1482     Объявляет — FPendingInput pi;
1483     Если (!PendingInput.RemoveAndCopyValue(InDispInfo->picture_index, pi))
1485       Вызывает PostError(0, FString::Printf(TEXT("Picture for display not found in pending input")), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
1486       Возвращает 0
1488     Объявляет — FOutputInfo po;
1489     Записывает в po.Format значение pi.Format
1490     Записывает в po.PicParams значение pi.PicParams
1491     Записывает в po.DispInfo значение *InDispInfo
1492     Записывает в po.CreateInfo значение Decoder.CreateInfo
1493     Объявляет — EConvertResult Result = ConvertDecoderOutput(po);
1494     Возвращает Result == EConvertResult::Failure ? 0 : 1
```

<a id="sym-462159"></a>

## FVideoDecoderNVDECElectra::HandleOperatingPoint

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1498 · function

```
int FVideoDecoderNVDECElectra::HandleOperatingPoint(CUVIDOPERATINGPOINTINFO * InOPInfo)
```

AST · строки 1498–1501

```
1500 Возвращает 0
```

<a id="sym-462160"></a>

## FVideoDecoderNVDECElectra::HandleSEIMessages

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1503 · function

```
int FVideoDecoderNVDECElectra::HandleSEIMessages(CUVIDSEIMESSAGEINFO * InSEIMessageInfo)
```

AST · строки 1503–1506

```
1505 Возвращает 0
```

<a id="sym-462161"></a>

## FVideoDecoderNVDECElectra::ConvertDecoderOutput

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1509 · function

```
FVideoDecoderNVDECElectra::EConvertResult FVideoDecoderNVDECElectra::ConvertDecoderOutput(const FOutputInfo & InOutputInfo)
```

AST · строки 1509–1622

```
1511 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraDecoder_ConvertOutputNVDEC)
1515 Объявляет — CUVIDGETDECODESTATUS DecodeStatus { };
1516 Объявляет — CUresult Result = NVDECGetDecodeStatus(Decoder.Decoder, InOutputInfo.DispInfo.picture_index, &DecodeStatus);
1517 Если (Result == CUDA_SUCCESS && DecodeStatus.decodeStatus == cuvidDecodeStatus_Invalid)
1519   Вызывает PostError(Result, TEXT("Got invalid decode status!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1520   Возвращает EConvertResult::Failure
1524 Объявляет — FTimespan FramePTS((int64)InOutputInfo.DispInfo.timestamp);
1525 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
1526 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
1528   Если (InDecoderInput[nInDec]->AccessUnit.PTS == FramePTS)
1530     Записывает в In значение InDecoderInput[nInDec]
1531     Вызывает InDecoderInput.RemoveAt(nInDec)
1532     Выходит из ближайшего цикла или switch — break;
1535 Если (!In.IsValid())
1539   Если (InitialCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('v','p','0','9'))
1542     Возвращает EConvertResult::Success
1544   Иначе
1546     Вызывает PostError(0, TEXT("There is no matching decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1547     Возвращает EConvertResult::Failure
1551 Если (DecodeState != EDecodeState::Draining)
1553   Обновляет FramePTS операцией -= с FTimespan::FromSeconds(1.0)
1554   Вызывает InDecoderInput.RemoveAll([&](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e) { return e->AccessUnit.PTS < FramePTS; })
1561 Если (In->bDropOutput)
1563   Возвращает EConvertResult::Success
1566 Объявляет — TSharedPtr<FVideoDecoderOutputNVDECElectra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputNVDECElectra>();
1567 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
1568 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
1569 Записывает в NewOutput->Width значение InOutputInfo.Format.display_area.right - InOutputInfo.Format.display_area.left
1570 Записывает в NewOutput->Height значение InOutputInfo.Format.display_area.bottom - InOutputInfo.Format.display_area.top
1571 Записывает в NewOutput->NumBits значение InOutputInfo.Format.bit_depth_luma_minus8 + 8
1572 Записывает в NewOutput->AspectW значение InOutputInfo.Format.display_aspect_ratio.x
1573 Записывает в NewOutput->AspectH значение InOutputInfo.Format.display_aspect_ratio.y
1574 Записывает в NewOutput->Codec4CC значение InitialCodecFormat.FourCC
1577 Объявляет — CUVIDPROCPARAMS videoProcessingParameters {};
1578 Записывает в videoProcessingParameters.progressive_frame значение InOutputInfo.DispInfo.progressive_frame
1579 Записывает в videoProcessingParameters.second_field значение InOutputInfo.DispInfo.repeat_first_field + 1
1580 Записывает в videoProcessingParameters.top_field_first значение InOutputInfo.DispInfo.top_field_first
1581 Записывает в videoProcessingParameters.unpaired_field значение InOutputInfo.DispInfo.repeat_first_field < 0
1582 Записывает в videoProcessingParameters.output_stream значение Decoder.CuvidStream
1584 Объявляет — FScopedContext sc(this);
1586 Объявляет — CUdeviceptr dpSrcFrame = 0;
1587 Объявляет — unsigned int nSrcPitch = 0;
1588 Записывает в Result значение NVDECMapVideoFrame(Decoder.Decoder, InOutputInfo.DispInfo.picture_index, &dpSrcFrame, &nSrcPitch, &videoProcessingParameters)
1589 Если (Result != CUDA_SUCCESS)
1591   Вызывает PostError(Result, TEXT("Failed to map video frame (cuvidMapVideoFrame)!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1592   Возвращает EConvertResult::Failure
1594 Объявляет — bool bConvOk = ConvertDecodedImageToNV12orP010(NewOutput.Get(), InOutputInfo, dpSrcFrame, nSrcPitch);
1595 Вызывает NVDECUnmapVideoFrame(Decoder.Decoder, dpSrcFrame)
1596 Вызывает sc.Release()
1597 Если (!bConvOk)
1600   Возвращает EConvertResult::Failure
1603 Вызывает NewOutput->ExtraValues.Emplace(TEXT("pixfmt"), FVariant((int64)(NewOutput->NumBits == 8 ? EPixelFormat::PF_NV12 : EPixelFormat::PF_P010)))
1604 Вызывает NewOutput->ExtraValues.Emplace(TEXT("pixenc"), FVariant((int64)EElectraTextureSamplePixelEncoding::Native))
1618 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("nvdec")))
1619 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(CodecName))
1620 Вызывает PendingOutput.Emplace(MoveTemp(NewOutput))
1621 Возвращает EConvertResult::Success
```

<a id="sym-462162"></a>

## FVideoDecoderNVDECElectra::ConvertDecoderOutput::__anonff612fad0402

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1555 · function

```
FVideoDecoderNVDECElectra::ConvertDecoderOutput::__anonff612fad0402(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e)
```

Лямбда AST · строки 1555–1557

```
1554 Захват лямбды — [&]
1556 Возвращает e->AccessUnit.PTS < FramePTS
```

<a id="sym-462163"></a>

## FVideoDecoderNVDECElectra::ConvertDecodedImageToNV12orP010

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.cpp, строка 1624 · function

```
bool FVideoDecoderNVDECElectra::ConvertDecodedImageToNV12orP010(FVideoDecoderOutputNVDECElectra * InNewOutput,const FOutputInfo & InFormat,CUdeviceptr InDeviceSrcFrame,unsigned int InSrcPitch)
```

AST с фрагментами · строки 1624–1766

```
1627 Если (InFormat.CreateInfo.OutputFormat != cudaVideoSurfaceFormat_NV12 && InFormat.CreateInfo.OutputFormat != cudaVideoSurfaceFormat_P016)
1629   Вызывает PostError(0, FString::Printf(TEXT("Unsupported decoded image format (%d)"), InFormat.CreateInfo.OutputFormat), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1630   Возвращает false
1633 Объявляет — void* PlatformDevice = nullptr;
1634 Объявляет — int32 PlatformDeviceVersion = 0;
1635 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1636   Вызывает FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&PlatformDevice, &PlatformDeviceVersion)
1638 Объявляет — bool bUseGPUBuffers = (PlatformDevice && PlatformDeviceVersion >= 12000);
1640 Объявляет — int32 BytesPerPixel = 1;
1641 Если (InFormat.CreateInfo.OutputFormat == cudaVideoSurfaceFormat_NV12)
1643   Записывает в InNewOutput->NumBuffers значение 1
1644   Записывает в InNewOutput->ColorBufferFormat значение EPixelFormat::PF_NV12
1645   Записывает в InNewOutput->ColorBufferEncoding значение EElectraTextureSamplePixelEncoding::Native
1646   Записывает в InNewOutput->DecodedWidth значение InNewOutput->Width
1647   Записывает в InNewOutput->DecodedHeight значение bUseGPUBuffers ? InNewOutput->Height : (InNewOutput->Height * 3 / 2)
1649 Иначе
1649   Если (InFormat.CreateInfo.OutputFormat == cudaVideoSurfaceFormat_P016)
1651     Записывает в InNewOutput->NumBuffers значение 1
1652     Записывает в InNewOutput->ColorBufferFormat значение EPixelFormat::PF_P010
1653     Записывает в InNewOutput->ColorBufferEncoding значение EElectraTextureSamplePixelEncoding::Native
1654     Записывает в InNewOutput->DecodedWidth значение InNewOutput->Width
1655     Записывает в InNewOutput->DecodedHeight значение bUseGPUBuffers ? InNewOutput->Height : (InNewOutput->Height * 3 / 2)
1656     Записывает в BytesPerPixel значение 2
1659 Объявляет — const int32 w = InNewOutput->Width;
1660 Объявляет — const int32 h = InNewOutput->Height;
1661 Объявляет — const int32 aw = Align(w, 2);
1662 Объявляет — const int32 ah = Align(h, 2);
1664 Объявляет — uint8* DstY = nullptr;
1665 Объявляет — uint8* DstUV = nullptr;
1666 Объявляет — uint32 DstPitch = 0;
1668 Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe>& OutCPUBuffer = InNewOutput->ColorBuffer;
1669 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1670   Если (!bUseGPUBuffers)
1673     Объявляет — uint32 Pitch = aw * BytesPerPixel;
1674     Объявляет — int32 AllocSize = Pitch * (ah * 3 / 2);
1676     Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1677       Записывает в InNewOutput->GPUBuffer.Resource значение nullptr
1678       Записывает в InNewOutput->GPUBuffer.Fence значение nullptr
1681     Записывает в OutCPUBuffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
1682     Вызывает OutCPUBuffer->AddUninitialized(AllocSize)
1683     Записывает в DstY значение OutCPUBuffer->GetData()
1684     Записывает в DstUV значение DstY + Pitch * ah
1685     Записывает в DstPitch значение Pitch
1687   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1688     Операция — else { TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice))
1691     Объявляет — HRESULT Result;
1692     Объявляет — FString ResultMsg;
1694     Вызывает OutCPUBuffer.Reset()
1695     Записывает в InNewOutput->GPUBuffer.Resource значение nullptr
1698     Если (!D3D12ResourcePool)
1700       Записывает в D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers + kElectraDecoderPipelineExtraFrames, MaxWidth, MaxHeight * 3 / 2, BytesPerPixel)
1704     Объявляет — uint32 BufferPitch;
1705     Если (D3D12ResourcePool->AllocateOutputDataAsBuffer(Result, ResultMsg, InNewOutput->GPUBuffer, BufferPitch))
1708       Записывает в InNewOutput->ColorPitch значение BufferPitch
1711       Записывает в Result значение InNewOutput->GPUBuffer.Resource->Map(0, nullptr, (void**)&DstY)
1712       Если (FAILED(Result))
1714         Возвращает false
1716       Записывает в DstUV значение DstY + BufferPitch * ah
1717       Записывает в DstPitch значение BufferPitch
1719     Иначе
1721       Возвращает false
1723     Фрагмент с неоднозначным синтаксисом — }
1726   Записывает в InNewOutput->ColorPitch значение DstPitch
1729   Объявляет — CUDA_MEMCPY2D m { };
1730   Записывает в m.srcMemoryType значение CU_MEMORYTYPE_DEVICE
1731   Записывает в m.srcDevice значение InDeviceSrcFrame
1732   Записывает в m.srcPitch значение InSrcPitch
1733   Записывает в m.dstMemoryType значение CU_MEMORYTYPE_HOST
1734   Записывает в m.dstHost значение DstY
1735   Записывает в m.dstPitch значение DstPitch
1736   Записывает в m.WidthInBytes значение aw * BytesPerPixel
1737   Записывает в m.Height значение ah
1739   Объявляет — CUresult Result;
1740   Записывает в Result значение Decoder.CuvidStream ? FCUDAModule::CUDA().cuMemcpy2DAsync(&m, Decoder.CuvidStream) : FCUDAModule::CUDA().cuMemcpy2D(&m)
1741   Вызывает check(Result == CUDA_SUCCESS)
1745   Записывает в m.srcDevice значение (CUdeviceptr)((uint8_t *)InDeviceSrcFrame + m.srcPitch * InFormat.Format.coded_height)
1746   Записывает в m.dstHost значение DstY + m.dstPitch * ah
1747   Записывает в m.Height значение ah / 2
1748   Записывает в Result значение Decoder.CuvidStream ? FCUDAModule::CUDA().cuMemcpy2DAsync(&m, Decoder.CuvidStream) : FCUDAModule::CUDA().cuMemcpy2D(&m)
1749   Вызывает check(Result == CUDA_SUCCESS)
1751   Если (Decoder.CuvidStream)
1753     Записывает в Result значение FCUDAModule::CUDA().cuStreamSynchronize(Decoder.CuvidStream)
1754     Вызывает check(Result == CUDA_SUCCESS)
1758   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1759     Если (InNewOutput->GPUBuffer.Resource.IsValid())
1761       Вызывает InNewOutput->GPUBuffer.Resource->Unmap(0, nullptr)
1762       Вызывает InNewOutput->GPUBuffer.Fence->Signal(InNewOutput->GPUBuffer.FenceValue)
1765   Возвращает true
```

<a id="sym-462164"></a>

## FElectraMediaNVDECDecoder::Startup

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.h, строка 11 · prototype

```
void FElectraMediaNVDECDecoder::Startup()
```

[Разбор связанной реализации](symbols-0463.md#sym-462136)

<a id="sym-462165"></a>

## FElectraMediaNVDECDecoder::Shutdown

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.h, строка 12 · prototype

```
void FElectraMediaNVDECDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0463.md#sym-462138)

<a id="sym-462166"></a>

## FElectraMediaNVDECDecoder::CreateFactory

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDEC/ElectraMediaNVDEC.h, строка 13 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaNVDECDecoder::CreateFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-462167"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDECElectraModule.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogNVDECElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-462168"></a>

## FNVDECElectraDecoderModule::StartupModule

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDECElectraModule.cpp, строка 27 · function

```
void FNVDECElectraDecoderModule::StartupModule()
```

AST · строки 27–52

```
29 Ветка препроцессора — #if ENABLE_ELECTRA_NVDEC
31   Если (!FApp::CanEverRender())
33     Завершает вызов без значения
37   Выбор ветви — switch(GDynamicRHI->GetInterfaceType())
39     Ветка ERHIInterfaceType::D3D12
41       Вызывает FElectraMediaNVDECDecoder::Startup()
42       Записывает в bIsInitialized значение true
43       Выходит из ближайшего цикла или switch — break;
45     Ветка default
47       Вызывает UE_LOGF(LogNVDECElectraDecoder, Log, "NVDEC Electra decoder requires D3D12. Plugin will not be used.")
48       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-462169"></a>

## FNVDECElectraDecoderModule::ShutdownModule

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDECElectraModule.cpp, строка 54 · function

```
void FNVDECElectraDecoderModule::ShutdownModule()
```

AST · строки 54–63

```
56 Ветка препроцессора — #if ENABLE_ELECTRA_NVDEC
57   Если (bIsInitialized)
59     Вызывает FElectraMediaNVDECDecoder::Shutdown()
60     Записывает в bIsInitialized значение false
```

<a id="sym-462170"></a>

## FNVDECElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDECElectraModule.cpp, строка 65 · function

```
bool FNVDECElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-462171"></a>

## IMPLEMENT_MODULE

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDECElectraModule.cpp, строка 74 · prototype

```
IMPLEMENT_MODULE(FNVDECElectraDecoderModule,NVDECElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-462172"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/NVDECElectra/Source/NVDECElectra/Private/NVDECElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNVDECElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-462173"></a>

## FElectraAudioDecoderOutputOpus_Common::~FElectraAudioDecoderOutputOpus_Common

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 34 · function

```
FElectraAudioDecoderOutputOpus_Common::~FElectraAudioDecoderOutputOpus_Common()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FMemory::Free(Buffer)
```

<a id="sym-462174"></a>

## FElectraAudioDecoderOutputOpus_Common::GetPTS

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 39 · function

```
FTimespan FElectraAudioDecoderOutputOpus_Common::GetPTS() const
```

AST · строки 39–42

```
41 Возвращает PTS
```

<a id="sym-462175"></a>

## FElectraAudioDecoderOutputOpus_Common::GetUserValue

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 43 · function

```
uint64 FElectraAudioDecoderOutputOpus_Common::GetUserValue() const
```

AST · строки 43–46

```
45 Возвращает UserValue
```

<a id="sym-462176"></a>

## FElectraAudioDecoderOutputOpus_Common::GetNumChannels

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 48 · function

```
int32 FElectraAudioDecoderOutputOpus_Common::GetNumChannels() const
```

AST · строки 48–51

```
50 Возвращает NumChannels
```

<a id="sym-462177"></a>

## FElectraAudioDecoderOutputOpus_Common::GetSampleRate

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 52 · function

```
int32 FElectraAudioDecoderOutputOpus_Common::GetSampleRate() const
```

AST · строки 52–55

```
54 Возвращает SampleRate
```

<a id="sym-462178"></a>

## FElectraAudioDecoderOutputOpus_Common::GetNumFrames

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 56 · function

```
int32 FElectraAudioDecoderOutputOpus_Common::GetNumFrames() const
```

AST · строки 56–59

```
58 Возвращает NumFrames - PreSkip
```

<a id="sym-462179"></a>

## FElectraAudioDecoderOutputOpus_Common::IsInterleaved

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 60 · function

```
bool FElectraAudioDecoderOutputOpus_Common::IsInterleaved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-462180"></a>

## FElectraAudioDecoderOutputOpus_Common::GetChannelPosition

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 64 · function

```
EChannelPosition FElectraAudioDecoderOutputOpus_Common::GetChannelPosition(int32 InChannelNumber) const
```

AST · строки 64–67

```
66 Возвращает InChannelNumber >= 0 && InChannelNumber < ChannelPositions.Num() ? ChannelPositions[InChannelNumber] : EChannelPosition::Invalid
```

<a id="sym-462181"></a>

## FElectraAudioDecoderOutputOpus_Common::GetSampleFormat

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 68 · function

```
ESampleFormat FElectraAudioDecoderOutputOpus_Common::GetSampleFormat() const
```

AST · строки 68–71

```
70 Возвращает ESampleFormat::Float
```

<a id="sym-462182"></a>

## FElectraAudioDecoderOutputOpus_Common::GetBytesPerSample

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 72 · function

```
int32 FElectraAudioDecoderOutputOpus_Common::GetBytesPerSample() const
```

Возвращает результат sizeof с аргументами float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает sizeof(float)
```

<a id="sym-462183"></a>

## FElectraAudioDecoderOutputOpus_Common::GetBytesPerFrame

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 76 · function

```
int32 FElectraAudioDecoderOutputOpus_Common::GetBytesPerFrame() const
```

AST · строки 76–79

```
78 Возвращает GetBytesPerSample() * GetNumChannels()
```

<a id="sym-462184"></a>

## FElectraAudioDecoderOutputOpus_Common::GetData

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 80 · function

```
const void * FElectraAudioDecoderOutputOpus_Common::GetData(int32 InChannelNumber) const
```

AST · строки 80–83

```
82 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? Buffer + InChannelNumber + (PreSkip * NumChannels) : nullptr
```

<a id="sym-462185"></a>

## FElectraOpusDecoder::GetConfigurationOptions

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 100 · function

```
void FElectraOpusDecoder::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-462186"></a>

## FElectraOpusDecoder::FElectraOpusDecoder

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 104 · prototype

```
FElectraOpusDecoder::FElectraOpusDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0463.md#sym-462225)

<a id="sym-462187"></a>

## FElectraOpusDecoder::~FElectraOpusDecoder

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 105 · prototype

```
FElectraOpusDecoder::~FElectraOpusDecoder()
```

[Разбор связанной реализации](symbols-0463.md#sym-462226)

<a id="sym-462188"></a>

## FElectraOpusDecoder::GetType

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 107 · function

```
IElectraDecoder::EType FElectraOpusDecoder::GetType() const
```

AST · строки 107–110

```
109 Возвращает IElectraDecoder::EType::Audio
```

<a id="sym-462189"></a>

## FElectraOpusDecoder::GetFeatures

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 112 · prototype

```
void FElectraOpusDecoder::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462230)

<a id="sym-462190"></a>

## FElectraOpusDecoder::GetError

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 114 · prototype

```
FError FElectraOpusDecoder::GetError() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462231)

<a id="sym-462191"></a>

## FElectraOpusDecoder::Close

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 116 · prototype

```
void FElectraOpusDecoder::Close()
```

[Разбор связанной реализации](symbols-0463.md#sym-462233)

<a id="sym-462192"></a>

## FElectraOpusDecoder::IsCompatibleWith

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 117 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraOpusDecoder::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0463.md#sym-462234)

<a id="sym-462193"></a>

## FElectraOpusDecoder::ResetToCleanStart

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 118 · prototype

```
bool FElectraOpusDecoder::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0463.md#sym-462235)

<a id="sym-462194"></a>

## FElectraOpusDecoder::DecodeAccessUnit

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 120 · prototype

```
EDecoderError FElectraOpusDecoder::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0463.md#sym-462238)

<a id="sym-462195"></a>

## FElectraOpusDecoder::SendEndOfData

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 121 · prototype

```
EDecoderError FElectraOpusDecoder::SendEndOfData()
```

[Разбор связанной реализации](symbols-0463.md#sym-462239)

<a id="sym-462196"></a>

## FElectraOpusDecoder::Flush

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 122 · prototype

```
EDecoderError FElectraOpusDecoder::Flush()
```

[Разбор связанной реализации](symbols-0463.md#sym-462240)

<a id="sym-462197"></a>

## FElectraOpusDecoder::HaveOutput

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 123 · prototype

```
EOutputStatus FElectraOpusDecoder::HaveOutput()
```

[Разбор связанной реализации](symbols-0463.md#sym-462241)

<a id="sym-462198"></a>

## FElectraOpusDecoder::GetOutput

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 124 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraOpusDecoder::GetOutput()
```

[Разбор связанной реализации](symbols-0463.md#sym-462242)

<a id="sym-462199"></a>

## FElectraOpusDecoder::CreateBitstreamProcessor

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 126 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraOpusDecoder::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–127

```
127 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-462200"></a>

## FElectraOpusDecoder::Suspend

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 129 · function

```
void FElectraOpusDecoder::Suspend()
```

AST · строки 129–130

```
130 Пустое тело функции.
```

<a id="sym-462201"></a>

## FElectraOpusDecoder::Resume

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 131 · function

```
void FElectraOpusDecoder::Resume()
```

AST · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-462202"></a>

## FElectraOpusDecoder::FDOpsConfig::Reset

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 145 · function

```
void FElectraOpusDecoder::FDOpsConfig::Reset()
```

AST · строки 145–155

```
147 Записывает в NumberOfOutputChannels значение 0
148 Записывает в SampleRate значение 0
149 Записывает в PreSkip значение 0
150 Записывает в OutputGain значение 0
151 Записывает в ChannelMappingFamily значение 0
152 Записывает в StreamCount значение 0
153 Записывает в CoupledCount значение 0
154 Вызывает FMemory::Memset(ChannelMapping, 255)
```

<a id="sym-462203"></a>

## FElectraOpusDecoder::FDOpsConfig::SameAs

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 156 · function

```
bool FElectraOpusDecoder::FDOpsConfig::SameAs(const FDOpsConfig & rhs)
```

AST · строки 156–166

```
158 Возвращает NumberOfOutputChannels == rhs.NumberOfOutputChannels && SampleRate == rhs.SampleRate && PreSkip == rhs.PreSkip && OutputGain == rhs.OutputGain && ChannelMappingFamily == rhs.ChannelMappingFamily && StreamCount == rhs.StreamCount && CoupledCount == rhs.CoupledCount && FMemory::Memcmp(ChannelMapping, rhs.ChannelMapping, StreamCount) == 0
```

<a id="sym-462204"></a>

## FElectraOpusDecoder::OpusSamplingRate

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 169 · function

```
int32 FElectraOpusDecoder::OpusSamplingRate() const
```

AST · строки 169–188

```
171 Если (DOpsConfig.SampleRate <= 0 || DOpsConfig.SampleRate > 24000)
173   Возвращает 48000
175 Иначе
175   Если (DOpsConfig.SampleRate > 16000)
177     Возвращает 24000
179   Иначе
179     Если (DOpsConfig.SampleRate > 12000)
181       Возвращает 16000
183     Иначе
183       Если (DOpsConfig.SampleRate > 8000)
185         Возвращает 12000
187 Возвращает 8000
```

<a id="sym-462205"></a>

## FElectraOpusDecoder::Parse_dOps

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 190 · prototype

```
bool FElectraOpusDecoder::Parse_dOps(FDOpsConfig & OutConfig,const TArray<uint8> & IndOpsBox,bool bFailOnError)
```

[Разбор связанной реализации](symbols-0463.md#sym-462227)

<a id="sym-462206"></a>

## FElectraOpusDecoder::PostError

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 192 · prototype

```
bool FElectraOpusDecoder::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0463.md#sym-462232)

<a id="sym-462207"></a>

## FElectraOpusDecoder::InternalDecoderCreate

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 194 · prototype

```
bool FElectraOpusDecoder::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0463.md#sym-462228)

<a id="sym-462208"></a>

## FElectraOpusDecoder::InternalDecoderDestroy

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 195 · prototype

```
void FElectraOpusDecoder::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0463.md#sym-462229)

<a id="sym-462209"></a>

## FElectraOpusDecoder::SetupChannelMap

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 197 · prototype

```
bool FElectraOpusDecoder::SetupChannelMap()
```

[Разбор связанной реализации](symbols-0463.md#sym-462236)

<a id="sym-462210"></a>

## FElectraOpusDecoder::ProcessInput

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 198 · prototype

```
bool FElectraOpusDecoder::ProcessInput(const void * InData,int64 InDataSize)
```

[Разбор связанной реализации](symbols-0463.md#sym-462237)

<a id="sym-462211"></a>

## FElectraCommonAudioOpusDecoderFactory::~FElectraCommonAudioOpusDecoderFactory

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 224 · function

```
FElectraCommonAudioOpusDecoderFactory::~FElectraCommonAudioOpusDecoderFactory()
```

AST · строки 224–225

```
225 Пустое тело функции.
```

<a id="sym-462212"></a>

## FElectraCommonAudioOpusDecoderFactory::FElectraCommonAudioOpusDecoderFactory

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 227 · function

```
FElectraCommonAudioOpusDecoderFactory::FElectraCommonAudioOpusDecoderFactory()
```

AST · строки 227–230

```
229 Записывает в LibVersion значение ANSI_TO_TCHAR(opus_get_version_string())
```

<a id="sym-462213"></a>

## FElectraCommonAudioOpusDecoderFactory::GetListOfFactories

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 232 · function

```
void FElectraCommonAudioOpusDecoderFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 232–235

```
234 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-462214"></a>

## FElectraCommonAudioOpusDecoderFactory::GetConfigurationOptions

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 237 · function

```
void FElectraCommonAudioOpusDecoderFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FElectraOpusDecoder::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает FElectraOpusDecoder::GetConfigurationOptions(OutOptions)
```

<a id="sym-462215"></a>

## FElectraCommonAudioOpusDecoderFactory::SupportsDecoding

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 242 · function

```
int32 FElectraCommonAudioOpusDecoderFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 242–257

```
244 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Audio || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
246   Возвращает 0
248 Если (!InCodecFormat.RFC6381.Equals(TEXT("Opus"), ESearchCase::IgnoreCase))
250   Возвращает 0
252 Если (InCodecFormat.HumanReadableFormatInfo.IsEmpty())
254   Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, FVariant(FString(TEXT("Opus"))))
256 Возвращает 5
```

<a id="sym-462216"></a>

## FElectraCommonAudioOpusDecoderFactory::CreateDecoder

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 259 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FElectraCommonAudioOpusDecoderFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 259–262

```
261 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>() ? MakeShared<FElectraOpusDecoder, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-462217"></a>

## FElectraCommonAudioOpusDecoderFactory::GetProviderInformation

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 265 · function

```
const IProviderInformation & FElectraCommonAudioOpusDecoderFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 265–266

```
266 Возвращает *this
```

<a id="sym-462218"></a>

## FElectraCommonAudioOpusDecoderFactory::GetName

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 267 · function

```
FString FElectraCommonAudioOpusDecoderFactory::GetName() const
```

AST · строки 267–268

```
268 Возвращает FString(TEXT("libOpus"))
```

<a id="sym-462219"></a>

## FElectraCommonAudioOpusDecoderFactory::GetVersion

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 269 · function

```
FString FElectraCommonAudioOpusDecoderFactory::GetVersion() const
```

AST · строки 269–270

```
270 Возвращает LibVersion
```

<a id="sym-462220"></a>

## FElectraCommonAudioOpusDecoderFactory::GetImplementation

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 271 · function

```
FString FElectraCommonAudioOpusDecoderFactory::GetImplementation() const
```

AST · строки 271–272

```
272 Возвращает LibName
```

<a id="sym-462221"></a>

## FElectraCommonAudioOpusDecoderFactory::GetVendor

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 273 · function

```
FString FElectraCommonAudioOpusDecoderFactory::GetVendor() const
```

AST · строки 273–274

```
274 Возвращает (FString())
```

<a id="sym-462222"></a>

## FElectraMediaOpusDecoder::Startup

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 286 · function

```
void FElectraMediaOpusDecoder::Startup()
```

AST · строки 286–296

```
289 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
292 Вызывает check(!FElectraCommonAudioOpusDecoderFactory::Self.IsValid())
293 Записывает в FElectraCommonAudioOpusDecoderFactory::Self значение MakeShared<FElectraCommonAudioOpusDecoderFactory, ESPMode::ThreadSafe>()
295 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FElectraCommonAudioOpusDecoderFactory::Self.Get())
```

<a id="sym-462223"></a>

## FElectraMediaOpusDecoder::Shutdown

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 298 · function

```
void FElectraMediaOpusDecoder::Shutdown()
```

AST · строки 298–302

```
300 Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FElectraCommonAudioOpusDecoderFactory::Self.Get())
301 Вызывает FElectraCommonAudioOpusDecoderFactory::Self.Reset()
```

<a id="sym-462224"></a>

## FElectraMediaOpusDecoder::CreateFactory

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 304 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaOpusDecoder::CreateFactory()
```

AST · строки 304–307

```
306 Возвращает MakeShared<FElectraCommonAudioOpusDecoderFactory, ESPMode::ThreadSafe>()
306 Операция — ;
```

<a id="sym-462225"></a>

## FElectraOpusDecoder::FElectraOpusDecoder

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 313 · function

```
FElectraOpusDecoder::FElectraOpusDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 313–323

```
315 Если (InCodecFormat.DCR.Num())
317   Записывает в bHaveParseddOps значение Parse_dOps(DOpsConfig, InCodecFormat.DCR, false)
319 Если (!bHaveParseddOps && InCodecFormat.ExtraBoxes.Contains(MP4Utilities::MakeBoxAtom('d','O','p','s')))
321   Записывает в bHaveParseddOps значение Parse_dOps(DOpsConfig, InCodecFormat.ExtraBoxes[MP4Utilities::MakeBoxAtom('d','O','p','s')], false)
```

<a id="sym-462226"></a>

## FElectraOpusDecoder::~FElectraOpusDecoder

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 325 · function

```
FElectraOpusDecoder::~FElectraOpusDecoder()
```

AST · строки 325–331

```
328 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
330 Вызывает Close()
```

<a id="sym-462227"></a>

## FElectraOpusDecoder::Parse_dOps

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 333 · function

```
bool FElectraOpusDecoder::Parse_dOps(FDOpsConfig & OutConfig,const TArray<uint8> & IndOpsBox,bool bFailOnError)
```

AST · строки 333–429

```
335 Если (IndOpsBox.Num() == 0)
337   Возвращает !bFailOnError ? false : PostError(0, TEXT("There is no 'dOps' box to get Opus information from"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
339 Иначе
339   Если (IndOpsBox.Num() < 11)
341     Возвращает !bFailOnError ? false : PostError(0, TEXT("Incomplete 'dOps' box"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
344 Объявляет — MP4Utilities::FMP4AtomReader rd(IndOpsBox);
345 Объявляет — uint32 Value32;
346 Объявляет — uint16 Value16;
347 Объявляет — uint8 Value8;
348 Вызывает rd.Read(Value8)
349 Если (Value8 != 0)
351   Возвращает !bFailOnError ? false : PostError(0, TEXT("Unsupported 'dOps' box version"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
353 Вызывает rd.Read(Value8)
354 Вызывает rd.Read(Value16)
355 Вызывает rd.Read(Value32)
356 Записывает в OutConfig.NumberOfOutputChannels значение Value8
357 Записывает в OutConfig.PreSkip значение Value16
358 Записывает в OutConfig.SampleRate значение Value32
359 Вызывает rd.Read(Value16)
360 Записывает в OutConfig.OutputGain значение Value16
361 Вызывает rd.Read(Value8)
362 Записывает в OutConfig.ChannelMappingFamily значение Value8
363 Если (OutConfig.ChannelMappingFamily)
373   Если (OutConfig.ChannelMappingFamily == 2 || OutConfig.ChannelMappingFamily == 3)
375     Возвращает !bFailOnError ? false : PostError(0, TEXT("Ambisonics is not supported"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
377   Иначе
377     Если (OutConfig.ChannelMappingFamily > 3 && OutConfig.ChannelMappingFamily < 255)
379       Возвращает !bFailOnError ? false : PostError(0, TEXT("Unsupported channel mapping family"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
381   Если (rd.GetNumBytesRemaining() < 2+OutConfig.NumberOfOutputChannels)
383     Возвращает !bFailOnError ? false : PostError(0, TEXT("Incomplete 'dOps' box"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
385   Вызывает rd.Read(Value8)
386   Записывает в OutConfig.StreamCount значение Value8
387   Вызывает rd.Read(Value8)
388   Записывает в OutConfig.CoupledCount значение Value8
390   Вызывает FMemory::Memset(OutConfig.ChannelMapping, 255)
416   Цикл — for(int32 i=0; i<OutConfig.NumberOfOutputChannels; ++i)
418     Вызывает rd.Read(OutConfig.ChannelMapping[i])
421 Иначе
423   Записывает в OutConfig.StreamCount значение 1
424   Записывает в OutConfig.CoupledCount значение OutConfig.NumberOfOutputChannels > 1 ? 1 : 0
425   Записывает в OutConfig.ChannelMapping[0] значение 0
426   Записывает в OutConfig.ChannelMapping[1] значение 1
428 Возвращает true
```

<a id="sym-462228"></a>

## FElectraOpusDecoder::InternalDecoderCreate

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 433 · function

```
bool FElectraOpusDecoder::InternalDecoderCreate()
```

AST · строки 433–451

```
435 Если (!DecoderHandle)
437   Объявляет — int32 DecoderAllocSize = (int32) opus_multistream_decoder_get_size(DOpsConfig.StreamCount, DOpsConfig.CoupledCount);
438   Если (DecoderAllocSize < 0)
440     Возвращает PostError(DecoderAllocSize, TEXT("opus_multistream_decoder_get_size() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
442   Записывает в DecoderHandle значение (OpusMSDecoder*) FMemory::Malloc(DecoderAllocSize)
443   Объявляет — int32 Result = opus_multistream_decoder_init(DecoderHandle, OpusSamplingRate(), DOpsConfig.NumberOfOutputChannels, DOpsConfig.StreamCount, DOpsConfig.CoupledCount, DOpsConfig.ChannelMapping);
444   Если (Result != OPUS_OK)
446     Возвращает PostError(Result, TEXT("opus_multistream_decoder_init() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
448   Записывает в RemainingPreSkip значение -1
450 Возвращает true
```

<a id="sym-462229"></a>

## FElectraOpusDecoder::InternalDecoderDestroy

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 453 · function

```
void FElectraOpusDecoder::InternalDecoderDestroy()
```

AST · строки 453–460

```
455 Если (DecoderHandle)
457   Вызывает FMemory::Free(DecoderHandle)
458   Записывает в DecoderHandle значение nullptr
```

<a id="sym-462230"></a>

## FElectraOpusDecoder::GetFeatures

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 463 · function

```
void FElectraOpusDecoder::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-462231"></a>

## FElectraOpusDecoder::GetError

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 468 · function

```
IElectraDecoder::FError FElectraOpusDecoder::GetError() const
```

AST · строки 468–471

```
470 Возвращает LastError
```

<a id="sym-462232"></a>

## FElectraOpusDecoder::PostError

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 473 · function

```
bool FElectraOpusDecoder::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 473–479

```
475 Записывает в LastError.Code значение Code
476 Записывает в LastError.SdkCode значение ApiReturnValue
477 Записывает в LastError.Message значение MoveTemp(Message)
478 Возвращает false
```

<a id="sym-462233"></a>

## FElectraOpusDecoder::Close

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 481 · function

```
void FElectraOpusDecoder::Close()
```

AST · строки 481–486

```
483 Вызывает ResetToCleanStart()
485 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-462234"></a>

## FElectraOpusDecoder::IsCompatibleWith

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 488 · function

```
IElectraDecoder::ECSDCompatibility FElectraOpusDecoder::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 488–507

```
491 Если (!bHaveParseddOps)
493   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
495 Объявляет — TArray<uint8> DCR = ElectraDecodersUtil::GetVariantValueUInt8Array(CSDAndAdditionalOptions, TEXT("dcr"));
496 Объявляет — TArray<uint8> CSD = ElectraDecodersUtil::GetVariantValueUInt8Array(CSDAndAdditionalOptions, TEXT("csd"));
497 Объявляет — FDOpsConfig cfg;
498 Если (!Parse_dOps(cfg, DCR.Num() ? DCR : CSD, false))
500   Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
502 Если (cfg.SameAs(DOpsConfig))
504   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
506 Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-462235"></a>

## FElectraOpusDecoder::ResetToCleanStart

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 509 · function

```
bool FElectraOpusDecoder::ResetToCleanStart()
```

AST · строки 509–520

```
511 Записывает в bFlushPending значение false
512 Вызывает CurrentOutput.Reset()
513 Записывает в RemainingPreSkip значение -1
515 Записывает в bHaveParseddOps значение false
516 Вызывает DOpsConfig.Reset()
517 Вызывает OutputChannelMap.Empty()
518 Вызывает InternalDecoderDestroy()
519 Возвращает true
```

<a id="sym-462236"></a>

## FElectraOpusDecoder::SetupChannelMap

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 522 · function

```
bool FElectraOpusDecoder::SetupChannelMap()
```

AST · строки 522–630

```
524 Если (OutputChannelMap.Num())
526   Возвращает true
529 Вызывает OutputChannelMap.Empty()
530 Вызывает OutputChannelMap.Init(IElectraDecoderAudioOutput::EChannelPosition::Disabled, DOpsConfig.NumberOfOutputChannels)
532 Если (DOpsConfig.ChannelMappingFamily == 0)
534   Если (DOpsConfig.NumberOfOutputChannels != 1 && DOpsConfig.NumberOfOutputChannels != 2)
536     Возвращает PostError(0, FString::Printf(TEXT("Unsupported number of channels (%d) for mapping family 0"), DOpsConfig.NumberOfOutputChannels), ERRCODE_INTERNAL_UNSUPPORTED_CHANNEL_LAYOUT)
538   Если (DOpsConfig.NumberOfOutputChannels == 1)
540     Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::C
542   Иначе
542     Если (DOpsConfig.NumberOfOutputChannels == 2)
544       Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
545       Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
548 Иначе
548   Если (DOpsConfig.ChannelMappingFamily == 1)
552     Если (DOpsConfig.NumberOfOutputChannels == 1)
554       Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::C
556     Иначе
556       Если (DOpsConfig.NumberOfOutputChannels == 2)
558         Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
559         Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
561       Иначе
561         Если (DOpsConfig.NumberOfOutputChannels == 3)
563           Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
564           Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::C
565           Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::R
567         Иначе
567           Если (DOpsConfig.NumberOfOutputChannels == 4)
569             Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
570             Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
571             Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
572             Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
574           Иначе
574             Если (DOpsConfig.NumberOfOutputChannels == 5)
576               Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
577               Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::C
578               Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::R
579               Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
580               Записывает в OutputChannelMap[4] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
582             Иначе
582               Если (DOpsConfig.NumberOfOutputChannels == 6)
584                 Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
585                 Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::C
586                 Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::R
587                 Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
588                 Записывает в OutputChannelMap[4] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
589                 Записывает в OutputChannelMap[5] значение IElectraDecoderAudioOutput::EChannelPosition::LFE
591               Иначе
591                 Если (DOpsConfig.NumberOfOutputChannels == 7)
593                   Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
594                   Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::C
595                   Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::R
596                   Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
597                   Записывает в OutputChannelMap[4] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
598                   Записывает в OutputChannelMap[5] значение IElectraDecoderAudioOutput::EChannelPosition::Cs
599                   Записывает в OutputChannelMap[6] значение IElectraDecoderAudioOutput::EChannelPosition::LFE
601                 Иначе
601                   Если (DOpsConfig.NumberOfOutputChannels == 8)
603                     Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
604                     Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::C
605                     Записывает в OutputChannelMap[2] значение IElectraDecoderAudioOutput::EChannelPosition::R
606                     Записывает в OutputChannelMap[3] значение IElectraDecoderAudioOutput::EChannelPosition::Ls
607                     Записывает в OutputChannelMap[4] значение IElectraDecoderAudioOutput::EChannelPosition::Rs
608                     Записывает в OutputChannelMap[5] значение IElectraDecoderAudioOutput::EChannelPosition::Lsr
609                     Записывает в OutputChannelMap[6] значение IElectraDecoderAudioOutput::EChannelPosition::Rsr
610                     Записывает в OutputChannelMap[7] значение IElectraDecoderAudioOutput::EChannelPosition::LFE
612                   Иначе
614                     Возвращает PostError(0, FString::Printf(TEXT("Unsupported number of channels (%d) for mapping family 1"), DOpsConfig.NumberOfOutputChannels), ERRCODE_INTERNAL_UNSUPPORTED_CHANNEL_LAYOUT)
617   Иначе
617     Если (DOpsConfig.ChannelMappingFamily == 255)
620       Цикл — for(int32 i=0; i<DOpsConfig.NumberOfOutputChannels; ++i)
622         Записывает в OutputChannelMap[i] значение static_cast<IElectraDecoderAudioOutput::EChannelPosition>(static_cast<int32>(IElectraDecoderAudioOutput::EChannelPosition::Unspec0) + i)
625     Иначе
627       Возвращает PostError(0, FString::Printf(TEXT("Unsupported channel mapping family (%d)"), DOpsConfig.ChannelMappingFamily), ERRCODE_INTERNAL_UNSUPPORTED_CHANNEL_LAYOUT)
629 Возвращает true
```

<a id="sym-462237"></a>

## FElectraOpusDecoder::ProcessInput

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 633 · function

```
bool FElectraOpusDecoder::ProcessInput(const void * InData,int64 InDataSize)
```

AST · строки 633–693

```
635 Если (!DecoderHandle)
637   Возвращает false
641 Если (RemainingPreSkip < 0)
643   Записывает в RemainingPreSkip значение DOpsConfig.PreSkip
646 Объявляет — int32 NumExpectedDecodedSamples = opus_packet_get_nb_samples(reinterpret_cast<const unsigned char*>(InData), (int32)InDataSize, OpusSamplingRate());
647 Если (NumExpectedDecodedSamples < 0)
649   Возвращает PostError(NumExpectedDecodedSamples, TEXT("opus_packet_get_nb_samples() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
652 Объявляет — int32 AllocSize = sizeof(float) * DOpsConfig.NumberOfOutputChannels * NumExpectedDecodedSamples;
653 Записывает в CurrentOutput->Buffer значение (float*)FMemory::Malloc(AllocSize)
654 Записывает в CurrentOutput->ChannelPositions значение OutputChannelMap
655 Записывает в CurrentOutput->NumChannels значение DOpsConfig.NumberOfOutputChannels
656 Записывает в CurrentOutput->SampleRate значение OpusSamplingRate()
658 Объявляет — int32 Result = opus_multistream_decode_float(DecoderHandle, reinterpret_cast<const unsigned char*>(InData), (int32)InDataSize, CurrentOutput->Buffer, NumExpectedDecodedSamples, 0);
659 Если (Result < 0)
661   Возвращает PostError(Result, TEXT("opus_multistream_decode_float() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
663 Записывает в CurrentOutput->NumFrames значение Result
665 Ветка препроцессора — #if 0
671   Если (RemainingPreSkip > 0)
674     Если (RemainingPreSkip >= CurrentOutput->NumFrames)
676       Вызывает CurrentOutput.Reset()
678     Иначе
680       Записывает в CurrentOutput->PreSkip значение RemainingPreSkip
682       Объявляет — FTimespan SkipTime(ETimespan::TicksPerSecond * RemainingPreSkip / CurrentOutput->SampleRate);
683       Обновляет CurrentOutput->PTS операцией += с SkipTime
686     Если ((RemainingPreSkip -= CurrentOutput->NumFrames) < 0)
688       Записывает в RemainingPreSkip значение 0
692 Возвращает true
```

<a id="sym-462238"></a>

## FElectraOpusDecoder::DecodeAccessUnit

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 695 · function

```
IElectraDecoder::EDecoderError FElectraOpusDecoder::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 695–761

```
698 Если (LastError.IsSet())
700   Возвращает IElectraDecoder::EDecoderError::Error
704 Если (bFlushPending)
706   Возвращает IElectraDecoder::EDecoderError::EndOfData
711 Если (CurrentOutput.IsValid())
713   Возвращает IElectraDecoder::EDecoderError::NoBuffer
717 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
720   Если (!bHaveParseddOps)
722     Если (InAdditionalOptions.Contains(TEXT("dcr")))
724       Записывает в bHaveParseddOps значение Parse_dOps(DOpsConfig, ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("dcr")), true)
726     Если (!bHaveParseddOps && InAdditionalOptions.Contains(TEXT("dOps")))
728       Записывает в bHaveParseddOps значение Parse_dOps(DOpsConfig, ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("dOps")), true)
730     Если (!bHaveParseddOps)
732       Возвращает IElectraDecoder::EDecoderError::Error
736   Если (!SetupChannelMap())
739     Возвращает IElectraDecoder::EDecoderError::Error
742   Если (!DecoderHandle && !InternalDecoderCreate())
744     Возвращает IElectraDecoder::EDecoderError::Error
747   Если (!CurrentOutput.IsValid())
749     Записывает в CurrentOutput значение MakeShared<FElectraAudioDecoderOutputOpus_Common>()
750     Записывает в CurrentOutput->PTS значение InInputAccessUnit.PTS
751     Записывает в CurrentOutput->UserValue значение InInputAccessUnit.UserValue
754   Если (!ProcessInput(InInputAccessUnit.Data, InInputAccessUnit.DataSize))
756     Вызывает CurrentOutput.Reset()
757     Возвращает IElectraDecoder::EDecoderError::Error
760 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-462239"></a>

## FElectraOpusDecoder::SendEndOfData

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 763 · function

```
IElectraDecoder::EDecoderError FElectraOpusDecoder::SendEndOfData()
```

AST · строки 763–777

```
766 Если (LastError.IsSet())
768   Возвращает IElectraDecoder::EDecoderError::Error
771 Если (bFlushPending)
773   Возвращает IElectraDecoder::EDecoderError::EndOfData
775 Записывает в bFlushPending значение true
776 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-462240"></a>

## FElectraOpusDecoder::Flush

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 779 · function

```
IElectraDecoder::EDecoderError FElectraOpusDecoder::Flush()
```

AST · строки 779–788

```
782 Если (LastError.IsSet())
784   Возвращает IElectraDecoder::EDecoderError::Error
786 Вызывает ResetToCleanStart()
787 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-462241"></a>

## FElectraOpusDecoder::HaveOutput

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 790 · function

```
IElectraDecoder::EOutputStatus FElectraOpusDecoder::HaveOutput()
```

AST · строки 790–810

```
793 Если (LastError.IsSet())
795   Возвращает IElectraDecoder::EOutputStatus::Error
798 Если (CurrentOutput.IsValid())
800   Возвращает IElectraDecoder::EOutputStatus::Available
803 Если (bFlushPending)
805   Записывает в bFlushPending значение false
806   Записывает в RemainingPreSkip значение -1
807   Возвращает IElectraDecoder::EOutputStatus::EndOfData
809 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-462242"></a>

## FElectraOpusDecoder::GetOutput

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.cpp, строка 812 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraOpusDecoder::GetOutput()
```

AST · строки 812–817

```
814 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
815 Вызывает CurrentOutput.Reset()
816 Возвращает Out
```

<a id="sym-462243"></a>

## FElectraMediaOpusDecoder::Startup

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.h, строка 11 · prototype

```
void FElectraMediaOpusDecoder::Startup()
```

[Разбор связанной реализации](symbols-0463.md#sym-462222)

<a id="sym-462244"></a>

## FElectraMediaOpusDecoder::Shutdown

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.h, строка 12 · prototype

```
void FElectraMediaOpusDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0463.md#sym-462223)

<a id="sym-462245"></a>

## FElectraMediaOpusDecoder::CreateFactory

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoder/ElectraMediaOpusDecoder.h, строка 13 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaOpusDecoder::CreateFactory()
```

[Разбор связанной реализации](symbols-0463.md#sym-462224)

<a id="sym-462246"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoderElectraModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogOpusElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-462247"></a>

## FOpusElectraDecoderModule::StartupModule

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoderElectraModule.cpp, строка 14 · function

```
void FOpusElectraDecoderModule::StartupModule()
```

Передаёт управление FElectraMediaOpusDecoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FElectraMediaOpusDecoder::Startup()
```

<a id="sym-462248"></a>

## FOpusElectraDecoderModule::ShutdownModule

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoderElectraModule.cpp, строка 19 · function

```
void FOpusElectraDecoderModule::ShutdownModule()
```

Передаёт управление FElectraMediaOpusDecoder::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FElectraMediaOpusDecoder::Shutdown()
```

<a id="sym-462249"></a>

## FOpusElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoderElectraModule.cpp, строка 24 · function

```
bool FOpusElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-462250"></a>

## IMPLEMENT_MODULE

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoderElectraModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FOpusElectraDecoderModule,OpusDecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-462251"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/OpusDecoderElectra/Source/OpusDecoderElectra/Private/OpusDecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOpusElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-462252"></a>

## UPixelCaptureMediaOuput::SetRequestedSize

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 21 · function

```
void UPixelCaptureMediaOuput::SetRequestedSize(FIntPoint InRequestedSize)
```

Выполняет присваивание RequestedSize из InRequestedSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в RequestedSize значение InRequestedSize
```

<a id="sym-462253"></a>

## UPixelCaptureMediaOuput::GetRequestedSize

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 22 · function

```
FIntPoint UPixelCaptureMediaOuput::GetRequestedSize() const
```

AST · строки 22–22

```
22 Возвращает RequestedSize
```

<a id="sym-462254"></a>

## UPixelCaptureMediaOuput::GetRequestedPixelFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 23 · function

```
EPixelFormat UPixelCaptureMediaOuput::GetRequestedPixelFormat() const
```

AST · строки 23–23

```
23 Возвращает EPixelFormat::PF_B8G8R8A8
```

<a id="sym-462255"></a>

## UPixelCaptureMediaOuput::GetConversionOperation

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 24 · function

```
EMediaCaptureConversionOperation UPixelCaptureMediaOuput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 24–24

```
24 Возвращает EMediaCaptureConversionOperation::CUSTOM
```

<a id="sym-462256"></a>

## UPixelCaptureMediaCapture::AddOutputFrame

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 36 · function

```
void UPixelCaptureMediaCapture::AddOutputFrame(uint64 InFrameNumberRenderThread,TSharedPtr<IPixelCaptureOutputFrame> InOutputFrame)
```

Передаёт управление OutputFrames.Add с аргументами InFrameNumberRenderThread, InOutputFrame. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает OutputFrames.Add(InFrameNumberRenderThread, InOutputFrame)
```

<a id="sym-462257"></a>

## UPixelCaptureMediaCapture::RemoveOutputFrame

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 41 · function

```
void UPixelCaptureMediaCapture::RemoveOutputFrame(uint64 InFrameNumberRenderThread)
```

Передаёт управление OutputFrames.Remove с аргументами InFrameNumberRenderThread. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OutputFrames.Remove(InFrameNumberRenderThread)
```

<a id="sym-462258"></a>

## UPixelCaptureMediaCapture::SetFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 46 · function

```
void UPixelCaptureMediaCapture::SetFormat(int32 InFormat)
```

Выполняет присваивание Format из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в Format значение InFormat
```

<a id="sym-462259"></a>

## UPixelCaptureMediaCapture::SetIsSRGB

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 51 · function

```
void UPixelCaptureMediaCapture::SetIsSRGB(bool bInIsSRGB)
```

Выполняет присваивание bIsSRGB из bInIsSRGB. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в bIsSRGB значение bInIsSRGB
```

<a id="sym-462260"></a>

## UPixelCaptureMediaCapture::DECLARE_EVENT_OneParam

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 56 · prototype

```
UPixelCaptureMediaCapture::DECLARE_EVENT_OneParam(UPixelCaptureMediaCapture,FOnCaptureComplete,TSharedPtr<IPixelCaptureOutputFrame>)
```

Явное объявление · строки 56–56

```
Объявляет событие. Аргументы объявления — (UPixelCaptureMediaCapture,FOnCaptureComplete,TSharedPtr<IPixelCaptureOutputFrame>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-462261"></a>

## UPixelCaptureMediaCapture::InitializeCapture

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 60 · function

```
bool UPixelCaptureMediaCapture::InitializeCapture()
```

AST · строки 60–64

```
62 Вызывает SetState(EMediaCaptureState::Capturing)
63 Возвращает true
```

<a id="sym-462262"></a>

## UPixelCaptureMediaCapture::OnRHIResourceCaptured_AnyThread

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 66 · prototype

```
UE_API void UPixelCaptureMediaCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & BaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> UserData,FTextureRHIRef Texture)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 46](symbols-0463.md#sym-462357)

<a id="sym-462263"></a>

## UPixelCaptureMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 71 · prototype

```
UE_API void UPixelCaptureMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & BaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> UserData,FTextureRHIRef Texture)
```

[Разбор связанной реализации](symbols-0463.md#sym-462357)

<a id="sym-462264"></a>

## UPixelCaptureMediaCapture::OnFrameCaptured_AnyThread

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 77 · prototype

```
UE_API void UPixelCaptureMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & BaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> UserData,const FMediaCaptureResourceData & ResourceData)
```

[Разбор связанной реализации](symbols-0463.md#sym-462358)

<a id="sym-462265"></a>

## UPixelCaptureMediaCapture::OnCustomCapture_RenderingThread

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 82 · prototype

```
UE_API void UPixelCaptureMediaCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

[Разбор связанной реализации](symbols-0463.md#sym-462360)

<a id="sym-462266"></a>

## UPixelCaptureMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 92 · prototype

```
UE_API void UPixelCaptureMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

[Разбор связанной реализации](symbols-0463.md#sym-462359)

<a id="sym-462267"></a>

## UPixelCaptureMediaCapture::ShouldCaptureRHIResource

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 100 · function

```
bool UPixelCaptureMediaCapture::ShouldCaptureRHIResource() const
```

Результат определяет оператор == для левого операнда Format и правого операнда PixelCaptureBufferFormat::FORMAT_RHI.

AST · строки 100–103

```
102 Возвращает Format == PixelCaptureBufferFormat::FORMAT_RHI
```

<a id="sym-462268"></a>

## UPixelCaptureMediaCapture::SupportsAnyThreadCapture

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 105 · function

```
bool UPixelCaptureMediaCapture::SupportsAnyThreadCapture() const
```

AST · строки 105–115

```
107 Ветка препроцессора — #if PLATFORM_APPLE
111   Возвращает Format == PixelCaptureBufferFormat::FORMAT_RHI
112   Ветка препроцессора — #else // PLATFORM_APPLE
113     Возвращает true
```

<a id="sym-462269"></a>

## UPixelCaptureMediaCapture::GetOutputTextureFlags

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 117 · prototype

```
UE_API ETextureCreateFlags UPixelCaptureMediaCapture::GetOutputTextureFlags() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462362)

<a id="sym-462270"></a>

## UPixelCaptureMediaCapture::WaitForGPU

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 118 · prototype

```
UE_API void UPixelCaptureMediaCapture::WaitForGPU(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0463.md#sym-462363)

<a id="sym-462271"></a>

## FPixelCaptureCapturerMediaCapture::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 142 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerMediaCapture> FPixelCaptureCapturerMediaCapture::Create(FPixelCaptureCapturerConfig Config,int32 InFormat)
```

[Разбор связанной реализации](symbols-0463.md#sym-462364)

Комментарий исходника

```
Creates a new Capturer capturing the input frame at the given resolution.
@param InOutputResolution The resolution of the resulting output capture.
```

<a id="sym-462272"></a>

## FPixelCaptureCapturerMediaCapture::~FPixelCaptureCapturerMediaCapture

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 143 · prototype

```
UE_API FPixelCaptureCapturerMediaCapture::~FPixelCaptureCapturerMediaCapture()
```

[Разбор связанной реализации](symbols-0463.md#sym-462367)

<a id="sym-462273"></a>

## FPixelCaptureCapturerMediaCapture::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 146 · prototype

```
UE_API FString FPixelCaptureCapturerMediaCapture::GetCapturerName() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462369)

<a id="sym-462274"></a>

## FPixelCaptureCapturerMediaCapture::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 147 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerMediaCapture::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462370)

<a id="sym-462275"></a>

## FPixelCaptureCapturerMediaCapture::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 148 · prototype

```
UE_API void FPixelCaptureCapturerMediaCapture::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462371)

<a id="sym-462276"></a>

## FPixelCaptureCapturerMediaCapture::FPixelCaptureCapturerMediaCapture

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 155 · prototype

```
UE_API FPixelCaptureCapturerMediaCapture::FPixelCaptureCapturerMediaCapture(FPixelCaptureCapturerConfig & Config,int32 InFormat)
```

[Разбор связанной реализации](symbols-0463.md#sym-462366)

<a id="sym-462277"></a>

## FPixelCaptureCapturerMediaCapture::InitializeMediaCapture

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 156 · prototype

```
UE_API void FPixelCaptureCapturerMediaCapture::InitializeMediaCapture()
```

[Разбор связанной реализации](symbols-0463.md#sym-462368)

<a id="sym-462278"></a>

## FPixelCaptureCapturerMediaCapture::InvalidateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Internal/PixelCaptureCapturerMediaCapture.h, строка 158 · prototype

```
UE_API void FPixelCaptureCapturerMediaCapture::InvalidateOutputBuffer(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462374)

<a id="sym-462279"></a>

## UE::PixelCapture::FOutputFrameBuffer::FOutputFrameBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OuputFrameBuffer.cpp, строка 9 · function

```
UE::PixelCapture::FOutputFrameBuffer::FOutputFrameBuffer()
```

AST · строки 9–14

```
10 Инициализирует — : ProduceIndex(0) , ConsumeIndex(0) , MaxSize(0)
13 Пустое тело функции.
```

<a id="sym-462280"></a>

## UE::PixelCapture::FOutputFrameBuffer::Reset

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OuputFrameBuffer.cpp, строка 16 · function

```
void UE::PixelCapture::FOutputFrameBuffer::Reset(int32 InitialSize,int32 InMaxSize,const FFrameFactory & InFrameFactory)
```

AST · строки 16–25

```
18 Вызывает checkf(InitialSize > 1, TEXT("InitialSize must be larger than one."))
19 Записывает в FrameFactory значение InFrameFactory
20 Вызывает BufferRing.Empty()
21 Записывает в MaxSize значение InMaxSize
22 Вызывает Grow(InitialSize)
23 Записывает в ProduceIndex значение 0
24 Записывает в ConsumeIndex значение 1
```

<a id="sym-462281"></a>

## UE::PixelCapture::FOutputFrameBuffer::LockProduceBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OuputFrameBuffer.cpp, строка 27 · function

```
TSharedPtr<IPixelCaptureOutputFrame> UE::PixelCapture::FOutputFrameBuffer::LockProduceBuffer()
```

AST · строки 27–63

```
29 Вызывает checkf(BufferRing.Num() > 0, TEXT("Ring is empty."))
31 Объявляет — bool bIsFull = true;
34 Цикл — for (int i = 0; i < BufferRing.Num(); ++i)
36   Записывает в ProduceIndex значение (ProduceIndex + 1) % BufferRing.Num()
37   Если (ProduceIndex == ConsumeIndex)
39     Переходит к следующей итерации — continue;
41   Если (BufferRing[ProduceIndex].IsUnique())
43     Записывает в bIsFull значение false
44     Выходит из ближайшего цикла или switch — break;
48 Если (bIsFull)
50   Если (BufferRing.Num() < MaxSize)
53     Вызывает Grow(BufferRing.Num() + 1)
54     Записывает в ProduceIndex значение BufferRing.Num() - 1
56   Иначе
58     Возвращает nullptr
62 Возвращает BufferRing[ProduceIndex]
```

<a id="sym-462282"></a>

## UE::PixelCapture::FOutputFrameBuffer::ReleaseProduceBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OuputFrameBuffer.cpp, строка 65 · function

```
bool UE::PixelCapture::FOutputFrameBuffer::ReleaseProduceBuffer(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 65–80

```
67 Цикл — for (int i = 0; i < BufferRing.Num(); ++i)
69   Если (BufferRing[i] == OutputBuffer)
74     Записывает в ConsumeIndex значение i
75     Возвращает true
78 Вызывает UE_LOGF(LogPixelCapture, Warning, "Failed to release produce buffer.")
79 Возвращает false
```

<a id="sym-462283"></a>

## UE::PixelCapture::FOutputFrameBuffer::GetConsumeBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OuputFrameBuffer.cpp, строка 82 · function

```
TSharedPtr<IPixelCaptureOutputFrame> UE::PixelCapture::FOutputFrameBuffer::GetConsumeBuffer()
```

AST · строки 82–86

```
84 Вызывает checkf(ConsumeIndex < BufferRing.Num(), TEXT("Consume index is outside valid range. Was Reset() called?"))
85 Возвращает BufferRing[ConsumeIndex]
```

<a id="sym-462284"></a>

## UE::PixelCapture::FOutputFrameBuffer::Grow

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OuputFrameBuffer.cpp, строка 88 · function

```
void UE::PixelCapture::FOutputFrameBuffer::Grow(int32 NewSize)
```

AST · строки 88–98

```
90 Объявляет — const int32 OldSize = BufferRing.Num();
91 Вызывает checkf(NewSize <= MaxSize, TEXT("Ring is at max size."))
92 Вызывает checkf(OldSize < NewSize, TEXT("Ring should only increase in size."))
93 Вызывает BufferRing.SetNum(NewSize)
94 Цикл — for (int32 i = OldSize; i < NewSize; ++i)
96   Записывает в BufferRing[i] значение FrameFactory()
```

<a id="sym-462285"></a>

## UE::PixelCapture::FOutputFrameBuffer::FOutputFrameBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OutputFrameBuffer.h, строка 23 · prototype

```
UE::PixelCapture::FOutputFrameBuffer::FOutputFrameBuffer()
```

[Разбор связанной реализации](symbols-0463.md#sym-462279)

<a id="sym-462286"></a>

## UE::PixelCapture::FOutputFrameBuffer::Reset

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OutputFrameBuffer.h, строка 32 · prototype

```
void UE::PixelCapture::FOutputFrameBuffer::Reset(int32 InitialSize,int32 InMaxSize,const FFrameFactory & InFrameFactory)
```

[Разбор связанной реализации](symbols-0463.md#sym-462280)

Комментарий исходника

```
Resets the ring buffer to initial state. Must be called at least once
before use.
@param InitialSize The starting number of available buffers.
@param InMaxSize The maximum number of buffers to grow to.
@param InFrameFactory A function object that is used to create new buffers when growing.
```

<a id="sym-462287"></a>

## UE::PixelCapture::FOutputFrameBuffer::LockProduceBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OutputFrameBuffer.h, строка 39 · prototype

```
TSharedPtr<IPixelCaptureOutputFrame> UE::PixelCapture::FOutputFrameBuffer::LockProduceBuffer()
```

[Разбор связанной реализации](symbols-0463.md#sym-462281)

Комментарий исходника

```
Gets the next available produce buffer. Might cause the buffer to grow by one up
to MaxSize.
@return A buffer ready to write to or null in the case of a full ring.
```

<a id="sym-462288"></a>

## UE::PixelCapture::FOutputFrameBuffer::ReleaseProduceBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OutputFrameBuffer.h, строка 45 · prototype

```
bool UE::PixelCapture::FOutputFrameBuffer::ReleaseProduceBuffer(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462282)

Комментарий исходника

```
Indicates that the previously acquired produce buffer has been filled and
ready to consume. Updates the consume position to this buffer.
```

<a id="sym-462289"></a>

## UE::PixelCapture::FOutputFrameBuffer::GetConsumeBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OutputFrameBuffer.h, строка 51 · prototype

```
TSharedPtr<IPixelCaptureOutputFrame> UE::PixelCapture::FOutputFrameBuffer::GetConsumeBuffer()
```

[Разбор связанной реализации](symbols-0463.md#sym-462283)

Комментарий исходника

```
Gets the newest buffer ready to consume.
@return Will always return a buffer ready to be consumed.
```

<a id="sym-462290"></a>

## UE::PixelCapture::FOutputFrameBuffer::Grow

Plugins/Media/PixelCapture/Source/PixelCapture/Private/OutputFrameBuffer.h, строка 60 · prototype

```
void UE::PixelCapture::FOutputFrameBuffer::Grow(int32 NewSize)
```

[Разбор связанной реализации](symbols-0463.md#sym-462284)

<a id="sym-462291"></a>

## __anon8d009f740111::CalcI010Size

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 7 · function

```
int __anon8d009f740111::CalcI010Size(int StrideY,int StrideUV,int Height)
```

AST · строки 7–10

```
9 Возвращает 2 * (StrideY * Height + (StrideUV + StrideUV) * ((Height + 1) / 2))
```

<a id="sym-462292"></a>

## FPixelCaptureBufferI010::FPixelCaptureBufferI010

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 13 · function

```
FPixelCaptureBufferI010::FPixelCaptureBufferI010(int InWidth,int InHeight)
```

AST · строки 13–20

```
14 Инициализирует — : Width(InWidth) , Height(InHeight) , StrideY(InWidth) , StrideUV((InWidth + 1) / 2)
19 Вызывает Data.SetNum(CalcI010Size(StrideY, StrideUV, Height))
```

<a id="sym-462293"></a>

## FPixelCaptureBufferI010::GetData

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 22 · function

```
const uint8_t * FPixelCaptureBufferI010::GetData() const
```

AST · строки 22–25

```
24 Возвращает reinterpret_cast<const uint8_t*>(Data.GetData())
```

<a id="sym-462294"></a>

## FPixelCaptureBufferI010::GetDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 27 · function

```
const uint16_t * FPixelCaptureBufferI010::GetDataY() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Data.GetData()
```

<a id="sym-462295"></a>

## FPixelCaptureBufferI010::GetDataU

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 32 · function

```
const uint16_t * FPixelCaptureBufferI010::GetDataU() const
```

AST · строки 32–35

```
34 Возвращает GetDataY() + GetDataSizeY()
```

<a id="sym-462296"></a>

## FPixelCaptureBufferI010::GetDataV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 37 · function

```
const uint16_t * FPixelCaptureBufferI010::GetDataV() const
```

AST · строки 37–40

```
39 Возвращает GetDataU() + GetDataSizeUV()
```

<a id="sym-462297"></a>

## FPixelCaptureBufferI010::GetMutableData

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 42 · function

```
uint8_t * FPixelCaptureBufferI010::GetMutableData()
```

AST · строки 42–45

```
44 Возвращает reinterpret_cast<uint8_t*>(Data.GetData())
```

<a id="sym-462298"></a>

## FPixelCaptureBufferI010::GetMutableDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 47 · function

```
uint16_t * FPixelCaptureBufferI010::GetMutableDataY()
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Data.GetData()
```

<a id="sym-462299"></a>

## FPixelCaptureBufferI010::GetMutableDataU

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 52 · function

```
uint16_t * FPixelCaptureBufferI010::GetMutableDataU()
```

AST · строки 52–55

```
54 Возвращает GetMutableDataY() + GetDataSizeY()
```

<a id="sym-462300"></a>

## FPixelCaptureBufferI010::GetMutableDataV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 57 · function

```
uint16_t * FPixelCaptureBufferI010::GetMutableDataV()
```

AST · строки 57–60

```
59 Возвращает GetMutableDataU() + GetDataSizeUV()
```

<a id="sym-462301"></a>

## FPixelCaptureBufferI010::GetDataSizeY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 62 · function

```
int FPixelCaptureBufferI010::GetDataSizeY() const
```

AST · строки 62–65

```
64 Возвращает StrideY * Height
```

<a id="sym-462302"></a>

## FPixelCaptureBufferI010::GetDataSizeUV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI010.cpp, строка 67 · function

```
int FPixelCaptureBufferI010::GetDataSizeUV() const
```

AST · строки 67–70

```
69 Возвращает StrideUV * ((Height + 1) / 2)
```

<a id="sym-462303"></a>

## __anonc33ebb190111::CalcI420Size

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 7 · function

```
int __anonc33ebb190111::CalcI420Size(int StrideY,int StrideUV,int Height)
```

AST · строки 7–10

```
9 Возвращает StrideY * Height + ((StrideUV + StrideUV) * ((Height + 1) / 2))
```

<a id="sym-462304"></a>

## FPixelCaptureBufferI420::FPixelCaptureBufferI420

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 13 · function

```
FPixelCaptureBufferI420::FPixelCaptureBufferI420(int InWidth,int InHeight)
```

AST · строки 13–20

```
14 Инициализирует — : Width(InWidth) , Height(InHeight) , StrideY(InWidth) , StrideUV((InWidth + 1) / 2)
19 Вызывает Data.SetNum(CalcI420Size(StrideY, StrideUV, Height))
```

<a id="sym-462305"></a>

## FPixelCaptureBufferI420::GetData

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 22 · function

```
const uint8_t * FPixelCaptureBufferI420::GetData() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Data.GetData()
```

<a id="sym-462306"></a>

## FPixelCaptureBufferI420::GetDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 27 · function

```
const uint8_t * FPixelCaptureBufferI420::GetDataY() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GetData()
```

<a id="sym-462307"></a>

## FPixelCaptureBufferI420::GetDataU

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 32 · function

```
const uint8_t * FPixelCaptureBufferI420::GetDataU() const
```

AST · строки 32–35

```
34 Возвращает GetDataY() + GetDataSizeY()
```

<a id="sym-462308"></a>

## FPixelCaptureBufferI420::GetDataV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 37 · function

```
const uint8_t * FPixelCaptureBufferI420::GetDataV() const
```

AST · строки 37–40

```
39 Возвращает GetDataU() + GetDataSizeUV()
```

<a id="sym-462309"></a>

## FPixelCaptureBufferI420::GetMutableData

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 42 · function

```
uint8_t * FPixelCaptureBufferI420::GetMutableData()
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Data.GetData()
```

<a id="sym-462310"></a>

## FPixelCaptureBufferI420::GetMutableDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 47 · function

```
uint8_t * FPixelCaptureBufferI420::GetMutableDataY()
```

Возвращает результат GetMutableData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetMutableData()
```

<a id="sym-462311"></a>

## FPixelCaptureBufferI420::GetMutableDataU

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 52 · function

```
uint8_t * FPixelCaptureBufferI420::GetMutableDataU()
```

AST · строки 52–55

```
54 Возвращает GetMutableDataY() + GetDataSizeY()
```

<a id="sym-462312"></a>

## FPixelCaptureBufferI420::GetMutableDataV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 57 · function

```
uint8_t * FPixelCaptureBufferI420::GetMutableDataV()
```

AST · строки 57–60

```
59 Возвращает GetMutableDataU() + GetDataSizeUV()
```

<a id="sym-462313"></a>

## FPixelCaptureBufferI420::GetDataSizeY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 62 · function

```
int FPixelCaptureBufferI420::GetDataSizeY() const
```

AST · строки 62–65

```
64 Возвращает StrideY * Height
```

<a id="sym-462314"></a>

## FPixelCaptureBufferI420::GetDataSizeUV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferI420.cpp, строка 67 · function

```
int FPixelCaptureBufferI420::GetDataSizeUV() const
```

AST · строки 67–70

```
69 Возвращает StrideUV * ((Height + 1) / 2)
```

<a id="sym-462315"></a>

## __anon9792fd810111::CalcNV12Size

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 7 · function

```
int __anon9792fd810111::CalcNV12Size(int StrideY,int StrideUV,int Height)
```

AST · строки 7–10

```
9 Возвращает StrideY * Height + (StrideUV * ((Height + 1) / 2))
```

<a id="sym-462316"></a>

## FPixelCaptureBufferNV12::FPixelCaptureBufferNV12

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 13 · function

```
FPixelCaptureBufferNV12::FPixelCaptureBufferNV12(int InWidth,int InHeight)
```

AST · строки 13–20

```
14 Инициализирует — : Width(InWidth) , Height(InHeight) , StrideY(InWidth) , StrideUV(InWidth)
19 Вызывает Data.SetNum(CalcNV12Size(StrideY, StrideUV, Height))
```

<a id="sym-462317"></a>

## FPixelCaptureBufferNV12::GetData

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 22 · function

```
const uint8_t * FPixelCaptureBufferNV12::GetData() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Data.GetData()
```

<a id="sym-462318"></a>

## FPixelCaptureBufferNV12::GetDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 27 · function

```
const uint8_t * FPixelCaptureBufferNV12::GetDataY() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GetData()
```

<a id="sym-462319"></a>

## FPixelCaptureBufferNV12::GetDataUV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 32 · function

```
const uint8_t * FPixelCaptureBufferNV12::GetDataUV() const
```

AST · строки 32–35

```
34 Возвращает GetDataY() + GetDataSizeY()
```

<a id="sym-462320"></a>

## FPixelCaptureBufferNV12::GetMutableData

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 37 · function

```
uint8_t * FPixelCaptureBufferNV12::GetMutableData()
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Data.GetData()
```

<a id="sym-462321"></a>

## FPixelCaptureBufferNV12::GetMutableDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 42 · function

```
uint8_t * FPixelCaptureBufferNV12::GetMutableDataY()
```

Возвращает результат GetMutableData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GetMutableData()
```

<a id="sym-462322"></a>

## FPixelCaptureBufferNV12::GetMutableDataUV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 47 · function

```
uint8_t * FPixelCaptureBufferNV12::GetMutableDataUV()
```

AST · строки 47–50

```
49 Возвращает GetMutableDataY() + GetDataSizeY()
```

<a id="sym-462323"></a>

## FPixelCaptureBufferNV12::GetDataSizeY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 52 · function

```
int FPixelCaptureBufferNV12::GetDataSizeY() const
```

AST · строки 52–55

```
54 Возвращает StrideY * Height
```

<a id="sym-462324"></a>

## FPixelCaptureBufferNV12::GetDataSizeUV

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureBufferNV12.cpp, строка 57 · function

```
int FPixelCaptureBufferNV12::GetDataSizeUV() const
```

AST · строки 57–60

```
59 Возвращает StrideUV * ((Height + 1) / 2)
```

<a id="sym-462325"></a>

## UE::PixelCapture::MarkCPUWorkStart

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 9 · function

```
void UE::PixelCapture::MarkCPUWorkStart(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 9–18

```
11 Если (!OutputBuffer)
13   Вызывает UE_LOGF(LogPixelCapture, Warning, "Unable to update metadata on a null output buffer!")
14   Завершает вызов без значения
17 Записывает в OutputBuffer->Metadata.CaptureProcessCPUStartCycles значение FPlatformTime::Cycles64()
```

<a id="sym-462326"></a>

## UE::PixelCapture::MarkCPUWorkEnd

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 20 · function

```
void UE::PixelCapture::MarkCPUWorkEnd(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 20–37

```
22 Если (!OutputBuffer)
24   Вызывает UE_LOGF(LogPixelCapture, Warning, "Unable to update metadata on a null output buffer!")
25   Завершает вызов без значения
28 Объявляет — const uint64 CyclesNow = FPlatformTime::Cycles64();
30 Если (OutputBuffer->Metadata.CaptureProcessCPUStartCycles == 0)
32   Записывает в OutputBuffer->Metadata.CaptureProcessCPUStartCycles значение CyclesNow
35 Записывает в OutputBuffer->Metadata.CaptureProcessCPUEndCycles значение CyclesNow
36 Записывает в OutputBuffer->Metadata.CaptureProcessGPUEnqueueStartCycles значение CyclesNow
```

<a id="sym-462327"></a>

## UE::PixelCapture::MarkGPUWorkStart

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 39 · function

```
void UE::PixelCapture::MarkGPUWorkStart(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 39–56

```
41 Если (!OutputBuffer)
43   Вызывает UE_LOGF(LogPixelCapture, Warning, "Unable to update metadata on a null output buffer!")
44   Завершает вызов без значения
47 Объявляет — const uint64 CyclesNow = FPlatformTime::Cycles64();
49 Если (OutputBuffer->Metadata.CaptureProcessGPUEnqueueStartCycles == 0)
51   Записывает в OutputBuffer->Metadata.CaptureProcessGPUEnqueueStartCycles значение CyclesNow
54 Записывает в OutputBuffer->Metadata.CaptureProcessGPUEnqueueEndCycles значение CyclesNow
55 Записывает в OutputBuffer->Metadata.CaptureProcessGPUStartCycles значение CyclesNow
```

<a id="sym-462328"></a>

## UE::PixelCapture::MarkGPUWorkEnd

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 58 · function

```
void UE::PixelCapture::MarkGPUWorkEnd(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 58–75

```
60 Если (!OutputBuffer)
62   Вызывает UE_LOGF(LogPixelCapture, Warning, "Unable to update metadata on a null output buffer!")
63   Завершает вызов без значения
66 Объявляет — const uint64 CyclesNow = FPlatformTime::Cycles64();
68 Если (OutputBuffer->Metadata.CaptureProcessGPUStartCycles == 0)
70   Записывает в OutputBuffer->Metadata.CaptureProcessGPUStartCycles значение CyclesNow
73 Записывает в OutputBuffer->Metadata.CaptureProcessGPUEndCycles значение CyclesNow
74 Записывает в OutputBuffer->Metadata.CaptureProcessPostGPUStartCycles значение CyclesNow
```

<a id="sym-462329"></a>

## FPixelCaptureCapturer::FPixelCaptureCapturer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 78 · function

```
FPixelCaptureCapturer::FPixelCaptureCapturer(FPixelCaptureCapturerConfig Config)
```

AST · строки 78–81

```
79 Инициализирует — : Config(Config)
80 Пустое тело функции.
```

<a id="sym-462330"></a>

## FPixelCaptureCapturer::~FPixelCaptureCapturer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 84 · prototype

```
FPixelCaptureCapturer::~FPixelCaptureCapturer()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462331"></a>

## FPixelCaptureCapturer::ReadOutput

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 86 · function

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturer::ReadOutput()
```

AST · строки 86–93

```
88 Если (bHasOutput)
90   Возвращает Buffer->GetConsumeBuffer()
92 Возвращает nullptr
```

<a id="sym-462332"></a>

## FPixelCaptureCapturer::Capture

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 95 · function

```
void FPixelCaptureCapturer::Capture(const IPixelCaptureInputFrame & InputFrame)
```

AST · строки 95–119

```
97 Если (IsBusy())
99   Завершает вызов без значения
102 Если (!IsInitialized())
104   Вызывает Initialize(InputFrame.GetWidth(), InputFrame.GetHeight())
107 Вызывает checkf(InputFrame.GetWidth() == ExpectedInputWidth && InputFrame.GetHeight() == ExpectedInputHeight, TEXT("Capturer input resolution changes are not supported"))
109 Объявляет — TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer = Buffer->LockProduceBuffer();
110 Если (!OutputBuffer)
112   Вызывает UE_LOGF(LogPixelCapture, Error, "Failed to obtain a produce buffer.")
113   Завершает вызов без значения
116 Вызывает InitMetadata(InputFrame.Metadata.Copy(), OutputBuffer)
118 Вызывает BeginProcess(InputFrame, OutputBuffer)
```

<a id="sym-462333"></a>

## FPixelCaptureCapturer::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 121 · function

```
void FPixelCaptureCapturer::Initialize(int32 InputWidth,int32 InputHeight)
```

AST · строки 121–129

```
123 Записывает в Buffer значение MakeUnique<UE::PixelCapture::FOutputFrameBuffer>()
124 Вызывает Buffer->Reset(3, 32, [this, InputWidth, InputHeight]() { return TSharedPtr<IPixelCaptureOutputFrame>(CreateOutputBuffer(InputWidth, InputHeight)); })
125 Записывает в ExpectedInputWidth значение InputWidth
126 Записывает в ExpectedInputHeight значение InputHeight
127 Записывает в bHasOutput значение false
128 Записывает в bInitialized значение true
```

<a id="sym-462334"></a>

## FPixelCaptureCapturer::Initialize::__anonc7bfb6860102

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 124 · function

```
FPixelCaptureCapturer::Initialize::__anonc7bfb6860102()
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this, InputWidth, InputHeight]
124 Возвращает TSharedPtr<IPixelCaptureOutputFrame>(CreateOutputBuffer(InputWidth, InputHeight))
```

<a id="sym-462335"></a>

## FPixelCaptureCapturer::InitMetadata

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 131 · function

```
void FPixelCaptureCapturer::InitMetadata(FPixelCaptureFrameMetadata Metadata,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST с фрагментами · строки 131–159

```
133 Если (!OutputBuffer)
135   Вызывает UE_LOGF(LogPixelCapture, Warning, "Unable to update metadata on a null output buffer!")
136   Завершает вызов без значения
139 Записывает в Metadata.Id значение FrameId.Increment()
140 Записывает в Metadata.ProcessName значение GetCapturerName()
142 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutputBuffer->Metadata = Metadata;
144 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Reset all the capture timestamps OutputBuffer->Metadata.CaptureStartCyles = 0;
148 Записывает в OutputBuffer->Metadata.CaptureEndCyles значение 0
149 Записывает в OutputBuffer->Metadata.CaptureProcessCPUStartCycles значение 0
150 Записывает в OutputBuffer->Metadata.CaptureProcessCPUEndCycles значение 0
151 Записывает в OutputBuffer->Metadata.CaptureProcessGPUEnqueueStartCycles значение 0
152 Записывает в OutputBuffer->Metadata.CaptureProcessGPUEnqueueEndCycles значение 0
153 Записывает в OutputBuffer->Metadata.CaptureProcessGPUStartCycles значение 0
154 Записывает в OutputBuffer->Metadata.CaptureProcessGPUEndCycles значение 0
155 Записывает в OutputBuffer->Metadata.CaptureProcessPostGPUStartCycles значение 0
156 Записывает в OutputBuffer->Metadata.CaptureProcessPostGPUEndCycles значение 0
158 Записывает в OutputBuffer->Metadata.CaptureStartCyles значение FPlatformTime::Cycles64()
```

<a id="sym-462336"></a>

## FPixelCaptureCapturer::FinalizeMetadata

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 161 · function

```
void FPixelCaptureCapturer::FinalizeMetadata(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 161–177

```
163 Если (!OutputBuffer)
165   Вызывает UE_LOGF(LogPixelCapture, Warning, "Unable to update metadata on a null output buffer!")
166   Завершает вызов без значения
169 Объявляет — const uint64 CyclesNow = FPlatformTime::Cycles64();
171 Если (OutputBuffer->Metadata.CaptureProcessPostGPUEndCycles == 0)
173   Записывает в OutputBuffer->Metadata.CaptureProcessPostGPUEndCycles значение CyclesNow
176 Записывает в OutputBuffer->Metadata.CaptureEndCyles значение CyclesNow
```

<a id="sym-462337"></a>

## FPixelCaptureCapturer::EndProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturer.cpp, строка 179 · function

```
void FPixelCaptureCapturer::EndProcess(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 179–198

```
181 Если (!OutputBuffer)
183   Вызывает UE_LOGF(LogPixelCapture, Warning, "Unable to end process on a null output buffer!")
184   Завершает вызов без значения
187 Вызывает FinalizeMetadata(OutputBuffer)
189 Если (Buffer->ReleaseProduceBuffer(OutputBuffer))
191   Записывает в bHasOutput значение true
192   Вызывает OnComplete.Broadcast()
194 Иначе
196   Записывает в bHasOutput значение false
```

<a id="sym-462338"></a>

## FPixelCaptureCapturerI420::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420.cpp, строка 8 · function

```
TSharedPtr<FPixelCaptureCapturerI420> FPixelCaptureCapturerI420::Create(FPixelCaptureCapturerConfig Config)
```

AST · строки 8–11

```
10 Возвращает TSharedPtr<FPixelCaptureCapturerI420>(new FPixelCaptureCapturerI420(Config))
```

<a id="sym-462339"></a>

## FPixelCaptureCapturerI420::FPixelCaptureCapturerI420

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420.cpp, строка 13 · function

```
FPixelCaptureCapturerI420::FPixelCaptureCapturerI420(FPixelCaptureCapturerConfig & Config)
```

AST · строки 13–16

```
14 Инициализирует — : FPixelCaptureCapturer(Config)
15 Пустое тело функции.
```

<a id="sym-462340"></a>

## FPixelCaptureCapturerI420::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420.cpp, строка 18 · function

```
void FPixelCaptureCapturerI420::Initialize(int32 InputWidth,int32 InputHeight)
```

Передаёт управление FPixelCaptureCapturer::Initialize с аргументами InputWidth, InputHeight. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FPixelCaptureCapturer::Initialize(InputWidth, InputHeight)
```

<a id="sym-462341"></a>

## FPixelCaptureCapturerI420::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420.cpp, строка 23 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerI420::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 23–26

```
25 Возвращает new FPixelCaptureOutputFrameI420(MakeShared<FPixelCaptureBufferI420>(InputWidth, InputHeight))
```

<a id="sym-462342"></a>

## FPixelCaptureCapturerI420::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420.cpp, строка 28 · function

```
void FPixelCaptureCapturerI420::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 28–45

```
30 Вызывает SetIsBusy(true)
32 Вызывает checkf(InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_I420), TEXT("Incorrect source frame coming into frame capture process, expected FORMAT_I420 frame."))
34 Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
37 Объявляет — const FPixelCaptureInputFrameI420& SourceFrame = StaticCast<const FPixelCaptureInputFrameI420&>(InputFrame);
38 Объявляет — TSharedPtr<FPixelCaptureOutputFrameI420> OutputI420Buffer = StaticCastSharedPtr<FPixelCaptureOutputFrameI420>(OutputBuffer);
39 Вызывает OutputI420Buffer->GetI420Buffer()->Copy(*SourceFrame.GetBuffer())
41 Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
43 Вызывает EndProcess(OutputBuffer)
44 Вызывает SetIsBusy(false)
```

<a id="sym-462343"></a>

## FPixelCaptureCapturerI420ToRHI::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420ToRHI.cpp, строка 18 · function

```
TSharedPtr<FPixelCaptureCapturerI420ToRHI> FPixelCaptureCapturerI420ToRHI::Create(FPixelCaptureCapturerConfig Config)
```

AST · строки 18–21

```
20 Возвращает TSharedPtr<FPixelCaptureCapturerI420ToRHI>(new FPixelCaptureCapturerI420ToRHI(Config))
```

<a id="sym-462344"></a>

## FPixelCaptureCapturerI420ToRHI::FPixelCaptureCapturerI420ToRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420ToRHI.cpp, строка 23 · function

```
FPixelCaptureCapturerI420ToRHI::FPixelCaptureCapturerI420ToRHI(FPixelCaptureCapturerConfig & Config)
```

AST · строки 23–26

```
24 Инициализирует — : FPixelCaptureCapturer(Config)
25 Пустое тело функции.
```

<a id="sym-462345"></a>

## FPixelCaptureCapturerI420ToRHI::~FPixelCaptureCapturerI420ToRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420ToRHI.cpp, строка 28 · function

```
FPixelCaptureCapturerI420ToRHI::~FPixelCaptureCapturerI420ToRHI()
```

AST · строки 28–34

```
30 Если (ARGBBuffer)
32   Операция — delete[] ARGBBuffer
```

<a id="sym-462346"></a>

## FPixelCaptureCapturerI420ToRHI::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420ToRHI.cpp, строка 36 · function

```
void FPixelCaptureCapturerI420ToRHI::Initialize(int32 InputWidth,int32 InputHeight)
```

AST · строки 36–44

```
38 Записывает в Config.OutputResolution значение { InputWidth, InputHeight }
40 Объявляет — const uint32_t Size = webrtc::CalcBufferSize(webrtc::VideoType::kARGB, Config.OutputResolution.X, Config.OutputResolution.Y);
41 Записывает в ARGBBuffer значение new uint8_t[Size]
43 Вызывает FPixelCaptureCapturer::Initialize(InputWidth, InputHeight)
```

<a id="sym-462347"></a>

## FPixelCaptureCapturerI420ToRHI::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420ToRHI.cpp, строка 46 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerI420ToRHI::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 46–77

```
49 Объявляет — EPixelFormat PixelFormat = RHIGetInterfaceType() == ERHIInterfaceType::OpenGL ? PF_R8G8B8A8 : PF_B8G8R8A8;
51 Объявляет — FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("FPixelCaptureCapturerI420ToRHI Texture"), InputWidth, InputHeight, PixelFormat) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::CPUWritable | ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::Present) .DetermineInititialState();
58 Если (Config.bIsSRGB)
60   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::SRGB)
63 Ветка препроцессора — #if !PLATFORM_ANDROID
65   Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
67     Вызывает TextureDesc.AddFlags(ETextureCreateFlags::External)
69   Иначе
71     Вызывает TextureDesc.AddFlags(ETextureCreateFlags::Shared)
75 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
76 Возвращает new FPixelCaptureOutputFrameRHI(RHICmdList.CreateTexture(TextureDesc))
```

<a id="sym-462348"></a>

## FPixelCaptureCapturerI420ToRHI::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420ToRHI.cpp, строка 79 · function

```
void FPixelCaptureCapturerI420ToRHI::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 79–124

```
81 Вызывает SetIsBusy(true)
83 Если (InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_I420))
85   Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
87   Объявляет — const FPixelCaptureInputFrameI420& SourceFrame = StaticCast<const FPixelCaptureInputFrameI420&>(InputFrame);
88   Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = SourceFrame.GetBuffer();
89   Объявляет — TSharedPtr<FPixelCaptureOutputFrameRHI> OutputTexture = StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputBuffer);
91   Объявляет — uint32 FourCC = (RHIGetInterfaceType() == ERHIInterfaceType::OpenGL) ? libyuv::FOURCC_ABGR : libyuv::FOURCC_ARGB;
94   Вызывает libyuv::ConvertFromI420( I420Buffer->GetDataY(), I420Buffer->GetStrideY(), I420Buffer->GetDataU(), I420Buffer->GetStrideUV(), I420Buffer->GetDataV(), I420Buffer->GetStrideUV(), ARGBBuffer, 0, I420Buffer->GetWidth(), I420Buffer->GetHeight(), FourCC)
102   Объявляет — TWeakPtr<FPixelCaptureCapturerI420ToRHI> WeakSelf = StaticCastSharedRef<FPixelCaptureCapturerI420ToRHI>(AsShared());
103   Вызывает ENQUEUE_RENDER_COMMAND(I420toRHI) ([WeakSelf, OutputTexture](FRHICommandListImmediate& RHICmdList) -> void { if (TSharedPtr<FPixelCaptureCapturerI420ToRHI> Self = WeakSelf.Pin()) { UE::PixelCapture::MarkGPUWorkStart(OutputTexture); // update our staging texture FUpdateTextureRegion2D Region(0, 0, 0, 0, Self->Config.OutputResolution.X, Self->Config.OutputResolution.Y); RHICmdList.UpdateTexture2D(OutputTexture->GetFrameTexture(), 0, Region, Self->Config.OutputResolution.X * 4, Self->ARGBBuffer); UE::PixelCapture::MarkGPUWorkEnd(OutputTexture); Self->EndProcess(OutputTexture); Self->SetIsBusy(false); } })
118   Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
120 Иначе
122   Вызывает unimplemented()
```

<a id="sym-462349"></a>

## FPixelCaptureCapturerI420ToRHI::BeginProcess::__anona1534a4b0102

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerI420ToRHI.cpp, строка 104 · function

```
void FPixelCaptureCapturerI420ToRHI::BeginProcess::__anona1534a4b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 104–116

```
104 Захват лямбды — [WeakSelf, OutputTexture]
105 Если (TSharedPtr<FPixelCaptureCapturerI420ToRHI> Self = WeakSelf.Pin())
107   Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputTexture)
110   Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, Self->Config.OutputResolution.X, Self->Config.OutputResolution.Y);
111   Вызывает RHICmdList.UpdateTexture2D(OutputTexture->GetFrameTexture(), 0, Region, Self->Config.OutputResolution.X * 4, Self->ARGBBuffer)
113   Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputTexture)
114   Вызывает Self->EndProcess(OutputTexture)
115   Вызывает Self->SetIsBusy(false)
```

<a id="sym-462350"></a>

## FPixelCaptureCapturerLayered::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerLayered.cpp, строка 8 · function

```
TSharedPtr<FPixelCaptureCapturerLayered> FPixelCaptureCapturerLayered::Create(IPixelCaptureCapturerSource * InCapturerSource,int32 InDestinationFormat,TArray<FIntPoint> InOutputResolutions)
```

AST · строки 8–20

```
10 Объявляет — TSharedPtr<FPixelCaptureCapturerLayered> LayeredCapturer = TSharedPtr<FPixelCaptureCapturerLayered>(new FPixelCaptureCapturerLayered(InCapturerSource, InDestinationFormat));
12 Перебор — for (FIntPoint OutputResolution : InOutputResolutions)
14   Объявляет — TSharedPtr<FPixelCaptureCapturer> CaptureProcess = InCapturerSource->CreateCapturer(InDestinationFormat, OutputResolution);
15   Вызывает CaptureProcess->OnComplete.AddSP(LayeredCapturer.ToSharedRef(), &FPixelCaptureCapturerLayered::OnCaptureComplete)
16   Вызывает LayeredCapturer->LayerCapturers.Add(OutputResolution, CaptureProcess)
19 Возвращает LayeredCapturer
```

<a id="sym-462351"></a>

## FPixelCaptureCapturerLayered::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerLayered.cpp, строка 22 · function

```
TSharedPtr<FPixelCaptureCapturerLayered> FPixelCaptureCapturerLayered::Create(IPixelCaptureCapturerSource * InCapturerSource,int32 InDestinationFormat,TArray<float> InLayerScales)
```

AST · строки 22–25

```
24 Возвращает TSharedPtr<FPixelCaptureCapturerLayered>(new FPixelCaptureCapturerLayered(InCapturerSource, InDestinationFormat))
```

<a id="sym-462352"></a>

## FPixelCaptureCapturerLayered::FPixelCaptureCapturerLayered

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerLayered.cpp, строка 27 · function

```
FPixelCaptureCapturerLayered::FPixelCaptureCapturerLayered(IPixelCaptureCapturerSource * InCapturerSource,int32 InDestinationFormat)
```

AST · строки 27–31

```
28 Инициализирует — : CapturerSource(InCapturerSource) , DestinationFormat(InDestinationFormat)
30 Пустое тело функции.
```

<a id="sym-462353"></a>

## FPixelCaptureCapturerLayered::ReadOutput

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerLayered.cpp, строка 33 · function

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerLayered::ReadOutput(FIntPoint LayerSize)
```

AST · строки 33–47

```
35 Объявляет — FScopeLock LayersLock(&LayersGuard);
36 Если (LayerCapturers.Contains(LayerSize))
38   Возвращает LayerCapturers[LayerSize]->ReadOutput()
42 Объявляет — TSharedPtr<FPixelCaptureCapturer> CaptureProcess = CapturerSource->CreateCapturer(DestinationFormat, LayerSize);
43 Вызывает CaptureProcess->OnComplete.AddSP(AsShared(), &FPixelCaptureCapturerLayered::OnCaptureComplete)
44 Вызывает LayerCapturers.Add(LayerSize, CaptureProcess)
46 Возвращает nullptr
```

<a id="sym-462354"></a>

## FPixelCaptureCapturerLayered::OnCaptureComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerLayered.cpp, строка 49 · function

```
void FPixelCaptureCapturerLayered::OnCaptureComplete()
```

Передаёт управление OnComplete.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает OnComplete.Broadcast()
```

<a id="sym-462355"></a>

## FPixelCaptureCapturerLayered::Capture

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerLayered.cpp, строка 54 · function

```
void FPixelCaptureCapturerLayered::Capture(const IPixelCaptureInputFrame & SourceFrame)
```

AST · строки 54–68

```
57 Объявляет — TArray<TSharedPtr<FPixelCaptureCapturer>> TempLayerCapturers;
59 Объявляет — FScopeLock LayersLock(&LayersGuard);
60 Вызывает LayerCapturers.GenerateValueArray(TempLayerCapturers)
64 Перебор — for (auto& LayerCapturer : TempLayerCapturers)
66   Вызывает LayerCapturer->Capture(SourceFrame)
```

<a id="sym-462356"></a>

## SHADER_PARAMETER_RDG_TEXTURE

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 18 · function

```
FWriteFenceParameters, SHADER_PARAMETER_RDG_TEXTURE(Texture2D,Texture)
```

Границы Ctags · строки 18–38

```
26 Вызывает check(Format == PixelCaptureBufferFormat::FORMAT_RHI)
28 Объявляет — TSharedPtr<IPixelCaptureOutputFrame> OutputFrame;
29 Если (!OutputFrames.RemoveAndCopyValue(BaseData.SourceFrameNumberRenderThread, OutputFrame) || !OutputFrame)
31   Вызывает UE_LOGFMT(LogPixelCapture, Warning, "UPixelCaptureMediaCapture::OnRHIResourceCaptured_AnyThread: No output frame set for frame number {0}!", BaseData.SourceFrameNumberRenderThread)
32   Завершает вызов без значения
35 Вызывает StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputFrame)->SetFrameTexture(Texture)
37 Вызывает OnCaptureComplete.Broadcast(OutputFrame)
```

<a id="sym-462357"></a>

## UPixelCaptureMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 40 · function

```
void UPixelCaptureMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & BaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> UserData,FTextureRHIRef Texture)
```

Передаёт управление OnRHIResourceCaptured_AnyThread с аргументами BaseData, UserData, Texture. Сам вызов записан как отдельная инструкция.

AST · строки 40–47

```
46 Вызывает OnRHIResourceCaptured_AnyThread(BaseData, UserData, Texture)
```

<a id="sym-462358"></a>

## UPixelCaptureMediaCapture::OnFrameCaptured_AnyThread

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 49 · function

```
void UPixelCaptureMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & BaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> UserData,const FMediaCaptureResourceData & ResourceData)
```

AST · строки 49–79

```
54 Вызывает check(Format == PixelCaptureBufferFormat::FORMAT_I420)
56 Объявляет — TSharedPtr<IPixelCaptureOutputFrame> OutputFrame;
57 Если (!OutputFrames.RemoveAndCopyValue(BaseData.SourceFrameNumberRenderThread, OutputFrame) || !OutputFrame)
59   Вызывает UE_LOGFMT(LogPixelCapture, Warning, "UPixelCaptureMediaCapture::OnFrameCaptured_AnyThread: No output frame set for frame number {0}!", BaseData.SourceFrameNumberRenderThread)
60   Завершает вызов без значения
63 Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = MakeShared<FPixelCaptureBufferI420>(ResourceData.Width, ResourceData.Height);
64 Вызывает libyuv::ARGBToI420( static_cast<uint8*>(ResourceData.Buffer), ResourceData.BytesPerRow, I420Buffer->GetMutableDataY(), I420Buffer->GetStrideY(), I420Buffer->GetMutableDataU(), I420Buffer->GetStrideUV(), I420Buffer->GetMutableDataV(), I420Buffer->GetStrideUV(), I420Buffer->GetWidth(), I420Buffer->GetHeight())
76 Вызывает StaticCastSharedPtr<FPixelCaptureOutputFrameI420>(OutputFrame)->SetI420Buffer(I420Buffer)
78 Вызывает OnCaptureComplete.Broadcast(OutputFrame)
```

<a id="sym-462359"></a>

## UPixelCaptureMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 81 · function

```
void UPixelCaptureMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 81–91

```
89 Объявляет — FMediaCaptureResourceData ResourceData{ .Buffer = InBuffer, .Width = Width, .Height = Height, .BytesPerRow = BytesPerRow };
90 Вызывает OnFrameCaptured_AnyThread(InBaseData, InUserData, ResourceData)
```

<a id="sym-462360"></a>

## UPixelCaptureMediaCapture::OnCustomCapture_RenderingThread

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 93 · function

```
void UPixelCaptureMediaCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

AST с фрагментами · строки 93–205

```
103 Объявляет — bool bRequiresFormatConversion = InSourceTexture->Desc.Format != OutputTexture->Desc.Format;
104 Если (InSourceTexture->Desc.Format == OutputTexture->Desc.Format && InSourceTexture->Desc.Extent.X == OutputTexture->Desc.Extent.X && InSourceTexture->Desc.Extent.Y == OutputTexture->Desc.Extent.Y)
109   Вызывает AddDrawTexturePass( GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), InSourceTexture, OutputTexture, FRDGDrawTextureInfo())
116 Иначе
118   Ветка препроцессора — #if PLATFORM_APPLE
120     Объявляет — FRDGTextureRef StagingTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(FIntPoint(OutputTexture->Desc.Extent.X, OutputTexture->Desc.Extent.Y), OutputTexture->Desc.Format, OutputTexture->Desc.ClearValue, ETextureCreateFlags::RenderTargetable), TEXT("PixelStreamingMediaIOCapture Staging"));
121     Объявляет — FScreenPassTextureViewport StagingViewport(StagingTexture);
124   Объявляет — FScreenPassTextureViewport InputViewport(InSourceTexture);
125   Объявляет — FScreenPassTextureViewport OutputViewport(OutputTexture);
127   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
128   Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
131   Объявляет — int32 MediaConversionOperation = 0;
132   Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
133   Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(MediaConversionOperation)
136   Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), InSourceTexture->Desc.Extent);
138   Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
139   Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* PixelShaderParameters = PixelShader->AllocateAndSetParameters( GraphBuilder, InSourceTexture, #if PLATFORM_APPLE StagingTexture #else OutputTexture #endif );
149   Объявляет — FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
150   Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
152   Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("PixelStreamingEpicRtcMediaIOCapture Swizzle"), FScreenPassViewInfo(), #if PLATFORM_APPLE StagingViewport, #else OutputViewport, #endif InputViewport, VertexShader, PixelShader, PixelShaderParameters)
167   Ветка препроцессора — #if PLATFORM_APPLE
169     Вызывает AddDrawTexturePass( GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), StagingTexture, OutputTexture, FRDGDrawTextureInfo())
178 Если (UseExperimentalScheduling() && ShouldCaptureRHIResource())
180   Объявляет — TWeakObjectPtr<UPixelCaptureMediaCapture> WeakThis(this);
182   Объявляет — FWriteFenceParameters* PassParams = GraphBuilder.AllocParameters<FWriteFenceParameters>();
183   Записывает в PassParams->Texture значение OutputTexture
186   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("UPixelCaptureMediaCapture WriteFence"), PassParams, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [WeakThis, PassParams](FRDGAsyncTask, FRHICommandList& RHICmdList) { if (!WeakThis.IsValid()) { return; } if (TStrongObjectPtr<UPixelCaptureMediaCapture> This = WeakThis.Pin()) { FGPUFenceRHIRef Fence = GDynamicRHI->RHICreateGPUFence(TEXT("UPixelCaptureMediaCapture Fence")); This->Fences.Add(reinterpret_cast<uintptr_t>(PassParams->Texture->GetRHI()), Fence); RHICmdList.WriteGPUFence(Fence); } })
```

<a id="sym-462361"></a>

## UPixelCaptureMediaCapture::OnCustomCapture_RenderingThread::__anon886b551a0102

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 190 · function

```
UPixelCaptureMediaCapture::OnCustomCapture_RenderingThread::__anon886b551a0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 190–202

```
190 Захват лямбды — [WeakThis, PassParams]
191 Если (!WeakThis.IsValid())
193   Завершает вызов без значения
196 Если (TStrongObjectPtr<UPixelCaptureMediaCapture> This = WeakThis.Pin())
198   Объявляет — FGPUFenceRHIRef Fence = GDynamicRHI->RHICreateGPUFence(TEXT("UPixelCaptureMediaCapture Fence"));
199   Вызывает This->Fences.Add(reinterpret_cast<uintptr_t>(PassParams->Texture->GetRHI()), Fence)
200   Вызывает RHICmdList.WriteGPUFence(Fence)
```

<a id="sym-462362"></a>

## UPixelCaptureMediaCapture::GetOutputTextureFlags

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 207 · function

```
ETextureCreateFlags UPixelCaptureMediaCapture::GetOutputTextureFlags() const
```

AST · строки 207–231

```
209 Объявляет — ETextureCreateFlags Flags = TexCreate_None;
210 Ветка препроцессора — #if PLATFORM_APPLE
211   Обновляет Flags операцией |= с TexCreate_CPUReadback
212   Ветка препроцессора — #else
213     Обновляет Flags операцией |= с TexCreate_RenderTargetable | TexCreate_UAV
215     Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
217       Обновляет Flags операцией |= с TexCreate_External
219     Иначе
219       Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11 || RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
221         Обновляет Flags операцией |= с TexCreate_Shared
225 Если (bIsSRGB)
227   Обновляет Flags операцией |= с TexCreate_SRGB
230 Возвращает Flags
```

<a id="sym-462363"></a>

## UPixelCaptureMediaCapture::WaitForGPU

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 233 · function

```
void UPixelCaptureMediaCapture::WaitForGPU(FRHITexture * InRHITexture)
```

AST · строки 233–267

```
235 Объявляет — constexpr float SleepTimeSeconds = 50 * 1E-6f;
236 Объявляет — FGPUFenceRHIRef Fence;
238 Объявляет — double MaxWaitTime = FPlatformTime::Seconds() + 0.1;
239 Цикл с условием — while (!Fences.RemoveAndCopyValue(reinterpret_cast<uintptr_t>(InRHITexture), Fence))
241   Если (FPlatformTime::Seconds() >= MaxWaitTime)
243     Вызывает UE_LOGFMT(LogPixelCapture, Error, "UPixelCaptureMediaCapture::WaitForGPU: Timed out waiting for fence to be added in pass!")
244     Завершает вызов без значения
247   Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
250 Если (!Fence.IsValid())
252   Вызывает UE_LOGFMT(LogPixelCapture, Error, "UPixelCaptureMediaCapture::WaitForGPU: Found fence is invalid!")
253   Завершает вызов без значения
256 Записывает в MaxWaitTime значение FPlatformTime::Seconds() + 0.1
257 Цикл с условием — while (!Fence->Poll())
259   Если (FPlatformTime::Seconds() >= MaxWaitTime)
261     Вызывает UE_LOGFMT(LogPixelCapture, Error, "UPixelCaptureMediaCapture::WaitForGPU: Timed out waiting for fence to be written!")
262     Завершает вызов без значения
265   Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
```

<a id="sym-462364"></a>

## FPixelCaptureCapturerMediaCapture::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 269 · function

```
TSharedPtr<FPixelCaptureCapturerMediaCapture> FPixelCaptureCapturerMediaCapture::Create(FPixelCaptureCapturerConfig Config,int32 InFormat)
```

AST · строки 269–282

```
271 Объявляет — TSharedPtr<FPixelCaptureCapturerMediaCapture> Capturer = TSharedPtr<FPixelCaptureCapturerMediaCapture>(new FPixelCaptureCapturerMediaCapture(Config, InFormat));
273 Объявляет — TWeakPtr<FPixelCaptureCapturerMediaCapture> WeakCapturer = Capturer;
274 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakCapturer]() { if (TSharedPtr<FPixelCaptureCapturerMediaCapture> PinnedCapturer = WeakCapturer.Pin()) { PinnedCapturer->InitializeMediaCapture(); } })
281 Возвращает Capturer
```

<a id="sym-462365"></a>

## FPixelCaptureCapturerMediaCapture::Create::__anon886b551a0202

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 274 · function

```
FPixelCaptureCapturerMediaCapture::Create::__anon886b551a0202()
```

Лямбда AST · строки 274–279

```
274 Захват лямбды — [WeakCapturer]
275 Если (TSharedPtr<FPixelCaptureCapturerMediaCapture> PinnedCapturer = WeakCapturer.Pin())
277   Вызывает PinnedCapturer->InitializeMediaCapture()
```

<a id="sym-462366"></a>

## FPixelCaptureCapturerMediaCapture::FPixelCaptureCapturerMediaCapture

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 284 · function

```
FPixelCaptureCapturerMediaCapture::FPixelCaptureCapturerMediaCapture(FPixelCaptureCapturerConfig & Config,int32 InFormat)
```

AST · строки 284–293

```
285 Инициализирует — : FPixelCaptureCapturer(Config)
287 Записывает в Format значение InFormat
288 Если (Format != PixelCaptureBufferFormat::FORMAT_RHI && Format != PixelCaptureBufferFormat::FORMAT_I420)
290   Вызывает UE_LOGFMT(LogPixelCapture, Warning, "FPixelCaptureCapturerMediaCapture: Invalid pixel format. Expected either FORMAT_RHI or FORMAT_I420")
291   Завершает вызов без значения
```

<a id="sym-462367"></a>

## FPixelCaptureCapturerMediaCapture::~FPixelCaptureCapturerMediaCapture

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 295 · function

```
FPixelCaptureCapturerMediaCapture::~FPixelCaptureCapturerMediaCapture()
```

AST · строки 295–303

```
299 Если (!IsEngineExitRequested() && MediaCapture)
301   Вызывает MediaCapture->RemoveFromRoot()
```

<a id="sym-462368"></a>

## FPixelCaptureCapturerMediaCapture::InitializeMediaCapture

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 305 · function

```
void FPixelCaptureCapturerMediaCapture::InitializeMediaCapture()
```

AST · строки 305–338

```
307 Записывает в MediaCapture значение NewObject<UPixelCaptureMediaCapture>()
308 Вызывает MediaCapture->AddToRoot()
310 Записывает в MediaOutput значение NewObject<UPixelCaptureMediaOuput>()
316 Записывает в MediaOutput->NumberOfTextureBuffers значение 8
317 Вызывает MediaOutput->SetRequestedSize(Config.OutputResolution)
318 Вызывает MediaCapture->SetMediaOutput(MediaOutput)
319 Вызывает MediaCapture->SetFormat(Format)
320 Вызывает MediaCapture->SetIsSRGB(Config.bIsSRGB)
321 Вызывает MediaCapture->OnCaptureComplete.AddSP(AsShared(), &FPixelCaptureCapturerMediaCapture::EndProcess)
323 Объявляет — FMediaCaptureOptions CaptureOptions;
324 Записывает в CaptureOptions.bSkipFrameWhenRunningExpensiveTasks значение false
325 Записывает в CaptureOptions.OverrunAction значение EMediaCaptureOverrunAction::Skip
326 Записывает в CaptureOptions.ResizeMethod значение EMediaCaptureResizeMethod::ResizeInCapturePass
327 Записывает в CaptureOptions.bAutostopOnCapture значение true
330 Записывает в CaptureOptions.NumberOfFramesToCapture значение 1
332 Объявляет — FRHICaptureResourceDescription ResourceDescription;
333 Записывает в ResourceDescription.PixelFormat значение EPixelFormat::PF_B8G8R8A8
335 Вызывает MediaCapture->CaptureRHITexture(ResourceDescription, CaptureOptions)
337 Записывает в bMediaCaptureInitialized значение true
```

<a id="sym-462369"></a>

## FPixelCaptureCapturerMediaCapture::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 340 · function

```
FString FPixelCaptureCapturerMediaCapture::GetCapturerName() const
```

AST · строки 340–354

```
342 Объявляет — FString FormatString = TEXT("Unknown");
343 Выбор ветви — switch (Format)
345   Ветка PixelCaptureBufferFormat::FORMAT_RHI
346     Записывает в FormatString значение TEXT("RHI")
347     Выходит из ближайшего цикла или switch — break;
348   Ветка PixelCaptureBufferFormat::FORMAT_I420
349     Записывает в FormatString значение TEXT("I420")
350     Выходит из ближайшего цикла или switch — break;
353 Возвращает FString::Printf(TEXT("MediaCapture (RHI->%s)"), *FormatString)
```

<a id="sym-462370"></a>

## FPixelCaptureCapturerMediaCapture::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 356 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerMediaCapture::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 356–371

```
358 Если (Format == PixelCaptureBufferFormat::FORMAT_RHI)
360   Возвращает new FPixelCaptureOutputFrameRHI(nullptr)
362 Иначе
362   Если (Format == PixelCaptureBufferFormat::FORMAT_I420)
364     Возвращает new FPixelCaptureOutputFrameI420(nullptr)
366   Иначе
368     Вызывает UE_LOGFMT(LogPixelCapture, Error, "FPixelCaptureCapturerMediaCapture: Invalid pixel format. Expected either FORMAT_RHI or FORMAT_I420")
369     Возвращает nullptr
```

<a id="sym-462371"></a>

## FPixelCaptureCapturerMediaCapture::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 373 · function

```
void FPixelCaptureCapturerMediaCapture::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 373–447

```
375 Если (!bMediaCaptureInitialized)
377   Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
378   Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
379   Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputBuffer)
380   Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer)
382   Вызывает InvalidateOutputBuffer(OutputBuffer)
384   Вызывает EndProcess(OutputBuffer)
385   Завершает вызов без значения
388 Вызывает check(IsInRenderingThread())
389 Если (LastFrameCounterRenderThread == GFrameCounterRenderThread)
391   Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
392   Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
393   Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputBuffer)
394   Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer)
396   Вызывает InvalidateOutputBuffer(OutputBuffer)
398   Вызывает EndProcess(OutputBuffer)
399   Завершает вызов без значения
401 Записывает в LastFrameCounterRenderThread значение GFrameCounterRenderThread
403 Вызывает checkf(InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_RHI), TEXT("Incorrect source frame coming into frame capture process."))
404 Объявляет — const FPixelCaptureInputFrameRHI& SourceFrame = StaticCast<const FPixelCaptureInputFrameRHI&>(InputFrame);
406 Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
409 Вызывает MediaCapture->AddOutputFrame(LastFrameCounterRenderThread, OutputBuffer)
411 Объявляет — FRDGBuilder GraphBuilder(FRHICommandListImmediate::Get());
414 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("UPixelCaptureMediaCapture MarkGPUWorkStart"), ERDGPassFlags::NeverCull, [this, OutputBuffer](FRDGAsyncTask, FRHICommandList& RHICmdList) { UE::PixelCapture::MarkGPUWorkStart(OutputBuffer); })
422 Объявляет — bool bPassesAdded = MediaCapture->TryCaptureImmediate_RenderThread(GraphBuilder, SourceFrame.FrameTexture);
425 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("UPixelCaptureMediaCapture MarkGPUWorkEnd"), ERDGPassFlags::NeverCull, [this, OutputBuffer](FRDGAsyncTask, FRHICommandList& RHICmdList) { UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer); })
433 Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
436 Вызывает GraphBuilder.Execute()
438 Если (!bPassesAdded)
441   Вызывает MediaCapture->RemoveOutputFrame(LastFrameCounterRenderThread)
443   Вызывает InvalidateOutputBuffer(OutputBuffer)
445   Вызывает EndProcess(OutputBuffer)
```

<a id="sym-462372"></a>

## FPixelCaptureCapturerMediaCapture::BeginProcess::__anon886b551a0302

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 417 · function

```
FPixelCaptureCapturerMediaCapture::BeginProcess::__anon886b551a0302(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 417–419

```
417 Захват лямбды — [this, OutputBuffer]
418 Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputBuffer)
```

<a id="sym-462373"></a>

## FPixelCaptureCapturerMediaCapture::BeginProcess::__anon886b551a0402

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 428 · function

```
FPixelCaptureCapturerMediaCapture::BeginProcess::__anon886b551a0402(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 428–430

```
428 Захват лямбды — [this, OutputBuffer]
429 Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer)
```

<a id="sym-462374"></a>

## FPixelCaptureCapturerMediaCapture::InvalidateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMediaCapture.cpp, строка 449 · function

```
void FPixelCaptureCapturerMediaCapture::InvalidateOutputBuffer(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 449–463

```
451 Если (Format == PixelCaptureBufferFormat::FORMAT_RHI)
453   Вызывает StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputBuffer)->SetFrameTexture(nullptr)
455 Иначе
455   Если (Format == PixelCaptureBufferFormat::FORMAT_I420)
457     Вызывает StaticCastSharedPtr<FPixelCaptureOutputFrameI420>(OutputBuffer)->SetI420Buffer(nullptr)
459   Иначе
461     Вызывает UE_LOGFMT(LogPixelCapture, Error, "FPixelCaptureCapturerMediaCapture: Invalid pixel format. Expected either FORMAT_RHI or FORMAT_I420")
```

<a id="sym-462375"></a>

## FPixelCaptureCapturerMultiFormat::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 10 · function

```
TSharedPtr<FPixelCaptureCapturerMultiFormat> FPixelCaptureCapturerMultiFormat::Create(IPixelCaptureCapturerSource * InCapturerSource,TArray<FIntPoint> InOutputResolutions)
```

AST · строки 10–13

```
12 Возвращает TSharedPtr<FPixelCaptureCapturerMultiFormat>(new FPixelCaptureCapturerMultiFormat(InCapturerSource, InOutputResolutions))
```

<a id="sym-462376"></a>

## FPixelCaptureCapturerMultiFormat::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 15 · function

```
TSharedPtr<FPixelCaptureCapturerMultiFormat> FPixelCaptureCapturerMultiFormat::Create(IPixelCaptureCapturerSource * InCapturerSource,TArray<float> InLayerScales)
```

AST · строки 15–18

```
17 Возвращает TSharedPtr<FPixelCaptureCapturerMultiFormat>(new FPixelCaptureCapturerMultiFormat(InCapturerSource, {}))
```

<a id="sym-462377"></a>

## FPixelCaptureCapturerMultiFormat::FPixelCaptureCapturerMultiFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 20 · function

```
FPixelCaptureCapturerMultiFormat::FPixelCaptureCapturerMultiFormat(IPixelCaptureCapturerSource * InCapturerSource,TArray<FIntPoint> InOutputResolutions)
```

AST · строки 20–24

```
21 Инициализирует — : CapturerSource(InCapturerSource) , LayerSizes(InOutputResolutions)
23 Пустое тело функции.
```

<a id="sym-462378"></a>

## FPixelCaptureCapturerMultiFormat::~FPixelCaptureCapturerMultiFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 26 · function

```
FPixelCaptureCapturerMultiFormat::~FPixelCaptureCapturerMultiFormat()
```

Передаёт управление FlushWaitingEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FlushWaitingEvents()
```

<a id="sym-462379"></a>

## FPixelCaptureCapturerMultiFormat::Capture

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 31 · function

```
void FPixelCaptureCapturerMultiFormat::Capture(const IPixelCaptureInputFrame & SourceFrame)
```

AST · строки 31–57

```
33 Если (FormatCapturers.Num() > 0)
37   Объявляет — FScopeLock FormatLock(&FormatGuard);
42   Объявляет — TArray<TSharedPtr<FPixelCaptureCapturerLayered>> AllFormatCapturers;
43   Перебор — for (auto& FormatCapturer : FormatCapturers)
45     Вызывает AllFormatCapturers.Add(FormatCapturer.Value)
48   Перебор — for (auto& Capturer : AllFormatCapturers)
50     Вызывает Capturer->Capture(SourceFrame)
53 Иначе
55   Вызывает OnComplete.Broadcast()
```

<a id="sym-462380"></a>

## FPixelCaptureCapturerMultiFormat::AddOutputFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 59 · function

```
void FPixelCaptureCapturerMultiFormat::AddOutputFormat(int32 Format)
```

AST · строки 59–74

```
61 Объявляет — FScopeLock FormatLock(&FormatGuard);
63 Если (!FormatCapturers.Contains(Format))
65   Объявляет — TArray<FIntPoint> LayersArray;
67   Объявляет — FScopeLock LayerLock(&LayersGuard);
68   Записывает в LayersArray значение LayerSizes.Array()
70   Объявляет — TSharedPtr<FPixelCaptureCapturerLayered> NewCapturer = FPixelCaptureCapturerLayered::Create(CapturerSource, Format, LayersArray);
71   Вызывает NewCapturer->OnComplete.AddSP(this, &FPixelCaptureCapturerMultiFormat::OnCaptureFormatComplete, Format)
72   Вызывает FormatCapturers.Add(Format, NewCapturer)
```

<a id="sym-462381"></a>

## FPixelCaptureCapturerMultiFormat::RequestFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 76 · function

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerMultiFormat::RequestFormat(int32 Format,FIntPoint LayerSize)
```

AST · строки 76–100

```
79 Объявляет — FScopeLock FormatLock(&FormatGuard);
81 Если (TSharedPtr<FPixelCaptureCapturerLayered>* FormatCapturerPtr = FormatCapturers.Find(Format))
83   Возвращает (*FormatCapturerPtr)->ReadOutput(LayerSize)
88 Объявляет — FScopeLock LayerLock(&LayersGuard);
89 Вызывает LayerSizes.Add(LayerSize)
90 Вызывает LayerSizes.Sort([](const FIntPoint& A, const FIntPoint& B) { return A.X * A.Y < B.X * B.Y; })
97 Вызывает AddOutputFormat(Format)
99 Возвращает nullptr
```

<a id="sym-462382"></a>

## FPixelCaptureCapturerMultiFormat::RequestFormat::__anon62ee9b5a0102

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 90 · function

```
FPixelCaptureCapturerMultiFormat::RequestFormat::__anon62ee9b5a0102(const FIntPoint& A, const FIntPoint& B)
```

Лямбда AST · строки 90–92

```
90 Захват лямбды — []
91 Возвращает A.X * A.Y < B.X * B.Y
```

<a id="sym-462383"></a>

## FPixelCaptureCapturerMultiFormat::WaitForFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 102 · function

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerMultiFormat::WaitForFormat(int32 Format,FIntPoint LayerSize,uint32 MaxWaitTime)
```

AST · строки 102–118

```
104 Если (TSharedPtr<IPixelCaptureOutputFrame> Frame = RequestFormat(Format, LayerSize))
106   Возвращает Frame
111 Если (FEvent* Event = GetEventForFormat(Format))
113   Вызывает Event->Wait(MaxWaitTime)
114   Вызывает FreeEvent(Format, Event)
115   Возвращает RequestFormat(Format, LayerSize)
117 Возвращает nullptr
```

<a id="sym-462384"></a>

## FPixelCaptureCapturerMultiFormat::OnDisconnected

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 120 · function

```
void FPixelCaptureCapturerMultiFormat::OnDisconnected()
```

AST · строки 120–124

```
122 Вызывает FlushWaitingEvents()
123 Записывает в bDisconnected значение true
```

<a id="sym-462385"></a>

## FPixelCaptureCapturerMultiFormat::OnCaptureFormatComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 126 · function

```
void FPixelCaptureCapturerMultiFormat::OnCaptureFormatComplete(int32 Format)
```

AST · строки 126–130

```
128 Вызывает CheckFormatEvent(Format)
129 Вызывает OnComplete.Broadcast()
```

<a id="sym-462386"></a>

## FPixelCaptureCapturerMultiFormat::GetEventForFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 132 · function

```
FEvent * FPixelCaptureCapturerMultiFormat::GetEventForFormat(int32 Format)
```

AST · строки 132–142

```
134 Объявляет — FScopeLock Lock(&EventMutex);
135 Если (!bDisconnected)
137   Объявляет — FEvent* Event = FPlatformProcess::GetSynchEventFromPool();
138   Вызывает FormatEvents.Add(Format, Event)
139   Возвращает Event
141 Возвращает nullptr
```

<a id="sym-462387"></a>

## FPixelCaptureCapturerMultiFormat::CheckFormatEvent

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 144 · function

```
void FPixelCaptureCapturerMultiFormat::CheckFormatEvent(int32 Format)
```

AST · строки 144–153

```
146 Объявляет — FScopeLock Lock(&EventMutex);
147 Если (FormatEvents.Contains(Format))
149   Объявляет — FEvent* Event = FormatEvents[Format];
150   Вызывает FormatEvents.Remove(Format)
151   Вызывает Event->Trigger()
```

<a id="sym-462388"></a>

## FPixelCaptureCapturerMultiFormat::FreeEvent

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 155 · function

```
void FPixelCaptureCapturerMultiFormat::FreeEvent(int32 Format,FEvent * Event)
```

AST · строки 155–160

```
157 Объявляет — FScopeLock Lock(&EventMutex);
158 Вызывает FormatEvents.Remove(Format)
159 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-462389"></a>

## FPixelCaptureCapturerMultiFormat::FlushWaitingEvents

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerMultiFormat.cpp, строка 162 · function

```
void FPixelCaptureCapturerMultiFormat::FlushWaitingEvents()
```

AST · строки 162–170

```
164 Объявляет — FScopeLock Lock(&EventMutex);
165 Перебор — for (auto& KeyValue : FormatEvents)
167   Вызывает KeyValue.Value->Trigger()
169 Вызывает FormatEvents.Empty()
```

<a id="sym-462390"></a>

## FPixelCaptureCapturerNV12ToRHI::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerNV12ToRHI.cpp, строка 17 · function

```
TSharedPtr<FPixelCaptureCapturerNV12ToRHI> FPixelCaptureCapturerNV12ToRHI::Create(FPixelCaptureCapturerConfig Config)
```

AST · строки 17–20

```
19 Возвращает TSharedPtr<FPixelCaptureCapturerNV12ToRHI>(new FPixelCaptureCapturerNV12ToRHI(Config))
```

<a id="sym-462391"></a>

## FPixelCaptureCapturerNV12ToRHI::FPixelCaptureCapturerNV12ToRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerNV12ToRHI.cpp, строка 22 · function

```
FPixelCaptureCapturerNV12ToRHI::FPixelCaptureCapturerNV12ToRHI(FPixelCaptureCapturerConfig & Config)
```

AST · строки 22–25

```
23 Инициализирует — : FPixelCaptureCapturer(Config)
24 Пустое тело функции.
```

<a id="sym-462392"></a>

## FPixelCaptureCapturerNV12ToRHI::~FPixelCaptureCapturerNV12ToRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerNV12ToRHI.cpp, строка 27 · function

```
FPixelCaptureCapturerNV12ToRHI::~FPixelCaptureCapturerNV12ToRHI()
```

AST · строки 27–33

```
29 Если (R8Buffer)
31   Операция — delete[] R8Buffer
```

<a id="sym-462393"></a>

## FPixelCaptureCapturerNV12ToRHI::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerNV12ToRHI.cpp, строка 35 · function

```
void FPixelCaptureCapturerNV12ToRHI::Initialize(int32 InputWidth,int32 InputHeight)
```

AST · строки 35–43

```
37 Записывает в Config.OutputResolution значение { InputWidth, InputHeight }
39 Объявляет — const uint32_t Size = (3 * Config.OutputResolution.X * Config.OutputResolution.Y) >> 1;
40 Записывает в R8Buffer значение new uint8_t[Size]
42 Вызывает FPixelCaptureCapturer::Initialize(InputWidth, InputHeight)
```

<a id="sym-462394"></a>

## FPixelCaptureCapturerNV12ToRHI::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerNV12ToRHI.cpp, строка 45 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerNV12ToRHI::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 45–70

```
47 Объявляет — FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("FPixelCaptureCapturerNV12ToRHI Texture"), InputWidth, 3 * InputHeight / 2, EPixelFormat::PF_R8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::CPUWritable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::Present) .DetermineInititialState();
54 Если (Config.bIsSRGB)
56   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::SRGB)
59 Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
61   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::External)
63 Иначе
65   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::Shared)
68 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
69 Возвращает new FPixelCaptureOutputFrameRHI(RHICmdList.CreateTexture(TextureDesc), { InputWidth, InputHeight, EPixelFormat::PF_NV12 })
```

<a id="sym-462395"></a>

## FPixelCaptureCapturerNV12ToRHI::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerNV12ToRHI.cpp, строка 72 · function

```
void FPixelCaptureCapturerNV12ToRHI::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST с фрагментами · строки 72–110

```
74 Вызывает SetIsBusy(true)
76 Если (InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_NV12))
78   Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
80   Объявляет — const FPixelCaptureInputFrameNV12& SourceFrame = StaticCast<const FPixelCaptureInputFrameNV12&>(InputFrame);
81   Объявляет — TSharedPtr<FPixelCaptureBufferNV12> NV12Buffer = SourceFrame.GetBuffer();
82   Объявляет — TSharedPtr<FPixelCaptureOutputFrameRHI> OutputTexture = StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputBuffer);
84   Операция — checkf(OutputTexture->GetFrameTexture()->GetDesc().Format == EPixelFormat::PF_R8, TEXT("Texture Format is incorrect for NV12 storage")) TWeakPtr<FPixelCaptureCapturerNV12ToRHI> WeakSelf = StaticCastSharedRef<FPixelCaptureCapturerNV12ToRHI>(AsShared())
88   Вызывает ENQUEUE_RENDER_COMMAND(PixelCaptureNV12ToRHI)([WeakSelf, OutputTexture, NV12Buffer](FRHICommandListImmediate& RHICmdList) { if (TSharedPtr<FPixelCaptureCapturerNV12ToRHI> Self = WeakSelf.Pin()) { UE::PixelCapture::MarkGPUWorkStart(OutputTexture); // update our staging texture FUpdateTextureRegion2D Region(0, 0, 0, 0, Self->Config.OutputResolution.X, Self->Config.OutputResolution.Y * 1.5); RHICmdList.UpdateTexture2D(OutputTexture->GetFrameTexture(), 0, Region, Self->Config.OutputResolution.X, NV12Buffer->GetData()); UE::PixelCapture::MarkGPUWorkEnd(OutputTexture); Self->EndProcess(OutputTexture); Self->SetIsBusy(false); } })
104   Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
106 Иначе
108   Вызывает unimplemented()
```

<a id="sym-462396"></a>

## FPixelCaptureCapturerNV12ToRHI::BeginProcess::__anon31394db30102

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerNV12ToRHI.cpp, строка 88 · function

```
FPixelCaptureCapturerNV12ToRHI::BeginProcess::__anon31394db30102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 88–102

```
88 Захват лямбды — [WeakSelf, OutputTexture, NV12Buffer]
89 Если (TSharedPtr<FPixelCaptureCapturerNV12ToRHI> Self = WeakSelf.Pin())
91   Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputTexture)
94   Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, Self->Config.OutputResolution.X, Self->Config.OutputResolution.Y * 1.5);
95   Вызывает RHICmdList.UpdateTexture2D(OutputTexture->GetFrameTexture(), 0, Region, Self->Config.OutputResolution.X, NV12Buffer->GetData())
97   Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputTexture)
99   Вызывает Self->EndProcess(OutputTexture)
100   Вызывает Self->SetIsBusy(false)
```

<a id="sym-462397"></a>

## FPixelCaptureCapturerRHI::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 11 · function

```
TSharedPtr<FPixelCaptureCapturerRHI> FPixelCaptureCapturerRHI::Create(FPixelCaptureCapturerConfig Config)
```

AST · строки 11–14

```
13 Возвращает TSharedPtr<FPixelCaptureCapturerRHI>(new FPixelCaptureCapturerRHI(Config))
```

<a id="sym-462398"></a>

## FPixelCaptureCapturerRHI::FPixelCaptureCapturerRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 16 · function

```
FPixelCaptureCapturerRHI::FPixelCaptureCapturerRHI(FPixelCaptureCapturerConfig & Config)
```

AST · строки 16–20

```
17 Инициализирует — : FPixelCaptureCapturer(Config)
19 Записывает в RHIType значение RHIGetInterfaceType()
```

<a id="sym-462399"></a>

## FPixelCaptureCapturerRHI::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 22 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerRHI::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 22–57

```
24 Объявляет — FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("FPixelCaptureCapturerRHI Texture"), Config.OutputResolution.X, Config.OutputResolution.Y, EPixelFormat::PF_B8G8R8A8);
26 Если (RHIGetInterfaceType() == ERHIInterfaceType::Metal)
28   Вызывает TextureDesc.SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::CPUReadback) .SetInitialState(ERHIAccess::CPURead)
32 Иначе
32   Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11 || RHIGetInterfaceType() == ERHIInterfaceType::D3D12 || RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
34     Вызывает TextureDesc.SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::Present)
39 Если (Config.bIsSRGB)
41   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::SRGB)
44 Вызывает TextureDesc.DetermineInititialState()
46 Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
48   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::External)
50 Иначе
50   Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11 || RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
52     Вызывает TextureDesc.AddFlags(ETextureCreateFlags::Shared)
55 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
56 Возвращает new FPixelCaptureOutputFrameRHI(RHICmdList.CreateTexture(TextureDesc))
```

<a id="sym-462400"></a>

## FPixelCaptureCapturerRHI::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 59 · function

```
void FPixelCaptureCapturerRHI::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 59–79

```
61 Вызывает checkf(InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_RHI), TEXT("Incorrect source frame coming into frame capture process."))
63 Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
65 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
66 Вызывает RHICmdList.EnqueueLambda([this, OutputBuffer](FRHICommandListImmediate&) { UE::PixelCapture::MarkGPUWorkStart(OutputBuffer); })
68 Объявляет — const FPixelCaptureInputFrameRHI& RHISourceFrame = StaticCast<const FPixelCaptureInputFrameRHI&>(InputFrame);
69 Объявляет — TSharedPtr<FPixelCaptureOutputFrameRHI> OutputH264Buffer = StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputBuffer);
70 Объявляет — FGPUFenceRHIRef Fence = GDynamicRHI->RHICreateGPUFence(TEXT("FPixelCaptureCapturerRHI Fence"));
71 Вызывает CopyTexture(RHICmdList, RHISourceFrame.FrameTexture, OutputH264Buffer->GetFrameTexture(), Fence)
73 Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
77 Объявляет — TSharedRef<FPixelCaptureCapturerRHI> ThisRHIRef = StaticCastSharedRef<FPixelCaptureCapturerRHI>(AsShared());
78 Вызывает AsyncTask(ENamedThreads::AnyBackgroundHiPriTask, [ThisRHIRef, OutputBuffer, Fence]() { ThisRHIRef->CheckComplete(OutputBuffer, Fence); })
```

<a id="sym-462401"></a>

## FPixelCaptureCapturerRHI::BeginProcess::__anon18c67a490102

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 66 · function

```
FPixelCaptureCapturerRHI::BeginProcess::__anon18c67a490102(FRHICommandListImmediate&)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this, OutputBuffer]
66 Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputBuffer)
```

<a id="sym-462402"></a>

## FPixelCaptureCapturerRHI::BeginProcess::__anon18c67a490202

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 78 · function

```
FPixelCaptureCapturerRHI::BeginProcess::__anon18c67a490202()
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [ThisRHIRef, OutputBuffer, Fence]
78 Вызывает ThisRHIRef->CheckComplete(OutputBuffer, Fence)
```

<a id="sym-462403"></a>

## FPixelCaptureCapturerRHI::CheckComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 81 · function

```
void FPixelCaptureCapturerRHI::CheckComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer,FGPUFenceRHIRef Fence)
```

AST · строки 81–101

```
91 Если (!Fence->Poll())
93   Объявляет — TSharedRef<FPixelCaptureCapturerRHI> ThisRHIRef = StaticCastSharedRef<FPixelCaptureCapturerRHI>(AsShared());
94   Вызывает AsyncTask(ENamedThreads::AnyBackgroundHiPriTask, [ThisRHIRef, OutputBuffer, Fence]() { ThisRHIRef->CheckComplete(OutputBuffer, Fence); })
96 Иначе
98   Вызывает Fence->Clear()
99   Вызывает OnRHIStageComplete(OutputBuffer)
```

<a id="sym-462404"></a>

## FPixelCaptureCapturerRHI::CheckComplete::__anon18c67a490302

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 94 · function

```
FPixelCaptureCapturerRHI::CheckComplete::__anon18c67a490302()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [ThisRHIRef, OutputBuffer, Fence]
94 Вызывает ThisRHIRef->CheckComplete(OutputBuffer, Fence)
```

<a id="sym-462405"></a>

## FPixelCaptureCapturerRHI::OnRHIStageComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHI.cpp, строка 103 · function

```
void FPixelCaptureCapturerRHI::OnRHIStageComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 103–108

```
105 Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer)
107 Вызывает EndProcess(OutputBuffer)
```

<a id="sym-462406"></a>

## FPixelCaptureCapturerRHINoCopy::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHINoCopy.cpp, строка 11 · function

```
TSharedPtr<FPixelCaptureCapturerRHINoCopy> FPixelCaptureCapturerRHINoCopy::Create(FPixelCaptureCapturerConfig Config)
```

AST · строки 11–14

```
13 Возвращает TSharedPtr<FPixelCaptureCapturerRHINoCopy>(new FPixelCaptureCapturerRHINoCopy(Config))
```

<a id="sym-462407"></a>

## FPixelCaptureCapturerRHINoCopy::FPixelCaptureCapturerRHINoCopy

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHINoCopy.cpp, строка 16 · function

```
FPixelCaptureCapturerRHINoCopy::FPixelCaptureCapturerRHINoCopy(FPixelCaptureCapturerConfig & Config)
```

AST · строки 16–19

```
17 Инициализирует — : FPixelCaptureCapturer(Config)
18 Пустое тело функции.
```

<a id="sym-462408"></a>

## FPixelCaptureCapturerRHINoCopy::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHINoCopy.cpp, строка 21 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerRHINoCopy::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 21–24

```
23 Возвращает new FPixelCaptureOutputFrameRHI(nullptr)
```

<a id="sym-462409"></a>

## FPixelCaptureCapturerRHINoCopy::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHINoCopy.cpp, строка 26 · function

```
void FPixelCaptureCapturerRHINoCopy::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 26–42

```
28 Вызывает checkf(InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_RHI), TEXT("Incorrect source frame coming into frame capture process."))
30 Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
32 Объявляет — const FPixelCaptureInputFrameRHI& RHISourceFrame = StaticCast<const FPixelCaptureInputFrameRHI&>(InputFrame);
33 Объявляет — TSharedPtr<FPixelCaptureOutputFrameRHI> OutputH264Buffer = StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputBuffer);
34 Вызывает OutputH264Buffer->SetFrameTexture(RHISourceFrame.FrameTexture)
36 Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
38 Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputBuffer)
39 Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer)
41 Вызывает EndProcess(OutputBuffer)
```

<a id="sym-462410"></a>

## FPixelCaptureCapturerRHIRDG::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIRDG.cpp, строка 11 · function

```
TSharedPtr<FPixelCaptureCapturerRHIRDG> FPixelCaptureCapturerRHIRDG::Create(FPixelCaptureCapturerConfig Config)
```

AST · строки 11–14

```
13 Возвращает TSharedPtr<FPixelCaptureCapturerRHIRDG>(new FPixelCaptureCapturerRHIRDG(Config))
```

<a id="sym-462411"></a>

## FPixelCaptureCapturerRHIRDG::FPixelCaptureCapturerRHIRDG

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIRDG.cpp, строка 16 · function

```
FPixelCaptureCapturerRHIRDG::FPixelCaptureCapturerRHIRDG(FPixelCaptureCapturerConfig & Config)
```

AST · строки 16–19

```
17 Инициализирует — : FPixelCaptureCapturer(Config)
18 Пустое тело функции.
```

<a id="sym-462412"></a>

## FPixelCaptureCapturerRHIRDG::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIRDG.cpp, строка 21 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerRHIRDG::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 21–56

```
23 Объявляет — FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("FPixelCaptureCapturerRHIRDG Texture"), Config.OutputResolution.X, Config.OutputResolution.Y, EPixelFormat::PF_B8G8R8A8);
25 Если (RHIGetInterfaceType() == ERHIInterfaceType::Metal)
27   Вызывает TextureDesc.SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::CPUReadback) .SetInitialState(ERHIAccess::CPURead)
31 Иначе
31   Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11 || RHIGetInterfaceType() == ERHIInterfaceType::D3D12 || RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
33     Вызывает TextureDesc.SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::Present)
38 Если (Config.bIsSRGB)
40   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::SRGB)
43 Вызывает TextureDesc.DetermineInititialState()
45 Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
47   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::External)
49 Иначе
49   Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11 || RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
51     Вызывает TextureDesc.AddFlags(ETextureCreateFlags::Shared)
54 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
55 Возвращает new FPixelCaptureOutputFrameRHI(RHICmdList.CreateTexture(TextureDesc))
```

<a id="sym-462413"></a>

## FPixelCaptureCapturerRHIRDG::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIRDG.cpp, строка 58 · function

```
void FPixelCaptureCapturerRHIRDG::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 58–76

```
60 Вызывает SetIsBusy(true)
62 Вызывает checkf(InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_RHI), TEXT("Incorrect source frame coming into frame capture process."))
64 Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
65 Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
67 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
69 Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputBuffer)
70 Объявляет — const FPixelCaptureInputFrameRHI& RHISourceFrame = StaticCast<const FPixelCaptureInputFrameRHI&>(InputFrame);
71 Объявляет — TSharedPtr<FPixelCaptureOutputFrameRHI> OutputH264Buffer = StaticCastSharedPtr<FPixelCaptureOutputFrameRHI>(OutputBuffer);
72 Вызывает CopyTextureRDG(RHICmdList, RHISourceFrame.FrameTexture, OutputH264Buffer->GetFrameTexture())
74 Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer)
75 Вызывает OnRHIStageComplete(OutputBuffer)
```

<a id="sym-462414"></a>

## FPixelCaptureCapturerRHIRDG::CheckComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIRDG.cpp, строка 78 · function

```
void FPixelCaptureCapturerRHIRDG::CheckComplete()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-462415"></a>

## FPixelCaptureCapturerRHIRDG::OnRHIStageComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIRDG.cpp, строка 82 · function

```
void FPixelCaptureCapturerRHIRDG::OnRHIStageComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 82–86

```
84 Вызывает EndProcess(OutputBuffer)
85 Вызывает SetIsBusy(false)
```

<a id="sym-462416"></a>

## FPixelCaptureCapturerRHIToI420CPU::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 14 · function

```
TSharedPtr<FPixelCaptureCapturerRHIToI420CPU> FPixelCaptureCapturerRHIToI420CPU::Create(FPixelCaptureCapturerConfig Config)
```

AST · строки 14–17

```
16 Возвращает TSharedPtr<FPixelCaptureCapturerRHIToI420CPU>(new FPixelCaptureCapturerRHIToI420CPU(Config))
```

<a id="sym-462417"></a>

## FPixelCaptureCapturerRHIToI420CPU::FPixelCaptureCapturerRHIToI420CPU

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 19 · function

```
FPixelCaptureCapturerRHIToI420CPU::FPixelCaptureCapturerRHIToI420CPU(FPixelCaptureCapturerConfig & Config)
```

AST · строки 19–22

```
20 Инициализирует — : FPixelCaptureCapturer(Config)
21 Пустое тело функции.
```

<a id="sym-462418"></a>

## FPixelCaptureCapturerRHIToI420CPU::~FPixelCaptureCapturerRHIToI420CPU

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 24 · function

```
FPixelCaptureCapturerRHIToI420CPU::~FPixelCaptureCapturerRHIToI420CPU()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-462419"></a>

## FPixelCaptureCapturerRHIToI420CPU::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 28 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerRHIToI420CPU::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 28–31

```
30 Возвращает new FPixelCaptureOutputFrameI420(MakeShared<FPixelCaptureBufferI420>(Config.OutputResolution.X, Config.OutputResolution.Y))
```

<a id="sym-462420"></a>

## FPixelCaptureCapturerRHIToI420CPU::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 35 · function

```
void FPixelCaptureCapturerRHIToI420CPU::Initialize(int32 InputWidth,int32 InputHeight)
```

Внешние ветви препроцессора по исходному тексту

```
#if 1
```

AST · строки 35–59

```
37 Объявляет — FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("FPixelCaptureCapturerRHIToI420CPU StagingTexture"), Config.OutputResolution.X, Config.OutputResolution.Y, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::CopySrc) .DetermineInititialState();
44 Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
46   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::External)
48 Иначе
50   Вызывает TextureDesc.AddFlags(ETextureCreateFlags::Shared)
53 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
54 Записывает в StagingTexture значение RHICmdList.CreateTexture(TextureDesc)
56 Записывает в TextureReader значение MakeShared<FRHIGPUTextureReadback>(TEXT("FPixelCaptureCapturerRHIToI420CPUReadback"))
58 Вызывает FPixelCaptureCapturer::Initialize(InputWidth, InputHeight)
```

<a id="sym-462421"></a>

## FPixelCaptureCapturerRHIToI420CPU::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 61 · function

```
void FPixelCaptureCapturerRHIToI420CPU::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

Внешние ветви препроцессора по исходному тексту

```
#if 1
```

AST · строки 61–91

```
63 Вызывает SetIsBusy(true)
65 Вызывает checkf(InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_RHI), TEXT("Incorrect source frame coming into frame capture process."))
67 Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
69 Объявляет — const FPixelCaptureInputFrameRHI& RHISourceFrame = StaticCast<const FPixelCaptureInputFrameRHI&>(InputFrame);
70 Объявляет — FTextureRHIRef SourceTexture = RHISourceFrame.FrameTexture;
72 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
74 Вызывает RHICmdList.EnqueueLambda([this, OutputBuffer](FRHICommandListImmediate&) { UE::PixelCapture::MarkGPUWorkStart(OutputBuffer); })
76 Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::Unknown, ERHIAccess::CopySrc))
77 Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingTexture, ERHIAccess::CopySrc, ERHIAccess::CopyDest))
78 Вызывает CopyTexture(RHICmdList, SourceTexture, StagingTexture, nullptr)
79 Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
81 Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
83 Вызывает TextureReader->EnqueueCopy(RHICmdList, StagingTexture, FIntVector(0, 0, 0), 0, FIntVector(StagingTexture->GetSizeXY().X, StagingTexture->GetSizeXY().Y, 0))
87 Объявляет — TSharedRef<FPixelCaptureCapturerRHIToI420CPU> ThisRHIRef = StaticCastSharedRef<FPixelCaptureCapturerRHIToI420CPU>(AsShared());
88 Вызывает RHICmdList.EnqueueLambda([ThisRHIRef, OutputBuffer](FRHICommandListImmediate&) { ThisRHIRef->CheckComplete(OutputBuffer); })
```

<a id="sym-462422"></a>

## FPixelCaptureCapturerRHIToI420CPU::BeginProcess::__anon4a7aeaf30102

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 74 · function

```
FPixelCaptureCapturerRHIToI420CPU::BeginProcess::__anon4a7aeaf30102(FRHICommandListImmediate&)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this, OutputBuffer]
74 Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputBuffer)
```

<a id="sym-462423"></a>

## FPixelCaptureCapturerRHIToI420CPU::BeginProcess::__anon4a7aeaf30202

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 88 · function

```
FPixelCaptureCapturerRHIToI420CPU::BeginProcess::__anon4a7aeaf30202(FRHICommandListImmediate&)
```

Лямбда AST · строки 88–90

```
88 Захват лямбды — [ThisRHIRef, OutputBuffer]
89 Вызывает ThisRHIRef->CheckComplete(OutputBuffer)
```

<a id="sym-462424"></a>

## FPixelCaptureCapturerRHIToI420CPU::CheckComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 93 · function

```
void FPixelCaptureCapturerRHIToI420CPU::CheckComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 93–105

```
95 Если (!TextureReader->IsReady())
97   Объявляет — TSharedRef<FPixelCaptureCapturerRHIToI420CPU> ThisRHIRef = StaticCastSharedRef<FPixelCaptureCapturerRHIToI420CPU>(AsShared());
98   Вызывает AsyncTask(ENamedThreads::AnyBackgroundHiPriTask, [ThisRHIRef, OutputBuffer]() { ThisRHIRef->CheckComplete(OutputBuffer); })
100 Иначе
102   Объявляет — TSharedRef<FPixelCaptureCapturerRHIToI420CPU> ThisRHIRef = StaticCastSharedRef<FPixelCaptureCapturerRHIToI420CPU>(AsShared());
103   Вызывает AsyncTask(ENamedThreads::ActualRenderingThread, [ThisRHIRef, OutputBuffer]() { ThisRHIRef->OnRHIStageComplete(OutputBuffer); })
```

<a id="sym-462425"></a>

## FPixelCaptureCapturerRHIToI420CPU::CheckComplete::__anon4a7aeaf30302

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 98 · function

```
FPixelCaptureCapturerRHIToI420CPU::CheckComplete::__anon4a7aeaf30302()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [ThisRHIRef, OutputBuffer]
98 Вызывает ThisRHIRef->CheckComplete(OutputBuffer)
```

<a id="sym-462426"></a>

## FPixelCaptureCapturerRHIToI420CPU::CheckComplete::__anon4a7aeaf30402

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 103 · function

```
FPixelCaptureCapturerRHIToI420CPU::CheckComplete::__anon4a7aeaf30402()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [ThisRHIRef, OutputBuffer]
103 Вызывает ThisRHIRef->OnRHIStageComplete(OutputBuffer)
```

<a id="sym-462427"></a>

## FPixelCaptureCapturerRHIToI420CPU::OnRHIStageComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 107 · function

```
void FPixelCaptureCapturerRHIToI420CPU::OnRHIStageComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 107–132

```
109 Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer)
111 Объявляет — int32 OutRowPitchInPixels = 0;
112 Объявляет — void* PixelData = TextureReader->Lock(OutRowPitchInPixels);
114 Объявляет — TSharedPtr<FPixelCaptureOutputFrameI420> OutputI420Buffer = StaticCastSharedPtr<FPixelCaptureOutputFrameI420>(OutputBuffer);
115 Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = OutputI420Buffer->GetI420Buffer();
116 Вызывает libyuv::ARGBToI420( static_cast<uint8*>(PixelData), OutRowPitchInPixels * 4, I420Buffer->GetMutableDataY(), I420Buffer->GetStrideY(), I420Buffer->GetMutableDataU(), I420Buffer->GetStrideUV(), I420Buffer->GetMutableDataV(), I420Buffer->GetStrideUV(), I420Buffer->GetWidth(), I420Buffer->GetHeight())
128 Вызывает TextureReader->Unlock()
130 Вызывает EndProcess(OutputBuffer)
131 Вызывает SetIsBusy(false)
```

<a id="sym-462428"></a>

## FPixelCaptureCapturerRHIToI420CPU::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 137 · function

```
void FPixelCaptureCapturerRHIToI420CPU::Initialize(int32 InputWidth,int32 InputHeight)
```

Внешние ветви препроцессора по исходному тексту

```
#if 1 → #else
```

AST · строки 137–168

```
139 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
141 Объявляет — FRHITextureCreateDesc StagingTextureDesc = FRHITextureCreateDesc::Create2D(TEXT("FPixelCaptureCapturerRHIToI420CPU StagingTexture"), Config.OutputResolution.X, Config.OutputResolution.Y, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::CopySrc) .DetermineInititialState();
148 Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
150   Вызывает StagingTextureDesc.AddFlags(ETextureCreateFlags::External)
152 Иначе
154   Вызывает StagingTextureDesc.AddFlags(ETextureCreateFlags::Shared)
157 Записывает в StagingTexture значение RHICmdList.CreateTexture(StagingTextureDesc)
159 Объявляет — FRHITextureCreateDesc ReadbackTextureDesc = FRHITextureCreateDesc::Create2D(TEXT("FPixelCaptureCapturerRHIToI420CPU ReadbackTexture"), Config.OutputResolution.X, Config.OutputResolution.Y, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::CPUReadback | ETextureCreateFlags::HideInVisualizeTexture) .SetInitialState(ERHIAccess::CopyDest) .DetermineInititialState();
165 Записывает в ReadbackTexture значение RHICmdList.CreateTexture(ReadbackTextureDesc)
167 Вызывает FPixelCaptureCapturer::Initialize(InputWidth, InputHeight)
```

<a id="sym-462429"></a>

## FPixelCaptureCapturerRHIToI420CPU::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420CPU.cpp, строка 170 · function

```
void FPixelCaptureCapturerRHIToI420CPU::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

Внешние ветви препроцессора по исходному тексту

```
#if 1 → #else
```

AST · строки 170–210

```
172 Вызывает SetIsBusy(true)
174 Вызывает checkf(InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_RHI), TEXT("Incorrect source frame coming into frame capture process."))
176 Объявляет — const FPixelCaptureInputFrameRHI& RHISourceFrame = StaticCast<const FPixelCaptureInputFrameRHI&>(InputFrame);
177 Объявляет — FTextureRHIRef SourceTexture = RHISourceFrame.FrameTexture;
179 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
180 Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::Unknown, ERHIAccess::CopySrc))
181 Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingTexture, ERHIAccess::CopySrc, ERHIAccess::CopyDest))
182 Вызывает CopyTexture(RHICmdList, SourceTexture, StagingTexture, nullptr)
183 Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
185 Вызывает CopyTexture(RHICmdList, StagingTexture, ReadbackTexture, nullptr)
187 Объявляет — void* ReadbackPointer = nullptr;
188 Объявляет — int32 ReadbackWidth, ReadbackHeight;
190 Вызывает RHICmdList.MapStagingSurface(ReadbackTexture, nullptr, ReadbackPointer, ReadbackWidth, ReadbackHeight)
192 Объявляет — TSharedPtr<FPixelCaptureOutputFrameI420> OutputI420Buffer = StaticCastSharedPtr<FPixelCaptureOutputFrameI420>(OutputBuffer);
193 Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = OutputI420Buffer->GetI420Buffer();
194 Вызывает libyuv::ARGBToI420( static_cast<uint8*>(ReadbackPointer), ReadbackWidth * 4, I420Buffer->GetMutableDataY(), I420Buffer->GetStrideY(), I420Buffer->GetMutableDataU(), I420Buffer->GetStrideUV(), I420Buffer->GetMutableDataV(), I420Buffer->GetStrideUV(), I420Buffer->GetWidth(), I420Buffer->GetHeight())
206 Вызывает RHICmdList.UnmapStagingSurface(ReadbackTexture)
208 Вызывает EndProcess(OutputBuffer)
209 Вызывает SetIsBusy(false)
```

<a id="sym-462430"></a>

## __anon573901880111::MemCpyStride

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 12 · function

```
void __anon573901880111::MemCpyStride(void * Dest,const void * Src,size_t DestStride,size_t SrcStride,size_t Height)
```

AST · строки 12–21

```
14 Объявляет — char* DestPtr = static_cast<char*>(Dest);
15 Объявляет — const char* SrcPtr = static_cast<const char*>(Src);
16 Объявляет — size_t Row = Height;
17 Цикл с условием — while (Row--)
19   Вызывает FMemory::Memcpy(DestPtr + DestStride * Row, SrcPtr + SrcStride * Row, DestStride)
```

<a id="sym-462431"></a>

## FPixelCaptureCapturerRHIToI420Compute::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 24 · function

```
TSharedPtr<FPixelCaptureCapturerRHIToI420Compute> FPixelCaptureCapturerRHIToI420Compute::Create(FPixelCaptureCapturerConfig Config)
```

AST · строки 24–27

```
26 Возвращает TSharedPtr<FPixelCaptureCapturerRHIToI420Compute>(new FPixelCaptureCapturerRHIToI420Compute(Config))
```

<a id="sym-462432"></a>

## FPixelCaptureCapturerRHIToI420Compute::FPixelCaptureCapturerRHIToI420Compute

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 29 · function

```
FPixelCaptureCapturerRHIToI420Compute::FPixelCaptureCapturerRHIToI420Compute(FPixelCaptureCapturerConfig & Config)
```

AST · строки 29–32

```
30 Инициализирует — : FPixelCaptureCapturer(Config)
31 Пустое тело функции.
```

<a id="sym-462433"></a>

## FPixelCaptureCapturerRHIToI420Compute::~FPixelCaptureCapturerRHIToI420Compute

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 34 · function

```
FPixelCaptureCapturerRHIToI420Compute::~FPixelCaptureCapturerRHIToI420Compute()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает CleanUp()
```

<a id="sym-462434"></a>

## FPixelCaptureCapturerRHIToI420Compute::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 39 · function

```
void FPixelCaptureCapturerRHIToI420Compute::Initialize(int32 InputWidth,int32 InputHeight)
```

AST · строки 39–95

```
41 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
43 Записывает в PlaneYDimensions значение { Config.OutputResolution.X, Config.OutputResolution.Y }
44 Записывает в PlaneUVDimensions значение { (Config.OutputResolution.X + 1) / 2, (Config.OutputResolution.Y + 1) / 2 }
46 Объявляет — FRHITextureCreateDesc TextureDescY = FRHITextureCreateDesc::Create2D(TEXT("Compute YUV Target"), PlaneYDimensions.X, PlaneYDimensions.Y, EPixelFormat::PF_R8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::UAV) .SetInitialState(ERHIAccess::UAVCompute) .DetermineInititialState();
53 Объявляет — FRHITextureCreateDesc TextureDescUV = FRHITextureCreateDesc::Create2D(TEXT("Compute YUV Target"), PlaneUVDimensions.X, PlaneUVDimensions.Y, EPixelFormat::PF_R8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::UAV) .SetInitialState(ERHIAccess::UAVCompute) .DetermineInititialState();
60 Записывает в TextureY значение RHICmdList.CreateTexture(TextureDescY)
61 Записывает в TextureU значение RHICmdList.CreateTexture(TextureDescUV)
62 Записывает в TextureV значение RHICmdList.CreateTexture(TextureDescUV)
64 Объявляет — FRHITextureCreateDesc StagingDescY = FRHITextureCreateDesc::Create2D(TEXT("YUV Output CPU Texture"), PlaneYDimensions.X, PlaneYDimensions.Y, EPixelFormat::PF_R8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::CPUReadback) .SetInitialState(ERHIAccess::Unknown) .DetermineInititialState();
71 Объявляет — FRHITextureCreateDesc StagingDescUV = FRHITextureCreateDesc::Create2D(TEXT("YUV Output CPU Texture"), PlaneUVDimensions.X, PlaneUVDimensions.Y, EPixelFormat::PF_R8) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::CPUReadback) .SetInitialState(ERHIAccess::Unknown) .DetermineInititialState();
78 Записывает в StagingTextureY значение RHICmdList.CreateTexture(StagingDescY)
79 Записывает в StagingTextureU значение RHICmdList.CreateTexture(StagingDescUV)
80 Записывает в StagingTextureV значение RHICmdList.CreateTexture(StagingDescUV)
82 Записывает в TextureYUAV значение RHICmdList.CreateUnorderedAccessView(TextureY, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(TextureY))
83 Записывает в TextureUUAV значение RHICmdList.CreateUnorderedAccessView(TextureU, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(TextureU))
84 Записывает в TextureVUAV значение RHICmdList.CreateUnorderedAccessView(TextureV, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(TextureV))
86 Объявляет — int32 OutWidth, OutHeight;
87 Вызывает RHICmdList.MapStagingSurface(StagingTextureY, nullptr, MappedY, OutWidth, OutHeight)
88 Записывает в YStride значение OutWidth
89 Вызывает RHICmdList.MapStagingSurface(StagingTextureU, nullptr, MappedU, OutWidth, OutHeight)
90 Записывает в UStride значение OutWidth
91 Вызывает RHICmdList.MapStagingSurface(StagingTextureV, nullptr, MappedV, OutWidth, OutHeight)
92 Записывает в VStride значение OutWidth
94 Вызывает FPixelCaptureCapturer::Initialize(InputWidth, InputHeight)
```

<a id="sym-462435"></a>

## FPixelCaptureCapturerRHIToI420Compute::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 97 · function

```
IPixelCaptureOutputFrame * FPixelCaptureCapturerRHIToI420Compute::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 97–100

```
99 Возвращает new FPixelCaptureOutputFrameI420(MakeShared<FPixelCaptureBufferI420>(Config.OutputResolution.X, Config.OutputResolution.Y))
```

<a id="sym-462436"></a>

## FPixelCaptureCapturerRHIToI420Compute::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 102 · function

```
void FPixelCaptureCapturerRHIToI420Compute::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 102–136

```
104 Вызывает SetIsBusy(true)
106 Вызывает checkf(InputFrame.GetType() == StaticCast<int32>(PixelCaptureBufferFormat::FORMAT_RHI), TEXT("Incorrect source frame coming into frame capture process."))
108 Вызывает UE::PixelCapture::MarkCPUWorkStart(OutputBuffer)
110 Объявляет — const FPixelCaptureInputFrameRHI& RHISourceFrame = StaticCast<const FPixelCaptureInputFrameRHI&>(InputFrame);
111 Объявляет — FTextureRHIRef SourceTexture = RHISourceFrame.FrameTexture;
113 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
115 Вызывает RHICmdList.EnqueueLambda([this, OutputBuffer](FRHICommandListImmediate&) { UE::PixelCapture::MarkGPUWorkStart(OutputBuffer); })
117 Объявляет — FRGBToYUVShaderParameters ShaderParameters;
118 Записывает в ShaderParameters.SourceTexture значение SourceTexture
119 Записывает в ShaderParameters.DestPlaneYDimensions значение PlaneYDimensions
120 Записывает в ShaderParameters.DestPlaneUVDimensions значение PlaneUVDimensions
121 Записывает в ShaderParameters.DestPlaneY значение TextureYUAV
122 Записывает в ShaderParameters.DestPlaneU значение TextureUUAV
123 Записывает в ShaderParameters.DestPlaneV значение TextureVUAV
124 Вызывает FRGBToYUVShader::Dispatch(RHICmdList, ShaderParameters)
126 Вызывает RHICmdList.CopyTexture(TextureY, StagingTextureY, {})
127 Вызывает RHICmdList.CopyTexture(TextureU, StagingTextureU, {})
128 Вызывает RHICmdList.CopyTexture(TextureV, StagingTextureV, {})
130 Вызывает UE::PixelCapture::MarkCPUWorkEnd(OutputBuffer)
134 Объявляет — TSharedRef<FPixelCaptureCapturerRHIToI420Compute> ThisRHIRef = StaticCastSharedRef<FPixelCaptureCapturerRHIToI420Compute>(AsShared());
135 Вызывает RHICmdList.EnqueueLambda([ThisRHIRef, OutputBuffer](FRHICommandListImmediate&) { ThisRHIRef->OnRHIStageComplete(OutputBuffer); })
```

<a id="sym-462437"></a>

## FPixelCaptureCapturerRHIToI420Compute::BeginProcess::__anon573901880202

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 115 · function

```
FPixelCaptureCapturerRHIToI420Compute::BeginProcess::__anon573901880202(FRHICommandListImmediate&)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [this, OutputBuffer]
115 Вызывает UE::PixelCapture::MarkGPUWorkStart(OutputBuffer)
```

<a id="sym-462438"></a>

## FPixelCaptureCapturerRHIToI420Compute::BeginProcess::__anon573901880302

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 135 · function

```
FPixelCaptureCapturerRHIToI420Compute::BeginProcess::__anon573901880302(FRHICommandListImmediate&)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [ThisRHIRef, OutputBuffer]
135 Вызывает ThisRHIRef->OnRHIStageComplete(OutputBuffer)
```

<a id="sym-462439"></a>

## FPixelCaptureCapturerRHIToI420Compute::OnRHIStageComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 138 · function

```
void FPixelCaptureCapturerRHIToI420Compute::OnRHIStageComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 138–151

```
140 Вызывает UE::PixelCapture::MarkGPUWorkEnd(OutputBuffer)
142 Объявляет — TSharedPtr<FPixelCaptureOutputFrameI420> OutputI420Buffer = StaticCastSharedPtr<FPixelCaptureOutputFrameI420>(OutputBuffer);
143 Объявляет — TSharedPtr<FPixelCaptureBufferI420> I420Buffer = OutputI420Buffer->GetI420Buffer();
145 Вызывает MemCpyStride(I420Buffer->GetMutableDataY(), MappedY, I420Buffer->GetStrideY(), YStride, PlaneYDimensions.Y)
146 Вызывает MemCpyStride(I420Buffer->GetMutableDataU(), MappedU, I420Buffer->GetStrideUV(), UStride, PlaneUVDimensions.Y)
147 Вызывает MemCpyStride(I420Buffer->GetMutableDataV(), MappedV, I420Buffer->GetStrideUV(), VStride, PlaneUVDimensions.Y)
149 Вызывает EndProcess(OutputBuffer)
150 Вызывает SetIsBusy(false)
```

<a id="sym-462440"></a>

## FPixelCaptureCapturerRHIToI420Compute::CleanUp

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureCapturerRHIToI420Compute.cpp, строка 153 · function

```
void FPixelCaptureCapturerRHIToI420Compute::CleanUp()
```

AST · строки 153–163

```
155 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
156 Вызывает RHICmdList.UnmapStagingSurface(StagingTextureY)
157 Вызывает RHICmdList.UnmapStagingSurface(StagingTextureU)
158 Вызывает RHICmdList.UnmapStagingSurface(StagingTextureV)
160 Записывает в MappedY значение nullptr
161 Записывает в MappedU значение nullptr
162 Записывает в MappedV значение nullptr
```

<a id="sym-462441"></a>

## FPixelCaptureInputFrameI420::FPixelCaptureInputFrameI420

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameI420.cpp, строка 6 · function

```
FPixelCaptureInputFrameI420::FPixelCaptureInputFrameI420(TSharedPtr<FPixelCaptureBufferI420> Buffer,TSharedPtr<FPixelCaptureUserData> UserData)
```

AST · строки 6–10

```
7 Инициализирует — : IPixelCaptureInputFrame(UserData) , I420Buffer(Buffer)
9 Пустое тело функции.
```

<a id="sym-462442"></a>

## FPixelCaptureInputFrameI420::GetType

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameI420.cpp, строка 12 · function

```
int32 FPixelCaptureInputFrameI420::GetType() const
```

Возвращает результат I420Buffer->GetFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает I420Buffer->GetFormat()
```

<a id="sym-462443"></a>

## FPixelCaptureInputFrameI420::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameI420.cpp, строка 17 · function

```
int32 FPixelCaptureInputFrameI420::GetWidth() const
```

Возвращает результат I420Buffer->GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает I420Buffer->GetWidth()
```

<a id="sym-462444"></a>

## FPixelCaptureInputFrameI420::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameI420.cpp, строка 22 · function

```
int32 FPixelCaptureInputFrameI420::GetHeight() const
```

Возвращает результат I420Buffer->GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает I420Buffer->GetHeight()
```

<a id="sym-462445"></a>

## FPixelCaptureInputFrameI420::GetBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameI420.cpp, строка 27 · function

```
TSharedPtr<FPixelCaptureBufferI420> FPixelCaptureInputFrameI420::GetBuffer() const
```

AST · строки 27–30

```
29 Возвращает I420Buffer
```

<a id="sym-462446"></a>

## FPixelCaptureInputFrameNV12::FPixelCaptureInputFrameNV12

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameNV12.cpp, строка 6 · function

```
FPixelCaptureInputFrameNV12::FPixelCaptureInputFrameNV12(TSharedPtr<FPixelCaptureBufferNV12> Buffer,TSharedPtr<FPixelCaptureUserData> UserData)
```

AST · строки 6–10

```
7 Инициализирует — : IPixelCaptureInputFrame(UserData) , NV12Buffer(Buffer)
9 Пустое тело функции.
```

<a id="sym-462447"></a>

## FPixelCaptureInputFrameNV12::GetType

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameNV12.cpp, строка 12 · function

```
int32 FPixelCaptureInputFrameNV12::GetType() const
```

Возвращает результат NV12Buffer->GetFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает NV12Buffer->GetFormat()
```

<a id="sym-462448"></a>

## FPixelCaptureInputFrameNV12::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameNV12.cpp, строка 17 · function

```
int32 FPixelCaptureInputFrameNV12::GetWidth() const
```

Возвращает результат NV12Buffer->GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает NV12Buffer->GetWidth()
```

<a id="sym-462449"></a>

## FPixelCaptureInputFrameNV12::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameNV12.cpp, строка 22 · function

```
int32 FPixelCaptureInputFrameNV12::GetHeight() const
```

Возвращает результат NV12Buffer->GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает NV12Buffer->GetHeight()
```

<a id="sym-462450"></a>

## FPixelCaptureInputFrameNV12::GetBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameNV12.cpp, строка 27 · function

```
TSharedPtr<FPixelCaptureBufferNV12> FPixelCaptureInputFrameNV12::GetBuffer() const
```

AST · строки 27–30

```
29 Возвращает NV12Buffer
```

<a id="sym-462451"></a>

## FPixelCaptureInputFrameRHI::FPixelCaptureInputFrameRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameRHI.cpp, строка 6 · function

```
FPixelCaptureInputFrameRHI::FPixelCaptureInputFrameRHI(FTextureRHIRef InFrameTexture,TSharedPtr<FPixelCaptureUserData> UserData)
```

AST · строки 6–10

```
7 Инициализирует — : IPixelCaptureInputFrame(UserData) , FrameTexture(InFrameTexture)
9 Пустое тело функции.
```

<a id="sym-462452"></a>

## FPixelCaptureInputFrameRHI::GetType

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameRHI.cpp, строка 12 · function

```
int32 FPixelCaptureInputFrameRHI::GetType() const
```

AST · строки 12–15

```
14 Возвращает static_cast<int32>(PixelCaptureBufferFormat::FORMAT_RHI)
```

<a id="sym-462453"></a>

## FPixelCaptureInputFrameRHI::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameRHI.cpp, строка 17 · function

```
int32 FPixelCaptureInputFrameRHI::GetWidth() const
```

AST · строки 17–20

```
19 Возвращает FrameTexture->GetDesc().Extent.X
```

<a id="sym-462454"></a>

## FPixelCaptureInputFrameRHI::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureInputFrameRHI.cpp, строка 22 · function

```
int32 FPixelCaptureInputFrameRHI::GetHeight() const
```

AST · строки 22–25

```
24 Возвращает FrameTexture->GetDesc().Extent.Y
```

<a id="sym-462455"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-462456"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCapturePrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelCapture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-462457"></a>

## CopyTexture

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureUtils.h, строка 17 · function

```
void CopyTexture(FRHICommandList & RHICmdList,FTextureRHIRef SourceTexture,FTextureRHIRef DestTexture,FRHIGPUFence * Fence)
```

AST · строки 17–81

```
19 Если (SourceTexture->GetDesc().Format == DestTexture->GetDesc().Format && SourceTexture->GetDesc().Extent.X == DestTexture->GetDesc().Extent.X && SourceTexture->GetDesc().Extent.Y == DestTexture->GetDesc().Extent.Y)
24   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::Unknown, ERHIAccess::CopySrc))
25   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::CopyDest))
28   Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, {})
30 Иначе
32   Объявляет — IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>("Renderer");
34   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
35   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
38   Объявляет — FRHIRenderPassInfo RPInfo(DestTexture, ERenderTargetActions::Load_Store);
39   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("PixelCapture::CopyTexture"))
41   Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
42   Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
43   Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
45   Вызывает RHICmdList.SetViewport(0, 0, 0.0f, DestTexture->GetDesc().Extent.X, DestTexture->GetDesc().Extent.Y, 1.0f)
47   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
48   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
49   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
50   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
51   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
52   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
53   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
54   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
55   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
56   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
58   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), SourceTexture)
60   Объявляет — FIntPoint TargetBufferSize(DestTexture->GetDesc().Extent.X, DestTexture->GetDesc().Extent.Y);
61   Вызывает RendererModule->DrawRectangle(RHICmdList, 0, 0, // Dest X, Y DestTexture->GetDesc().Extent.X, // Dest Width DestTexture->GetDesc().Extent.Y, // Dest Height 0, 0, // Source U, V 1, 1, // Source USize, VSize TargetBufferSize, // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default)
71   Вызывает RHICmdList.EndRenderPass()
73   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::SRVMask, ERHIAccess::CopySrc))
74   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::RTV, ERHIAccess::CopyDest))
77 Если (Fence != nullptr)
79   Вызывает RHICmdList.WriteGPUFence(Fence)
```

<a id="sym-462458"></a>

## CopyTextureRDG

Plugins/Media/PixelCapture/Source/PixelCapture/Private/PixelCaptureUtils.h, строка 83 · function

```
void CopyTextureRDG(FRHICommandListImmediate & RHICmdList,FTextureRHIRef SourceTexture,FTextureRHIRef DestTexture)
```

AST с фрагментами · строки 83–182

```
85 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
88 Объявляет — FRDGTexture* InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTexture, TEXT("PixelCaptureCopySourceTexture")));
91 Объявляет — FRDGTexture* OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestTexture, TEXT("PixelCaptureCopyDestTexture")));
93 Если (InputTexture->Desc.Format == OutputTexture->Desc.Format && InputTexture->Desc.Extent.X == OutputTexture->Desc.Extent.X && InputTexture->Desc.Extent.Y == OutputTexture->Desc.Extent.Y)
98   Вызывает AddDrawTexturePass( GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), InputTexture, OutputTexture, FRDGDrawTextureInfo() )
106 Иначе
118   Ветка препроцессора — #if PLATFORM_APPLE
120     Объявляет — FRDGTextureRef StagingTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(FIntPoint(OutputTexture->Desc.Extent.X, OutputTexture->Desc.Extent.Y), OutputTexture->Desc.Format, OutputTexture->Desc.ClearValue, ETextureCreateFlags::RenderTargetable), TEXT("PixelCaptureCopy Staging"));
121     Объявляет — FScreenPassTextureViewport StagingViewport(StagingTexture);
126   Объявляет — FScreenPassTextureViewport InputViewport(InputTexture);
127   Объявляет — FScreenPassTextureViewport OutputViewport(OutputTexture);
129   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
130   Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
133   Объявляет — int32 ConversionOperation = 0;
134   Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
135   Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(ConversionOperation)
138   Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), InputTexture->Desc.Extent);
140   Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
141   Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* PixelShaderParameters = PixelShader->AllocateAndSetParameters( GraphBuilder, InputTexture, #if PLATFORM_APPLE StagingTexture #else OutputTexture #endif );
151   Объявляет — FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
152   Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
154   Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("PixelCapturerSwizzle"), FScreenPassViewInfo(), #if PLATFORM_APPLE StagingViewport, #else OutputViewport, #endif InputViewport, VertexShader, PixelShader, PixelShaderParameters)
169   Ветка препроцессора — #if PLATFORM_APPLE
171     Вызывает AddDrawTexturePass( GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), StagingTexture, OutputTexture, FRDGDrawTextureInfo() )
181 Вызывает GraphBuilder.Execute()
```

<a id="sym-462459"></a>

## __anonab77e8b50111::FMockInput::FMockInput

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 28 · function

```
__anonab77e8b50111::FMockInput::FMockInput(int32 InWidth,int32 InHeight,int32 InMagicData)
```

AST · строки 28–33

```
29 Инициализирует — : Width(InWidth) , Height(InHeight) , MagicData(InMagicData)
32 Пустое тело функции.
```

<a id="sym-462460"></a>

## __anonab77e8b50111::FMockInput::GetType

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 35 · function

```
int32 __anonab77e8b50111::FMockInput::GetType() const
```

AST · строки 35–35

```
35 Возвращает StaticCast<int32>(EMockFormats::Input)
```

<a id="sym-462461"></a>

## __anonab77e8b50111::FMockInput::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 36 · function

```
int32 __anonab77e8b50111::FMockInput::GetWidth() const
```

AST · строки 36–36

```
36 Возвращает Width
```

<a id="sym-462462"></a>

## __anonab77e8b50111::FMockInput::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 37 · function

```
int32 __anonab77e8b50111::FMockInput::GetHeight() const
```

AST · строки 37–37

```
37 Возвращает Height
```

<a id="sym-462463"></a>

## __anonab77e8b50111::FMockOutput::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 46 · function

```
int32 __anonab77e8b50111::FMockOutput::GetWidth() const
```

AST · строки 46–46

```
46 Возвращает Width
```

<a id="sym-462464"></a>

## __anonab77e8b50111::FMockOutput::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 47 · function

```
int32 __anonab77e8b50111::FMockOutput::GetHeight() const
```

AST · строки 47–47

```
47 Возвращает Height
```

<a id="sym-462465"></a>

## __anonab77e8b50111::FMockCapturer::FMockCapturer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 56 · function

```
__anonab77e8b50111::FMockCapturer::FMockCapturer(int32 InFormat,FIntPoint InOutputResolution,bool InAutoComplete)
```

AST · строки 56–61

```
57 Инициализирует — : Format(InFormat) , OutputResolution(InOutputResolution) , AutoComplete(InAutoComplete)
60 Пустое тело функции.
```

<a id="sym-462466"></a>

## __anonab77e8b50111::FMockCapturer::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 63 · function

```
FString __anonab77e8b50111::FMockCapturer::GetCapturerName() const
```

AST · строки 63–63

```
63 Возвращает "Mock Capturer"
```

<a id="sym-462467"></a>

## __anonab77e8b50111::FMockCapturer::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 65 · function

```
IPixelCaptureOutputFrame * __anonab77e8b50111::FMockCapturer::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

AST · строки 65–68

```
67 Возвращает new FMockOutput()
```

<a id="sym-462468"></a>

## __anonab77e8b50111::FMockCapturer::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 70 · function

```
void __anonab77e8b50111::FMockCapturer::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 70–90

```
72 Вызывает SetIsBusy(true)
74 Вызывает check(InputFrame.GetType() == StaticCast<int32>(EMockFormats::Input))
75 Объявляет — const FMockInput& Input = StaticCast<const FMockInput&>(InputFrame);
76 Объявляет — TSharedPtr<FMockOutput> Output = StaticCastSharedPtr<FMockOutput>(OutputBuffer);
77 Записывает в Output->Width значение OutputResolution.X
78 Записывает в Output->Height значение OutputResolution.Y
79 Записывает в Output->MagicData значение Input.MagicData
81 Если (AutoComplete)
83   Вызывает EndProcess(OutputBuffer)
84   Вызывает SetIsBusy(false)
86 Иначе
88   Записывает в StoredOutputBuffer значение OutputBuffer
```

<a id="sym-462469"></a>

## __anonab77e8b50111::FMockCapturer::MockProcessComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 92 · function

```
void __anonab77e8b50111::FMockCapturer::MockProcessComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

AST · строки 92–96

```
94 Вызывает EndProcess(OutputBuffer)
95 Вызывает SetIsBusy(false)
```

<a id="sym-462470"></a>

## __anonab77e8b50111::FMockCaptureSource::~FMockCaptureSource

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 107 · prototype

```
__anonab77e8b50111::FMockCaptureSource::~FMockCaptureSource()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462471"></a>

## __anonab77e8b50111::FMockCaptureSource::CreateCapturer

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 109 · function

```
TSharedPtr<FPixelCaptureCapturer> __anonab77e8b50111::FMockCaptureSource::CreateCapturer(int32 FinalFormat,FIntPoint OutputResolution)
```

AST · строки 109–122

```
111 Вызывает checkf(FinalFormat == StaticCast<int32>(EMockFormats::Output1) || FinalFormat == StaticCast<int32>(EMockFormats::Output2) || FinalFormat == StaticCast<int32>(EMockFormats::Output3), TEXT("Unknown destination format."))
115 Объявляет — TSharedPtr<FMockCapturer> NewCapturer = MakeShared<FMockCapturer>(FinalFormat, OutputResolution, true);
117 Объявляет — FScopeLock Lock(&CountSection);
118 Вызывает LayerCompleteCounts.Add(NewCapturer.Get(), 0)
120 Вызывает NewCapturer->OnComplete.AddRaw(this, &FMockCaptureSource::OnLayerComplete, NewCapturer.Get())
121 Возвращает NewCapturer
```

<a id="sym-462472"></a>

## __anonab77e8b50111::FMockCaptureSource::OnLayerComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 124 · function

```
void __anonab77e8b50111::FMockCaptureSource::OnLayerComplete(FMockCapturer * Capturer)
```

AST · строки 124–128

```
126 Объявляет — FScopeLock Lock(&CountSection);
127 Операция — LayerCompleteCounts[Capturer]++
```

<a id="sym-462473"></a>

## UE::PixelCapture::MultiCaptureTest::RunTest

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 135 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (MultiCaptureTest,"System.Plugins.PixelCapture.MultiCaptureTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelCapture::MultiCaptureTest::RunTest(const FString & Parameters)
```

AST · строки 135–298

```
137 Объявляет — const TArray<FIntPoint> Resolutions = { { 1024, 768 }, { 512, 384 }, { 256, 192 } };
141 Объявляет — const int32 InputWidth = 1024;
142 Объявляет — const int32 InputHeight = 768;
143 Объявляет — const int32 InputMagicData = 0xDEADBEEF;
147 Объявляет — FMockCapturer Capturer(StaticCast<int32>(EMockFormats::Output1), 1.0f, false);
148 Вызывает TestTrue("Capturer starts uninitialized", Capturer.IsInitialized() == false)
149 Вызывает TestTrue("Capturer starts not busy", Capturer.IsBusy() == false)
150 Вызывает TestTrue("Capturer starts without output", Capturer.HasOutput() == false)
151 Вызывает TestTrue("Capturer returns null if no input present", Capturer.ReadOutput() == nullptr)
152 Вызывает Capturer.Capture(FMockInput(InputWidth, InputHeight, InputMagicData))
153 Вызывает TestTrue("Capturer initialized after frame input", Capturer.IsInitialized() == true)
154 Вызывает TestTrue("Capturer busy after frame input", Capturer.IsBusy() == true)
155 Вызывает TestTrue("Capturer has no output before completing", Capturer.HasOutput() == false)
156 Вызывает TestTrue("Capturer still returns null after input but not complete", Capturer.ReadOutput() == nullptr)
157 Вызывает Capturer.MockProcessComplete(Capturer.StoredOutputBuffer)
158 Вызывает TestTrue("Capturer still initialized after process complete", Capturer.IsInitialized() == true)
159 Вызывает TestTrue("Capturer no longer busy after process complete", Capturer.IsBusy() == false)
160 Вызывает TestTrue("Capturer has output after completing", Capturer.HasOutput() == true)
161 Вызывает TestTrue("Capturer returns output after process complete", Capturer.ReadOutput() != nullptr)
164 Объявляет — FMockCaptureSource CaptureSource;
168 Записывает в CaptureSource.FrameCompleteCount значение 0
169 Вызывает CaptureSource.LayerCompleteCounts.Empty()
171 Объявляет — TSharedPtr<FPixelCaptureCapturerLayered> LayeredCapturer = FPixelCaptureCapturerLayered::Create(&CaptureSource, StaticCast<int32>(EMockFormats::Output1), Resolutions);
172 Вызывает LayeredCapturer->OnComplete.AddLambda([&]() { CaptureSource.FrameCompleteCount++; })
173 Вызывает LayeredCapturer->Capture(FMockInput(InputWidth, InputHeight, InputMagicData))
174 Вызывает TestTrue("Frame complete callback called once.", CaptureSource.FrameCompleteCount == 3)
175 Перебор — for (TMap<FMockCapturer*, int>::ElementType& CaptureComplete : CaptureSource.LayerCompleteCounts)
177   Вызывает TestTrue(FString::Printf(TEXT("Layer %p called complete callback once."), CaptureComplete.Key), CaptureComplete.Value == 1)
179 Цикл — for (int i = 0; i < Resolutions.Num(); ++i)
181   Объявляет — TSharedPtr<FMockOutput> Layer = StaticCastSharedPtr<FMockOutput>(LayeredCapturer->ReadOutput(Resolutions[i]));
182   Вызывает TestTrue(FString::Printf(TEXT("Layer %d has output with correct values."), i), Layer && Layer->Width == Resolutions[i].X && Layer->Height == Resolutions[i].Y && Layer->MagicData == InputMagicData)
189 Записывает в CaptureSource.FrameCompleteCount значение 0
190 Вызывает CaptureSource.LayerCompleteCounts.Empty()
192 Объявляет — TSharedPtr<FPixelCaptureCapturerLayered> LayeredCapturer = FPixelCaptureCapturerLayered::Create(&CaptureSource, StaticCast<int32>(EMockFormats::Output1));
193 Вызывает LayeredCapturer->OnComplete.AddLambda([&]() { CaptureSource.FrameCompleteCount++; })
194 Вызывает LayeredCapturer->Capture(FMockInput(InputWidth, InputHeight, InputMagicData))
195 Вызывает TestTrue("Frame complete callback not called as there's no known output resolutions.", CaptureSource.FrameCompleteCount == 0)
196 Цикл — for (int i = 0; i < Resolutions.Num(); ++i)
199   Объявляет — TSharedPtr<FMockOutput> Layer = StaticCastSharedPtr<FMockOutput>(LayeredCapturer->ReadOutput(Resolutions[i]));
200   Вызывает TestTrue(FString::Printf(TEXT("Layer %d has no output"), i), !Layer.IsValid())
203 Вызывает LayeredCapturer->Capture(FMockInput(InputWidth, InputHeight, InputMagicData))
204 Вызывает TestTrue("Frame complete callback called once per output resolution.", CaptureSource.FrameCompleteCount == 3)
206 Перебор — for (TMap<FMockCapturer*, int>::ElementType& CaptureComplete : CaptureSource.LayerCompleteCounts)
208   Вызывает TestTrue(FString::Printf(TEXT("Layer %p called complete callback once."), CaptureComplete.Key), CaptureComplete.Value == 1)
210 Цикл — for (int i = 0; i < Resolutions.Num(); ++i)
212   Объявляет — TSharedPtr<FMockOutput> Layer = StaticCastSharedPtr<FMockOutput>(LayeredCapturer->ReadOutput(Resolutions[i]));
213   Вызывает TestTrue(FString::Printf(TEXT("Layer %d has output with correct values."), i), Layer && Layer->Width == Resolutions[i].X && Layer->Height == Resolutions[i].Y && Layer->MagicData == InputMagicData)
218 Объявляет — TSharedPtr<FPixelCaptureCapturerMultiFormat> FormatCapturer = FPixelCaptureCapturerMultiFormat::Create(&CaptureSource, Resolutions);
222 Объявляет — const int32 TestFormat = StaticCast<int>(EMockFormats::Output1);
226 Объявляет — const double PreWaitSeconds = FPlatformTime::Seconds();
227 Вызывает FormatCapturer->WaitForFormat(TestFormat, Resolutions[0], 500)
228 Объявляет — const double DeltaSeconds = FPlatformTime::Seconds() - PreWaitSeconds;
229 Вызывает TestTrue("WaitForFormat times out in a reasonable time.", FMath::Abs(DeltaSeconds) < 600)
234 Вызывает FormatCapturer->Capture(FMockInput(InputWidth, InputHeight, InputMagicData))
235 Вызывает TestTrue("MultiFormat Capturer reports correct layer count after input.", FormatCapturer->GetNumLayers() == Resolutions.Num())
236 Цикл — for (int i = 0; i < Resolutions.Num(); ++i)
238   Объявляет — TSharedPtr<FMockOutput> Layer = StaticCastSharedPtr<FMockOutput>(FormatCapturer->RequestFormat(TestFormat, Resolutions[i]));
239   Вызывает TestTrue(FString::Printf(TEXT("Format %d Layer %d has output with correct values."), TestFormat, i), Layer && Layer->Width == Resolutions[i].X && Layer->Height == Resolutions[i].Y && Layer->MagicData == InputMagicData)
244 Вызывает TestTrue("WaitForFormat returns not null after frame input.", FormatCapturer->WaitForFormat(TestFormat, Resolutions[0], 10) != nullptr)
249 Объявляет — const int32 TestFormat = StaticCast<int>(EMockFormats::Output2);
250 Вызывает FormatCapturer->AddOutputFormat(TestFormat)
251 Вызывает FormatCapturer->Capture(FMockInput(InputWidth, InputHeight, InputMagicData))
252 Цикл — for (int i = 0; i < Resolutions.Num(); ++i)
254   Объявляет — TSharedPtr<FMockOutput> Layer = StaticCastSharedPtr<FMockOutput>(FormatCapturer->RequestFormat(TestFormat, Resolutions[i]));
255   Вызывает TestTrue(FString::Printf(TEXT("Format %d Layer %d has output with correct values."), TestFormat, i), Layer && Layer->Width == Resolutions[i].X && Layer->Height == Resolutions[i].Y && Layer->MagicData == InputMagicData)
262 Объявляет — const int32 InputMagicData2 = 0xBAADF00D;
263 Вызывает FormatCapturer->Capture(FMockInput(InputWidth, InputHeight, InputMagicData2))
265 Объявляет — auto CheckFormats = { StaticCast<int>(EMockFormats::Output1), StaticCast<int>(EMockFormats::Output2) };
266 Перебор — for (auto& TestFormat : CheckFormats)
268   Цикл — for (int i = 0; i < Resolutions.Num(); ++i)
270     Объявляет — TSharedPtr<FMockOutput> Layer = StaticCastSharedPtr<FMockOutput>(FormatCapturer->RequestFormat(TestFormat, Resolutions[i]));
271     Вызывает TestTrue(FString::Printf(TEXT("Format %d Layer %d has output with correct values."), TestFormat, i), Layer && Layer->Width == Resolutions[i].X && Layer->Height == Resolutions[i].Y && Layer->MagicData == InputMagicData2)
279 Записывает в CaptureSource.FrameCompleteCount значение 0
280 Вызывает CaptureSource.LayerCompleteCounts.Empty()
283 Записывает в FormatCapturer значение FPixelCaptureCapturerMultiFormat::Create(&CaptureSource, Resolutions)
284 Вызывает FormatCapturer->OnComplete.AddLambda([&]() { CaptureSource.FrameCompleteCount++; })
286 Вызывает FormatCapturer->AddOutputFormat(StaticCast<int>(EMockFormats::Output1))
287 Вызывает FormatCapturer->AddOutputFormat(StaticCast<int>(EMockFormats::Output2))
288 Вызывает FormatCapturer->Capture(FMockInput(InputWidth, InputHeight, InputMagicData))
290 Вызывает TestTrue("MultiFormat Frame complete callback called once.", CaptureSource.FrameCompleteCount == 6)
291 Перебор — for (TMap<FMockCapturer*, int>::ElementType& CaptureComplete : CaptureSource.LayerCompleteCounts)
293   Вызывает TestTrue(FString::Printf(TEXT("Format %d Layer %p called complete callback once."), CaptureComplete.Key->Format, CaptureComplete.Key), CaptureComplete.Value == 1)
297 Возвращает true
```

<a id="sym-462474"></a>

## UE::PixelCapture::MultiCaptureTest::RunTest::__anonab77e8b50202

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 172 · function

```
UE::PixelCapture::MultiCaptureTest::RunTest::__anonab77e8b50202()
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [&]
172 Операция — CaptureSource.FrameCompleteCount++
```

<a id="sym-462475"></a>

## UE::PixelCapture::MultiCaptureTest::RunTest::__anonab77e8b50302

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 193 · function

```
UE::PixelCapture::MultiCaptureTest::RunTest::__anonab77e8b50302()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [&]
193 Операция — CaptureSource.FrameCompleteCount++
```

<a id="sym-462476"></a>

## UE::PixelCapture::MultiCaptureTest::RunTest::__anonab77e8b50402

Plugins/Media/PixelCapture/Source/PixelCapture/Private/Tests/PixelCaptureTests.cpp, строка 284 · function

```
UE::PixelCapture::MultiCaptureTest::RunTest::__anonab77e8b50402()
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [&]
284 Операция — CaptureSource.FrameCompleteCount++
```

<a id="sym-462477"></a>

## IPixelCaptureBuffer::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureBuffer.h, строка 17 · prototype

```
int32 IPixelCaptureBuffer::GetWidth() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462478"></a>

## IPixelCaptureBuffer::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureBuffer.h, строка 22 · prototype

```
int32 IPixelCaptureBuffer::GetHeight() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462479"></a>

## IPixelCaptureBuffer::GetSize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureBuffer.h, строка 27 · prototype

```
int64 IPixelCaptureBuffer::GetSize() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462480"></a>

## IPixelCaptureBuffer::GetFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureBuffer.h, строка 32 · prototype

```
int32 IPixelCaptureBuffer::GetFormat() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462481"></a>

## IPixelCaptureBuffer::GetData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureBuffer.h, строка 37 · prototype

```
const uint8_t * IPixelCaptureBuffer::GetData() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462482"></a>

## IPixelCaptureBuffer::GetMutableData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureBuffer.h, строка 42 · prototype

```
uint8_t * IPixelCaptureBuffer::GetMutableData()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462483"></a>

## IPixelCaptureCapturerSource::CreateCapturer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureCapturerSource.h, строка 22 · prototype

```
TSharedPtr<FPixelCaptureCapturer> IPixelCaptureCapturerSource::CreateCapturer(int32 FinalFormat,FIntPoint OutputResolution)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462484"></a>

## IPixelCaptureCapturerSource::CreateCapturer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureCapturerSource.h, строка 33 · function

```
TSharedPtr<FPixelCaptureCapturer> IPixelCaptureCapturerSource::CreateCapturer(int32 FinalFormat,float FinalScale)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–33

```
33 Возвращает nullptr
```

<a id="sym-462485"></a>

## IPixelCaptureInputFrame::IPixelCaptureInputFrame

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureInputFrame.h, строка 16 · function

```
IPixelCaptureInputFrame::IPixelCaptureInputFrame()
```

AST · строки 16–19

```
18 Записывает в Metadata.SourceTime значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64())
```

<a id="sym-462486"></a>

## IPixelCaptureInputFrame::IPixelCaptureInputFrame

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureInputFrame.h, строка 21 · function

```
IPixelCaptureInputFrame::IPixelCaptureInputFrame(TSharedPtr<FPixelCaptureUserData> UserData)
```

AST · строки 21–25

```
23 Записывает в Metadata.SourceTime значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64())
24 Записывает в Metadata.UserData значение UserData
```

<a id="sym-462487"></a>

## IPixelCaptureInputFrame::~IPixelCaptureInputFrame

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureInputFrame.h, строка 27 · prototype

```
IPixelCaptureInputFrame::~IPixelCaptureInputFrame()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462488"></a>

## IPixelCaptureInputFrame::GetType

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureInputFrame.h, строка 34 · prototype

```
int32 IPixelCaptureInputFrame::GetType() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462489"></a>

## IPixelCaptureInputFrame::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureInputFrame.h, строка 40 · prototype

```
int32 IPixelCaptureInputFrame::GetWidth() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462490"></a>

## IPixelCaptureInputFrame::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureInputFrame.h, строка 46 · prototype

```
int32 IPixelCaptureInputFrame::GetHeight() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462491"></a>

## IPixelCaptureOutputFrame::~IPixelCaptureOutputFrame

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureOutputFrame.h, строка 15 · prototype

```
IPixelCaptureOutputFrame::~IPixelCaptureOutputFrame()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462492"></a>

## IPixelCaptureOutputFrame::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureOutputFrame.h, строка 17 · prototype

```
int32 IPixelCaptureOutputFrame::GetWidth() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462493"></a>

## IPixelCaptureOutputFrame::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/IPixelCaptureOutputFrame.h, строка 18 · prototype

```
int32 IPixelCaptureOutputFrame::GetHeight() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462494"></a>

## FPixelCaptureBufferI010::FPixelCaptureBufferI010

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 18 · prototype

```
UE_API FPixelCaptureBufferI010::FPixelCaptureBufferI010(int InWidth,int InHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462292)

Комментарий исходника

```
Create an empty buffer of the specified size.
```

<a id="sym-462495"></a>

## FPixelCaptureBufferI010::FPixelCaptureBufferI010

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 20 · prototype

```
FPixelCaptureBufferI010::FPixelCaptureBufferI010(const FPixelCaptureBufferI010 & Other)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462496"></a>

## FPixelCaptureBufferI010::~FPixelCaptureBufferI010

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 21 · prototype

```
FPixelCaptureBufferI010::~FPixelCaptureBufferI010()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462497"></a>

## FPixelCaptureBufferI010::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 26 · function

```
int32 FPixelCaptureBufferI010::GetWidth() const
```

AST · строки 26–26

```
26 Возвращает Width
```

<a id="sym-462498"></a>

## FPixelCaptureBufferI010::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 31 · function

```
int32 FPixelCaptureBufferI010::GetHeight() const
```

AST · строки 31–31

```
31 Возвращает Height
```

<a id="sym-462499"></a>

## FPixelCaptureBufferI010::GetFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 36 · function

```
int32 FPixelCaptureBufferI010::GetFormat() const
```

AST · строки 36–36

```
36 Возвращает PixelCaptureBufferFormat::FORMAT_I010
```

<a id="sym-462500"></a>

## FPixelCaptureBufferI010::GetStrideY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 41 · function

```
int32 FPixelCaptureBufferI010::GetStrideY() const
```

AST · строки 41–41

```
41 Возвращает StrideY
```

<a id="sym-462501"></a>

## FPixelCaptureBufferI010::GetStrideUV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 46 · function

```
int32 FPixelCaptureBufferI010::GetStrideUV() const
```

AST · строки 46–46

```
46 Возвращает StrideUV
```

<a id="sym-462502"></a>

## FPixelCaptureBufferI010::GetData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 51 · prototype

```
UE_API const uint8_t * FPixelCaptureBufferI010::GetData() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462293)

Комментарий исходника

```
Gets a const pointer to the beginning of entire buffer for reading.
```

<a id="sym-462503"></a>

## FPixelCaptureBufferI010::GetDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 56 · prototype

```
UE_API const uint16_t * FPixelCaptureBufferI010::GetDataY() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462294)

Комментарий исходника

```
Gets a const pointer to the beginning of the Y plane for reading.
```

<a id="sym-462504"></a>

## FPixelCaptureBufferI010::GetDataU

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 61 · prototype

```
UE_API const uint16_t * FPixelCaptureBufferI010::GetDataU() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462295)

Комментарий исходника

```
Gets a const pointer to the beginning of the U plane for reading.
```

<a id="sym-462505"></a>

## FPixelCaptureBufferI010::GetDataV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 66 · prototype

```
UE_API const uint16_t * FPixelCaptureBufferI010::GetDataV() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462296)

Комментарий исходника

```
Gets a const pointer to the beginning of the V plane for reading.
```

<a id="sym-462506"></a>

## FPixelCaptureBufferI010::GetMutableData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 71 · prototype

```
UE_API uint8_t * FPixelCaptureBufferI010::GetMutableData()
```

[Разбор связанной реализации](symbols-0463.md#sym-462297)

Комментарий исходника

```
Gets a pointer to the beginning of the entire buffer for editing.
```

<a id="sym-462507"></a>

## FPixelCaptureBufferI010::GetMutableDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 76 · prototype

```
UE_API uint16_t * FPixelCaptureBufferI010::GetMutableDataY()
```

[Разбор связанной реализации](symbols-0463.md#sym-462298)

Комментарий исходника

```
Gets a pointer to the beginning of the Y plane for editing.
```

<a id="sym-462508"></a>

## FPixelCaptureBufferI010::GetMutableDataU

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 81 · prototype

```
UE_API uint16_t * FPixelCaptureBufferI010::GetMutableDataU()
```

[Разбор связанной реализации](symbols-0463.md#sym-462299)

Комментарий исходника

```
Gets a pointer to the beginning of the U plane for editing.
```

<a id="sym-462509"></a>

## FPixelCaptureBufferI010::GetMutableDataV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 86 · prototype

```
UE_API uint16_t * FPixelCaptureBufferI010::GetMutableDataV()
```

[Разбор связанной реализации](symbols-0463.md#sym-462300)

Комментарий исходника

```
Gets a pointer to the beginning of the V plane for editing.
```

<a id="sym-462510"></a>

## FPixelCaptureBufferI010::GetDataSizeY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 91 · prototype

```
UE_API int32 FPixelCaptureBufferI010::GetDataSizeY() const
```

Комментарий исходника

```
Gets the size of the Y plane in bytes.
```

<a id="sym-462511"></a>

## FPixelCaptureBufferI010::GetDataSizeUV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 96 · prototype

```
UE_API int32 FPixelCaptureBufferI010::GetDataSizeUV() const
```

Комментарий исходника

```
Gets the size of both the U and V planes in bytes.
```

<a id="sym-462512"></a>

## FPixelCaptureBufferI010::GetSize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 101 · function

```
int64 FPixelCaptureBufferI010::GetSize() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает Data.Num()
```

<a id="sym-462513"></a>

## FPixelCaptureBufferI010::Copy

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI010.h, строка 107 · function

```
void FPixelCaptureBufferI010::Copy(const FPixelCaptureBufferI010 & Other)
```

AST · строки 107–107

```
107 Записывает в *this значение Other
```

<a id="sym-462514"></a>

## FPixelCaptureBufferI420::FPixelCaptureBufferI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 18 · prototype

```
UE_API FPixelCaptureBufferI420::FPixelCaptureBufferI420(int InWidth,int InHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462304)

Комментарий исходника

```
Create an empty buffer of the specified size.
```

<a id="sym-462515"></a>

## FPixelCaptureBufferI420::FPixelCaptureBufferI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 20 · prototype

```
FPixelCaptureBufferI420::FPixelCaptureBufferI420(const FPixelCaptureBufferI420 & Other)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462516"></a>

## FPixelCaptureBufferI420::~FPixelCaptureBufferI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 21 · prototype

```
FPixelCaptureBufferI420::~FPixelCaptureBufferI420()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462517"></a>

## FPixelCaptureBufferI420::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 26 · function

```
int32 FPixelCaptureBufferI420::GetWidth() const
```

AST · строки 26–26

```
26 Возвращает Width
```

<a id="sym-462518"></a>

## FPixelCaptureBufferI420::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 31 · function

```
int32 FPixelCaptureBufferI420::GetHeight() const
```

AST · строки 31–31

```
31 Возвращает Height
```

<a id="sym-462519"></a>

## FPixelCaptureBufferI420::GetFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 36 · function

```
int32 FPixelCaptureBufferI420::GetFormat() const
```

AST · строки 36–36

```
36 Возвращает PixelCaptureBufferFormat::FORMAT_I420
```

<a id="sym-462520"></a>

## FPixelCaptureBufferI420::GetStrideY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 41 · function

```
int32 FPixelCaptureBufferI420::GetStrideY() const
```

AST · строки 41–41

```
41 Возвращает StrideY
```

<a id="sym-462521"></a>

## FPixelCaptureBufferI420::GetStrideUV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 46 · function

```
int32 FPixelCaptureBufferI420::GetStrideUV() const
```

AST · строки 46–46

```
46 Возвращает StrideUV
```

<a id="sym-462522"></a>

## FPixelCaptureBufferI420::GetData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 51 · prototype

```
UE_API const uint8_t * FPixelCaptureBufferI420::GetData() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462305)

Комментарий исходника

```
Gets a const pointer to the beginning of entire buffer for reading.
```

<a id="sym-462523"></a>

## FPixelCaptureBufferI420::GetDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 56 · prototype

```
UE_API const uint8_t * FPixelCaptureBufferI420::GetDataY() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462306)

Комментарий исходника

```
Gets a const pointer to the beginning of the Y plane for reading.
```

<a id="sym-462524"></a>

## FPixelCaptureBufferI420::GetDataU

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 61 · prototype

```
UE_API const uint8_t * FPixelCaptureBufferI420::GetDataU() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462307)

Комментарий исходника

```
Gets a const pointer to the beginning of the U plane for reading.
```

<a id="sym-462525"></a>

## FPixelCaptureBufferI420::GetDataV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 66 · prototype

```
UE_API const uint8_t * FPixelCaptureBufferI420::GetDataV() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462308)

Комментарий исходника

```
Gets a const pointer to the beginning of the V plane for reading.
```

<a id="sym-462526"></a>

## FPixelCaptureBufferI420::GetMutableData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 71 · prototype

```
UE_API uint8_t * FPixelCaptureBufferI420::GetMutableData()
```

[Разбор связанной реализации](symbols-0463.md#sym-462309)

Комментарий исходника

```
Gets a pointer to the beginning of the entire buffer for editing.
```

<a id="sym-462527"></a>

## FPixelCaptureBufferI420::GetMutableDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 76 · prototype

```
UE_API uint8_t * FPixelCaptureBufferI420::GetMutableDataY()
```

[Разбор связанной реализации](symbols-0463.md#sym-462310)

Комментарий исходника

```
Gets a pointer to the beginning of the Y plane for editing.
```

<a id="sym-462528"></a>

## FPixelCaptureBufferI420::GetMutableDataU

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 81 · prototype

```
UE_API uint8_t * FPixelCaptureBufferI420::GetMutableDataU()
```

[Разбор связанной реализации](symbols-0463.md#sym-462311)

Комментарий исходника

```
Gets a pointer to the beginning of the U plane for editing.
```

<a id="sym-462529"></a>

## FPixelCaptureBufferI420::GetMutableDataV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 86 · prototype

```
UE_API uint8_t * FPixelCaptureBufferI420::GetMutableDataV()
```

[Разбор связанной реализации](symbols-0463.md#sym-462312)

Комментарий исходника

```
Gets a pointer to the beginning of the V plane for editing.
```

<a id="sym-462530"></a>

## FPixelCaptureBufferI420::GetDataSizeY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 91 · prototype

```
UE_API int32 FPixelCaptureBufferI420::GetDataSizeY() const
```

Комментарий исходника

```
Gets the size of the Y plane in bytes.
```

<a id="sym-462531"></a>

## FPixelCaptureBufferI420::GetDataSizeUV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 96 · prototype

```
UE_API int32 FPixelCaptureBufferI420::GetDataSizeUV() const
```

Комментарий исходника

```
Gets the size of both the U and V planes in bytes.
```

<a id="sym-462532"></a>

## FPixelCaptureBufferI420::GetSize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 101 · function

```
int64 FPixelCaptureBufferI420::GetSize() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает Data.Num()
```

<a id="sym-462533"></a>

## FPixelCaptureBufferI420::Copy

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferI420.h, строка 107 · function

```
void FPixelCaptureBufferI420::Copy(const FPixelCaptureBufferI420 & Other)
```

AST · строки 107–107

```
107 Записывает в *this значение Other
```

<a id="sym-462534"></a>

## FPixelCaptureBufferNV12::FPixelCaptureBufferNV12

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 18 · prototype

```
UE_API FPixelCaptureBufferNV12::FPixelCaptureBufferNV12(int InWidth,int InHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462316)

Комментарий исходника

```
Create an empty buffer of the specified size.
```

<a id="sym-462535"></a>

## FPixelCaptureBufferNV12::FPixelCaptureBufferNV12

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 20 · prototype

```
FPixelCaptureBufferNV12::FPixelCaptureBufferNV12(const FPixelCaptureBufferNV12 & Other)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462536"></a>

## FPixelCaptureBufferNV12::~FPixelCaptureBufferNV12

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 21 · prototype

```
FPixelCaptureBufferNV12::~FPixelCaptureBufferNV12()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462537"></a>

## FPixelCaptureBufferNV12::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 26 · function

```
int FPixelCaptureBufferNV12::GetWidth() const
```

AST · строки 26–26

```
26 Возвращает Width
```

<a id="sym-462538"></a>

## FPixelCaptureBufferNV12::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 31 · function

```
int FPixelCaptureBufferNV12::GetHeight() const
```

AST · строки 31–31

```
31 Возвращает Height
```

<a id="sym-462539"></a>

## FPixelCaptureBufferNV12::GetFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 36 · function

```
int32 FPixelCaptureBufferNV12::GetFormat() const
```

AST · строки 36–36

```
36 Возвращает PixelCaptureBufferFormat::FORMAT_NV12
```

<a id="sym-462540"></a>

## FPixelCaptureBufferNV12::GetStrideY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 41 · function

```
int FPixelCaptureBufferNV12::GetStrideY() const
```

AST · строки 41–41

```
41 Возвращает StrideY
```

<a id="sym-462541"></a>

## FPixelCaptureBufferNV12::GetStrideUV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 46 · function

```
int FPixelCaptureBufferNV12::GetStrideUV() const
```

AST · строки 46–46

```
46 Возвращает StrideUV
```

<a id="sym-462542"></a>

## FPixelCaptureBufferNV12::GetData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 51 · prototype

```
UE_API const uint8_t * FPixelCaptureBufferNV12::GetData() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462317)

Комментарий исходника

```
Gets a const pointer to the beginning of entire buffer for reading.
```

<a id="sym-462543"></a>

## FPixelCaptureBufferNV12::GetDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 56 · prototype

```
UE_API const uint8_t * FPixelCaptureBufferNV12::GetDataY() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462318)

Комментарий исходника

```
Gets a const pointer to the beginning of the Y plane for reading.
```

<a id="sym-462544"></a>

## FPixelCaptureBufferNV12::GetDataUV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 61 · prototype

```
UE_API const uint8_t * FPixelCaptureBufferNV12::GetDataUV() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462319)

Комментарий исходника

```
Gets a const pointer to the beginning of the U plane for reading.
```

<a id="sym-462545"></a>

## FPixelCaptureBufferNV12::GetMutableData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 66 · prototype

```
UE_API uint8_t * FPixelCaptureBufferNV12::GetMutableData()
```

[Разбор связанной реализации](symbols-0463.md#sym-462320)

Комментарий исходника

```
Gets a pointer to the beginning of the entire buffer for editing.
```

<a id="sym-462546"></a>

## FPixelCaptureBufferNV12::GetMutableDataY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 71 · prototype

```
UE_API uint8_t * FPixelCaptureBufferNV12::GetMutableDataY()
```

[Разбор связанной реализации](symbols-0463.md#sym-462321)

Комментарий исходника

```
Gets a pointer to the beginning of the Y plane for editing.
```

<a id="sym-462547"></a>

## FPixelCaptureBufferNV12::GetMutableDataUV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 76 · prototype

```
UE_API uint8_t * FPixelCaptureBufferNV12::GetMutableDataUV()
```

[Разбор связанной реализации](symbols-0463.md#sym-462322)

Комментарий исходника

```
Gets a pointer to the beginning of the U plane for editing.
```

<a id="sym-462548"></a>

## FPixelCaptureBufferNV12::GetDataSizeY

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 81 · prototype

```
UE_API int FPixelCaptureBufferNV12::GetDataSizeY() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462323)

Комментарий исходника

```
Gets the size of the Y plane in bytes.
```

<a id="sym-462549"></a>

## FPixelCaptureBufferNV12::GetDataSizeUV

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 86 · prototype

```
UE_API int FPixelCaptureBufferNV12::GetDataSizeUV() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462324)

Комментарий исходника

```
Gets the size of both the UV plane in bytes.
```

<a id="sym-462550"></a>

## FPixelCaptureBufferNV12::GetSize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 91 · function

```
int64 FPixelCaptureBufferNV12::GetSize() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает Data.Num()
```

<a id="sym-462551"></a>

## FPixelCaptureBufferNV12::Copy

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureBufferNV12.h, строка 97 · function

```
void FPixelCaptureBufferNV12::Copy(const FPixelCaptureBufferNV12 & Other)
```

AST · строки 97–97

```
97 Записывает в *this значение Other
```

<a id="sym-462552"></a>

## UE::PixelCapture::MarkCPUWorkStart

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 15 · prototype

```
void UE::PixelCapture::MarkCPUWorkStart(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462325)

<a id="sym-462553"></a>

## UE::PixelCapture::MarkCPUWorkEnd

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 16 · prototype

```
void UE::PixelCapture::MarkCPUWorkEnd(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462326)

<a id="sym-462554"></a>

## UE::PixelCapture::MarkGPUWorkStart

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 17 · prototype

```
void UE::PixelCapture::MarkGPUWorkStart(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462327)

<a id="sym-462555"></a>

## UE::PixelCapture::MarkGPUWorkEnd

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 18 · prototype

```
void UE::PixelCapture::MarkGPUWorkEnd(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462328)

<a id="sym-462556"></a>

## FPixelCaptureCapturer::FPixelCaptureCapturer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 43 · prototype

```
UE_API FPixelCaptureCapturer::FPixelCaptureCapturer(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462329)

<a id="sym-462557"></a>

## FPixelCaptureCapturer::~FPixelCaptureCapturer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 44 · prototype

```
UE_API FPixelCaptureCapturer::~FPixelCaptureCapturer()
```

[Разбор связанной реализации](symbols-0463.md#sym-462330)

<a id="sym-462558"></a>

## FPixelCaptureCapturer::Capture

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 50 · prototype

```
UE_API void FPixelCaptureCapturer::Capture(const IPixelCaptureInputFrame & InputFrame)
```

[Разбор связанной реализации](symbols-0463.md#sym-462332)

Комментарий исходника

```
Called when an input frame needs capturing.
@param InputFrame The input frame to be captured.
```

<a id="sym-462559"></a>

## FPixelCaptureCapturer::IsInitialized

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 57 · function

```
bool FPixelCaptureCapturer::IsInitialized() const
```

AST · строки 57–57

```
57 Возвращает bInitialized
```

<a id="sym-462560"></a>

## FPixelCaptureCapturer::IsBusy

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 63 · function

```
bool FPixelCaptureCapturer::IsBusy() const
```

AST · строки 63–63

```
63 Возвращает bBusy
```

<a id="sym-462561"></a>

## FPixelCaptureCapturer::HasOutput

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 69 · function

```
bool FPixelCaptureCapturer::HasOutput() const
```

AST · строки 69–69

```
69 Возвращает bHasOutput
```

<a id="sym-462562"></a>

## FPixelCaptureCapturer::ReadOutput

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 75 · prototype

```
UE_API TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturer::ReadOutput()
```

[Разбор связанной реализации](symbols-0463.md#sym-462331)

Комментарий исходника

```
Gets the output frame from the output buffer.
@return The output data of this process.
```

<a id="sym-462563"></a>

## FPixelCaptureCapturer::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 80 · prototype

```
FPixelCaptureCapturer::DECLARE_TS_MULTICAST_DELEGATE(FOnComplete)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Listen on this to be notified when the capture process completes for each input.
```

<a id="sym-462564"></a>

## FPixelCaptureCapturer::SetIsBusy

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 88 · function

```
void FPixelCaptureCapturer::SetIsBusy(bool bInBusy)
```

Выполняет присваивание bBusy из bInBusy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в bBusy значение bInBusy
```

<a id="sym-462565"></a>

## FPixelCaptureCapturer::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 95 · prototype

```
FString FPixelCaptureCapturer::GetCapturerName() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462566"></a>

## FPixelCaptureCapturer::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 102 · prototype

```
UE_API void FPixelCaptureCapturer::Initialize(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462333)

Комментарий исходника

```
Initializes the process to be ready for work. Called once at startup.
@param InputWidth The pixel count of the input frame width
@param InputHeight The pixel count of the input frame height
```

<a id="sym-462567"></a>

## FPixelCaptureCapturer::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 110 · prototype

```
IPixelCaptureOutputFrame * FPixelCaptureCapturer::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462568"></a>

## FPixelCaptureCapturer::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 118 · function

```
void FPixelCaptureCapturer::BeginProcess(const IPixelCaptureInputFrame & InputFrame,IPixelCaptureOutputFrame * OutputBuffer)
```

Границы Ctags · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-462569"></a>

## FPixelCaptureCapturer::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 119 · prototype

```
void FPixelCaptureCapturer::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-462570"></a>

## FPixelCaptureCapturer::MarkCPUWorkStart

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 125 · function

```
void FPixelCaptureCapturer::MarkCPUWorkStart()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-462571"></a>

## FPixelCaptureCapturer::MarkCPUWorkEnd

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 131 · function

```
void FPixelCaptureCapturer::MarkCPUWorkEnd()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-462572"></a>

## FPixelCaptureCapturer::MarkGPUWorkStart

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 137 · function

```
void FPixelCaptureCapturer::MarkGPUWorkStart()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-462573"></a>

## FPixelCaptureCapturer::MarkGPUWorkEnd

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 143 · function

```
void FPixelCaptureCapturer::MarkGPUWorkEnd()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-462574"></a>

## FPixelCaptureCapturer::EndProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 149 · function

```
void FPixelCaptureCapturer::EndProcess()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-462575"></a>

## FPixelCaptureCapturer::EndProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 150 · prototype

```
UE_API void FPixelCaptureCapturer::EndProcess(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462337)

<a id="sym-462576"></a>

## FPixelCaptureCapturer::InitMetadata

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 170 · prototype

```
UE_API void FPixelCaptureCapturer::InitMetadata(FPixelCaptureFrameMetadata InputMetadata,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462335)

<a id="sym-462577"></a>

## FPixelCaptureCapturer::FinalizeMetadata

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturer.h, строка 171 · prototype

```
UE_API void FPixelCaptureCapturer::FinalizeMetadata(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462336)

<a id="sym-462578"></a>

## FPixelCaptureCapturerI420::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420.h, строка 17 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerI420> FPixelCaptureCapturerI420::Create(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462338)

<a id="sym-462579"></a>

## FPixelCaptureCapturerI420::~FPixelCaptureCapturerI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420.h, строка 18 · prototype

```
FPixelCaptureCapturerI420::~FPixelCaptureCapturerI420()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462580"></a>

## FPixelCaptureCapturerI420::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420.h, строка 21 · function

```
FString FPixelCaptureCapturerI420::GetCapturerName() const
```

AST · строки 21–21

```
21 Возвращает "I420 Copy"
```

<a id="sym-462581"></a>

## FPixelCaptureCapturerI420::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420.h, строка 22 · prototype

```
UE_API void FPixelCaptureCapturerI420::Initialize(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462340)

<a id="sym-462582"></a>

## FPixelCaptureCapturerI420::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420.h, строка 23 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerI420::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462341)

<a id="sym-462583"></a>

## FPixelCaptureCapturerI420::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420.h, строка 24 · prototype

```
UE_API void FPixelCaptureCapturerI420::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462342)

<a id="sym-462584"></a>

## FPixelCaptureCapturerI420::FPixelCaptureCapturerI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420.h, строка 27 · prototype

```
UE_API FPixelCaptureCapturerI420::FPixelCaptureCapturerI420(FPixelCaptureCapturerConfig & Config)
```

[Разбор связанной реализации](symbols-0463.md#sym-462339)

<a id="sym-462585"></a>

## FPixelCaptureCapturerI420ToRHI::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420ToRHI.h, строка 17 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerI420ToRHI> FPixelCaptureCapturerI420ToRHI::Create(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462343)

<a id="sym-462586"></a>

## FPixelCaptureCapturerI420ToRHI::~FPixelCaptureCapturerI420ToRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420ToRHI.h, строка 18 · prototype

```
UE_API FPixelCaptureCapturerI420ToRHI::~FPixelCaptureCapturerI420ToRHI()
```

[Разбор связанной реализации](symbols-0463.md#sym-462345)

<a id="sym-462587"></a>

## FPixelCaptureCapturerI420ToRHI::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420ToRHI.h, строка 21 · function

```
FString FPixelCaptureCapturerI420ToRHI::GetCapturerName() const
```

AST · строки 21–21

```
21 Возвращает "I420ToRHI"
```

<a id="sym-462588"></a>

## FPixelCaptureCapturerI420ToRHI::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420ToRHI.h, строка 22 · prototype

```
UE_API void FPixelCaptureCapturerI420ToRHI::Initialize(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462346)

<a id="sym-462589"></a>

## FPixelCaptureCapturerI420ToRHI::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420ToRHI.h, строка 23 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerI420ToRHI::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462347)

<a id="sym-462590"></a>

## FPixelCaptureCapturerI420ToRHI::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420ToRHI.h, строка 24 · prototype

```
UE_API void FPixelCaptureCapturerI420ToRHI::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462348)

<a id="sym-462591"></a>

## FPixelCaptureCapturerI420ToRHI::FPixelCaptureCapturerI420ToRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerI420ToRHI.h, строка 29 · prototype

```
UE_API FPixelCaptureCapturerI420ToRHI::FPixelCaptureCapturerI420ToRHI(FPixelCaptureCapturerConfig & Config)
```

[Разбор связанной реализации](symbols-0463.md#sym-462344)

<a id="sym-462592"></a>

## FPixelCaptureCapturerLayered::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 22 · prototype

```
TSharedPtr<FPixelCaptureCapturerLayered> FPixelCaptureCapturerLayered::Create(IPixelCaptureCapturerSource * InCapturerSource,int32 InDestinationFormat,TArray<FIntPoint> InOutputResolutions={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462350)

Комментарий исходника

```
Create a new Layered Capturer.
@param InCapturerSource A source for capturers for each layer.
@param InDestinationFormat The format to capture to.
@param InOutputResolutions An optional parameter to specify the resolutions to create capture processes for during construction.
```

<a id="sym-462593"></a>

## FPixelCaptureCapturerLayered::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 31 · prototype

```
TSharedPtr<FPixelCaptureCapturerLayered> FPixelCaptureCapturerLayered::Create(IPixelCaptureCapturerSource * InCapturerSource,int32 InDestinationFormat,TArray<float> LayerScales)
```

[Разбор связанной реализации](symbols-0463.md#sym-462351)

Комментарий исходника

```
Create a new Layered Capturer.
@param InCapturerSource A source for capturers for each layer.
@param InDestinationFormat The format to capture to.
@param LayerScales A list of scales for each layer.
```

<a id="sym-462594"></a>

## FPixelCaptureCapturerLayered::~FPixelCaptureCapturerLayered

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 33 · prototype

```
FPixelCaptureCapturerLayered::~FPixelCaptureCapturerLayered()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462595"></a>

## FPixelCaptureCapturerLayered::Capture

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 38 · prototype

```
void FPixelCaptureCapturerLayered::Capture(const IPixelCaptureInputFrame & SourceFrame)
```

[Разбор связанной реализации](symbols-0463.md#sym-462355)

Комментарий исходника

```
Begins the capture process of a given frame.
```

<a id="sym-462596"></a>

## FPixelCaptureCapturerLayered::ReadOutput

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 46 · prototype

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerLayered::ReadOutput(FIntPoint LayerSize)
```

[Разбор связанной реализации](symbols-0463.md#sym-462353)

Комментарий исходника

```
Try to read the result of the capture process. May return null if no output
has been captured yet.
@param LayerSize The resolution of the layer to try and read the output from.
@return The captured frame layer if one exists. Null otherwise.
```

<a id="sym-462597"></a>

## FPixelCaptureCapturerLayered::ReadOutput

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 55 · function

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerLayered::ReadOutput(int32 LayerIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-462598"></a>

## FPixelCaptureCapturerLayered::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 61 · prototype

```
FPixelCaptureCapturerLayered::DECLARE_TS_MULTICAST_DELEGATE(FOnComplete)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
A callback to broadcast on when the frame has completed the capture process.
Called once when all layers of a given input frame have completed.
```

<a id="sym-462599"></a>

## FPixelCaptureCapturerLayered::FPixelCaptureCapturerLayered

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 65 · prototype

```
FPixelCaptureCapturerLayered::FPixelCaptureCapturerLayered(IPixelCaptureCapturerSource * InCapturerSource,int32 InDestinationFormat)
```

[Разбор связанной реализации](symbols-0463.md#sym-462352)

<a id="sym-462600"></a>

## FPixelCaptureCapturerLayered::OnCaptureComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerLayered.h, строка 67 · prototype

```
void FPixelCaptureCapturerLayered::OnCaptureComplete()
```

[Разбор связанной реализации](symbols-0463.md#sym-462354)

<a id="sym-462601"></a>

## FPixelCaptureCapturerMultiFormat::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 24 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerMultiFormat> FPixelCaptureCapturerMultiFormat::Create(IPixelCaptureCapturerSource * InCapturerSource,TArray<FIntPoint> InOutputResolutions={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462375)

Комментарий исходника

```
Create a new multi-format multi-Layered Capturer.
@param InCapturerSource A source for capturers for each layer.
@param InOutputResolutions An optional parameter containing the output resolutions if known.
```

<a id="sym-462602"></a>

## FPixelCaptureCapturerMultiFormat::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 32 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerMultiFormat> FPixelCaptureCapturerMultiFormat::Create(IPixelCaptureCapturerSource * InCapturerSource,TArray<float> LayerScales)
```

[Разбор связанной реализации](symbols-0463.md#sym-462376)

Комментарий исходника

```
Create a new multi-format multi-Layered Capturer.
@param InCapturerSource A source for capturers for each layer.
@param LayerScales A list of scales for each layer.
```

<a id="sym-462603"></a>

## FPixelCaptureCapturerMultiFormat::~FPixelCaptureCapturerMultiFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 34 · prototype

```
UE_API FPixelCaptureCapturerMultiFormat::~FPixelCaptureCapturerMultiFormat()
```

[Разбор связанной реализации](symbols-0463.md#sym-462378)

<a id="sym-462604"></a>

## FPixelCaptureCapturerMultiFormat::GetNumLayers

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 40 · function

```
int32 FPixelCaptureCapturerMultiFormat::GetNumLayers() const
```

Возвращает результат LayerSizes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает LayerSizes.Num()
```

<a id="sym-462605"></a>

## FPixelCaptureCapturerMultiFormat::GetLayerSizes

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 46 · function

```
TArray<FIntPoint> FPixelCaptureCapturerMultiFormat::GetLayerSizes() const
```

Возвращает результат LayerSizes.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает LayerSizes.Array()
```

<a id="sym-462606"></a>

## FPixelCaptureCapturerMultiFormat::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 53 · function

```
int32 FPixelCaptureCapturerMultiFormat::GetWidth(int LayerIndex) const
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-462607"></a>

## FPixelCaptureCapturerMultiFormat::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 60 · function

```
int32 FPixelCaptureCapturerMultiFormat::GetHeight(int LayerIndex) const
```

AST · строки 60–60

```
60 Возвращает 0
```

<a id="sym-462608"></a>

## FPixelCaptureCapturerMultiFormat::Capture

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 65 · prototype

```
UE_API void FPixelCaptureCapturerMultiFormat::Capture(const IPixelCaptureInputFrame & SourceFrame)
```

[Разбор связанной реализации](symbols-0463.md#sym-462379)

Комментарий исходника

```
Begins the capture process of a given frame.
```

<a id="sym-462609"></a>

## FPixelCaptureCapturerMultiFormat::AddOutputFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 72 · prototype

```
UE_API void FPixelCaptureCapturerMultiFormat::AddOutputFormat(int32 Format)
```

[Разбор связанной реализации](symbols-0463.md#sym-462380)

Комментарий исходника

```
Sets up a capture pipeline for the given destination format. No effect if the
pipeline already exists.
@param Format The destination format for the requested pipeline.
```

<a id="sym-462610"></a>

## FPixelCaptureCapturerMultiFormat::RequestFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 83 · prototype

```
UE_API TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerMultiFormat::RequestFormat(int32 Format,FIntPoint LayerSize)
```

[Разбор связанной реализации](symbols-0463.md#sym-462381)

Комментарий исходника

```
Requests the output in a specific format. If this is the first request for
the format and AddOutputFormat has not been called for the format then this
call will return nullptr. Otherwise will return the buffer for the format
provided the capture has completed.
@param Format The format we want the output in.
@param LayerSize The resolution of the layer we want to get the output of.
@return The final buffer of a given format if it exists or null.
```

<a id="sym-462611"></a>

## FPixelCaptureCapturerMultiFormat::RequestFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 95 · function

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerMultiFormat::RequestFormat(int32 Format,int32 LayerIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 95–95

```
95 Возвращает nullptr
```

<a id="sym-462612"></a>

## FPixelCaptureCapturerMultiFormat::WaitForFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 107 · prototype

```
UE_API TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerMultiFormat::WaitForFormat(int32 Format,FIntPoint LayerSize,uint32 MaxWaitTime=5000)
```

[Разбор связанной реализации](symbols-0463.md#sym-462383)

Комментарий исходника

```
Like RequestFormat except if the format does not exist it will add it and then
wait for the format to have output.
NOTE: This will block the calling thread so it is important that the capture
process is not dependent on this calling thread or we will deadlock.
@param Format The format we want the output in.
@param LayerSize The resolution of the layer we want to get the output of.
@param MaxWaitTime The max number of milliseconds to wait for a frame. Default is 5 seconds.
@return The final buffer of a given format or null in case of timeout or the capturer has been disconnected.
```

<a id="sym-462613"></a>

## FPixelCaptureCapturerMultiFormat::WaitForFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 120 · function

```
TSharedPtr<IPixelCaptureOutputFrame> FPixelCaptureCapturerMultiFormat::WaitForFormat(int32 Format,int32 LayerIndex,uint32 MaxWaitTime=5000)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 120–120

```
120 Возвращает nullptr
```

<a id="sym-462614"></a>

## FPixelCaptureCapturerMultiFormat::OnDisconnected

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 126 · prototype

```
UE_API void FPixelCaptureCapturerMultiFormat::OnDisconnected()
```

[Разбор связанной реализации](symbols-0463.md#sym-462384)

Комментарий исходника

```
Call to notify this capturer that it has been disconnected and no more frames
will be captured and any waiting for format calls should stop waiting.
```

<a id="sym-462615"></a>

## FPixelCaptureCapturerMultiFormat::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 131 · prototype

```
FPixelCaptureCapturerMultiFormat::DECLARE_TS_MULTICAST_DELEGATE(FOnComplete)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Listen on this to be notified when a frame completes all capture formats/layers.
```

<a id="sym-462616"></a>

## FPixelCaptureCapturerMultiFormat::FPixelCaptureCapturerMultiFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 135 · prototype

```
UE_API FPixelCaptureCapturerMultiFormat::FPixelCaptureCapturerMultiFormat(IPixelCaptureCapturerSource * InCapturerSource,TArray<FIntPoint> InOutputResolutions)
```

[Разбор связанной реализации](symbols-0463.md#sym-462377)

<a id="sym-462617"></a>

## FPixelCaptureCapturerMultiFormat::OnCaptureFormatComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 136 · prototype

```
UE_API void FPixelCaptureCapturerMultiFormat::OnCaptureFormatComplete(int32 Format)
```

[Разбор связанной реализации](symbols-0463.md#sym-462385)

<a id="sym-462618"></a>

## FPixelCaptureCapturerMultiFormat::GetEventForFormat

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 138 · prototype

```
UE_API FEvent * FPixelCaptureCapturerMultiFormat::GetEventForFormat(int32 Format)
```

[Разбор связанной реализации](symbols-0463.md#sym-462386)

<a id="sym-462619"></a>

## FPixelCaptureCapturerMultiFormat::CheckFormatEvent

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 139 · prototype

```
UE_API void FPixelCaptureCapturerMultiFormat::CheckFormatEvent(int32 Format)
```

[Разбор связанной реализации](symbols-0463.md#sym-462387)

<a id="sym-462620"></a>

## FPixelCaptureCapturerMultiFormat::FreeEvent

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 140 · prototype

```
UE_API void FPixelCaptureCapturerMultiFormat::FreeEvent(int32 Format,FEvent * Event)
```

[Разбор связанной реализации](symbols-0463.md#sym-462388)

<a id="sym-462621"></a>

## FPixelCaptureCapturerMultiFormat::FlushWaitingEvents

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerMultiFormat.h, строка 141 · prototype

```
UE_API void FPixelCaptureCapturerMultiFormat::FlushWaitingEvents()
```

[Разбор связанной реализации](symbols-0463.md#sym-462389)

<a id="sym-462622"></a>

## FPixelCaptureCapturerNV12ToRHI::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerNV12ToRHI.h, строка 17 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerNV12ToRHI> FPixelCaptureCapturerNV12ToRHI::Create(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462390)

<a id="sym-462623"></a>

## FPixelCaptureCapturerNV12ToRHI::~FPixelCaptureCapturerNV12ToRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerNV12ToRHI.h, строка 18 · prototype

```
UE_API FPixelCaptureCapturerNV12ToRHI::~FPixelCaptureCapturerNV12ToRHI()
```

[Разбор связанной реализации](symbols-0463.md#sym-462392)

<a id="sym-462624"></a>

## FPixelCaptureCapturerNV12ToRHI::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerNV12ToRHI.h, строка 21 · function

```
FString FPixelCaptureCapturerNV12ToRHI::GetCapturerName() const
```

AST · строки 21–21

```
21 Возвращает "NV12ToRHI"
```

<a id="sym-462625"></a>

## FPixelCaptureCapturerNV12ToRHI::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerNV12ToRHI.h, строка 22 · prototype

```
UE_API void FPixelCaptureCapturerNV12ToRHI::Initialize(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462393)

<a id="sym-462626"></a>

## FPixelCaptureCapturerNV12ToRHI::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerNV12ToRHI.h, строка 23 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerNV12ToRHI::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462394)

<a id="sym-462627"></a>

## FPixelCaptureCapturerNV12ToRHI::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerNV12ToRHI.h, строка 24 · prototype

```
UE_API void FPixelCaptureCapturerNV12ToRHI::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462395)

<a id="sym-462628"></a>

## FPixelCaptureCapturerNV12ToRHI::FPixelCaptureCapturerNV12ToRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerNV12ToRHI.h, строка 29 · prototype

```
UE_API FPixelCaptureCapturerNV12ToRHI::FPixelCaptureCapturerNV12ToRHI(FPixelCaptureCapturerConfig & Config)
```

[Разбор связанной реализации](symbols-0463.md#sym-462391)

<a id="sym-462629"></a>

## FPixelCaptureCapturerRHI::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 18 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerRHI> FPixelCaptureCapturerRHI::Create(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462397)

<a id="sym-462630"></a>

## FPixelCaptureCapturerRHI::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 21 · function

```
TSharedPtr<FPixelCaptureCapturerRHI> FPixelCaptureCapturerRHI::Create(float InScale)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 21–21

```
21 Возвращает nullptr
```

<a id="sym-462631"></a>

## FPixelCaptureCapturerRHI::~FPixelCaptureCapturerRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 23 · prototype

```
FPixelCaptureCapturerRHI::~FPixelCaptureCapturerRHI()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462632"></a>

## FPixelCaptureCapturerRHI::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 26 · function

```
FString FPixelCaptureCapturerRHI::GetCapturerName() const
```

AST · строки 26–26

```
26 Возвращает "RHI Copy"
```

<a id="sym-462633"></a>

## FPixelCaptureCapturerRHI::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 27 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerRHI::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462399)

<a id="sym-462634"></a>

## FPixelCaptureCapturerRHI::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 28 · prototype

```
UE_API void FPixelCaptureCapturerRHI::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462400)

<a id="sym-462635"></a>

## FPixelCaptureCapturerRHI::FPixelCaptureCapturerRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 33 · prototype

```
UE_API FPixelCaptureCapturerRHI::FPixelCaptureCapturerRHI(FPixelCaptureCapturerConfig & Config)
```

[Разбор связанной реализации](symbols-0463.md#sym-462398)

<a id="sym-462636"></a>

## FPixelCaptureCapturerRHI::CheckComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 34 · prototype

```
UE_API void FPixelCaptureCapturerRHI::CheckComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer,FGPUFenceRHIRef Fence)
```

[Разбор связанной реализации](symbols-0463.md#sym-462403)

<a id="sym-462637"></a>

## FPixelCaptureCapturerRHI::OnRHIStageComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHI.h, строка 35 · prototype

```
UE_API void FPixelCaptureCapturerRHI::OnRHIStageComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462405)

<a id="sym-462638"></a>

## FPixelCaptureCapturerRHINoCopy::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHINoCopy.h, строка 23 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerRHINoCopy> FPixelCaptureCapturerRHINoCopy::Create(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462406)

Комментарий исходника

```
Creates a new capturer that assigns the output frame to the input frame. NOTE: This means this capturer doesn't support resolution or format changes
```

<a id="sym-462639"></a>

## FPixelCaptureCapturerRHINoCopy::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHINoCopy.h, строка 26 · function

```
TSharedPtr<FPixelCaptureCapturerRHINoCopy> FPixelCaptureCapturerRHINoCopy::Create(float InScale)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-462640"></a>

## FPixelCaptureCapturerRHINoCopy::~FPixelCaptureCapturerRHINoCopy

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHINoCopy.h, строка 28 · prototype

```
FPixelCaptureCapturerRHINoCopy::~FPixelCaptureCapturerRHINoCopy()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462641"></a>

## FPixelCaptureCapturerRHINoCopy::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHINoCopy.h, строка 31 · function

```
FString FPixelCaptureCapturerRHINoCopy::GetCapturerName() const
```

AST · строки 31–31

```
31 Возвращает "RHI No Copy"
```

<a id="sym-462642"></a>

## FPixelCaptureCapturerRHINoCopy::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHINoCopy.h, строка 32 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerRHINoCopy::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462408)

<a id="sym-462643"></a>

## FPixelCaptureCapturerRHINoCopy::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHINoCopy.h, строка 33 · prototype

```
UE_API void FPixelCaptureCapturerRHINoCopy::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462409)

<a id="sym-462644"></a>

## FPixelCaptureCapturerRHINoCopy::FPixelCaptureCapturerRHINoCopy

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHINoCopy.h, строка 36 · prototype

```
UE_API FPixelCaptureCapturerRHINoCopy::FPixelCaptureCapturerRHINoCopy(FPixelCaptureCapturerConfig & Config)
```

[Разбор связанной реализации](symbols-0463.md#sym-462407)

<a id="sym-462645"></a>

## FPixelCaptureCapturerRHIRDG::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 18 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerRHIRDG> FPixelCaptureCapturerRHIRDG::Create(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462410)

<a id="sym-462646"></a>

## FPixelCaptureCapturerRHIRDG::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 21 · function

```
TSharedPtr<FPixelCaptureCapturerRHIRDG> FPixelCaptureCapturerRHIRDG::Create(float InScale)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 21–21

```
21 Возвращает nullptr
```

<a id="sym-462647"></a>

## FPixelCaptureCapturerRHIRDG::~FPixelCaptureCapturerRHIRDG

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 23 · prototype

```
FPixelCaptureCapturerRHIRDG::~FPixelCaptureCapturerRHIRDG()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462648"></a>

## FPixelCaptureCapturerRHIRDG::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 26 · function

```
FString FPixelCaptureCapturerRHIRDG::GetCapturerName() const
```

AST · строки 26–26

```
26 Возвращает "RHI RDG Copy"
```

<a id="sym-462649"></a>

## FPixelCaptureCapturerRHIRDG::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 27 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerRHIRDG::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462412)

<a id="sym-462650"></a>

## FPixelCaptureCapturerRHIRDG::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 28 · prototype

```
UE_API void FPixelCaptureCapturerRHIRDG::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462413)

<a id="sym-462651"></a>

## FPixelCaptureCapturerRHIRDG::FPixelCaptureCapturerRHIRDG

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 31 · prototype

```
UE_API FPixelCaptureCapturerRHIRDG::FPixelCaptureCapturerRHIRDG(FPixelCaptureCapturerConfig & Config)
```

[Разбор связанной реализации](symbols-0463.md#sym-462411)

<a id="sym-462652"></a>

## FPixelCaptureCapturerRHIRDG::CheckComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 32 · prototype

```
UE_API void FPixelCaptureCapturerRHIRDG::CheckComplete()
```

[Разбор связанной реализации](symbols-0463.md#sym-462414)

<a id="sym-462653"></a>

## FPixelCaptureCapturerRHIRDG::OnRHIStageComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIRDG.h, строка 33 · prototype

```
UE_API void FPixelCaptureCapturerRHIRDG::OnRHIStageComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462415)

<a id="sym-462654"></a>

## FPixelCaptureCapturerRHIToI420CPU::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 20 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerRHIToI420CPU> FPixelCaptureCapturerRHIToI420CPU::Create(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462416)

<a id="sym-462655"></a>

## FPixelCaptureCapturerRHIToI420CPU::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 23 · function

```
TSharedPtr<FPixelCaptureCapturerRHIToI420CPU> FPixelCaptureCapturerRHIToI420CPU::Create(float InScale)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-462656"></a>

## FPixelCaptureCapturerRHIToI420CPU::~FPixelCaptureCapturerRHIToI420CPU

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 25 · prototype

```
UE_API FPixelCaptureCapturerRHIToI420CPU::~FPixelCaptureCapturerRHIToI420CPU()
```

[Разбор связанной реализации](symbols-0463.md#sym-462418)

<a id="sym-462657"></a>

## FPixelCaptureCapturerRHIToI420CPU::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 28 · function

```
FString FPixelCaptureCapturerRHIToI420CPU::GetCapturerName() const
```

AST · строки 28–28

```
28 Возвращает "RHIToI420CPU"
```

<a id="sym-462658"></a>

## FPixelCaptureCapturerRHIToI420CPU::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 29 · prototype

```
UE_API void FPixelCaptureCapturerRHIToI420CPU::Initialize(int32 InputWidth,int32 InputHeight)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0463.md#sym-462420) · [вариант 2](symbols-0463.md#sym-462428)

<a id="sym-462659"></a>

## FPixelCaptureCapturerRHIToI420CPU::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 30 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerRHIToI420CPU::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462419)

<a id="sym-462660"></a>

## FPixelCaptureCapturerRHIToI420CPU::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 31 · prototype

```
UE_API void FPixelCaptureCapturerRHIToI420CPU::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0463.md#sym-462421) · [вариант 2](symbols-0463.md#sym-462429)

<a id="sym-462661"></a>

## FPixelCaptureCapturerRHIToI420CPU::FPixelCaptureCapturerRHIToI420CPU

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 36 · prototype

```
UE_API FPixelCaptureCapturerRHIToI420CPU::FPixelCaptureCapturerRHIToI420CPU(FPixelCaptureCapturerConfig & Config)
```

[Разбор связанной реализации](symbols-0463.md#sym-462417)

<a id="sym-462662"></a>

## FPixelCaptureCapturerRHIToI420CPU::OnRHIStageComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 40 · prototype

```
UE_API void FPixelCaptureCapturerRHIToI420CPU::OnRHIStageComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462427)

<a id="sym-462663"></a>

## FPixelCaptureCapturerRHIToI420CPU::CheckComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420CPU.h, строка 41 · prototype

```
UE_API void FPixelCaptureCapturerRHIToI420CPU::CheckComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462424)

<a id="sym-462664"></a>

## FPixelCaptureCapturerRHIToI420Compute::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 19 · prototype

```
UE_API TSharedPtr<FPixelCaptureCapturerRHIToI420Compute> FPixelCaptureCapturerRHIToI420Compute::Create(FPixelCaptureCapturerConfig Config={})
```

[Разбор связанной реализации](symbols-0463.md#sym-462431)

<a id="sym-462665"></a>

## FPixelCaptureCapturerRHIToI420Compute::Create

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 22 · function

```
TSharedPtr<FPixelCaptureCapturerRHIToI420Compute> FPixelCaptureCapturerRHIToI420Compute::Create(float InScale)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-462666"></a>

## FPixelCaptureCapturerRHIToI420Compute::~FPixelCaptureCapturerRHIToI420Compute

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 24 · prototype

```
UE_API FPixelCaptureCapturerRHIToI420Compute::~FPixelCaptureCapturerRHIToI420Compute()
```

[Разбор связанной реализации](symbols-0463.md#sym-462433)

<a id="sym-462667"></a>

## FPixelCaptureCapturerRHIToI420Compute::GetCapturerName

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 27 · function

```
FString FPixelCaptureCapturerRHIToI420Compute::GetCapturerName() const
```

AST · строки 27–27

```
27 Возвращает "RHIToI420Compute"
```

<a id="sym-462668"></a>

## FPixelCaptureCapturerRHIToI420Compute::Initialize

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 28 · prototype

```
UE_API void FPixelCaptureCapturerRHIToI420Compute::Initialize(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462434)

<a id="sym-462669"></a>

## FPixelCaptureCapturerRHIToI420Compute::CreateOutputBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 29 · prototype

```
UE_API IPixelCaptureOutputFrame * FPixelCaptureCapturerRHIToI420Compute::CreateOutputBuffer(int32 InputWidth,int32 InputHeight)
```

[Разбор связанной реализации](symbols-0463.md#sym-462435)

<a id="sym-462670"></a>

## FPixelCaptureCapturerRHIToI420Compute::BeginProcess

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 30 · prototype

```
UE_API void FPixelCaptureCapturerRHIToI420Compute::BeginProcess(const IPixelCaptureInputFrame & InputFrame,TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462436)

<a id="sym-462671"></a>

## FPixelCaptureCapturerRHIToI420Compute::FPixelCaptureCapturerRHIToI420Compute

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 61 · prototype

```
UE_API FPixelCaptureCapturerRHIToI420Compute::FPixelCaptureCapturerRHIToI420Compute(FPixelCaptureCapturerConfig & Config)
```

[Разбор связанной реализации](symbols-0463.md#sym-462432)

<a id="sym-462672"></a>

## FPixelCaptureCapturerRHIToI420Compute::OnRHIStageComplete

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 62 · prototype

```
UE_API void FPixelCaptureCapturerRHIToI420Compute::OnRHIStageComplete(TSharedPtr<IPixelCaptureOutputFrame> OutputBuffer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462439)

<a id="sym-462673"></a>

## FPixelCaptureCapturerRHIToI420Compute::CleanUp

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureCapturerRHIToI420Compute.h, строка 63 · prototype

```
UE_API void FPixelCaptureCapturerRHIToI420Compute::CleanUp()
```

[Разбор связанной реализации](symbols-0463.md#sym-462440)

<a id="sym-462674"></a>

## FPixelCaptureFrameMetadata::Copy

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureFrameMetadata.h, строка 80 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPixelCaptureFrameMetadata FPixelCaptureFrameMetadata::Copy() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 80–83

```
82 Возвращает *this
```

<a id="sym-462675"></a>

## FPixelCaptureFrameMetadata::FPixelCaptureFrameMetadata

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureFrameMetadata.h, строка 85 · prototype

```
FPixelCaptureFrameMetadata::FPixelCaptureFrameMetadata()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462676"></a>

## FPixelCaptureFrameMetadata::FPixelCaptureFrameMetadata

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureFrameMetadata.h, строка 86 · prototype

```
FPixelCaptureFrameMetadata::FPixelCaptureFrameMetadata(FPixelCaptureFrameMetadata &&)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462677"></a>

## FPixelCaptureFrameMetadata::FPixelCaptureFrameMetadata

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureFrameMetadata.h, строка 87 · prototype

```
FPixelCaptureFrameMetadata::FPixelCaptureFrameMetadata(const FPixelCaptureFrameMetadata &)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462678"></a>

## FPixelCaptureFrameMetadata::operator =

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureFrameMetadata.h, строка 88 · prototype

```
FPixelCaptureFrameMetadata & FPixelCaptureFrameMetadata::operator =(FPixelCaptureFrameMetadata &&)
```

Явное объявление · строки 88–88

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-462679"></a>

## FPixelCaptureFrameMetadata::operator =

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureFrameMetadata.h, строка 89 · prototype

```
FPixelCaptureFrameMetadata & FPixelCaptureFrameMetadata::operator =(const FPixelCaptureFrameMetadata &)
```

Явное объявление · строки 89–89

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-462680"></a>

## FPixelCaptureInputFrameI420::FPixelCaptureInputFrameI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameI420.h, строка 16 · prototype

```
UE_API FPixelCaptureInputFrameI420::FPixelCaptureInputFrameI420(TSharedPtr<FPixelCaptureBufferI420> Buffer,TSharedPtr<FPixelCaptureUserData> UserData=nullptr)
```

[Разбор связанной реализации](symbols-0463.md#sym-462441)

<a id="sym-462681"></a>

## FPixelCaptureInputFrameI420::~FPixelCaptureInputFrameI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameI420.h, строка 17 · prototype

```
FPixelCaptureInputFrameI420::~FPixelCaptureInputFrameI420()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462682"></a>

## FPixelCaptureInputFrameI420::GetType

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameI420.h, строка 19 · prototype

```
UE_API int32 FPixelCaptureInputFrameI420::GetType() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462442)

<a id="sym-462683"></a>

## FPixelCaptureInputFrameI420::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameI420.h, строка 20 · prototype

```
UE_API int32 FPixelCaptureInputFrameI420::GetWidth() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462443)

<a id="sym-462684"></a>

## FPixelCaptureInputFrameI420::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameI420.h, строка 21 · prototype

```
UE_API int32 FPixelCaptureInputFrameI420::GetHeight() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462444)

<a id="sym-462685"></a>

## FPixelCaptureInputFrameI420::GetBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameI420.h, строка 23 · prototype

```
UE_API TSharedPtr<FPixelCaptureBufferI420> FPixelCaptureInputFrameI420::GetBuffer() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462445)

<a id="sym-462686"></a>

## FPixelCaptureInputFrameNV12::FPixelCaptureInputFrameNV12

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameNV12.h, строка 16 · prototype

```
UE_API FPixelCaptureInputFrameNV12::FPixelCaptureInputFrameNV12(TSharedPtr<FPixelCaptureBufferNV12> Buffer,TSharedPtr<FPixelCaptureUserData> UserData=nullptr)
```

[Разбор связанной реализации](symbols-0463.md#sym-462446)

<a id="sym-462687"></a>

## FPixelCaptureInputFrameNV12::~FPixelCaptureInputFrameNV12

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameNV12.h, строка 17 · prototype

```
FPixelCaptureInputFrameNV12::~FPixelCaptureInputFrameNV12()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462688"></a>

## FPixelCaptureInputFrameNV12::GetType

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameNV12.h, строка 19 · prototype

```
UE_API int32 FPixelCaptureInputFrameNV12::GetType() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462447)

<a id="sym-462689"></a>

## FPixelCaptureInputFrameNV12::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameNV12.h, строка 20 · prototype

```
UE_API int32 FPixelCaptureInputFrameNV12::GetWidth() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462448)

<a id="sym-462690"></a>

## FPixelCaptureInputFrameNV12::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameNV12.h, строка 21 · prototype

```
UE_API int32 FPixelCaptureInputFrameNV12::GetHeight() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462449)

<a id="sym-462691"></a>

## FPixelCaptureInputFrameNV12::GetBuffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameNV12.h, строка 23 · prototype

```
UE_API TSharedPtr<FPixelCaptureBufferNV12> FPixelCaptureInputFrameNV12::GetBuffer() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462450)

<a id="sym-462692"></a>

## FPixelCaptureInputFrameRHI::FPixelCaptureInputFrameRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameRHI.h, строка 16 · prototype

```
UE_API FPixelCaptureInputFrameRHI::FPixelCaptureInputFrameRHI(FTextureRHIRef InFrameTexture,TSharedPtr<FPixelCaptureUserData> UserData=nullptr)
```

[Разбор связанной реализации](symbols-0463.md#sym-462451)

<a id="sym-462693"></a>

## FPixelCaptureInputFrameRHI::~FPixelCaptureInputFrameRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameRHI.h, строка 17 · prototype

```
FPixelCaptureInputFrameRHI::~FPixelCaptureInputFrameRHI()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462694"></a>

## FPixelCaptureInputFrameRHI::GetType

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameRHI.h, строка 19 · prototype

```
UE_API int32 FPixelCaptureInputFrameRHI::GetType() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462452)

<a id="sym-462695"></a>

## FPixelCaptureInputFrameRHI::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameRHI.h, строка 20 · prototype

```
UE_API int32 FPixelCaptureInputFrameRHI::GetWidth() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462453)

<a id="sym-462696"></a>

## FPixelCaptureInputFrameRHI::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureInputFrameRHI.h, строка 21 · prototype

```
UE_API int32 FPixelCaptureInputFrameRHI::GetHeight() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462454)

<a id="sym-462697"></a>

## FPixelCaptureOutputFrameI420::FPixelCaptureOutputFrameI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameI420.h, строка 14 · function

```
FPixelCaptureOutputFrameI420::FPixelCaptureOutputFrameI420(TSharedPtr<FPixelCaptureBufferI420> InI420Buffer)
```

AST · строки 14–17

```
15 Инициализирует — : I420Buffer(InI420Buffer)
16 Пустое тело функции.
```

<a id="sym-462698"></a>

## FPixelCaptureOutputFrameI420::~FPixelCaptureOutputFrameI420

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameI420.h, строка 18 · prototype

```
FPixelCaptureOutputFrameI420::~FPixelCaptureOutputFrameI420()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462699"></a>

## FPixelCaptureOutputFrameI420::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameI420.h, строка 20 · function

```
int32 FPixelCaptureOutputFrameI420::GetWidth() const
```

Возвращает результат I420Buffer->GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает I420Buffer->GetWidth()
```

<a id="sym-462700"></a>

## FPixelCaptureOutputFrameI420::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameI420.h, строка 21 · function

```
int32 FPixelCaptureOutputFrameI420::GetHeight() const
```

Возвращает результат I420Buffer->GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает I420Buffer->GetHeight()
```

<a id="sym-462701"></a>

## FPixelCaptureOutputFrameI420::GetI420Buffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameI420.h, строка 23 · function

```
TSharedPtr<FPixelCaptureBufferI420> FPixelCaptureOutputFrameI420::GetI420Buffer() const
```

AST · строки 23–23

```
23 Возвращает I420Buffer
```

<a id="sym-462702"></a>

## FPixelCaptureOutputFrameI420::SetI420Buffer

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameI420.h, строка 24 · function

```
void FPixelCaptureOutputFrameI420::SetI420Buffer(TSharedPtr<FPixelCaptureBufferI420> InI420Buffer)
```

Выполняет присваивание I420Buffer из InI420Buffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в I420Buffer значение InI420Buffer
```

<a id="sym-462703"></a>

## FPixelCaptureOutputFrameRHI::FPixelCaptureOutputFrameRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameRHI.h, строка 27 · function

```
FPixelCaptureOutputFrameRHI::FPixelCaptureOutputFrameRHI(FTextureRHIRef InFrameTexture)
```

AST · строки 27–30

```
28 Инициализирует — : FrameTexture(InFrameTexture), bHasWrapperFormatData(false), WrapperData()
29 Пустое тело функции.
```

<a id="sym-462704"></a>

## FPixelCaptureOutputFrameRHI::FPixelCaptureOutputFrameRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameRHI.h, строка 32 · function

```
FPixelCaptureOutputFrameRHI::FPixelCaptureOutputFrameRHI(FTextureRHIRef InFrameTexture,WrapperFormatData InWrapperData)
```

AST · строки 32–35

```
33 Инициализирует — : FrameTexture(InFrameTexture), bHasWrapperFormatData(true), WrapperData(InWrapperData)
34 Пустое тело функции.
```

<a id="sym-462705"></a>

## FPixelCaptureOutputFrameRHI::~FPixelCaptureOutputFrameRHI

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameRHI.h, строка 37 · prototype

```
FPixelCaptureOutputFrameRHI::~FPixelCaptureOutputFrameRHI()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462706"></a>

## FPixelCaptureOutputFrameRHI::GetWidth

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameRHI.h, строка 39 · function

```
int32 FPixelCaptureOutputFrameRHI::GetWidth() const
```

AST · строки 39–42

```
41 Возвращает bHasWrapperFormatData ? WrapperData.Width : FrameTexture->GetDesc().Extent.X
```

<a id="sym-462707"></a>

## FPixelCaptureOutputFrameRHI::GetHeight

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameRHI.h, строка 43 · function

```
int32 FPixelCaptureOutputFrameRHI::GetHeight() const
```

AST · строки 43–46

```
45 Возвращает bHasWrapperFormatData ? WrapperData.Height : FrameTexture->GetDesc().Extent.Y
```

<a id="sym-462708"></a>

## FPixelCaptureOutputFrameRHI::GetWrapperFormatData

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameRHI.h, строка 48 · function

```
bool FPixelCaptureOutputFrameRHI::GetWrapperFormatData(WrapperFormatData & OutData) const
```

AST · строки 48–56

```
49 Если (bHasWrapperFormatData)
51   Записывает в OutData значение WrapperData
52   Возвращает true
55 Возвращает false
```

<a id="sym-462709"></a>

## FPixelCaptureOutputFrameRHI::GetFrameTexture

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameRHI.h, строка 58 · function

```
FTextureRHIRef FPixelCaptureOutputFrameRHI::GetFrameTexture() const
```

AST · строки 58–58

```
58 Возвращает FrameTexture
```

<a id="sym-462710"></a>

## FPixelCaptureOutputFrameRHI::SetFrameTexture

Plugins/Media/PixelCapture/Source/PixelCapture/Public/PixelCaptureOutputFrameRHI.h, строка 60 · function

```
void FPixelCaptureOutputFrameRHI::SetFrameTexture(FTextureRHIRef InFrameTexture)
```

Выполняет присваивание FrameTexture из InFrameTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в FrameTexture значение InFrameTexture
```

<a id="sym-462711"></a>

## FPixelCaptureShadersModule::~FPixelCaptureShadersModule

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Private/PixelCaptureShadersModule.cpp, строка 13 · prototype

```
FPixelCaptureShadersModule::~FPixelCaptureShadersModule()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462712"></a>

## FPixelCaptureShadersModule::StartupModule

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Private/PixelCaptureShadersModule.cpp, строка 15 · prototype

```
void FPixelCaptureShadersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0463.md#sym-462713)

<a id="sym-462713"></a>

## FPixelCaptureShadersModule::StartupModule

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Private/PixelCaptureShadersModule.cpp, строка 18 · function

```
void FPixelCaptureShadersModule::StartupModule()
```

AST · строки 18–22

```
20 Объявляет — FString ShaderDirectory = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("PixelCapture"))->GetBaseDir(), TEXT("Shaders"));
21 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/PixelCapture"), ShaderDirectory)
```

<a id="sym-462714"></a>

## FExtractI420CS::DECLARE_GLOBAL_SHADER

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Private/RGBToYUVShader.cpp, строка 14 · prototype

```
FExtractI420CS::DECLARE_GLOBAL_SHADER(FExtractI420CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-462715"></a>

## FExtractI420CS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Private/RGBToYUVShader.cpp, строка 15 · prototype

```
FExtractI420CS::SHADER_USE_PARAMETER_STRUCT(FExtractI420CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-462716"></a>

## FExtractI420CS::SHADER_PARAMETER_TEXTURE

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Private/RGBToYUVShader.cpp, строка 18 · function

```
FParameters, FExtractI420CS::SHADER_PARAMETER_TEXTURE(Texture2D,SourceTexture)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–30

```
29 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-462717"></a>

## FExtractI420CS::ModifyCompilationEnvironment

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Private/RGBToYUVShader.cpp, строка 32 · function

```
void FExtractI420CS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 32–39

```
34 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
36 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_X"), NUM_THREADS_PER_GROUP_DIMENSION)
37 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Y"), NUM_THREADS_PER_GROUP_DIMENSION)
38 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Z"), 1)
```

<a id="sym-462718"></a>

## FRGBToYUVShader::Dispatch

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Private/RGBToYUVShader.cpp, строка 44 · function

```
void FRGBToYUVShader::Dispatch(FRHICommandListImmediate & RHICmdList,const FRGBToYUVShaderParameters & InParameters)
```

AST · строки 44–58

```
46 Объявляет — FExtractI420CS::FParameters PassParametersY;
47 Записывает в PassParametersY.SourceTexture значение InParameters.SourceTexture
48 Записывает в PassParametersY.SourceSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
49 Записывает в PassParametersY.SourceDimensions значение { (float)InParameters.DestPlaneYDimensions.X, (float)InParameters.DestPlaneYDimensions.Y }
50 Записывает в PassParametersY.OutputY значение InParameters.DestPlaneY
51 Записывает в PassParametersY.OutputU значение InParameters.DestPlaneU
52 Записывает в PassParametersY.OutputV значение InParameters.DestPlaneV
54 Объявляет — TShaderMapRef<FExtractI420CS> ComputeShaderY(GetGlobalShaderMap(GMaxRHIFeatureLevel));
55 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShaderY, PassParametersY, FIntVector(FMath::DivideAndRoundUp(InParameters.DestPlaneYDimensions.X, NUM_THREADS_PER_GROUP_DIMENSION), FMath::DivideAndRoundUp(InParameters.DestPlaneYDimensions.Y, NUM_THREADS_PER_GROUP_DIMENSION), 1))
```

<a id="sym-462719"></a>

## FRGBToYUVShader::Dispatch

Plugins/Media/PixelCapture/Source/PixelCaptureShaders/Public/RGBToYUVShader.h, строка 27 · prototype

```
UE_API void FRGBToYUVShader::Dispatch(FRHICommandListImmediate & RHICmdList,const FRGBToYUVShaderParameters & InParameters)
```

[Разбор связанной реализации](symbols-0463.md#sym-462718)

<a id="sym-462720"></a>

## UE::PixelStreaming::IsEncoderSupported

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingCoderUtils.h, строка 31 · function

```
bool UE::PixelStreaming::IsEncoderSupported()
```

AST · строки 31–54

```
33 Объявляет — TSharedRef<FAVInstance> const Instance = MakeShared<FAVInstance>();
34 Ветка препроцессора — #if PLATFORM_WINDOWS
35   Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden;
36   Выбор ветви — switch (RHIType)
38     Ветка ERHIInterfaceType::D3D11
39       Возвращает FVideoEncoder::IsSupported<FVideoResourceD3D11, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
40     Ветка ERHIInterfaceType::D3D12
41       Возвращает FVideoEncoder::IsSupported<FVideoResourceD3D12, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
42     Ветка ERHIInterfaceType::Vulkan
43       Возвращает FVideoEncoder::IsSupported<FVideoResourceVulkan, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
44     Ветка default
45       Возвращает false
47   Ветка препроцессора — #elif PLATFORM_LINUX
48     Возвращает FVideoEncoder::IsSupported<FVideoResourceVulkan, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
49     Ветка препроцессора — #elif PLATFORM_APPLE
50       Возвращает FVideoEncoder::IsSupported<FVideoResourceMetal, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
51       Ветка препроцессора — #else
52         Возвращает false
```

<a id="sym-462721"></a>

## UE::PixelStreaming::IsDecoderSupported

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingCoderUtils.h, строка 68 · function

```
bool UE::PixelStreaming::IsDecoderSupported()
```

AST · строки 68–91

```
70 Объявляет — TSharedRef<FAVInstance> const Instance = MakeShared<FAVInstance>();
71 Ветка препроцессора — #if PLATFORM_WINDOWS
72   Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden;
73   Выбор ветви — switch (RHIType)
75     Ветка ERHIInterfaceType::D3D11
76       Возвращает FVideoDecoder::IsSupported<FVideoResourceD3D11, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
77     Ветка ERHIInterfaceType::D3D12
78       Возвращает FVideoDecoder::IsSupported<FVideoResourceD3D12, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
79     Ветка ERHIInterfaceType::Vulkan
80       Возвращает FVideoDecoder::IsSupported<FVideoResourceVulkan, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
81     Ветка default
82       Возвращает false
84   Ветка препроцессора — #elif PLATFORM_LINUX
85     Возвращает FVideoDecoder::IsSupported<FVideoResourceVulkan, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
86     Ветка препроцессора — #elif PLATFORM_APPLE
87       Возвращает FVideoDecoder::IsSupported<FVideoResourceMetal, TCodec>(FAVDevice::GetHardwareDevice(), Instance)
88       Ветка препроцессора — #else
89         Возвращает false
```

<a id="sym-462722"></a>

## UPixelStreamingMediaIOCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 22 · prototype

```
void UPixelStreamingMediaIOCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463273)

Комментарий исходника

```
GPU copy methods
```

<a id="sym-462723"></a>

## UPixelStreamingMediaIOCapture::OnRHIResourceCaptured_AnyThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 28 · prototype

```
void UPixelStreamingMediaIOCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463274)

<a id="sym-462724"></a>

## UPixelStreamingMediaIOCapture::OnFrameCaptured_RenderingThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 36 · prototype

```
void UPixelStreamingMediaIOCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

[Разбор связанной реализации](symbols-0464.md#sym-463275)

Комментарий исходника

```
CPU readback methods
```

<a id="sym-462725"></a>

## UPixelStreamingMediaIOCapture::OnCustomCapture_RenderingThread

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 47 · prototype

```
void UPixelStreamingMediaIOCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

[Разбор связанной реализации](symbols-0464.md#sym-463276)

Комментарий исходника

```
Custom conversion operation for Mac
```

<a id="sym-462726"></a>

## UPixelStreamingMediaIOCapture::InitializeCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 57 · prototype

```
bool UPixelStreamingMediaIOCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0464.md#sym-463278)

<a id="sym-462727"></a>

## UPixelStreamingMediaIOCapture::PostInitializeCaptureViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 58 · prototype

```
bool UPixelStreamingMediaIOCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0464.md#sym-463283)

<a id="sym-462728"></a>

## UPixelStreamingMediaIOCapture::ShouldCaptureRHIResource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 59 · function

```
bool UPixelStreamingMediaIOCapture::ShouldCaptureRHIResource() const
```

AST · строки 59–59

```
59 Возвращает bDoGPUCopy
```

<a id="sym-462729"></a>

## UPixelStreamingMediaIOCapture::StopCaptureImpl

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 60 · prototype

```
void UPixelStreamingMediaIOCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0464.md#sym-463279)

<a id="sym-462730"></a>

## UPixelStreamingMediaIOCapture::SupportsAnyThreadCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 61 · prototype

```
bool UPixelStreamingMediaIOCapture::SupportsAnyThreadCapture() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463280)

<a id="sym-462731"></a>

## UPixelStreamingMediaIOCapture::GetOutputTextureFlags

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 63 · prototype

```
ETextureCreateFlags UPixelStreamingMediaIOCapture::GetOutputTextureFlags() const
```

[Разбор связанной реализации](symbols-0464.md#sym-463281)

Комментарий исходника

```
We override the texture flags because on Mac we want the texture to have the CPU_Readback flag
```

<a id="sym-462732"></a>

## UPixelStreamingMediaIOCapture::WaitForGPU

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 64 · prototype

```
void UPixelStreamingMediaIOCapture::WaitForGPU(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463282)

<a id="sym-462733"></a>

## UPixelStreamingMediaIOCapture::GetViewport

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 67 · function

```
TSharedPtr<FSceneViewport> UPixelStreamingMediaIOCapture::GetViewport() const
```

Возвращает результат SceneViewport.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает SceneViewport.Pin()
```

<a id="sym-462734"></a>

## UPixelStreamingMediaIOCapture::ViewportResized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 68 · prototype

```
void UPixelStreamingMediaIOCapture::ViewportResized(FViewport * Viewport,uint32 ResizeCode)
```

[Разбор связанной реализации](symbols-0464.md#sym-463284)

<a id="sym-462735"></a>

## UPixelStreamingMediaIOCapture::WasViewportResized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 69 · function

```
bool UPixelStreamingMediaIOCapture::WasViewportResized() const
```

AST · строки 69–69

```
69 Возвращает bViewportResized
```

<a id="sym-462736"></a>

## UPixelStreamingMediaIOCapture::SetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 70 · function

```
void UPixelStreamingMediaIOCapture::SetVideoInput(TSharedPtr<FPixelStreamingVideoInput> InVideoInput)
```

Выполняет присваивание VideoInput из InVideoInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в VideoInput значение InVideoInput
```

<a id="sym-462737"></a>

## UPixelStreamingMediaIOCapture::GetVideoInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 71 · function

```
TWeakPtr<FPixelStreamingVideoInput> UPixelStreamingMediaIOCapture::GetVideoInput()
```

AST · строки 71–71

```
71 Возвращает VideoInput
```

<a id="sym-462738"></a>

## UPixelStreamingMediaIOCapture::DECLARE_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 73 · prototype

```
UPixelStreamingMediaIOCapture::DECLARE_MULTICAST_DELEGATE(FOnCaptureViewportInitialized)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCaptureViewportInitialized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-462739"></a>

## UPixelStreamingMediaIOCapture::HandleCapturedFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 77 · prototype

```
void UPixelStreamingMediaIOCapture::HandleCapturedFrame(FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463285)

<a id="sym-462740"></a>

## UPixelStreamingMediaIOCapture::UpdateCaptureResolution

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingMediaIOCapture.h, строка 78 · prototype

```
void UPixelStreamingMediaIOCapture::UpdateCaptureResolution(int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0464.md#sym-463286)

<a id="sym-462741"></a>

## UPixelStreamingMediaIOOutput::GetRequestedSize

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 18 · function

```
FIntPoint UPixelStreamingMediaIOOutput::GetRequestedSize() const
```

AST · строки 18–18

```
18 Возвращает UMediaOutput::RequestCaptureSourceSize
```

<a id="sym-462742"></a>

## UPixelStreamingMediaIOOutput::GetRequestedPixelFormat

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 19 · function

```
EPixelFormat UPixelStreamingMediaIOOutput::GetRequestedPixelFormat() const
```

AST · строки 19–19

```
19 Возвращает EPixelFormat::PF_B8G8R8A8
```

<a id="sym-462743"></a>

## UPixelStreamingMediaIOOutput::GetConversionOperation

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 20 · function

```
EMediaCaptureConversionOperation UPixelStreamingMediaIOOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 20–20

```
20 Возвращает EMediaCaptureConversionOperation::CUSTOM
```

<a id="sym-462744"></a>

## FPixelStreamingVideoInputMediaCapture::CreateActiveViewportCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 38 · prototype

```
TSharedPtr<FPixelStreamingVideoInputMediaCapture> FPixelStreamingVideoInputMediaCapture::CreateActiveViewportCapture()
```

[Разбор связанной реализации](symbols-0464.md#sym-463517)

Комментарий исходника

```
@brief Creates a MediaIO capture of the active viewport and starts capturing as soon as possible.
@return A video input backed by the created MediaIO capture that sends frames from the active viewport.
```

<a id="sym-462745"></a>

## FPixelStreamingVideoInputMediaCapture::Create

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 47 · prototype

```
TSharedPtr<FPixelStreamingVideoInputMediaCapture> FPixelStreamingVideoInputMediaCapture::Create(TObjectPtr<UPixelStreamingMediaIOCapture> MediaCapture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463518)

Комментарий исходника

```
@brief Creates a video input where the user can specify their own MediaIO output and capture.
This method does not does not configure or start capturing, this is left to the user.
Use this constructor if you know how to configure the MediaIOCapture yourself or don't want to capture the active viewport.
@param MediaCapture The custom MediaIOCapture that will pass its captured frames as video input.
@return A video input backed by the passed in MediaIO capture.
```

<a id="sym-462746"></a>

## FPixelStreamingVideoInputMediaCapture::FPixelStreamingVideoInputMediaCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 49 · prototype

```
FPixelStreamingVideoInputMediaCapture::FPixelStreamingVideoInputMediaCapture()
```

[Разбор связанной реализации](symbols-0464.md#sym-463520)

<a id="sym-462747"></a>

## FPixelStreamingVideoInputMediaCapture::FPixelStreamingVideoInputMediaCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 50 · prototype

```
FPixelStreamingVideoInputMediaCapture::FPixelStreamingVideoInputMediaCapture(TObjectPtr<UPixelStreamingMediaIOCapture> MediaCapture)
```

[Разбор связанной реализации](symbols-0464.md#sym-463519)

<a id="sym-462748"></a>

## FPixelStreamingVideoInputMediaCapture::~FPixelStreamingVideoInputMediaCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 51 · prototype

```
FPixelStreamingVideoInputMediaCapture::~FPixelStreamingVideoInputMediaCapture()
```

[Разбор связанной реализации](symbols-0464.md#sym-463521)

<a id="sym-462749"></a>

## FPixelStreamingVideoInputMediaCapture::ToString

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 53 · prototype

```
FString FPixelStreamingVideoInputMediaCapture::ToString()
```

[Разбор связанной реализации](symbols-0464.md#sym-463524)

<a id="sym-462750"></a>

## FPixelStreamingVideoInputMediaCapture::CreateCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 57 · prototype

```
TSharedPtr<FPixelCaptureCapturer> FPixelStreamingVideoInputMediaCapture::CreateCapturer(int32 FinalFormat,FIntPoint Resolution)
```

[Разбор связанной реализации](symbols-0464.md#sym-463525)

<a id="sym-462751"></a>

## FPixelStreamingVideoInputMediaCapture::StartActiveViewportCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 58 · prototype

```
void FPixelStreamingVideoInputMediaCapture::StartActiveViewportCapture()
```

[Разбор связанной реализации](symbols-0464.md#sym-463522)

<a id="sym-462752"></a>

## FPixelStreamingVideoInputMediaCapture::LateStartActiveViewportCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 59 · prototype

```
void FPixelStreamingVideoInputMediaCapture::LateStartActiveViewportCapture()
```

[Разбор связанной реализации](symbols-0464.md#sym-463523)

<a id="sym-462753"></a>

## FPixelStreamingVideoInputMediaCapture::CreateDefaultActiveViewportMediaCapture

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 62 · prototype

```
void FPixelStreamingVideoInputMediaCapture::CreateDefaultActiveViewportMediaCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-462754"></a>

## FPixelStreamingVideoInputMediaCapture::OnCaptureActiveViewportStateChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Internal/PixelStreamingVideoInputMediaCapture.h, строка 63 · prototype

```
void FPixelStreamingVideoInputMediaCapture::OnCaptureActiveViewportStateChanged()
```

[Разбор связанной реализации](symbols-0464.md#sym-463526)

<a id="sym-462755"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::FAdaptedVideoTrackSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 7 · prototype

```
UE::PixelStreaming::FAdaptedVideoTrackSource::FAdaptedVideoTrackSource()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462756"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::FAdaptedVideoTrackSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 9 · function

```
UE::PixelStreaming::FAdaptedVideoTrackSource::FAdaptedVideoTrackSource(int required_alignment)
```

AST · строки 9–10

```
10 Инициализирует — : video_adapter_(required_alignment)
10 Пустое тело функции.
```

<a id="sym-462757"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::~FAdaptedVideoTrackSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 12 · prototype

```
UE::PixelStreaming::FAdaptedVideoTrackSource::~FAdaptedVideoTrackSource()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462758"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::GetStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 14 · function

```
bool UE::PixelStreaming::FAdaptedVideoTrackSource::GetStats(Stats * stats)
```

AST · строки 14–25

```
16 Объявляет — webrtc::MutexLock lock(&stats_mutex_);
18 Если (!stats_)
20   Возвращает false
23 Записывает в *stats значение *stats_
24 Возвращает true
```

<a id="sym-462759"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::OnFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 27 · function

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::OnFrame(const webrtc::VideoFrame & frame)
```

AST · строки 27–53

```
29 Объявляет — rtc::scoped_refptr<webrtc::VideoFrameBuffer> buffer( frame.video_frame_buffer());
40 Если (apply_rotation() && frame.rotation() != webrtc::kVideoRotation_0 && buffer->type() == webrtc::VideoFrameBuffer::Type::kI420)
43   Объявляет — webrtc::VideoFrame rotated_frame(frame);
44   Вызывает rotated_frame.set_video_frame_buffer( webrtc::I420Buffer::Rotate(*buffer->GetI420(), frame.rotation()))
46   Вызывает rotated_frame.set_rotation(webrtc::kVideoRotation_0)
47   Вызывает broadcaster_.OnFrame(rotated_frame)
49 Иначе
51   Вызывает broadcaster_.OnFrame(frame)
```

<a id="sym-462760"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::AddOrUpdateSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 55 · function

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::AddOrUpdateSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

AST · строки 55–61

```
59 Вызывает broadcaster_.AddOrUpdateSink(sink, wants)
60 Вызывает OnSinkWantsChanged(broadcaster_.wants())
```

<a id="sym-462761"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::RemoveSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 63 · function

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::RemoveSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

AST · строки 63–68

```
66 Вызывает broadcaster_.RemoveSink(sink)
67 Вызывает OnSinkWantsChanged(broadcaster_.wants())
```

<a id="sym-462762"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::apply_rotation

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 70 · function

```
bool UE::PixelStreaming::FAdaptedVideoTrackSource::apply_rotation()
```

AST · строки 70–73

```
72 Возвращает broadcaster_.wants().rotation_applied
```

<a id="sym-462763"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::OnSinkWantsChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 75 · function

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::OnSinkWantsChanged(const rtc::VideoSinkWants & wants)
```

Передаёт управление video_adapter_.OnSinkWants с аргументами wants. Сам вызов записан как отдельная инструкция.

AST · строки 75–79

```
78 Вызывает video_adapter_.OnSinkWants(wants)
```

<a id="sym-462764"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::AdaptFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.cpp, строка 81 · function

```
bool UE::PixelStreaming::FAdaptedVideoTrackSource::AdaptFrame(int width,int height,int64_t time_us,int * out_width,int * out_height,int * crop_width,int * crop_height,int * crop_x,int * crop_y)
```

AST · строки 81–113

```
92 Объявляет — webrtc::MutexLock lock(&stats_mutex_);
93 Записывает в stats_ значение Stats{ width, height }
96 Если (!broadcaster_.frame_wanted())
98   Возвращает false
101 Если (!video_adapter_.AdaptFrameResolution( width, height, time_us * rtc::kNumNanosecsPerMicrosec, crop_width, crop_height, out_width, out_height))
105   Вызывает broadcaster_.OnDiscardedFrame()
107   Возвращает false
110 Записывает в *crop_x значение (width - *crop_width) / 2
111 Записывает в *crop_y значение (height - *crop_height) / 2
112 Возвращает true
```

<a id="sym-462765"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::FAdaptedVideoTrackSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 32 · prototype

```
UE::PixelStreaming::FAdaptedVideoTrackSource::FAdaptedVideoTrackSource()
```

[Разбор связанной реализации](symbols-0463.md#sym-462755)

<a id="sym-462766"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::AddOrUpdateSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 36 · prototype

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::AddOrUpdateSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

[Разбор связанной реализации](symbols-0463.md#sym-462760)

Комментарий исходника

```
Implements rtc::VideoSourceInterface.
```

<a id="sym-462767"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::RemoveSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 38 · prototype

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::RemoveSink(rtc::VideoSinkInterface<webrtc::VideoFrame> * sink)
```

[Разбор связанной реализации](symbols-0463.md#sym-462761)

<a id="sym-462768"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::AddRef

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 40 · function

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::AddRef() const
```

Передаёт управление RefCount.IncRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает RefCount.IncRef()
```

<a id="sym-462769"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::Release

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 41 · function

```
rtc::RefCountReleaseStatus UE::PixelStreaming::FAdaptedVideoTrackSource::Release() const
```

AST · строки 41–49

```
43 Объявляет — const rtc::RefCountReleaseStatus Status = RefCount.DecRef();
44 Если (Status == rtc::RefCountReleaseStatus::kDroppedLastRef)
46   Операция — delete this
48 Возвращает Status
```

<a id="sym-462770"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::FAdaptedVideoTrackSource

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 54 · prototype

```
UE::PixelStreaming::FAdaptedVideoTrackSource::FAdaptedVideoTrackSource(int required_alignment)
```

[Разбор связанной реализации](symbols-0463.md#sym-462756)

Комментарий исходника

```
Allows derived classes to initialize |video_adapter_| with a custom
alignment.
```

<a id="sym-462771"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::OnFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 58 · prototype

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::OnFrame(const webrtc::VideoFrame & frame)
```

[Разбор связанной реализации](symbols-0463.md#sym-462759)

Комментарий исходника

```
Checks the apply_rotation() flag. If the frame needs rotation, and it is a
plain memory frame, it is rotated. Subclasses producing native frames must
handle apply_rotation() themselves.
```

<a id="sym-462772"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::AdaptFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 63 · prototype

```
bool UE::PixelStreaming::FAdaptedVideoTrackSource::AdaptFrame(int width,int height,int64_t time_us,int * out_width,int * out_height,int * crop_width,int * crop_height,int * crop_x,int * crop_y)
```

[Разбор связанной реализации](symbols-0463.md#sym-462764)

Комментарий исходника

```
Reports the appropriate frame size after adaptation. Returns true
if a frame is wanted. Returns false if there are no interested
sinks, or if the VideoAdapter decides to drop the frame.
```

<a id="sym-462773"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::apply_rotation

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 78 · prototype

```
bool UE::PixelStreaming::FAdaptedVideoTrackSource::apply_rotation()
```

[Разбор связанной реализации](symbols-0463.md#sym-462762)

Комментарий исходника

```
Returns the current value of the apply_rotation flag, derived
from the VideoSinkWants of registered sinks. The value is derived
from sinks' wants, in AddOrUpdateSink and RemoveSink. Beware that
when using this method from a different thread, the value may
become stale before it is used.
```

<a id="sym-462774"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::video_adapter

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 80 · function

```
cricket::VideoAdapter * UE::PixelStreaming::FAdaptedVideoTrackSource::video_adapter()
```

Применяет унарный оператор & к video_adapter_ и возвращает результат.

AST · строки 80–80

```
80 Возвращает &video_adapter_
```

<a id="sym-462775"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::GetStats

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 86 · prototype

```
bool UE::PixelStreaming::FAdaptedVideoTrackSource::GetStats(Stats * stats)
```

[Разбор связанной реализации](symbols-0463.md#sym-462758)

Комментарий исходника

```
Part of VideoTrackSourceInterface.
```

<a id="sym-462776"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::OnSinkWantsChanged

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 88 · prototype

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::OnSinkWantsChanged(const rtc::VideoSinkWants & wants)
```

[Разбор связанной реализации](symbols-0463.md#sym-462763)

<a id="sym-462777"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::SupportsEncodedOutput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 91 · function

```
bool UE::PixelStreaming::FAdaptedVideoTrackSource::SupportsEncodedOutput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-462778"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::GenerateKeyFrame

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 92 · function

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::GenerateKeyFrame()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-462779"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::AddEncodedSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 93 · function

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::AddEncodedSink(rtc::VideoSinkInterface<webrtc::RecordableEncodedFrame> * sink)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-462780"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::RemoveEncodedSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 94 · function

```
void UE::PixelStreaming::FAdaptedVideoTrackSource::RemoveEncodedSink(rtc::VideoSinkInterface<webrtc::RecordableEncodedFrame> * sink)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-462781"></a>

## UE::PixelStreaming::FAdaptedVideoTrackSource::RTC_GUARDED_BY

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AdaptedVideoTrackSource.h, строка 98 · prototype

```
absl::optional<Stats> stats_ UE::PixelStreaming::FAdaptedVideoTrackSource::RTC_GUARDED_BY(stats_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-462782"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingAudioCapturer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-462783"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingAudioCapturer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-462784"></a>

## UE::PixelStreaming::FAudioCapturerListener::FAudioCapturerListener

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 33 · function

```
UE::PixelStreaming::FAudioCapturerListener::FAudioCapturerListener(FAudioCapturer & InParent)
```

AST · строки 33–36

```
34 Инициализирует — : Parent(&InParent)
35 Пустое тело функции.
```

<a id="sym-462785"></a>

## UE::PixelStreaming::FAudioCapturerListener::OnNewSubmixBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 38 · function

```
void UE::PixelStreaming::FAudioCapturerListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 InNumChannels,const int32 InSampleRate,double AudioClock)
```

AST · строки 38–42

```
40 Вызывает check(Parent)
41 Вызывает Parent->OnNewSubmixBuffer(OwningSubmix, AudioData, NumSamples, InNumChannels, InSampleRate, AudioClock)
```

<a id="sym-462786"></a>

## UE::PixelStreaming::FAudioCapturer::FAudioCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 44 · function

```
UE::PixelStreaming::FAudioCapturer::FAudioCapturer()
```

AST · строки 44–47

```
45 Инициализирует — : Listener(MakeShared<FAudioCapturerListener>(*this))
46 Пустое тело функции.
```

<a id="sym-462787"></a>

## UE::PixelStreaming::FAudioCapturer::OnNewSubmixBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 49 · function

```
void UE::PixelStreaming::FAudioCapturer::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 InNumChannels,const int32 InSampleRate,double AudioClock)
```

AST · строки 49–107

```
51 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming FAudioCapturer::OnNewSubmixBuffer", PixelStreamingChannel)
52 Если (!(bInitialized && bRecordingInitialized))
54   Завершает вызов без значения
58 Если (InSampleRate != SampleRate)
61   Если (!bFormatChecked)
63     Записывает в bFormatChecked значение true
64     Вызывает UE_LOGF(LogPixelStreamingAudioCapturer, Error, "Audio samplerate needs to be 48000hz")
66   Завершает вызов без значения
69 Вызывает UE_LOGF(LogPixelStreamingAudioCapturer, VeryVerbose, "captured %d samples, %dc, %dHz", NumSamples, NumChannels, SampleRate)
71 Объявляет — Audio::TSampleBuffer<float> Buffer(AudioData, NumSamples, InNumChannels, SampleRate);
73 Если (Buffer.GetNumChannels() != NumChannels)
75   Вызывает Buffer.MixBufferToChannels(NumChannels)
79 Вызывает PCM16.Reset(Buffer.GetNumSamples())
80 Вызывает PCM16.AddZeroed(Buffer.GetNumSamples())
81 Объявляет — const float* Ptr = reinterpret_cast<const float*>(Buffer.GetData());
82 Перебор — for (int16& S : PCM16)
84   Объявляет — int32 N = *Ptr >= 0 ? *Ptr * int32(MAX_int16) : *Ptr * (int32(MAX_int16) + 1);
85   Записывает в S значение static_cast<int16>(FMath::Clamp(N, int32(MIN_int16), int32(MAX_int16)))
86   Операция — Ptr++
89 Вызывает RecordingBuffer.Append(reinterpret_cast<const uint8*>(PCM16.GetData()), PCM16.Num() * sizeof(PCM16[0]))
90 Объявляет — int BytesPer10Ms = (SampleRate * NumChannels * static_cast<int>(sizeof(uint16))) / 100;
93 Цикл с условием — while (RecordingBuffer.Num() >= BytesPer10Ms)
96   Объявляет — FScopeLock Lock(&DeviceBufferCS);
97   Если (DeviceBuffer)
99     Вызывает DeviceBuffer->SetRecordedBuffer(RecordingBuffer.GetData(), BytesPer10Ms / (sizeof(uint16) * NumChannels))
100     Вызывает DeviceBuffer->DeliverRecordedData()
101     Вызывает UE_LOGF(LogPixelStreamingAudioCapturer, VeryVerbose, "passed %d bytes", BytesPer10Ms)
105   Вызывает RecordingBuffer.RemoveAt(0, BytesPer10Ms, EAllowShrinking::No)
```

<a id="sym-462788"></a>

## UE::PixelStreaming::FAudioCapturer::ActiveAudioLayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 109 · function

```
int32 UE::PixelStreaming::FAudioCapturer::ActiveAudioLayer(AudioLayer * audioLayer) const
```

AST · строки 109–113

```
111 Записывает в *audioLayer значение AudioDeviceModule::kDummyAudio
112 Возвращает 0
```

<a id="sym-462789"></a>

## UE::PixelStreaming::FAudioCapturer::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 115 · function

```
int32 UE::PixelStreaming::FAudioCapturer::RegisterAudioCallback(webrtc::AudioTransport * audioCallback)
```

AST · строки 115–121

```
117 Объявляет — FScopeLock Lock(&DeviceBufferCS);
118 Вызывает DeviceBuffer->RegisterAudioCallback(audioCallback)
120 Возвращает 0
```

<a id="sym-462790"></a>

## UE::PixelStreaming::FAudioCapturer::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 123 · function

```
int32 UE::PixelStreaming::FAudioCapturer::Init()
```

AST · строки 123–146

```
125 Если (bInitialized)
127   Возвращает 0
131 Объявляет — FScopeLock Lock(&DeviceBufferCS);
133 Записывает в m_taskQueueFactory значение webrtc::CreateDefaultTaskQueueFactory()
134 Записывает в DeviceBuffer значение MakeUnique<webrtc::AudioDeviceBuffer>(m_taskQueueFactory.get())
137 Объявляет — FAudioDeviceHandle AudioDevice = GEngine ? GEngine->GetMainAudioDevice() : FAudioDeviceHandle();
138 Если (AudioDevice)
140   Вызывает AudioDevice->RegisterSubmixBufferListener(Listener->AsShared(), AudioDevice->GetMainSubmixObject())
143 Записывает в bInitialized значение true
144 Вызывает UE_LOGF(LogPixelStreamingAudioCapturer, Verbose, "Init")
145 Возвращает 0
```

<a id="sym-462791"></a>

## UE::PixelStreaming::FAudioCapturer::Terminate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 148 · function

```
int32 UE::PixelStreaming::FAudioCapturer::Terminate()
```

AST · строки 148–170

```
150 Если (!bInitialized)
152   Возвращает 0
156 Объявляет — FAudioDeviceHandle AudioDevice = GEngine ? GEngine->GetMainAudioDevice() : FAudioDeviceHandle();
157 Если (AudioDevice)
159   Вызывает AudioDevice->UnregisterSubmixBufferListener(Listener->AsShared(), AudioDevice->GetMainSubmixObject())
162 Записывает в bInitialized значение false
164 Объявляет — FScopeLock Lock(&DeviceBufferCS);
165 Вызывает DeviceBuffer.Reset()
168 Вызывает UE_LOGF(LogPixelStreamingAudioCapturer, Verbose, "Terminate")
169 Возвращает 0
```

<a id="sym-462792"></a>

## UE::PixelStreaming::FAudioCapturer::Initialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 172 · function

```
bool UE::PixelStreaming::FAudioCapturer::Initialized() const
```

AST · строки 172–175

```
174 Возвращает bInitialized
```

<a id="sym-462793"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutDevices

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 177 · function

```
int16 UE::PixelStreaming::FAudioCapturer::PlayoutDevices()
```

AST · строки 177–181

```
179 Вызывает CHECKinitialized_()
180 Возвращает -1
```

<a id="sym-462794"></a>

## UE::PixelStreaming::FAudioCapturer::RecordingDevices

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 183 · function

```
int16 UE::PixelStreaming::FAudioCapturer::RecordingDevices()
```

AST · строки 183–187

```
185 Вызывает CHECKinitialized_()
186 Возвращает -1
```

<a id="sym-462795"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutDeviceName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 189 · function

```
int32 UE::PixelStreaming::FAudioCapturer::PlayoutDeviceName(uint16 index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

AST · строки 189–194

```
192 Вызывает CHECKinitialized_()
193 Возвращает -1
```

<a id="sym-462796"></a>

## UE::PixelStreaming::FAudioCapturer::RecordingDeviceName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 196 · function

```
int32 UE::PixelStreaming::FAudioCapturer::RecordingDeviceName(uint16 index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

AST · строки 196–201

```
199 Вызывает CHECKinitialized_()
200 Возвращает -1
```

<a id="sym-462797"></a>

## UE::PixelStreaming::FAudioCapturer::SetPlayoutDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 203 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetPlayoutDevice(uint16 index)
```

AST · строки 203–207

```
205 Вызывает CHECKinitialized_()
206 Возвращает 0
```

<a id="sym-462798"></a>

## UE::PixelStreaming::FAudioCapturer::SetPlayoutDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 209 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetPlayoutDevice(WindowsDeviceType device)
```

AST · строки 209–213

```
211 Вызывает CHECKinitialized_()
212 Возвращает 0
```

<a id="sym-462799"></a>

## UE::PixelStreaming::FAudioCapturer::SetRecordingDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 215 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetRecordingDevice(uint16 index)
```

AST · строки 215–219

```
217 Вызывает CHECKinitialized_()
218 Возвращает 0
```

<a id="sym-462800"></a>

## UE::PixelStreaming::FAudioCapturer::SetRecordingDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 221 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetRecordingDevice(WindowsDeviceType device)
```

AST · строки 221–225

```
223 Вызывает CHECKinitialized_()
224 Возвращает 0
```

<a id="sym-462801"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 227 · function

```
int32 UE::PixelStreaming::FAudioCapturer::PlayoutIsAvailable(bool * available)
```

AST · строки 227–231

```
229 Вызывает CHECKinitialized_()
230 Возвращает -1
```

<a id="sym-462802"></a>

## UE::PixelStreaming::FAudioCapturer::InitPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 233 · function

```
int32 UE::PixelStreaming::FAudioCapturer::InitPlayout()
```

AST · строки 233–237

```
235 Вызывает CHECKinitialized_()
236 Возвращает -1
```

<a id="sym-462803"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 239 · function

```
bool UE::PixelStreaming::FAudioCapturer::PlayoutIsInitialized() const
```

AST · строки 239–243

```
241 Вызывает CHECKinitialized__BOOL()
242 Возвращает false
```

<a id="sym-462804"></a>

## UE::PixelStreaming::FAudioCapturer::RecordingIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 245 · function

```
int32 UE::PixelStreaming::FAudioCapturer::RecordingIsAvailable(bool * available)
```

AST · строки 245–249

```
247 Вызывает CHECKinitialized_()
248 Возвращает -1
```

<a id="sym-462805"></a>

## UE::PixelStreaming::FAudioCapturer::InitRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 251 · function

```
int32 UE::PixelStreaming::FAudioCapturer::InitRecording()
```

AST · строки 251–265

```
253 Вызывает CHECKinitialized_()
256 Объявляет — FScopeLock Lock(&DeviceBufferCS);
259 Вызывает DeviceBuffer->SetRecordingSampleRate(SampleRate)
260 Вызывает DeviceBuffer->SetRecordingChannels(NumChannels)
263 Записывает в bRecordingInitialized значение true
264 Возвращает 0
```

<a id="sym-462806"></a>

## UE::PixelStreaming::FAudioCapturer::RecordingIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 267 · function

```
bool UE::PixelStreaming::FAudioCapturer::RecordingIsInitialized() const
```

AST · строки 267–271

```
269 Вызывает CHECKinitialized__BOOL()
270 Возвращает bRecordingInitialized == true
```

<a id="sym-462807"></a>

## UE::PixelStreaming::FAudioCapturer::StartPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 273 · function

```
int32 UE::PixelStreaming::FAudioCapturer::StartPlayout()
```

AST · строки 273–277

```
275 Вызывает CHECKinitialized_()
276 Возвращает -1
```

<a id="sym-462808"></a>

## UE::PixelStreaming::FAudioCapturer::StopPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 279 · function

```
int32 UE::PixelStreaming::FAudioCapturer::StopPlayout()
```

AST · строки 279–283

```
281 Вызывает CHECKinitialized_()
282 Возвращает -1
```

<a id="sym-462809"></a>

## UE::PixelStreaming::FAudioCapturer::Playing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 285 · function

```
bool UE::PixelStreaming::FAudioCapturer::Playing() const
```

AST · строки 285–289

```
287 Вызывает CHECKinitialized__BOOL()
288 Возвращает false
```

<a id="sym-462810"></a>

## UE::PixelStreaming::FAudioCapturer::StartRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 291 · function

```
int32 UE::PixelStreaming::FAudioCapturer::StartRecording()
```

AST · строки 291–295

```
293 Вызывает CHECKinitialized_()
294 Возвращает -1
```

<a id="sym-462811"></a>

## UE::PixelStreaming::FAudioCapturer::StopRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 297 · function

```
int32 UE::PixelStreaming::FAudioCapturer::StopRecording()
```

AST · строки 297–301

```
299 Вызывает CHECKinitialized_()
300 Возвращает -1
```

<a id="sym-462812"></a>

## UE::PixelStreaming::FAudioCapturer::Recording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 303 · function

```
bool UE::PixelStreaming::FAudioCapturer::Recording() const
```

AST · строки 303–307

```
305 Вызывает CHECKinitialized__BOOL()
306 Возвращает bRecordingInitialized
```

<a id="sym-462813"></a>

## UE::PixelStreaming::FAudioCapturer::InitSpeaker

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 309 · function

```
int32 UE::PixelStreaming::FAudioCapturer::InitSpeaker()
```

AST · строки 309–313

```
311 Вызывает CHECKinitialized_()
312 Возвращает -1
```

<a id="sym-462814"></a>

## UE::PixelStreaming::FAudioCapturer::SpeakerIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 315 · function

```
bool UE::PixelStreaming::FAudioCapturer::SpeakerIsInitialized() const
```

AST · строки 315–319

```
317 Вызывает CHECKinitialized__BOOL()
318 Возвращает false
```

<a id="sym-462815"></a>

## UE::PixelStreaming::FAudioCapturer::InitMicrophone

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 321 · function

```
int32 UE::PixelStreaming::FAudioCapturer::InitMicrophone()
```

AST · строки 321–325

```
323 Вызывает CHECKinitialized_()
324 Возвращает 0
```

<a id="sym-462816"></a>

## UE::PixelStreaming::FAudioCapturer::MicrophoneIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 327 · function

```
bool UE::PixelStreaming::FAudioCapturer::MicrophoneIsInitialized() const
```

AST · строки 327–331

```
329 Вызывает CHECKinitialized__BOOL()
330 Возвращает true
```

<a id="sym-462817"></a>

## UE::PixelStreaming::FAudioCapturer::StereoPlayoutIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 333 · function

```
int32 UE::PixelStreaming::FAudioCapturer::StereoPlayoutIsAvailable(bool * available) const
```

AST · строки 333–337

```
335 Вызывает CHECKinitialized_()
336 Возвращает -1
```

<a id="sym-462818"></a>

## UE::PixelStreaming::FAudioCapturer::SetStereoPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 339 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetStereoPlayout(bool enable)
```

AST · строки 339–343

```
341 Вызывает CHECKinitialized_()
342 Возвращает -1
```

<a id="sym-462819"></a>

## UE::PixelStreaming::FAudioCapturer::StereoPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 345 · function

```
int32 UE::PixelStreaming::FAudioCapturer::StereoPlayout(bool * enabled) const
```

AST · строки 345–349

```
347 Вызывает CHECKinitialized_()
348 Возвращает -1
```

<a id="sym-462820"></a>

## UE::PixelStreaming::FAudioCapturer::StereoRecordingIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 351 · function

```
int32 UE::PixelStreaming::FAudioCapturer::StereoRecordingIsAvailable(bool * available) const
```

AST · строки 351–356

```
353 Вызывает CHECKinitialized_()
354 Записывает в *available значение true
355 Возвращает 0
```

<a id="sym-462821"></a>

## UE::PixelStreaming::FAudioCapturer::SetStereoRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 358 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetStereoRecording(bool enable)
```

AST · строки 358–362

```
360 Вызывает CHECKinitialized_()
361 Возвращает 0
```

<a id="sym-462822"></a>

## UE::PixelStreaming::FAudioCapturer::StereoRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.cpp, строка 364 · function

```
int32 UE::PixelStreaming::FAudioCapturer::StereoRecording(bool * enabled) const
```

AST · строки 364–369

```
366 Вызывает CHECKinitialized_()
367 Записывает в *enabled значение true
368 Возвращает 0
```

<a id="sym-462823"></a>

## UE::PixelStreaming::FAudioCapturerListener::FAudioCapturerListener

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 16 · prototype

```
UE::PixelStreaming::FAudioCapturerListener::FAudioCapturerListener(FAudioCapturer & InParent)
```

[Разбор связанной реализации](symbols-0463.md#sym-462784)

<a id="sym-462824"></a>

## UE::PixelStreaming::FAudioCapturerListener::OnNewSubmixBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 19 · prototype

```
void UE::PixelStreaming::FAudioCapturerListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

[Разбор связанной реализации](symbols-0463.md#sym-462785)

Комментарий исходника

```
ISubmixBufferListener interface
```

<a id="sym-462825"></a>

## UE::PixelStreaming::FAudioCapturer::FAudioCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 29 · prototype

```
UE::PixelStreaming::FAudioCapturer::FAudioCapturer()
```

[Разбор связанной реализации](symbols-0463.md#sym-462786)

<a id="sym-462826"></a>

## UE::PixelStreaming::FAudioCapturer::OnNewSubmixBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 34 · prototype

```
void UE::PixelStreaming::FAudioCapturer::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

[Разбор связанной реализации](symbols-0463.md#sym-462787)

<a id="sym-462827"></a>

## UE::PixelStreaming::FAudioCapturer::ActiveAudioLayer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 39 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::ActiveAudioLayer(AudioLayer * audioLayer) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462788)

Комментарий исходника

```

webrtc::AudioDeviceModule interface
```

<a id="sym-462828"></a>

## UE::PixelStreaming::FAudioCapturer::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 40 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::RegisterAudioCallback(webrtc::AudioTransport * audioCallback)
```

[Разбор связанной реализации](symbols-0463.md#sym-462789)

<a id="sym-462829"></a>

## UE::PixelStreaming::FAudioCapturer::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 43 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::Init()
```

[Разбор связанной реализации](symbols-0463.md#sym-462790)

Комментарий исходника

```
Main initialization and termination
```

<a id="sym-462830"></a>

## UE::PixelStreaming::FAudioCapturer::Terminate

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 44 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::Terminate()
```

[Разбор связанной реализации](symbols-0463.md#sym-462791)

<a id="sym-462831"></a>

## UE::PixelStreaming::FAudioCapturer::Initialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 45 · prototype

```
bool UE::PixelStreaming::FAudioCapturer::Initialized() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462792)

<a id="sym-462832"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutDevices

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 48 · prototype

```
int16 UE::PixelStreaming::FAudioCapturer::PlayoutDevices()
```

[Разбор связанной реализации](symbols-0463.md#sym-462793)

Комментарий исходника

```
Device enumeration
```

<a id="sym-462833"></a>

## UE::PixelStreaming::FAudioCapturer::RecordingDevices

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 49 · prototype

```
int16 UE::PixelStreaming::FAudioCapturer::RecordingDevices()
```

[Разбор связанной реализации](symbols-0463.md#sym-462794)

<a id="sym-462834"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutDeviceName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 50 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::PlayoutDeviceName(uint16 index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

[Разбор связанной реализации](symbols-0463.md#sym-462795)

<a id="sym-462835"></a>

## UE::PixelStreaming::FAudioCapturer::RecordingDeviceName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 51 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::RecordingDeviceName(uint16 index,char name[webrtc::kAdmMaxDeviceNameSize],char guid[webrtc::kAdmMaxGuidSize])
```

[Разбор связанной реализации](symbols-0463.md#sym-462796)

<a id="sym-462836"></a>

## UE::PixelStreaming::FAudioCapturer::SetPlayoutDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 54 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::SetPlayoutDevice(uint16 index)
```

[Разбор связанной реализации](symbols-0463.md#sym-462797)

Комментарий исходника

```
Device selection
```

<a id="sym-462837"></a>

## UE::PixelStreaming::FAudioCapturer::SetPlayoutDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 55 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::SetPlayoutDevice(WindowsDeviceType device)
```

[Разбор связанной реализации](symbols-0463.md#sym-462798)

<a id="sym-462838"></a>

## UE::PixelStreaming::FAudioCapturer::SetRecordingDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 56 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::SetRecordingDevice(uint16 index)
```

[Разбор связанной реализации](symbols-0463.md#sym-462799)

<a id="sym-462839"></a>

## UE::PixelStreaming::FAudioCapturer::SetRecordingDevice

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 57 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::SetRecordingDevice(WindowsDeviceType device)
```

[Разбор связанной реализации](symbols-0463.md#sym-462800)

<a id="sym-462840"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 60 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::PlayoutIsAvailable(bool * available)
```

[Разбор связанной реализации](symbols-0463.md#sym-462801)

Комментарий исходника

```
Audio transport initialization
```

<a id="sym-462841"></a>

## UE::PixelStreaming::FAudioCapturer::InitPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 61 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::InitPlayout()
```

[Разбор связанной реализации](symbols-0463.md#sym-462802)

<a id="sym-462842"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 62 · prototype

```
bool UE::PixelStreaming::FAudioCapturer::PlayoutIsInitialized() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462803)

<a id="sym-462843"></a>

## UE::PixelStreaming::FAudioCapturer::RecordingIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 63 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::RecordingIsAvailable(bool * available)
```

[Разбор связанной реализации](symbols-0463.md#sym-462804)

<a id="sym-462844"></a>

## UE::PixelStreaming::FAudioCapturer::InitRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 64 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::InitRecording()
```

[Разбор связанной реализации](symbols-0463.md#sym-462805)

<a id="sym-462845"></a>

## UE::PixelStreaming::FAudioCapturer::RecordingIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 65 · prototype

```
bool UE::PixelStreaming::FAudioCapturer::RecordingIsInitialized() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462806)

<a id="sym-462846"></a>

## UE::PixelStreaming::FAudioCapturer::StartPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 68 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::StartPlayout()
```

[Разбор связанной реализации](symbols-0463.md#sym-462807)

Комментарий исходника

```
Audio transport control
```

<a id="sym-462847"></a>

## UE::PixelStreaming::FAudioCapturer::StopPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 69 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::StopPlayout()
```

[Разбор связанной реализации](symbols-0463.md#sym-462808)

<a id="sym-462848"></a>

## UE::PixelStreaming::FAudioCapturer::Playing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 70 · prototype

```
bool UE::PixelStreaming::FAudioCapturer::Playing() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462809)

<a id="sym-462849"></a>

## UE::PixelStreaming::FAudioCapturer::StartRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 71 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::StartRecording()
```

[Разбор связанной реализации](symbols-0463.md#sym-462810)

<a id="sym-462850"></a>

## UE::PixelStreaming::FAudioCapturer::StopRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 72 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::StopRecording()
```

[Разбор связанной реализации](symbols-0463.md#sym-462811)

<a id="sym-462851"></a>

## UE::PixelStreaming::FAudioCapturer::Recording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 73 · prototype

```
bool UE::PixelStreaming::FAudioCapturer::Recording() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462812)

<a id="sym-462852"></a>

## UE::PixelStreaming::FAudioCapturer::InitSpeaker

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 76 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::InitSpeaker()
```

[Разбор связанной реализации](symbols-0463.md#sym-462813)

Комментарий исходника

```
Audio mixer initialization
```

<a id="sym-462853"></a>

## UE::PixelStreaming::FAudioCapturer::SpeakerIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 77 · prototype

```
bool UE::PixelStreaming::FAudioCapturer::SpeakerIsInitialized() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462814)

<a id="sym-462854"></a>

## UE::PixelStreaming::FAudioCapturer::InitMicrophone

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 78 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::InitMicrophone()
```

[Разбор связанной реализации](symbols-0463.md#sym-462815)

<a id="sym-462855"></a>

## UE::PixelStreaming::FAudioCapturer::MicrophoneIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 79 · prototype

```
bool UE::PixelStreaming::FAudioCapturer::MicrophoneIsInitialized() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462816)

<a id="sym-462856"></a>

## UE::PixelStreaming::FAudioCapturer::SpeakerVolumeIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 82 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SpeakerVolumeIsAvailable(bool * available)
```

AST · строки 82–85

```
84 Возвращает -1
```

<a id="sym-462857"></a>

## UE::PixelStreaming::FAudioCapturer::SetSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 86 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetSpeakerVolume(uint32 volume)
```

AST · строки 86–89

```
88 Возвращает -1
```

<a id="sym-462858"></a>

## UE::PixelStreaming::FAudioCapturer::SpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 90 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SpeakerVolume(uint32 * volume) const
```

AST · строки 90–93

```
92 Возвращает -1
```

<a id="sym-462859"></a>

## UE::PixelStreaming::FAudioCapturer::MaxSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 94 · function

```
int32 UE::PixelStreaming::FAudioCapturer::MaxSpeakerVolume(uint32 * maxVolume) const
```

AST · строки 94–97

```
96 Возвращает -1
```

<a id="sym-462860"></a>

## UE::PixelStreaming::FAudioCapturer::MinSpeakerVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 98 · function

```
int32 UE::PixelStreaming::FAudioCapturer::MinSpeakerVolume(uint32 * minVolume) const
```

AST · строки 98–101

```
100 Возвращает -1
```

<a id="sym-462861"></a>

## UE::PixelStreaming::FAudioCapturer::MicrophoneVolumeIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 104 · function

```
int32 UE::PixelStreaming::FAudioCapturer::MicrophoneVolumeIsAvailable(bool * available)
```

AST · строки 104–107

```
106 Возвращает -1
```

<a id="sym-462862"></a>

## UE::PixelStreaming::FAudioCapturer::SetMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 108 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetMicrophoneVolume(uint32 volume)
```

AST · строки 108–111

```
110 Возвращает -1
```

<a id="sym-462863"></a>

## UE::PixelStreaming::FAudioCapturer::MicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 112 · function

```
int32 UE::PixelStreaming::FAudioCapturer::MicrophoneVolume(uint32 * volume) const
```

AST · строки 112–115

```
114 Возвращает -1
```

<a id="sym-462864"></a>

## UE::PixelStreaming::FAudioCapturer::MaxMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 116 · function

```
int32 UE::PixelStreaming::FAudioCapturer::MaxMicrophoneVolume(uint32 * maxVolume) const
```

AST · строки 116–119

```
118 Возвращает -1
```

<a id="sym-462865"></a>

## UE::PixelStreaming::FAudioCapturer::MinMicrophoneVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 120 · function

```
int32 UE::PixelStreaming::FAudioCapturer::MinMicrophoneVolume(uint32 * minVolume) const
```

AST · строки 120–123

```
122 Возвращает -1
```

<a id="sym-462866"></a>

## UE::PixelStreaming::FAudioCapturer::SpeakerMuteIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 126 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SpeakerMuteIsAvailable(bool * available)
```

AST · строки 126–129

```
128 Возвращает -1
```

<a id="sym-462867"></a>

## UE::PixelStreaming::FAudioCapturer::SetSpeakerMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 130 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetSpeakerMute(bool enable)
```

AST · строки 130–133

```
132 Возвращает -1
```

<a id="sym-462868"></a>

## UE::PixelStreaming::FAudioCapturer::SpeakerMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 134 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SpeakerMute(bool * enabled) const
```

AST · строки 134–137

```
136 Возвращает -1
```

<a id="sym-462869"></a>

## UE::PixelStreaming::FAudioCapturer::MicrophoneMuteIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 140 · function

```
int32 UE::PixelStreaming::FAudioCapturer::MicrophoneMuteIsAvailable(bool * available)
```

AST · строки 140–143

```
142 Возвращает -1
```

<a id="sym-462870"></a>

## UE::PixelStreaming::FAudioCapturer::SetMicrophoneMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 144 · function

```
int32 UE::PixelStreaming::FAudioCapturer::SetMicrophoneMute(bool enable)
```

AST · строки 144–147

```
146 Возвращает -1
```

<a id="sym-462871"></a>

## UE::PixelStreaming::FAudioCapturer::MicrophoneMute

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 148 · function

```
int32 UE::PixelStreaming::FAudioCapturer::MicrophoneMute(bool * enabled) const
```

AST · строки 148–151

```
150 Возвращает -1
```

<a id="sym-462872"></a>

## UE::PixelStreaming::FAudioCapturer::StereoPlayoutIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 154 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::StereoPlayoutIsAvailable(bool * available) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462817)

Комментарий исходника

```
Stereo support
```

<a id="sym-462873"></a>

## UE::PixelStreaming::FAudioCapturer::SetStereoPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 155 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::SetStereoPlayout(bool enable)
```

[Разбор связанной реализации](symbols-0463.md#sym-462818)

<a id="sym-462874"></a>

## UE::PixelStreaming::FAudioCapturer::StereoPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 156 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::StereoPlayout(bool * enabled) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462819)

<a id="sym-462875"></a>

## UE::PixelStreaming::FAudioCapturer::StereoRecordingIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 157 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::StereoRecordingIsAvailable(bool * available) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462820)

<a id="sym-462876"></a>

## UE::PixelStreaming::FAudioCapturer::SetStereoRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 158 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::SetStereoRecording(bool enable)
```

[Разбор связанной реализации](symbols-0463.md#sym-462821)

<a id="sym-462877"></a>

## UE::PixelStreaming::FAudioCapturer::StereoRecording

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 159 · prototype

```
int32 UE::PixelStreaming::FAudioCapturer::StereoRecording(bool * enabled) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462822)

<a id="sym-462878"></a>

## UE::PixelStreaming::FAudioCapturer::PlayoutDelay

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 162 · function

```
int32 UE::PixelStreaming::FAudioCapturer::PlayoutDelay(uint16 * delayMS) const
```

AST · строки 162–165

```
164 Возвращает -1
```

<a id="sym-462879"></a>

## UE::PixelStreaming::FAudioCapturer::BuiltInAECIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 168 · function

```
bool UE::PixelStreaming::FAudioCapturer::BuiltInAECIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–171

```
170 Возвращает false
```

<a id="sym-462880"></a>

## UE::PixelStreaming::FAudioCapturer::BuiltInAGCIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 172 · function

```
bool UE::PixelStreaming::FAudioCapturer::BuiltInAGCIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-462881"></a>

## UE::PixelStreaming::FAudioCapturer::BuiltInNSIsAvailable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 176 · function

```
bool UE::PixelStreaming::FAudioCapturer::BuiltInNSIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–179

```
178 Возвращает false
```

<a id="sym-462882"></a>

## UE::PixelStreaming::FAudioCapturer::EnableBuiltInAEC

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 182 · function

```
int32 UE::PixelStreaming::FAudioCapturer::EnableBuiltInAEC(bool enable)
```

AST · строки 182–185

```
184 Возвращает -1
```

<a id="sym-462883"></a>

## UE::PixelStreaming::FAudioCapturer::EnableBuiltInAGC

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 186 · function

```
int32 UE::PixelStreaming::FAudioCapturer::EnableBuiltInAGC(bool enable)
```

AST · строки 186–189

```
188 Возвращает -1
```

<a id="sym-462884"></a>

## UE::PixelStreaming::FAudioCapturer::EnableBuiltInNS

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioCapturer.h, строка 190 · function

```
int32 UE::PixelStreaming::FAudioCapturer::EnableBuiltInNS(bool enable)
```

AST · строки 190–193

```
192 Возвращает -1
```

<a id="sym-462885"></a>

## UE::PixelStreaming::FAudioInputMixer::FAudioInputMixer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 14 · function

```
UE::PixelStreaming::FAudioInputMixer::FAudioInputMixer()
```

AST · строки 14–18

```
15 Инициализирует — : Mixers(MakeShared<FMixers>()) , bIsMixing(false)
17 Пустое тело функции.
```

<a id="sym-462886"></a>

## UE::PixelStreaming::FAudioInputMixer::~FAudioInputMixer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 20 · function

```
UE::PixelStreaming::FAudioInputMixer::~FAudioInputMixer()
```

Передаёт управление StopMixing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает StopMixing()
```

<a id="sym-462887"></a>

## UE::PixelStreaming::FAudioInputMixer::CreateInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 25 · function

```
TSharedPtr<FAudioInput> UE::PixelStreaming::FAudioInputMixer::CreateInput()
```

AST · строки 25–29

```
27 Объявляет — float Gain = Settings::CVarPixelStreamingWebRTCAudioGain.GetValueOnAnyThread();
28 Возвращает MakeShared<FAudioInput>(*this, Mixers->GetMaxBufferSize(), Gain)
```

<a id="sym-462888"></a>

## UE::PixelStreaming::FAudioInputMixer::DisconnectInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 31 · function

```
void UE::PixelStreaming::FAudioInputMixer::DisconnectInput(TSharedPtr<FAudioInput> AudioInput)
```

AST · строки 31–43

```
33 Если (!AudioInput)
35   Завершает вызов без значения
37 Если (!Mixers.IsValid())
39   Завершает вызов без значения
42 Вызывает Mixers->Mixer.RemovePatch(AudioInput->GetPatchInput())
```

<a id="sym-462889"></a>

## UE::PixelStreaming::FAudioInputMixer::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 45 · function

```
void UE::PixelStreaming::FAudioInputMixer::RegisterAudioCallback(webrtc::AudioTransport * InAudioCallback)
```

AST · строки 45–48

```
47 Записывает в Runnable значение MakeUnique<FMixerRunnable>(InAudioCallback, Mixers)
```

<a id="sym-462890"></a>

## UE::PixelStreaming::FAudioInputMixer::StartMixing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 50 · function

```
void UE::PixelStreaming::FAudioInputMixer::StartMixing()
```

AST · строки 50–58

```
52 Если (!Runnable.IsValid())
54   Завершает вызов без значения
56 Записывает в MixerThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(Runnable.Get(), TEXT("Pixel Streaming Audio Mixer")))
57 Записывает в bIsMixing значение true
```

<a id="sym-462891"></a>

## UE::PixelStreaming::FAudioInputMixer::StopMixing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 60 · function

```
void UE::PixelStreaming::FAudioInputMixer::StopMixing()
```

AST · строки 60–71

```
62 Если (MixerThread.IsValid() && bIsMixing)
64   Вызывает MixerThread->Kill()
65   Записывает в bIsMixing значение false
67 Если (Runnable.IsValid())
69   Вызывает Runnable->Stop()
```

<a id="sym-462892"></a>

## UE::PixelStreaming::FMixerRunnable::FMixerRunnable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 75 · function

```
UE::PixelStreaming::FMixerRunnable::FMixerRunnable(webrtc::AudioTransport * InAudioCallback,TSharedPtr<FMixers> InMixers)
```

AST · строки 75–81

```
76 Инициализирует — : AudioCallback(InAudioCallback) , Mixers(InMixers)
79 Объявляет — const int NMixingSamples = Mixers->GetMaxBufferSize();
80 Вызывает MixingBuffer.SetNumUninitialized(NMixingSamples)
```

<a id="sym-462893"></a>

## UE::PixelStreaming::FMixerRunnable::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 83 · function

```
bool UE::PixelStreaming::FMixerRunnable::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-462894"></a>

## UE::PixelStreaming::FMixerRunnable::Run

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 88 · function

```
uint32 UE::PixelStreaming::FMixerRunnable::Run()
```

AST · строки 88–101

```
90 Записывает в bIsRunning значение true
92 Цикл с условием — while (bIsRunning)
94   Вызывает Tick()
97   Вызывает FPlatformProcess::Sleep(0.01f)
100 Возвращает 0
```

<a id="sym-462895"></a>

## UE::PixelStreaming::FMixerRunnable::Stop

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 103 · function

```
void UE::PixelStreaming::FMixerRunnable::Stop()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в bIsRunning значение false
```

<a id="sym-462896"></a>

## UE::PixelStreaming::FMixerRunnable::Exit

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 108 · function

```
void UE::PixelStreaming::FMixerRunnable::Exit()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в bIsRunning значение false
```

<a id="sym-462897"></a>

## UE::PixelStreaming::FMixerRunnable::Tick

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 113 · function

```
void UE::PixelStreaming::FMixerRunnable::Tick()
```

AST · строки 113–152

```
115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming FAudioInputMixer::FMixerRunnable::Tick", PixelStreamingChannel)
116 Если (!Mixers.IsValid())
118   Завершает вызов без значения
122 Если (MixingBuffer.Num() < 4)
124   Завершает вызов без значения
127 Объявляет — const uint32 TargetNumSamples = Mixers->SampleRate * Mixers->NumChannels * 0.01f;
128 Объявляет — int32 NSamplesPopped = Mixers->Mixer.PopAudio(MixingBuffer.GetData(), TargetNumSamples, false /* bUseLatestAudio */);
130 Если (NSamplesPopped == 0)
132   Завершает вызов без значения
135 Объявляет — const size_t Frames = NSamplesPopped / Mixers->NumChannels;
136 Объявляет — const size_t BytesPerFrame = Mixers->NumChannels * sizeof(int16_t);
139 Объявляет — Audio::TSampleBuffer<int16> PCM16Buffer(MixingBuffer, Mixers->NumChannels, Mixers->SampleRate);
141 Вызывает AudioCallback->RecordedDataIsAvailable( PCM16Buffer.GetData(), Frames, BytesPerFrame, Mixers->NumChannels, Mixers->SampleRate, 0, 0, Mixers->VolumeLevel, false, Mixers->VolumeLevel)
```

<a id="sym-462898"></a>

## UE::PixelStreaming::FAudioInput::FAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 156 · function

```
UE::PixelStreaming::FAudioInput::FAudioInput(FAudioInputMixer & InMixer,int32 MaxSamples,float InGain)
```

AST · строки 156–161

```
158 Записывает в PatchInput значение InMixer.Mixers->Mixer.AddNewInput(MaxSamples, InGain)
159 Записывает в NumChannels значение InMixer.Mixers->NumChannels
160 Записывает в SampleRate значение InMixer.Mixers->SampleRate
```

<a id="sym-462899"></a>

## UE::PixelStreaming::FAudioInput::PushAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.cpp, строка 163 · function

```
void UE::PixelStreaming::FAudioInput::PushAudio(const float * InBuffer,int32 NumSamples,int32 InNumChannels,int32 InSampleRate)
```

AST · строки 163–206

```
165 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming FAudioInputMixer::PushAudio", PixelStreamingChannel)
166 Объявляет — TArray<float> AudioBuffer;
168 Если (SampleRate != InSampleRate)
170   Объявляет — float SampleRateConversionRatio = static_cast<float>(SampleRate) / static_cast<float>(InSampleRate);
171   Вызывает UE_LOGF(LogPixelStreaming, VeryVerbose, "(FAudioInput) Sample rate conversion ratio is : %f.", SampleRateConversionRatio)
172   Вызывает Resampler.Init(Audio::EResamplingMethod::Linear, SampleRateConversionRatio, InNumChannels)
174   Объявляет — int32 NumOriginalSamples = NumSamples / InNumChannels;
175   Объявляет — int32 NumConvertedSamples = FMath::CeilToInt(NumSamples / InNumChannels * SampleRateConversionRatio);
176   Объявляет — int32 OutputSamples = INDEX_NONE;
177   Вызывает AudioBuffer.AddZeroed(NumConvertedSamples * InNumChannels)
180   Объявляет — int32 ErrorCode = Resampler.ProcessAudio(const_cast<float*>(InBuffer), NumOriginalSamples, false, AudioBuffer.GetData(), NumConvertedSamples, OutputSamples);
181   Вызывает verifyf(OutputSamples <= NumConvertedSamples, TEXT("OutputSamples > NumConvertedSamples"))
182   Если (ErrorCode != 0)
184     Вызывает UE_LOGF(LogPixelStreaming, Warning, "(FAudioInput) Problem occured resampling audio data. Code: %d", ErrorCode)
185     Завершает вызов без значения
188 Иначе
190   Вызывает AudioBuffer.AddZeroed(NumSamples)
191   Вызывает FMemory::Memcpy(AudioBuffer.GetData(), InBuffer, AudioBuffer.Num() * sizeof(float))
196 Если (NumChannels != InNumChannels)
198   Объявляет — Audio::TSampleBuffer<float> Buffer(AudioBuffer.GetData(), AudioBuffer.Num(), InNumChannels, InSampleRate);
199   Вызывает Buffer.MixBufferToChannels(NumChannels)
200   Вызывает PatchInput.PushAudio(Buffer.GetData(), Buffer.GetNumSamples())
202 Иначе
204   Вызывает PatchInput.PushAudio(AudioBuffer.GetData(), AudioBuffer.Num())
```

<a id="sym-462900"></a>

## UE::PixelStreaming::FMixers::GetMaxBufferSize

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 28 · function

```
uint32 UE::PixelStreaming::FMixers::GetMaxBufferSize() const
```

AST · строки 28–28

```
28 Возвращает SampleRate * SampleSizeSeconds * NumChannels
```

<a id="sym-462901"></a>

## UE::PixelStreaming::FMixerRunnable::FMixerRunnable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 37 · prototype

```
UE::PixelStreaming::FMixerRunnable::FMixerRunnable(webrtc::AudioTransport * InAudioCallback,TSharedPtr<FMixers> InMixers)
```

[Разбор связанной реализации](symbols-0463.md#sym-462892)

<a id="sym-462902"></a>

## UE::PixelStreaming::FMixerRunnable::~FMixerRunnable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 38 · prototype

```
UE::PixelStreaming::FMixerRunnable::~FMixerRunnable()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462903"></a>

## UE::PixelStreaming::FMixerRunnable::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 41 · prototype

```
bool UE::PixelStreaming::FMixerRunnable::Init()
```

[Разбор связанной реализации](symbols-0463.md#sym-462893)

Комментарий исходника

```
Begin FRunnable interface.
```

<a id="sym-462904"></a>

## UE::PixelStreaming::FMixerRunnable::Run

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 42 · prototype

```
uint32 UE::PixelStreaming::FMixerRunnable::Run()
```

[Разбор связанной реализации](symbols-0463.md#sym-462894)

<a id="sym-462905"></a>

## UE::PixelStreaming::FMixerRunnable::Stop

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 43 · prototype

```
void UE::PixelStreaming::FMixerRunnable::Stop()
```

[Разбор связанной реализации](symbols-0463.md#sym-462895)

<a id="sym-462906"></a>

## UE::PixelStreaming::FMixerRunnable::Exit

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 44 · prototype

```
void UE::PixelStreaming::FMixerRunnable::Exit()
```

[Разбор связанной реализации](symbols-0463.md#sym-462896)

<a id="sym-462907"></a>

## UE::PixelStreaming::FMixerRunnable::Tick

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 45 · prototype

```
void UE::PixelStreaming::FMixerRunnable::Tick()
```

[Разбор связанной реализации](symbols-0463.md#sym-462897)

<a id="sym-462908"></a>

## UE::PixelStreaming::FMixerRunnable::GetSingleThreadInterface

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 46 · function

```
FSingleThreadRunnable * UE::PixelStreaming::FMixerRunnable::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 46–46

```
46 Возвращает this
```

<a id="sym-462909"></a>

## UE::PixelStreaming::FAudioInput::FAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 63 · prototype

```
UE::PixelStreaming::FAudioInput::FAudioInput(class FAudioInputMixer & InMixer,int32 MaxSamples,float InGain)
```

[Разбор связанной реализации](symbols-0463.md#sym-462898)

<a id="sym-462910"></a>

## UE::PixelStreaming::FAudioInput::~FAudioInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 64 · prototype

```
UE::PixelStreaming::FAudioInput::~FAudioInput()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462911"></a>

## UE::PixelStreaming::FAudioInput::PushAudio

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 67 · prototype

```
void UE::PixelStreaming::FAudioInput::PushAudio(const float * InBuffer,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

[Разбор связанной реализации](symbols-0463.md#sym-462899)

Комментарий исходника

```
Pushes audio, which must match the underlying sample rate/num channels of the mixer.
```

<a id="sym-462912"></a>

## UE::PixelStreaming::FAudioInput::GetPatchInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 69 · function

```
const Audio::FPatchInput & UE::PixelStreaming::FAudioInput::GetPatchInput() const
```

Границы Ctags · строки 69–69

```
69 Возвращает PatchInput
```

<a id="sym-462913"></a>

## UE::PixelStreaming::FAudioInputMixer::FAudioInputMixer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 84 · prototype

```
UE::PixelStreaming::FAudioInputMixer::FAudioInputMixer()
```

[Разбор связанной реализации](symbols-0463.md#sym-462885)

<a id="sym-462914"></a>

## UE::PixelStreaming::FAudioInputMixer::~FAudioInputMixer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 85 · prototype

```
UE::PixelStreaming::FAudioInputMixer::~FAudioInputMixer()
```

[Разбор связанной реализации](symbols-0463.md#sym-462886)

<a id="sym-462915"></a>

## UE::PixelStreaming::FAudioInputMixer::CreateInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 86 · prototype

```
TSharedPtr<FAudioInput> UE::PixelStreaming::FAudioInputMixer::CreateInput()
```

[Разбор связанной реализации](symbols-0463.md#sym-462887)

<a id="sym-462916"></a>

## UE::PixelStreaming::FAudioInputMixer::DisconnectInput

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 87 · prototype

```
void UE::PixelStreaming::FAudioInputMixer::DisconnectInput(TSharedPtr<FAudioInput> AudioInput)
```

[Разбор связанной реализации](symbols-0463.md#sym-462888)

<a id="sym-462917"></a>

## UE::PixelStreaming::FAudioInputMixer::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 88 · prototype

```
void UE::PixelStreaming::FAudioInputMixer::RegisterAudioCallback(webrtc::AudioTransport * AudioCallback)
```

[Разбор связанной реализации](symbols-0463.md#sym-462889)

<a id="sym-462918"></a>

## UE::PixelStreaming::FAudioInputMixer::StartMixing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 89 · prototype

```
void UE::PixelStreaming::FAudioInputMixer::StartMixing()
```

[Разбор связанной реализации](symbols-0463.md#sym-462890)

<a id="sym-462919"></a>

## UE::PixelStreaming::FAudioInputMixer::StopMixing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioInputMixer.h, строка 90 · prototype

```
void UE::PixelStreaming::FAudioInputMixer::StopMixing()
```

[Разбор связанной реализации](symbols-0463.md#sym-462891)

<a id="sym-462920"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::FAudioPlayoutRequester

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 13 · function

```
UE::PixelStreaming::FAudioPlayoutRequester::FAudioPlayoutRequester()
```

AST · строки 13–24

```
14 Инициализирует — : bIsPlayoutInitialised(false) , bIsPlaying(false) , SampleRate(48000) // webrtc will mix all sources into one big buffer with this sample rate , NumChannels(2) // webrtc will mix all sources into one big buffer with this many channels , RequesterRunnable() , RequesterThread() , AudioCallback(nullptr) , PlayoutCriticalSection() , PlayoutBuffer()
23 Пустое тело функции.
```

<a id="sym-462921"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Uninitialise

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 26 · function

```
void UE::PixelStreaming::FAudioPlayoutRequester::Uninitialise()
```

AST · строки 26–32

```
28 Вызывает StopPlayout()
29 Записывает в AudioCallback значение nullptr
30 Записывает в bIsPlayoutInitialised значение false
31 Вызывает PlayoutBuffer.Empty()
```

<a id="sym-462922"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::InitPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 34 · function

```
void UE::PixelStreaming::FAudioPlayoutRequester::InitPlayout()
```

Выполняет присваивание bIsPlayoutInitialised из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в bIsPlayoutInitialised значение true
```

<a id="sym-462923"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::StartPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 36 · function

```
void UE::PixelStreaming::FAudioPlayoutRequester::StartPlayout()
```

AST · строки 36–86

```
38 Если (PlayoutIsInitialized() && !Playing())
40   Объявляет — TFunction<void()> RequesterFunc = [this]() { FScopeLock Lock(&PlayoutCriticalSection); // Only request audio if audio callback is valid if (!AudioCallback) { return; } // Our intention is to request samples at some fixed interval (i.e 10ms) int32 NSamplesPerChannel = (SampleRate) / (1000 / FAudioPlayoutRequester::RequestIntervalMs); const size_t BytesPerFrame = NumChannels * sizeof(int16_t); // Ensure buffer has the total number of samples we need for all audio // frames PlayoutBuffer.Reserve(NSamplesPerChannel * NumChannels); size_t OutNSamples = 0; int64_t ElapsedTimeMs = -1; int64_t NtpTimeMs = -1; // Note this is mixed result of all audio sources, which in turn triggers // the sinks for each audio source to be called. For example, if you had 3 // audio sources in the browser sending 16kHz mono they would all be mixed // down into the number of channels and sample rate specified below. // However, for listening to each audio source prior to mixing refer to // UE::PixelStreaming::FAudioSink. uint32_t Result = AudioCallback->NeedMorePlayData( NSamplesPerChannel, BytesPerFrame, NumChannels, SampleRate, PlayoutBuffer.GetData(), OutNSamples, &ElapsedTimeMs, &NtpTimeMs); if (Result != 0) { UE_LOGF(LogPixelStreaming, Error, "NeedMorePlayData return non-zero result indicating an error"); } };
78   Вызывает RequesterThread.Reset(nullptr)
79   Записывает в RequesterRunnable значение MakeUnique<FAudioPlayoutRequester::Runnable>(RequesterFunc)
81   Вызывает RequesterThread.Reset(FRunnableThread::Create( RequesterRunnable.Get(), TEXT("Pixel Streaming WebRTC Audio Requester")))
84   Записывает в bIsPlaying значение true
```

<a id="sym-462924"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::StartPlayout::__anonbaa33cd60102

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 40 · function

```
UE::PixelStreaming::FAudioPlayoutRequester::StartPlayout::__anonbaa33cd60102()
```

Лямбда AST · строки 40–76

```
40 Захват лямбды — [this]
41 Объявляет — FScopeLock Lock(&PlayoutCriticalSection);
44 Если (!AudioCallback)
46   Завершает вызов без значения
50 Объявляет — int32 NSamplesPerChannel = (SampleRate) / (1000 / FAudioPlayoutRequester::RequestIntervalMs);
52 Объявляет — const size_t BytesPerFrame = NumChannels * sizeof(int16_t);
56 Вызывает PlayoutBuffer.Reserve(NSamplesPerChannel * NumChannels)
58 Объявляет — size_t OutNSamples = 0;
59 Объявляет — int64_t ElapsedTimeMs = -1;
60 Объявляет — int64_t NtpTimeMs = -1;
68 Объявляет — uint32_t Result = AudioCallback->NeedMorePlayData( NSamplesPerChannel, BytesPerFrame, NumChannels, SampleRate, PlayoutBuffer.GetData(), OutNSamples, &ElapsedTimeMs, &NtpTimeMs);
72 Если (Result != 0)
74   Вызывает UE_LOGF(LogPixelStreaming, Error, "NeedMorePlayData return non-zero result indicating an error")
```

<a id="sym-462925"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::StopPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 88 · function

```
void UE::PixelStreaming::FAudioPlayoutRequester::StopPlayout()
```

AST · строки 88–95

```
90 Если (PlayoutIsInitialized() && Playing())
92   Вызывает RequesterRunnable->Stop()
93   Записывает в bIsPlaying значение false
```

<a id="sym-462926"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Playing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 97 · function

```
bool UE::PixelStreaming::FAudioPlayoutRequester::Playing() const
```

AST · строки 97–97

```
97 Возвращает bIsPlaying
```

<a id="sym-462927"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::PlayoutIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 99 · function

```
bool UE::PixelStreaming::FAudioPlayoutRequester::PlayoutIsInitialized() const
```

AST · строки 99–102

```
101 Возвращает bIsPlayoutInitialised
```

<a id="sym-462928"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 104 · function

```
void UE::PixelStreaming::FAudioPlayoutRequester::RegisterAudioCallback(webrtc::AudioTransport * AudioCb)
```

AST · строки 104–109

```
107 Объявляет — FScopeLock Lock(&PlayoutCriticalSection);
108 Записывает в AudioCallback значение AudioCb
```

<a id="sym-462929"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Runnable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 113 · function

```
UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Runnable(TFunction<void ()> RequestPlayoutFunc)
```

Границы Ctags · строки 113–118

```
117 Пустое тело функции.
```

<a id="sym-462930"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 120 · function

```
bool UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Init()
```

Результат определяет оператор != для левого операнда RequestPlayoutFunc и правого операнда nullptr.

Границы Ctags · строки 120–123

```
122 Возвращает RequestPlayoutFunc != nullptr
```

<a id="sym-462931"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Run

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 125 · function

```
uint32 UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Run()
```

Границы Ctags · строки 125–157

```
127 Записывает в LastAudioRequestTimeMs значение rtc::TimeMillis()
128 Записывает в bIsRunning значение true
131 Цикл с условием — while (bIsRunning)
133   Объявляет — int64_t Now = rtc::TimeMillis();
134   Объявляет — int64_t DeltaMs = Now - LastAudioRequestTimeMs;
138   Если (DeltaMs < FAudioPlayoutRequester::RequestIntervalMs)
140     Объявляет — int64_t SleepTimeMs = FAudioPlayoutRequester::RequestIntervalMs - DeltaMs;
141     Объявляет — float SleepTimeSecs = (float)SleepTimeMs / 1000.0f;
142     Вызывает FPlatformProcess::Sleep(SleepTimeSecs)
143     Переходит к следующей итерации — continue;
147   Записывает в LastAudioRequestTimeMs значение Now
151   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming FAudioPlayoutRequester::Run RequestPlayoutFunc", PixelStreamingChannel)
152   Вызывает RequestPlayoutFunc()
156 Возвращает 0
```

<a id="sym-462932"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Stop

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 159 · function

```
void UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Stop()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 159–159

```
159 Записывает в bIsRunning значение false
```

<a id="sym-462933"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Exit

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.cpp, строка 161 · function

```
void UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Exit()
```

Границы Ctags · строки 161–165

```
163 Записывает в bIsRunning значение false
164 Записывает в RequestPlayoutFunc значение nullptr
```

<a id="sym-462934"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Runnable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 29 · prototype

```
UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Runnable(TFunction<void ()> RequestPlayoutFunc)
```

[Разбор связанной реализации](symbols-0463.md#sym-462929)

<a id="sym-462935"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::~Runnable

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 30 · prototype

```
UE::PixelStreaming::FAudioPlayoutRequester::Runnable::~Runnable()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462936"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 33 · prototype

```
bool UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Init()
```

[Разбор связанной реализации](symbols-0463.md#sym-462930)

Комментарий исходника

```
Begin FRunnable interface.
```

<a id="sym-462937"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Run

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 34 · prototype

```
uint32 UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Run()
```

[Разбор связанной реализации](symbols-0463.md#sym-462931)

<a id="sym-462938"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Stop

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 35 · prototype

```
void UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Stop()
```

[Разбор связанной реализации](symbols-0463.md#sym-462932)

<a id="sym-462939"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Exit

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 36 · prototype

```
void UE::PixelStreaming::FAudioPlayoutRequester::Runnable::Exit()
```

[Разбор связанной реализации](symbols-0463.md#sym-462933)

<a id="sym-462940"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::FAudioPlayoutRequester

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 45 · prototype

```
UE::PixelStreaming::FAudioPlayoutRequester::FAudioPlayoutRequester()
```

[Разбор связанной реализации](symbols-0463.md#sym-462920)

<a id="sym-462941"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::~FAudioPlayoutRequester

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 46 · prototype

```
UE::PixelStreaming::FAudioPlayoutRequester::~FAudioPlayoutRequester()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462942"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::InitPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 48 · prototype

```
void UE::PixelStreaming::FAudioPlayoutRequester::InitPlayout()
```

[Разбор связанной реализации](symbols-0463.md#sym-462922)

<a id="sym-462943"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::StartPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 49 · prototype

```
void UE::PixelStreaming::FAudioPlayoutRequester::StartPlayout()
```

[Разбор связанной реализации](symbols-0463.md#sym-462923)

<a id="sym-462944"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::StopPlayout

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 50 · prototype

```
void UE::PixelStreaming::FAudioPlayoutRequester::StopPlayout()
```

[Разбор связанной реализации](symbols-0463.md#sym-462925)

<a id="sym-462945"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Playing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 51 · prototype

```
bool UE::PixelStreaming::FAudioPlayoutRequester::Playing() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462926)

<a id="sym-462946"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::PlayoutIsInitialized

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 52 · prototype

```
bool UE::PixelStreaming::FAudioPlayoutRequester::PlayoutIsInitialized() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462927)

<a id="sym-462947"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::Uninitialise

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 53 · prototype

```
void UE::PixelStreaming::FAudioPlayoutRequester::Uninitialise()
```

[Разбор связанной реализации](symbols-0463.md#sym-462921)

<a id="sym-462948"></a>

## UE::PixelStreaming::FAudioPlayoutRequester::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioPlayoutRequester.h, строка 54 · prototype

```
void UE::PixelStreaming::FAudioPlayoutRequester::RegisterAudioCallback(webrtc::AudioTransport * AudioCallback)
```

[Разбор связанной реализации](symbols-0463.md#sym-462928)

<a id="sym-462949"></a>

## UE::PixelStreaming::FAudioSink::~FAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.cpp, строка 8 · function

```
UE::PixelStreaming::FAudioSink::~FAudioSink()
```

AST · строки 8–14

```
10 Перебор — for (IPixelStreamingAudioConsumer* AudioConsumer : AudioConsumers)
12   Вызывает AudioConsumer->OnConsumerRemoved()
```

<a id="sym-462950"></a>

## UE::PixelStreaming::FAudioSink::OnData

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.cpp, строка 16 · function

```
void UE::PixelStreaming::FAudioSink::OnData(const void * audio_data,int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames,absl::optional<int64_t> absolute_capture_timestamp_ms)
```

AST · строки 16–36

```
18 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming FAudioSink::OnData", PixelStreamingChannel)
24 Если (!HasAudioConsumers())
26   Завершает вызов без значения
30 Перебор — for (IPixelStreamingAudioConsumer* AudioConsumer : AudioConsumers)
32   Вызывает AudioConsumer->ConsumeRawPCM(static_cast<const int16_t*>(audio_data), sample_rate, number_of_channels, number_of_frames)
35 Завершает вызов без значения
```

<a id="sym-462951"></a>

## UE::PixelStreaming::FAudioSink::AddAudioConsumer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.cpp, строка 38 · function

```
void UE::PixelStreaming::FAudioSink::AddAudioConsumer(IPixelStreamingAudioConsumer * AudioConsumer)
```

AST · строки 38–46

```
40 Объявляет — bool bAlreadyInSet = false;
41 Вызывает AudioConsumers.Add(AudioConsumer, &bAlreadyInSet)
42 Если (!bAlreadyInSet)
44   Вызывает AudioConsumer->OnConsumerAdded()
```

<a id="sym-462952"></a>

## UE::PixelStreaming::FAudioSink::RemoveAudioConsumer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.cpp, строка 48 · function

```
void UE::PixelStreaming::FAudioSink::RemoveAudioConsumer(IPixelStreamingAudioConsumer * AudioConsumer)
```

AST · строки 48–54

```
50 Если (AudioConsumers.Remove(AudioConsumer) > 0)
52   Вызывает AudioConsumer->OnConsumerRemoved()
```

<a id="sym-462953"></a>

## UE::PixelStreaming::FAudioSink::HasAudioConsumers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.cpp, строка 56 · function

```
bool UE::PixelStreaming::FAudioSink::HasAudioConsumers()
```

AST · строки 56–59

```
58 Возвращает AudioConsumers.Num() > 0
```

<a id="sym-462954"></a>

## UE::PixelStreaming::FAudioSink::FAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.h, строка 16 · function

```
UE::PixelStreaming::FAudioSink::FAudioSink()
```

AST · строки 16–17

```
17 Инициализирует — : AudioConsumers()
17 Пустое тело функции.
```

<a id="sym-462955"></a>

## UE::PixelStreaming::FAudioSink::~FAudioSink

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.h, строка 20 · prototype

```
UE::PixelStreaming::FAudioSink::~FAudioSink()
```

[Разбор связанной реализации](symbols-0463.md#sym-462949)

Комментарий исходника

```
Note: destructor will call destroy on any attached audio consumers
```

<a id="sym-462956"></a>

## UE::PixelStreaming::FAudioSink::OnData

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.h, строка 23 · prototype

```
void UE::PixelStreaming::FAudioSink::OnData(const void * audio_data,int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames,absl::optional<int64_t> absolute_capture_timestamp_ms)
```

[Разбор связанной реализации](symbols-0463.md#sym-462950)

Комментарий исходника

```
Begin AudioTrackSinkInterface
```

<a id="sym-462957"></a>

## UE::PixelStreaming::FAudioSink::AddAudioConsumer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.h, строка 27 · prototype

```
void UE::PixelStreaming::FAudioSink::AddAudioConsumer(IPixelStreamingAudioConsumer * AudioConsumer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462951)

Комментарий исходника

```
Begin IPixelStreamingAudioSink
```

<a id="sym-462958"></a>

## UE::PixelStreaming::FAudioSink::RemoveAudioConsumer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.h, строка 28 · prototype

```
void UE::PixelStreaming::FAudioSink::RemoveAudioConsumer(IPixelStreamingAudioConsumer * AudioConsumer)
```

[Разбор связанной реализации](symbols-0463.md#sym-462952)

<a id="sym-462959"></a>

## UE::PixelStreaming::FAudioSink::HasAudioConsumers

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.h, строка 29 · prototype

```
bool UE::PixelStreaming::FAudioSink::HasAudioConsumers()
```

[Разбор связанной реализации](symbols-0463.md#sym-462953)

<a id="sym-462960"></a>

## UE::PixelStreaming::FAudioSink::UpdateAudioSettings

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSink.h, строка 33 · prototype

```
void UE::PixelStreaming::FAudioSink::UpdateAudioSettings(int InNumChannels,int InSampleRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-462961"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::FAudioSubmixCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 14 · function

```
UE::PixelStreaming::FAudioSubmixCapturer::FAudioSubmixCapturer()
```

AST · строки 14–25

```
15 Инициализирует — : bInitialised(false) , bCapturing(false) , TargetSampleRate(48000) , TargetNumChannels(2) , bReportedSampleRateMismatch(false) , AudioCallback(nullptr) , VolumeLevel(FAudioSubmixCapturer::MaxVolumeLevel) , RecordingBuffer() , CriticalSection()
24 Пустое тело функции.
```

<a id="sym-462962"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::GetVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 27 · function

```
uint32_t UE::PixelStreaming::FAudioSubmixCapturer::GetVolume() const
```

AST · строки 27–30

```
29 Возвращает VolumeLevel
```

<a id="sym-462963"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::SetVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 32 · function

```
void UE::PixelStreaming::FAudioSubmixCapturer::SetVolume(uint32_t NewVolume)
```

Выполняет присваивание VolumeLevel из NewVolume. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в VolumeLevel значение NewVolume
```

<a id="sym-462964"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 37 · function

```
bool UE::PixelStreaming::FAudioSubmixCapturer::Init()
```

AST · строки 37–65

```
39 Объявляет — FScopeLock Lock(&CriticalSection);
42 Если (!GEngine)
44   Записывает в bInitialised значение false
45   Возвращает false
49 Если (bInitialised)
51   Возвращает true
54 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
55 Если (!AudioDevice)
57   Вызывает UE_LOGF(LogPixelStreaming, Warning, "No audio device")
58   Записывает в bInitialised значение false
59   Возвращает false
62 Вызывает AudioDevice->RegisterSubmixBufferListener(AsShared(), AudioDevice->GetMainSubmixObject())
63 Записывает в bInitialised значение true
64 Возвращает true
```

<a id="sym-462965"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::GetListenerName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 67 · function

```
const FString & UE::PixelStreaming::FAudioSubmixCapturer::GetListenerName() const
```

Границы Ctags · строки 67–71

```
69 Объявляет — static const FString ListenerName = TEXT("PixelStreaming:SubmixCapturer");
70 Возвращает ListenerName
```

<a id="sym-462966"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::OnNewSubmixBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 73 · function

```
void UE::PixelStreaming::FAudioSubmixCapturer::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

AST · строки 73–163

```
79 Объявляет — FScopeLock Lock(&CriticalSection);
81 Если (!bInitialised || !bCapturing)
83   Завершает вызов без значения
88 Если (AudioCallback == nullptr)
90   Завершает вызов без значения
94 Если (TargetSampleRate != SampleRate)
97   Если (!bReportedSampleRateMismatch)
99     Записывает в bReportedSampleRateMismatch значение true
100     Вызывает UE_LOGF(LogPixelStreaming, Error, "Audio sample rate mismatch. Expected: %d | Actual: %d", TargetSampleRate, SampleRate)
102   Завершает вызов без значения
105 Вызывает UE_LOGF(LogPixelStreaming, VeryVerbose, "captured %d samples, %dc, %dHz", NumSamples, NumChannels, SampleRate)
108 Если (AudioMixerPatchInput.IsValid())
110   Вызывает AudioMixerPatchInput->PushAudio(AudioData, NumSamples, NumChannels, SampleRate)
111   Завершает вызов без значения
115 Объявляет — Audio::TSampleBuffer<int16> Buffer(AudioData, NumSamples, NumChannels, SampleRate);
118 Если (NumChannels != TargetNumChannels)
120   Вызывает Buffer.MixBufferToChannels(TargetNumChannels)
124 Объявляет — float AudioGain = Settings::CVarPixelStreamingWebRTCAudioGain.GetValueOnAnyThread();
125 Если (AudioGain != 1.0f)
128   Объявляет — int16* PCMAudio = const_cast<int16*>(Buffer.GetData());
131   Цикл — for (int i = 0; i < NumSamples; i++)
133     Записывает в *PCMAudio значение FMath::Max(-32768, FMath::Min(32767, *PCMAudio * AudioGain))
134     Операция — PCMAudio++
138 Вызывает RecordingBuffer.Append(Buffer.GetData(), Buffer.GetNumSamples())
140 Объявляет — const float ChunkDurationSecs = 0.01f;
141 Объявляет — const int32 SamplesPer10Ms = GetSamplesPerDurationSecs(ChunkDurationSecs);
144 Цикл с условием — while (RecordingBuffer.Num() > SamplesPer10Ms)
148   Объявляет — TArray<int16_t> SubmitBuffer(RecordingBuffer.GetData(), SamplesPer10Ms);
149   Объявляет — const size_t Frames = SubmitBuffer.Num() / TargetNumChannels;
150   Объявляет — const size_t BytesPerFrame = TargetNumChannels * sizeof(int16_t);
152   Объявляет — uint32_t OutMicLevel = VolumeLevel;
154   Объявляет — int32_t WebRTCRes = AudioCallback->RecordedDataIsAvailable( SubmitBuffer.GetData(), Frames, BytesPerFrame, TargetNumChannels, TargetSampleRate, 0, 0, VolumeLevel, false, OutMicLevel);
158   Вызывает SetVolume(OutMicLevel)
161   Вызывает RecordingBuffer.RemoveAt(0, SamplesPer10Ms, EAllowShrinking::No)
```

<a id="sym-462967"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::GetSamplesPerDurationSecs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 165 · function

```
int32 UE::PixelStreaming::FAudioSubmixCapturer::GetSamplesPerDurationSecs(float InSeconds) const
```

AST · строки 165–170

```
167 Объявляет — int32 SamplesPerSecond = TargetNumChannels * TargetSampleRate;
168 Объявляет — int32 NumSamplesPerDuration = (int32)(SamplesPerSecond * InSeconds);
169 Возвращает NumSamplesPerDuration
```

<a id="sym-462968"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 172 · function

```
void UE::PixelStreaming::FAudioSubmixCapturer::RegisterAudioCallback(webrtc::AudioTransport * AudioTransportCallback)
```

AST · строки 172–177

```
175 Объявляет — FScopeLock Lock(&CriticalSection);
176 Записывает в AudioCallback значение AudioTransportCallback
```

<a id="sym-462969"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::IsInitialised

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 179 · function

```
bool UE::PixelStreaming::FAudioSubmixCapturer::IsInitialised() const
```

AST · строки 179–182

```
181 Возвращает bInitialised
```

<a id="sym-462970"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::Uninitialise

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 184 · function

```
void UE::PixelStreaming::FAudioSubmixCapturer::Uninitialise()
```

AST · строки 184–200

```
186 Объявляет — FScopeLock Lock(&CriticalSection);
188 Если (GEngine)
190   Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
191   Если (AudioDevice)
193     Вызывает AudioDevice->UnregisterSubmixBufferListener(AsShared(), AudioDevice->GetMainSubmixObject())
197 Вызывает RecordingBuffer.Empty()
198 Записывает в bInitialised значение false
199 Записывает в bCapturing значение false
```

<a id="sym-462971"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::StartCapturing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 202 · function

```
bool UE::PixelStreaming::FAudioSubmixCapturer::StartCapturing()
```

AST · строки 202–210

```
204 Если (!bInitialised)
206   Возвращает false
208 Записывает в bCapturing значение true
209 Возвращает true
```

<a id="sym-462972"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::EndCapturing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 212 · function

```
bool UE::PixelStreaming::FAudioSubmixCapturer::EndCapturing()
```

AST · строки 212–220

```
214 Если (!bInitialised)
216   Возвращает false
218 Записывает в bCapturing значение false
219 Возвращает true
```

<a id="sym-462973"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::IsCapturing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 222 · function

```
bool UE::PixelStreaming::FAudioSubmixCapturer::IsCapturing() const
```

AST · строки 222–225

```
224 Возвращает bCapturing
```

<a id="sym-462974"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::SetAudioInputMixerPatch

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.cpp, строка 227 · function

```
void UE::PixelStreaming::FAudioSubmixCapturer::SetAudioInputMixerPatch(TSharedPtr<FAudioInput> InPatchInput)
```

Выполняет присваивание AudioMixerPatchInput из InPatchInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–230

```
229 Записывает в AudioMixerPatchInput значение InPatchInput
```

<a id="sym-462975"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::FAudioSubmixCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 24 · prototype

```
UE::PixelStreaming::FAudioSubmixCapturer::FAudioSubmixCapturer()
```

[Разбор связанной реализации](symbols-0463.md#sym-462961)

<a id="sym-462976"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::~FAudioSubmixCapturer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 25 · prototype

```
UE::PixelStreaming::FAudioSubmixCapturer::~FAudioSubmixCapturer()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462977"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::Init

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 27 · prototype

```
bool UE::PixelStreaming::FAudioSubmixCapturer::Init()
```

[Разбор связанной реализации](symbols-0463.md#sym-462964)

<a id="sym-462978"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::IsInitialised

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 28 · prototype

```
bool UE::PixelStreaming::FAudioSubmixCapturer::IsInitialised() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462969)

<a id="sym-462979"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::IsCapturing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 29 · prototype

```
bool UE::PixelStreaming::FAudioSubmixCapturer::IsCapturing() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462973)

<a id="sym-462980"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::Uninitialise

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 30 · prototype

```
void UE::PixelStreaming::FAudioSubmixCapturer::Uninitialise()
```

[Разбор связанной реализации](symbols-0463.md#sym-462970)

<a id="sym-462981"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::StartCapturing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 31 · prototype

```
bool UE::PixelStreaming::FAudioSubmixCapturer::StartCapturing()
```

[Разбор связанной реализации](symbols-0463.md#sym-462971)

<a id="sym-462982"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::EndCapturing

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 32 · prototype

```
bool UE::PixelStreaming::FAudioSubmixCapturer::EndCapturing()
```

[Разбор связанной реализации](symbols-0463.md#sym-462972)

<a id="sym-462983"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::GetVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 33 · prototype

```
uint32_t UE::PixelStreaming::FAudioSubmixCapturer::GetVolume() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462962)

<a id="sym-462984"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::SetVolume

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 34 · prototype

```
void UE::PixelStreaming::FAudioSubmixCapturer::SetVolume(uint32_t NewVolume)
```

[Разбор связанной реализации](symbols-0463.md#sym-462963)

<a id="sym-462985"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::RegisterAudioCallback

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 35 · prototype

```
void UE::PixelStreaming::FAudioSubmixCapturer::RegisterAudioCallback(webrtc::AudioTransport * AudioCb)
```

[Разбор связанной реализации](symbols-0463.md#sym-462968)

<a id="sym-462986"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::SetAudioInputMixerPatch

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 36 · prototype

```
void UE::PixelStreaming::FAudioSubmixCapturer::SetAudioInputMixerPatch(TSharedPtr<class FAudioInput> InPatchInput)
```

[Разбор связанной реализации](symbols-0463.md#sym-462974)

<a id="sym-462987"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::GetListenerName

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 39 · prototype

```
const FString & UE::PixelStreaming::FAudioSubmixCapturer::GetListenerName() const
```

[Разбор связанной реализации](symbols-0463.md#sym-462965)

Комментарий исходника

```
ISubmixBufferListener interface
```

<a id="sym-462988"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::OnNewSubmixBuffer

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 40 · prototype

```
void UE::PixelStreaming::FAudioSubmixCapturer::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

[Разбор связанной реализации](symbols-0463.md#sym-462966)

<a id="sym-462989"></a>

## UE::PixelStreaming::FAudioSubmixCapturer::GetSamplesPerDurationSecs

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/AudioSubmixCapturer.h, строка 45 · prototype

```
int32 UE::PixelStreaming::FAudioSubmixCapturer::GetSamplesPerDurationSecs(float InSeconds) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462967)

<a id="sym-462990"></a>

## UE::PixelStreaming::FDebugGraph::FDebugGraph

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.cpp, строка 9 · function

```
UE::PixelStreaming::FDebugGraph::FDebugGraph(FName InName,int InSamples,float InMinRange,float InMaxRange,float InRefValue)
```

AST · строки 9–18

```
10 Инициализирует — : Name(InName) , MaxSamples(InSamples) , MinRange(InMinRange) , MaxRange(InMaxRange) , RefValue(InRefValue)
16 Вызывает Values.SetNumZeroed(InSamples)
17 Вызывает AvgValues.SetNumZeroed(InSamples)
```

<a id="sym-462991"></a>

## UE::PixelStreaming::FDebugGraph::FDebugGraph

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.cpp, строка 20 · function

```
UE::PixelStreaming::FDebugGraph::FDebugGraph(const FDebugGraph & Other)
```

AST · строки 20–30

```
21 Инициализирует — : Name(Other.Name) , MaxSamples(Other.MaxSamples) , MinRange(Other.MinRange) , MaxRange(Other.MaxRange) , RefValue(Other.RefValue) , Sum(Other.Sum) , Values(Other.Values) , AvgValues(Other.AvgValues)
29 Пустое тело функции.
```

<a id="sym-462992"></a>

## UE::PixelStreaming::FDebugGraph::AddValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.cpp, строка 32 · function

```
void UE::PixelStreaming::FDebugGraph::AddValue(float InValue)
```

AST · строки 32–49

```
34 Объявляет — FScopeLock Lock(&CriticalSection);
36 Если (bFirstValue)
39   Цикл — for(int i = 0; i < MaxSamples; i++)
41     Вызывает AddValueInternal(InValue)
43   Записывает в bFirstValue значение false
45 Иначе
47   Вызывает AddValueInternal(InValue)
```

<a id="sym-462993"></a>

## UE::PixelStreaming::FDebugGraph::AddValueInternal

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.cpp, строка 51 · function

```
void UE::PixelStreaming::FDebugGraph::AddValueInternal(float InValue)
```

AST · строки 51–81

```
53 Если (InValue > MaxRange)
56   Объявляет — float NewMax = InValue * 2.0f;
57   Объявляет — float Multiplier = NewMax / MaxRange;
58   Объявляет — float Ratio = 1.0f / Multiplier;
59   Записывает в MaxRange значение NewMax
62   Цикл — for(int i = 0; i < MaxSamples; i++)
64     Обновляет Values[i] операцией *= с Ratio
65     Обновляет AvgValues[i] операцией *= с Ratio
67   Обновляет Sum операцией *= с Ratio
70 Записывает в InsertIndex значение (InsertIndex + 1) % MaxSamples
72 Объявляет — const float NormalizedValue = (InValue - MinRange) / (MaxRange - MinRange);
74 Обновляет Sum операцией -= с Values[InsertIndex]
75 Обновляет Sum операцией += с NormalizedValue
77 Записывает в Values[InsertIndex] значение NormalizedValue
78 Записывает в AvgValues[InsertIndex] значение Sum / BufferedValues
80 Записывает в BufferedValues значение FGenericPlatformMath::Min(MaxSamples, BufferedValues + 1)
```

<a id="sym-462994"></a>

## UE::PixelStreaming::FDebugGraph::Draw

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.cpp, строка 83 · function

```
void UE::PixelStreaming::FDebugGraph::Draw(FCanvas * Canvas,FVector2D Position,FVector2D Size) const
```

AST · строки 83–162

```
85 Объявляет — FScopeLock Lock(&CriticalSection);
87 Объявляет — FCanvasTileItem BgItem(Position, Size, FColor{ 0x10, 0x10, 0x10, 0xBB });
88 Записывает в BgItem.BlendMode значение SE_BLEND_Translucent
89 Вызывает BgItem.Draw(Canvas)
91 Объявляет — FVector2D StartPosition;
92 Объявляет — FVector2D AvgStartPosition;
94 Объявляет — float MinValue = TNumericLimits<float>::Max();
95 Объявляет — float MaxValue = TNumericLimits<float>::Min();
97 Объявляет — int ReadIndex = (InsertIndex + 1) % MaxSamples;
98 Цикл — for (int i = 0; i < MaxSamples; ++i, ReadIndex = (ReadIndex + 1) % MaxSamples)
100   Объявляет — const float NormalizedValue = FMath::Clamp(Values[ReadIndex], 0.0f, 1.0f);
101   Объявляет — const float NormalizedAvgValue = FMath::Clamp(AvgValues[ReadIndex], 0.0f, 1.0f);
102   Объявляет — const float Unnormalized = NormalizedValue * (MaxRange - MinRange) + MinRange;
104   Объявляет — const float ValueBasis = i * Size.X / MaxSamples;
105   Объявляет — const float ValueOffset = Size.Y - NormalizedValue * Size.Y;
106   Объявляет — const float AvgValueOffset = Size.Y - NormalizedAvgValue * Size.Y;
108   Объявляет — const FVector2D EndPosition = Position + FVector2D{ ValueBasis, ValueOffset };
109   Объявляет — const FVector2D AvgEndPosition = Position + FVector2D{ ValueBasis, AvgValueOffset };
111   Если (i > 0)
113     Объявляет — FCanvasLineItem Line(StartPosition, EndPosition);
114     Вызывает Line.SetColor(FColor::White)
115     Вызывает Line.Draw(Canvas)
117     Объявляет — FCanvasLineItem AvgLine(AvgStartPosition, AvgEndPosition);
118     Вызывает AvgLine.SetColor(FColor::Blue)
119     Вызывает AvgLine.Draw(Canvas)
122   Записывает в StartPosition значение EndPosition
123   Записывает в AvgStartPosition значение AvgEndPosition
125   Записывает в MinValue значение FGenericPlatformMath::Min(MinValue, Unnormalized)
126   Записывает в MaxValue значение FGenericPlatformMath::Max(MaxValue, Unnormalized)
131 Объявляет — FCanvasTextItem TextItem(Position, FText(), FSlateFontInfo(UEngine::GetTinyFont(), 9), FLinearColor(0, 1, 0));
132 Записывает в TextItem.Text значение FText::FromString(FString::Printf(TEXT("%s [%.2f, %.2f]"), *Name.ToString(), MinRange, MaxRange))
133 Вызывает Canvas->DrawItem(TextItem)
135 Объявляет — const float Unnormalized = AvgValues[InsertIndex] * (MaxRange - MinRange) + MinRange;
136 Записывает в TextItem.Text значение FText::FromString(FString::Printf(TEXT("Avg: %.2f"), Unnormalized))
137 Обновляет TextItem.Position.Y операцией += с TextItem.DrawnSize.Y
138 Вызывает Canvas->DrawItem(TextItem)
140 Записывает в TextItem.Text значение FText::FromString(FString::Printf(TEXT("Max: %.2f"), MaxValue))
141 Обновляет TextItem.Position.Y операцией += с TextItem.DrawnSize.Y
142 Вызывает Canvas->DrawItem(TextItem)
144 Записывает в TextItem.Text значение FText::FromString(FString::Printf(TEXT("Min: %.2f"), MinValue))
145 Обновляет TextItem.Position.Y операцией += с TextItem.DrawnSize.Y
146 Вызывает Canvas->DrawItem(TextItem)
148 Если (RefValue != 0.0f)
150   Объявляет — const float NormalizedRefValue = FMath::Clamp((RefValue - MinRange) / (MaxRange - MinRange), 0.0f, 1.0f);
151   Объявляет — const float ValueOffset = NormalizedRefValue * Size.Y;
152   Объявляет — const FVector2D StartRefPosition{ Position.X, Position.Y + Size.Y - ValueOffset };
153   Объявляет — const FVector2D EndRefPosition{ Position.X + Size.X, Position.Y + Size.Y - ValueOffset };
154   Объявляет — FCanvasLineItem RefLine(StartRefPosition, EndRefPosition);
155   Вызывает RefLine.SetColor(FColor::Red)
156   Вызывает RefLine.Draw(Canvas)
158   Записывает в TextItem.Text значение FText::FromString(FString::Printf(TEXT("Ref: %.2f"), RefValue))
159   Обновляет TextItem.Position.Y операцией += с TextItem.DrawnSize.Y
160   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-462995"></a>

## UE::PixelStreaming::FDebugGraph::FDebugGraph

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.h, строка 13 · prototype

```
UE::PixelStreaming::FDebugGraph::FDebugGraph(FName InName,int InSamples,float InMinRange,float InMaxRange,float InRefValue=0.0f)
```

[Разбор связанной реализации](symbols-0463.md#sym-462990)

<a id="sym-462996"></a>

## UE::PixelStreaming::FDebugGraph::FDebugGraph

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.h, строка 14 · prototype

```
UE::PixelStreaming::FDebugGraph::FDebugGraph(const FDebugGraph & Other)
```

[Разбор связанной реализации](symbols-0463.md#sym-462991)

<a id="sym-462997"></a>

## UE::PixelStreaming::FDebugGraph::~FDebugGraph

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.h, строка 15 · prototype

```
UE::PixelStreaming::FDebugGraph::~FDebugGraph()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-462998"></a>

## UE::PixelStreaming::FDebugGraph::AddValue

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.h, строка 17 · prototype

```
void UE::PixelStreaming::FDebugGraph::AddValue(float InValue)
```

[Разбор связанной реализации](symbols-0463.md#sym-462992)

<a id="sym-462999"></a>

## UE::PixelStreaming::FDebugGraph::Draw

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.h, строка 18 · prototype

```
void UE::PixelStreaming::FDebugGraph::Draw(FCanvas * Canvas,FVector2D Position,FVector2D Size) const
```

[Разбор связанной реализации](symbols-0463.md#sym-462994)

<a id="sym-463000"></a>

## UE::PixelStreaming::FDebugGraph::AddValueInternal

Plugins/Media/PixelStreaming/Source/PixelStreaming/Private/DebugGraph.h, строка 21 · prototype

```
void UE::PixelStreaming::FDebugGraph::AddValueInternal(float InValue)
```

[Разбор связанной реализации](symbols-0463.md#sym-462993)

