# Записи 1845001–1846000

[По модулям](README.md) · [Предыдущий том](symbols-1845.md) · [Следующий том](symbols-1847.md)

<a id="sym-1845001"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath.h, строка 632 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845002"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath.h, строка 633 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetContextError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845003"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath.h, строка 634 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetDeviceStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845004"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath.h, строка 635 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetPageFaultInformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845005"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_Defines.h, строка 112 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(Version)
```

Текст тела в диапазоне Ctags · строки 112–114

```
113 Строка реализации — GFSDK_Aftermath_Version_API = 0x000021A // Version 2.26
```

<a id="sym-1845006"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_Defines.h, строка 123 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(Result)
```

Текст тела в диапазоне Ctags · строки 123–218

```
125 Строка реализации — GFSDK_Aftermath_Result_Success = 0x1,
128 Строка реализации — GFSDK_Aftermath_Result_NotAvailable = 0x2,
131 Строка реализации — GFSDK_Aftermath_Result_Fail = 0xBAD00000,
135 Строка реализации — GFSDK_Aftermath_Result_FAIL_VersionMismatch = GFSDK_Aftermath_Result_Fail | 1,
138 Строка реализации — GFSDK_Aftermath_Result_FAIL_NotInitialized = GFSDK_Aftermath_Result_Fail | 2,
142 Строка реализации — GFSDK_Aftermath_Result_FAIL_InvalidAdapter = GFSDK_Aftermath_Result_Fail | 3,
146 Строка реализации — GFSDK_Aftermath_Result_FAIL_InvalidParameter = GFSDK_Aftermath_Result_Fail | 4,
150 Строка реализации — GFSDK_Aftermath_Result_FAIL_Unknown = GFSDK_Aftermath_Result_Fail | 5,
153 Строка реализации — GFSDK_Aftermath_Result_FAIL_ApiError = GFSDK_Aftermath_Result_Fail | 6,
156 Строка реализации — GFSDK_Aftermath_Result_FAIL_NvApiIncompatible = GFSDK_Aftermath_Result_Fail | 7,
160 Строка реализации — GFSDK_Aftermath_Result_FAIL_GettingContextDataWithNewCommandList = GFSDK_Aftermath_Result_Fail | 8,
163 Строка реализации — GFSDK_Aftermath_Result_FAIL_AlreadyInitialized = GFSDK_Aftermath_Result_Fail | 9,
166 Строка реализации — GFSDK_Aftermath_Result_FAIL_D3DDebugLayerNotCompatible = GFSDK_Aftermath_Result_Fail | 10,
169 Строка реализации — GFSDK_Aftermath_Result_FAIL_DriverInitFailed = GFSDK_Aftermath_Result_Fail | 11,
172 Строка реализации — GFSDK_Aftermath_Result_FAIL_DriverVersionNotSupported = GFSDK_Aftermath_Result_Fail | 12,
175 Строка реализации — GFSDK_Aftermath_Result_FAIL_OutOfMemory = GFSDK_Aftermath_Result_Fail | 13,
178 Строка реализации — GFSDK_Aftermath_Result_FAIL_GetDataOnBundle = GFSDK_Aftermath_Result_Fail | 14,
182 Строка реализации — GFSDK_Aftermath_Result_FAIL_GetDataOnDeferredContext = GFSDK_Aftermath_Result_Fail | 15,
185 Строка реализации — GFSDK_Aftermath_Result_FAIL_FeatureNotEnabled = GFSDK_Aftermath_Result_Fail | 16,
188 Строка реализации — GFSDK_Aftermath_Result_FAIL_NoResourcesRegistered = GFSDK_Aftermath_Result_Fail | 17,
191 Строка реализации — GFSDK_Aftermath_Result_FAIL_ThisResourceNeverRegistered = GFSDK_Aftermath_Result_Fail | 18,
194 Строка реализации — GFSDK_Aftermath_Result_FAIL_NotSupportedInUWP = GFSDK_Aftermath_Result_Fail | 19,
197 Строка реализации — GFSDK_Aftermath_Result_FAIL_D3dDllNotSupported = GFSDK_Aftermath_Result_Fail | 20,
200 Строка реализации — GFSDK_Aftermath_Result_FAIL_D3dDllInterceptionNotSupported = GFSDK_Aftermath_Result_Fail | 21,
214 Строка реализации — GFSDK_Aftermath_Result_FAIL_Disabled = GFSDK_Aftermath_Result_Fail | 22,
217 Строка реализации — GFSDK_Aftermath_Result_FAIL_NotSupportedOnContext = GFSDK_Aftermath_Result_Fail | 23,
```

<a id="sym-1845007"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_Defines.h, строка 234 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(Context_Status)
```

Текст тела в диапазоне Ctags · строки 234–246

```
236 Строка реализации — GFSDK_Aftermath_Context_Status_NotStarted = 0,
239 Строка реализации — GFSDK_Aftermath_Context_Status_Executing,
242 Строка реализации — GFSDK_Aftermath_Context_Status_Finished,
245 Строка реализации — GFSDK_Aftermath_Context_Status_Invalid,
```

<a id="sym-1845008"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_Defines.h, строка 255 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(Device_Status)
```

Текст тела в диапазоне Ctags · строки 255–284

```
257 Строка реализации — GFSDK_Aftermath_Device_Status_Active = 0,
261 Строка реализации — GFSDK_Aftermath_Device_Status_Timeout,
264 Строка реализации — GFSDK_Aftermath_Device_Status_OutOfMemory,
267 Строка реализации — GFSDK_Aftermath_Device_Status_PageFault,
270 Строка реализации — GFSDK_Aftermath_Device_Status_Stopped,
273 Строка реализации — GFSDK_Aftermath_Device_Status_Reset,
277 Строка реализации — GFSDK_Aftermath_Device_Status_Unknown,
280 Строка реализации — GFSDK_Aftermath_Device_Status_DmaFault,
283 Строка реализации — GFSDK_Aftermath_Device_Status_DeviceRemovedNoGpuFault,
```

<a id="sym-1845009"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 151 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(GpuCrashDumpWatchedApiFlags)
```

Текст тела в диапазоне Ctags · строки 151–160

```
153 Строка реализации — GFSDK_Aftermath_GpuCrashDumpWatchedApiFlags_None = 0x0,
156 Строка реализации — GFSDK_Aftermath_GpuCrashDumpWatchedApiFlags_DX = 0x1,
159 Строка реализации — GFSDK_Aftermath_GpuCrashDumpWatchedApiFlags_Vulkan = 0x2,
```

<a id="sym-1845010"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 169 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(GpuCrashDumpFeatureFlags)
```

Текст тела в диапазоне Ctags · строки 169–180

```
171 Строка реализации — GFSDK_Aftermath_GpuCrashDumpFeatureFlags_Default = 0x0,
179 Строка реализации — GFSDK_Aftermath_GpuCrashDumpFeatureFlags_DeferDebugInfoCallbacks = 0x1,
```

<a id="sym-1845011"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 189 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(GpuCrashDumpDescriptionKey)
```

Текст тела в диапазоне Ctags · строки 189–200

```
191 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDescriptionKey_ApplicationName = 0x1,
194 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDescriptionKey_ApplicationVersion = 0x2,
199 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDescriptionKey_UserDefined = 0x10000,
```

<a id="sym-1845012"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 214 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(CrashDump_Status)
```

Текст тела в диапазоне Ctags · строки 214–238

```
216 Строка реализации — GFSDK_Aftermath_CrashDump_Status_NotStarted = 0,
220 Строка реализации — GFSDK_Aftermath_CrashDump_Status_CollectingData,
224 Строка реализации — GFSDK_Aftermath_CrashDump_Status_CollectingDataFailed,
228 Строка реализации — GFSDK_Aftermath_CrashDump_Status_InvokingCallback,
233 Строка реализации — GFSDK_Aftermath_CrashDump_Status_Finished,
237 Строка реализации — GFSDK_Aftermath_CrashDump_Status_Unknown,
```

<a id="sym-1845013"></a>

## GFSDK_Aftermath_EnableGpuCrashDumps

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 460 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_EnableGpuCrashDumps(GFSDK_Aftermath_Version apiVersion,uint32_t watchedApis,uint32_t flags,PFN_GFSDK_Aftermath_GpuCrashDumpCb gpuCrashDumpCb,PFN_GFSDK_Aftermath_ShaderDebugInfoCb shaderDebugInfoCb,PFN_GFSDK_Aftermath_GpuCrashDumpDescriptionCb descriptionCb,PFN_GFSDK_Aftermath_ResolveMarkerCb resolveMarkerCb,void * pUserData)
```

Комментарий исходника

```

GFSDK_Aftermath_EnableGpuCrashDumps
---------------------------------

apiVersion;
Must be set to 'GFSDK_Aftermath_Version_API'. Used for checking against
library version.

watchedApis;
Controls which graphics APIs to watch for crashes. A combination of
'GFSDK_Aftermath_GpuCrashDumpWatchedApiFlags'.

flags;
Controls GPU crash dump specific behavior. A combination of
'GFSDK_Aftermath_GpuCrashDumpFeatureFlags'.

gpuCrashDumpCb;
Callback function to be called when new GPU crash dump data is available.

NOTE: This callback is free-threaded, ensure the provided function is
thread-safe.

shaderDebugInfoCb;
Optional, can be NULL.

Callback function to be called when new shader debug information data is
available. Shader debug information generation needs to be enabled by
setting the corresponding feature flags:
* For DX: 'GFSDK_Aftermath_FeatureFlags_GenerateShaderDebugInfo'
* For Vulkan: 'VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_SHADER_DEBUG_INFO_BIT_NV'

NOTE: Shader debug information is only supported for DX12 (DXIL) and Vulkan
(SPIR-V) shaders.

NOTE: If not using 'GFSDK_Aftermath_GpuCrashDumpFeatureFlags_DeferDebugInfoCallbacks',
'shaderDebugInfoCb' will be invoked for every shader compilation by the
graphics driver, even if there will be never an invocation of 'gpuCrashDumpCb'.

NOTE: This callback is free-threaded, ensure the provided function is
thread-safe.

descriptionCb;
Optional, can be NULL.

Callback function that allows the application to provide additional
descriptive values to be include in crash dumps. This will be called before
'gpuCrashDumpCb'.

NOTE: This callback is free-threaded, ensure the provided function is
thread-safe.

resolveMarkerCb;
Optional, can be NULL.

Callback invoked during crash dump generation for event markers to allow the application
to update the marker payload. For zero-sized markers (set via 'GFSDK_Aftermath_SetEventMarker'
with 'markerDataSize = 0'), the application supplies the payload by calling the provided
'resolveMarker' functor with a pointer and size. For non-zero-sized markers, the application
may optionally replace the existing payload by calling 'resolveMarker'. If the functor is
not called, the existing payload is kept and stored.

The data passed to 'resolveMarker' is copied and managed internally; it does not need to remain
valid after the callback returns.

NOTE: This callback is only supported on R495 or later NVIDIA graphics drivers. If
the application is running on a system using an earlier driver version, it will
be ignored.

NOTE: This callback is free-threaded, ensure the provided function is thread-safe.

pUserData;
Optional, can be NULL.

User data pointer passed to the callbacks.

DESCRIPTION;
Device independent initialization call to enable Aftermath GPU crash dump
creation. This function must be called before any D3D or Vulkan device is
created by the application.

NOTE: This overrides any settings from an also active GPU crash dump monitor
for this process!
```

<a id="sym-1845014"></a>

## GFSDK_Aftermath_DisableGpuCrashDumps

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 480 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_DisableGpuCrashDumps()
```

Комментарий исходника

```

GFSDK_Aftermath_DisableGpuCrashDumps
---------------------------------

DESCRIPTION;
Device independent call to disable Aftermath GPU crash dump creation.
Re-enables settings from an also active GPU crash dump monitor for the
current process!
```

<a id="sym-1845015"></a>

## GFSDK_Aftermath_GetCrashDumpStatus

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 499 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GetCrashDumpStatus(GFSDK_Aftermath_CrashDump_Status * pOutStatus)
```

Комментарий исходника

```

GFSDK_Aftermath_GetCrashDumpStatus
---------------------------------

pOutStatus;
OUTPUT: Crash dump status.

DESCRIPTION;
If the application detects a potential crash  (i.e., device
removed/lost event), applications are expected to check the status of
the Aftermath crash dump generation progress. This function allows to
query the status of the GPU crash detection and the crash dump data
collection. For more details, see 'GFSDK_Aftermath_CrashDump_Status'
and the description of how to set up an application for GPU crash dump
collection at the beginning of this file.
```

<a id="sym-1845016"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 506 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_EnableGpuCrashDumps)
```

Комментарий исходника

```


Function pointer definitions - if dynamic loading is preferred.
```

<a id="sym-1845017"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 507 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_DisableGpuCrashDumps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845018"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDump.h, строка 508 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetCrashDumpStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845019"></a>

## GFSDK_Aftermath_SpirvCode::GFSDK_AFTERMATH_DECLARE_POINTER_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 112 · prototype

```
GFSDK_Aftermath_SpirvCode::GFSDK_AFTERMATH_DECLARE_POINTER_MEMBER(const void *,pData)
```

[Одноимённые определения макроса](macros.md#macro-586)

<a id="sym-1845020"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 124 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(GraphicsApi)
```

Текст тела в диапазоне Ctags · строки 124–133

```
125 Строка реализации — GFSDK_Aftermath_GraphicsApi_Unknown = 0,
126 Строка реализации — GFSDK_Aftermath_GraphicsApi_D3D_10_0 = 1,
127 Строка реализации — GFSDK_Aftermath_GraphicsApi_D3D_10_1 = 2,
128 Строка реализации — GFSDK_Aftermath_GraphicsApi_D3D_11_0 = 3,
129 Строка реализации — GFSDK_Aftermath_GraphicsApi_D3D_11_1 = 4,
130 Строка реализации — GFSDK_Aftermath_GraphicsApi_D3D_11_2 = 5,
131 Строка реализации — GFSDK_Aftermath_GraphicsApi_D3D_12_0 = 6,
132 Строка реализации — GFSDK_Aftermath_GraphicsApi_Vulkan = 7,
```

<a id="sym-1845021"></a>

## GFSDK_Aftermath_GpuCrashDump_DeviceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 161 · prototype

```
GFSDK_Aftermath_GpuCrashDump_DeviceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER(adapterReset)
```

[Одноимённые определения макроса](macros.md#macro-583)

<a id="sym-1845022"></a>

## GFSDK_Aftermath_GpuCrashDump_DeviceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 162 · prototype

```
GFSDK_Aftermath_GpuCrashDump_DeviceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER(engineReset)
```

[Одноимённые определения макроса](macros.md#macro-583)

<a id="sym-1845023"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 203 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(FaultType)
```

Текст тела в диапазоне Ctags · строки 203–207

```
204 Строка реализации — GFSDK_Aftermath_FaultType_Unknown = 0,
205 Строка реализации — GFSDK_Aftermath_FaultType_AddressTranslationError,
206 Строка реализации — GFSDK_Aftermath_FaultType_IllegalAccessError,
```

<a id="sym-1845024"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 216 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(AccessType)
```

Текст тела в диапазоне Ctags · строки 216–221

```
217 Строка реализации — GFSDK_Aftermath_AccessType_Unknown = 0,
218 Строка реализации — GFSDK_Aftermath_AccessType_Read,
219 Строка реализации — GFSDK_Aftermath_AccessType_Write,
220 Строка реализации — GFSDK_Aftermath_AccessType_Atomic,
```

<a id="sym-1845025"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 230 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(Engine)
```

Текст тела в диапазоне Ctags · строки 230–239

```
231 Строка реализации — GFSDK_Aftermath_Engine_Unknown = 0,
232 Строка реализации — GFSDK_Aftermath_Engine_Graphics,
233 Строка реализации — GFSDK_Aftermath_Engine_GraphicsCompute,
234 Строка реализации — GFSDK_Aftermath_Engine_Display,
235 Строка реализации — GFSDK_Aftermath_Engine_CopyEngine,
236 Строка реализации — GFSDK_Aftermath_Engine_VideoDecoder,
237 Строка реализации — GFSDK_Aftermath_Engine_VideoEncoder,
238 Строка реализации — GFSDK_Aftermath_Engine_Other,
```

<a id="sym-1845026"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 248 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(Client)
```

Текст тела в диапазоне Ctags · строки 248–263

```
249 Строка реализации — GFSDK_Aftermath_Client_Unknown = 0,
250 Строка реализации — GFSDK_Aftermath_Client_HostInterface,
251 Строка реализации — GFSDK_Aftermath_Client_FrontEnd,
252 Строка реализации — GFSDK_Aftermath_Client_PrimitiveDistributor,
253 Строка реализации — GFSDK_Aftermath_Client_GraphicsProcessingCluster,
254 Строка реализации — GFSDK_Aftermath_Client_PolymorphEngine,
255 Строка реализации — GFSDK_Aftermath_Client_RasterEngine,
256 Строка реализации — GFSDK_Aftermath_Client_Rasterizer2D,
257 Строка реализации — GFSDK_Aftermath_Client_RenderOutputUnit,
258 Строка реализации — GFSDK_Aftermath_Client_TextureProcessingCluster,
259 Строка реализации — GFSDK_Aftermath_Client_CopyEngine,
260 Строка реализации — GFSDK_Aftermath_Client_VideoDecoder,
261 Строка реализации — GFSDK_Aftermath_Client_VideoEncoder,
262 Строка реализации — GFSDK_Aftermath_Client_Other,
```

<a id="sym-1845027"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 272 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(ResourceResidency)
```

Текст тела в диапазоне Ctags · строки 272–278

```
273 Строка реализации — GFSDK_Aftermath_ResourceResidency_Unknown = 0,
274 Строка реализации — GFSDK_Aftermath_ResourceResidency_FullyResident,
275 Строка реализации — GFSDK_Aftermath_ResourceResidency_Evicted,       // DX12 only
276 Строка реализации — GFSDK_Aftermath_ResourceResidency_MemoryFreed,   // Vulkan only
277 Строка реализации — GFSDK_Aftermath_ResourceResidency_MemoryUnbound, // Vulkan only
```

<a id="sym-1845028"></a>

## GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 320 · prototype

```
GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER(bIsBufferHeap)
```

[Одноимённые определения макроса](macros.md#macro-583)

<a id="sym-1845029"></a>

## GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 321 · prototype

```
GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER(bIsStaticTextureHeap)
```

[Одноимённые определения макроса](macros.md#macro-583)

<a id="sym-1845030"></a>

## GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 322 · prototype

```
GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER(bIsRenderTargetOrDepthStencilViewHeap)
```

[Одноимённые определения макроса](macros.md#macro-583)

<a id="sym-1845031"></a>

## GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 323 · prototype

```
GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER(bPlacedResource)
```

[Одноимённые определения макроса](macros.md#macro-583)

<a id="sym-1845032"></a>

## GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 325 · prototype

```
GFSDK_Aftermath_GpuCrashDump_ResourceInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER(bWasDestroyed)
```

[Одноимённые определения макроса](macros.md#macro-583)

<a id="sym-1845033"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 337 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(ShaderType)
```

Текст тела в диапазоне Ctags · строки 337–357

```
338 Строка реализации — GFSDK_Aftermath_ShaderType_Unknown = 0,
339 Строка реализации — GFSDK_Aftermath_ShaderType_Vertex,
340 Строка реализации — GFSDK_Aftermath_ShaderType_Tessellation_Control,
341 Строка реализации — GFSDK_Aftermath_ShaderType_Hull = GFSDK_Aftermath_ShaderType_Tessellation_Control,
342 Строка реализации — GFSDK_Aftermath_ShaderType_Tessellation_Evaluation,
343 Строка реализации — GFSDK_Aftermath_ShaderType_Domain = GFSDK_Aftermath_ShaderType_Tessellation_Evaluation,
344 Строка реализации — GFSDK_Aftermath_ShaderType_Geometry,
345 Строка реализации — GFSDK_Aftermath_ShaderType_Fragment,
346 Строка реализации — GFSDK_Aftermath_ShaderType_Pixel = GFSDK_Aftermath_ShaderType_Fragment,
347 Строка реализации — GFSDK_Aftermath_ShaderType_Compute,
348 Строка реализации — GFSDK_Aftermath_ShaderType_RayTracing_RayGeneration,
349 Строка реализации — GFSDK_Aftermath_ShaderType_RayTracing_Miss,
350 Строка реализации — GFSDK_Aftermath_ShaderType_RayTracing_Intersection,
351 Строка реализации — GFSDK_Aftermath_ShaderType_RayTracing_AnyHit,
352 Строка реализации — GFSDK_Aftermath_ShaderType_RayTracing_ClosestHit,
353 Строка реализации — GFSDK_Aftermath_ShaderType_RayTracing_Callable,
354 Строка реализации — GFSDK_Aftermath_ShaderType_RayTracing_Internal,
355 Строка реализации — GFSDK_Aftermath_ShaderType_Mesh,
356 Строка реализации — GFSDK_Aftermath_ShaderType_Task,
```

<a id="sym-1845034"></a>

## GFSDK_Aftermath_GpuCrashDump_ShaderInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 372 · prototype

```
GFSDK_Aftermath_GpuCrashDump_ShaderInfo::GFSDK_AFTERMATH_DECLARE_BOOLEAN_MEMBER(isInternal)
```

[Одноимённые определения макроса](macros.md#macro-583)

<a id="sym-1845035"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 383 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(Context_Type)
```

Текст тела в диапазоне Ctags · строки 383–388

```
384 Строка реализации — GFSDK_Aftermath_Context_Type_Invalid = 0,
385 Строка реализации — GFSDK_Aftermath_Context_Type_Immediate,
386 Строка реализации — GFSDK_Aftermath_Context_Type_CommandList,
387 Строка реализации — GFSDK_Aftermath_Context_Type_Bundle,
388 Строка реализации — GFSDK_Aftermath_Context_Type_CommandQueue
```

<a id="sym-1845036"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 397 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(EventMarkerDataOwnership)
```

Текст тела в диапазоне Ctags · строки 397–403

```
399 Строка реализации — GFSDK_Aftermath_EventMarkerDataOwnership_User = 0,
402 Строка реализации — GFSDK_Aftermath_EventMarkerDataOwnership_Decoder,
```

<a id="sym-1845037"></a>

## GFSDK_Aftermath_GpuCrashDump_EventMarkerInfo::GFSDK_AFTERMATH_DECLARE_POINTER_MEMBER

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 424 · prototype

```
GFSDK_Aftermath_GpuCrashDump_EventMarkerInfo::GFSDK_AFTERMATH_DECLARE_POINTER_MEMBER(const void *,markerData)
```

[Одноимённые определения макроса](macros.md#macro-586)

<a id="sym-1845038"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 437 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(GpuCrashDumpDecoderFlags)
```

Текст тела в диапазоне Ctags · строки 437–484

```
439 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_BASE_INFO = 0x1,
442 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_DEVICE_INFO = 0x2,
445 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_OS_INFO = 0x4,
448 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_DISPLAY_DRIVER_INFO = 0x8,
451 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_GPU_INFO = 0x10,
454 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_PAGE_FAULT_INFO = 0x20,
457 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_SHADER_INFO = 0x40,
460 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_WARP_STATE_INFO = 0x80,
465 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_SHADER_MAPPING_INFO = 0x100,
468 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_EVENT_MARKER_INFO = 0x200,
471 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_CALL_STACK_INFO = 0x400,
474 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_DESCRIPTION_INFO = 0x800,
477 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_FAULTED_WARP_INFO = 0x1000,
480 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_FINGERPRINT_INFO = 0x2000,
483 Строка реализации — GFSDK_Aftermath_GpuCrashDumpDecoderFlags_ALL_INFO = 0x3FFF,
```

<a id="sym-1845039"></a>

## GFSDK_AFTERMATH_DECLARE_ENUM

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 494 · function

```
GFSDK_AFTERMATH_DECLARE_ENUM(GpuCrashDumpFormatterFlags)
```

Текст тела в диапазоне Ctags · строки 494–503

```
496 Строка реализации — GFSDK_Aftermath_GpuCrashDumpFormatterFlags_NONE = 0x0,
499 Строка реализации — GFSDK_Aftermath_GpuCrashDumpFormatterFlags_CONDENSED_OUTPUT = 0x1,
502 Строка реализации — GFSDK_Aftermath_GpuCrashDumpFormatterFlags_UTF8_OUTPUT = 0x2,
```

<a id="sym-1845040"></a>

## GFSDK_AFTERMATH_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 512 · prototype

```
GFSDK_AFTERMATH_DECLARE_HANDLE(GFSDK_Aftermath_GpuCrashDump_Decoder)
```

[Одноимённые определения макроса](macros.md#macro-585)

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_Decoder
---------------------------------

GPU crash dump decoder handle.
```

<a id="sym-1845041"></a>

## GFSDK_Aftermath_GpuCrashDump_CreateDecoder

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 581 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_CreateDecoder(GFSDK_Aftermath_Version apiVersion,const void * pGpuCrashDump,const uint32_t gpuCrashDumpSize,GFSDK_Aftermath_GpuCrashDump_Decoder * pDecoder)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_CreateDecoder
---------------------------------

apiVersion;
Must be set to 'GFSDK_Aftermath_Version_API'. Used for checking against
library version.

pGpuCrashDump;
Pointer to GPU crash dump data captured in a 'GFSDK_Aftermath_GpuCrashDumpCb'
callback.

gpuCrashDumpSize;
Size of GPU crash dump data in bytes.

pDecoder;
Pointer to receive the created decoder handle.
On success, the caller owns the handle and must destroy it using
'GFSDK_Aftermath_GpuCrashDump_DestroyDecoder'.

DESCRIPTION;
Create a decoder object that can be used to query information about the
provided GPU crash dump.
```

<a id="sym-1845042"></a>

## GFSDK_Aftermath_GpuCrashDump_DestroyDecoder

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 599 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_DestroyDecoder(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_DestroyDecoder
---------------------------------

decoder;
The decoder handle to be destroyed. After this call returns, the handle
becomes invalid and must not be used.

DESCRIPTION;
Free any data related to the passed in GPU crash dump decoder object.
```

<a id="sym-1845043"></a>

## GFSDK_Aftermath_GpuCrashDump_GetBaseInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 617 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetBaseInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,GFSDK_Aftermath_GpuCrashDump_BaseInfo * pBaseInfo)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetBaseInfo
---------------------------------

decoder;
A valid decoder handle.

pBaseInfo;
Pointer to data structure owned by the caller that is filled in with
information from the GPU crash dump.

DESCRIPTION;
Query basic information from the GPU crash dump.
```

<a id="sym-1845044"></a>

## GFSDK_Aftermath_GpuCrashDump_GetDescriptionSize

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 639 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetDescriptionSize(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,const uint32_t key,uint32_t * pValueSize)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetDescriptionSize
---------------------------------

decoder;
A valid decoder handle.

key;
What value to query from the description section.

pValueSize;
Populated with the size of the value in bytes (including 0-termination
of the string).

DESCRIPTION;
Query the size of a description value from the GPU crash dump.
```

<a id="sym-1845045"></a>

## GFSDK_Aftermath_GpuCrashDump_GetDescription

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 664 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetDescription(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,const uint32_t key,const uint32_t valueBufferSize,char * pValue)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetDescription
---------------------------------

decoder;
A valid decoder handle.

key;
What value to query from the description section.

valueBufferSize;
Size in bytes of the caller allocated results buffer 'pValue'.

pValue;
Caller allocated results buffer.

DESCRIPTION;
Query description value from the GPU crash dump.
```

<a id="sym-1845046"></a>

## GFSDK_Aftermath_GpuCrashDump_GetDeviceInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 685 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetDeviceInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,GFSDK_Aftermath_GpuCrashDump_DeviceInfo * pDeviceInfo)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetDeviceInfo
---------------------------------

decoder;
A valid decoder handle.

pDeviceInfo;
Pointer to data structure owned by the caller that is filled in with
information from the GPU crash dump.

DESCRIPTION;
Query device state information from the GPU crash dump.
```

<a id="sym-1845047"></a>

## GFSDK_Aftermath_GpuCrashDump_GetSystemInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 704 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetSystemInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,GFSDK_Aftermath_GpuCrashDump_SystemInfo * pSystemInfo)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetSystemInfo
---------------------------------

decoder;
A valid decoder handle.

pSystemInfo;
Pointer to data structure owned by the caller that is filled in with
information from the GPU crash dump.

DESCRIPTION;
Query system information (OS, display driver) from the GPU crash dump.
```

<a id="sym-1845048"></a>

## GFSDK_Aftermath_GpuCrashDump_GetGpuInfoCount

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 722 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetGpuInfoCount(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,uint32_t * pGpuCount)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetGpuInfoCount
---------------------------------

decoder;
A valid decoder handle.

pGpuCount;
Populated with the number of GPU entries from the GPU crash dump.

DESCRIPTION;
Query number of GPU entries from the GPU crash dump.
```

<a id="sym-1845049"></a>

## GFSDK_Aftermath_GpuCrashDump_GetGpuInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 744 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetGpuInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,const uint32_t gpuInfoBufferCount,GFSDK_Aftermath_GpuCrashDump_GpuInfo * pGpuInfo)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetGpuInfo
---------------------------------

decoder;
A valid decoder handle.

gpuInfoBufferCount;
Number of elements in caller allocated array passed in 'pGpuInfo'.

pGpuInfo;
Pointer to caller allocated array of 'GFSDK_Aftermath_GpuCrashDump_GpuInfo'
that is filled in with information from the GPU crash dump.

DESCRIPTION;
Query information about the GPUs from the GPU crash dump.
```

<a id="sym-1845050"></a>

## GFSDK_Aftermath_GpuCrashDump_GetPageFaultInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 764 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetPageFaultInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,GFSDK_Aftermath_GpuCrashDump_PageFaultInfo * pPageFaultInfo)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetPageFaultInfo
---------------------------------

decoder;
A valid decoder handle.

pPageFaultInfo;
Pointer to data structure owned by the caller that is filled in with
information from the GPU crash dump.

DESCRIPTION;
Query page fault information from a GPU crash dump.
```

<a id="sym-1845051"></a>

## GFSDK_Aftermath_GpuCrashDump_GetPageFaultResourceInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 787 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetPageFaultResourceInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,const uint32_t resourceInfoCount,GFSDK_Aftermath_GpuCrashDump_ResourceInfo * pResourceInfo)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetPageFaultResourceInfo
---------------------------------

decoder;
A valid decoder handle.

resourceInfoCount;
Number of elements in caller allocated array passed in 'pResourceInfo'.

pResourceInfo;
Pointer to caller allocated array of 'GFSDK_Aftermath_GpuCrashDump_ResourceInfo'
that is filled in with information from the GPU crash dump.

DESCRIPTION;
Query resource information about the page fault from the GPU crash dump.
The resource info count can be queried by calling 'GFSDK_Aftermath_GpuCrashDump_GetPageFaultInfo'.
```

<a id="sym-1845052"></a>

## GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfoCount

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 806 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfoCount(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,uint32_t * pShaderCount)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfoCount
---------------------------------

decoder;
A valid decoder handle.

pShaderCount;
Populated with the number of active shaders from the GPU crash dump.

DESCRIPTION;
Query the number of active shaders from the GPU crash dump.
```

<a id="sym-1845053"></a>

## GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 828 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,const uint32_t shaderInfoBufferCount,GFSDK_Aftermath_GpuCrashDump_ShaderInfo * pShaderInfo)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfo
---------------------------------

decoder;
A valid decoder handle.

shaderInfoBufferCount;
Number of elements in caller allocated array passed in 'pShaderInfo'.

pShaderInfo;
Pointer to caller allocated array of'GFSDK_Aftermath_GpuCrashDump_ShaderInfo'
that is filled in with information from the GPU crash dump.

DESCRIPTION;
Query information about active shaders from the GPU crash dump.
```

<a id="sym-1845054"></a>

## GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfoCount

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 848 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfoCount(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,uint32_t * pMarkerCount)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfoCount
---------------------------------

decoder;
A valid decoder handle.

pMarkerCount;
Populated with the number of event markers from the GPU crash dump.

DESCRIPTION;
Query the number of DX event markers or Vulkan checkpoint markers from
the GPU crash dump.
```

<a id="sym-1845055"></a>

## GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 872 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,const uint32_t markerInfoBufferCount,GFSDK_Aftermath_GpuCrashDump_EventMarkerInfo * pMarkerInfo)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfo
---------------------------------

decoder;
A valid decoder handle.

markerInfoBufferCount;
Number of elements in caller allocated array passed in 'pMarkerInfo'.

pMarkerInfo;
Pointer to caller allocated array of
'GFSDK_Aftermath_GpuCrashDump_EventMarkerInfo' that is filled in with
information from the GPU crash dump.

DESCRIPTION;
Query information about DX event markers or Vulkan checkpoint markers
from the GPU crash dump.
```

<a id="sym-1845056"></a>

## GFSDK_Aftermath_GpuCrashDump_GenerateJSON

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1046 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GenerateJSON(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,uint32_t decoderFlags,uint32_t formatFlags,PFN_GFSDK_Aftermath_ShaderDebugInfoLookupCb shaderDebugInfoLookupCb,PFN_GFSDK_Aftermath_ShaderLookupCb shaderLookupCb,PFN_GFSDK_Aftermath_ShaderSourceDebugInfoLookupCb shaderSourceDebugInfoLookupCb,void * pUserData,uint32_t * pJsonSize)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GenerateJSON
---------------------------------

decoder;
A valid decoder object.

decoderFlags;
Flags that define what information to include in the decoding. Bitwise OR of
any of the flags defined in 'GFSDK_Aftermath_GpuCrashDumpDecoderFlags'.

formatFlags;
Flags controlling the formatting. Bitwise OR of any of the flags defined in
'GFSDK_Aftermath_GpuCrashDumpFormatterFlags'.

shaderDebugInfoLookupCb;
Callback used by the decoder to query shader debug information for mapping
shader addresses to source or intermediate assembly line.

Optional, can be NULL.

Used when 'GFSDK_Aftermath_GpuCrashDumpDecoderFlags_SHADER_MAPPING_INFO' is
set in 'decoderFlags'.

shaderLookupCb;
Callback used by the decoder to query shader information for mapping shader
addresses to shader intermediate assembly (DXIL/SPIR-V) or source.

Optional, can be NULL.

Used when 'GFSDK_Aftermath_GpuCrashDumpDecoderFlags_SHADER_MAPPING_INFO' is
set in 'decoderFlags'.

shaderSourceDebugInfoLookupCb;
Callback used by the decoder to query high-level shader debug information for
mapping shader addresses to shader source, if the shaders used by the
application are stripped of debug information. This lookup is done by the
shader's DebugName, a unique identifier of the source debug information.

Optional, can be NULL.

Used when 'GFSDK_Aftermath_GpuCrashDumpDecoderFlags_SHADER_MAPPING_INFO' is
set in 'decoderFlags'.

For DXIL shaders DebugName is generated by the dxc compiler and is defined here:
https://github.com/microsoft/DirectXShaderCompiler/blob/master/docs/SourceLevelDebuggingHLSL.rst#using-debug-names.

The following variants of generating source shader debug information for DXIL shaders
are supported:

1) Compile and use a full shader blob

Compile the shaders with the debug information. Use the full (i.e.,
not stripped) shader binary when running the application and make it
accessible through shaderLookupCb. In this case there is no need to
provide 'shaderSourceDebugInfoLookupCb'.

Compilation example:

dxc -Zi [..] -Fo shader.bin shader.hlsl

2) Compile and strip

Compile the shaders with debug information and then strip off the debug
information. Use the stripped shader binary data when running the
application.  Make the stripped shader binary data accessible through
shaderLookupCb.  In addition, make the non-stripped shader binary data
accessible through 'shaderSourceDebugInfoLookupCb'.

Compilation example:

dxc -Zi [..] -Fo full_shader.bin shader.hlsl
dxc -dumpbin -Qstrip_debug -Fo shader.bin full_shader.bin

The shader's DebugName required for implementing the
'shaderSourceDebugInfoLookupCb' may be extracted from the stripped or the
non-stripped shader binary data with 'GFSDK_Aftermath_GetShaderDebugName'.

3) Compile with separate debug information (and auto-generated debug data file name)

Compile the shaders with debug information and instruct the compiler to store
the debug meta data in a separate shader debug information file. The name of
the file generated by the compiler will match the DebugName of the shader.
Make the shader binary data accessible through 'shaderLookupCb'. In addition, make
the data from the compiler generated shader debug data file accessible through
'shaderSourceDebugInfoLookupCb'.

Compilation example:

dxc -Zi [..] -Fo shader.bin -Fd debugInfo\ shader.hlsl

The debug data file generated by the compiler does not contain any reference to
the shader's DebugName. It is the responsibility of the user providing the
'shaderSourceDebugInfoLookupCb' callback to implement a solution to lookup the
debug data based on the name of the generated debug data file.

4) Compile with separate debug information (and user-defined debug data file name)

Compile the shaders with debug information and instruct the compiler to
store the debug meta data in a separate shader debug information file. The
name of the file is freely chosen by the user. Make the shader binary
data accessible through 'shaderLookupCb'. In addition, make the data from
the compiler generated shader debug data file accessible through
'shaderSourceDebugInfoLookupCb'.

Compilation example:

dxc -Zi [..] -Fo shader.bin -Fd debugInfo\shader.dbg shader.hlsl

The debug data file generated by the compiler does not contain any
reference to the shader's DebugName. It is the responsibility of the
user providing the 'shaderSourceDebugInfoLookupCb' callback to
implement a solution that performs the lookup of the debug data
based on a mapping between the shader's DebugName and the debug data
file's name that was chosen for the compilation. The shader's
DebugName may be extracted from the shader binary data with
'GFSDK_Aftermath_GetShaderDebugName'.

For SPIR-V shaders the Aftermath SDK provides support for the following variants of
generating source shader debug information:

1) Compile and use a full shader blob

Compile the shaders with debug information. Use the full (i.e., not
stripped) shader binary when running the application and make it
accessible through 'shaderLookupCb'. In this case there is no need
to provide 'shaderSourceDebugInfoLookupCb'.

Compilation example using Vulkan SDK toolchain:

glslangValidator -V -g -o ./full/shader.spv shader.vert

Compilation example using the DirectX Shader Compiler:

dxc -spirv -Zi [..] -Fo shader.spv shader.hlsl

2) Compile and strip

Compile the shaders with debug information and then strip off the debug
information. Use the stripped shader binary data when running the
application. Make the stripped shader binary data accessible through
'shaderLookupCb'. In addition, make the non-stripped shader binary data
accessible through 'shaderSourceDebugInfoLookupCb'.

Compilation example using Vulkan SDK toolchain:

glslangValidator -V -g -o ./full/shader.spv shader.vert
spirv-remap --map all --strip-all --input full/shader.spv --output ./stripped/

Compilation example using the DirectX Shader Compiler:

dxc -spirv -Zi [..] -Fo ./full/shader.spv shader.hlsl
spirv-remap --map all --strip-all --input full/shader.spv --output ./stripped/

Then pass the content of ./full/shader.spv and ./stripped/shader.spv to
'GFSDK_Aftermath_GetShaderDebugNameSpirv' to generate the debug name to use with
'shaderSourceDebugInfoLookupCb'.

pUserData;
User data made available in callbacks.

pJsonSize;
Populated with the size of the generated JSON data in bytes.

DESCRIPTION;
Decode the GPU crash dump to JSON format. The decoded JSON can be later
queried by calling 'GFSDK_Aftermath_GpuCrashDump_GetJSON'.
```

<a id="sym-1845057"></a>

## GFSDK_Aftermath_GpuCrashDump_GetJSON

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1074 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_GetJSON(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,const uint32_t jsonBufferSize,char * pJson)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_GetJSON
---------------------------------

decoder;
A valid decoder object.

jsonBufferSize;
The size of the caller allocated buffer for the JSON data in bytes.

pJson;
Caller allocated buffer populated with the JSON data (0-terminated string).

DESCRIPTION;
Copy the JSON generated by the last call to 'GFSDK_Aftermath_GpuCrashDump_GenerateJSON'
into a caller provided buffer.
```

<a id="sym-1845058"></a>

## GFSDK_Aftermath_GetShaderDebugInfoIdentifier

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1104 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GetShaderDebugInfoIdentifier(GFSDK_Aftermath_Version apiVersion,const void * pShaderDebugInfo,const uint32_t shaderDebugInfoSize,GFSDK_Aftermath_ShaderDebugInfoIdentifier * pIdentifier)
```

Комментарий исходника

```

GFSDK_Aftermath_GetShaderDebugInfoIdentifier
---------------------------------

apiVersion;
Must be set to 'GFSDK_Aftermath_Version_API'. Used for checking against
library version.

pShaderDebugInfo;
Pointer to shader debug information data captured in a
'GFSDK_Aftermath_ShaderDebugInfoCb' callback.

shaderDebugInfoSize;
Size in bytes of the shader debug information data.

pIdentifier;
Pointer to a 'GFSDK_Aftermath_ShaderDebugInfoIdentifier' structure that will
receive the result.

DESCRIPTION;
Read the shader debug information identifier from shader debug information.
The shader debug information identifier is required when implementing the
'GFSDK_Aftermath_ShaderDebugInfoLookupCb' callback.
```

<a id="sym-1845059"></a>

## GFSDK_Aftermath_GetShaderHash

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1134 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GetShaderHash(GFSDK_Aftermath_Version apiVersion,const D3D12_SHADER_BYTECODE * pShader,GFSDK_Aftermath_ShaderBinaryHash * pShaderHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845060"></a>

## GFSDK_Aftermath_GetShaderHashSpirv

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1164 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GetShaderHashSpirv(GFSDK_Aftermath_Version apiVersion,const GFSDK_Aftermath_SpirvCode * pShader,GFSDK_Aftermath_ShaderBinaryHash * pShaderHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845061"></a>

## GFSDK_Aftermath_GetShaderDebugName

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1194 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GetShaderDebugName(GFSDK_Aftermath_Version apiVersion,const D3D12_SHADER_BYTECODE * pShader,GFSDK_Aftermath_ShaderDebugName * pShaderDebugName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845062"></a>

## GFSDK_Aftermath_GetShaderDebugNameSpirv

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1229 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GetShaderDebugNameSpirv(GFSDK_Aftermath_Version apiVersion,const GFSDK_Aftermath_SpirvCode * pShader,const GFSDK_Aftermath_SpirvCode * pStrippedShader,GFSDK_Aftermath_ShaderDebugName * pShaderDebugName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845063"></a>

## GFSDK_Aftermath_GetShaderHashForShaderInfo

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1258 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GetShaderHashForShaderInfo(const GFSDK_Aftermath_GpuCrashDump_Decoder decoder,const GFSDK_Aftermath_GpuCrashDump_ShaderInfo * pShaderInfo,GFSDK_Aftermath_ShaderBinaryHash * pShaderHash)
```

Комментарий исходника

```

GFSDK_Aftermath_GetShaderHashForShaderInfo
---------------------------------

decoder;
A valid decoder object.

pShaderInfo;
Pointer to 'GFSDK_Aftermath_GpuCrashDump_ShaderInfo' for which to generate
the 'GFSDK_Aftermath_ShaderBinaryHash'.

pShaderHash;
Pointer to a 'GFSDK_Aftermath_ShaderBinaryHash' structure that will receive
the computed shader hash.

DESCRIPTION;
Computes a shader hash for the provided shader info. This is, for example,
useful for matching against the 'GFSDK_Aftermath_ShaderBinaryHash' values
calculated for shader binaries using 'GFSDK_Aftermath_GetShaderHash' or
'GFSDK_Aftermath_GetShaderHashSpirv'.
```

<a id="sym-1845064"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1269 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_CreateDecoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845065"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1270 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_DestroyDecoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845066"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1271 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetBaseInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845067"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1272 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetDescriptionSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845068"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1273 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetDescription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845069"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1274 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetDeviceInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845070"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1275 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetSystemInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845071"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1276 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetGpuInfoCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845072"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1277 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetGpuInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845073"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1278 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetPageFaultInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845074"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1279 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetPageFaultResourceInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845075"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1280 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfoCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845076"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1281 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845077"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1282 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfoCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845078"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1283 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845079"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1284 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GenerateJSON)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845080"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1285 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_GetJSON)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845081"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1286 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetShaderDebugInfoIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845082"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1287 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetShaderHashForShaderInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845083"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1289 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetShaderHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845084"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1293 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetShaderHashSpirv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845085"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpDecoding.h, строка 1294 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GetShaderDebugNameSpirv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845086"></a>

## GFSDK_AFTERMATH_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 69 · prototype

```
GFSDK_AFTERMATH_DECLARE_HANDLE(GFSDK_Aftermath_GpuCrashDump_Editor)
```

[Одноимённые определения макроса](macros.md#macro-585)

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_Editor
---------------------------------

GPU crash dump editor handle.

This type represents a modifiable GPU crash dump. After creation, it allows
the modification of various fields within the crash dump.
```

<a id="sym-1845087"></a>

## GFSDK_Aftermath_GpuCrashDump_CreateEditor

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 98 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_CreateEditor(GFSDK_Aftermath_Version apiVersion,const void * pGpuCrashDump,const uint32_t gpuCrashDumpSize,GFSDK_Aftermath_GpuCrashDump_Editor * pEditor)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_CreateEditor
---------------------------------

apiVersion;
Must be set to GFSDK_Aftermath_Version_API. Used for checking against
library version.

pGpuCrashDump;
Pointer to GPU crash dump data captured in a 'GFSDK_Aftermath_GpuCrashDumpCb'
callback.

gpuCrashDumpSize;
Size of GPU crash dump data in bytes.

pEditor;
Pointer to receive the created editor handle.
On success, the caller owns the handle and must destroy it using
'GFSDK_Aftermath_GpuCrashDump_DestroyEditor'.

DESCRIPTION;
Create a GPU crash dump editor object from raw crash dump data.
The editor will have its own independent copy of the crash dump data.
The editor object is owned by the caller and must be destroyed using
'GFSDK_Aftermath_GpuCrashDump_DestroyEditor'.
```

<a id="sym-1845088"></a>

## GFSDK_Aftermath_GpuCrashDump_DestroyEditor

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 116 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDump_DestroyEditor(const GFSDK_Aftermath_GpuCrashDump_Editor editor)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDump_DestroyEditor
---------------------------------

editor;
The editor handle to be destroyed. After this call returns, the handle
becomes invalid and must not be used.

DESCRIPTION;
Destroys a GPU crash dump editor object and frees its resources.
```

<a id="sym-1845089"></a>

## GFSDK_Aftermath_GpuCrashDumpEditor_ResolveEventMarkers

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 152 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDumpEditor_ResolveEventMarkers(const GFSDK_Aftermath_GpuCrashDump_Editor editor,PFN_GFSDK_Aftermath_ResolveMarkerCb resolveMarkerCb,void * pUserData)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDumpEditor_ResolveEventMarkers
---------------------------------

editor;
A valid editor handle.

resolveMarkerCb;
Callback function to resolve event marker data.
Called once for every event marker in the crash dump.

pUserData;
User data passed to the callback.

DESCRIPTION;
Allows for manipulating event marker data using additional application knowledge
not available at crash dump generation time. This function will modify the crash
dump data held by the editor.

NOTE: For resolved markers, the pointer value is preserved for zero-sized payloads.
For non-zero-sized payloads, the data is fully preserved (when resolved via the callback),
but the stored pointer value may refer to an internal buffer. This consistent behavior
applies during post-generation resolution.

NOTE: During driver-side crash dump generation, individual event marker payloads may be
truncated to 1024 bytes. Post-generation editing via this API does not impose an additional
size limit; the payload provided via 'resolveMarker' is embedded into the edited crash dump.
To avoid truncation at generation time, prefer application-managed markers by setting
'markerDataSize = 0' in 'GFSDK_Aftermath_SetEventMarker'.

Threading requirement: The provided 'resolveMarker' functor must be invoked from the same
thread and before the callback returns.
```

<a id="sym-1845090"></a>

## GFSDK_Aftermath_GpuCrashDumpEditor_AddDescription

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 180 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDumpEditor_AddDescription(const GFSDK_Aftermath_GpuCrashDump_Editor editor,uint32_t key,const char * value)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDumpEditor_AddDescription
---------------------------------

editor;
A valid editor handle.

key;
Key must be one of the predefined keys of 'GFSDK_Aftermath_GpuCrashDumpDescriptionKey'
or a user-defined key based on 'GFSDK_Aftermath_GpuCrashDumpDescriptionKey_UserDefined'.
All keys greater than the last predefined key in 'GFSDK_Aftermath_GpuCrashDumpDescriptionKey'
and smaller than 'GFSDK_Aftermath_GpuCrashDumpDescriptionKey_UserDefined' are considered
illegal; attempting to add such a key will not add the description and will return
'GFSDK_Aftermath_Result_FAIL_InvalidParameter'.

value;
Data to be attached to the key.

DESCRIPTION;
Allows for adding description key-value pairs to a crash dump.
This function will modify the crash dump data held by the editor.
```

<a id="sym-1845091"></a>

## GFSDK_Aftermath_GpuCrashDumpEditor_GetCrashDumpData

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 209 · prototype

```
GFSDK_Aftermath_API GFSDK_Aftermath_GpuCrashDumpEditor_GetCrashDumpData(const GFSDK_Aftermath_GpuCrashDump_Editor editor,void * pBuffer,const uint32_t bufferSize,uint32_t * pCrashDumpSize)
```

Комментарий исходника

```

GFSDK_Aftermath_GpuCrashDumpEditor_GetCrashDumpData
---------------------------------

editor;
A valid editor handle.

pBuffer;
Caller allocated buffer to be populated with the crash dump data.
Can be nullptr to query the required buffer size.

bufferSize;
The size in bytes of the caller allocated buffer where to store
the crash dump data. Must be 0 if pBuffer is not provided.

pCrashDumpSize;
The size in bytes of the crash dump data.

DESCRIPTION;
Copies the crash dump data associated with the editor object
into a caller provided buffer. This includes all modifications
made to the crash dump via the editor API.
```

<a id="sym-1845092"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 220 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_CreateEditor)
```

Комментарий исходника

```


Function pointer definitions - if dynamic loading is preferred.
```

<a id="sym-1845093"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 221 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDump_DestroyEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845094"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 222 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDumpEditor_ResolveEventMarkers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845095"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 223 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDumpEditor_AddDescription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845096"></a>

## GFSDK_Aftermath_PFN

Source/ThirdParty/NVIDIA/NVaftermath/include/GFSDK_Aftermath_GpuCrashDumpEditing.h, строка 224 · prototype

```
GFSDK_Aftermath_PFN(GFSDK_AFTERMATH_CALL * PFN_GFSDK_Aftermath_GpuCrashDumpEditor_GetCrashDumpData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845097"></a>

## rmx_get_version_numbers

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 32 · prototype

```
__export const rmx_version * rmx_get_version_numbers(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845098"></a>

## rmx_get_version_string

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 41 · prototype

```
__export const char * rmx_get_version_string(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845099"></a>

## rmx_status_to_string

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 61 · prototype

```
__export const char * rmx_status_to_string(rmx_status status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845100"></a>

## rmx_mark_cpu_for_affinity

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 83 · function

```
__RMX_INLINE void rmx_mark_cpu_for_affinity(uint64_t * bitmask,size_t core_number)
```

AST · строки 83–91

```
85 Если (bitmask)
86   Объявляет — const size_t bits_in_dword = sizeof(*bitmask) << 3;
87   Объявляет — size_t dword_index = core_number / bits_in_dword;
88   Объявляет — size_t in_dword_offset = core_number % bits_in_dword;
89   Обновляет bitmask[dword_index] операцией |= с (1ULL << in_dword_offset)
```

<a id="sym-1845101"></a>

## rmx_set_cpu_affinity

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 100 · prototype

```
__export rmx_status rmx_set_cpu_affinity(const uint64_t * bitmask,size_t core_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845102"></a>

## rmx_enable_system_signal_handling

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 108 · prototype

```
__export rmx_status rmx_enable_system_signal_handling(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845103"></a>

## rmx_activate_explicit_device_life_cycle_control

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 119 · prototype

```
__export rmx_status rmx_activate_explicit_device_life_cycle_control(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845104"></a>

## rmx_init_lib_param

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 129 · prototype

```
__export void rmx_init_lib_param(rmx_lib_param * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845105"></a>

## rmx_set_lib_param_name

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 139 · prototype

```
__export void rmx_set_lib_param_name(rmx_lib_param * descriptor,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845106"></a>

## rmx_set_lib_param_value

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 149 · prototype

```
__export void rmx_set_lib_param_value(rmx_lib_param * descriptor,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845107"></a>

## rmx_set_lib_param_forced

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 158 · prototype

```
__export void rmx_set_lib_param_forced(rmx_lib_param * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845108"></a>

## rmx_apply_lib_param

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 168 · prototype

```
__export rmx_status rmx_apply_lib_param(rmx_lib_param * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845109"></a>

## _rmx_init

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 178 · prototype

```
__export rmx_status _rmx_init(const rmx_version * policy)
```

Комментарий исходника

```
@brief Initialize Rivermax library
@return Status code as defined by @ref rmx_status
@remark It initializes library to follow policy of the latest version upon
        compilation.
@warning It SHALL be called before any other Rivermax API,
         except for @ref RivermaxVer "version APIs"
```

<a id="sym-1845110"></a>

## rmx_init

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 180 · function

```
__RMX_INLINE rmx_status rmx_init(void)
```

AST · строки 180–188

```
182 Объявляет — const rmx_version policy = { RMX_VERSION_MAJOR, RMX_VERSION_MINOR, RMX_VERSION_PATCH };
187 Возвращает _rmx_init(&policy)
```

<a id="sym-1845111"></a>

## rmx_cleanup

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 201 · prototype

```
__export rmx_status rmx_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845112"></a>

## rmx_get_device_list

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 220 · prototype

```
__export size_t rmx_get_device_list(rmx_device_list ** list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845113"></a>

## rmx_free_device_list

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 230 · prototype

```
__export void rmx_free_device_list(rmx_device_list * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845114"></a>

## rmx_get_device_count

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 239 · prototype

```
__export size_t rmx_get_device_count(const rmx_device_list * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845115"></a>

## rmx_get_device

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 250 · prototype

```
__export const rmx_device * rmx_get_device(const rmx_device_list * list,size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845116"></a>

## rmx_get_device_interface_name

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 261 · prototype

```
__export const char * rmx_get_device_interface_name(const rmx_device * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845117"></a>

## rmx_get_device_ip_count

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 270 · prototype

```
__export size_t rmx_get_device_ip_count(const rmx_device * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845118"></a>

## rmx_get_device_ip_address

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 282 · prototype

```
__export const rmx_ip_addr * rmx_get_device_ip_address(const rmx_device * device,size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845119"></a>

## rmx_get_device_mac_address

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 293 · prototype

```
__export const uint8_t * rmx_get_device_mac_address(const rmx_device * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845120"></a>

## rmx_get_device_id

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 302 · prototype

```
__export uint32_t rmx_get_device_id(const rmx_device * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845121"></a>

## rmx_get_device_serial_number

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 312 · prototype

```
__export const char * rmx_get_device_serial_number(const rmx_device * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845122"></a>

## rmx_retrieve_device_iface

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 331 · prototype

```
__export rmx_status rmx_retrieve_device_iface(rmx_device_iface * device_iface,const rmx_ip_addr * ip)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 350](symbols-1846.md#sym-1845123)

<a id="sym-1845123"></a>

## rmx_retrieve_device_iface_ipv4

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 345 · function

```
__RMX_INLINE rmx_status rmx_retrieve_device_iface_ipv4(rmx_device_iface * device_iface,const struct in_addr * ip)
```

AST · строки 345–351

```
347 Объявляет — rmx_ip_addr ip_addr;
348 Записывает в ip_addr.family значение AF_INET
349 Записывает в ip_addr.addr.ipv4.s_addr значение ip->s_addr
350 Возвращает rmx_retrieve_device_iface(device_iface, &ip_addr)
```

<a id="sym-1845124"></a>

## rmx_clear_device_capabilities_enquiry

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 360 · function

```
__RMX_INLINE void rmx_clear_device_capabilities_enquiry(rmx_device_capabilities * caps)
```

AST · строки 360–366

```
362 Объявляет — rmx_attribs_metadata *attributes = (rmx_attribs_metadata*)(void*)caps;
363 Если (attributes)
364   Записывает в attributes->bitmap значение 0ULL
```

<a id="sym-1845125"></a>

## rmx_mark_device_capability_for_enquiry

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 376 · function

```
__RMX_INLINE void rmx_mark_device_capability_for_enquiry(rmx_device_capabilities * caps,rmx_device_capability capability)
```

AST · строки 376–383

```
379 Объявляет — rmx_attribs_metadata *attributes = (rmx_attribs_metadata*)(void*)caps;
380 Если (attributes)
381   Обновляет attributes->bitmap операцией |= с (1ULL << capability)
```

<a id="sym-1845126"></a>

## rmx_enquire_device_capabilities

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 400 · prototype

```
__export rmx_status rmx_enquire_device_capabilities(const rmx_device_iface * device_iface,rmx_device_capabilities * caps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845127"></a>

## rmx_is_device_capability_supported

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 411 · function

```
__RMX_INLINE bool rmx_is_device_capability_supported(const rmx_device_capabilities * caps,rmx_device_capability capability)
```

AST · строки 411–416

```
414 Объявляет — rmx_attribs_metadata *attributes = (rmx_attribs_metadata*)(void*)caps;
415 Возвращает (attributes) && (attributes->bitmap & (1ULL << capability))
```

<a id="sym-1845128"></a>

## rmx_clear_device_config_attributes

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 425 · function

```
__RMX_INLINE void rmx_clear_device_config_attributes(rmx_device_config * config)
```

AST · строки 425–431

```
427 Объявляет — rmx_attribs_metadata *attributes = (rmx_attribs_metadata*)(void*)config;
428 Если (attributes)
429   Записывает в attributes->bitmap значение 0ULL
```

<a id="sym-1845129"></a>

## rmx_set_device_config_attribute

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 440 · function

```
__RMX_INLINE void rmx_set_device_config_attribute(rmx_device_config * config,rmx_device_config_attribute attribute)
```

AST · строки 440–447

```
443 Объявляет — rmx_attribs_metadata *attributes = (rmx_attribs_metadata*)(void*)config;
444 Если (attributes)
445   Обновляет attributes->bitmap операцией |= с (1ULL << attribute)
```

<a id="sym-1845130"></a>

## rmx_apply_device_config

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 459 · prototype

```
__export rmx_status rmx_apply_device_config(const rmx_device_iface * device_iface,rmx_device_config * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845131"></a>

## rmx_revert_device_config

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 471 · prototype

```
__export rmx_status rmx_revert_device_config(const rmx_device_iface * device_iface,rmx_device_config * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845132"></a>

## rmx_open_device

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 484 · prototype

```
__export rmx_status rmx_open_device(const rmx_device_iface * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845133"></a>

## rmx_close_device

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 496 · prototype

```
__export rmx_status rmx_close_device(const rmx_device_iface * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845134"></a>

## rmx_init_user_clock

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 519 · prototype

```
__export void rmx_init_user_clock(rmx_user_clock_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845135"></a>

## rmx_set_user_clock_handler

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 528 · prototype

```
__export void rmx_set_user_clock_handler(rmx_user_clock_params * params,rmx_user_clock_handler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845136"></a>

## rmx_set_user_clock_context

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 539 · prototype

```
__export void rmx_set_user_clock_context(rmx_user_clock_params * params,void * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845137"></a>

## rmx_use_user_clock

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 548 · prototype

```
__export rmx_status rmx_use_user_clock(const rmx_user_clock_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845138"></a>

## rmx_init_ptp_clock

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 557 · prototype

```
__export void rmx_init_ptp_clock(rmx_ptp_clock_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845139"></a>

## rmx_set_ptp_clock_device

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 567 · prototype

```
__export void rmx_set_ptp_clock_device(rmx_ptp_clock_params * params,const rmx_device_iface * device_iface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845140"></a>

## rmx_use_ptp_clock

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 577 · prototype

```
__export rmx_status rmx_use_ptp_clock(const rmx_ptp_clock_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845141"></a>

## rmx_check_clock_steady

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 586 · prototype

```
__export rmx_status rmx_check_clock_steady(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845142"></a>

## rmx_get_time

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 595 · prototype

```
__export rmx_status rmx_get_time(rmx_time_type type,uint64_t * time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845143"></a>

## rmx_init_sockaddr_in

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 613 · prototype

```
__export rmx_status rmx_init_sockaddr_in(rmx_sockaddr * addr,const struct sockaddr_in * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845144"></a>

## rmx_resolve_sockaddr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 633 · prototype

```
__export rmx_status rmx_resolve_sockaddr(rmx_sockaddr * addr,const rmx_device_iface * device_iface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845145"></a>

## rmx_sockaddr_as_sockaddr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 641 · function

```
__RMX_INLINE struct sockaddr * rmx_sockaddr_as_sockaddr(const rmx_sockaddr * addr)
```

AST · строки 641–644

```
643 Возвращает (struct sockaddr *)addr
```

<a id="sym-1845146"></a>

## rmx_sockaddr_to_std_sockaddr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 657 · prototype

```
__export rmx_status rmx_sockaddr_to_std_sockaddr(struct sockaddr * dst,const rmx_sockaddr * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845147"></a>

## rmx_init_event_channel

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 681 · prototype

```
__export void rmx_init_event_channel(rmx_event_channel_params * params,rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845148"></a>

## rmx_set_event_channel_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 693 · prototype

```
__export void rmx_set_event_channel_handle(rmx_event_channel_params * params,rmx_event_channel_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845149"></a>

## rmx_establish_event_channel

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 708 · prototype

```
__export rmx_status rmx_establish_event_channel(rmx_event_channel_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845150"></a>

## rmx_init_notification

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 718 · prototype

```
__export void rmx_init_notification(rmx_notification_params * params,rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845151"></a>

## rmx_set_notification_overlapped

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 733 · prototype

```
__export void rmx_set_notification_overlapped(rmx_notification_params * params,OVERLAPPED * overlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845152"></a>

## rmx_request_notification

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 745 · prototype

```
__export rmx_status rmx_request_notification(rmx_notification_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845153"></a>

## rmx_init_mem_registry

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 765 · prototype

```
__export void rmx_init_mem_registry(rmx_mem_reg_params * params,const rmx_device_iface * device_iface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845154"></a>

## rmx_set_mem_registry_option

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 775 · prototype

```
__export void rmx_set_mem_registry_option(rmx_mem_reg_params * params,rmx_mem_reg_params_option option)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845155"></a>

## rmx_register_memory

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 789 · prototype

```
__export rmx_status rmx_register_memory(rmx_mem_region * mem,const rmx_mem_reg_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845156"></a>

## rmx_deregister_memory

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 804 · prototype

```
__export rmx_status rmx_deregister_memory(const rmx_mem_region * mem,const rmx_device_iface * device_iface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845157"></a>

## rmx_input_init_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 825 · prototype

```
__export void rmx_input_init_stream(rmx_input_stream_params * params,rmx_input_stream_params_type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845158"></a>

## rmx_input_set_mem_capacity_in_packets

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 839 · prototype

```
__export void rmx_input_set_mem_capacity_in_packets(rmx_input_stream_params * params,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845159"></a>

## rmx_input_set_stream_nic_address

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 850 · prototype

```
__export void rmx_input_set_stream_nic_address(rmx_input_stream_params * params,const struct sockaddr * nic_address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845160"></a>

## rmx_input_enable_stream_option

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 862 · prototype

```
__export void rmx_input_enable_stream_option(rmx_input_stream_params * params,rmx_input_option option)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845161"></a>

## rmx_input_set_mem_sub_block_count

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 875 · prototype

```
__export void rmx_input_set_mem_sub_block_count(rmx_input_stream_params * params,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845162"></a>

## rmx_input_set_entry_size_range

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 888 · prototype

```
__export void rmx_input_set_entry_size_range(rmx_input_stream_params * params,size_t sub_block_id,size_t min_size,size_t max_size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 907](symbols-1846.md#sym-1845163)

<a id="sym-1845163"></a>

## rmx_input_set_entry_uniform_size

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 904 · function

```
__RMX_INLINE void rmx_input_set_entry_uniform_size(rmx_input_stream_params * params,size_t sub_block_id,size_t size)
```

Передаёт управление rmx_input_set_entry_size_range с аргументами params, sub_block_id, size, size. Сам вызов записан как отдельная инструкция.

AST · строки 904–908

```
907 Вызывает rmx_input_set_entry_size_range(params, sub_block_id, size, size)
```

<a id="sym-1845164"></a>

## rmx_input_determine_mem_layout

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 923 · prototype

```
__export rmx_status rmx_input_determine_mem_layout(rmx_input_stream_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845165"></a>

## rmx_input_get_mem_capacity_in_packets

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 935 · prototype

```
__export size_t rmx_input_get_mem_capacity_in_packets(const rmx_input_stream_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845166"></a>

## rmx_input_get_mem_block_buffer

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 954 · prototype

```
__export rmx_mem_region * rmx_input_get_mem_block_buffer(rmx_input_stream_params * params,size_t sub_block_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845167"></a>

## rmx_input_get_auxiliary_buffer

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 967 · prototype

```
__export rmx_mem_region * rmx_input_get_auxiliary_buffer(rmx_input_stream_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845168"></a>

## rmx_input_get_stride_size

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 979 · prototype

```
__export size_t rmx_input_get_stride_size(const rmx_input_stream_params * params,size_t sub_block_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845169"></a>

## rmx_input_set_timestamp_format

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 990 · prototype

```
__export void rmx_input_set_timestamp_format(rmx_input_stream_params * params,rmx_input_timestamp_format format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845170"></a>

## rmx_input_create_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1001 · prototype

```
__export rmx_status rmx_input_create_stream(rmx_input_stream_params * params,rmx_stream_id * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845171"></a>

## rmx_input_destroy_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1012 · prototype

```
__export rmx_status rmx_input_destroy_stream(rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845172"></a>

## rmx_input_init_flow

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1031 · prototype

```
__export void rmx_input_init_flow(rmx_input_flow * flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845173"></a>

## rmx_input_set_flow_local_addr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1041 · prototype

```
__export void rmx_input_set_flow_local_addr(rmx_input_flow * flow,const struct sockaddr * local)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845174"></a>

## rmx_input_set_flow_remote_addr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1052 · prototype

```
__export void rmx_input_set_flow_remote_addr(rmx_input_flow * flow,const struct sockaddr * remote)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845175"></a>

## rmx_input_set_flow_tag

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1062 · prototype

```
__export void rmx_input_set_flow_tag(rmx_input_flow * flow,uint32_t tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845176"></a>

## rmx_input_attach_flow

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1072 · prototype

```
__export rmx_status rmx_input_attach_flow(rmx_stream_id id,const rmx_input_flow * flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845177"></a>

## rmx_input_detach_flow

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1086 · prototype

```
__export rmx_status rmx_input_detach_flow(rmx_stream_id id,const rmx_input_flow * flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845178"></a>

## rmx_input_set_completion_moderation

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1107 · prototype

```
__export rmx_status rmx_input_set_completion_moderation(rmx_stream_id id,size_t min_count,size_t max_count,int timeout_usec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845179"></a>

## rmx_input_init_chunk_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1127 · prototype

```
__export void rmx_input_init_chunk_handle(rmx_input_chunk_handle * handle,rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845180"></a>

## rmx_input_get_next_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1159 · prototype

```
__export rmx_status rmx_input_get_next_chunk(rmx_input_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845181"></a>

## rmx_input_get_chunk_completion

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1171 · prototype

```
__export const rmx_input_completion * rmx_input_get_chunk_completion(rmx_input_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845182"></a>

## rmx_input_get_completion_ptr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1177 · function

```
__RMX_INLINE const void * rmx_input_get_completion_ptr(const rmx_input_completion * completion,size_t sub_block_id)
```

AST · строки 1177–1180

```
1179 Возвращает ((const rmx_input_completion_metadata*)(const void*)completion)->ptr[sub_block_id]
```

<a id="sym-1845183"></a>

## rmx_input_get_completion_chunk_size

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1186 · function

```
__RMX_INLINE size_t rmx_input_get_completion_chunk_size(const rmx_input_completion * completion)
```

AST · строки 1186–1189

```
1188 Возвращает (size_t)((const rmx_input_completion_metadata*)(const void*)completion)->chunk_size
```

<a id="sym-1845184"></a>

## rmx_input_get_completion_seqn_first

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1199 · function

```
__RMX_INLINE uint32_t rmx_input_get_completion_seqn_first(const rmx_input_completion * completion)
```

AST · строки 1199–1202

```
1201 Возвращает ((const rmx_input_completion_metadata*)(const void*)completion)->seqn_first
```

<a id="sym-1845185"></a>

## rmx_input_get_completion_flag

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1208 · function

```
__RMX_INLINE bool rmx_input_get_completion_flag(const rmx_input_completion * completion,rmx_input_completion_flag flag)
```

AST · строки 1208–1213

```
1211 Возвращает 0 != (((const rmx_input_completion_metadata*)(const void*)completion)->flags & (1 << flag))
```

<a id="sym-1845186"></a>

## rmx_input_get_completion_timestamp_first

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1219 · function

```
__RMX_INLINE uint64_t rmx_input_get_completion_timestamp_first(const rmx_input_completion * completion)
```

AST · строки 1219–1222

```
1221 Возвращает ((const rmx_input_completion_metadata*)(const void*)completion)->timestamp_first
```

<a id="sym-1845187"></a>

## rmx_input_get_completion_timestamp_last

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1228 · function

```
__RMX_INLINE uint64_t rmx_input_get_completion_timestamp_last(const rmx_input_completion * completion)
```

AST · строки 1228–1231

```
1230 Возвращает ((const rmx_input_completion_metadata*)(const void*)completion)->timestamp_last
```

<a id="sym-1845188"></a>

## rmx_input_get_packet_info

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1246 · prototype

```
__export const rmx_input_packet_info * rmx_input_get_packet_info(rmx_input_chunk_handle * handle,size_t packet_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845189"></a>

## rmx_input_get_packet_size

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1253 · function

```
__RMX_INLINE size_t rmx_input_get_packet_size(const rmx_input_packet_info * info,size_t sub_block_id)
```

AST · строки 1253–1256

```
1255 Возвращает (size_t)((rmx_input_packet_info_metadata*)(void*)info)->size[sub_block_id]
```

<a id="sym-1845190"></a>

## rmx_input_get_packet_flow_tag

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1262 · function

```
__RMX_INLINE uint32_t rmx_input_get_packet_flow_tag(const rmx_input_packet_info * info)
```

AST · строки 1262–1265

```
1264 Возвращает ((rmx_input_packet_info_metadata*)(void*)info)->flow_tag
```

<a id="sym-1845191"></a>

## rmx_input_get_packet_timestamp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1271 · function

```
__RMX_INLINE uint64_t rmx_input_get_packet_timestamp(const rmx_input_packet_info * info)
```

AST · строки 1271–1274

```
1273 Возвращает ((rmx_input_packet_info_metadata*)(void*)info)->timestamp
```

<a id="sym-1845192"></a>

## rmx_output_media_init

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1298 · prototype

```
__export void rmx_output_media_init(rmx_output_media_stream_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845193"></a>

## rmx_output_media_set_sdp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1322 · prototype

```
__export void rmx_output_media_set_sdp(rmx_output_media_stream_params * params,const char * sdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845194"></a>

## rmx_output_media_set_idx_in_sdp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1337 · prototype

```
__export void rmx_output_media_set_idx_in_sdp(rmx_output_media_stream_params * params,size_t media_block_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845195"></a>

## rmx_output_media_set_packets_per_frame

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1348 · prototype

```
__export void rmx_output_media_set_packets_per_frame(rmx_output_media_stream_params * params,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845196"></a>

## rmx_output_media_set_source_ports

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1363 · prototype

```
__export void rmx_output_media_set_source_ports(rmx_output_media_stream_params * params,const uint16_t * ports,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845197"></a>

## rmx_output_media_set_tx_adaptive_scheduling_factor

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1378 · prototype

```
__export void rmx_output_media_set_tx_adaptive_scheduling_factor(rmx_output_media_stream_params * params,double tx_adaptive_scheduling_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845198"></a>

## rmx_output_media_set_pcp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1396 · prototype

```
__export void rmx_output_media_set_pcp(rmx_output_media_stream_params * params,uint8_t pcp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845199"></a>

## rmx_output_media_set_dscp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1406 · prototype

```
__export void rmx_output_media_set_dscp(rmx_output_media_stream_params * params,uint8_t dscp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845200"></a>

## rmx_output_media_set_ecn

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1417 · prototype

```
__export void rmx_output_media_set_ecn(rmx_output_media_stream_params * params,uint8_t ecn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845201"></a>

## rmx_output_media_init_mem_blocks

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1434 · prototype

```
__export void rmx_output_media_init_mem_blocks(rmx_output_media_mem_block * mem_blocks,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845202"></a>

## rmx_output_media_set_chunk_count

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1445 · prototype

```
__export void rmx_output_media_set_chunk_count(rmx_output_media_mem_block * mem_block,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845203"></a>

## rmx_output_media_set_sub_block_count

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1457 · prototype

```
__export void rmx_output_media_set_sub_block_count(rmx_output_media_mem_block * mem_block,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845204"></a>

## rmx_output_media_get_sub_block

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1479 · prototype

```
__export rmx_mem_region * rmx_output_media_get_sub_block(rmx_output_media_mem_block * mem_block,size_t sub_block_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845205"></a>

## rmx_output_media_get_dup_sub_block

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1502 · prototype

```
__export rmx_mem_multi_key_region * rmx_output_media_get_dup_sub_block(rmx_output_media_mem_block * mem_block,size_t sub_block_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845206"></a>

## rmx_output_media_set_packet_layout

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1524 · prototype

```
__export void rmx_output_media_set_packet_layout(rmx_output_media_mem_block * mem_block,size_t sub_block_id,const uint16_t * packet_sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845207"></a>

## rmx_output_media_assign_mem_blocks

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1536 · prototype

```
__export void rmx_output_media_assign_mem_blocks(rmx_output_media_stream_params * params,rmx_output_media_mem_block * mem_blocks,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845208"></a>

## rmx_output_media_get_internal_data_buffer

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1549 · prototype

```
__export rmx_mem_region * rmx_output_media_get_internal_data_buffer(rmx_output_media_stream_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845209"></a>

## rmx_output_media_get_dup_internal_data_buffer

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1566 · prototype

```
__export rmx_mem_multi_key_region * rmx_output_media_get_dup_internal_data_buffer(rmx_output_media_stream_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845210"></a>

## rmx_output_media_get_auxiliary_buffer

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1579 · prototype

```
__export rmx_mem_region * rmx_output_media_get_auxiliary_buffer(rmx_output_media_stream_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845211"></a>

## rmx_output_media_set_packets_per_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1596 · prototype

```
__export void rmx_output_media_set_packets_per_chunk(rmx_output_media_stream_params * params,size_t packets_per_chunk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845212"></a>

## rmx_output_media_set_stride_size

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1609 · prototype

```
__export void rmx_output_media_set_stride_size(rmx_output_media_stream_params * params,size_t sub_block_id,const size_t stride_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845213"></a>

## rmx_output_media_create_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1624 · prototype

```
__export rmx_status rmx_output_media_create_stream(rmx_output_media_stream_params * params,rmx_stream_id * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845214"></a>

## rmx_output_media_destroy_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1635 · prototype

```
__export rmx_status rmx_output_media_destroy_stream(rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845215"></a>

## rmx_output_media_init_context

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1648 · prototype

```
__export void rmx_output_media_init_context(rmx_output_media_context * context,rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845216"></a>

## rmx_output_media_set_context_block

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1658 · prototype

```
__export void rmx_output_media_set_context_block(rmx_output_media_context * context,size_t id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845217"></a>

## rmx_output_media_get_local_address

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1671 · prototype

```
__export rmx_status rmx_output_media_get_local_address(const rmx_output_media_context * context,struct sockaddr * address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845218"></a>

## rmx_output_media_get_remote_address

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1684 · prototype

```
__export rmx_status rmx_output_media_get_remote_address(const rmx_output_media_context * context,struct sockaddr * address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845219"></a>

## rmx_output_media_init_chunk_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1713 · prototype

```
__export void rmx_output_media_init_chunk_handle(rmx_output_media_chunk_handle * handle,rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845220"></a>

## rmx_output_media_set_chunk_packet_count

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1728 · prototype

```
__export void rmx_output_media_set_chunk_packet_count(rmx_output_media_chunk_handle * handle,size_t packets_in_chunk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845221"></a>

## rmx_output_media_get_next_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1742 · prototype

```
__export rmx_status rmx_output_media_get_next_chunk(rmx_output_media_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845222"></a>

## rmx_output_media_get_chunk_strides

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1759 · function

```
__RMX_INLINE void * rmx_output_media_get_chunk_strides(rmx_output_media_chunk_handle * handle,size_t sub_block_id)
```

AST · строки 1759–1763

```
1762 Возвращает ((rmx_output_media_chunk_handle_metadata*)(void*)(handle))->strides[sub_block_id]
```

<a id="sym-1845223"></a>

## rmx_output_media_get_chunk_packet_sizes

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1782 · function

```
__RMX_INLINE uint16_t * rmx_output_media_get_chunk_packet_sizes(rmx_output_media_chunk_handle * handle,size_t sub_block_id)
```

AST · строки 1782–1786

```
1785 Возвращает ((rmx_output_media_chunk_handle_metadata*)(void*)(handle))->packet_sizes[sub_block_id]
```

<a id="sym-1845224"></a>

## rmx_output_media_set_chunk_option

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1797 · function

```
__RMX_INLINE void rmx_output_media_set_chunk_option(const rmx_output_media_chunk_handle * handle,rmx_output_commit_option option)
```

AST · строки 1797–1802

```
1800 Объявляет — rmx_output_media_chunk_handle_metadata *metadata = ((rmx_output_media_chunk_handle_metadata*)(void*)(handle));
1801 Обновляет metadata->flags операцией |= с (1ULL << option)
```

<a id="sym-1845225"></a>

## rmx_output_media_clear_chunk_option

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1813 · function

```
__RMX_INLINE void rmx_output_media_clear_chunk_option(const rmx_output_media_chunk_handle * handle,rmx_output_commit_option option)
```

AST · строки 1813–1818

```
1816 Объявляет — rmx_output_media_chunk_handle_metadata *metadata = (rmx_output_media_chunk_handle_metadata*)(void*)(handle);
1817 Обновляет metadata->flags операцией &= с ~(1ULL << option)
```

<a id="sym-1845226"></a>

## rmx_output_media_clear_chunk_all_options

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1828 · function

```
__RMX_INLINE void rmx_output_media_clear_chunk_all_options(const rmx_output_media_chunk_handle * handle)
```

AST · строки 1828–1832

```
1830 Объявляет — rmx_output_media_chunk_handle_metadata *metadata = (rmx_output_media_chunk_handle_metadata*)(void*)(handle);
1831 Записывает в metadata->flags значение 0
```

<a id="sym-1845227"></a>

## rmx_output_media_mark_chunk_for_tracking

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1846 · prototype

```
__export rmx_status rmx_output_media_mark_chunk_for_tracking(const rmx_output_media_chunk_handle * handle,uint64_t token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845228"></a>

## rmx_output_media_commit_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1870 · prototype

```
__export rmx_status rmx_output_media_commit_chunk(const rmx_output_media_chunk_handle * handle,uint64_t time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845229"></a>

## rmx_output_media_poll_for_completion

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1885 · prototype

```
__export rmx_status rmx_output_media_poll_for_completion(const rmx_output_media_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845230"></a>

## rmx_output_media_get_last_completion

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1897 · prototype

```
__export const rmx_output_chunk_completion * rmx_output_media_get_last_completion(const rmx_output_media_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845231"></a>

## rmx_output_media_cancel_unsent_chunks

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1906 · prototype

```
__export rmx_status rmx_output_media_cancel_unsent_chunks(const rmx_output_media_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845232"></a>

## rmx_output_media_skip_chunks

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1928 · prototype

```
__export rmx_status rmx_output_media_skip_chunks(const rmx_output_media_chunk_handle * handle,size_t chunks_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845233"></a>

## rmx_output_gen_init_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1948 · prototype

```
__export void rmx_output_gen_init_stream(rmx_output_gen_stream_params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845234"></a>

## rmx_output_gen_set_packets_per_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1958 · prototype

```
__export void rmx_output_gen_set_packets_per_chunk(rmx_output_gen_stream_params * params,size_t max_packet_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845235"></a>

## rmx_output_gen_set_local_addr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1969 · prototype

```
__export void rmx_output_gen_set_local_addr(rmx_output_gen_stream_params * params,const struct sockaddr * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845236"></a>

## rmx_output_gen_set_remote_addr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 1986 · prototype

```
__export void rmx_output_gen_set_remote_addr(rmx_output_gen_stream_params * params,const struct sockaddr * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845237"></a>

## rmx_output_gen_set_max_sub_blocks

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2000 · prototype

```
__export void rmx_output_gen_set_max_sub_blocks(rmx_output_gen_stream_params * params,size_t sub_blocks_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845238"></a>

## rmx_output_gen_set_pcp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2011 · prototype

```
__export void rmx_output_gen_set_pcp(rmx_output_gen_stream_params * params,uint8_t pcp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845239"></a>

## rmx_output_gen_set_dscp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2021 · prototype

```
__export void rmx_output_gen_set_dscp(rmx_output_gen_stream_params * params,uint8_t dscp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845240"></a>

## rmx_output_gen_set_ecn

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2032 · prototype

```
__export void rmx_output_gen_set_ecn(rmx_output_gen_stream_params * params,uint8_t ecn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845241"></a>

## rmx_output_gen_set_rate

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2047 · prototype

```
__export void rmx_output_gen_set_rate(rmx_output_gen_stream_params * params,const rmx_output_gen_rate * rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845242"></a>

## rmx_output_gen_create_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2062 · prototype

```
__export rmx_status rmx_output_gen_create_stream(rmx_output_gen_stream_params * params,rmx_stream_id * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845243"></a>

## rmx_output_gen_destroy_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2073 · prototype

```
__export rmx_status rmx_output_gen_destroy_stream(rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845244"></a>

## rmx_output_gen_init_rate

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2087 · prototype

```
__export void rmx_output_gen_init_rate(rmx_output_gen_rate * rate,uint64_t bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845245"></a>

## rmx_output_gen_set_rate_max_burst

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2097 · prototype

```
__export void rmx_output_gen_set_rate_max_burst(rmx_output_gen_rate * rate,size_t packet_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845246"></a>

## rmx_output_gen_set_rate_typical_packet_size

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2108 · prototype

```
__export void rmx_output_gen_set_rate_typical_packet_size(rmx_output_gen_rate * rate,size_t size_in_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845247"></a>

## rmx_output_gen_update_rate

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2125 · prototype

```
__export rmx_status rmx_output_gen_update_rate(rmx_stream_id id,const rmx_output_gen_rate * rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845248"></a>

## rmx_output_gen_update_remote_addr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2149 · prototype

```
__export rmx_status rmx_output_gen_update_remote_addr(rmx_stream_id id,const struct sockaddr * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845249"></a>

## rmx_output_gen_init_chunk_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2173 · prototype

```
__export void rmx_output_gen_init_chunk_handle(rmx_output_gen_chunk_handle * handle,rmx_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845250"></a>

## rmx_output_gen_get_next_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2187 · prototype

```
__export rmx_status rmx_output_gen_get_next_chunk(rmx_output_gen_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845251"></a>

## rmx_output_gen_set_chunk_remote_addr

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2207 · prototype

```
__export void rmx_output_gen_set_chunk_remote_addr(rmx_output_gen_chunk_handle * handle,const struct sockaddr * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845252"></a>

## rmx_output_gen_set_chunk_option

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2218 · function

```
__RMX_INLINE void rmx_output_gen_set_chunk_option(rmx_output_gen_chunk_handle * handle,rmx_output_commit_option option)
```

AST · строки 2218–2224

```
2221 Объявляет — rmx_output_gen_chunk_handle_metadata *metadata = ((rmx_output_gen_chunk_handle_metadata*)(void*)(handle));
2223 Обновляет metadata->flags операцией |= с (1ULL << option)
```

<a id="sym-1845253"></a>

## rmx_output_gen_clear_chunk_option

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2234 · function

```
__RMX_INLINE void rmx_output_gen_clear_chunk_option(rmx_output_gen_chunk_handle * handle,rmx_output_commit_option option)
```

AST · строки 2234–2240

```
2237 Объявляет — rmx_output_gen_chunk_handle_metadata *metadata = (rmx_output_gen_chunk_handle_metadata*)(void*)(handle);
2239 Обновляет metadata->flags операцией &= с ~(1ULL << option)
```

<a id="sym-1845254"></a>

## rmx_output_gen_clear_chunk_all_options

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2249 · function

```
__RMX_INLINE void rmx_output_gen_clear_chunk_all_options(rmx_output_gen_chunk_handle * handle)
```

AST · строки 2249–2254

```
2251 Объявляет — rmx_output_gen_chunk_handle_metadata *metadata = (rmx_output_gen_chunk_handle_metadata*)(void*)(handle);
2253 Записывает в metadata->flags значение 0
```

<a id="sym-1845255"></a>

## rmx_output_gen_append_packet_to_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2266 · prototype

```
__export rmx_status rmx_output_gen_append_packet_to_chunk(rmx_output_gen_chunk_handle * handle,const rmx_mem_region * sub_blocks,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845256"></a>

## rmx_output_gen_mark_chunk_for_tracking

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2280 · prototype

```
__export rmx_status rmx_output_gen_mark_chunk_for_tracking(const rmx_output_gen_chunk_handle * handle,uint64_t token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845257"></a>

## rmx_output_gen_commit_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2300 · prototype

```
__export rmx_status rmx_output_gen_commit_chunk(rmx_output_gen_chunk_handle * handle,uint64_t time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845258"></a>

## rmx_output_gen_poll_for_completion

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2314 · prototype

```
__export rmx_status rmx_output_gen_poll_for_completion(const rmx_output_gen_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845259"></a>

## rmx_output_gen_get_last_completion

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2325 · prototype

```
__export const rmx_output_chunk_completion * rmx_output_gen_get_last_completion(const rmx_output_gen_chunk_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845260"></a>

## rmx_output_get_chunk_count

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2346 · prototype

```
__export rmx_status rmx_output_get_chunk_count(rmx_stream_id id,size_t * count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845261"></a>

## rmx_output_update_dscp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2356 · prototype

```
__export rmx_status rmx_output_update_dscp(rmx_stream_id id,uint8_t dscp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845262"></a>

## rmx_output_update_ecn

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2366 · prototype

```
__export rmx_status rmx_output_update_ecn(rmx_stream_id id,uint8_t ecn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845263"></a>

## rmx_output_get_completion_user_token

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2376 · function

```
__RMX_INLINE uint64_t rmx_output_get_completion_user_token(const rmx_output_chunk_completion * completion)
```

AST · строки 2376–2379

```
2378 Возвращает ((const rmx_output_chunk_completion_metadata*)(const void*)completion)->user_token
```

<a id="sym-1845264"></a>

## rmx_output_get_completion_timestamp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_api.h, строка 2387 · function

```
__RMX_INLINE uint64_t rmx_output_get_completion_timestamp(const rmx_output_chunk_completion * completion)
```

AST · строки 2387–2390

```
2389 Возвращает ((const rmx_output_chunk_completion_metadata*)(const void*)completion)->timestamp
```

<a id="sym-1845265"></a>

## rmx_input_completion_v1::RMX_PLACEHOLDER_ALIGNED

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_defs.h, строка 526 · prototype

```
rmx_input_completion_v1::RMX_PLACEHOLDER_ALIGNED(sizeof (struct rmx_input_completion_metadata_v1))
```

[Одноимённые определения макроса](macros.md#macro-1745)

<a id="sym-1845266"></a>

## rmx_input_packet_info_v1::RMX_PLACEHOLDER_ALIGNED

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_defs.h, строка 545 · prototype

```
rmx_input_packet_info_v1::RMX_PLACEHOLDER_ALIGNED(sizeof (struct rmx_input_packet_info_metadata_v1))
```

[Одноимённые определения макроса](macros.md#macro-1745)

<a id="sym-1845267"></a>

## rmx_output_chunk_completion_v1::RMX_PLACEHOLDER_ALIGNED

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_defs.h, строка 684 · prototype

```
rmx_output_chunk_completion_v1::RMX_PLACEHOLDER_ALIGNED(sizeof (struct rmx_output_chunk_completion_metadata_v1))
```

[Одноимённые определения макроса](macros.md#macro-1745)

<a id="sym-1845268"></a>

## rmax_get_version

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 854 · prototype

```
__export rmax_status_t rmax_get_version(unsigned int * major_version,unsigned int * minor_version,unsigned int * patch_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845269"></a>

## rmax_get_version_string

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 865 · prototype

```
__export const char * rmax_get_version_string(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845270"></a>

## rmax_init

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 881 · prototype

```
__export rmax_status_t rmax_init(const struct rmax_init_config * init_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845271"></a>

## rmax_cleanup

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 894 · prototype

```
__export rmax_status_t rmax_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845272"></a>

## rmax_device_get_caps

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 904 · prototype

```
__export rmax_status_t rmax_device_get_caps(const struct in_addr ip,uint64_t caps_mask,rmax_device_caps_t * caps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845273"></a>

## rmax_set_device_config

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 912 · prototype

```
__export rmax_status_t rmax_set_device_config(const rmax_device_config_t * device_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845274"></a>

## rmax_unset_device_config

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 922 · prototype

```
__export rmax_status_t rmax_unset_device_config(const rmax_device_config_t * device_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845275"></a>

## rmax_request_notification

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 933 · prototype

```
__export rmax_status_t rmax_request_notification(rmax_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845276"></a>

## rmax_request_notification

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 949 · prototype

```
__export rmax_status_t rmax_request_notification(rmax_stream_id id,OVERLAPPED * overlapped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845277"></a>

## rmax_get_event_channel

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 970 · prototype

```
__export rmax_status_t rmax_get_event_channel(rmax_stream_id id,rmax_event_channel_t * event_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845278"></a>

## rmax_register_memory

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 989 · prototype

```
__export rmax_status_t rmax_register_memory(void * addr,size_t length,struct in_addr dev_addr,rmax_mkey_id * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845279"></a>

## rmax_register_memory_ex

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1010 · prototype

```
__export rmax_status_t rmax_register_memory_ex(void * addr,size_t length,struct in_addr dev_addr,rmax_memory_key_flags flags,rmax_mkey_id * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845280"></a>

## rmax_deregister_memory

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1025 · prototype

```
__export rmax_status_t rmax_deregister_memory(rmax_mkey_id id,struct in_addr dev_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845281"></a>

## rmax_out_create_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1079 · prototype

```
__export rmax_status_t rmax_out_create_stream(char * sdp_chr,struct rmax_buffer_attr * buffer_attr,struct rmax_qos_attr * qos,uint32_t num_packets_per_frame,uint32_t media_block_index,rmax_stream_id * stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845282"></a>

## rmax_out_create_stream_ex

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1096 · prototype

```
__export rmax_status_t rmax_out_create_stream_ex(struct rmax_out_stream_params * params,rmax_stream_id * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845283"></a>

## rmax_out_query_address

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1112 · prototype

```
__export rmax_status_t rmax_out_query_address(rmax_stream_id id,uint32_t media_block_index,struct sockaddr_in * source_address,struct sockaddr_in * destination_address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845284"></a>

## rmax_out_create_gen_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1122 · prototype

```
__export rmax_status_t rmax_out_create_gen_stream(struct rmax_out_gen_stream_params * params,rmax_stream_id * stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845285"></a>

## rmax_out_modify_gen_stream_rate

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1131 · prototype

```
__export rmax_status_t rmax_out_modify_gen_stream_rate(rmax_stream_id stream_id,struct rmax_out_rate_attr * new_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845286"></a>

## rmax_out_modify_common_stream_qos_dscp

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1142 · prototype

```
__export rmax_status_t rmax_out_modify_common_stream_qos_dscp(rmax_stream_id stream_id,uint8_t dscp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845287"></a>

## rmax_out_modify_common_stream_ecn

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1153 · prototype

```
__export rmax_status_t rmax_out_modify_common_stream_ecn(rmax_stream_id stream_id,uint8_t ecn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845288"></a>

## rmax_out_query_chunk_num

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1163 · prototype

```
__export rmax_status_t rmax_out_query_chunk_num(rmax_stream_id stream_id,size_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845289"></a>

## rmax_out_destroy_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1173 · prototype

```
__export rmax_status_t rmax_out_destroy_stream(rmax_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845290"></a>

## rmax_out_commit

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1211 · prototype

```
__export rmax_status_t rmax_out_commit(rmax_stream_id id,uint64_t time,rmax_commit_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845291"></a>

## rmax_out_commit_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1229 · prototype

```
__export rmax_status_t rmax_out_commit_chunk(rmax_stream_id id,uint64_t time,struct rmax_chunk * chunk,rmax_commit_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845292"></a>

## rmax_out_commit_chunk_to

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1249 · prototype

```
__export rmax_status_t rmax_out_commit_chunk_to(rmax_stream_id id,uint64_t time,struct rmax_chunk * chunk,rmax_commit_flags_t flags,struct sockaddr * to_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845293"></a>

## rmax_out_get_next_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1279 · prototype

```
__export rmax_status_t rmax_out_get_next_chunk(rmax_stream_id id,void ** data_ptr,void ** app_hdr_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845294"></a>

## rmax_out_get_next_chunk_dynamic

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1339 · prototype

```
__export rmax_status_t rmax_out_get_next_chunk_dynamic(rmax_stream_id id,void ** data_ptr,void ** app_hdr_ptr,size_t chunk_size_in_strides,uint16_t ** data_size_arr,uint16_t ** app_hdr_size_arr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845295"></a>

## rmax_out_cancel_unsent_chunks

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1351 · prototype

```
__export rmax_status_t rmax_out_cancel_unsent_chunks(rmax_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845296"></a>

## rmax_out_skip_chunks

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1378 · prototype

```
__export rmax_status_t rmax_out_skip_chunks(rmax_stream_id id,uint64_t num_chunks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845297"></a>

## rmax_in_query_buffer_size

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1407 · prototype

```
__export rmax_status_t rmax_in_query_buffer_size(rmax_in_stream_type rx_type,struct sockaddr_in * local_nic_addr,struct rmax_in_buffer_attr * buffer_attr,size_t * payload_size,size_t * header_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845298"></a>

## rmax_in_create_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1425 · prototype

```
__export rmax_status_t rmax_in_create_stream(rmax_in_stream_type rx_type,struct sockaddr_in * local_nic_addr,struct rmax_in_buffer_attr * buffer_attr,rmax_in_timestamp_format timestamp_format,rmax_in_flags flags,rmax_stream_id * stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845299"></a>

## rmax_in_attach_flow

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1437 · prototype

```
__export rmax_status_t rmax_in_attach_flow(rmax_stream_id id,const struct rmax_in_flow_attr * flow_attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845300"></a>

## rmax_in_detach_flow

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1446 · prototype

```
__export rmax_status_t rmax_in_detach_flow(rmax_stream_id id,const struct rmax_in_flow_attr * flow_attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845301"></a>

## rmax_in_get_next_chunk

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1475 · prototype

```
__export rmax_status_t rmax_in_get_next_chunk(rmax_stream_id id,size_t min_chunk_size_in_strides,size_t max_chunk_size_in_strides,int timeout,int flags,struct rmax_in_completion * rx_completion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845302"></a>

## rmax_in_destroy_stream

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1484 · prototype

```
__export rmax_status_t rmax_in_destroy_stream(rmax_stream_id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845303"></a>

## rmax_set_clock

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1499 · prototype

```
__export rmax_status_t rmax_set_clock(struct rmax_clock_t * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845304"></a>

## rmax_get_time

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1508 · prototype

```
__export rmax_status_t rmax_get_time(rmax_time_type time_type,uint64_t * p_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845305"></a>

## rmax_get_supported_devices_list

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1544 · prototype

```
__export rmax_status_t rmax_get_supported_devices_list(rmax_device_t ** supported_devices,size_t * num_devices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845306"></a>

## rmax_free_supported_devices_list

Source/ThirdParty/NVIDIA/Rivermax/include/rivermax_deprecated.h, строка 1552 · prototype

```
__export rmax_status_t rmax_free_supported_devices_list(rmax_device_t * supported_devices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845307"></a>

## rmx_stats_init

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 36 · prototype

```
__export rmx_status rmx_stats_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845308"></a>

## rmx_stats_cleanup

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 52 · prototype

```
__export rmx_status rmx_stats_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845309"></a>

## rmx_stats_init_message

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 63 · prototype

```
__export void rmx_stats_init_message(rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845310"></a>

## rmx_stats_get_type

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 71 · prototype

```
__export rmx_stats_type rmx_stats_get_type(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845311"></a>

## rmx_stats_get_session_id

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 80 · prototype

```
__export uint16_t rmx_stats_get_session_id(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845312"></a>

## rmx_stats_get_thread_id

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 89 · prototype

```
__export uint32_t rmx_stats_get_thread_id(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845313"></a>

## rmx_stats_get_process_id

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 98 · prototype

```
__export uint32_t rmx_stats_get_process_id(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845314"></a>

## rmx_stats_get_time

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 107 · prototype

```
__export uint64_t rmx_stats_get_time(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845315"></a>

## rmx_stats_get_session_start_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 122 · prototype

```
__export const rmx_stats_session_start_handle * rmx_stats_get_session_start_handle(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845316"></a>

## rmx_stats_get_session_stop_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 130 · prototype

```
__export const rmx_stats_session_stop_handle * rmx_stats_get_session_stop_handle(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845317"></a>

## rmx_stats_get_session_runtime_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 138 · prototype

```
__export const rmx_stats_session_runtime_handle * rmx_stats_get_session_runtime_handle(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845318"></a>

## rmx_stats_get_tx_queue_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 146 · prototype

```
__export const rmx_stats_tx_queue_handle * rmx_stats_get_tx_queue_handle(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845319"></a>

## rmx_stats_get_rx_queue_handle

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 154 · prototype

```
__export const rmx_stats_rx_queue_handle * rmx_stats_get_rx_queue_handle(const rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845320"></a>

## rmx_stats_get_start_src_addresses

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 169 · prototype

```
__export const struct sockaddr_storage * rmx_stats_get_start_src_addresses(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845321"></a>

## rmx_stats_get_start_dst_addresses

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 177 · prototype

```
__export const struct sockaddr_storage * rmx_stats_get_start_dst_addresses(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845322"></a>

## rmx_stats_get_start_media_streams

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 185 · prototype

```
__export uint16_t rmx_stats_get_start_media_streams(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845323"></a>

## rmx_stats_get_start_media_type

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 193 · prototype

```
__export rmx_media_type rmx_stats_get_start_media_type(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845324"></a>

## rmx_stats_get_start_media_clock_rate

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 201 · prototype

```
__export uint32_t rmx_stats_get_start_media_clock_rate(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845325"></a>

## rmx_stats_get_start_video_height

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 209 · prototype

```
__export uint16_t rmx_stats_get_start_video_height(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845326"></a>

## rmx_stats_get_start_video_width

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 217 · prototype

```
__export uint16_t rmx_stats_get_start_video_width(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845327"></a>

## rmx_stats_get_start_video_scan_type

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 225 · prototype

```
__export rmx_stats_scan_type rmx_stats_get_start_video_scan_type(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845328"></a>

## rmx_stats_get_start_video_cmax

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 233 · prototype

```
__export uint16_t rmx_stats_get_start_video_cmax(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845329"></a>

## rmx_stats_get_start_video_frames_per_second

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 242 · prototype

```
__export float rmx_stats_get_start_video_frames_per_second(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845330"></a>

## rmx_stats_get_start_audio_ptime

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 250 · prototype

```
__export float rmx_stats_get_start_audio_ptime(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845331"></a>

## rmx_stats_get_start_audio_bit_depth

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 258 · prototype

```
__export uint16_t rmx_stats_get_start_audio_bit_depth(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845332"></a>

## rmx_stats_get_start_audio_channels

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 266 · prototype

```
__export uint16_t rmx_stats_get_start_audio_channels(const rmx_stats_session_start_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845333"></a>

## rmx_stats_get_stop_transfered_packets

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 281 · prototype

```
__export size_t rmx_stats_get_stop_transfered_packets(const rmx_stats_session_stop_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845334"></a>

## rmx_stats_get_stop_transfered_bytes

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 290 · prototype

```
__export size_t rmx_stats_get_stop_transfered_bytes(const rmx_stats_session_stop_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845335"></a>

## rmx_stats_get_stop_allocated_memory

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 298 · prototype

```
__export size_t rmx_stats_get_stop_allocated_memory(const rmx_stats_session_stop_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845336"></a>

## rmx_stats_get_stop_memory_blocks

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 306 · prototype

```
__export size_t rmx_stats_get_stop_memory_blocks(const rmx_stats_session_stop_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845337"></a>

## rmx_stats_get_stop_status

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 314 · prototype

```
__export rmx_status rmx_stats_get_stop_status(const rmx_stats_session_stop_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845338"></a>

## rmx_stats_get_runtime_committed_chunks

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 331 · prototype

```
__export size_t rmx_stats_get_runtime_committed_chunks(const rmx_stats_session_runtime_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845339"></a>

## rmx_stats_get_runtime_committed_strides

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 340 · prototype

```
__export size_t rmx_stats_get_runtime_committed_strides(const rmx_stats_session_runtime_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845340"></a>

## rmx_stats_get_runtime_requests_notifications

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 349 · prototype

```
__export size_t rmx_stats_get_runtime_requests_notifications(const rmx_stats_session_runtime_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845341"></a>

## rmx_stats_get_runtime_session_type

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 357 · prototype

```
__export rmx_stats_session_type rmx_stats_get_runtime_session_type(const rmx_stats_session_runtime_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845342"></a>

## rmx_stats_get_runtime_user_chunks

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 366 · prototype

```
__export uint32_t rmx_stats_get_runtime_user_chunks(const rmx_stats_session_runtime_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845343"></a>

## rmx_stats_get_runtime_free_chunks

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 375 · prototype

```
__export uint32_t rmx_stats_get_runtime_free_chunks(const rmx_stats_session_runtime_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845344"></a>

## rmx_stats_get_runtime_busy_chunks

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 384 · prototype

```
__export uint32_t rmx_stats_get_runtime_busy_chunks(const rmx_stats_session_runtime_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845345"></a>

## rmx_stats_get_tx_queue_num_packets

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 400 · prototype

```
__export size_t rmx_stats_get_tx_queue_num_packets(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845346"></a>

## rmx_stats_get_tx_queue_num_bytes

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 408 · prototype

```
__export size_t rmx_stats_get_tx_queue_num_bytes(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845347"></a>

## rmx_stats_get_tx_queue_packet_wqes

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 416 · prototype

```
__export size_t rmx_stats_get_tx_queue_packet_wqes(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845348"></a>

## rmx_stats_get_tx_queue_dummy_wqes

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 424 · prototype

```
__export size_t rmx_stats_get_tx_queue_dummy_wqes(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845349"></a>

## rmx_stats_get_tx_queue_free_wqes

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 432 · prototype

```
__export uint32_t rmx_stats_get_tx_queue_free_wqes(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845350"></a>

## rmx_stats_get_tx_queue_delay_correction_credits

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 444 · prototype

```
__export uint64_t rmx_stats_get_tx_queue_delay_correction_credits(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845351"></a>

## rmx_stats_get_tx_queue_num_transmission_delays

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 456 · prototype

```
__export uint64_t rmx_stats_get_tx_queue_num_transmission_delays(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845352"></a>

## rmx_stats_get_tx_queue_min_transmission_delay_ns

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 468 · prototype

```
__export uint64_t rmx_stats_get_tx_queue_min_transmission_delay_ns(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845353"></a>

## rmx_stats_get_tx_queue_max_transmission_delay_ns

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 480 · prototype

```
__export uint64_t rmx_stats_get_tx_queue_max_transmission_delay_ns(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845354"></a>

## rmx_stats_get_tx_queue_avg_transmission_delay_ns

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 492 · prototype

```
__export uint64_t rmx_stats_get_tx_queue_avg_transmission_delay_ns(const rmx_stats_tx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845355"></a>

## rmx_stats_get_rx_queue_num_packets

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 507 · prototype

```
__export size_t rmx_stats_get_rx_queue_num_packets(const rmx_stats_rx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845356"></a>

## rmx_stats_get_rx_queue_num_bytes

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 515 · prototype

```
__export size_t rmx_stats_get_rx_queue_num_bytes(const rmx_stats_rx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845357"></a>

## rmx_stats_get_rx_queue_used_strides

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 523 · prototype

```
__export uint32_t rmx_stats_get_rx_queue_used_strides(const rmx_stats_rx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845358"></a>

## rmx_stats_get_rx_queue_wqe_strides

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 531 · prototype

```
__export uint32_t rmx_stats_get_rx_queue_wqe_strides(const rmx_stats_rx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845359"></a>

## rmx_stats_get_rx_queue_crc_errors

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 539 · prototype

```
__export size_t rmx_stats_get_rx_queue_crc_errors(const rmx_stats_rx_queue_handle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845360"></a>

## rmx_stats_init_config

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 559 · prototype

```
__export void rmx_stats_init_config(rmx_stats_config * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845361"></a>

## rmx_stats_config_clear_registered_stats_types

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 566 · prototype

```
__export void rmx_stats_config_clear_registered_stats_types(rmx_stats_config * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845362"></a>

## rmx_stats_config_register_stats_type

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 575 · prototype

```
__export rmx_status rmx_stats_config_register_stats_type(rmx_stats_config * config,rmx_stats_type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845363"></a>

## rmx_stats_config_set_process_id

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 583 · prototype

```
__export void rmx_stats_config_set_process_id(rmx_stats_config * config,uint32_t process_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845364"></a>

## rmx_stats_init_consumer

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 601 · prototype

```
__export void rmx_stats_init_consumer(rmx_stats_consumer * consumer,rmx_stats_config * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845365"></a>

## rmx_stats_create_consumer

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 613 · prototype

```
__export rmx_status rmx_stats_create_consumer(rmx_stats_consumer * consumer,rmx_stats_config * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845366"></a>

## rmx_stats_consumer_pop_message

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 623 · prototype

```
__export rmx_status rmx_stats_consumer_pop_message(rmx_stats_consumer * consumer,rmx_stats_message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845367"></a>

## rmx_stats_destroy_consumer

Source/ThirdParty/NVIDIA/Rivermax/include/rmx_stats_api.h, строка 630 · prototype

```
__export void rmx_stats_destroy_consumer(rmx_stats_consumer * consumer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845368"></a>

## cuvidGetDecoderCaps

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1053 · prototype

```
CUresult CUDAAPI cuvidGetDecoderCaps(CUVIDDECODECAPS * pdc)
```

Комментарий исходника

```
*******************************************************************************************************************
```

<a id="sym-1845369"></a>

## cuvidCreateDecoder

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1059 · prototype

```
CUresult CUDAAPI cuvidCreateDecoder(CUvideodecoder * phDecoder,CUVIDDECODECREATEINFO * pdci)
```

Комментарий исходника

```
**************************************************************************************************
```

<a id="sym-1845370"></a>

## cuvidDestroyDecoder

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1065 · prototype

```
CUresult CUDAAPI cuvidDestroyDecoder(CUvideodecoder hDecoder)
```

Комментарий исходника

```
**************************************************************************************************
```

<a id="sym-1845371"></a>

## cuvidDecodePicture

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1072 · prototype

```
CUresult CUDAAPI cuvidDecodePicture(CUvideodecoder hDecoder,CUVIDPICPARAMS * pPicParams)
```

Комментарий исходника

```
**************************************************************************************************
```

<a id="sym-1845372"></a>

## cuvidGetDecodeStatus

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1081 · prototype

```
CUresult CUDAAPI cuvidGetDecodeStatus(CUvideodecoder hDecoder,int nPicIdx,CUVIDGETDECODESTATUS * pDecodeStatus)
```

Комментарий исходника

```
*********************************************************************************************************
```

<a id="sym-1845373"></a>

## cuvidReconfigureDecoder

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1088 · prototype

```
CUresult CUDAAPI cuvidReconfigureDecoder(CUvideodecoder hDecoder,CUVIDRECONFIGUREDECODERINFO * pDecReconfigParams)
```

Комментарий исходника

```
******************************************************************************************************
```

<a id="sym-1845374"></a>

## cuvidMapVideoFrame

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1098 · prototype

```
CUresult CUDAAPI cuvidMapVideoFrame(CUvideodecoder hDecoder,int nPicIdx,unsigned int * pDevPtr,unsigned int * pPitch,CUVIDPROCPARAMS * pVPP)
```

Комментарий исходника

```
*********************************************************************************************************************
```

<a id="sym-1845375"></a>

## cuvidUnmapVideoFrame

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1106 · prototype

```
CUresult CUDAAPI cuvidUnmapVideoFrame(CUvideodecoder hDecoder,unsigned int DevPtr)
```

Комментарий исходника

```
**************************************************************************************************
```

<a id="sym-1845376"></a>

## cuvidMapVideoFrame64

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1115 · prototype

```
CUresult CUDAAPI cuvidMapVideoFrame64(CUvideodecoder hDecoder,int nPicIdx,unsigned long long * pDevPtr,unsigned int * pPitch,CUVIDPROCPARAMS * pVPP)
```

Комментарий исходника

```
*************************************************************************************************************************
```

<a id="sym-1845377"></a>

## cuvidUnmapVideoFrame64

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1122 · prototype

```
CUresult CUDAAPI cuvidUnmapVideoFrame64(CUvideodecoder hDecoder,unsigned long long DevPtr)
```

Комментарий исходника

```
***********************************************************************************************
```

<a id="sym-1845378"></a>

## cuvidCtxLockCreate

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1151 · prototype

```
CUresult CUDAAPI cuvidCtxLockCreate(CUvideoctxlock * pLock,CUcontext ctx)
```

Комментарий исходника

```
*****************************************************************************************************************
```

<a id="sym-1845379"></a>

## cuvidCtxLockDestroy

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1157 · prototype

```
CUresult CUDAAPI cuvidCtxLockDestroy(CUvideoctxlock lck)
```

Комментарий исходника

```
*****************************************************************************************************************
```

<a id="sym-1845380"></a>

## cuvidCtxLock

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1163 · prototype

```
CUresult CUDAAPI cuvidCtxLock(CUvideoctxlock lck,unsigned int reserved_flags)
```

Комментарий исходника

```
*****************************************************************************************************************
```

<a id="sym-1845381"></a>

## cuvidCtxUnlock

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1169 · prototype

```
CUresult CUDAAPI cuvidCtxUnlock(CUvideoctxlock lck,unsigned int reserved_flags)
```

Комментарий исходника

```
*****************************************************************************************************************
```

<a id="sym-1845382"></a>

## CCtxAutoLock::CCtxAutoLock

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1182 · function

```
CCtxAutoLock::CCtxAutoLock(CUvideoctxlock ctx)
```

AST · строки 1182–1182

```
1182 Инициализирует — :m_ctx(ctx)
1182 Вызывает cuvidCtxLock(m_ctx,0)
```

<a id="sym-1845383"></a>

## CCtxAutoLock::~CCtxAutoLock

Source/ThirdParty/NVIDIA/nvDecode/cuviddec.h, строка 1183 · function

```
CCtxAutoLock::~CCtxAutoLock()
```

Передаёт управление cuvidCtxUnlock с аргументами m_ctx,0. Сам вызов записан как отдельная инструкция.

AST · строки 1183–1183

```
1183 Вызывает cuvidCtxUnlock(m_ctx,0)
```

<a id="sym-1845384"></a>

## cuvidCreateVideoSource

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 349 · prototype

```
CUresult CUDAAPI cuvidCreateVideoSource(CUvideosource * pObj,const char * pszFileName,CUVIDSOURCEPARAMS * pParams)
```

Комментарий исходника

```
************************************************************************************************************************
```

<a id="sym-1845385"></a>

## cuvidCreateVideoSourceW

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 356 · prototype

```
CUresult CUDAAPI cuvidCreateVideoSourceW(CUvideosource * pObj,const wchar_t * pwszFileName,CUVIDSOURCEPARAMS * pParams)
```

Комментарий исходника

```
************************************************************************************************************************
```

<a id="sym-1845386"></a>

## cuvidDestroyVideoSource

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 363 · prototype

```
CUresult CUDAAPI cuvidDestroyVideoSource(CUvideosource obj)
```

Комментарий исходника

```
*****************************************************************
```

<a id="sym-1845387"></a>

## cuvidSetVideoSourceState

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 373 · prototype

```
CUresult CUDAAPI cuvidSetVideoSourceState(CUvideosource obj,cudaVideoState state)
```

Комментарий исходника

```
***************************************************************************************
```

<a id="sym-1845388"></a>

## cuvidGetVideoSourceState

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 384 · prototype

```
cudaVideoState CUDAAPI cuvidGetVideoSourceState(CUvideosource obj)
```

Комментарий исходника

```
***************************************************************************************
```

<a id="sym-1845389"></a>

## cuvidGetSourceVideoFormat

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 391 · prototype

```
CUresult CUDAAPI cuvidGetSourceVideoFormat(CUvideosource obj,CUVIDEOFORMAT * pvidfmt,unsigned int flags)
```

Комментарий исходника

```
***************************************************************************************************************
```

<a id="sym-1845390"></a>

## cuvidGetSourceAudioFormat

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 400 · prototype

```
CUresult CUDAAPI cuvidGetSourceAudioFormat(CUvideosource obj,CUAUDIOFORMAT * paudfmt,unsigned int flags)
```

Комментарий исходника

```
***********************************************************************************************************************
```

<a id="sym-1845391"></a>

## cuvidCreateVideoParser

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 472 · prototype

```
CUresult CUDAAPI cuvidCreateVideoParser(CUvideoparser * pObj,CUVIDPARSERPARAMS * pParams)
```

Комментарий исходника

```
*********************************************************************************************
```

<a id="sym-1845392"></a>

## cuvidParseVideoData

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 484 · prototype

```
CUresult CUDAAPI cuvidParseVideoData(CUvideoparser obj,CUVIDSOURCEDATAPACKET * pPacket)
```

Комментарий исходника

```
*********************************************************************************************
```

<a id="sym-1845393"></a>

## cuvidDestroyVideoParser

Source/ThirdParty/NVIDIA/nvDecode/nvcuvid.h, строка 491 · prototype

```
CUresult CUDAAPI cuvidDestroyVideoParser(CUvideoparser obj)
```

Комментарий исходника

```
*********************************************************************************************
```

<a id="sym-1845394"></a>

## NvEncOpenEncodeSession

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 2754 · prototype

```
NVENCSTATUS NVENCAPI NvEncOpenEncodeSession(void * device,uint32_t deviceType,void ** encoder)
```

Комментарий исходника

```
\brief Opens an encoding session.

Deprecated.

\return
::NV_ENC_ERR_INVALID_CALL\n
```

<a id="sym-1845395"></a>

## NvEncGetEncodeGUIDCount

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 2779 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodeGUIDCount(void * encoder,uint32_t * encodeGUIDCount)
```

Комментарий исходника

```
\brief Retrieves the number of supported encode GUIDs.

The function returns the number of codec GUIDs supported by the NvEncodeAPI
interface.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [out] encodeGUIDCount
  Number of supported encode GUIDs.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845396"></a>

## NvEncGetEncodeGUIDs

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 2814 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodeGUIDs(void * encoder,GUID * GUIDs,uint32_t guidArraySize,uint32_t * GUIDCount)
```

Комментарий исходника

```
\brief Retrieves an array of supported encoder codec GUIDs.

The function returns an array of codec GUIDs supported by the NvEncodeAPI interface.
The client must allocate an array where the NvEncodeAPI interface can
fill the supported GUIDs and pass the pointer in \p *GUIDs parameter.
The size of the array can be determined by using ::NvEncGetEncodeGUIDCount() API.
The Nvidia Encoding interface returns the number of codec GUIDs it has actually
filled in the GUID array in the \p GUIDCount parameter.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] guidArraySize
  Number of GUIDs to retrieved. Should be set to the number retrieved using
  ::NvEncGetEncodeGUIDCount.
\param [out] GUIDs
  Array of supported Encode GUIDs.
\param [out] GUIDCount
  Number of supported Encode GUIDs.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845397"></a>

## NvEncGetEncodeProfileGUIDCount

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 2845 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodeProfileGUIDCount(void * encoder,GUID encodeGUID,uint32_t * encodeProfileGUIDCount)
```

Комментарий исходника

```
\brief Retrieves the number of supported profile GUIDs.

The function returns the number of profile GUIDs supported for a given codec.
The client must first enumerate the codec GUIDs supported by the NvEncodeAPI
interface. After determining the codec GUID, it can query the NvEncodeAPI
interface to determine the number of profile GUIDs supported for a particular
codec GUID.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  The codec GUID for which the profile GUIDs are being enumerated.
\param [out] encodeProfileGUIDCount
  Number of encode profiles supported for the given encodeGUID.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845398"></a>

## NvEncGetEncodeProfileGUIDs

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 2882 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodeProfileGUIDs(void * encoder,GUID encodeGUID,GUID * profileGUIDs,uint32_t guidArraySize,uint32_t * GUIDCount)
```

Комментарий исходника

```
\brief Retrieves an array of supported encode profile GUIDs.

The function returns an array of supported profile GUIDs for a particular
codec GUID. The client must allocate an array where the NvEncodeAPI interface
can populate the profile GUIDs. The client can determine the array size using
::NvEncGetEncodeProfileGUIDCount() API. The client must also validiate that the
NvEncodeAPI interface supports the GUID the client wants to pass as \p encodeGUID
parameter.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  The encode GUID whose profile GUIDs are being enumerated.
\param [in] guidArraySize
  Number of GUIDs to be retrieved. Should be set to the number retrieved using
  ::NvEncGetEncodeProfileGUIDCount.
\param [out] profileGUIDs
  Array of supported Encode Profile GUIDs
\param [out] GUIDCount
  Number of valid encode profile GUIDs in \p profileGUIDs array.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845399"></a>

## NvEncGetInputFormatCount

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 2910 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetInputFormatCount(void * encoder,GUID encodeGUID,uint32_t * inputFmtCount)
```

Комментарий исходника

```
\brief Retrieve the number of supported Input formats.

The function returns the number of supported input formats. The client must
query the NvEncodeAPI interface to determine the supported input formats
before creating the input surfaces.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  Encode GUID, corresponding to which the number of supported input formats
  is to be retrieved.
\param [out] inputFmtCount
  Number of input formats supported for specified Encode GUID.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845400"></a>

## NvEncGetInputFormats

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 2944 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetInputFormats(void * encoder,GUID encodeGUID,NV_ENC_BUFFER_FORMAT * inputFmts,uint32_t inputFmtArraySize,uint32_t * inputFmtCount)
```

Комментарий исходника

```
\brief Retrieves an array of supported Input formats

Returns an array of supported input formats  The client must use the input
format to create input surface using ::NvEncCreateInputBuffer() API.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  Encode GUID, corresponding to which the number of supported input formats
  is to be retrieved.
\param [in] inputFmtArraySize
  Size input format count array passed in \p inputFmts.
\param [out] inputFmts
  Array of input formats supported for this Encode GUID.
\param [out] inputFmtCount
  The number of valid input format types returned by the NvEncodeAPI
  interface in \p inputFmts array.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845401"></a>

## NvEncGetEncodeCaps

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 2976 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodeCaps(void * encoder,GUID encodeGUID,NV_ENC_CAPS_PARAM * capsParam,int * capsVal)
```

Комментарий исходника

```
\brief Retrieves the capability value for a specified encoder attribute.

The function returns the capability value for a given encoder attribute. The
client must validate the encodeGUID using ::NvEncGetEncodeGUIDs() API before
calling this function. The encoder attribute being queried are enumerated in
::NV_ENC_CAPS_PARAM enum.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  Encode GUID, corresponding to which the capability attribute is to be retrieved.
\param [in] capsParam
  Used to specify attribute being queried. Refer ::NV_ENC_CAPS_PARAM for  more
details.
\param [out] capsVal
  The value corresponding to the capability attribute being queried.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845402"></a>

## NvEncGetEncodePresetCount

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3006 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodePresetCount(void * encoder,GUID encodeGUID,uint32_t * encodePresetGUIDCount)
```

Комментарий исходника

```
\brief Retrieves the number of supported preset GUIDs.

The function returns the number of preset GUIDs available for a given codec.
The client must validate the codec GUID using ::NvEncGetEncodeGUIDs() API
before calling this function.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  Encode GUID, corresponding to which the number of supported presets is to
  be retrieved.
\param [out] encodePresetGUIDCount
  Receives the number of supported preset GUIDs.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845403"></a>

## NvEncGetEncodePresetGUIDs

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3050 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodePresetGUIDs(void * encoder,GUID encodeGUID,GUID * presetGUIDs,uint32_t guidArraySize,uint32_t * encodePresetGUIDCount)
```

Комментарий исходника

```
\brief Receives an array of supported encoder preset GUIDs.

The function returns an array of encode preset GUIDs available for a given codec.
The client can directly use one of the preset GUIDs based upon the use case
or target device. The preset GUID chosen can be directly used in
NV_ENC_INITIALIZE_PARAMS::presetGUID parameter to ::NvEncEncodePicture() API.
Alternately client can  also use the preset GUID to retrieve the encoding config
parameters being used by NvEncodeAPI interface for that given preset, using
::NvEncGetEncodePresetConfig() API. It can then modify preset config parameters
as per its use case and send it to NvEncodeAPI interface as part of
NV_ENC_INITIALIZE_PARAMS::encodeConfig parameter for NvEncInitializeEncoder()
API.


\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  Encode GUID, corresponding to which the list of supported presets is to be
  retrieved.
\param [in] guidArraySize
  Size of array of preset GUIDs passed in \p preset GUIDs
\param [out] presetGUIDs
  Array of supported Encode preset GUIDs from the NvEncodeAPI interface
  to client.
\param [out] encodePresetGUIDCount
  Receives the number of preset GUIDs returned by the NvEncodeAPI
  interface.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845404"></a>

## NvEncGetEncodePresetConfig

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3090 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodePresetConfig(void * encoder,GUID encodeGUID,GUID presetGUID,NV_ENC_PRESET_CONFIG * presetConfig)
```

Комментарий исходника

```
\brief Returns a preset config structure supported for given preset GUID.

The function returns a preset config structure for a given preset GUID.
NvEncGetEncodePresetConfig() API is not applicable to AV1.
Before using this function the client must enumerate the preset GUIDs available for
a given codec. The preset config structure can be modified by the client depending
upon its use case and can be then used to initialize the encoder using
::NvEncInitializeEncoder() API. The client can use this function only if it
wants to modify the NvEncodeAPI preset configuration, otherwise it can
directly use the preset GUID.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  Encode GUID, corresponding to which the list of supported presets is to be
  retrieved.
\param [in] presetGUID
  Preset GUID, corresponding to which the Encoding configurations is to be
  retrieved.
\param [out] presetConfig
  The requested Preset Encoder Attribute set. Refer ::_NV_ENC_CONFIG for
   more details.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845405"></a>

## NvEncGetEncodePresetConfigEx

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3132 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodePresetConfigEx(void * encoder,GUID encodeGUID,GUID presetGUID,NV_ENC_TUNING_INFO tuningInfo,NV_ENC_PRESET_CONFIG * presetConfig)
```

Комментарий исходника

```
\brief Returns a preset config structure supported for given preset GUID.

The function returns a preset config structure for a given preset GUID and tuning info.
NvEncGetEncodePresetConfigEx() API is not applicable to H264 and HEVC meonly mode.
Before using this function the client must enumerate the preset GUIDs available for
a given codec. The preset config structure can be modified by the client depending
upon its use case and can be then used to initialize the encoder using
::NvEncInitializeEncoder() API. The client can use this function only if it
wants to modify the NvEncodeAPI preset configuration, otherwise it can
directly use the preset GUID.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encodeGUID
  Encode GUID, corresponding to which the list of supported presets is to be
  retrieved.
\param [in] presetGUID
  Preset GUID, corresponding to which the Encoding configurations is to be
  retrieved.
\param [in] tuningInfo
  tuning info, corresponding to which the Encoding configurations is to be
  retrieved.
\param [out] presetConfig
  The requested Preset Encoder Attribute set. Refer ::_NV_ENC_CONFIG for
   more details.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845406"></a>

## NvEncInitializeEncoder

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3217 · prototype

```
NVENCSTATUS NVENCAPI NvEncInitializeEncoder(void * encoder,NV_ENC_INITIALIZE_PARAMS * createEncodeParams)
```

Комментарий исходника

```
\brief Initialize the encoder.

This API must be used to initialize the encoder. The initialization parameter
is passed using \p *createEncodeParams  The client must send the following
fields of the _NV_ENC_INITIALIZE_PARAMS structure with a valid value.
- NV_ENC_INITIALIZE_PARAMS::encodeGUID
- NV_ENC_INITIALIZE_PARAMS::encodeWidth
- NV_ENC_INITIALIZE_PARAMS::encodeHeight

The client can pass a preset GUID directly to the NvEncodeAPI interface using
NV_ENC_INITIALIZE_PARAMS::presetGUID field. If the client doesn't pass
NV_ENC_INITIALIZE_PARAMS::encodeConfig structure, the codec specific parameters
will be selected based on the preset GUID. The preset GUID must have been
validated by the client using ::NvEncGetEncodePresetGUIDs() API.
If the client passes a custom ::_NV_ENC_CONFIG structure through
NV_ENC_INITIALIZE_PARAMS::encodeConfig , it will override the codec specific parameters
based on the preset GUID. It is recommended that even if the client passes a custom config,
it should also send a preset GUID. In this case, the preset GUID passed by the client
will not override any of the custom config parameters programmed by the client,
it is only used as a hint by the NvEncodeAPI interface to determine certain encoder parameters
which are not exposed to the client.

There are two modes of operation for the encoder namely:
- Asynchronous mode
- Synchronous mode

The client can select asynchronous or synchronous mode by setting the \p
enableEncodeAsync field in ::_NV_ENC_INITIALIZE_PARAMS to 1 or 0 respectively.
\par Asynchronous mode of operation:
The Asynchronous mode can be enabled by setting NV_ENC_INITIALIZE_PARAMS::enableEncodeAsync to 1.
The client operating in asynchronous mode must allocate completion event object
for each output buffer and pass the completion event object in the
::NvEncEncodePicture() API. The client can create another thread and wait on
the event object to be signaled by NvEncodeAPI interface on completion of the
encoding process for the output frame. This should unblock the main thread from
submitting work to the encoder. When the event is signaled the client can call
NvEncodeAPI interfaces to copy the bitstream data using ::NvEncLockBitstream()
API. This is the preferred mode of operation.

NOTE: Asynchronous mode is not supported on Linux.

\par Synchronous mode of operation:
The client can select synchronous mode by setting NV_ENC_INITIALIZE_PARAMS::enableEncodeAsync to 0.
The client working in synchronous mode can work in a single threaded or multi
threaded mode. The client need not allocate any event objects. The client can
only lock the bitstream data after NvEncodeAPI interface has returned
::NV_ENC_SUCCESS from encode picture. The NvEncodeAPI interface can return
::NV_ENC_ERR_NEED_MORE_INPUT error code from ::NvEncEncodePicture() API. The
client must not lock the output buffer in such case but should send the next
frame for encoding. The client must keep on calling ::NvEncEncodePicture() API
until it returns ::NV_ENC_SUCCESS. \n
The client must always lock the bitstream data in order in which it has submitted.
This is true for both asynchronous and synchronous mode.

\par Picture type decision:
If the client is taking the picture type decision and it must disable the picture
type decision module in NvEncodeAPI by setting NV_ENC_INITIALIZE_PARAMS::enablePTD
to 0. In this case the client is  required to send the picture in encoding
order to NvEncodeAPI by doing the re-ordering for B frames. \n
If the client doesn't want to take the picture type decision it can enable
picture type decision module in the NvEncodeAPI interface by setting
NV_ENC_INITIALIZE_PARAMS::enablePTD to 1 and send the input pictures in display
order.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] createEncodeParams
  Refer ::_NV_ENC_INITIALIZE_PARAMS for details.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845407"></a>

## NvEncCreateInputBuffer

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3248 · prototype

```
NVENCSTATUS NVENCAPI NvEncCreateInputBuffer(void * encoder,NV_ENC_CREATE_INPUT_BUFFER * createInputBufferParams)
```

Комментарий исходника

```
\brief Allocates Input buffer.

This function is used to allocate an input buffer. The client must enumerate
the input buffer format before allocating the input buffer resources. The
NV_ENC_INPUT_PTR returned by the NvEncodeAPI interface in the
NV_ENC_CREATE_INPUT_BUFFER::inputBuffer field can be directly used in
::NvEncEncodePicture() API. The number of input buffers to be allocated by the
client must be at least 4 more than the number of B frames being used for encoding.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] createInputBufferParams
 Pointer to the ::NV_ENC_CREATE_INPUT_BUFFER structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845408"></a>

## NvEncDestroyInputBuffer

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3277 · prototype

```
NVENCSTATUS NVENCAPI NvEncDestroyInputBuffer(void * encoder,NV_ENC_INPUT_PTR inputBuffer)
```

Комментарий исходника

```
\brief Release an input buffers.

This function is used to free an input buffer. If the client has allocated
any input buffer using ::NvEncCreateInputBuffer() API, it must free those
input buffers by calling this function. The client must release the input
buffers before destroying the encoder using ::NvEncDestroyEncoder() API.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] inputBuffer
  Pointer to the input buffer to be released.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845409"></a>

## NvEncSetIOCudaStreams

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3312 · prototype

```
NVENCSTATUS NVENCAPI NvEncSetIOCudaStreams(void * encoder,NV_ENC_CUSTREAM_PTR inputStream,NV_ENC_CUSTREAM_PTR outputStream)
```

Комментарий исходника

```
\brief Set input and output CUDA stream for specified encoder attribute.

Encoding may involve CUDA pre-processing on the input and post-processing on encoded output.
This function is used to set input and output CUDA streams to pipeline the CUDA pre-processing
and post-processing tasks. Clients should call this function before the call to
NvEncUnlockInputBuffer(). If this function is not called, the default CUDA stream is used for
input and output processing. After a successful call to this function, the streams specified
in that call will replace the previously-used streams.
This API is supported for NVCUVID interface only.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] inputStream
  Pointer to CUstream which is used to process ::NV_ENC_PIC_PARAMS::inputFrame for encode.
  In case of ME-only mode, inputStream is used to process ::NV_ENC_MEONLY_PARAMS::inputBuffer and
  ::NV_ENC_MEONLY_PARAMS::referenceFrame
\param [in] outputStream
 Pointer to CUstream which is used to process ::NV_ENC_PIC_PARAMS::outputBuffer for encode.
 In case of ME-only mode, outputStream is used to process ::NV_ENC_MEONLY_PARAMS::mvBuffer

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845410"></a>

## NvEncCreateBitstreamBuffer

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3347 · prototype

```
NVENCSTATUS NVENCAPI NvEncCreateBitstreamBuffer(void * encoder,NV_ENC_CREATE_BITSTREAM_BUFFER * createBitstreamBufferParams)
```

Комментарий исходника

```
\brief Allocates an output bitstream buffer

This function is used to allocate an output bitstream buffer and returns a
NV_ENC_OUTPUT_PTR to bitstream  buffer to the client in the
NV_ENC_CREATE_BITSTREAM_BUFFER::bitstreamBuffer field.
The client can only call this function after the encoder session has been
initialized using ::NvEncInitializeEncoder() API. The minimum number of output
buffers allocated by the client must be at least 4 more than the number of B
B frames being used for encoding. The client can only access the output
bitstream data by locking the \p bitstreamBuffer using the ::NvEncLockBitstream()
function.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] createBitstreamBufferParams
  Pointer ::NV_ENC_CREATE_BITSTREAM_BUFFER for details.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845411"></a>

## NvEncDestroyBitstreamBuffer

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3376 · prototype

```
NVENCSTATUS NVENCAPI NvEncDestroyBitstreamBuffer(void * encoder,NV_ENC_OUTPUT_PTR bitstreamBuffer)
```

Комментарий исходника

```
\brief Release a bitstream buffer.

This function is used to release the output bitstream buffer allocated using
the ::NvEncCreateBitstreamBuffer() function. The client must release the output
bitstreamBuffer using this function before destroying the encoder session.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] bitstreamBuffer
  Pointer to the bitstream buffer being released.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845412"></a>

## NvEncEncodePicture

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3572 · prototype

```
NVENCSTATUS NVENCAPI NvEncEncodePicture(void * encoder,NV_ENC_PIC_PARAMS * encodePicParams)
```

Комментарий исходника

```
*
*\par MVC Encoding:
* For MVC encoding the client must call encode picture API for each view separately
* and must pass valid view id in NV_ENC_PIC_PARAMS_MVC::viewID field. Currently
* NvEncodeAPI only support stereo MVC so client must send viewID as 0 for base
* view and view ID as 1 for dependent view.
*
*\par Asynchronous Encoding
* If the client has enabled asynchronous mode of encoding by setting
* NV_ENC_INITIALIZE_PARAMS::enableEncodeAsync to 1 in the ::NvEncInitializeEncoder()
* API ,then the client must send a valid NV_ENC_PIC_PARAMS::completionEvent.
* Incase of asynchronous mode of operation, client can queue the ::NvEncEncodePicture()
* API commands from the main thread and then queue output buffers to be processed
* to a secondary worker thread. Before the locking the output buffers in the
* secondary thread , the client must wait on NV_ENC_PIC_PARAMS::completionEvent
* it has queued in ::NvEncEncodePicture() API call. The client must always process
* completion event and the output buffer in the same order in which they have been
* submitted for encoding. The NvEncodeAPI interface is responsible for any
* re-ordering required for B frames and will always ensure that encoded bitstream
* data is written in the same order in which output buffer is submitted.
* The NvEncodeAPI interface may return ::NV_ENC_ERR_NEED_MORE_INPUT error code for
* some ::NvEncEncodePicture() API calls but the client must not treat it as a fatal error.
* The NvEncodeAPI interface might not be able to submit an input picture buffer for encoding
* immediately due to re-ordering for B frames.
*\code
The below example shows how  asynchronous encoding in case of 1 B frames
------------------------------------------------------------------------
Suppose the client allocated 4 input buffers(I1,I2..), 4 output buffers(O1,O2..)
and 4 completion events(E1, E2, ...). The NvEncodeAPI interface will need to
keep a copy of the input buffers for re-ordering and it allocates following
internal buffers (NvI1, NvI2...). These internal buffers are managed by NvEncodeAPI
and the client is not responsible for the allocating or freeing the memory of
the internal buffers.

a) The client main thread will queue the following encode frame calls.
Note the picture type is unknown to the client, the decision is being taken by
NvEncodeAPI interface. The client should pass ::_NV_ENC_PIC_PARAMS parameter
consisting of allocated input buffer, output buffer and output events in successive
::NvEncEncodePicture() API calls along with other required encode picture params.
For example:
1st EncodePicture parameters - (I1, O1, E1)
2nd EncodePicture parameters - (I2, O2, E2)
3rd EncodePicture parameters - (I3, O3, E3)

b) NvEncodeAPI SW will receive the following encode Commands from the client.
The left side shows input from client in the form (Input buffer, Output Buffer,
Output Event). The right hand side shows a possible picture type decision take by
the NvEncodeAPI interface.
(I1, O1, E1)    ---P1 Frame
(I2, O2, E2)    ---B2 Frame
(I3, O3, E3)    ---P3 Frame

c) NvEncodeAPI interface will make a copy of the input buffers to its internal
buffers for re-ordering. These copies are done as part of nvEncEncodePicture
function call from the client and NvEncodeAPI interface is responsible for
synchronization of copy operation with the actual encoding operation.
I1 --> NvI1
I2 --> NvI2
I3 --> NvI3

d) The NvEncodeAPI encodes I1 as P frame and submits I1 to encoder HW and returns ::NV_ENC_SUCCESS.
The NvEncodeAPI tries to encode I2 as B frame and fails with ::NV_ENC_ERR_NEED_MORE_INPUT error code.
The error is not fatal and it notifies client that I2 is not submitted to encoder immediately.
The NvEncodeAPI encodes I3 as P frame and submits I3 for encoding which will be used as  backward
reference frame for I2. The NvEncodeAPI then submits I2 for encoding and returns ::NV_ENC_SUCESS.
Both the submission are part of the same ::NvEncEncodePicture() function call.

e) After returning from ::NvEncEncodePicture() call , the client must queue the output
bitstream  processing work to the secondary thread. The output bitstream processing
for asynchronous mode consist of first waiting on completion event(E1, E2..)
and then locking the output bitstream buffer(O1, O2..) for reading the encoded
data. The work queued to the secondary thread by the client is in the following order
(I1, O1, E1)
(I2, O2, E2)
(I3, O3, E3)
Note they are in the same order in which client calls ::NvEncEncodePicture() API
in \p step a).

f) NvEncodeAPI interface  will do the re-ordering such that Encoder HW will receive
the following encode commands:
(NvI1, O1, E1)   ---P1 Frame
(NvI3, O2, E2)   ---P3 Frame
(NvI2, O3, E3)   ---B2 frame

g) After the encoding operations are completed, the events will be signaled
by NvEncodeAPI interface in the following order :
(O1, E1) ---P1 Frame ,output bitstream copied to O1 and event E1 signaled.
(O2, E2) ---P3 Frame ,output bitstream copied to O2 and event E2 signaled.
(O3, E3) ---B2 Frame ,output bitstream copied to O3 and event E3 signaled.

h) The client must lock the bitstream data using ::NvEncLockBitstream() API in
the order O1,O2,O3  to read the encoded data, after waiting for the events
to be signaled in the same order i.e E1, E2 and E3.The output processing is
done in the secondary thread in the following order:
Waits on E1, copies encoded bitstream from O1
Waits on E2, copies encoded bitstream from O2
Waits on E3, copies encoded bitstream from O3

-Note the client will receive the events signaling and output buffer in the
same order in which they have submitted for encoding.
-Note the LockBitstream will have picture type field which will notify the
output picture type to the clients.
-Note the input, output buffer and the output completion event are free to be
reused once NvEncodeAPI interfaced has signaled the event and the client has
copied the data from the output buffer.

* \endcode
*
*\par Synchronous Encoding
* The client can enable synchronous mode of encoding by setting
* NV_ENC_INITIALIZE_PARAMS::enableEncodeAsync to 0 in ::NvEncInitializeEncoder() API.
* The NvEncodeAPI interface may return ::NV_ENC_ERR_NEED_MORE_INPUT error code for
* some ::NvEncEncodePicture() API calls when NV_ENC_INITIALIZE_PARAMS::enablePTD
* is set to 1, but the client must not treat it as a fatal error. The NvEncodeAPI
* interface might not be able to submit an input picture buffer for encoding
* immediately due to re-ordering for B frames. The NvEncodeAPI interface cannot
* submit the input picture which is decided to be encoded as B frame as it waits
* for backward reference from  temporally subsequent frames. This input picture
* is buffered internally and waits for more input picture to arrive. The client
* must not call ::NvEncLockBitstream() API on the output buffers whose
* ::NvEncEncodePicture() API returns ::NV_ENC_ERR_NEED_MORE_INPUT. The client must
* wait for the NvEncodeAPI interface to return ::NV_ENC_SUCCESS before locking the
* output bitstreams to read the encoded bitstream data. The following example
* explains the scenario with synchronous encoding with 2 B frames.
*\code
The below example shows how  synchronous encoding works in case of 1 B frames
-----------------------------------------------------------------------------
Suppose the client allocated 4 input buffers(I1,I2..), 4 output buffers(O1,O2..)
and 4 completion events(E1, E2, ...). The NvEncodeAPI interface will need to
keep a copy of the input buffers for re-ordering and it allocates following
internal buffers (NvI1, NvI2...). These internal buffers are managed by NvEncodeAPI
and the client is not responsible for the allocating or freeing the memory of
the internal buffers.

The client calls ::NvEncEncodePicture() API with input buffer I1 and output buffer O1.
The NvEncodeAPI decides to encode I1 as P frame and submits it to encoder
HW and returns ::NV_ENC_SUCCESS.
The client can now read the encoded data by locking the output O1 by calling
NvEncLockBitstream API.

The client calls ::NvEncEncodePicture() API with input buffer I2 and output buffer O2.
The NvEncodeAPI decides to encode I2 as B frame and buffers I2 by copying it
to internal buffer and returns ::NV_ENC_ERR_NEED_MORE_INPUT.
The error is not fatal and it notifies client that it cannot read the encoded
data by locking the output O2 by calling ::NvEncLockBitstream() API without submitting
more work to the NvEncodeAPI interface.

The client calls ::NvEncEncodePicture() with input buffer I3 and output buffer O3.
The NvEncodeAPI decides to encode I3 as P frame and it first submits I3 for
encoding which will be used as backward reference frame for I2.
The NvEncodeAPI then submits I2 for encoding and returns ::NV_ENC_SUCESS. Both
the submission are part of the same ::NvEncEncodePicture() function call.
The client can now read the encoded data for both the frames by locking the output
O2 followed by  O3 ,by calling ::NvEncLockBitstream() API.

The client must always lock the output in the same order in which it has submitted
to receive the encoded bitstream in correct encoding order.

* \endcode
*
* \param [in] encoder
*   Pointer to the NvEncodeAPI interface.
* \param [in,out] encodePicParams
*   Pointer to the ::_NV_ENC_PIC_PARAMS structure.
*
* \return
* ::NV_ENC_SUCCESS \n
* ::NV_ENC_ERR_INVALID_PTR \n
* ::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
* ::NV_ENC_ERR_DEVICE_NOT_EXIST \n
* ::NV_ENC_ERR_UNSUPPORTED_PARAM \n
* ::NV_ENC_ERR_OUT_OF_MEMORY \n
* ::NV_ENC_ERR_INVALID_PARAM \n
* ::NV_ENC_ERR_INVALID_VERSION \n
* ::NV_ENC_ERR_ENCODER_BUSY \n
* ::NV_ENC_ERR_NEED_MORE_INPUT \n
* ::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
* ::NV_ENC_ERR_GENERIC \n
*
*/
```

<a id="sym-1845413"></a>

## NvEncLockBitstream

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3611 · prototype

```
NVENCSTATUS NVENCAPI NvEncLockBitstream(void * encoder,NV_ENC_LOCK_BITSTREAM * lockBitstreamBufferParams)
```

Комментарий исходника

```
\brief Lock output bitstream buffer

This function is used to lock the bitstream buffer to read the encoded data.
The client can only access the encoded data by calling this function.
The pointer to client accessible encoded data is returned in the
NV_ENC_LOCK_BITSTREAM::bitstreamBufferPtr field. The size of the encoded data
in the output buffer is returned in the NV_ENC_LOCK_BITSTREAM::bitstreamSizeInBytes
The NvEncodeAPI interface also returns the output picture type and picture structure
of the encoded frame in NV_ENC_LOCK_BITSTREAM::pictureType and
NV_ENC_LOCK_BITSTREAM::pictureStruct fields respectively. If the client has
set NV_ENC_LOCK_BITSTREAM::doNotWait to 1, the function might return
::NV_ENC_ERR_LOCK_BUSY if client is operating in synchronous mode. This is not
a fatal failure if NV_ENC_LOCK_BITSTREAM::doNotWait is set to 1. In the above case the client can
retry the function after few milliseconds.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] lockBitstreamBufferParams
  Pointer to the ::_NV_ENC_LOCK_BITSTREAM structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_LOCK_BUSY \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845414"></a>

## NvEncUnlockBitstream

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3641 · prototype

```
NVENCSTATUS NVENCAPI NvEncUnlockBitstream(void * encoder,NV_ENC_OUTPUT_PTR bitstreamBuffer)
```

Комментарий исходника

```
\brief Unlock the output bitstream buffer

This function is used to unlock the output bitstream buffer after the client
has read the encoded data from output buffer. The client must call this function
to unlock the output buffer which it has previously locked using ::NvEncLockBitstream()
function. Using a locked bitstream buffer in ::NvEncEncodePicture() API will cause
the function to fail.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] bitstreamBuffer
  bitstream buffer pointer being unlocked

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845415"></a>

## NvEncRestoreEncoderState

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3670 · prototype

```
NVENCSTATUS NVENCAPI NvEncRestoreEncoderState(void * encoder,NV_ENC_RESTORE_ENCODER_STATE_PARAMS * restoreState)
```

Комментарий исходника

```
\brief Restore state of encoder

This function is used to restore the state of encoder with state saved internally in
state buffer corresponding to index equal to 'NV_ENC_RESTORE_ENCODER_STATE_PARAMS::bfrIndex'. 
Client can specify the state type to be updated by specifying appropriate value in
'NV_ENC_RESTORE_ENCODER_STATE_PARAMS::state'. The client must call this 
function after all previous encodes have finished.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] restoreState
  Pointer to the ::_NV_ENC_RESTORE_ENCODER_STATE_PARAMS structure

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845416"></a>

## NvEncLockInputBuffer

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3703 · prototype

```
NVENCSTATUS NVENCAPI NvEncLockInputBuffer(void * encoder,NV_ENC_LOCK_INPUT_BUFFER * lockInputBufferParams)
```

Комментарий исходника

```
\brief Locks an input buffer

This function is used to lock the input buffer to load the uncompressed YUV
pixel data into input buffer memory. The client must pass the NV_ENC_INPUT_PTR
it had previously allocated using ::NvEncCreateInputBuffer()in the
NV_ENC_LOCK_INPUT_BUFFER::inputBuffer field.
The NvEncodeAPI interface returns pointer to client accessible input buffer
memory in NV_ENC_LOCK_INPUT_BUFFER::bufferDataPtr field.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] lockInputBufferParams
  Pointer to the ::_NV_ENC_LOCK_INPUT_BUFFER structure

\return
\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_LOCK_BUSY \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845417"></a>

## NvEncUnlockInputBuffer

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3733 · prototype

```
NVENCSTATUS NVENCAPI NvEncUnlockInputBuffer(void * encoder,NV_ENC_INPUT_PTR inputBuffer)
```

Комментарий исходника

```
\brief Unlocks the input buffer

This function is used to unlock the input buffer memory previously locked for
uploading YUV pixel data. The input buffer must be unlocked before being used
again for encoding, otherwise NvEncodeAPI will fail the ::NvEncEncodePicture()

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] inputBuffer
  Pointer to the input buffer that is being unlocked.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845418"></a>

## NvEncGetEncodeStats

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3762 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetEncodeStats(void * encoder,NV_ENC_STAT * encodeStats)
```

Комментарий исходника

```
\brief Get encoding statistics.

This function is used to retrieve the encoding statistics.
This API is not supported when encode device type is CUDA.
Note that this API will be removed in future Video Codec SDK release.
Clients should use NvEncLockBitstream() API to retrieve the encoding statistics.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] encodeStats
  Pointer to the ::_NV_ENC_STAT structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845419"></a>

## NvEncGetSequenceParams

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3799 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetSequenceParams(void * encoder,NV_ENC_SEQUENCE_PARAM_PAYLOAD * sequenceParamPayload)
```

Комментарий исходника

```
\brief Get encoded sequence and picture header.

This function can be used to retrieve the sequence and picture header out of
band. The client must call this function only after the encoder has been
initialized using ::NvEncInitializeEncoder() function. The client must
allocate the memory where the NvEncodeAPI interface can copy the bitstream
header and pass the pointer to the memory in NV_ENC_SEQUENCE_PARAM_PAYLOAD::spsppsBuffer.
The size of buffer is passed in the field  NV_ENC_SEQUENCE_PARAM_PAYLOAD::inBufferSize.
The NvEncodeAPI interface will copy the bitstream header payload and returns
the actual size of the bitstream header in the field
NV_ENC_SEQUENCE_PARAM_PAYLOAD::outSPSPPSPayloadSize.
The client must call  ::NvEncGetSequenceParams() function from the same thread which is
being used to call ::NvEncEncodePicture() function.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] sequenceParamPayload
  Pointer to the ::_NV_ENC_SEQUENCE_PARAM_PAYLOAD structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845420"></a>

## NvEncGetSequenceParamEx

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3838 · prototype

```
NVENCSTATUS NVENCAPI NvEncGetSequenceParamEx(void * encoder,NV_ENC_INITIALIZE_PARAMS * encInitParams,NV_ENC_SEQUENCE_PARAM_PAYLOAD * sequenceParamPayload)
```

Комментарий исходника

```
\brief Get sequence and picture header.

This function can be used to retrieve the sequence and picture header out of band, even when
encoder has not been initialized using ::NvEncInitializeEncoder() function.
The client must allocate the memory where the NvEncodeAPI interface can copy the bitstream
header and pass the pointer to the memory in NV_ENC_SEQUENCE_PARAM_PAYLOAD::spsppsBuffer.
The size of buffer is passed in the field  NV_ENC_SEQUENCE_PARAM_PAYLOAD::inBufferSize.
If encoder has not been initialized using ::NvEncInitializeEncoder() function, client must
send NV_ENC_INITIALIZE_PARAMS as input. The NV_ENC_INITIALIZE_PARAMS passed must be same as the
one which will be used for initializing encoder using ::NvEncInitializeEncoder() function later.
If encoder is already initialized using ::NvEncInitializeEncoder() function, the provided
NV_ENC_INITIALIZE_PARAMS structure is ignored. The NvEncodeAPI interface will copy the bitstream
header payload and returns the actual size of the bitstream header in the field
NV_ENC_SEQUENCE_PARAM_PAYLOAD::outSPSPPSPayloadSize. The client must call  ::NvEncGetSequenceParamsEx()
function from the same thread which is being used to call ::NvEncEncodePicture() function.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] encInitParams
  Pointer to the _NV_ENC_INITIALIZE_PARAMS structure.
\param [in,out] sequenceParamPayload
  Pointer to the ::_NV_ENC_SEQUENCE_PARAM_PAYLOAD structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845421"></a>

## NvEncRegisterAsyncEvent

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3869 · prototype

```
NVENCSTATUS NVENCAPI NvEncRegisterAsyncEvent(void * encoder,NV_ENC_EVENT_PARAMS * eventParams)
```

Комментарий исходника

```
\brief Register event for notification to encoding completion.

This function is used to register the completion event with NvEncodeAPI
interface. The event is required when the client has configured the encoder to
work in asynchronous mode. In this mode the client needs to send a completion
event with every output buffer. The NvEncodeAPI interface will signal the
completion of the encoding process using this event. Only after the event is
signaled the client can get the encoded data using ::NvEncLockBitstream() function.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] eventParams
  Pointer to the ::_NV_ENC_EVENT_PARAMS structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845422"></a>

## NvEncUnregisterAsyncEvent

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3898 · prototype

```
NVENCSTATUS NVENCAPI NvEncUnregisterAsyncEvent(void * encoder,NV_ENC_EVENT_PARAMS * eventParams)
```

Комментарий исходника

```
\brief Unregister completion event.

This function is used to unregister completion event which has been previously
registered using ::NvEncRegisterAsyncEvent() function. The client must unregister
all events before destroying the encoder using ::NvEncDestroyEncoder() function.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] eventParams
  Pointer to the ::_NV_ENC_EVENT_PARAMS structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845423"></a>

## NvEncMapInputResource

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3937 · prototype

```
NVENCSTATUS NVENCAPI NvEncMapInputResource(void * encoder,NV_ENC_MAP_INPUT_RESOURCE * mapInputResParams)
```

Комментарий исходника

```
\brief Map an externally created input resource pointer for encoding.

Maps an externally allocated input resource [using and returns a NV_ENC_INPUT_PTR
which can be used for encoding in the ::NvEncEncodePicture() function. The
mapped resource is returned in the field NV_ENC_MAP_INPUT_RESOURCE::outputResourcePtr.
The NvEncodeAPI interface also returns the buffer format of the mapped resource
in the field NV_ENC_MAP_INPUT_RESOURCE::outbufferFmt.
This function provides synchronization guarantee that any graphics work submitted
on the input buffer is completed before the buffer is used for encoding. This is
also true for compute (i.e. CUDA) work, provided that the previous workload using
the input resource was submitted to the default stream.
The client should not access any input buffer while they are mapped by the encoder.
For D3D12 interface type, this function does not provide synchronization guarantee.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] mapInputResParams
  Pointer to the ::_NV_ENC_MAP_INPUT_RESOURCE structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_RESOURCE_NOT_REGISTERED \n
::NV_ENC_ERR_MAP_FAILED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845424"></a>

## NvEncUnmapInputResource

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 3972 · prototype

```
NVENCSTATUS NVENCAPI NvEncUnmapInputResource(void * encoder,NV_ENC_INPUT_PTR mappedInputBuffer)
```

Комментарий исходника

```
\brief  UnMaps a NV_ENC_INPUT_PTR  which was mapped for encoding


UnMaps an input buffer which was previously mapped using ::NvEncMapInputResource()
API. The mapping created using ::NvEncMapInputResource() should be invalidated
using this API before the external resource is destroyed by the client. The client
must unmap the buffer after ::NvEncLockBitstream() API returns successfully for encode
work submitted using the mapped input buffer.


\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] mappedInputBuffer
  Pointer to the NV_ENC_INPUT_PTR

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_RESOURCE_NOT_REGISTERED \n
::NV_ENC_ERR_RESOURCE_NOT_MAPPED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845425"></a>

## NvEncDestroyEncoder

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4002 · prototype

```
NVENCSTATUS NVENCAPI NvEncDestroyEncoder(void * encoder)
```

Комментарий исходника

```
\brief Destroy Encoding Session

Destroys the encoder session previously created using ::NvEncOpenEncodeSession()
function. The client must flush the encoder before freeing any resources. In order
to flush the encoder the client must pass a NULL encode picture packet and either
wait for the ::NvEncEncodePicture() function to return in synchronous mode or wait
for the flush event to be signaled by the encoder in asynchronous mode.
The client must free all the input and output resources created using the
NvEncodeAPI interface before destroying the encoder. If the client is operating
in asynchronous mode, it must also unregister the completion events previously
registered.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845426"></a>

## NvEncInvalidateRefFrames

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4035 · prototype

```
NVENCSTATUS NVENCAPI NvEncInvalidateRefFrames(void * encoder,uint64_t invalidRefFrameTimeStamp)
```

Комментарий исходника

```
\brief Invalidate reference frames

Invalidates reference frame based on the time stamp provided by the client.
The encoder marks any reference frames or any frames which have been reconstructed
using the corrupt frame as invalid for motion estimation and uses older reference
frames for motion estimation. The encoder forces the current frame to be encoded
as an intra frame if no reference frames are left after invalidation process.
This is useful for low latency application for error resiliency. The client
is recommended to set NV_ENC_CONFIG_H264::maxNumRefFrames to a large value so
that encoder can keep a backup of older reference frames in the DPB and can use them
for motion estimation when the newer reference frames have been invalidated.
This API can be called multiple times.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] invalidRefFrameTimeStamp
  Timestamp of the invalid reference frames which needs to be invalidated.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845427"></a>

## NvEncOpenEncodeSessionEx

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4065 · prototype

```
NVENCSTATUS NVENCAPI NvEncOpenEncodeSessionEx(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS * openSessionExParams,void ** encoder)
```

Комментарий исходника

```
\brief Opens an encoding session.

Opens an encoding session and returns a pointer to the encoder interface in
the \p **encoder parameter. The client should start encoding process by calling
this API first.
The client must pass a pointer to IDirect3DDevice9 device or CUDA context in the \p *device parameter.
For the OpenGL interface, \p device must be NULL. An OpenGL context must be current when
calling all NvEncodeAPI functions.
If the creation of encoder session fails, the client must call ::NvEncDestroyEncoder API
before exiting.

\param [in] openSessionExParams
   Pointer to a ::NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS structure.
\param [out] encoder
   Encode Session pointer to the NvEncodeAPI interface.
\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_NO_ENCODE_DEVICE \n
::NV_ENC_ERR_UNSUPPORTED_DEVICE \n
::NV_ENC_ERR_INVALID_DEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845428"></a>

## NvEncRegisterResource

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4095 · prototype

```
NVENCSTATUS NVENCAPI NvEncRegisterResource(void * encoder,NV_ENC_REGISTER_RESOURCE * registerResParams)
```

Комментарий исходника

```
\brief Registers a resource with the Nvidia Video Encoder Interface.

Registers a resource with the Nvidia Video Encoder Interface for book keeping.
The client is expected to pass the registered resource handle as well, while calling ::NvEncMapInputResource API.

\param [in] encoder
  Pointer to the NVEncodeAPI interface.

\param [in] registerResParams
  Pointer to a ::_NV_ENC_REGISTER_RESOURCE structure

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_RESOURCE_REGISTER_FAILED \n
::NV_ENC_ERR_GENERIC \n
::NV_ENC_ERR_UNIMPLEMENTED \n
```

<a id="sym-1845429"></a>

## NvEncUnregisterResource

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4126 · prototype

```
NVENCSTATUS NVENCAPI NvEncUnregisterResource(void * encoder,NV_ENC_REGISTERED_PTR registeredResource)
```

Комментарий исходника

```
\brief Unregisters a resource previously registered with the Nvidia Video Encoder Interface.

Unregisters a resource previously registered with the Nvidia Video Encoder Interface.
The client is expected to unregister any resource that it has registered with the
Nvidia Video Encoder Interface before destroying the resource.

\param [in] encoder
  Pointer to the NVEncodeAPI interface.

\param [in] registeredResource
  The registered resource pointer that was returned in ::NvEncRegisterResource.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_RESOURCE_NOT_REGISTERED \n
::NV_ENC_ERR_GENERIC \n
::NV_ENC_ERR_UNIMPLEMENTED \n
```

<a id="sym-1845430"></a>

## NvEncReconfigureEncoder

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4160 · prototype

```
NVENCSTATUS NVENCAPI NvEncReconfigureEncoder(void * encoder,NV_ENC_RECONFIGURE_PARAMS * reInitEncodeParams)
```

Комментарий исходника

```
\brief Reconfigure an existing encoding session.

Reconfigure an existing encoding session.
The client should call this API to change/reconfigure the parameter passed during
NvEncInitializeEncoder API call.
Currently Reconfiguration of following are not supported.
Change in GOP structure.
Change in sync-Async mode.
Change in MaxWidth & MaxHeight.
Change in PTD mode.

Resolution change is possible only if maxEncodeWidth & maxEncodeHeight of NV_ENC_INITIALIZE_PARAMS
is set while creating encoder session.

\param [in] encoder
  Pointer to the NVEncodeAPI interface.

\param [in] reInitEncodeParams
   Pointer to a ::NV_ENC_RECONFIGURE_PARAMS structure.
\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_NO_ENCODE_DEVICE \n
::NV_ENC_ERR_UNSUPPORTED_DEVICE \n
::NV_ENC_ERR_INVALID_DEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845431"></a>

## NvEncCreateMVBuffer

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4191 · prototype

```
NVENCSTATUS NVENCAPI NvEncCreateMVBuffer(void * encoder,NV_ENC_CREATE_MV_BUFFER * createMVBufferParams)
```

Комментарий исходника

```
\brief Allocates output MV buffer for ME only mode.

This function is used to allocate an output MV buffer. The size of the mvBuffer is
dependent on the frame height and width of the last ::NvEncCreateInputBuffer() call.
The NV_ENC_OUTPUT_PTR returned by the NvEncodeAPI interface in the
::NV_ENC_CREATE_MV_BUFFER::mvBuffer field should be used in
::NvEncRunMotionEstimationOnly() API.
Client must lock ::NV_ENC_CREATE_MV_BUFFER::mvBuffer using ::NvEncLockBitstream() API to get the motion vector data.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in,out] createMVBufferParams
 Pointer to the ::NV_ENC_CREATE_MV_BUFFER structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845432"></a>

## NvEncDestroyMVBuffer

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4219 · prototype

```
NVENCSTATUS NVENCAPI NvEncDestroyMVBuffer(void * encoder,NV_ENC_OUTPUT_PTR mvBuffer)
```

Комментарий исходника

```
\brief Release an output MV buffer for ME only mode.

This function is used to release the output MV buffer allocated using
the ::NvEncCreateMVBuffer() function. The client must release the output
mvBuffer using this function before destroying the encoder session.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] mvBuffer
  Pointer to the mvBuffer being released.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845433"></a>

## NvEncRunMotionEstimationOnly

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4250 · prototype

```
NVENCSTATUS NVENCAPI NvEncRunMotionEstimationOnly(void * encoder,NV_ENC_MEONLY_PARAMS * meOnlyParams)
```

Комментарий исходника

```
\brief Submit an input picture and reference frame for motion estimation in ME only mode.

This function is used to submit the input frame and reference frame for motion
estimation. The ME parameters are passed using *meOnlyParams which is a pointer
to ::_NV_ENC_MEONLY_PARAMS structure.
Client must lock ::NV_ENC_CREATE_MV_BUFFER::mvBuffer using ::NvEncLockBitstream() API to get the motion vector data.
to get motion vector data.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] meOnlyParams
  Pointer to the ::_NV_ENC_MEONLY_PARAMS structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
::NV_ENC_ERR_NEED_MORE_INPUT \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
```

<a id="sym-1845434"></a>

## NvEncodeAPIGetMaxSupportedVersion

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4268 · prototype

```
NVENCSTATUS NVENCAPI NvEncodeAPIGetMaxSupportedVersion(uint32_t * version)
```

Комментарий исходника

```
\brief Get the largest NvEncodeAPI version supported by the driver.

This function can be used by clients to determine if the driver supports
the NvEncodeAPI header the application was compiled with.

\param [out] version
  Pointer to the requested value. The 4 least significant bits in the returned
  indicate the minor version and the rest of the bits indicate the major
  version of the largest supported version.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_ERR_INVALID_PTR \n
```

<a id="sym-1845435"></a>

## NvEncGetLastErrorString

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4284 · prototype

```
const char * NVENCAPI NvEncGetLastErrorString(void * encoder)
```

Комментарий исходника

```
\brief Get the description of the last error reported by the API.

This function returns a null-terminated string that can be used by clients to better understand the reason
for failure of a previous API call.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.

\return
  Pointer to buffer containing the details of the last error encountered by the API.
```

<a id="sym-1845436"></a>

## NvEncLookaheadPicture

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4311 · prototype

```
NVENCSTATUS NVENCAPI NvEncLookaheadPicture(void * encoder,NV_ENC_LOOKAHEAD_PIC_PARAMS * lookaheadParamas)
```

Комментарий исходника

```
\brief Submit an input picture for lookahead.

This function can be used by clients to submit input frame for lookahead. Client could call this function 
NV_ENC_INITIALIZE_PARAMS::lookaheadDepth plus one number of frames, before calling NvEncEncodePicture() for the first frame.

\param [in] encoder
  Pointer to the NvEncodeAPI interface.
\param [in] lookaheadParams
  Pointer to the ::_NV_ENC_LOOKAHEAD_PIC_PARAMS structure.

\return
::NV_ENC_SUCCESS \n
::NV_ENC_NEED_MORE_INPUT \n  should we return this error is lookahead queue is not full? 
::NV_ENC_ERR_INVALID_PTR \n
::NV_ENC_ERR_ENCODER_NOT_INITIALIZED \n
::NV_ENC_ERR_GENERIC \n
::NV_ENC_ERR_INVALID_ENCODERDEVICE \n
::NV_ENC_ERR_DEVICE_NOT_EXIST \n
::NV_ENC_ERR_UNSUPPORTED_PARAM \n
::NV_ENC_ERR_OUT_OF_MEMORY \n
::NV_ENC_ERR_INVALID_PARAM \n
::NV_ENC_ERR_INVALID_VERSION \n
```

<a id="sym-1845437"></a>

## NvEncodeAPICreateInstance

Source/ThirdParty/NVIDIA/nvEncode/nvEncodeAPI.h, строка 4439 · prototype

```
NVENCSTATUS NVENCAPI NvEncodeAPICreateInstance(NV_ENCODE_API_FUNCTION_LIST * functionList)
```

Комментарий исходника

```
\ingroup ENCODE_FUNC
Entry Point to the NvEncodeAPI interface.

Creates an instance of the NvEncodeAPI interface, and populates the
pFunctionList with function pointers to the API routines implemented by the
NvEncodeAPI interface.

\param [out] functionList

\return
::NV_ENC_SUCCESS
::NV_ENC_ERR_INVALID_PTR
```

<a id="sym-1845438"></a>

## NvShfl

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 53 · function

```
int NvShfl(int val,uint srcLane,int width=NV_WARP_SIZE)
```

AST · строки 53–63

```
55 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
56 Записывает в g_NvidiaExt[index].src0u.x значение val
57 Записывает в g_NvidiaExt[index].src0u.y значение srcLane
58 Записывает в g_NvidiaExt[index].src0u.z значение __NvGetShflMaskFromWidth(width)
59 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL
62 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845439"></a>

## NvShfl

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 65 · function

```
int2 NvShfl(int2 val,uint srcLane,int width=NV_WARP_SIZE)
```

AST · строки 65–70

```
67 Объявляет — int x = NvShfl(val.x, srcLane, width);
68 Объявляет — int y = NvShfl(val.y, srcLane, width);
69 Возвращает int2(x, y)
```

<a id="sym-1845440"></a>

## NvShfl

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 72 · function

```
int4 NvShfl(int4 val,uint srcLane,int width=NV_WARP_SIZE)
```

AST · строки 72–79

```
74 Объявляет — int x = NvShfl(val.x, srcLane, width);
75 Объявляет — int y = NvShfl(val.y, srcLane, width);
76 Объявляет — int z = NvShfl(val.z, srcLane, width);
77 Объявляет — int w = NvShfl(val.w, srcLane, width);
78 Возвращает int4(x, y, z, w)
```

<a id="sym-1845441"></a>

## NvShflUp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 84 · function

```
int NvShflUp(int val,uint delta,int width=NV_WARP_SIZE)
```

AST · строки 84–92

```
86 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
87 Записывает в g_NvidiaExt[index].src0u.x значение val
88 Записывает в g_NvidiaExt[index].src0u.y значение delta
89 Записывает в g_NvidiaExt[index].src0u.z значение (NV_WARP_SIZE - width) << 8
90 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL_UP
91 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845442"></a>

## NvShflDown

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 97 · function

```
int NvShflDown(int val,uint delta,int width=NV_WARP_SIZE)
```

AST · строки 97–105

```
99 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
100 Записывает в g_NvidiaExt[index].src0u.x значение val
101 Записывает в g_NvidiaExt[index].src0u.y значение delta
102 Записывает в g_NvidiaExt[index].src0u.z значение __NvGetShflMaskFromWidth(width)
103 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL_DOWN
104 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845443"></a>

## NvShflXor

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 110 · function

```
int NvShflXor(int val,uint laneMask,int width=NV_WARP_SIZE)
```

AST · строки 110–118

```
112 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
113 Записывает в g_NvidiaExt[index].src0u.x значение val
114 Записывает в g_NvidiaExt[index].src0u.y значение laneMask
115 Записывает в g_NvidiaExt[index].src0u.z значение __NvGetShflMaskFromWidth(width)
116 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL_XOR
117 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845444"></a>

## NvAny

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 126 · function

```
uint NvAny(int predicate)
```

AST · строки 126–132

```
128 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
129 Записывает в g_NvidiaExt[index].src0u.x значение predicate
130 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_VOTE_ANY
131 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845445"></a>

## NvAll

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 135 · function

```
uint NvAll(int predicate)
```

AST · строки 135–141

```
137 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
138 Записывает в g_NvidiaExt[index].src0u.x значение predicate
139 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_VOTE_ALL
140 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845446"></a>

## NvBallot

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 144 · function

```
uint NvBallot(int predicate)
```

AST · строки 144–150

```
146 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
147 Записывает в g_NvidiaExt[index].src0u.x значение predicate
148 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_VOTE_BALLOT
149 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845447"></a>

## NvGetLaneId

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 158 · function

```
int NvGetLaneId()
```

AST · строки 158–163

```
160 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
161 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_GET_LANE_ID
162 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845448"></a>

## NvGetSpecial

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 166 · function

```
uint NvGetSpecial(uint subOpCode)
```

Возвращает результат __NvGetSpecial с аргументами subOpCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает __NvGetSpecial(subOpCode)
```

<a id="sym-1845449"></a>

## NvInterlockedAddFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 180 · function

```
uint NvInterlockedAddFp16x2(RWByteAddressBuffer uav,uint byteAddress,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845450"></a>

## NvInterlockedMinFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 185 · function

```
uint NvInterlockedMinFp16x2(RWByteAddressBuffer uav,uint byteAddress,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845451"></a>

## NvInterlockedMaxFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 190 · function

```
uint NvInterlockedMaxFp16x2(RWByteAddressBuffer uav,uint byteAddress,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845452"></a>

## NvInterlockedAddFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 197 · function

```
uint NvInterlockedAddFp16x2(RWByteAddressBuffer uav,uint byteAddress,float2 val)
```

AST · строки 197–200

```
199 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-1845453"></a>

## NvInterlockedMinFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 202 · function

```
uint NvInterlockedMinFp16x2(RWByteAddressBuffer uav,uint byteAddress,float2 val)
```

AST · строки 202–205

```
204 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-1845454"></a>

## NvInterlockedMaxFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 207 · function

```
uint NvInterlockedMaxFp16x2(RWByteAddressBuffer uav,uint byteAddress,float2 val)
```

AST · строки 207–210

```
209 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-1845455"></a>

## NvInterlockedAddFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 221 · function

```
uint NvInterlockedAddFp16x2(RWTexture1D<float2> uav,uint address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845456"></a>

## NvInterlockedMinFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 226 · function

```
uint NvInterlockedMinFp16x2(RWTexture1D<float2> uav,uint address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845457"></a>

## NvInterlockedMaxFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 231 · function

```
uint NvInterlockedMaxFp16x2(RWTexture1D<float2> uav,uint address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845458"></a>

## NvInterlockedAddFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 236 · function

```
uint NvInterlockedAddFp16x2(RWTexture2D<float2> uav,uint2 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845459"></a>

## NvInterlockedMinFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 241 · function

```
uint NvInterlockedMinFp16x2(RWTexture2D<float2> uav,uint2 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845460"></a>

## NvInterlockedMaxFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 246 · function

```
uint NvInterlockedMaxFp16x2(RWTexture2D<float2> uav,uint2 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845461"></a>

## NvInterlockedAddFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 251 · function

```
uint NvInterlockedAddFp16x2(RWTexture3D<float2> uav,uint3 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845462"></a>

## NvInterlockedMinFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 256 · function

```
uint NvInterlockedMinFp16x2(RWTexture3D<float2> uav,uint3 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845463"></a>

## NvInterlockedMaxFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 261 · function

```
uint NvInterlockedMaxFp16x2(RWTexture3D<float2> uav,uint3 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845464"></a>

## NvInterlockedAddFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 268 · function

```
uint NvInterlockedAddFp16x2(RWTexture1D<float2> uav,uint address,float2 val)
```

AST · строки 268–271

```
270 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-1845465"></a>

## NvInterlockedMinFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 273 · function

```
uint NvInterlockedMinFp16x2(RWTexture1D<float2> uav,uint address,float2 val)
```

AST · строки 273–276

```
275 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-1845466"></a>

## NvInterlockedMaxFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 278 · function

```
uint NvInterlockedMaxFp16x2(RWTexture1D<float2> uav,uint address,float2 val)
```

AST · строки 278–281

```
280 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-1845467"></a>

## NvInterlockedAddFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 283 · function

```
uint NvInterlockedAddFp16x2(RWTexture2D<float2> uav,uint2 address,float2 val)
```

AST · строки 283–286

```
285 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-1845468"></a>

## NvInterlockedMinFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 288 · function

```
uint NvInterlockedMinFp16x2(RWTexture2D<float2> uav,uint2 address,float2 val)
```

AST · строки 288–291

```
290 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-1845469"></a>

## NvInterlockedMaxFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 293 · function

```
uint NvInterlockedMaxFp16x2(RWTexture2D<float2> uav,uint2 address,float2 val)
```

AST · строки 293–296

```
295 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-1845470"></a>

## NvInterlockedAddFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 298 · function

```
uint NvInterlockedAddFp16x2(RWTexture3D<float2> uav,uint3 address,float2 val)
```

AST · строки 298–301

```
300 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-1845471"></a>

## NvInterlockedMinFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 303 · function

```
uint NvInterlockedMinFp16x2(RWTexture3D<float2> uav,uint3 address,float2 val)
```

AST · строки 303–306

```
305 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-1845472"></a>

## NvInterlockedMaxFp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 308 · function

```
uint NvInterlockedMaxFp16x2(RWTexture3D<float2> uav,uint3 address,float2 val)
```

AST · строки 308–311

```
310 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-1845473"></a>

## NvInterlockedAddFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 323 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture1D<float4> uav,uint address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845474"></a>

## NvInterlockedMinFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 328 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture1D<float4> uav,uint address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845475"></a>

## NvInterlockedMaxFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 333 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture1D<float4> uav,uint address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845476"></a>

## NvInterlockedAddFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 338 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture2D<float4> uav,uint2 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845477"></a>

## NvInterlockedMinFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 343 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture2D<float4> uav,uint2 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845478"></a>

## NvInterlockedMaxFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 348 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture2D<float4> uav,uint2 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845479"></a>

## NvInterlockedAddFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 353 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture3D<float4> uav,uint3 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845480"></a>

## NvInterlockedMinFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 358 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture3D<float4> uav,uint3 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845481"></a>

## NvInterlockedMaxFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 363 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture3D<float4> uav,uint3 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845482"></a>

## NvInterlockedAddFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 369 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture1D<float4> uav,uint address,float4 val)
```

AST · строки 369–372

```
371 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-1845483"></a>

## NvInterlockedMinFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 374 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture1D<float4> uav,uint address,float4 val)
```

AST · строки 374–377

```
376 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-1845484"></a>

## NvInterlockedMaxFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 379 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture1D<float4> uav,uint address,float4 val)
```

AST · строки 379–382

```
381 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-1845485"></a>

## NvInterlockedAddFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 384 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture2D<float4> uav,uint2 address,float4 val)
```

AST · строки 384–387

```
386 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-1845486"></a>

## NvInterlockedMinFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 389 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture2D<float4> uav,uint2 address,float4 val)
```

AST · строки 389–392

```
391 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-1845487"></a>

## NvInterlockedMaxFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 394 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture2D<float4> uav,uint2 address,float4 val)
```

AST · строки 394–397

```
396 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-1845488"></a>

## NvInterlockedAddFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 399 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture3D<float4> uav,uint3 address,float4 val)
```

AST · строки 399–402

```
401 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-1845489"></a>

## NvInterlockedMinFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 404 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture3D<float4> uav,uint3 address,float4 val)
```

AST · строки 404–407

```
406 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-1845490"></a>

## NvInterlockedMaxFp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 409 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture3D<float4> uav,uint3 address,float4 val)
```

AST · строки 409–412

```
411 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-1845491"></a>

## NvInterlockedAddFp32

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 423 · function

```
float NvInterlockedAddFp32(RWByteAddressBuffer uav,uint byteAddress,float val)
```

Возвращает результат __NvAtomicAddFP32 с аргументами uav, byteAddress, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает __NvAtomicAddFP32(uav, byteAddress, val)
```

<a id="sym-1845492"></a>

## NvInterlockedAddFp32

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 435 · function

```
float NvInterlockedAddFp32(RWTexture1D<float> uav,uint address,float val)
```

Возвращает результат __NvAtomicAddFP32 с аргументами uav, address, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает __NvAtomicAddFP32(uav, address, val)
```

<a id="sym-1845493"></a>

## NvInterlockedAddFp32

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 440 · function

```
float NvInterlockedAddFp32(RWTexture2D<float> uav,uint2 address,float val)
```

Возвращает результат __NvAtomicAddFP32 с аргументами uav, address, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает __NvAtomicAddFP32(uav, address, val)
```

<a id="sym-1845494"></a>

## NvInterlockedAddFp32

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 445 · function

```
float NvInterlockedAddFp32(RWTexture3D<float> uav,uint3 address,float val)
```

Возвращает результат __NvAtomicAddFP32 с аргументами uav, address, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает __NvAtomicAddFP32(uav, address, val)
```

<a id="sym-1845495"></a>

## NvInterlockedAddUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 460 · function

```
uint2 NvInterlockedAddUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845496"></a>

## NvInterlockedMaxUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 465 · function

```
uint2 NvInterlockedMaxUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845497"></a>

## NvInterlockedMinUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 470 · function

```
uint2 NvInterlockedMinUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845498"></a>

## NvInterlockedAndUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 475 · function

```
uint2 NvInterlockedAndUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_AND)
```

<a id="sym-1845499"></a>

## NvInterlockedOrUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 480 · function

```
uint2 NvInterlockedOrUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_OR)
```

<a id="sym-1845500"></a>

## NvInterlockedXorUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 485 · function

```
uint2 NvInterlockedXorUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_XOR)
```

<a id="sym-1845501"></a>

## NvInterlockedCompareExchangeUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 490 · function

```
uint2 NvInterlockedCompareExchangeUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 compare_value,uint2 value)
```

Возвращает результат __NvAtomicCompareExchangeUINT64 с аргументами uav, byteAddress, compare_value, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает __NvAtomicCompareExchangeUINT64(uav, byteAddress, compare_value, value)
```

<a id="sym-1845502"></a>

## NvInterlockedExchangeUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 495 · function

```
uint2 NvInterlockedExchangeUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_SWAP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_SWAP)
```

<a id="sym-1845503"></a>

## NvInterlockedAddUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 507 · function

```
uint2 NvInterlockedAddUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845504"></a>

## NvInterlockedMaxUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 512 · function

```
uint2 NvInterlockedMaxUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845505"></a>

## NvInterlockedMinUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 517 · function

```
uint2 NvInterlockedMinUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845506"></a>

## NvInterlockedAndUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 522 · function

```
uint2 NvInterlockedAndUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_AND)
```

<a id="sym-1845507"></a>

## NvInterlockedOrUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 527 · function

```
uint2 NvInterlockedOrUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_OR)
```

<a id="sym-1845508"></a>

## NvInterlockedXorUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 532 · function

```
uint2 NvInterlockedXorUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_XOR)
```

<a id="sym-1845509"></a>

## NvInterlockedCompareExchangeUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 537 · function

```
uint2 NvInterlockedCompareExchangeUint64(RWTexture1D<uint2> uav,uint address,uint2 compare_value,uint2 value)
```

Возвращает результат __NvAtomicCompareExchangeUINT64 с аргументами uav, address, compare_value, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает __NvAtomicCompareExchangeUINT64(uav, address, compare_value, value)
```

<a id="sym-1845510"></a>

## NvInterlockedExchangeUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 542 · function

```
uint2 NvInterlockedExchangeUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_SWAP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_SWAP)
```

<a id="sym-1845511"></a>

## NvInterlockedAddUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 547 · function

```
uint2 NvInterlockedAddUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845512"></a>

## NvInterlockedMaxUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 552 · function

```
uint2 NvInterlockedMaxUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845513"></a>

## NvInterlockedMinUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 557 · function

```
uint2 NvInterlockedMinUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845514"></a>

## NvInterlockedAndUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 562 · function

```
uint2 NvInterlockedAndUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_AND)
```

<a id="sym-1845515"></a>

## NvInterlockedOrUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 567 · function

```
uint2 NvInterlockedOrUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_OR)
```

<a id="sym-1845516"></a>

## NvInterlockedXorUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 572 · function

```
uint2 NvInterlockedXorUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_XOR)
```

<a id="sym-1845517"></a>

## NvInterlockedCompareExchangeUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 577 · function

```
uint2 NvInterlockedCompareExchangeUint64(RWTexture2D<uint2> uav,uint2 address,uint2 compare_value,uint2 value)
```

Возвращает результат __NvAtomicCompareExchangeUINT64 с аргументами uav, address, compare_value, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает __NvAtomicCompareExchangeUINT64(uav, address, compare_value, value)
```

<a id="sym-1845518"></a>

## NvInterlockedExchangeUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 582 · function

```
uint2 NvInterlockedExchangeUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_SWAP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_SWAP)
```

<a id="sym-1845519"></a>

## NvInterlockedAddUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 587 · function

```
uint2 NvInterlockedAddUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_ADD)
```

<a id="sym-1845520"></a>

## NvInterlockedMaxUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 592 · function

```
uint2 NvInterlockedMaxUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MAX)
```

<a id="sym-1845521"></a>

## NvInterlockedMinUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 597 · function

```
uint2 NvInterlockedMinUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MIN)
```

<a id="sym-1845522"></a>

## NvInterlockedAndUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 602 · function

```
uint2 NvInterlockedAndUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–605

```
604 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_AND)
```

<a id="sym-1845523"></a>

## NvInterlockedOrUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 607 · function

```
uint2 NvInterlockedOrUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_OR)
```

<a id="sym-1845524"></a>

## NvInterlockedXorUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 612 · function

```
uint2 NvInterlockedXorUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_XOR)
```

<a id="sym-1845525"></a>

## NvInterlockedCompareExchangeUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 617 · function

```
uint2 NvInterlockedCompareExchangeUint64(RWTexture3D<uint2> uav,uint3 address,uint2 compare_value,uint2 value)
```

Возвращает результат __NvAtomicCompareExchangeUINT64 с аргументами uav, address, compare_value, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает __NvAtomicCompareExchangeUINT64(uav, address, compare_value, value)
```

<a id="sym-1845526"></a>

## NvInterlockedExchangeUint64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 622 · function

```
uint2 NvInterlockedExchangeUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_SWAP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_SWAP)
```

<a id="sym-1845527"></a>

## NvGetShadingRate

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 632 · function

```
uint3 NvGetShadingRate()
```

AST · строки 632–642

```
634 Объявляет — uint3 shadingRate = (uint3)0;
635 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
636 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_GET_SHADING_RATE
637 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 3
638 Записывает в shadingRate.x значение g_NvidiaExt.IncrementCounter()
639 Записывает в shadingRate.y значение g_NvidiaExt.IncrementCounter()
640 Записывает в shadingRate.z значение g_NvidiaExt.IncrementCounter()
641 Возвращает shadingRate
```

<a id="sym-1845528"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 644 · function

```
float NvEvaluateAttributeAtSampleForVPRS(float attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 644–655

```
646 Объявляет — float value = (float)0;
647 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
648 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
649 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
650 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
651 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
652 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
653 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
654 Возвращает value
```

<a id="sym-1845529"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 657 · function

```
float2 NvEvaluateAttributeAtSampleForVPRS(float2 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 657–669

```
659 Объявляет — float2 value = (float2)0;
660 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
661 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
662 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
663 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
664 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
665 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
666 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
667 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
668 Возвращает value
```

<a id="sym-1845530"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 671 · function

```
float3 NvEvaluateAttributeAtSampleForVPRS(float3 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 671–684

```
673 Объявляет — float3 value = (float3)0;
674 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
675 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
676 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
677 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
678 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
679 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
680 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
681 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
682 Записывает в value.z значение asfloat(g_NvidiaExt.IncrementCounter())
683 Возвращает value
```

<a id="sym-1845531"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 686 · function

```
float4 NvEvaluateAttributeAtSampleForVPRS(float4 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 686–700

```
688 Объявляет — float4 value = (float4)0;
689 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
690 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
691 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
692 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
693 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
694 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
695 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
696 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
697 Записывает в value.z значение asfloat(g_NvidiaExt.IncrementCounter())
698 Записывает в value.w значение asfloat(g_NvidiaExt.IncrementCounter())
699 Возвращает value
```

<a id="sym-1845532"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 702 · function

```
int NvEvaluateAttributeAtSampleForVPRS(int attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 702–713

```
704 Объявляет — int value = (int)0;
705 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
706 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
707 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
708 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
709 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
710 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
711 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
712 Возвращает value
```

<a id="sym-1845533"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 715 · function

```
int2 NvEvaluateAttributeAtSampleForVPRS(int2 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 715–727

```
717 Объявляет — int2 value = (int2)0;
718 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
719 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
720 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
721 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
722 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
723 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
724 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
725 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
726 Возвращает value
```

<a id="sym-1845534"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 729 · function

```
int3 NvEvaluateAttributeAtSampleForVPRS(int3 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 729–742

```
731 Объявляет — int3 value = (int3)0;
732 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
733 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
734 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
735 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
736 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
737 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
738 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
739 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
740 Записывает в value.z значение asint(g_NvidiaExt.IncrementCounter())
741 Возвращает value
```

<a id="sym-1845535"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 744 · function

```
int4 NvEvaluateAttributeAtSampleForVPRS(int4 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 744–758

```
746 Объявляет — int4 value = (int4)0;
747 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
748 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
749 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
750 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
751 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
752 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
753 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
754 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
755 Записывает в value.z значение asint(g_NvidiaExt.IncrementCounter())
756 Записывает в value.w значение asint(g_NvidiaExt.IncrementCounter())
757 Возвращает value
```

<a id="sym-1845536"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 760 · function

```
uint NvEvaluateAttributeAtSampleForVPRS(uint attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 760–771

```
762 Объявляет — uint value = (uint)0;
763 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
764 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
765 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
766 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
767 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
768 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
769 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
770 Возвращает value
```

<a id="sym-1845537"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 773 · function

```
uint2 NvEvaluateAttributeAtSampleForVPRS(uint2 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 773–785

```
775 Объявляет — uint2 value = (uint2)0;
776 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
777 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
778 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
779 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
780 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
781 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
782 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
783 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
784 Возвращает value
```

<a id="sym-1845538"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 787 · function

```
uint3 NvEvaluateAttributeAtSampleForVPRS(uint3 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 787–800

```
789 Объявляет — uint3 value = (uint3)0;
790 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
791 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
792 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
793 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
794 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
795 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
796 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
797 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
798 Записывает в value.z значение asuint(g_NvidiaExt.IncrementCounter())
799 Возвращает value
```

<a id="sym-1845539"></a>

## NvEvaluateAttributeAtSampleForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 802 · function

```
uint4 NvEvaluateAttributeAtSampleForVPRS(uint4 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 802–816

```
804 Объявляет — uint4 value = (uint4)0;
805 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
806 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
807 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
808 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
809 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
810 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
811 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
812 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
813 Записывает в value.z значение asuint(g_NvidiaExt.IncrementCounter())
814 Записывает в value.w значение asuint(g_NvidiaExt.IncrementCounter())
815 Возвращает value
```

<a id="sym-1845540"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 819 · function

```
float NvEvaluateAttributeSnappedForVPRS(float attrib,uint2 offset)
```

AST · строки 819–829

```
821 Объявляет — float value = (float)0;
822 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
823 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
824 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
825 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
826 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
827 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
828 Возвращает value
```

<a id="sym-1845541"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 831 · function

```
float2 NvEvaluateAttributeSnappedForVPRS(float2 attrib,uint2 offset)
```

AST · строки 831–842

```
833 Объявляет — float2 value = (float2)0;
834 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
835 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
836 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
837 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
838 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
839 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
840 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
841 Возвращает value
```

<a id="sym-1845542"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 844 · function

```
float3 NvEvaluateAttributeSnappedForVPRS(float3 attrib,uint2 offset)
```

AST · строки 844–856

```
846 Объявляет — float3 value = (float3)0;
847 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
848 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
849 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
850 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
851 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
852 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
853 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
854 Записывает в value.z значение asfloat(g_NvidiaExt.IncrementCounter())
855 Возвращает value
```

<a id="sym-1845543"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 858 · function

```
float4 NvEvaluateAttributeSnappedForVPRS(float4 attrib,uint2 offset)
```

AST · строки 858–871

```
860 Объявляет — float4 value = (float4)0;
861 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
862 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
863 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
864 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
865 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
866 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
867 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
868 Записывает в value.z значение asfloat(g_NvidiaExt.IncrementCounter())
869 Записывает в value.w значение asfloat(g_NvidiaExt.IncrementCounter())
870 Возвращает value
```

<a id="sym-1845544"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 873 · function

```
int NvEvaluateAttributeSnappedForVPRS(int attrib,uint2 offset)
```

AST · строки 873–883

```
875 Объявляет — int value = (int)0;
876 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
877 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
878 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
879 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
880 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
881 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
882 Возвращает value
```

<a id="sym-1845545"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 885 · function

```
int2 NvEvaluateAttributeSnappedForVPRS(int2 attrib,uint2 offset)
```

AST · строки 885–896

```
887 Объявляет — int2 value = (int2)0;
888 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
889 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
890 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
891 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
892 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
893 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
894 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
895 Возвращает value
```

<a id="sym-1845546"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 898 · function

```
int3 NvEvaluateAttributeSnappedForVPRS(int3 attrib,uint2 offset)
```

AST · строки 898–910

```
900 Объявляет — int3 value = (int3)0;
901 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
902 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
903 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
904 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
905 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
906 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
907 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
908 Записывает в value.z значение asint(g_NvidiaExt.IncrementCounter())
909 Возвращает value
```

<a id="sym-1845547"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 912 · function

```
int4 NvEvaluateAttributeSnappedForVPRS(int4 attrib,uint2 offset)
```

AST · строки 912–925

```
914 Объявляет — int4 value = (int4)0;
915 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
916 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
917 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
918 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
919 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
920 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
921 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
922 Записывает в value.z значение asint(g_NvidiaExt.IncrementCounter())
923 Записывает в value.w значение asint(g_NvidiaExt.IncrementCounter())
924 Возвращает value
```

<a id="sym-1845548"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 927 · function

```
uint NvEvaluateAttributeSnappedForVPRS(uint attrib,uint2 offset)
```

AST · строки 927–937

```
929 Объявляет — uint value = (uint)0;
930 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
931 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
932 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
933 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
934 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
935 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
936 Возвращает value
```

<a id="sym-1845549"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 939 · function

```
uint2 NvEvaluateAttributeSnappedForVPRS(uint2 attrib,uint2 offset)
```

AST · строки 939–950

```
941 Объявляет — uint2 value = (uint2)0;
942 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
943 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
944 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
945 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
946 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
947 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
948 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
949 Возвращает value
```

<a id="sym-1845550"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 952 · function

```
uint3 NvEvaluateAttributeSnappedForVPRS(uint3 attrib,uint2 offset)
```

AST · строки 952–964

```
954 Объявляет — uint3 value = (uint3)0;
955 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
956 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
957 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
958 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
959 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
960 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
961 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
962 Записывает в value.z значение asuint(g_NvidiaExt.IncrementCounter())
963 Возвращает value
```

<a id="sym-1845551"></a>

## NvEvaluateAttributeSnappedForVPRS

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 966 · function

```
uint4 NvEvaluateAttributeSnappedForVPRS(uint4 attrib,uint2 offset)
```

AST · строки 966–979

```
968 Объявляет — uint4 value = (uint4)0;
969 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
970 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
971 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
972 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
973 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
974 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
975 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
976 Записывает в value.z значение asuint(g_NvidiaExt.IncrementCounter())
977 Записывает в value.w значение asuint(g_NvidiaExt.IncrementCounter())
978 Возвращает value
```

<a id="sym-1845552"></a>

## NvWaveMatch

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 982 · function

```
uint NvWaveMatch(uint value)
```

AST · строки 982–990

```
984 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
985 Записывает в g_NvidiaExt[index].src0u.x значение value
986 Записывает в g_NvidiaExt[index].src1u.x значение 1
987 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
989 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845553"></a>

## NvWaveMatch

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 992 · function

```
uint NvWaveMatch(uint2 value)
```

AST · строки 992–1000

```
994 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
995 Записывает в g_NvidiaExt[index].src0u.xy значение value.xy
996 Записывает в g_NvidiaExt[index].src1u.x значение 2
997 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
999 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845554"></a>

## NvWaveMatch

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1002 · function

```
uint NvWaveMatch(uint4 value)
```

AST · строки 1002–1010

```
1004 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1005 Записывает в g_NvidiaExt[index].src0u значение value
1006 Записывает в g_NvidiaExt[index].src1u.x значение 4
1007 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
1009 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845555"></a>

## NvWaveMatch

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1012 · function

```
uint NvWaveMatch(float value)
```

AST · строки 1012–1020

```
1014 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1015 Записывает в g_NvidiaExt[index].src0u.x значение asuint(value)
1016 Записывает в g_NvidiaExt[index].src1u.x значение 1
1017 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
1019 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845556"></a>

## NvWaveMatch

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1022 · function

```
uint NvWaveMatch(float2 value)
```

AST · строки 1022–1030

```
1024 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1025 Записывает в g_NvidiaExt[index].src0u.xy значение asuint(value)
1026 Записывает в g_NvidiaExt[index].src1u.x значение 2
1027 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
1029 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845557"></a>

## NvWaveMatch

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1032 · function

```
uint NvWaveMatch(float4 value)
```

AST · строки 1032–1040

```
1034 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1035 Записывает в g_NvidiaExt[index].src0u значение asuint(value)
1036 Записывает в g_NvidiaExt[index].src1u.x значение 4
1037 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
1039 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845558"></a>

## NvFootprintFine

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1052 · function

```
uint4 NvFootprintFine(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprint с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1055

```
1054 Возвращает __NvFootprint(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, offset)
```

<a id="sym-1845559"></a>

## NvFootprintCoarse

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1057 · function

```
uint4 NvFootprintCoarse(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprint с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1060

```
1059 Возвращает __NvFootprint(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, offset)
```

<a id="sym-1845560"></a>

## NvFootprintFineBias

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1064 · function

```
uint4 NvFootprintFineBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float bias,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintBias с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, bias, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1064–1067

```
1066 Возвращает __NvFootprintBias(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, bias, offset)
```

<a id="sym-1845561"></a>

## NvFootprintCoarseBias

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1069 · function

```
uint4 NvFootprintCoarseBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float bias,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintBias с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, bias, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1069–1072

```
1071 Возвращает __NvFootprintBias(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, bias, offset)
```

<a id="sym-1845562"></a>

## NvFootprintFineLevel

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1076 · function

```
uint4 NvFootprintFineLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float lodLevel,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintLevel с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, lodLevel, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1076–1079

```
1078 Возвращает __NvFootprintLevel(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, lodLevel, offset)
```

<a id="sym-1845563"></a>

## NvFootprintCoarseLevel

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1081 · function

```
uint4 NvFootprintCoarseLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float lodLevel,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintLevel с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, lodLevel, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1084

```
1083 Возвращает __NvFootprintLevel(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, lodLevel, offset)
```

<a id="sym-1845564"></a>

## NvFootprintFineGrad

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1088 · function

```
uint4 NvFootprintFineGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float3 ddx,float3 ddy,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintGrad с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, ddx, ddy, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает __NvFootprintGrad(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, ddx, ddy, offset)
```

<a id="sym-1845565"></a>

## NvFootprintCoarseGrad

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1093 · function

```
uint4 NvFootprintCoarseGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float3 ddx,float3 ddy,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintGrad с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, ddx, ddy, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает __NvFootprintGrad(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, ddx, ddy, offset)
```

<a id="sym-1845566"></a>

## NvFootprintExtractLOD

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1098 · function

```
uint NvFootprintExtractLOD(uint4 blob)
```

AST · строки 1098–1101

```
1100 Возвращает ((blob.w & 0xF000) >> 12)
```

<a id="sym-1845567"></a>

## NvFootprintExtractReturnGran

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1103 · function

```
uint NvFootprintExtractReturnGran(uint4 blob)
```

AST · строки 1103–1106

```
1105 Возвращает ((blob.z & 0xF000000) >> 24)
```

<a id="sym-1845568"></a>

## NvFootprintExtractAnchorTileLoc2D

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1108 · function

```
uint2 NvFootprintExtractAnchorTileLoc2D(uint4 blob)
```

AST · строки 1108–1114

```
1110 Объявляет — uint2 loc;
1111 Записывает в loc.x значение (blob.w & 0xFFF)
1112 Записывает в loc.y значение (blob.z & 0xFFF)
1113 Возвращает loc
```

<a id="sym-1845569"></a>

## NvFootprintExtractAnchorTileLoc3D

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1116 · function

```
uint3 NvFootprintExtractAnchorTileLoc3D(uint4 blob)
```

AST · строки 1116–1123

```
1118 Объявляет — uint3 loc;
1119 Записывает в loc.x значение (blob.w & 0xFFF)
1120 Записывает в loc.y значение ((blob.w & 0xFFF0000) >> 16)
1121 Записывает в loc.z значение (blob.z & 0x1FFF)
1122 Возвращает loc
```

<a id="sym-1845570"></a>

## NvFootprintExtractOffset2D

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1125 · function

```
uint2 NvFootprintExtractOffset2D(uint4 blob)
```

AST · строки 1125–1131

```
1127 Объявляет — uint2 loc;
1128 Записывает в loc.x значение ((blob.z & 0x070000) >> 16)
1129 Записывает в loc.y значение ((blob.z & 0x380000) >> 19)
1130 Возвращает loc
```

<a id="sym-1845571"></a>

## NvFootprintExtractOffset3D

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1133 · function

```
uint3 NvFootprintExtractOffset3D(uint4 blob)
```

AST · строки 1133–1140

```
1135 Объявляет — uint3 loc;
1136 Записывает в loc.x значение ((blob.z & 0x030000) >> 16)
1137 Записывает в loc.y значение ((blob.z & 0x0C0000) >> 18)
1138 Записывает в loc.z значение ((blob.z & 0x300000) >> 20)
1139 Возвращает loc
```

<a id="sym-1845572"></a>

## NvFootprintExtractBitmask

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1142 · function

```
uint2 NvFootprintExtractBitmask(uint4 blob)
```

AST · строки 1142–1145

```
1144 Возвращает blob.xy
```

<a id="sym-1845573"></a>

## NvFootprintFine

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1150 · function

```
uint4 NvFootprintFine(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1150–1155

```
1152 Объявляет — uint4 res = __NvFootprint(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, offset);
1153 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1154 Возвращает res
```

<a id="sym-1845574"></a>

## NvFootprintCoarse

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1157 · function

```
uint4 NvFootprintCoarse(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1157–1162

```
1159 Объявляет — uint4 res = __NvFootprint(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, offset);
1160 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1161 Возвращает res
```

<a id="sym-1845575"></a>

## NvFootprintFineBias

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1166 · function

```
uint4 NvFootprintFineBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float bias,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1166–1171

```
1168 Объявляет — uint4 res = __NvFootprintBias(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, bias, offset);
1169 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1170 Возвращает res
```

<a id="sym-1845576"></a>

## NvFootprintCoarseBias

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1173 · function

```
uint4 NvFootprintCoarseBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float bias,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1173–1178

```
1175 Объявляет — uint4 res = __NvFootprintBias(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, bias, offset);
1176 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1177 Возвращает res
```

<a id="sym-1845577"></a>

## NvFootprintFineLevel

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1182 · function

```
uint4 NvFootprintFineLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float lodLevel,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1182–1187

```
1184 Объявляет — uint4 res = __NvFootprintLevel(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, lodLevel, offset);
1185 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1186 Возвращает res
```

<a id="sym-1845578"></a>

## NvFootprintCoarseLevel

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1189 · function

```
uint4 NvFootprintCoarseLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float lodLevel,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1189–1194

```
1191 Объявляет — uint4 res = __NvFootprintLevel(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, lodLevel, offset);
1192 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1193 Возвращает res
```

<a id="sym-1845579"></a>

## NvFootprintFineGrad

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1198 · function

```
uint4 NvFootprintFineGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float3 ddx,float3 ddy,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1198–1203

```
1200 Объявляет — uint4 res = __NvFootprintGrad(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, ddx, ddy, offset);
1201 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1202 Возвращает res
```

<a id="sym-1845580"></a>

## NvFootprintCoarseGrad

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1205 · function

```
uint4 NvFootprintCoarseGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float3 ddx,float3 ddy,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1205–1210

```
1207 Объявляет — uint4 res = __NvFootprintGrad(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, ddx, ddy, offset);
1208 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1209 Возвращает res
```

<a id="sym-1845581"></a>

## NvActiveThreads

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1213 · function

```
uint NvActiveThreads()
```

Возвращает результат NvBallot с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1216

```
1215 Возвращает NvBallot(1)
```

<a id="sym-1845582"></a>

## NvWaveMultiPrefixInclusiveAdd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1237 · function

```
uint NvWaveMultiPrefixInclusiveAdd(uint val,uint mask)
```

AST · строки 1237–1258

```
1239 Объявляет — uint temp;
1240 Объявляет — uint a = NvActiveThreads();
1241 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1242 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1243 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1245   Записывает в temp значение NvShfl(val, nextLane)
1246   Объявляет — uint laneValid;
1250   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1251   Если (laneValid)
1253     Записывает в val значение val + temp
1254     Записывает в nextLane значение newLane
1257 Возвращает val
```

<a id="sym-1845583"></a>

## NvWaveMultiPrefixExclusiveAdd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1260 · function

```
uint NvWaveMultiPrefixExclusiveAdd(uint val,uint mask)
```

AST · строки 1260–1269

```
1262 Объявляет — uint temp;
1263 Объявляет — uint a = NvActiveThreads();
1264 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1265 Объявляет — uint lane = firstbithigh(remainingThreads);
1266 Записывает в temp значение NvShfl(val, lane)
1267 Записывает в val значение remainingThreads != 0 ? temp : 0
1268 Возвращает NvWaveMultiPrefixInclusiveAdd(val, mask)
```

<a id="sym-1845584"></a>

## NvWaveMultiPrefixInclusiveAdd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1271 · function

```
uint2 NvWaveMultiPrefixInclusiveAdd(uint2 val,uint mask)
```

AST · строки 1271–1289

```
1273 Объявляет — uint2 temp;
1274 Объявляет — uint a = NvActiveThreads();
1275 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1276 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1277 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1279   Записывает в temp значение NvShfl(val, nextLane)
1280   Объявляет — uint laneValid;
1281   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1282   Если (laneValid)
1284     Записывает в val значение val + temp
1285     Записывает в nextLane значение newLane
1288 Возвращает val
```

<a id="sym-1845585"></a>

## NvWaveMultiPrefixExclusiveAdd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1291 · function

```
uint2 NvWaveMultiPrefixExclusiveAdd(uint2 val,uint mask)
```

AST · строки 1291–1300

```
1293 Объявляет — uint2 temp;
1294 Объявляет — uint a = NvActiveThreads();
1295 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1296 Объявляет — uint lane = firstbithigh(remainingThreads);
1297 Записывает в temp значение NvShfl(val, lane)
1298 Записывает в val значение remainingThreads != 0 ? temp : uint2(0, 0)
1299 Возвращает NvWaveMultiPrefixInclusiveAdd(val, mask)
```

<a id="sym-1845586"></a>

## NvWaveMultiPrefixInclusiveAdd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1302 · function

```
uint4 NvWaveMultiPrefixInclusiveAdd(uint4 val,uint mask)
```

AST · строки 1302–1320

```
1304 Объявляет — uint4 temp;
1305 Объявляет — uint a = NvActiveThreads();
1306 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1307 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1308 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1310   Записывает в temp значение NvShfl(val, nextLane)
1311   Объявляет — uint laneValid;
1312   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1313   Если (laneValid)
1315     Записывает в val значение val + temp
1316     Записывает в nextLane значение newLane
1319 Возвращает val
```

<a id="sym-1845587"></a>

## NvWaveMultiPrefixExclusiveAdd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1322 · function

```
uint4 NvWaveMultiPrefixExclusiveAdd(uint4 val,uint mask)
```

AST · строки 1322–1331

```
1324 Объявляет — uint4 temp;
1325 Объявляет — uint a = NvActiveThreads();
1326 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1327 Объявляет — uint lane = firstbithigh(remainingThreads);
1328 Записывает в temp значение NvShfl(val, lane)
1329 Записывает в val значение remainingThreads != 0 ? temp : uint4(0, 0, 0, 0)
1330 Возвращает NvWaveMultiPrefixInclusiveAdd(val, mask)
```

<a id="sym-1845588"></a>

## NvWaveMultiPrefixInclusiveAnd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1334 · function

```
uint NvWaveMultiPrefixInclusiveAnd(uint val,uint mask)
```

AST · строки 1334–1352

```
1336 Объявляет — uint temp;
1337 Объявляет — uint a = NvActiveThreads();
1338 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1339 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1340 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1342   Записывает в temp значение NvShfl(val, nextLane)
1343   Объявляет — uint laneValid;
1344   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1345   Если (laneValid)
1347     Записывает в val значение val & temp
1348     Записывает в nextLane значение newLane
1351 Возвращает val
```

<a id="sym-1845589"></a>

## NvWaveMultiPrefixExclusiveAnd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1354 · function

```
uint NvWaveMultiPrefixExclusiveAnd(uint val,uint mask)
```

AST · строки 1354–1363

```
1356 Объявляет — uint temp;
1357 Объявляет — uint a = NvActiveThreads();
1358 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1359 Объявляет — uint lane = firstbithigh(remainingThreads);
1360 Записывает в temp значение NvShfl(val, lane)
1361 Записывает в val значение remainingThreads != 0 ? temp : ~0
1362 Возвращает NvWaveMultiPrefixInclusiveAnd(val, mask)
```

<a id="sym-1845590"></a>

## NvWaveMultiPrefixInclusiveAnd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1365 · function

```
uint2 NvWaveMultiPrefixInclusiveAnd(uint2 val,uint mask)
```

AST · строки 1365–1383

```
1367 Объявляет — uint2 temp;
1368 Объявляет — uint a = NvActiveThreads();
1369 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1370 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1371 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1373   Записывает в temp значение NvShfl(val, nextLane)
1374   Объявляет — uint laneValid;
1375   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1376   Если (laneValid)
1378     Записывает в val значение val & temp
1379     Записывает в nextLane значение newLane
1382 Возвращает val
```

<a id="sym-1845591"></a>

## NvWaveMultiPrefixExclusiveAnd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1385 · function

```
uint2 NvWaveMultiPrefixExclusiveAnd(uint2 val,uint mask)
```

AST · строки 1385–1394

```
1387 Объявляет — uint2 temp;
1388 Объявляет — uint a = NvActiveThreads();
1389 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1390 Объявляет — uint lane = firstbithigh(remainingThreads);
1391 Записывает в temp значение NvShfl(val, lane)
1392 Записывает в val значение remainingThreads != 0 ? temp : uint2(~0, ~0)
1393 Возвращает NvWaveMultiPrefixInclusiveAnd(val, mask)
```

<a id="sym-1845592"></a>

## NvWaveMultiPrefixInclusiveAnd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1397 · function

```
uint4 NvWaveMultiPrefixInclusiveAnd(uint4 val,uint mask)
```

AST · строки 1397–1415

```
1399 Объявляет — uint4 temp;
1400 Объявляет — uint a = NvActiveThreads();
1401 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1402 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1403 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1405   Записывает в temp значение NvShfl(val, nextLane)
1406   Объявляет — uint laneValid;
1407   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1408   Если (laneValid)
1410     Записывает в val значение val & temp
1411     Записывает в nextLane значение newLane
1414 Возвращает val
```

<a id="sym-1845593"></a>

## NvWaveMultiPrefixExclusiveAnd

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1417 · function

```
uint4 NvWaveMultiPrefixExclusiveAnd(uint4 val,uint mask)
```

AST · строки 1417–1426

```
1419 Объявляет — uint4 temp;
1420 Объявляет — uint a = NvActiveThreads();
1421 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1422 Объявляет — uint lane = firstbithigh(remainingThreads);
1423 Записывает в temp значение NvShfl(val, lane)
1424 Записывает в val значение remainingThreads != 0 ? temp : uint4(~0, ~0, ~0, ~0)
1425 Возвращает NvWaveMultiPrefixInclusiveAnd(val, mask)
```

<a id="sym-1845594"></a>

## NvWaveMultiPrefixInclusiveOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1430 · function

```
uint NvWaveMultiPrefixInclusiveOr(uint val,uint mask)
```

AST · строки 1430–1448

```
1432 Объявляет — uint temp;
1433 Объявляет — uint a = NvActiveThreads();
1434 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1435 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1436 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1438   Записывает в temp значение NvShfl(val, nextLane)
1439   Объявляет — uint laneValid;
1440   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1441   Если (laneValid)
1443     Записывает в val значение val | temp
1444     Записывает в nextLane значение newLane
1447 Возвращает val
```

<a id="sym-1845595"></a>

## NvWaveMultiPrefixExclusiveOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1450 · function

```
uint NvWaveMultiPrefixExclusiveOr(uint val,uint mask)
```

AST · строки 1450–1459

```
1452 Объявляет — uint temp;
1453 Объявляет — uint a = NvActiveThreads();
1454 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1455 Объявляет — uint lane = firstbithigh(remainingThreads);
1456 Записывает в temp значение NvShfl(val, lane)
1457 Записывает в val значение remainingThreads != 0 ? temp : 0
1458 Возвращает NvWaveMultiPrefixInclusiveOr(val, mask)
```

<a id="sym-1845596"></a>

## NvWaveMultiPrefixInclusiveOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1461 · function

```
uint2 NvWaveMultiPrefixInclusiveOr(uint2 val,uint mask)
```

AST · строки 1461–1479

```
1463 Объявляет — uint2 temp;
1464 Объявляет — uint a = NvActiveThreads();
1465 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1466 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1467 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1469   Записывает в temp значение NvShfl(val, nextLane)
1470   Объявляет — uint laneValid;
1471   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1472   Если (laneValid)
1474     Записывает в val значение val | temp
1475     Записывает в nextLane значение newLane
1478 Возвращает val
```

<a id="sym-1845597"></a>

## NvWaveMultiPrefixExclusiveOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1481 · function

```
uint2 NvWaveMultiPrefixExclusiveOr(uint2 val,uint mask)
```

AST · строки 1481–1490

```
1483 Объявляет — uint2 temp;
1484 Объявляет — uint a = NvActiveThreads();
1485 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1486 Объявляет — uint lane = firstbithigh(remainingThreads);
1487 Записывает в temp значение NvShfl(val, lane)
1488 Записывает в val значение remainingThreads != 0 ? temp : uint2(0, 0)
1489 Возвращает NvWaveMultiPrefixInclusiveOr(val, mask)
```

<a id="sym-1845598"></a>

## NvWaveMultiPrefixInclusiveOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1493 · function

```
uint4 NvWaveMultiPrefixInclusiveOr(uint4 val,uint mask)
```

AST · строки 1493–1511

```
1495 Объявляет — uint4 temp;
1496 Объявляет — uint a = NvActiveThreads();
1497 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1498 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1499 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1501   Записывает в temp значение NvShfl(val, nextLane)
1502   Объявляет — uint laneValid;
1503   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1504   Если (laneValid)
1506     Записывает в val значение val | temp
1507     Записывает в nextLane значение newLane
1510 Возвращает val
```

<a id="sym-1845599"></a>

## NvWaveMultiPrefixExclusiveOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1513 · function

```
uint4 NvWaveMultiPrefixExclusiveOr(uint4 val,uint mask)
```

AST · строки 1513–1522

```
1515 Объявляет — uint4 temp;
1516 Объявляет — uint a = NvActiveThreads();
1517 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1518 Объявляет — uint lane = firstbithigh(remainingThreads);
1519 Записывает в temp значение NvShfl(val, lane)
1520 Записывает в val значение remainingThreads != 0 ? temp : uint4(0, 0, 0, 0)
1521 Возвращает NvWaveMultiPrefixInclusiveOr(val, mask)
```

<a id="sym-1845600"></a>

## NvWaveMultiPrefixInclusiveXOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1526 · function

```
uint NvWaveMultiPrefixInclusiveXOr(uint val,uint mask)
```

AST · строки 1526–1544

```
1528 Объявляет — uint temp;
1529 Объявляет — uint a = NvActiveThreads();
1530 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1531 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1532 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1534   Записывает в temp значение NvShfl(val, nextLane)
1535   Объявляет — uint laneValid;
1536   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1537   Если (laneValid)
1539     Записывает в val значение val ^ temp
1540     Записывает в nextLane значение newLane
1543 Возвращает val
```

<a id="sym-1845601"></a>

## NvWaveMultiPrefixExclusiveXOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1546 · function

```
uint NvWaveMultiPrefixExclusiveXOr(uint val,uint mask)
```

AST · строки 1546–1555

```
1548 Объявляет — uint temp;
1549 Объявляет — uint a = NvActiveThreads();
1550 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1551 Объявляет — uint lane = firstbithigh(remainingThreads);
1552 Записывает в temp значение NvShfl(val, lane)
1553 Записывает в val значение remainingThreads != 0 ? temp : 0
1554 Возвращает NvWaveMultiPrefixInclusiveXOr(val, mask)
```

<a id="sym-1845602"></a>

## NvWaveMultiPrefixInclusiveXOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1557 · function

```
uint2 NvWaveMultiPrefixInclusiveXOr(uint2 val,uint mask)
```

AST · строки 1557–1575

```
1559 Объявляет — uint2 temp;
1560 Объявляет — uint a = NvActiveThreads();
1561 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1562 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1563 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1565   Записывает в temp значение NvShfl(val, nextLane)
1566   Объявляет — uint laneValid;
1567   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1568   Если (laneValid)
1570     Записывает в val значение val ^ temp
1571     Записывает в nextLane значение newLane
1574 Возвращает val
```

<a id="sym-1845603"></a>

## NvWaveMultiPrefixExclusiveXOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1577 · function

```
uint2 NvWaveMultiPrefixExclusiveXOr(uint2 val,uint mask)
```

AST · строки 1577–1586

```
1579 Объявляет — uint2 temp;
1580 Объявляет — uint a = NvActiveThreads();
1581 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1582 Объявляет — uint lane = firstbithigh(remainingThreads);
1583 Записывает в temp значение NvShfl(val, lane)
1584 Записывает в val значение remainingThreads != 0 ? temp : uint2(0, 0)
1585 Возвращает NvWaveMultiPrefixInclusiveXOr(val, mask)
```

<a id="sym-1845604"></a>

## NvWaveMultiPrefixInclusiveXOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1589 · function

```
uint4 NvWaveMultiPrefixInclusiveXOr(uint4 val,uint mask)
```

AST · строки 1589–1607

```
1591 Объявляет — uint4 temp;
1592 Объявляет — uint a = NvActiveThreads();
1593 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1594 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1595 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1597   Записывает в temp значение NvShfl(val, nextLane)
1598   Объявляет — uint laneValid;
1599   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1600   Если (laneValid)
1602     Записывает в val значение val ^ temp
1603     Записывает в nextLane значение newLane
1606 Возвращает val
```

<a id="sym-1845605"></a>

## NvWaveMultiPrefixExclusiveXOr

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1609 · function

```
uint4 NvWaveMultiPrefixExclusiveXOr(uint4 val,uint mask)
```

AST · строки 1609–1618

```
1611 Объявляет — uint4 temp;
1612 Объявляет — uint a = NvActiveThreads();
1613 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1614 Объявляет — uint lane = firstbithigh(remainingThreads);
1615 Записывает в temp значение NvShfl(val, lane)
1616 Записывает в val значение remainingThreads != 0 ? temp : uint4(0, 0, 0, 0)
1617 Возвращает NvWaveMultiPrefixInclusiveXOr(val, mask)
```

<a id="sym-1845606"></a>

## NvRtTriangleObjectPositions

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1625 · function

```
float3x3 NvRtTriangleObjectPositions()
```

AST · строки 1625–1641

```
1627 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1628 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_TRIANGLE_OBJECT_POSITIONS
1630 Объявляет — float3x3 ret;
1631 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1632 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1633 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1634 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1635 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1636 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1637 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1638 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1639 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1640 Возвращает ret
```

<a id="sym-1845607"></a>

## NvRtMicroTriangleObjectPositions

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1643 · function

```
float3x3 NvRtMicroTriangleObjectPositions()
```

AST · строки 1643–1659

```
1645 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1646 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_MICRO_TRIANGLE_OBJECT_POSITIONS
1648 Объявляет — float3x3 ret;
1649 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1650 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1651 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1652 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1653 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1654 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1655 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1656 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1657 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1658 Возвращает ret
```

<a id="sym-1845608"></a>

## NvRtMicroTriangleBarycentrics

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1661 · function

```
float3x2 NvRtMicroTriangleBarycentrics()
```

AST · строки 1661–1674

```
1663 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1664 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_MICRO_TRIANGLE_BARYCENTRICS
1666 Объявляет — float3x2 ret;
1667 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1668 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1669 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1670 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1671 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1672 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1673 Возвращает ret
```

<a id="sym-1845609"></a>

## NvRtIsMicroTriangleHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1676 · function

```
bool NvRtIsMicroTriangleHit()
```

AST · строки 1676–1682

```
1678 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1679 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_IS_MICRO_TRIANGLE_HIT
1680 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1681 Возвращает ret != 0
```

<a id="sym-1845610"></a>

## NvRtIsBackFacing

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1684 · function

```
bool NvRtIsBackFacing()
```

AST · строки 1684–1690

```
1686 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1687 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_IS_BACK_FACING
1688 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1689 Возвращает ret != 0
```

<a id="sym-1845611"></a>

## NvRtMicroVertexObjectPosition

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1694 · function

```
float3 NvRtMicroVertexObjectPosition(RaytracingAccelerationStructure AccelerationStructure,uint InstanceIndex,uint GeometryIndex,uint PrimitiveIndex,uint2 UV)
```

AST · строки 1694–1713

```
1696 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1697 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_MICRO_VERTEX_OBJECT_POSITION
1698 Записывает в g_NvidiaExt[index].src0u.x значение InstanceIndex
1699 Записывает в g_NvidiaExt[index].src0u.y значение GeometryIndex
1700 Записывает в g_NvidiaExt[index].src0u.z значение PrimitiveIndex
1701 Записывает в g_NvidiaExt[index].src0u.w значение UV.x
1702 Записывает в g_NvidiaExt[index].src1u.x значение UV.y
1703 Объявляет — uint handle = g_NvidiaExt.IncrementCounter();
1704 Объявляет — float3 ret;
1705 Записывает в ret.x значение asfloat(g_NvidiaExt.IncrementCounter())
1706 Записывает в ret.y значение asfloat(g_NvidiaExt.IncrementCounter())
1707 Записывает в ret.z значение asfloat(g_NvidiaExt.IncrementCounter())
1709 Объявляет — RayQuery<0> rq;
1710 Вызывает rq.TraceRayInline(AccelerationStructure, 0, handle, (RayDesc)0)
1712 Возвращает ret
```

<a id="sym-1845612"></a>

## NvRtMicroVertexBarycentrics

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1715 · function

```
float2 NvRtMicroVertexBarycentrics(RaytracingAccelerationStructure AccelerationStructure,uint InstanceIndex,uint GeometryIndex,uint PrimitiveIndex,uint2 UV)
```

AST · строки 1715–1733

```
1717 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1718 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_MICRO_VERTEX_BARYCENTRICS
1719 Записывает в g_NvidiaExt[index].src0u.x значение InstanceIndex
1720 Записывает в g_NvidiaExt[index].src0u.y значение GeometryIndex
1721 Записывает в g_NvidiaExt[index].src0u.z значение PrimitiveIndex
1722 Записывает в g_NvidiaExt[index].src0u.w значение UV.x
1723 Записывает в g_NvidiaExt[index].src1u.x значение UV.y
1724 Объявляет — uint handle = g_NvidiaExt.IncrementCounter();
1725 Объявляет — float2 ret;
1726 Записывает в ret.x значение asfloat(g_NvidiaExt.IncrementCounter())
1727 Записывает в ret.y значение asfloat(g_NvidiaExt.IncrementCounter())
1729 Объявляет — RayQuery<0> rq;
1730 Вызывает rq.TraceRayInline(AccelerationStructure, 0, handle, (RayDesc)0)
1732 Возвращает ret
```

<a id="sym-1845613"></a>

## NvRtGetClusterID

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1743 · function

```
uint NvRtGetClusterID()
```

AST · строки 1743–1748

```
1745 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1746 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_GET_CLUSTER_ID
1747 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845614"></a>

## NvRtSphereObjectPositionAndRadius

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1770 · function

```
float4 NvRtSphereObjectPositionAndRadius()
```

AST · строки 1770–1781

```
1772 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1773 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_SPHERE_OBJECT_POSITION_AND_RADIUS
1775 Объявляет — float4 ret;
1776 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
1777 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
1778 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
1779 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
1780 Возвращает ret
```

<a id="sym-1845615"></a>

## NvRtLssObjectPositionsAndRadii

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1783 · function

```
float2x4 NvRtLssObjectPositionsAndRadii()
```

AST · строки 1783–1798

```
1785 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1786 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_LSS_OBJECT_POSITIONS_AND_RADII
1788 Объявляет — float2x4 ret;
1789 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1790 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1791 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1792 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
1793 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1794 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1795 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1796 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
1797 Возвращает ret
```

<a id="sym-1845616"></a>

## NvRtIsSphereHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1800 · function

```
bool NvRtIsSphereHit()
```

AST · строки 1800–1806

```
1802 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1803 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_IS_SPHERE_HIT
1804 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1805 Возвращает ret != 0
```

<a id="sym-1845617"></a>

## NvRtIsLssHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1808 · function

```
bool NvRtIsLssHit()
```

AST · строки 1808–1814

```
1810 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1811 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_IS_LSS_HIT
1812 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1813 Возвращает ret != 0
```

<a id="sym-1845618"></a>

## NvHitObject::IsMiss

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1857 · function

```
bool NvHitObject::IsMiss()
```

AST · строки 1857–1864

```
1859 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1860 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_MISS
1861 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1862 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1863 Возвращает ret != 0
```

<a id="sym-1845619"></a>

## NvHitObject::IsHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1866 · function

```
bool NvHitObject::IsHit()
```

AST · строки 1866–1873

```
1868 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1869 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_HIT
1870 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1871 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1872 Возвращает ret != 0
```

<a id="sym-1845620"></a>

## NvHitObject::IsNop

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1875 · function

```
bool NvHitObject::IsNop()
```

AST · строки 1875–1882

```
1877 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1878 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_NOP
1879 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1880 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1881 Возвращает ret != 0
```

<a id="sym-1845621"></a>

## NvHitObject::GetInstanceID

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1884 · function

```
uint NvHitObject::GetInstanceID()
```

AST · строки 1884–1890

```
1886 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1887 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_INSTANCE_ID
1888 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1889 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845622"></a>

## NvHitObject::GetInstanceIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1892 · function

```
uint NvHitObject::GetInstanceIndex()
```

AST · строки 1892–1898

```
1894 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1895 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_INSTANCE_INDEX
1896 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1897 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845623"></a>

## NvHitObject::GetPrimitiveIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1900 · function

```
uint NvHitObject::GetPrimitiveIndex()
```

AST · строки 1900–1906

```
1902 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1903 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_PRIMITIVE_INDEX
1904 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1905 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845624"></a>

## NvHitObject::GetGeometryIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1908 · function

```
uint NvHitObject::GetGeometryIndex()
```

AST · строки 1908–1914

```
1910 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1911 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_GEOMETRY_INDEX
1912 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1913 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845625"></a>

## NvHitObject::GetHitKind

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1916 · function

```
uint NvHitObject::GetHitKind()
```

AST · строки 1916–1922

```
1918 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1919 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_HIT_KIND
1920 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1921 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845626"></a>

## NvHitObject::GetRayDesc

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1924 · function

```
RayDesc NvHitObject::GetRayDesc()
```

AST · строки 1924–1950

```
1926 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1927 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_RAY_DESC
1928 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1930 Объявляет — uint tmin = g_NvidiaExt.IncrementCounter();
1931 Объявляет — uint tmax = g_NvidiaExt.IncrementCounter();
1932 Объявляет — uint rayOrgX = g_NvidiaExt.IncrementCounter();
1933 Объявляет — uint rayOrgY = g_NvidiaExt.IncrementCounter();
1934 Объявляет — uint rayOrgZ = g_NvidiaExt.IncrementCounter();
1935 Объявляет — uint rayDirX = g_NvidiaExt.IncrementCounter();
1936 Объявляет — uint rayDirY = g_NvidiaExt.IncrementCounter();
1937 Объявляет — uint rayDirZ = g_NvidiaExt.IncrementCounter();
1939 Объявляет — RayDesc ray;
1940 Записывает в ray.TMin значение asfloat(tmin)
1941 Записывает в ray.TMax значение asfloat(tmax)
1942 Записывает в ray.Origin.x значение asfloat(rayOrgX)
1943 Записывает в ray.Origin.y значение asfloat(rayOrgY)
1944 Записывает в ray.Origin.z значение asfloat(rayOrgZ)
1945 Записывает в ray.Direction.x значение asfloat(rayDirX)
1946 Записывает в ray.Direction.y значение asfloat(rayDirY)
1947 Записывает в ray.Direction.z значение asfloat(rayDirZ)
1949 Возвращает ray
```

<a id="sym-1845627"></a>

## NvHitObject::GetAttributes

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1953 · function

```
T NvHitObject::GetAttributes()
```

AST · строки 1953–1963

```
1955 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1956 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_ATTRIBUTES
1957 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1958 Объявляет — uint callHandle = g_NvidiaExt.IncrementCounter();
1960 Объявляет — T attrs;
1961 Вызывает CallShader(callHandle, attrs)
1962 Возвращает attrs
```

<a id="sym-1845628"></a>

## NvHitObject::GetShaderTableIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1965 · function

```
uint NvHitObject::GetShaderTableIndex()
```

AST · строки 1965–1971

```
1967 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1968 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_SHADER_TABLE_INDEX
1969 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1970 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845629"></a>

## NvHitObject::LoadLocalRootTableConstant

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1973 · function

```
uint NvHitObject::LoadLocalRootTableConstant(uint RootConstantOffsetInBytes)
```

AST · строки 1973–1980

```
1975 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1976 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_LOAD_LOCAL_ROOT_TABLE_CONSTANT
1977 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1978 Записывает в g_NvidiaExt[index].src0u.y значение RootConstantOffsetInBytes
1979 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845630"></a>

## NvHitObject::GetSphereObjectPositionAndRadius

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1982 · function

```
float4 NvHitObject::GetSphereObjectPositionAndRadius()
```

AST · строки 1982–1994

```
1984 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1985 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_SPHERE_OBJECT_POSITION_AND_RADIUS
1986 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1988 Объявляет — float4 ret;
1989 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
1990 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
1991 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
1992 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
1993 Возвращает ret
```

<a id="sym-1845631"></a>

## NvHitObject::GetLssObjectPositionsAndRadii

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 1996 · function

```
float2x4 NvHitObject::GetLssObjectPositionsAndRadii()
```

AST · строки 1996–2012

```
1998 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1999 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_LSS_OBJECT_POSITIONS_AND_RADII
2000 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2002 Объявляет — float2x4 ret;
2003 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2004 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2005 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2006 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
2007 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2008 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2009 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2010 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
2011 Возвращает ret
```

<a id="sym-1845632"></a>

## NvHitObject::IsSphereHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2014 · function

```
bool NvHitObject::IsSphereHit()
```

AST · строки 2014–2021

```
2016 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2017 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_SPHERE_HIT
2018 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2019 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2020 Возвращает ret != 0
```

<a id="sym-1845633"></a>

## NvHitObject::IsLssHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2023 · function

```
bool NvHitObject::IsLssHit()
```

AST · строки 2023–2030

```
2025 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2026 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_LSS_HIT
2027 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2028 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2029 Возвращает ret != 0
```

<a id="sym-1845634"></a>

## NvHitObject::GetClusterID

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2032 · function

```
uint NvHitObject::GetClusterID()
```

AST · строки 2032–2038

```
2034 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2035 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_CLUSTER_ID
2036 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2037 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845635"></a>

## NvHitObject::GetTriangleObjectPositions

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2040 · function

```
float3x3 NvHitObject::GetTriangleObjectPositions()
```

AST · строки 2040–2057

```
2042 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2043 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_TRIANGLE_OBJECT_POSITIONS
2044 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2046 Объявляет — float3x3 ret;
2047 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2048 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2049 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2050 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2051 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2052 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2053 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2054 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2055 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2056 Возвращает ret
```

<a id="sym-1845636"></a>

## NvTraceRayHitObject

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2061 · function

```
NvHitObject NvTraceRayHitObject(RaytracingAccelerationStructure AccelerationStructure,uint RayFlags,uint InstanceInclusionMask,uint RayContributionToHitGroupIndex,uint MultiplierForGeometryContributionToHitGroupIndex,uint MissShaderIndex,RayDesc Ray,inout T Payload)
```

AST · строки 2061–2083

```
2071 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2072 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_TRACE_RAY
2073 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 2
2074 Записывает в g_NvidiaExt[index].src0u.x значение MissShaderIndex
2075 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2076 Объявляет — uint traceHandle = g_NvidiaExt.IncrementCounter();
2078 Вызывает TraceRay(AccelerationStructure, RayFlags, InstanceInclusionMask, RayContributionToHitGroupIndex, MultiplierForGeometryContributionToHitGroupIndex, traceHandle, Ray, Payload)
2080 Объявляет — NvHitObject hitObj;
2081 Записывает в hitObj._handle значение hitHandle
2082 Возвращает hitObj
```

<a id="sym-1845637"></a>

## NvMakeHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2086 · function

```
NvHitObject NvMakeHit(RaytracingAccelerationStructure AccelerationStructure,uint InstanceIndex,uint GeometryIndex,uint PrimitiveIndex,uint HitKind,uint RayContributionToHitGroupIndex,uint MultiplierForGeometryContributionToHitGroupIndex,RayDesc Ray,T Attributes)
```

AST · строки 2086–2121

```
2097 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2098 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_HIT
2099 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 2
2100 Записывает в g_NvidiaExt[index].src0u.x значение InstanceIndex
2101 Записывает в g_NvidiaExt[index].src0u.y значение GeometryIndex
2102 Записывает в g_NvidiaExt[index].src0u.z значение PrimitiveIndex
2103 Записывает в g_NvidiaExt[index].src0u.w значение HitKind
2104 Записывает в g_NvidiaExt[index].src1u.x значение RayContributionToHitGroupIndex
2105 Записывает в g_NvidiaExt[index].src1u.y значение MultiplierForGeometryContributionToHitGroupIndex
2106 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2107 Объявляет — uint traceHandle = g_NvidiaExt.IncrementCounter();
2109 Операция — struct AttrWrapper { T Attrs; }
2110 Объявляет — AttrWrapper wrapper;
2111 Записывает в wrapper.Attrs значение Attributes
2112 Вызывает CallShader(traceHandle, wrapper)
2114 Операция — struct DummyPayload { int a; }
2115 Объявляет — DummyPayload payload;
2116 Вызывает TraceRay(AccelerationStructure, 0, 0, 0, 0, traceHandle, Ray, payload)
2118 Объявляет — NvHitObject hitObj;
2119 Записывает в hitObj._handle значение hitHandle
2120 Возвращает hitObj
```

<a id="sym-1845638"></a>

## NvMakeHitWithRecordIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2124 · function

```
NvHitObject NvMakeHitWithRecordIndex(uint HitGroupRecordIndex,RaytracingAccelerationStructure AccelerationStructure,uint InstanceIndex,uint GeometryIndex,uint PrimitiveIndex,uint HitKind,RayDesc Ray,T Attributes)
```

AST · строки 2124–2157

```
2134 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2135 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_HIT_WITH_RECORD_INDEX
2136 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 2
2137 Записывает в g_NvidiaExt[index].src0u.x значение InstanceIndex
2138 Записывает в g_NvidiaExt[index].src0u.y значение GeometryIndex
2139 Записывает в g_NvidiaExt[index].src0u.z значение PrimitiveIndex
2140 Записывает в g_NvidiaExt[index].src0u.w значение HitKind
2141 Записывает в g_NvidiaExt[index].src1u.x значение HitGroupRecordIndex
2142 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2143 Объявляет — uint traceHandle = g_NvidiaExt.IncrementCounter();
2145 Операция — struct AttrWrapper { T Attrs; }
2146 Объявляет — AttrWrapper wrapper;
2147 Записывает в wrapper.Attrs значение Attributes
2148 Вызывает CallShader(traceHandle, wrapper)
2150 Операция — struct DummyPayload { int a; }
2151 Объявляет — DummyPayload payload;
2152 Вызывает TraceRay(AccelerationStructure, 0, 0, 0, 0, traceHandle, Ray, payload)
2154 Объявляет — NvHitObject hitObj;
2155 Записывает в hitObj._handle значение hitHandle
2156 Возвращает hitObj
```

<a id="sym-1845639"></a>

## NvMakeMiss

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2159 · function

```
NvHitObject NvMakeMiss(uint MissShaderIndex,RayDesc Ray)
```

AST · строки 2159–2179

```
2163 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2164 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_MISS
2165 Записывает в g_NvidiaExt[index].src0u.x значение MissShaderIndex
2166 Записывает в g_NvidiaExt[index].src0u.y значение asuint(Ray.TMin)
2167 Записывает в g_NvidiaExt[index].src0u.z значение asuint(Ray.TMax)
2168 Записывает в g_NvidiaExt[index].src1u.x значение asuint(Ray.Origin.x)
2169 Записывает в g_NvidiaExt[index].src1u.y значение asuint(Ray.Origin.y)
2170 Записывает в g_NvidiaExt[index].src1u.z значение asuint(Ray.Origin.z)
2171 Записывает в g_NvidiaExt[index].src2u.x значение asuint(Ray.Direction.x)
2172 Записывает в g_NvidiaExt[index].src2u.y значение asuint(Ray.Direction.y)
2173 Записывает в g_NvidiaExt[index].src2u.z значение asuint(Ray.Direction.z)
2174 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2176 Объявляет — NvHitObject hitObj;
2177 Записывает в hitObj._handle значение hitHandle
2178 Возвращает hitObj
```

<a id="sym-1845640"></a>

## NvMakeNop

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2181 · function

```
NvHitObject NvMakeNop()
```

AST · строки 2181–2190

```
2183 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2184 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_NOP
2185 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2187 Объявляет — NvHitObject hitObj;
2188 Записывает в hitObj._handle значение hitHandle
2189 Возвращает hitObj
```

<a id="sym-1845641"></a>

## NvReorderThread

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2192 · function

```
void NvReorderThread(uint CoherenceHint,uint NumCoherenceHintBits)
```

AST · строки 2192–2201

```
2194 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2195 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD
2196 Записывает в g_NvidiaExt[index].src0u.x значение 0
2197 Записывает в g_NvidiaExt[index].src0u.y значение 0
2198 Записывает в g_NvidiaExt[index].src0u.z значение CoherenceHint
2199 Записывает в g_NvidiaExt[index].src0u.w значение NumCoherenceHintBits
2200 Вызывает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845642"></a>

## NvReorderThread

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2203 · function

```
void NvReorderThread(NvHitObject HitObj,uint CoherenceHint,uint NumCoherenceHintBits)
```

AST · строки 2203–2212

```
2205 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2206 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD
2207 Записывает в g_NvidiaExt[index].src0u.x значение 1
2208 Записывает в g_NvidiaExt[index].src0u.y значение HitObj._handle
2209 Записывает в g_NvidiaExt[index].src0u.z значение CoherenceHint
2210 Записывает в g_NvidiaExt[index].src0u.w значение NumCoherenceHintBits
2211 Вызывает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845643"></a>

## NvReorderThread

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2214 · function

```
void NvReorderThread(NvHitObject HitObj)
```

Передаёт управление NvReorderThread с аргументами HitObj, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 2214–2217

```
2216 Вызывает NvReorderThread(HitObj, 0, 0)
```

<a id="sym-1845644"></a>

## NvInvokeHitObject

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2220 · function

```
void NvInvokeHitObject(RaytracingAccelerationStructure AccelerationStructure,NvHitObject HitObj,inout T Payload)
```

AST · строки 2220–2231

```
2225 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2226 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_INVOKE
2227 Записывает в g_NvidiaExt[index].src0u.x значение HitObj._handle
2228 Объявляет — uint handle = g_NvidiaExt.IncrementCounter();
2230 Вызывает TraceRay(AccelerationStructure, 0, 0, 0, 0, handle, (RayDesc)0, Payload)
```

<a id="sym-1845645"></a>

## NvHitObject::IsMiss

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2240 · function

```
bool NvHitObject::IsMiss()
```

AST · строки 2240–2247

```
2242 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2243 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_MISS
2244 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2245 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2246 Возвращает ret != 0
```

<a id="sym-1845646"></a>

## NvHitObject::IsHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2249 · function

```
bool NvHitObject::IsHit()
```

AST · строки 2249–2256

```
2251 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2252 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_HIT
2253 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2254 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2255 Возвращает ret != 0
```

<a id="sym-1845647"></a>

## NvHitObject::IsNop

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2258 · function

```
bool NvHitObject::IsNop()
```

AST · строки 2258–2265

```
2260 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2261 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_NOP
2262 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2263 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2264 Возвращает ret != 0
```

<a id="sym-1845648"></a>

## NvHitObject::GetInstanceID

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2267 · function

```
uint NvHitObject::GetInstanceID()
```

AST · строки 2267–2273

```
2269 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2270 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_INSTANCE_ID
2271 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2272 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845649"></a>

## NvHitObject::GetInstanceIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2275 · function

```
uint NvHitObject::GetInstanceIndex()
```

AST · строки 2275–2281

```
2277 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2278 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_INSTANCE_INDEX
2279 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2280 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845650"></a>

## NvHitObject::GetPrimitiveIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2283 · function

```
uint NvHitObject::GetPrimitiveIndex()
```

AST · строки 2283–2289

```
2285 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2286 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_PRIMITIVE_INDEX
2287 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2288 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845651"></a>

## NvHitObject::GetGeometryIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2291 · function

```
uint NvHitObject::GetGeometryIndex()
```

AST · строки 2291–2297

```
2293 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2294 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_GEOMETRY_INDEX
2295 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2296 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845652"></a>

## NvHitObject::GetHitKind

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2299 · function

```
uint NvHitObject::GetHitKind()
```

AST · строки 2299–2305

```
2301 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2302 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_HIT_KIND
2303 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2304 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845653"></a>

## NvHitObject::GetRayDesc

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2307 · function

```
RayDesc NvHitObject::GetRayDesc()
```

AST · строки 2307–2333

```
2309 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2310 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_RAY_DESC
2311 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2313 Объявляет — uint tmin = g_NvidiaExt.IncrementCounter();
2314 Объявляет — uint tmax = g_NvidiaExt.IncrementCounter();
2315 Объявляет — uint rayOrgX = g_NvidiaExt.IncrementCounter();
2316 Объявляет — uint rayOrgY = g_NvidiaExt.IncrementCounter();
2317 Объявляет — uint rayOrgZ = g_NvidiaExt.IncrementCounter();
2318 Объявляет — uint rayDirX = g_NvidiaExt.IncrementCounter();
2319 Объявляет — uint rayDirY = g_NvidiaExt.IncrementCounter();
2320 Объявляет — uint rayDirZ = g_NvidiaExt.IncrementCounter();
2322 Объявляет — RayDesc ray;
2323 Записывает в ray.TMin значение asfloat(tmin)
2324 Записывает в ray.TMax значение asfloat(tmax)
2325 Записывает в ray.Origin.x значение asfloat(rayOrgX)
2326 Записывает в ray.Origin.y значение asfloat(rayOrgY)
2327 Записывает в ray.Origin.z значение asfloat(rayOrgZ)
2328 Записывает в ray.Direction.x значение asfloat(rayDirX)
2329 Записывает в ray.Direction.y значение asfloat(rayDirY)
2330 Записывает в ray.Direction.z значение asfloat(rayDirZ)
2332 Возвращает ray
```

<a id="sym-1845654"></a>

## NvHitObject::GetShaderTableIndex

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2335 · function

```
uint NvHitObject::GetShaderTableIndex()
```

AST · строки 2335–2341

```
2337 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2338 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_SHADER_TABLE_INDEX
2339 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2340 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845655"></a>

## NvHitObject::LoadLocalRootTableConstant

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2343 · function

```
uint NvHitObject::LoadLocalRootTableConstant(uint RootConstantOffsetInBytes)
```

AST · строки 2343–2350

```
2345 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2346 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_LOAD_LOCAL_ROOT_TABLE_CONSTANT
2347 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2348 Записывает в g_NvidiaExt[index].src0u.y значение RootConstantOffsetInBytes
2349 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845656"></a>

## NvHitObject::GetSphereObjectPositionAndRadius

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2352 · function

```
float4 NvHitObject::GetSphereObjectPositionAndRadius()
```

AST · строки 2352–2364

```
2354 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2355 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_SPHERE_OBJECT_POSITION_AND_RADIUS
2356 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2358 Объявляет — float4 ret;
2359 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
2360 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
2361 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
2362 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
2363 Возвращает ret
```

<a id="sym-1845657"></a>

## NvHitObject::GetLssObjectPositionsAndRadii

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2366 · function

```
float2x4 NvHitObject::GetLssObjectPositionsAndRadii()
```

AST · строки 2366–2382

```
2368 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2369 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_LSS_OBJECT_POSITIONS_AND_RADII
2370 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2372 Объявляет — float2x4 ret;
2373 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2374 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2375 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2376 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
2377 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2378 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2379 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2380 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
2381 Возвращает ret
```

<a id="sym-1845658"></a>

## NvHitObject::IsSphereHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2384 · function

```
bool NvHitObject::IsSphereHit()
```

AST · строки 2384–2391

```
2386 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2387 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_SPHERE_HIT
2388 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2389 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2390 Возвращает ret != 0
```

<a id="sym-1845659"></a>

## NvHitObject::IsLssHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2393 · function

```
bool NvHitObject::IsLssHit()
```

AST · строки 2393–2400

```
2395 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2396 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_LSS_HIT
2397 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2398 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2399 Возвращает ret != 0
```

<a id="sym-1845660"></a>

## NvHitObject::GetClusterID

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2402 · function

```
uint NvHitObject::GetClusterID()
```

AST · строки 2402–2408

```
2404 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2405 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_CLUSTER_ID
2406 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2407 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845661"></a>

## NvHitObject::GetTriangleObjectPositions

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2410 · function

```
float3x3 NvHitObject::GetTriangleObjectPositions()
```

AST · строки 2410–2427

```
2412 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2413 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_TRIANGLE_OBJECT_POSITIONS
2414 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2416 Объявляет — float3x3 ret;
2417 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2418 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2419 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2420 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2421 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2422 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2423 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2424 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2425 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2426 Возвращает ret
```

<a id="sym-1845662"></a>

## NvMakeMiss

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2500 · function

```
NvHitObject NvMakeMiss(uint MissShaderIndex,RayDesc Ray)
```

AST · строки 2500–2520

```
2504 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2505 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_MISS
2506 Записывает в g_NvidiaExt[index].src0u.x значение MissShaderIndex
2507 Записывает в g_NvidiaExt[index].src0u.y значение asuint(Ray.TMin)
2508 Записывает в g_NvidiaExt[index].src0u.z значение asuint(Ray.TMax)
2509 Записывает в g_NvidiaExt[index].src1u.x значение asuint(Ray.Origin.x)
2510 Записывает в g_NvidiaExt[index].src1u.y значение asuint(Ray.Origin.y)
2511 Записывает в g_NvidiaExt[index].src1u.z значение asuint(Ray.Origin.z)
2512 Записывает в g_NvidiaExt[index].src2u.x значение asuint(Ray.Direction.x)
2513 Записывает в g_NvidiaExt[index].src2u.y значение asuint(Ray.Direction.y)
2514 Записывает в g_NvidiaExt[index].src2u.z значение asuint(Ray.Direction.z)
2515 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2517 Объявляет — NvHitObject hitObj;
2518 Записывает в hitObj._handle значение hitHandle
2519 Возвращает hitObj
```

<a id="sym-1845663"></a>

## NvMakeNop

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2522 · function

```
NvHitObject NvMakeNop()
```

AST · строки 2522–2531

```
2524 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2525 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_NOP
2526 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2528 Объявляет — NvHitObject hitObj;
2529 Записывает в hitObj._handle значение hitHandle
2530 Возвращает hitObj
```

<a id="sym-1845664"></a>

## NvReorderThread

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2542 · function

```
void NvReorderThread(uint CoherenceHint,uint NumCoherenceHintBits)
```

AST · строки 2542–2551

```
2544 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2545 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD
2546 Записывает в g_NvidiaExt[index].src0u.x значение 0
2547 Записывает в g_NvidiaExt[index].src0u.y значение 0
2548 Записывает в g_NvidiaExt[index].src0u.z значение CoherenceHint
2549 Записывает в g_NvidiaExt[index].src0u.w значение NumCoherenceHintBits
2550 Вызывает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845665"></a>

## NvReorderThread

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2553 · function

```
void NvReorderThread(NvHitObject HitObj,uint CoherenceHint,uint NumCoherenceHintBits)
```

AST · строки 2553–2562

```
2555 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2556 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD
2557 Записывает в g_NvidiaExt[index].src0u.x значение 1
2558 Записывает в g_NvidiaExt[index].src0u.y значение HitObj._handle
2559 Записывает в g_NvidiaExt[index].src0u.z значение CoherenceHint
2560 Записывает в g_NvidiaExt[index].src0u.w значение NumCoherenceHintBits
2561 Вызывает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845666"></a>

## NvReorderThread

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtns.h, строка 2564 · function

```
void NvReorderThread(NvHitObject HitObj)
```

Передаёт управление NvReorderThread с аргументами HitObj, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 2564–2567

```
2566 Вызывает NvReorderThread(HitObj, 0, 0)
```

<a id="sym-1845667"></a>

## __NvGetShflMaskFromWidth

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 80 · function

```
int __NvGetShflMaskFromWidth(uint width)
```

AST · строки 80–83

```
82 Возвращает ((NV_WARP_SIZE - width) << 8) | 0x1F
```

<a id="sym-1845668"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 87 · function

```
void __NvReferenceUAVForOp(RWByteAddressBuffer uav)
```

AST · строки 87–92

```
89 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
90 Записывает в g_NvidiaExt[index].markUavRef значение 1
91 Вызывает uav.Store(index, 0)
```

<a id="sym-1845669"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 94 · function

```
void __NvReferenceUAVForOp(RWTexture1D<float2> uav)
```

AST · строки 94–99

```
96 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
97 Записывает в g_NvidiaExt[index].markUavRef значение 1
98 Записывает в uav[index] значение float2(0,0)
```

<a id="sym-1845670"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 101 · function

```
void __NvReferenceUAVForOp(RWTexture2D<float2> uav)
```

AST · строки 101–106

```
103 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
104 Записывает в g_NvidiaExt[index].markUavRef значение 1
105 Записывает в uav[uint2(index,index)] значение float2(0,0)
```

<a id="sym-1845671"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 108 · function

```
void __NvReferenceUAVForOp(RWTexture3D<float2> uav)
```

AST · строки 108–113

```
110 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
111 Записывает в g_NvidiaExt[index].markUavRef значение 1
112 Записывает в uav[uint3(index,index,index)] значение float2(0,0)
```

<a id="sym-1845672"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 115 · function

```
void __NvReferenceUAVForOp(RWTexture1D<float4> uav)
```

AST · строки 115–120

```
117 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
118 Записывает в g_NvidiaExt[index].markUavRef значение 1
119 Записывает в uav[index] значение float4(0,0,0,0)
```

<a id="sym-1845673"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 122 · function

```
void __NvReferenceUAVForOp(RWTexture2D<float4> uav)
```

AST · строки 122–127

```
124 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
125 Записывает в g_NvidiaExt[index].markUavRef значение 1
126 Записывает в uav[uint2(index,index)] значение float4(0,0,0,0)
```

<a id="sym-1845674"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 129 · function

```
void __NvReferenceUAVForOp(RWTexture3D<float4> uav)
```

AST · строки 129–134

```
131 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
132 Записывает в g_NvidiaExt[index].markUavRef значение 1
133 Записывает в uav[uint3(index,index,index)] значение float4(0,0,0,0)
```

<a id="sym-1845675"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 136 · function

```
void __NvReferenceUAVForOp(RWTexture1D<float> uav)
```

AST · строки 136–141

```
138 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
139 Записывает в g_NvidiaExt[index].markUavRef значение 1
140 Записывает в uav[index] значение 0.0f
```

<a id="sym-1845676"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 143 · function

```
void __NvReferenceUAVForOp(RWTexture2D<float> uav)
```

AST · строки 143–148

```
145 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
146 Записывает в g_NvidiaExt[index].markUavRef значение 1
147 Записывает в uav[uint2(index,index)] значение 0.0f
```

<a id="sym-1845677"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 150 · function

```
void __NvReferenceUAVForOp(RWTexture3D<float> uav)
```

AST · строки 150–155

```
152 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
153 Записывает в g_NvidiaExt[index].markUavRef значение 1
154 Записывает в uav[uint3(index,index,index)] значение 0.0f
```

<a id="sym-1845678"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 158 · function

```
void __NvReferenceUAVForOp(RWTexture1D<uint2> uav)
```

AST · строки 158–163

```
160 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
161 Записывает в g_NvidiaExt[index].markUavRef значение 1
162 Записывает в uav[index] значение uint2(0,0)
```

<a id="sym-1845679"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 165 · function

```
void __NvReferenceUAVForOp(RWTexture2D<uint2> uav)
```

AST · строки 165–170

```
167 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
168 Записывает в g_NvidiaExt[index].markUavRef значение 1
169 Записывает в uav[uint2(index,index)] значение uint2(0,0)
```

<a id="sym-1845680"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 172 · function

```
void __NvReferenceUAVForOp(RWTexture3D<uint2> uav)
```

AST · строки 172–177

```
174 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
175 Записывает в g_NvidiaExt[index].markUavRef значение 1
176 Записывает в uav[uint3(index,index,index)] значение uint2(0,0)
```

<a id="sym-1845681"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 179 · function

```
void __NvReferenceUAVForOp(RWTexture1D<uint4> uav)
```

AST · строки 179–184

```
181 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
182 Записывает в g_NvidiaExt[index].markUavRef значение 1
183 Записывает в uav[index] значение uint4(0,0,0,0)
```

<a id="sym-1845682"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 186 · function

```
void __NvReferenceUAVForOp(RWTexture2D<uint4> uav)
```

AST · строки 186–191

```
188 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
189 Записывает в g_NvidiaExt[index].markUavRef значение 1
190 Записывает в uav[uint2(index,index)] значение uint4(0,0,0,0)
```

<a id="sym-1845683"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 193 · function

```
void __NvReferenceUAVForOp(RWTexture3D<uint4> uav)
```

AST · строки 193–198

```
195 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
196 Записывает в g_NvidiaExt[index].markUavRef значение 1
197 Записывает в uav[uint3(index,index,index)] значение uint4(0,0,0,0)
```

<a id="sym-1845684"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 200 · function

```
void __NvReferenceUAVForOp(RWTexture1D<uint> uav)
```

AST · строки 200–205

```
202 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
203 Записывает в g_NvidiaExt[index].markUavRef значение 1
204 Записывает в uav[index] значение 0
```

<a id="sym-1845685"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 207 · function

```
void __NvReferenceUAVForOp(RWTexture2D<uint> uav)
```

AST · строки 207–212

```
209 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
210 Записывает в g_NvidiaExt[index].markUavRef значение 1
211 Записывает в uav[uint2(index,index)] значение 0
```

<a id="sym-1845686"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 214 · function

```
void __NvReferenceUAVForOp(RWTexture3D<uint> uav)
```

AST · строки 214–219

```
216 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
217 Записывает в g_NvidiaExt[index].markUavRef значение 1
218 Записывает в uav[uint3(index,index,index)] значение 0
```

<a id="sym-1845687"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 221 · function

```
void __NvReferenceUAVForOp(RWTexture1D<int2> uav)
```

AST · строки 221–226

```
223 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
224 Записывает в g_NvidiaExt[index].markUavRef значение 1
225 Записывает в uav[index] значение int2(0,0)
```

<a id="sym-1845688"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 228 · function

```
void __NvReferenceUAVForOp(RWTexture2D<int2> uav)
```

AST · строки 228–233

```
230 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
231 Записывает в g_NvidiaExt[index].markUavRef значение 1
232 Записывает в uav[uint2(index,index)] значение int2(0,0)
```

<a id="sym-1845689"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 235 · function

```
void __NvReferenceUAVForOp(RWTexture3D<int2> uav)
```

AST · строки 235–240

```
237 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
238 Записывает в g_NvidiaExt[index].markUavRef значение 1
239 Записывает в uav[uint3(index,index,index)] значение int2(0,0)
```

<a id="sym-1845690"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 242 · function

```
void __NvReferenceUAVForOp(RWTexture1D<int4> uav)
```

AST · строки 242–247

```
244 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
245 Записывает в g_NvidiaExt[index].markUavRef значение 1
246 Записывает в uav[index] значение int4(0,0,0,0)
```

<a id="sym-1845691"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 249 · function

```
void __NvReferenceUAVForOp(RWTexture2D<int4> uav)
```

AST · строки 249–254

```
251 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
252 Записывает в g_NvidiaExt[index].markUavRef значение 1
253 Записывает в uav[uint2(index,index)] значение int4(0,0,0,0)
```

<a id="sym-1845692"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 256 · function

```
void __NvReferenceUAVForOp(RWTexture3D<int4> uav)
```

AST · строки 256–261

```
258 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
259 Записывает в g_NvidiaExt[index].markUavRef значение 1
260 Записывает в uav[uint3(index,index,index)] значение int4(0,0,0,0)
```

<a id="sym-1845693"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 263 · function

```
void __NvReferenceUAVForOp(RWTexture1D<int> uav)
```

AST · строки 263–268

```
265 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
266 Записывает в g_NvidiaExt[index].markUavRef значение 1
267 Записывает в uav[index] значение 0
```

<a id="sym-1845694"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 270 · function

```
void __NvReferenceUAVForOp(RWTexture2D<int> uav)
```

AST · строки 270–275

```
272 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
273 Записывает в g_NvidiaExt[index].markUavRef значение 1
274 Записывает в uav[uint2(index,index)] значение 0
```

<a id="sym-1845695"></a>

## __NvReferenceUAVForOp

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 277 · function

```
void __NvReferenceUAVForOp(RWTexture3D<int> uav)
```

AST · строки 277–282

```
279 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
280 Записывает в g_NvidiaExt[index].markUavRef значение 1
281 Записывает в uav[uint3(index,index,index)] значение 0
```

<a id="sym-1845696"></a>

## __NvAtomicOpFP16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 304 · function

```
uint __NvAtomicOpFP16x2(RWByteAddressBuffer uav,uint byteAddress,uint fp16x2Val,uint atomicOpType)
```

AST · строки 304–314

```
306 Вызывает __NvReferenceUAVForOp(uav)
307 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
308 Записывает в g_NvidiaExt[index].src0u.x значение byteAddress
309 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val
310 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
311 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
313 Возвращает g_NvidiaExt[index].dst0u.x
```

<a id="sym-1845697"></a>

## __NvAtomicOpFP16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 325 · function

```
uint __NvAtomicOpFP16x2(RWTexture1D<float2> uav,uint address,uint fp16x2Val,uint atomicOpType)
```

AST · строки 325–335

```
327 Вызывает __NvReferenceUAVForOp(uav)
328 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
329 Записывает в g_NvidiaExt[index].src0u.x значение address
330 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val
331 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
332 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
334 Возвращает g_NvidiaExt[index].dst0u.x
```

<a id="sym-1845698"></a>

## __NvAtomicOpFP16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 337 · function

```
uint __NvAtomicOpFP16x2(RWTexture2D<float2> uav,uint2 address,uint fp16x2Val,uint atomicOpType)
```

AST · строки 337–347

```
339 Вызывает __NvReferenceUAVForOp(uav)
340 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
341 Записывает в g_NvidiaExt[index].src0u.xy значение address
342 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val
343 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
344 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
346 Возвращает g_NvidiaExt[index].dst0u.x
```

<a id="sym-1845699"></a>

## __NvAtomicOpFP16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 349 · function

```
uint __NvAtomicOpFP16x2(RWTexture3D<float2> uav,uint3 address,uint fp16x2Val,uint atomicOpType)
```

AST · строки 349–359

```
351 Вызывает __NvReferenceUAVForOp(uav)
352 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
353 Записывает в g_NvidiaExt[index].src0u.xyz значение address
354 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val
355 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
356 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
358 Возвращает g_NvidiaExt[index].dst0u.x
```

<a id="sym-1845700"></a>

## __NvAtomicOpFP16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 371 · function

```
uint2 __NvAtomicOpFP16x2(RWTexture1D<float4> uav,uint address,uint2 fp16x2Val,uint atomicOpType)
```

AST · строки 371–395

```
373 Вызывает __NvReferenceUAVForOp(uav)
376 Объявляет — uint2 retVal;
379 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
380 Записывает в g_NvidiaExt[index].src0u.x значение address * 2
381 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.x
382 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
383 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
384 Записывает в retVal.x значение g_NvidiaExt[index].dst0u.x
387 Записывает в index значение g_NvidiaExt.IncrementCounter()
388 Записывает в g_NvidiaExt[index].src0u.x значение address * 2 + 1
389 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.y
390 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
391 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
392 Записывает в retVal.y значение g_NvidiaExt[index].dst0u.x
394 Возвращает retVal
```

<a id="sym-1845701"></a>

## __NvAtomicOpFP16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 397 · function

```
uint2 __NvAtomicOpFP16x2(RWTexture2D<float4> uav,uint2 address,uint2 fp16x2Val,uint atomicOpType)
```

AST · строки 397–423

```
399 Вызывает __NvReferenceUAVForOp(uav)
402 Объявляет — uint2 retVal;
405 Объявляет — uint2 addressTemp = uint2(address.x * 2, address.y);
406 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
407 Записывает в g_NvidiaExt[index].src0u.xy значение addressTemp
408 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.x
409 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
410 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
411 Записывает в retVal.x значение g_NvidiaExt[index].dst0u.x
414 Операция — addressTemp.x++
415 Записывает в index значение g_NvidiaExt.IncrementCounter()
416 Записывает в g_NvidiaExt[index].src0u.xy значение addressTemp
417 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.y
418 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
419 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
420 Записывает в retVal.y значение g_NvidiaExt[index].dst0u.x
422 Возвращает retVal
```

<a id="sym-1845702"></a>

## __NvAtomicOpFP16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 425 · function

```
uint2 __NvAtomicOpFP16x2(RWTexture3D<float4> uav,uint3 address,uint2 fp16x2Val,uint atomicOpType)
```

AST · строки 425–451

```
427 Вызывает __NvReferenceUAVForOp(uav)
430 Объявляет — uint2 retVal;
433 Объявляет — uint3 addressTemp = uint3(address.x * 2, address.y, address.z);
434 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
435 Записывает в g_NvidiaExt[index].src0u.xyz значение addressTemp
436 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.x
437 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
438 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
439 Записывает в retVal.x значение g_NvidiaExt[index].dst0u.x
442 Операция — addressTemp.x++
443 Записывает в index значение g_NvidiaExt.IncrementCounter()
444 Записывает в g_NvidiaExt[index].src0u.xyz значение addressTemp
445 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.y
446 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
447 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
448 Записывает в retVal.y значение g_NvidiaExt[index].dst0u.x
450 Возвращает retVal
```

<a id="sym-1845703"></a>

## __fp32x2Tofp16x2

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 453 · function

```
uint __fp32x2Tofp16x2(float2 val)
```

AST · строки 453–456

```
455 Возвращает (f32tof16(val.y)<<16) | f32tof16(val.x)
```

<a id="sym-1845704"></a>

## __fp32x4Tofp16x4

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 458 · function

```
uint2 __fp32x4Tofp16x4(float4 val)
```

AST · строки 458–461

```
460 Возвращает uint2( (f32tof16(val.y)<<16) | f32tof16(val.x), (f32tof16(val.w)<<16) | f32tof16(val.z) )
```

<a id="sym-1845705"></a>

## __NvAtomicAddFP32

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 469 · function

```
float __NvAtomicAddFP32(RWByteAddressBuffer uav,uint byteAddress,float val)
```

AST · строки 469–479

```
471 Вызывает __NvReferenceUAVForOp(uav)
472 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
473 Записывает в g_NvidiaExt[index].src0u.x значение byteAddress
474 Записывает в g_NvidiaExt[index].src1u.x значение asuint(val)
475 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_ADD
476 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP32_ATOMIC
478 Возвращает asfloat(g_NvidiaExt[index].dst0u.x)
```

<a id="sym-1845706"></a>

## __NvAtomicAddFP32

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 481 · function

```
float __NvAtomicAddFP32(RWTexture1D<float> uav,uint address,float val)
```

AST · строки 481–491

```
483 Вызывает __NvReferenceUAVForOp(uav)
484 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
485 Записывает в g_NvidiaExt[index].src0u.x значение address
486 Записывает в g_NvidiaExt[index].src1u.x значение asuint(val)
487 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_ADD
488 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP32_ATOMIC
490 Возвращает asfloat(g_NvidiaExt[index].dst0u.x)
```

<a id="sym-1845707"></a>

## __NvAtomicAddFP32

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 493 · function

```
float __NvAtomicAddFP32(RWTexture2D<float> uav,uint2 address,float val)
```

AST · строки 493–503

```
495 Вызывает __NvReferenceUAVForOp(uav)
496 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
497 Записывает в g_NvidiaExt[index].src0u.xy значение address
498 Записывает в g_NvidiaExt[index].src1u.x значение asuint(val)
499 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_ADD
500 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP32_ATOMIC
502 Возвращает asfloat(g_NvidiaExt[index].dst0u.x)
```

<a id="sym-1845708"></a>

## __NvAtomicAddFP32

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 505 · function

```
float __NvAtomicAddFP32(RWTexture3D<float> uav,uint3 address,float val)
```

AST · строки 505–515

```
507 Вызывает __NvReferenceUAVForOp(uav)
508 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
509 Записывает в g_NvidiaExt[index].src0u.xyz значение address
510 Записывает в g_NvidiaExt[index].src1u.x значение asuint(val)
511 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_ADD
512 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP32_ATOMIC
514 Возвращает asfloat(g_NvidiaExt[index].dst0u.x)
```

<a id="sym-1845709"></a>

## __NvAtomicCompareExchangeUINT64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 525 · function

```
uint2 __NvAtomicCompareExchangeUINT64(RWByteAddressBuffer uav,uint byteAddress,uint2 compareValue,uint2 value)
```

AST · строки 525–537

```
527 Вызывает __NvReferenceUAVForOp(uav)
529 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
530 Записывает в g_NvidiaExt[index].src0u.x значение byteAddress
531 Записывает в g_NvidiaExt[index].src1u.xy значение compareValue
532 Записывает в g_NvidiaExt[index].src1u.zw значение value
533 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_CAS
534 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
536 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-1845710"></a>

## __NvAtomicOpUINT64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 539 · function

```
uint2 __NvAtomicOpUINT64(RWByteAddressBuffer uav,uint byteAddress,uint2 value,uint atomicOpType)
```

AST · строки 539–550

```
541 Вызывает __NvReferenceUAVForOp(uav)
543 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
544 Записывает в g_NvidiaExt[index].src0u.x значение byteAddress
545 Записывает в g_NvidiaExt[index].src1u.xy значение value
546 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
547 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
549 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-1845711"></a>

## __NvAtomicCompareExchangeUINT64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 552 · function

```
uint2 __NvAtomicCompareExchangeUINT64(RWTexture1D<uint2> uav,uint address,uint2 compareValue,uint2 value)
```

AST · строки 552–564

```
554 Вызывает __NvReferenceUAVForOp(uav)
556 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
557 Записывает в g_NvidiaExt[index].src0u.x значение address
558 Записывает в g_NvidiaExt[index].src1u.xy значение compareValue
559 Записывает в g_NvidiaExt[index].src1u.zw значение value
560 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_CAS
561 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
563 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-1845712"></a>

## __NvAtomicOpUINT64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 566 · function

```
uint2 __NvAtomicOpUINT64(RWTexture1D<uint2> uav,uint address,uint2 value,uint atomicOpType)
```

AST · строки 566–577

```
568 Вызывает __NvReferenceUAVForOp(uav)
570 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
571 Записывает в g_NvidiaExt[index].src0u.x значение address
572 Записывает в g_NvidiaExt[index].src1u.xy значение value
573 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
574 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
576 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-1845713"></a>

## __NvAtomicCompareExchangeUINT64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 579 · function

```
uint2 __NvAtomicCompareExchangeUINT64(RWTexture2D<uint2> uav,uint2 address,uint2 compareValue,uint2 value)
```

AST · строки 579–591

```
581 Вызывает __NvReferenceUAVForOp(uav)
583 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
584 Записывает в g_NvidiaExt[index].src0u.xy значение address
585 Записывает в g_NvidiaExt[index].src1u.xy значение compareValue
586 Записывает в g_NvidiaExt[index].src1u.zw значение value
587 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_CAS
588 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
590 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-1845714"></a>

## __NvAtomicOpUINT64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 593 · function

```
uint2 __NvAtomicOpUINT64(RWTexture2D<uint2> uav,uint2 address,uint2 value,uint atomicOpType)
```

AST · строки 593–604

```
595 Вызывает __NvReferenceUAVForOp(uav)
597 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
598 Записывает в g_NvidiaExt[index].src0u.xy значение address
599 Записывает в g_NvidiaExt[index].src1u.xy значение value
600 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
601 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
603 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-1845715"></a>

## __NvAtomicCompareExchangeUINT64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 606 · function

```
uint2 __NvAtomicCompareExchangeUINT64(RWTexture3D<uint2> uav,uint3 address,uint2 compareValue,uint2 value)
```

AST · строки 606–618

```
608 Вызывает __NvReferenceUAVForOp(uav)
610 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
611 Записывает в g_NvidiaExt[index].src0u.xyz значение address
612 Записывает в g_NvidiaExt[index].src1u.xy значение compareValue
613 Записывает в g_NvidiaExt[index].src1u.zw значение value
614 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_CAS
615 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
617 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-1845716"></a>

## __NvAtomicOpUINT64

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 620 · function

```
uint2 __NvAtomicOpUINT64(RWTexture3D<uint2> uav,uint3 address,uint2 value,uint atomicOpType)
```

AST · строки 620–631

```
622 Вызывает __NvReferenceUAVForOp(uav)
624 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
625 Записывает в g_NvidiaExt[index].src0u.xyz значение address
626 Записывает в g_NvidiaExt[index].src1u.xy значение value
627 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
628 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
630 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-1845717"></a>

## __NvFootprint

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 634 · function

```
uint4 __NvFootprint(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint footprintmode,uint gran,int3 offset=int3 (0,0,0))
```

AST · строки 634–657

```
636 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
637 Записывает в g_NvidiaExt[index].src0u.x значение texIndex
638 Записывает в g_NvidiaExt[index].src0u.y значение smpIndex
639 Записывает в g_NvidiaExt[index].src1u.xyz значение asuint(location)
640 Записывает в g_NvidiaExt[index].src1u.w значение gran
641 Записывает в g_NvidiaExt[index].src3u.x значение texSpace
642 Записывает в g_NvidiaExt[index].src3u.y значение smpSpace
643 Записывает в g_NvidiaExt[index].src3u.z значение texType
644 Записывает в g_NvidiaExt[index].src3u.w значение footprintmode
645 Записывает в g_NvidiaExt[index].src4u.xyz значение asuint(offset)
647 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FOOTPRINT
648 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 4
651 Объявляет — uint4 op;
652 Записывает в op.x значение g_NvidiaExt.IncrementCounter()
653 Записывает в op.y значение g_NvidiaExt.IncrementCounter()
654 Записывает в op.z значение g_NvidiaExt.IncrementCounter()
655 Записывает в op.w значение g_NvidiaExt.IncrementCounter()
656 Возвращает op
```

<a id="sym-1845718"></a>

## __NvFootprintBias

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 659 · function

```
uint4 __NvFootprintBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint footprintmode,uint gran,float bias,int3 offset=int3 (0,0,0))
```

AST · строки 659–683

```
661 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
662 Записывает в g_NvidiaExt[index].src0u.x значение texIndex
663 Записывает в g_NvidiaExt[index].src0u.y значение smpIndex
664 Записывает в g_NvidiaExt[index].src1u.xyz значение asuint(location)
665 Записывает в g_NvidiaExt[index].src1u.w значение gran
666 Записывает в g_NvidiaExt[index].src2u.x значение asuint(bias)
667 Записывает в g_NvidiaExt[index].src3u.x значение texSpace
668 Записывает в g_NvidiaExt[index].src3u.y значение smpSpace
669 Записывает в g_NvidiaExt[index].src3u.z значение texType
670 Записывает в g_NvidiaExt[index].src3u.w значение footprintmode
671 Записывает в g_NvidiaExt[index].src4u.xyz значение asuint(offset)
673 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FOOTPRINT_BIAS
674 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 4
677 Объявляет — uint4 op;
678 Записывает в op.x значение g_NvidiaExt.IncrementCounter()
679 Записывает в op.y значение g_NvidiaExt.IncrementCounter()
680 Записывает в op.z значение g_NvidiaExt.IncrementCounter()
681 Записывает в op.w значение g_NvidiaExt.IncrementCounter()
682 Возвращает op
```

<a id="sym-1845719"></a>

## __NvFootprintLevel

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 685 · function

```
uint4 __NvFootprintLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint footprintmode,uint gran,float lodLevel,int3 offset=int3 (0,0,0))
```

AST · строки 685–709

```
687 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
688 Записывает в g_NvidiaExt[index].src0u.x значение texIndex
689 Записывает в g_NvidiaExt[index].src0u.y значение smpIndex
690 Записывает в g_NvidiaExt[index].src1u.xyz значение asuint(location)
691 Записывает в g_NvidiaExt[index].src1u.w значение gran
692 Записывает в g_NvidiaExt[index].src2u.x значение asuint(lodLevel)
693 Записывает в g_NvidiaExt[index].src3u.x значение texSpace
694 Записывает в g_NvidiaExt[index].src3u.y значение smpSpace
695 Записывает в g_NvidiaExt[index].src3u.z значение texType
696 Записывает в g_NvidiaExt[index].src3u.w значение footprintmode
697 Записывает в g_NvidiaExt[index].src4u.xyz значение asuint(offset)
699 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FOOTPRINT_LEVEL
700 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 4
703 Объявляет — uint4 op;
704 Записывает в op.x значение g_NvidiaExt.IncrementCounter()
705 Записывает в op.y значение g_NvidiaExt.IncrementCounter()
706 Записывает в op.z значение g_NvidiaExt.IncrementCounter()
707 Записывает в op.w значение g_NvidiaExt.IncrementCounter()
708 Возвращает op
```

<a id="sym-1845720"></a>

## __NvFootprintGrad

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 711 · function

```
uint4 __NvFootprintGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint footprintmode,uint gran,float3 ddx,float3 ddy,int3 offset=int3 (0,0,0))
```

AST · строки 711–735

```
713 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
714 Записывает в g_NvidiaExt[index].src0u.x значение texIndex
715 Записывает в g_NvidiaExt[index].src0u.y значение smpIndex
716 Записывает в g_NvidiaExt[index].src1u.xyz значение asuint(location)
717 Записывает в g_NvidiaExt[index].src1u.w значение gran
718 Записывает в g_NvidiaExt[index].src2u.xyz значение asuint(ddx)
719 Записывает в g_NvidiaExt[index].src5u.xyz значение asuint(ddy)
720 Записывает в g_NvidiaExt[index].src3u.x значение texSpace
721 Записывает в g_NvidiaExt[index].src3u.y значение smpSpace
722 Записывает в g_NvidiaExt[index].src3u.z значение texType
723 Записывает в g_NvidiaExt[index].src3u.w значение footprintmode
724 Записывает в g_NvidiaExt[index].src4u.xyz значение asuint(offset)
725 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FOOTPRINT_GRAD
726 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 4
729 Объявляет — uint4 op;
730 Записывает в op.x значение g_NvidiaExt.IncrementCounter()
731 Записывает в op.y значение g_NvidiaExt.IncrementCounter()
732 Записывает в op.z значение g_NvidiaExt.IncrementCounter()
733 Записывает в op.w значение g_NvidiaExt.IncrementCounter()
734 Возвращает op
```

<a id="sym-1845721"></a>

## __NvGetSpecial

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 738 · function

```
uint __NvGetSpecial(uint subOpCode)
```

AST · строки 738–744

```
740 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
741 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_GET_SPECIAL
742 Записывает в g_NvidiaExt[index].src0u.x значение subOpCode
743 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845722"></a>

## __NvShflGeneric

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 747 · function

```
int __NvShflGeneric(int val,uint srcLane,uint maskClampVal,out uint laneValid)
```

AST · строки 747–758

```
749 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
750 Записывает в g_NvidiaExt[index].src0u.x значение val
751 Записывает в g_NvidiaExt[index].src0u.y значение srcLane
752 Записывает в g_NvidiaExt[index].src0u.z значение maskClampVal
753 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL_GENERIC
754 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 2
756 Записывает в laneValid значение asuint(g_NvidiaExt.IncrementCounter())
757 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845723"></a>

## __NvRtGetCandidateClusterID

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 766 · function

```
uint __NvRtGetCandidateClusterID(uint rqFlags)
```

AST · строки 766–772

```
768 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
769 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_GET_CANDIDATE_CLUSTER_ID
770 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
771 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845724"></a>

## __NvRtGetCommittedClusterID

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 774 · function

```
uint __NvRtGetCommittedClusterID(uint rqFlags)
```

AST · строки 774–780

```
776 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
777 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_GET_COMMITTED_CLUSTER_ID
778 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
779 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-1845725"></a>

## __NvRtCandidateTriangleObjectPositions

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 782 · function

```
float3x3 __NvRtCandidateTriangleObjectPositions(uint rqFlags)
```

AST · строки 782–799

```
784 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
785 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_TRIANGLE_OBJECT_POSITIONS
786 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
788 Объявляет — float3x3 ret;
789 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
790 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
791 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
792 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
793 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
794 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
795 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
796 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
797 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
798 Возвращает ret
```

<a id="sym-1845726"></a>

## __NvRtCommittedTriangleObjectPositions

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 801 · function

```
float3x3 __NvRtCommittedTriangleObjectPositions(uint rqFlags)
```

AST · строки 801–818

```
803 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
804 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_TRIANGLE_OBJECT_POSITIONS
805 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
807 Объявляет — float3x3 ret;
808 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
809 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
810 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
811 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
812 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
813 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
814 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
815 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
816 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
817 Возвращает ret
```

<a id="sym-1845727"></a>

## __NvRtCandidateIsNonOpaqueSphere

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 820 · function

```
bool __NvRtCandidateIsNonOpaqueSphere(uint rqFlags)
```

AST · строки 820–827

```
822 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
823 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_IS_NONOPAQUE_SPHERE
824 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
825 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
826 Возвращает ret != 0
```

<a id="sym-1845728"></a>

## __NvRtCandidateIsNonOpaqueLss

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 829 · function

```
bool __NvRtCandidateIsNonOpaqueLss(uint rqFlags)
```

AST · строки 829–836

```
831 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
832 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_IS_NONOPAQUE_LSS
833 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
834 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
835 Возвращает ret != 0
```

<a id="sym-1845729"></a>

## __NvRtCandidateLssHitParameter

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 838 · function

```
float __NvRtCandidateLssHitParameter(uint rqFlags)
```

AST · строки 838–845

```
840 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
841 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_LSS_HIT_PARAMETER
842 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
843 Объявляет — float ret = asfloat(g_NvidiaExt.IncrementCounter());
844 Возвращает ret
```

<a id="sym-1845730"></a>

## __NvRtCandidateSphereObjectPositionAndRadius

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 847 · function

```
float4 __NvRtCandidateSphereObjectPositionAndRadius(uint rqFlags)
```

AST · строки 847–859

```
849 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
850 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_SPHERE_OBJECT_POSITION_AND_RADIUS
851 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
853 Объявляет — float4 ret;
854 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
855 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
856 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
857 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
858 Возвращает ret
```

<a id="sym-1845731"></a>

## __NvRtCandidateLssObjectPositionsAndRadii

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 861 · function

```
float2x4 __NvRtCandidateLssObjectPositionsAndRadii(uint rqFlags)
```

AST · строки 861–877

```
863 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
864 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_LSS_OBJECT_POSITIONS_AND_RADII
865 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
867 Объявляет — float2x4 ret;
868 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
869 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
870 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
871 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
872 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
873 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
874 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
875 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
876 Возвращает ret
```

<a id="sym-1845732"></a>

## __NvRtCandidateBuiltinPrimitiveRayT

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 879 · function

```
float __NvRtCandidateBuiltinPrimitiveRayT(uint rqFlags)
```

AST · строки 879–886

```
881 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
882 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_BUILTIN_PRIMITIVE_RAY_T
883 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
884 Объявляет — float ret = asfloat(g_NvidiaExt.IncrementCounter());
885 Возвращает ret
```

<a id="sym-1845733"></a>

## __NvRtCommittedIsSphere

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 888 · function

```
bool __NvRtCommittedIsSphere(uint rqFlags)
```

AST · строки 888–895

```
890 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
891 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_IS_SPHERE
892 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
893 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
894 Возвращает ret != 0
```

<a id="sym-1845734"></a>

## __NvRtCommittedIsLss

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 897 · function

```
bool __NvRtCommittedIsLss(uint rqFlags)
```

AST · строки 897–904

```
899 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
900 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_IS_LSS
901 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
902 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
903 Возвращает ret != 0
```

<a id="sym-1845735"></a>

## __NvRtCommittedLssHitParameter

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 906 · function

```
float __NvRtCommittedLssHitParameter(uint rqFlags)
```

AST · строки 906–913

```
908 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
909 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_LSS_HIT_PARAMETER
910 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
911 Объявляет — float ret = asfloat(g_NvidiaExt.IncrementCounter());
912 Возвращает ret
```

<a id="sym-1845736"></a>

## __NvRtCommittedSphereObjectPositionAndRadius

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 915 · function

```
float4 __NvRtCommittedSphereObjectPositionAndRadius(uint rqFlags)
```

AST · строки 915–927

```
917 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
918 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_SPHERE_OBJECT_POSITION_AND_RADIUS
919 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
921 Объявляет — float4 ret;
922 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
923 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
924 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
925 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
926 Возвращает ret
```

<a id="sym-1845737"></a>

## __NvRtCommittedLssObjectPositionsAndRadii

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 929 · function

```
float2x4 __NvRtCommittedLssObjectPositionsAndRadii(uint rqFlags)
```

AST · строки 929–945

```
931 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
932 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_LSS_OBJECT_POSITIONS_AND_RADII
933 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
935 Объявляет — float2x4 ret;
936 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
937 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
938 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
939 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
940 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
941 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
942 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
943 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
944 Возвращает ret
```

<a id="sym-1845738"></a>

## __NvRtCommitNonOpaqueBuiltinPrimitiveHit

Source/ThirdParty/NVIDIA/nvapi/nvHLSLExtnsInternal.h, строка 947 · function

```
void __NvRtCommitNonOpaqueBuiltinPrimitiveHit(uint rqFlags)
```

AST · строки 947–953

```
949 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
950 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMIT_NONOPAQUE_BUILTIN_PRIMITIVE_HIT
951 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
952 Объявляет — uint handle = g_NvidiaExt.IncrementCounter();
```

<a id="sym-1845739"></a>

## NvAPI_Initialize

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 87 · prototype

```
NVAPI_INTERFACE NvAPI_Initialize()
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Initialize

! This function initializes the NvAPI library (if not already initialized) but always increments the ref-counter.
! This must be called before calling other NvAPI_ functions.
! Note: It is now mandatory to call NvAPI_Initialize before calling any other NvAPI.
! NvAPI_Unload should be called to unload the NVAPI Library.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \return      This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!              specific meaning for this API, they are listed below.
! \retval      NVAPI_LIBRARY_NOT_FOUND  Failed to load the NVAPI support library
! \sa nvapistatus
! \ingroup nvapifunctions
```

<a id="sym-1845740"></a>

## NvAPI_Unload

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 117 · prototype

```
NVAPI_INTERFACE NvAPI_Unload()
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Unload

!   DESCRIPTION: Decrements the ref-counter and when it reaches ZERO, unloads NVAPI library.
!                This must be called in pairs with NvAPI_Initialize.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!        If the client wants unload functionality, it is recommended to always call NvAPI_Initialize and NvAPI_Unload in pairs.
!
!  Unloading NvAPI library is not supported when the library is in a resource locked state.
!  Some functions in the NvAPI library initiates an operation or allocates certain resources
!  and there are corresponding functions available, to complete the operation or free the
!  allocated resources. All such function pairs are designed to prevent unloading NvAPI library.
!
!  For example, if NvAPI_Unload is called after NvAPI_XXX which locks a resource, it fails with
!  NVAPI_ERROR. Developers need to call the corresponding NvAPI_YYY to unlock the resources,
!  before calling NvAPI_Unload again.
!
! \return      This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!              specific meaning for this API, they are listed below.
! \retval      NVAPI_API_IN_USE       Atleast an API is still being called hence cannot unload requested driver.
!
! \ingroup nvapifunctions
```

<a id="sym-1845741"></a>

## NvAPI_GetErrorMessage

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 136 · prototype

```
NVAPI_INTERFACE NvAPI_GetErrorMessage(NvAPI_Status nr,NvAPI_ShortString szDesc)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetErrorMessage

! This function converts an NvAPI error code into a null terminated string.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \param nr      The error code to convert
! \param szDesc  The string corresponding to the error code
!
! \return NULL terminated string (always, never NULL)
! \ingroup nvapifunctions
```

<a id="sym-1845742"></a>

## NvAPI_GetInterfaceVersionString

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 157 · prototype

```
NVAPI_INTERFACE NvAPI_GetInterfaceVersionString(NvAPI_ShortString szDesc)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetInterfaceVersionString

! This function returns a string describing the version of the NvAPI library.
!               The contents of the string are human readable.  Do not assume a fixed
!                format.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \param  szDesc User readable string giving NvAPI version information
!
! \return See \ref nvapistatus for the list of possible return values.
! \ingroup nvapifunctions
```

<a id="sym-1845743"></a>

## NvAPI_GetInterfaceVersionStringEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 177 · prototype

```
NVAPI_INTERFACE NvAPI_GetInterfaceVersionStringEx(NvAPI_ShortString szDesc)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetInterfaceVersionStringEx

! This function returns a string describing the version of the NvAPI library.
!               The contents of the string are human readable.  Do not assume a fixed  format.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 450
!
! \param  szDesc User readable string giving NvAPI version information
!
! \return See \ref nvapistatus for the list of possible return values.
! \ingroup nvapifunctions
```

<a id="sym-1845744"></a>

## NvAPI_GPU_GetEDID

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 345 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetEDID(NvPhysicalGpuHandle hPhysicalGpu,NvU32 displayOutputId,NV_EDID * pEDID)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845745"></a>

## NvAPI_SetView

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 745 · prototype

```
NvAPI_SetView(NvDisplayHandle hNvDisplay,NV_VIEW_TARGET_INFO * pTargetInfo,NV_TARGET_VIEW_MODE targetView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845746"></a>

## NvAPI_SetViewEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 884 · prototype

```
NvAPI_SetViewEx(NvDisplayHandle hNvDisplay,NV_DISPLAY_PATH_INFO * pPathInfo,NV_TARGET_VIEW_MODE displayView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845747"></a>

## NvAPI_GetDisplayDriverVersion

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1372 · prototype

```
NvAPI_GetDisplayDriverVersion(NvDisplayHandle hNvDisplay,NV_DISPLAY_DRIVER_VERSION * pVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845748"></a>

## NvAPI_OGL_ExpertModeSet

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1501 · prototype

```
NVAPI_INTERFACE NvAPI_OGL_ExpertModeSet(NvU32 expertDetailLevel,NvU32 expertReportMask,NvU32 expertOutputMask,NVAPI_OGLEXPERT_CALLBACK expertCallback)
```

Комментарий исходника

```
! \ingroup oglapi
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1845749"></a>

## NvAPI_OGL_ExpertModeGet

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1509 · prototype

```
NVAPI_INTERFACE NvAPI_OGL_ExpertModeGet(NvU32 * pExpertDetailLevel,NvU32 * pExpertReportMask,NvU32 * pExpertOutputMask,NVAPI_OGLEXPERT_CALLBACK * pExpertCallback)
```

Комментарий исходника

```
! \addtogroup oglapi
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1845750"></a>

## NvAPI_OGL_ExpertModeDefaultsSet

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1551 · prototype

```
NVAPI_INTERFACE NvAPI_OGL_ExpertModeDefaultsSet(NvU32 expertDetailLevel,NvU32 expertReportMask,NvU32 expertOutputMask)
```

Комментарий исходника

```
! \ingroup oglapi
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1845751"></a>

## NvAPI_OGL_ExpertModeDefaultsGet

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1558 · prototype

```
NVAPI_INTERFACE NvAPI_OGL_ExpertModeDefaultsGet(NvU32 * pExpertDetailLevel,NvU32 * pExpertReportMask,NvU32 * pExpertOutputMask)
```

Комментарий исходника

```
! \addtogroup oglapi
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1845752"></a>

## NvAPI_EnumTCCPhysicalGPUs

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1593 · prototype

```
NVAPI_INTERFACE NvAPI_EnumTCCPhysicalGPUs(NvPhysicalGpuHandle nvGPUHandle[NVAPI_MAX_PHYSICAL_GPUS],NvU32 * pGpuCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_EnumTCCPhysicalGPUs

! This function returns an array of physical GPU handles that are in TCC Mode.
! Each handle represents a physical GPU present in the system in TCC Mode.
! That GPU may not be visible to the OS directly.
!
! The array nvGPUHandle will be filled with physical GPU handle values. The returned
! gpuCount determines how many entries in the array are valid.
!
! NOTE: Handles enumerated by this API are only valid for NvAPIs that are tagged as TCC_SUPPORTED
!       If handle is passed to any other API, it will fail with NVAPI_INVALID_HANDLE
!
!       For WDDM GPU handles please use NvAPI_EnumPhysicalGPUs()
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \param [out]   nvGPUHandle      Physical GPU array that will contain all TCC Physical GPUs
! \param [out]   pGpuCount        count represent the number of valid entries in nvGPUHandle
!
!
! \retval NVAPI_INVALID_ARGUMENT         nvGPUHandle or pGpuCount is NULL
! \ingroup gpu
```

<a id="sym-1845753"></a>

## NvAPI_EnumLogicalGPUs

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1624 · prototype

```
NVAPI_INTERFACE NvAPI_EnumLogicalGPUs(NvLogicalGpuHandle nvGPUHandle[NVAPI_MAX_LOGICAL_GPUS],NvU32 * pGpuCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_EnumLogicalGPUs

! This function returns an array of logical GPU handles.
!
! Each handle represents one or more GPUs acting in concert as a single graphics device.
!
! At least one GPU must be present in the system and running an NVIDIA display driver.
!
! The array nvGPUHandle will be filled with logical GPU handle values.  The returned
! gpuCount determines how many entries in the array are valid.
!
! \note All logical GPUs handles get invalidated on a GPU topology change, so the calling
!       application is required to renum the logical GPU handles to get latest physical handle
!       mapping after every GPU topology change activated by a call to NvAPI_SetGpuTopologies().
!
! To detect if SLI rendering is enabled, use NvAPI_D3D_GetCurrentSLIState().
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         nvGPUHandle or pGpuCount is NULL
! \retval NVAPI_OK                       One or more handles were returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \ingroup gpu
```

<a id="sym-1845754"></a>

## NvAPI_GetPhysicalGPUsFromDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1650 · prototype

```
NVAPI_INTERFACE NvAPI_GetPhysicalGPUsFromDisplay(NvDisplayHandle hNvDisp,NvPhysicalGpuHandle nvGPUHandle[NVAPI_MAX_PHYSICAL_GPUS],NvU32 * pGpuCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetPhysicalGPUsFromDisplay

! This function returns an array of physical GPU handles associated with the specified display.
!
! At least one GPU must be present in the system and running an NVIDIA display driver.
!
! The array nvGPUHandle will be filled with physical GPU handle values.  The returned
! gpuCount determines how many entries in the array are valid.
!
! If the display corresponds to more than one physical GPU, the first GPU returned
! is the one with the attached active output.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         hNvDisp is not valid; nvGPUHandle or pGpuCount is NULL
! \retval NVAPI_OK                       One or more handles were returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  no NVIDIA GPU driving a display was found
! \ingroup gpu
```

<a id="sym-1845755"></a>

## NvAPI_GetPhysicalGPUFromUnAttachedDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1672 · prototype

```
NVAPI_INTERFACE NvAPI_GetPhysicalGPUFromUnAttachedDisplay(NvUnAttachedDisplayHandle hNvUnAttachedDisp,NvPhysicalGpuHandle * pPhysicalGpu)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetPhysicalGPUFromUnAttachedDisplay

! This function returns a physical GPU handle associated with the specified unattached display.
! The source GPU is a physical render GPU which renders the frame buffer but may or may not drive the scan out.
!
! At least one GPU must be present in the system and running an NVIDIA display driver.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         hNvUnAttachedDisp is not valid or pPhysicalGpu is NULL.
! \retval NVAPI_OK                       One or more handles were returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \ingroup gpu
```

<a id="sym-1845756"></a>

## NvAPI_GetLogicalGPUFromDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1694 · prototype

```
NVAPI_INTERFACE NvAPI_GetLogicalGPUFromDisplay(NvDisplayHandle hNvDisp,NvLogicalGpuHandle * pLogicalGPU)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetLogicalGPUFromDisplay

! This function returns the logical GPU handle associated with the specified display.
! At least one GPU must be present in the system and running an NVIDIA display driver.
! hNvDisp can be NVAPI_DEFAULT_HANDLE or a handle enumerated from NvAPI_EnumNVidiaDisplayHandle().
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         hNvDisp is not valid; pLogicalGPU is NULL
! \retval NVAPI_OK                       One or more handles were returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \ingroup gpu
```

<a id="sym-1845757"></a>

## NvAPI_GetLogicalGPUFromPhysicalGPU

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1714 · prototype

```
NVAPI_INTERFACE NvAPI_GetLogicalGPUFromPhysicalGPU(NvPhysicalGpuHandle hPhysicalGPU,NvLogicalGpuHandle * pLogicalGPU)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetLogicalGPUFromPhysicalGPU

! This function returns the logical GPU handle associated with specified physical GPU handle.
! At least one GPU must be present in the system and running an NVIDIA display driver.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         hPhysicalGPU is not valid; pLogicalGPU is NULL
! \retval NVAPI_OK                       One or more handles were returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \ingroup gpu
```

<a id="sym-1845758"></a>

## NvAPI_GetPhysicalGPUsFromLogicalGPU

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1737 · prototype

```
NVAPI_INTERFACE NvAPI_GetPhysicalGPUsFromLogicalGPU(NvLogicalGpuHandle hLogicalGPU,NvPhysicalGpuHandle hPhysicalGPU[NVAPI_MAX_PHYSICAL_GPUS],NvU32 * pGpuCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetPhysicalGPUsFromLogicalGPU

!  This function returns the physical GPU handles associated with the specified logical GPU handle.
!  At least one GPU must be present in the system and running an NVIDIA display driver.
!
!  The array hPhysicalGPU will be filled with physical GPU handle values.  The returned
!  gpuCount determines how many entries in the array are valid.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT             hLogicalGPU is not valid; hPhysicalGPU is NULL
! \retval NVAPI_OK                           One or more handles were returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND      No NVIDIA GPU driving a display was found
! \retval NVAPI_EXPECTED_LOGICAL_GPU_HANDLE  hLogicalGPU was not a logical GPU handle
! \ingroup gpu
```

<a id="sym-1845759"></a>

## NvAPI_GetPhysicalGPUFromGPUID

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1759 · prototype

```
NVAPI_INTERFACE NvAPI_GetPhysicalGPUFromGPUID(NvU32 gpuId,NvPhysicalGpuHandle * pPhysicalGPU)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetPhysicalGPUFromGPUID

!  Do not use this function for new software development.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         gpuId is zero or pPhysicalGPU is NULL
! \retval NVAPI_OK                       Handle was returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \ingroup gpu
```

<a id="sym-1845760"></a>

## NvAPI_GetGPUIDfromPhysicalGPU

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1781 · prototype

```
NVAPI_INTERFACE NvAPI_GetGPUIDfromPhysicalGPU(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pGpuId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetGPUIDfromPhysicalGPU

!  Do not use this function for new software development.

! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 95
!
! \retval NVAPI_INVALID_ARGUMENT         hPhysicalGpu is NULL or invalid. Re-enumerate the GPU handles.
! \retval NVAPI_OK                       Handle was returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \ingroup gpu
```

<a id="sym-1845761"></a>

## NvAPI_GPU_GetShaderSubPipeCount

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1806 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetShaderSubPipeCount(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetShaderSubPipeCount

!   DESCRIPTION: This function retrieves the number of Shader SubPipes on the GPU
!                On newer architectures, this corresponds to the number of SM units
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 170
!
! \retval NVAPI_INVALID_ARGUMENT: pCount is NULL
! \retval NVAPI_OK: *pCount is set
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND: no NVIDIA GPU driving a display was found
! \retval NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE: hPhysicalGpu was not a physical GPU handle
!
! \ingroup   gpu
```

<a id="sym-1845762"></a>

## NvAPI_GPU_GetGpuCoreCount

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1831 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetGpuCoreCount(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetGpuCoreCount

!   DESCRIPTION: Retrieves the total number of cores defined for a GPU.
!                Returns 0 on architectures that don't define GPU cores.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \retval ::NVAPI_INVALID_ARGUMENT              pCount is NULL
! \retval ::NVAPI_OK                            *pCount is set
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND       no NVIDIA GPU driving a display was found
! \retval ::NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle
! \retval ::NVAPI_NOT_SUPPORTED                 API call is not supported on current architecture
!
! \ingroup gpu
```

<a id="sym-1845763"></a>

## NvAPI_GPU_GetAllOutputs

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1853 · prototype

```
NvAPI_GPU_GetAllOutputs(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pOutputsMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845764"></a>

## NvAPI_GPU_GetConnectedOutputs

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1877 · prototype

```
NvAPI_GPU_GetConnectedOutputs(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pOutputsMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845765"></a>

## NvAPI_GPU_GetConnectedSLIOutputs

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1904 · prototype

```
NvAPI_GPU_GetConnectedSLIOutputs(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pOutputsMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845766"></a>

## NvAPI_GPU_GetConnectedDisplayIds

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 1996 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetConnectedDisplayIds(__in NvPhysicalGpuHandle hPhysicalGpu,__inout_ecount_part_opt (* pDisplayIdCount,* pDisplayIdCount)NV_GPU_DISPLAYIDS * pDisplayIds,__inout NvU32 * pDisplayIdCount,__in NvU32 flags)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetConnectedDisplayIds

!
!   DESCRIPTION: Due to space limitation NvAPI_GPU_GetConnectedOutputs can return maximum 32 devices, but
!                this is no longer true for DPMST. NvAPI_GPU_GetConnectedDisplayIds will return all
!                the connected display devices in the form of displayIds for the associated hPhysicalGpu.
!                This function can accept set of flags to request cached, uncached, sli and lid to get the connected devices.
!                Default value for flags will be cached .
!
! HOW TO USE: 1) for each PhysicalGpu, make a call to get the number of connected displayId's
!                using NvAPI_GPU_GetConnectedDisplayIds by passing the pDisplayIds as NULL
!                On call success:
!
!             2) If pDisplayIdCount is greater than 0, allocate memory based on pDisplayIdCount. Then make a call NvAPI_GPU_GetConnectedDisplayIds to populate DisplayIds.
!                However, if pDisplayIdCount is 0, do not make this call.
! SUPPORTED OS:  Windows 10 and higher
!
! \param [in]     hPhysicalGpu   - GPU selection
! \param [in]     flags          - One or more defines from NV_GPU_CONNECTED_IDS_FLAG_* as valid flags.
! \param [in,out]     pDisplayIds   - Pointer to an NV_GPU_DISPLAYIDS struct, each entry represents a one displayID and its attributes
! \param [in]     pDisplayIdCount - Number of displayId's.
!
! \retval  NVAPI_INVALID_ARGUMENT: hPhysicalGpu or pDisplayIds or pDisplayIdCount is NULL
! \retval  NVAPI_OK: *pDisplayIds contains a set of GPU-output identifiers
! \retval  NVAPI_NO_CONNECTOR_FOUND: the hPhysicalGpu doesn't have valid display connectors
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE: hPhysicalGpu was not a physical GPU handle
!
! \ingroup gpu
```

<a id="sym-1845767"></a>

## NvAPI_GPU_GetAllDisplayIds

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2038 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetAllDisplayIds(__in NvPhysicalGpuHandle hPhysicalGpu,__inout_ecount_part_opt (* pDisplayIdCount,* pDisplayIdCount)NV_GPU_DISPLAYIDS * pDisplayIds,__inout NvU32 * pDisplayIdCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetAllDisplayIds

!   DESCRIPTION: This API returns display IDs for all possible outputs on the GPU.
!                For DPMST connector, it will return display IDs for all the video sinks in the topology. \n
! HOW TO USE: 1. The first call should be made to get the all display ID count. To get the display ID count, send in         \n
!                  a) hPhysicalGpu    - a valid WDDM type GPU handle(enumerated using NvAPI_SYS_GetPhysicalGPUs()) as input, \n
!                  b) pDisplayIds     - NULL, as we just want to get the display ID count.                           \n
!                  c) pDisplayIdCount - a valid pointer to NvU32, whose value is set to ZERO.                        \n
!                If all parameters are correct and this call is successful, this call will return the display ID's count. \n
!             2. To get the display ID array, make the second call to NvAPI_GPU_GetAllDisplayIds() with              \n
!                  a) hPhysicalGpu    - should be same value which was sent in first call,                           \n
!                  b) pDisplayIds     - pointer to the display ID array allocated by caller based on display ID count,    \n
!                                       eg. malloc(sizeof(NV_GPU_DISPLAYIDS) * pDisplayIdCount).                     \n
!                  c) pDisplayIdCount - a valid pointer to NvU32. This indicates for how many display IDs            \n
!                                       the memory is allocated(pDisplayIds) by the caller.                          \n
!                If all parameters are correct and this call is successful, this call will return the display ID array and actual
!                display ID count (which was obtained in the first call to NvAPI_GPU_GetAllDisplayIds). If the input display ID count is
!                less than the actual display ID count, it will overwrite the input and give the pDisplayIdCount as actual count and the
!                API will return NVAPI_INSUFFICIENT_BUFFER.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     hPhysicalGpu         GPU selection.
! \param [in,out] DisplayIds           Pointer to an array of NV_GPU_DISPLAYIDS structures, each entry represents one displayID
!                                      and its attributes.
! \param [in,out] pDisplayIdCount      As input, this parameter indicates the number of display's id's for which caller has
!                                      allocated the memory. As output, it will return the actual number of display IDs.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!          specific meaning for this API, they are listed below.
!
! \retval  NVAPI_INSUFFICIENT_BUFFER  When the input buffer(pDisplayIds) is less than the actual number of display IDs, this API
!                                     will return NVAPI_INSUFFICIENT_BUFFER.
!
! \ingroup gpu
```

<a id="sym-1845768"></a>

## NvAPI_GPU_GetConnectedOutputsWithLidState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2069 · prototype

```
NvAPI_GPU_GetConnectedOutputsWithLidState(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pOutputsMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845769"></a>

## NvAPI_GPU_GetConnectedSLIOutputsWithLidState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2094 · prototype

```
NvAPI_GPU_GetConnectedSLIOutputsWithLidState(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pOutputsMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845770"></a>

## NvAPI_GPU_GetSystemType

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2133 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetSystemType(NvPhysicalGpuHandle hPhysicalGpu,NV_SYSTEM_TYPE * pSystemType)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845771"></a>

## NvAPI_GPU_GetActiveOutputs

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2154 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetActiveOutputs(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pOutputsMask)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetActiveOutputs

!  This function is the same as NvAPI_GPU_GetAllOutputs but returns only the set of GPU output
!  identifiers that are actively driving display devices.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 85
!
! \retval    NVAPI_INVALID_ARGUMENT              hPhysicalGpu or pOutputsMask is NULL.
! \retval    NVAPI_OK                           *pOutputsMask contains a set of GPU-output identifiers.
! \retval    NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
! \retval    NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle.
! \ingroup gpu
```

<a id="sym-1845772"></a>

## NvAPI_GPU_SetEDID

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2187 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_SetEDID(NvPhysicalGpuHandle hPhysicalGpu,NvU32 displayOutputId,NV_EDID * pEDID)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_SetEDID

!  Thus function sets the EDID data for the specified GPU handle and connection bit mask.
!  User can either send (Gpu handle & output id)  or only display Id in variable displayOutputId parameter & hPhysicalGpu parameter can be default handle (0).
!  \note The EDID will be cached across the boot session and will be enumerated to the OS in this call.
!        To remove the EDID set sizeofEDID to zero.
!        OS and NVAPI connection status APIs will reflect the newly set or removed EDID dynamically.
!
!                This feature will NOT be supported on the following boards:
!                - GeForce
!                - Quadro VX
!                - Tesla
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 100
!
! \requires Administrator privileges
!
! \retval  NVAPI_INVALID_ARGUMENT              pEDID is NULL; displayOutputId has 0 or > 1 bits set
! \retval  NVAPI_OK                           *pEDID data was applied to the requested displayOutputId.
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE: hPhysicalGpu was not a physical GPU handle.
! \retval  NVAPI_NOT_SUPPORTED                 For the above mentioned GPUs
! \retval  NVAPI_INVALID_USER_PRIVILEGE        The application will require Administrator privileges to access this API.
!                                              The application can be elevated to a higher permission level by selecting "Run as Administrator".
! \ingroup gpu
```

<a id="sym-1845773"></a>

## NvAPI_GPU_GetOutputType

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2224 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetOutputType(NvPhysicalGpuHandle hPhysicalGpu,NvU32 outputId,NV_GPU_OUTPUT_TYPE * pOutputType)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845774"></a>

## NvAPI_GPU_ValidateOutputCombination

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2253 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ValidateOutputCombination(NvPhysicalGpuHandle hPhysicalGpu,NvU32 outputsMask)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_ValidateOutputCombination

!  This function determines if a set of GPU outputs can be active
!  simultaneously.  While a GPU may have <n> outputs, typically they cannot
!  all be active at the same time due to internal resource sharing.
!
!  Given a physical GPU handle and a mask of candidate outputs, this call
!  will return NVAPI_OK if all of the specified outputs can be driven
!  simultaneously.  It will return NVAPI_INVALID_COMBINATION if they cannot.
!
!  Use NvAPI_GPU_GetAllOutputs() to determine which outputs are candidates.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 85
!
! \retval  NVAPI_OK                            Combination of outputs in outputsMask are valid (can be active simultaneously).
! \retval  NVAPI_INVALID_COMBINATION           Combination of outputs in outputsMask are NOT valid.
! \retval  NVAPI_INVALID_ARGUMENT              hPhysicalGpu or outputsMask does not have at least 2 bits set.
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle.
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
! \ingroup gpu
```

<a id="sym-1845775"></a>

## NvAPI_GPU_GetFullName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2276 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetFullName(NvPhysicalGpuHandle hPhysicalGpu,NvAPI_ShortString szName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetFullName

!  This function retrieves the full GPU name as an ASCII string - for example, "Quadro FX 1400".
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \return  NVAPI_ERROR or NVAPI_OK
! \ingroup gpu
```

<a id="sym-1845776"></a>

## NvAPI_GPU_GetPCIIdentifiers

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2304 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetPCIIdentifiers(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pDeviceId,NvU32 * pSubSystemId,NvU32 * pRevisionId,NvU32 * pExtDeviceId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetPCIIdentifiers

!  This function returns the PCI identifiers associated with this GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \param   DeviceId      The internal PCI device identifier for the GPU.
! \param   SubSystemId   The internal PCI subsystem identifier for the GPU.
! \param   RevisionId    The internal PCI device-specific revision identifier for the GPU.
! \param   ExtDeviceId   The external PCI device identifier for the GPU.
!
! \retval  NVAPI_INVALID_ARGUMENT              hPhysicalGpu or an argument is NULL
! \retval  NVAPI_OK                            Arguments are populated with PCI identifiers
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle
! \ingroup gpu
```

<a id="sym-1845777"></a>

## NvAPI_GPU_GetGPUType

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2342 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetGPUType(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_TYPE * pGpuType)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetGPUType

!  DESCRIPTION: This function returns the GPU type (integrated or discrete).
!               See ::NV_GPU_TYPE.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 173
!
! \retval  NVAPI_INVALID_ARGUMENT              hPhysicalGpu
! \retval  NVAPI_OK                           *pGpuType contains the GPU type
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE: hPhysicalGpu was not a physical GPU handle
!
!  \ingroup gpu
```

<a id="sym-1845778"></a>

## NvAPI_GPU_GetBusType

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2379 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetBusType(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_BUS_TYPE * pBusType)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetBusType

!  This function returns the type of bus associated with this GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \return      This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!              specific meaning for this API, they are listed below.
! \retval      NVAPI_INVALID_ARGUMENT             hPhysicalGpu or pBusType is NULL.
! \retval      NVAPI_OK                          *pBusType contains bus identifier.
! \ingroup gpu
```

<a id="sym-1845779"></a>

## NvAPI_GPU_GetBusId

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2404 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetBusId(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pBusId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetBusId

!   DESCRIPTION: Returns the ID of the bus associated with this GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 167
!
!  \retval  NVAPI_INVALID_ARGUMENT              hPhysicalGpu or pBusId is NULL.
!  \retval  NVAPI_OK                           *pBusId contains the bus ID.
!  \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
!  \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle.
!
!  \ingroup gpu
```

<a id="sym-1845780"></a>

## NvAPI_GPU_GetBusSlotId

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2428 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetBusSlotId(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pBusSlotId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetBusSlotId

!   DESCRIPTION: Returns the ID of the bus slot associated with this GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 167
!
!  \retval  NVAPI_INVALID_ARGUMENT              hPhysicalGpu or pBusSlotId is NULL.
!  \retval  NVAPI_OK                           *pBusSlotId contains the bus slot ID.
!  \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
!  \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle.
!
!  \ingroup gpu
```

<a id="sym-1845781"></a>

## NvAPI_GPU_GetIRQ

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2453 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetIRQ(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pIRQ)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetIRQ

!  This function returns the interrupt number associated with this GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \retval  NVAPI_INVALID_ARGUMENT              hPhysicalGpu or pIRQ is NULL.
! \retval  NVAPI_OK                           *pIRQ contains interrupt number.
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle.
! \ingroup gpu
```

<a id="sym-1845782"></a>

## NvAPI_GPU_GetVbiosRevision

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2476 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetVbiosRevision(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pBiosRevision)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetVbiosRevision

!  This function returns the revision of the video BIOS associated with this GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \retval    NVAPI_INVALID_ARGUMENT               hPhysicalGpu or pBiosRevision is NULL.
! \retval    NVAPI_OK                            *pBiosRevision contains revision number.
! \retval    NVAPI_NVIDIA_DEVICE_NOT_FOUND        No NVIDIA GPU driving a display was found.
! \retval    NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE   hPhysicalGpu was not a physical GPU handle.
! \ingroup   gpu
```

<a id="sym-1845783"></a>

## NvAPI_GPU_GetVbiosOEMRevision

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2499 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetVbiosOEMRevision(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pBiosRevision)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetVbiosOEMRevision

!  This function returns the OEM revision of the video BIOS associated with this GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \retval    NVAPI_INVALID_ARGUMENT              hPhysicalGpu or pBiosRevision is NULL
! \retval    NVAPI_OK                           *pBiosRevision contains revision number
! \retval    NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found
! \retval    NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle
! \ingroup   gpu
```

<a id="sym-1845784"></a>

## NvAPI_GPU_GetVbiosVersionString

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2524 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetVbiosVersionString(NvPhysicalGpuHandle hPhysicalGpu,NvAPI_ShortString szBiosRevision)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetVbiosVersionString

!  This function returns the full video BIOS version string in the form of xx.xx.xx.xx.yy where
!  - xx numbers come from NvAPI_GPU_GetVbiosRevision() and
!  - yy comes from NvAPI_GPU_GetVbiosOEMRevision().
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \retval   NVAPI_INVALID_ARGUMENT              hPhysicalGpu is NULL.
! \retval   NVAPI_OK                            szBiosRevision contains version string.
! \retval   NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
! \retval   NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle.
! \ingroup gpu
```

<a id="sym-1845785"></a>

## NvAPI_GPU_GetAGPAperture

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2545 · prototype

```
NvAPI_GPU_GetAGPAperture(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845786"></a>

## NvAPI_GPU_GetCurrentAGPRate

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2565 · prototype

```
NvAPI_GPU_GetCurrentAGPRate(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845787"></a>

## NvAPI_GPU_GetCurrentPCIEDownstreamWidth

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2589 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetCurrentPCIEDownstreamWidth(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pWidth)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetCurrentPCIEDownstreamWidth

!  This function returns the number of PCIE lanes being used for the PCIE interface
!  downstream from the GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \retval  NVAPI_INVALID_ARGUMENT              pWidth is NULL.
! \retval  NVAPI_OK                            Call successful.
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle.
! \ingroup gpu
```

<a id="sym-1845788"></a>

## NvAPI_GPU_GetPhysicalFrameBufferSize

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2615 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetPhysicalFrameBufferSize(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pSize)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetPhysicalFrameBufferSize

!   This function returns the physical size of framebuffer in KB.  This does NOT include any
!   system RAM that may be dedicated for use by the GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \retval  NVAPI_INVALID_ARGUMENT              pSize is NULL
! \retval  NVAPI_OK                            Call successful
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle
! \ingroup gpu
```

<a id="sym-1845789"></a>

## NvAPI_GPU_GetVirtualFrameBufferSize

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2639 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetVirtualFrameBufferSize(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pSize)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetVirtualFrameBufferSize

!  This function returns the virtual size of framebuffer in KB.  This includes the physical RAM plus any
!  system RAM that has been dedicated for use by the GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 90
!
! \retval  NVAPI_INVALID_ARGUMENT              pSize is NULL.
! \retval  NVAPI_OK                            Call successful.
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND       No NVIDIA GPU driving a display was found.
! \retval  NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  hPhysicalGpu was not a physical GPU handle.
! \ingroup gpu
```

<a id="sym-1845790"></a>

## NvAPI_GPU_GetQuadroStatus

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2662 · prototype

```
NvAPI_GPU_GetQuadroStatus(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845791"></a>

## NvAPI_GPU_GetBoardInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2706 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetBoardInfo(NvPhysicalGpuHandle hPhysicalGpu,NV_BOARD_INFO * pBoardInfo)
```

Комментарий исходника

```
! SUPPORTED OS:  Windows 10 and higher
!


FUNCTION NAME: NvAPI_GPU_GetBoardInfo

!   DESCRIPTION: This API Retrieves the Board information (a unique GPU Board Serial Number) stored in the InfoROM.
!
! \param [in]      hPhysicalGpu       Physical GPU Handle.
! \param [in,out]  NV_BOARD_INFO      Board Information.
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \retval ::NVAPI_OK                     completed request
! \retval ::NVAPI_ERROR                  miscellaneous error occurred
! \retval ::NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  handle passed is not a physical GPU handle
! \retval ::NVAPI_API_NOT_INTIALIZED            NVAPI not initialized
! \retval ::NVAPI_INVALID_POINTER               pBoardInfo is NULL
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION   the version of the INFO struct is not supported
!
! \ingroup gpu
```

<a id="sym-1845792"></a>

## NvAPI_GPU_GetRamBusWidth

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2729 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetRamBusWidth(NvPhysicalGpuHandle hPhysicalGpu,NvU32 * pBusWidth)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetRamBusWidth

!  This function returns the width of the GPU's RAM memory bus.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 100
!
!  \return NVAPI_ERROR or NVAPI_OK
!  \ingroup gpu
```

<a id="sym-1845793"></a>

## NvAPI_GPU_GetArchInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 2943 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetArchInfo(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_ARCH_INFO * pGpuArchInfo)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845794"></a>

## NvAPI_I2CRead

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3080 · prototype

```
NVAPI_INTERFACE NvAPI_I2CRead(NvPhysicalGpuHandle hPhysicalGpu,NV_I2C_INFO * pI2cInfo)
```

Комментарий исходника

```


FUNCTION NAME:  NvAPI_I2CRead

!  This function reads the data buffer from the I2C port.
!                 The I2C request must be for a DDC port: pI2cInfo->bIsDDCPort = 1.
!
!                 A data buffer size larger than 16 bytes may be rejected if a register address is specified.  In such a case,
!                 NVAPI_ARGUMENT_EXCEED_MAX_SIZE would be returned.
!
!                 If a register address is specified (i.e. regAddrSize is positive), then the transaction will be performed in
!                 the combined format described in the I2C specification.  The register address will be written, followed by
!                 reading into the data buffer.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 85
!
! \param [in]   hPhysicalGPU     GPU selection.
! \param [out]  NV_I2C_INFO     *pI2cInfo The I2C data input structure
!
! \retval   NVAPI_OK                            Completed request
! \retval   NVAPI_ERROR                         Miscellaneous error occurred.
! \retval   NVAPI_HANDLE_INVALIDATED            Handle passed has been invalidated (see user guide).
! \retval   NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  Handle passed is not a physical GPU handle.
! \retval   NVAPI_INCOMPATIBLE_STRUCT_VERSION   Structure version is not supported.
! \retval   NVAPI_INVALID_ARGUMENT - argument does not meet specified requirements
! \retval   NVAPI_ARGUMENT_EXCEED_MAX_SIZE - an argument exceeds the maximum
!
! \ingroup i2capi
```

<a id="sym-1845795"></a>

## NvAPI_I2CWrite

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3114 · prototype

```
NVAPI_INTERFACE NvAPI_I2CWrite(NvPhysicalGpuHandle hPhysicalGpu,NV_I2C_INFO * pI2cInfo)
```

Комментарий исходника

```


FUNCTION NAME:  NvAPI_I2CWrite

!  This function writes the data buffer to the I2C port.
!
!                 The I2C request must be for a DDC port: pI2cInfo->bIsDDCPort = 1.
!
!                 A data buffer size larger than 16 bytes may be rejected if a register address is specified.  In such a case,
!                 NVAPI_ARGUMENT_EXCEED_MAX_SIZE would be returned.
!
!                 If a register address is specified (i.e. regAddrSize is positive), then the register address will be written
!                 and the data buffer will immediately follow without a restart.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 85
!
! \param [in]   hPhysicalGPU     GPU selection.
! \param [in]   pI2cInfo         The I2C data input structure
!
! \retval   NVAPI_OK                            Completed request
! \retval   NVAPI_ERROR                         Miscellaneous error occurred.
! \retval   NVAPI_HANDLE_INVALIDATED            Handle passed has been invalidated (see user guide).
! \retval   NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE  Handle passed is not a physical GPU handle.
! \retval   NVAPI_INCOMPATIBLE_STRUCT_VERSION    Structure version is not supported.
! \retval   NVAPI_INVALID_ARGUMENT              Argument does not meet specified requirements
! \retval   NVAPI_ARGUMENT_EXCEED_MAX_SIZE      Argument exceeds the maximum
!
! \ingroup i2capi
```

<a id="sym-1845796"></a>

## NvAPI_GPU_WorkstationFeatureSetup

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3158 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_WorkstationFeatureSetup(__in NvPhysicalGpuHandle hPhysicalGpu,__in NvU32 featureEnableMask,__in NvU32 featureDisableMask)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845797"></a>

## NvAPI_GPU_WorkstationFeatureQuery

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3183 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_WorkstationFeatureQuery(__in NvPhysicalGpuHandle hPhysicalGpu,__out_opt NvU32 * pConfiguredFeatureMask,__out_opt NvU32 * pConsistentFeatureMask)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845798"></a>

## NvAPI_GPU_GetHDCPSupportStatus

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3263 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetHDCPSupportStatus(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_GET_HDCP_SUPPORT_STATUS * pGetHDCPSupportStatus)
```

Комментарий исходника

```
!  \ingroup gpu
```

<a id="sym-1845799"></a>

## NvAPI_GPU_CudaEnumComputeCapableGpus

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3347 · prototype

```
NvAPI_GPU_CudaEnumComputeCapableGpus(__inout NV_COMPUTE_GPU_TOPOLOGY * pComputeTopo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845800"></a>

## NvAPI_GPU_GetTachReading

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3381 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetTachReading(NvPhysicalGpuHandle hPhysicalGPU,NvU32 * pValue)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetTachReading

!   DESCRIPTION: This API retrieves the fan speed tachometer reading for the specified physical GPU.
!
!   HOW TO USE:
!                 - NvU32 Value = 0;
!                 - ret = NvAPI_GPU_GetTachReading(hPhysicalGpu, &Value);
!                 - On call success:
!                 - Value contains the tachometer reading
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \param [in]    hPhysicalGpu   GPU selection.
! \param [out]   pValue         Pointer to a variable to get the tachometer reading
!
! \retval ::NVAPI_OK - completed request
! \retval ::NVAPI_ERROR - miscellaneous error occurred
! \retval ::NVAPI_NOT_SUPPORTED - functionality not supported
! \retval ::NVAPI_API_NOT_INTIALIZED - nvapi not initialized
! \retval ::NVAPI_INVALID_ARGUMENT - invalid argument passed
! \retval ::NVAPI_HANDLE_INVALIDATED - handle passed has been invalidated (see user guide)
! \retval ::NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE - handle passed is not a physical GPU handle
!
! \ingroup gpucooler
```

<a id="sym-1845801"></a>

## NvAPI_GPU_GetECCStatusInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3440 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetECCStatusInfo(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_ECC_STATUS_INFO * pECCStatusInfo)
```

Комментарий исходника

```
! \ingroup gpuecc
```

<a id="sym-1845802"></a>

## NvAPI_GPU_GetECCErrorInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3498 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetECCErrorInfo(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_ECC_ERROR_INFO * pECCErrorInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845803"></a>

## NvAPI_GPU_ResetECCErrorInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3531 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ResetECCErrorInfo(NvPhysicalGpuHandle hPhysicalGpu,NvU8 bResetCurrent,NvU8 bResetAggregate)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_GPU_ResetECCErrorInfo

! DESCRIPTION:     This function resets ECC memory error counters.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \requires Administrator privileges since release 430.39
!
! \param [in]     hPhysicalGpu     A handle identifying the physical GPU for
!                                  which ECC error information is to be
!                                  cleared.
! \param [in]     bResetCurrent    Reset the current ECC error counters.
! \param [in]     bResetAggregate  Reset the aggregate ECC error counters.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!          specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_INVALID_USER_PRIVILEGE       - The application will require Administrator privileges to access this API.
!                                                The application can be elevated to a higher permission level by selecting "Run as Administrator".
!
! \ingroup gpuecc
```

<a id="sym-1845804"></a>

## NvAPI_GPU_GetECCConfigurationInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3580 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetECCConfigurationInfo(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_ECC_CONFIGURATION_INFO * pECCConfigurationInfo)
```

Комментарий исходника

```
! \ingroup gpuecc
```

<a id="sym-1845805"></a>

## NvAPI_GPU_SetECCConfiguration

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3614 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_SetECCConfiguration(NvPhysicalGpuHandle hPhysicalGpu,NvU8 bEnable,NvU8 bEnableImmediately)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_GPU_SetECCConfiguration

! DESCRIPTION:     This function updates the ECC memory configuration setting.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \requires Administrator privileges since release 430.39
!
! \param [in]      hPhysicalGpu    A handle identifying the physical GPU for
!                                  which to update the ECC configuration
!                                  setting.
! \param [in]      bEnable         The new ECC configuration setting.
! \param [in]      bEnableImmediately   Request that the new setting take effect immediately.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!          specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_INVALID_CONFIGURATION        - Possibly SLI is enabled. Disable SLI and retry.
! \retval ::NVAPI_INVALID_USER_PRIVILEGE       - The application will require Administrator privileges to access this API.
!                                                The application can be elevated to a higher permission level by selecting "Run as Administrator".
!
! \ingroup gpuecc
```

<a id="sym-1845806"></a>

## NvAPI_GPU_QueryWorkstationFeatureSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3739 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_QueryWorkstationFeatureSupport(NvPhysicalGpuHandle physicalGpu,NV_GPU_WORKSTATION_FEATURE_TYPE gpuWorkstationFeature)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_GPU_QueryWorkstationFeatureSupport

! \fn NvAPI_GPU_QueryWorkstationFeatureSupport(NvPhysicalGpuHandle physicalGpu, NV_GPU_WORKSTATION_FEATURE_TYPE gpuWorkstationFeature)
! \code
! DESCRIPTION:     Indicates whether a queried workstation feature is supported by the requested GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 440
!
! DESCRIPTION:     This API, when called with a valid physical gpu handle as Input, lets caller know whether the given workstation feature is supported by this GPU.
!
! PARAMETERS:      physicalGpu(IN)            : The handle of the GPU for the which caller wants to get the support information.
!                  gpuWorkstationFeature(IN ) : The feature for the GPU in question. One of the values from enum NV_GPU_WORKSTATION_FEATURE_TYPE.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status listed below
!
! \retval ::NVAPI_OK the queried workstation feature is supported on the given GPU.
! \retval ::NVAPI_NO_IMPLEMENTATION the current driver doesn't support this interface.
! \retval ::NVAPI_INVALID_HANDLE the incoming physicalGpu handle is invalid.
! \retval ::NVAPI_NOT_SUPPORTED the requested gpuWorkstationFeature is not supported in the selected GPU.
! \retval ::NVAPI_SETTING_NOT_FOUND the requested gpuWorkstationFeature is unknown to the current driver version.
!
! \endcode
! \ingroup gpu
```

<a id="sym-1845807"></a>

## NvAPI_GPU_SetScanoutIntensity

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3792 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_SetScanoutIntensity(NvU32 displayId,NV_SCANOUT_INTENSITY_DATA * scanoutIntensityData,int * pbSticky)
```

Комментарий исходника

```

FUNCTION NAME: NvAPI_GPU_SetScanoutIntensity

!   DESCRIPTION: This API enables and sets up per-pixel intensity feature on the specified display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   displayId              combined physical display and GPU identifier of the display to apply the intensity control.
! \param [in]   scanoutIntensityData   the intensity texture info.
! \param [out]  pbSticky(OUT)           indicates whether the settings will be kept over a reboot.
!
! \retval ::NVAPI_INVALID_ARGUMENT Invalid input parameters.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI not initialized.
! \retval ::NVAPI_NOT_SUPPORTED Interface not supported by the driver used, or only supported on selected GPUs
! \retval ::NVAPI_INVALID_ARGUMENT Invalid input data.
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION NV_SCANOUT_INTENSITY_DATA structure version mismatch.
! \retval ::NVAPI_OK Feature enabled.
! \retval ::NVAPI_ERROR Miscellaneous error occurred.
!
! \ingroup gpu
```

<a id="sym-1845808"></a>

## NvAPI_GPU_GetScanoutIntensityState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3827 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetScanoutIntensityState(__in NvU32 displayId,__inout NV_SCANOUT_INTENSITY_STATE_DATA * scanoutIntensityStateData)
```

Комментарий исходника

```

FUNCTION NAME: NvAPI_GPU_GetScanoutIntensityState

!   DESCRIPTION: This API queries current state of the intensity feature on the specified display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     displayId                       combined physical display and GPU identifier of the display to query the configuration.
! \param [in,out] scanoutIntensityStateData       intensity state data.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!          specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_INVALID_ARGUMENT Invalid input parameters.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI not initialized.
! \retval ::NVAPI_NOT_SUPPORTED Interface not supported by the driver used, or only supported on selected GPUs.
! \retval ::NVAPI_OK Feature enabled.
! \retval ::NVAPI_ERROR Miscellaneous error occurred.
!
! \ingroup gpu
```

<a id="sym-1845809"></a>

## NvAPI_GPU_SetScanoutWarping

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3874 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_SetScanoutWarping(NvU32 displayId,NV_SCANOUT_WARPING_DATA * scanoutWarpingData,int * piMaxNumVertices,int * pbSticky)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845810"></a>

## NvAPI_GPU_GetScanoutWarpingState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3909 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetScanoutWarpingState(__in NvU32 displayId,__inout NV_SCANOUT_WARPING_STATE_DATA * scanoutWarpingStateData)
```

Комментарий исходника

```

FUNCTION NAME: NvAPI_GPU_GetScanoutWarpingState

!   DESCRIPTION: This API queries current state of the warping feature on the specified display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     displayId                      combined physical display and GPU identifier of the display to query the configuration.
! \param [in,out] scanoutWarpingStateData        warping state data.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!          specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_INVALID_ARGUMENT Invalid input parameters.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI not initialized.
! \retval ::NVAPI_NOT_SUPPORTED Interface not supported by the driver used, or only supported on selected GPUs.
! \retval ::NVAPI_OK Feature enabled.
! \retval ::NVAPI_ERROR Miscellaneous error occurred.
!
! \ingroup gpu
```

<a id="sym-1845811"></a>

## NvAPI_GPU_SetScanoutCompositionParameter

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3965 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_SetScanoutCompositionParameter(NvU32 displayId,NV_GPU_SCANOUT_COMPOSITION_PARAMETER parameter,NV_GPU_SCANOUT_COMPOSITION_PARAMETER_VALUE parameterValue,float * pContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845812"></a>

## NvAPI_GPU_GetScanoutCompositionParameter

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 3993 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetScanoutCompositionParameter(__in NvU32 displayId,__in NV_GPU_SCANOUT_COMPOSITION_PARAMETER parameter,__out NV_GPU_SCANOUT_COMPOSITION_PARAMETER_VALUE * parameterData,__out float * pContainer)
```

Комментарий исходника

```

FUNCTION NAME: NvAPI_GPU_GetScanoutCompositionParameter

!   DESCRIPTION: This API queries current state of one of the various scanout composition parameters on the specified display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     displayId           combined physical display and GPU identifier of the display to query the configuration.
! \param [in]     parameter           scanout composition parameter to by queried.
! \param [out] parameterData          scanout composition parameter data.
! \param [out]   pContainer           Additional container for returning data associated with the specified parameter
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!          specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_INVALID_ARGUMENT Invalid input parameters.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI not initialized.
! \retval ::NVAPI_NOT_SUPPORTED Interface not supported by the driver used, or only supported on selected GPUs.
! \retval ::NVAPI_OK Feature enabled.
! \retval ::NVAPI_ERROR Miscellaneous error occurred.
!
! \ingroup gpu
```

<a id="sym-1845813"></a>

## NvAPI_GPU_GetScanoutConfiguration

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4017 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetScanoutConfiguration(NvU32 displayId,NvSBox * desktopRect,NvSBox * scanoutRect)
```

Комментарий исходника

```

FUNCTION NAME: NvAPI_GPU_GetScanoutConfiguration

!   DESCRIPTION: This API queries the desktop and scanout portion of the specified display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     displayId          combined physical display and GPU identifier of the display to query the configuration.
! \param [in,out] desktopRect        desktop area of the display in desktop coordinates.
! \param [in,out] scanoutRect        scanout area of the display relative to desktopRect.
!
! \retval ::NVAPI_INVALID_ARGUMENT Invalid input parameters.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI not initialized.
! \retval ::NVAPI_NOT_SUPPORTED Interface not supported by the driver used, or only supported on selected GPUs.
! \retval ::NVAPI_OK Feature enabled.
! \retval ::NVAPI_ERROR Miscellaneous error occurred.
!
! \ingroup gpu
```

<a id="sym-1845814"></a>

## NvAPI_GPU_GetScanoutConfigurationEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4054 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetScanoutConfigurationEx(__in NvU32 displayId,__inout NV_SCANOUT_INFORMATION * pScanoutInformation)
```

Комментарий исходника

```

FUNCTION NAME: NvAPI_GPU_GetScanoutConfigurationEx

!   DESCRIPTION: This API queries the desktop and scanout portion of the specified display.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 331
!
! \param [in]     displayId            combined physical display and GPU identifier of the display to query the configuration.
! \param [in,out] pScanoutInformation  desktop area to displayId mapping information.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup gpu
```

<a id="sym-1845815"></a>

## NvAPI_GPU_GetAdapterIdFromPhysicalGpu

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4080 · prototype

```
NvAPI_GPU_GetAdapterIdFromPhysicalGpu(NvPhysicalGpuHandle hPhysicalGpu,void * pOSAdapterId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845816"></a>

## NvAPI_GPU_GetVirtualizationInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4135 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetVirtualizationInfo(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_VIRTUALIZATION_INFO * pVirtualizationInfo)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_GetVirtualizationInfo
!
!   DESCRIPTION: This API returns virtualization information of the GPU
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 367
!
! \param [in,out] pVirtualizationInfo         Pointer to NV_GPU_VIRTUALIZATION_INFO structure.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!          specific meaning for this API, they are listed below.
!
! \ingroup gpu
```

<a id="sym-1845817"></a>

## NvAPI_GPU_GetLogicalGpuInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4178 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetLogicalGpuInfo(__in NvLogicalGpuHandle hLogicalGpu,__inout NV_LOGICAL_GPU_DATA * pLogicalGpuData)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetLogicalGpuInfo

!  This function is used to query Logical GPU information.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 421
!
! \param [in]    hLogicalGpu            logical GPU Handle.
! \param [in,out] pLogicalGpuData        Pointer to NV_LOGICAL_GPU_DATA structure.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!          specific meaning for this API, they are listed below.
!
! \ingroup gpu
```

<a id="sym-1845818"></a>

## NvAPI_GPU_GetLicensableFeatures

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4353 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetLicensableFeatures(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_LICENSABLE_FEATURES * pLicensableFeatures)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_GPU_GetLicensableFeatures

!   DESCRIPTION:   This function call identifies whether licenses are supported on this system and if
!                  they are supported, returns the details of the features that can be licensed.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \param [in]  hPhysicalGpu                   GPU selection
! \param [in,out] pLicensableFeatures         Licensable features information.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup gridlicense
```

<a id="sym-1845819"></a>

## NvAPI_GPU_GetEncoderStatistics

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4394 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetEncoderStatistics(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_ENCODER_STATISTICS * pEncoderStatistics)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_GetEncoderStatistics
!
!   DESCRIPTION: This API can be used to get encoder statistics for the specified Nvidia GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 384
!
! \param [in]     hPhysicalGpu        - Handle of the Nvidia GPU.
! \param [in,out] pEncoderStatistics  - Pointer to the structure containing encoder statistics data.
!
! RETURN STATUS: This API can return any of the error codes enumerated in #NvAPI_Status.
!                If there are return error codes with specific meaning for this API, they are listed below.
!                (None)
!
! \ingroup gpu
```

<a id="sym-1845820"></a>

## NvAPI_GPU_GetEncoderSessionsInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4459 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetEncoderSessionsInfo(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_ENCODER_SESSIONS_INFO * pEncoderSessionsInfo)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_GetEncoderSessionsInfo
!
!   DESCRIPTION: This API can be used to retrieve information about active encoder sessions on the specified GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 384
!
! \param [in]     hPhysicalGpu          - Handle of the Nvidia GPU.
! \param [in,out] pEncoderSessionsInfo  - Pointer to the structure containing information related to encoder sessions.
!
! RETURN STATUS: This API can return any of the error codes enumerated in #NvAPI_Status.
!                If there are return error codes with specific meaning for this API, they are listed below.
!                (None)
!
! \ingroup gpu
```

<a id="sym-1845821"></a>

## NvAPI_GPU_GetGPUInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4507 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetGPUInfo(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_INFO * pGpuInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetGPUInfo

! DESCRIPTION: This API will return NVIDIA GPU related information.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 400
!
! \param [in,out] pGpuInfo - This structure will be filled with required information.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \ingroup gpu
```

<a id="sym-1845822"></a>

## NvAPI_GPU_GetVRReadyData

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4545 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetVRReadyData(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_VR_READY * pGpuVrReadyData)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetVRReadyData

! DESCRIPTION: This API will return NVIDIA GPU VR Ready state.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 465
!
! \param [in,out] pGpuVrReadyData - This structure will be filled with required information.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \ingroup gpu
```

<a id="sym-1845823"></a>

## NvAPI_GPU_GetGspFeatures

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4604 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetGspFeatures(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_GSP_INFO * pGspInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetGspFeatures

! DESCRIPTION: If the device has GSP running, this function populates firmwareVersion field
!              with GSP firmware version and returns NVAPI_OK
!              Otherwise returns NVAPI_NOT_SUPPORTED
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 550
!
!  \param [in]   hPhysicalGpu GPU selection
!  \param [out]  pGspInfo GSP firmware version
!
!  \retval       NVAPI_INVALID_ARGUMENT               pMemoryInfo is NULL
!  \retval       NVAPI_OK                             call successful
!  \retval       NVAPI_API_NOT_INTIALIZED             nvapi not initialized
!  \retval       NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE   hPhysicalGpu was not a physical GPU handle
!  \retval       NVAPI_INCOMPATIBLE_STRUCT_VERSION    NV_GPU_GSP_INFO structure version mismatch
!  \retval       NVAPI_NOT_SUPPORTED                  GSP is not running/supported on this device
!  \ingroup  gpu
```

<a id="sym-1845824"></a>

## NvAPI_GPU_GetUUID

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4640 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetUUID(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_UUID * pGpuUuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845825"></a>

## NvAPI_GPU_NVLINK_GetCaps

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4732 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_NVLINK_GetCaps(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NVLINK_GET_CAPS * capsParams)
```

Комментарий исходника

```
! @}


FUNCTION NAME:    NvAPI_GPU_NVLINK_GetCaps

! DESCRIPTION:     This function returns the NVLink capabilities supported by the GPU.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 361
!
! \param [in]         hPhysicalGpu                                        GPU selection
!
! \param [in,out]      NVLINK_GET_CAPS                                     This structure contains the output parameters.
!                                                                         Also need to specify the version.
!
! \retval ::NVAPI_INVALID_USER_PRIVILEGE       - The caller does not have administrative privileges
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \ingroup   nvlink
```

<a id="sym-1845826"></a>

## NvAPI_GPU_NVLINK_GetCapsEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4772 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_NVLINK_GetCapsEx(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NVLINK_GET_CAPS_EX * pCapsEx)
```

Комментарий исходника

```
! @}


FUNCTION NAME:    NvAPI_GPU_NVLINK_GetCapsEx

! DESCRIPTION:     This function returns the NVLink capabilities supported by the GPU.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 590
!
! \param [in]         hPhysicalGpu                                       GPU selection.
! \param [in,out]     NVLINK_GET_CAPS_EX                                 This structure contains the output parameters.
!                                                                         Also need to specify the version.
!//!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_USER_PRIVILEGE       - The caller does not have administrative privileges
!
! \ingroup   nvlink
```

<a id="sym-1845827"></a>

## NvAPI_GPU_NVLINK_GetStatus

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 4978 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_NVLINK_GetStatus(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NVLINK_GET_STATUS * statusParams)
```

Комментарий исходника

```
! @}


FUNCTION NAME:    NvAPI_GPU_NVLINK_GetStatus

! DESCRIPTION:     This function returns the NVLink status.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 361
!
! \param [in]         hPhysicalGpu                                        GPU selection
!
! \param [in,out]      NVLINK_GET_STATUS                                   This structure contains the input and output parameters.
!                                                                         linkMask is the input param while others are output parameters.
!                                                                         Also need to specify the version.
!
! \retval ::NVAPI_INVALID_USER_PRIVILEGE       - The caller does not have administrative privileges
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \ingroup   nvlink
```

<a id="sym-1845828"></a>

## NvAPI_GPU_NVLINK_GetStatusEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5013 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_NVLINK_GetStatusEx(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NVLINK_GET_STATUS_EX * pStatusEx)
```

Комментарий исходника

```


FUNCTION NAME:    NvAPI_GPU_NVLINK_GetStatusEx

! DESCRIPTION:     This function returns the NVLink status details like capabilities, link version, device information and l1 thresholds etc.
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \since Release: 590
! \param [in]         hPhysicalGpu                            GPU selection
! \param [in,out]     pStatusEx                               This structure contains the output parameters.
!                                                             The caller must specify the version.
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_USER_PRIVILEGE       - The caller does not have administrative privileges
!
! \ingroup   nvlink
```

<a id="sym-1845829"></a>

## NvAPI_GPU_GetPerfDecreaseInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5046 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetPerfDecreaseInfo(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NvU32 * pPerfDecrInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetPerfDecreaseInfo

! DESCRIPTION:   This function retrieves - in NvU32 variable - reasons for the current performance decrease.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \param [in]      hPhysicalGPU    (IN)    - GPU for which performance decrease is to be evaluated.
! \param [out]  pPerfDecrInfo    (OUT)    - Pointer to a NvU32 variable containing performance decrease info
!
! \return      This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup gpuPerf
```

<a id="sym-1845830"></a>

## NvAPI_GPU_GetPstatesInfoEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5201 · prototype

```
NvAPI_GPU_GetPstatesInfoEx(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_PERF_PSTATES_INFO * pPerfPstatesInfo,NvU32 inputFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845831"></a>

## NvAPI_GPU_GetPstates20

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5239 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetPstates20(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_PERF_PSTATES20_INFO * pPstatesInfo)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_GPU_GetPstates20

! DESCRIPTION:    This API retrieves all performance states (P-States) 2.0 information.
!
!                 P-States are GPU active/executing performance capability states.
!                 They range from P0 to P15, with P0 being the highest performance state,
!                 and P15 being the lowest performance state. Each P-State, if available,
!                 maps to a performance level. Not all P-States are available on a given system.
!                 The definition of each P-States are currently as follow:
!                 - P0/P1 - Maximum 3D performance
!                 - P2/P3 - Balanced 3D performance-power
!                 - P8 - Basic HD video playback
!                 - P10 - DVD playback
!                 - P12 - Minimum idle power consumption
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 295
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   hPhysicalGPU  GPU selection
! \param [out]  pPstatesInfo  P-States information retrieved, as documented in declaration above
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
!
! \ingroup gpupstate
```

<a id="sym-1845832"></a>

## NvAPI_GPU_GetCurrentPstate

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5267 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetCurrentPstate(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_PERF_PSTATE_ID * pCurrentPstate)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_GPU_GetCurrentPstate

! DESCRIPTION:     This function retrieves the current performance state (P-State).
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 165
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \param [in]      hPhysicalGPU     GPU selection
! \param [out]     pCurrentPstate   The ID of the current P-State of the GPU - see \ref NV_GPU_PERF_PSTATES.
!
! \retval    NVAPI_OK                             Completed request
! \retval    NVAPI_ERROR                          Miscellaneous error occurred.
! \retval    NVAPI_HANDLE_INVALIDATED             Handle passed has been invalidated (see user guide).
! \retval    NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE   Handle passed is not a physical GPU handle.
! \retval    NVAPI_NOT_SUPPORTED                  P-States is not supported on this setup.
!
! \ingroup   gpupstate
```

<a id="sym-1845833"></a>

## NvAPI_GPU_GetDynamicPstatesInfoEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5322 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetDynamicPstatesInfoEx(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_DYNAMIC_PSTATES_INFO_EX * pDynamicPstatesInfoEx)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetDynamicPstatesInfoEx

! DESCRIPTION:   This API retrieves the NV_GPU_DYNAMIC_PSTATES_INFO_EX structure for the specified physical GPU.
!                Each domain's info is indexed in the array.  For example:
!                - pDynamicPstatesInfo->utilization[NVAPI_GPU_UTILIZATION_DOMAIN_GPU] holds the info for the GPU domain. \p
!                There are currently 4 domains for which GPU utilization and dynamic P-State thresholds can be retrieved:
!                   graphic engine (GPU), frame buffer (FB), video engine (VID), and bus interface (BUS).
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
! \since Release: 185
!
! \retval ::NVAPI_OK
! \retval ::NVAPI_ERROR
! \retval ::NVAPI_INVALID_ARGUMENT  pDynamicPstatesInfo is NULL
! \retval ::NVAPI_HANDLE_INVALIDATED
! \retval ::NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION The version of the INFO struct is not supported
!
! \ingroup gpupstate
```

<a id="sym-1845834"></a>

## NvAPI_GPU_GetThermalSettings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5447 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetThermalSettings(NvPhysicalGpuHandle hPhysicalGpu,NvU32 sensorIndex,NV_GPU_THERMAL_SETTINGS * pThermalSettings)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_GPU_GetThermalSettings

!  This function retrieves the thermal information of all thermal sensors or specific thermal sensor associated with the selected GPU.
!  Thermal sensors are indexed 0 to NVAPI_MAX_THERMAL_SENSORS_PER_GPU-1.
!
!  - To retrieve specific thermal sensor info, set the sensorIndex to the required thermal sensor index.
!  - To retrieve info for all sensors, set sensorIndex to NVAPI_THERMAL_TARGET_ALL.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 85
!
! \param [in]   hPhysicalGPU      GPU selection.
! \param [in]   sensorIndex       Explicit thermal sensor index selection.
! \param [out]  pThermalSettings  Array of thermal settings.
!
! \retval   NVAPI_OK                           Completed request
! \retval   NVAPI_ERROR                        Miscellaneous error occurred.
! \retval   NVAPI_INVALID_ARGUMENT             pThermalInfo is NULL.
! \retval   NVAPI_HANDLE_INVALIDATED           Handle passed has been invalidated (see user guide).
! \retval   NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE Handle passed is not a physical GPU handle.
! \retval   NVAPI_INCOMPATIBLE_STRUCT_VERSION  The version of the INFO struct is not supported.
! \ingroup gputhermal
```

<a id="sym-1845835"></a>

## NvAPI_GPU_GetAllClockFrequencies

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5535 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetAllClockFrequencies(__in NvPhysicalGpuHandle hPhysicalGPU,__inout NV_GPU_CLOCK_FREQUENCIES * pClkFreqs)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetAllClockFrequencies

!   This function retrieves the NV_GPU_CLOCK_FREQUENCIES structure for the specified physical GPU.
!
!   For each clock domain:
!      - bIsPresent is set for each domain that is present on the GPU
!      - frequency is the domain's clock freq in kHz
!
!   Each domain's info is indexed in the array.  For example:
!   clkFreqs.domain[NVAPI_GPU_PUBLIC_CLOCK_MEMORY] holds the info for the MEMORY domain.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 295
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
! \retval  NVAPI_INVALID_ARGUMENT     pClkFreqs is NULL.
! \ingroup gpuclock
```

<a id="sym-1845836"></a>

## NvAPI_GPU_GetOverclockStatus

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5602 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetOverclockStatus(__in NvPhysicalGpuHandle hPhysicalGpu,__inout PNV_GPU_OVERCLOCK_STATUS pOverclockStatus)
```

Комментарий исходника

```


FUNCTION NAME:    NvAPI_GPU_GetOverclockStatus()

! DESCRIPTION: This API retrieves information about whether the GPU has any
!              overclocking.
!
!              This API is intended for game developers who want to detect if the GPU
!              is running a non-default clocking configuration, which may affect
!              overall workload stability.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 595
!
! \param [in]      hPhysicalGpu      Physical GPU handle
! \param [inout]   pOverclockStatus  Pointer to NV_GPU_OVERCLOCK_STATUS structure
!                                    that receives the overclock detection status.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \ingroup   gpuclock
```

<a id="sym-1845837"></a>

## NvAPI_GPU_QueryIlluminationSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5671 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_QueryIlluminationSupport(__inout NV_GPU_QUERY_ILLUMINATION_SUPPORT_PARM * pIlluminationSupportInfo)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845838"></a>

## NvAPI_GPU_GetIllumination

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5740 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetIllumination(NV_GPU_GET_ILLUMINATION_PARM * pIlluminationInfo)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845839"></a>

## NvAPI_GPU_SetIllumination

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 5811 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_SetIllumination(NV_GPU_SET_ILLUMINATION_PARM * pIlluminationInfo)
```

Комментарий исходника

```
! \ingroup gpu
```

<a id="sym-1845840"></a>

## NvAPI_GPU_ClientIllumDevicesGetInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6027 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ClientIllumDevicesGetInfo(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_CLIENT_ILLUM_DEVICE_INFO_PARAMS * pIllumDevicesInfo)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_ClientIllumDevicesGetInfo
!
! DESCRIPTION:   This API returns static information about illumination devices on the
!                given GPU.

! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 400
! \param [in]  hPhysicalGpu       The physical GPU handle
! \param [out] pIllumDevicesInfo  Pointer to structure containing static
!                                 information about illumination devices.
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
```

<a id="sym-1845841"></a>

## NvAPI_GPU_ClientIllumDevicesGetControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6125 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ClientIllumDevicesGetControl(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_CLIENT_ILLUM_DEVICE_CONTROL_PARAMS * pClientIllumDevicesControl)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_ClientIllumDevicesGetControl
!
! DESCRIPTION:   This API gets control parameters about illumination devices on the
!                given GPU.

! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 400
! \param [in]  hPhysicalGpu          The physical GPU handle
! \param [inout] pIllumDevicesControl  Pointer to structure containing control
!                                 information about illum devices.
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
```

<a id="sym-1845842"></a>

## NvAPI_GPU_ClientIllumDevicesSetControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6149 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ClientIllumDevicesSetControl(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_CLIENT_ILLUM_DEVICE_CONTROL_PARAMS * pClientIllumDevicesControl)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_ClientIllumDevicesSetControl
!
! DESCRIPTION:   This API sets control parameters about illumination devices on the
!                given GPU.

! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 400
! \param [in]  hPhysicalGpu          The physical GPU handle
! \param [inout] pClientIllumDevicesControl  Pointer to structure containing control
!                                 information about illum devices.
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
```

<a id="sym-1845843"></a>

## NvAPI_GPU_ClientIllumZonesGetInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6260 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ClientIllumZonesGetInfo(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_CLIENT_ILLUM_ZONE_INFO_PARAMS * pIllumZonesInfo)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_ClientIllumZonesGetInfo
!
! DESCRIPTION:   This API returns static information about illumination zones on the
!                given GPU.

! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 400
! \param [in]  hPhysicalGpu     The physical GPU handle
! \param [out] pIllumZonesInfo  Pointer to structure containing static
!                               information about illumination devices.
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
```

<a id="sym-1845844"></a>

## NvAPI_GPU_ClientIllumZonesGetControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6709 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ClientIllumZonesGetControl(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_CLIENT_ILLUM_ZONE_CONTROL_PARAMS * pIllumZonesControl)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_ClientIllumZonesGetControl
!
! DESCRIPTION:    Accessor for control information about illumination zones on the
!                 given GPU.

! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 400
! \param [in]  hPhysicalGpu        The physical GPU handle
! \param [out] pIllumZonesControl  Pointer to structure containing control
!                                  information about illumination zones.
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
```

<a id="sym-1845845"></a>

## NvAPI_GPU_ClientIllumZonesSetControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6733 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ClientIllumZonesSetControl(__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GPU_CLIENT_ILLUM_ZONE_CONTROL_PARAMS * pIllumZonesControl)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_GPU_ClientIllumZonesSetControl
!
! DESCRIPTION:   Mutator for control information about illumination zones on the
!                given GPU.

! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 400
! \param [in]  hPhysicalGpu        The physical GPU handle
! \param [out] pIllumZonesControl  Pointer to structure containing control
!                                  information about illumination zones.
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
```

<a id="sym-1845846"></a>

## NvAPI_Event_RegisterCallback

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6757 · prototype

```
NVAPI_INTERFACE NvAPI_Event_RegisterCallback(PNV_EVENT_REGISTER_CALLBACK eventCallback,NvEventHandle * phClient)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Event_RegisterCallback

! DESCRIPTION:   This API registers the process for events. This API should be called for each eventcallback.
!                The handle returned to the client will be common across all eventCallbacks.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  eventCallback  Pointer to NV_EVENT_REGISTER_CALLBACK structure to call
!                             on new events
! \param [out] phClient       Handle to client for use with
!                             unregister function
!
! \retval ::NVAPI_OK - completed request
! \retval ::NVAPI_API_NOT_INTIALIZED - NvAPI not initialized
! \retval ::NVAPI_INVALID_ARGUMENT - Invalid argument
! \retval ::NVAPI_ERROR - miscellaneous error occurred
!
! \ingroup gpu
```

<a id="sym-1845847"></a>

## NvAPI_Event_UnregisterCallback

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6781 · prototype

```
NVAPI_INTERFACE NvAPI_Event_UnregisterCallback(NvEventHandle hClient)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Event_UnregisterCallback

! DESCRIPTION:   This API unregister an event handle.
!                This API should be called only once per process(irrespective of the number of callbacks registered).
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]    hClient  Handle associated with this listeners
!                         event queue. Same as returned from
!                         NvAPI_Event_RegisterCallback().
!
! \retval ::NVAPI_OK - completed request
! \retval ::NVAPI_API_NOT_INTIALIZED - NvAPI not initialized
! \retval ::NVAPI_INVALID_ARGUMENT - Invalid argument
! \retval ::NVAPI_ERROR - miscellaneous error occurred
!
! \ingroup gpu
```

<a id="sym-1845848"></a>

## NvAPI_EnumNvidiaDisplayHandle

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6807 · prototype

```
NVAPI_INTERFACE NvAPI_EnumNvidiaDisplayHandle(NvU32 thisEnum,NvDisplayHandle * pNvDispHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_EnumNvidiaDisplayHandle

! This function returns the handle of the NVIDIA display specified by the enum
!                index (thisEnum). The client should keep enumerating until it
!                returns error.
!
!                Note: Display handles can get invalidated on a modeset, so the calling applications need to
!                renum the handles after every modeset.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \param [in]  thisEnum      The index of the NVIDIA display.
! \param [out] pNvDispHandle Pointer to the NVIDIA display handle.
!
! \retval NVAPI_INVALID_ARGUMENT        Either the handle pointer is NULL or enum index too big
! \retval NVAPI_OK                      Return a valid NvDisplayHandle based on the enum index
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND No NVIDIA device found in the system
! \retval NVAPI_END_ENUMERATION         No more display device to enumerate
! \ingroup disphandle
```

<a id="sym-1845849"></a>

## NvAPI_EnumNvidiaUnAttachedDisplayHandle

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6837 · prototype

```
NVAPI_INTERFACE NvAPI_EnumNvidiaUnAttachedDisplayHandle(NvU32 thisEnum,NvUnAttachedDisplayHandle * pNvUnAttachedDispHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_EnumNvidiaUnAttachedDisplayHandle

! This function returns the handle of the NVIDIA unattached display specified by the enum
!                index (thisEnum). The client should keep enumerating until it
!                returns error.
!                Note: Display handles can get invalidated on a modeset, so the calling applications need to
!                renum the handles after every modeset.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \param [in]  thisEnum                  The index of the NVIDIA display.
! \param [out] pNvUnAttachedDispHandle   Pointer to the NVIDIA display handle of the unattached display.
!
! \retval NVAPI_INVALID_ARGUMENT         Either the handle pointer is NULL or enum index too big
! \retval NVAPI_OK                       Return a valid NvDisplayHandle based on the enum index
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA device found in the system
! \retval NVAPI_END_ENUMERATION          No more display device to enumerate.
! \ingroup disphandle
```

<a id="sym-1845850"></a>

## NvAPI_CreateDisplayFromUnAttachedDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6859 · prototype

```
NVAPI_INTERFACE NvAPI_CreateDisplayFromUnAttachedDisplay(NvUnAttachedDisplayHandle hNvUnAttachedDisp,NvDisplayHandle * pNvDisplay)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_CreateDisplayFromUnAttachedDisplay

! This function converts the unattached display handle to an active attached display handle.
!
! At least one GPU must be present in the system and running an NVIDIA display driver.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         hNvUnAttachedDisp is not valid or pNvDisplay is NULL.
! \retval NVAPI_OK                       One or more handles were returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \ingroup dispcontrol
```

<a id="sym-1845851"></a>

## NvAPI_GetAssociatedNvidiaDisplayHandle

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6878 · prototype

```
NVAPI_INTERFACE NvAPI_GetAssociatedNvidiaDisplayHandle(const char * szDisplayName,NvDisplayHandle * pNvDispHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetAssociatedNVidiaDisplayHandle

!  This function returns the handle of the NVIDIA display that is associated
!  with the given display "name" (such as "\\.\DISPLAY1").
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         Either argument is NULL
! \retval NVAPI_OK                      *pNvDispHandle is now valid
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA device maps to that display name
! \ingroup disphandle
```

<a id="sym-1845852"></a>

## NvAPI_DISP_GetAssociatedUnAttachedNvidiaDisplayHandle

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6899 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetAssociatedUnAttachedNvidiaDisplayHandle(const char * szDisplayName,NvUnAttachedDisplayHandle * pNvUnAttachedDispHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DISP_GetAssociatedUnAttachedNvidiaDisplayHandle

!   DESCRIPTION: This function returns the handle of an unattached NVIDIA display that is
!                associated with the given display name (such as "\\DISPLAY1").
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \retval ::NVAPI_INVALID_ARGUMENT          Either argument is NULL.
! \retval ::NVAPI_OK                       *pNvUnAttachedDispHandle is now valid.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND   No NVIDIA device maps to that display name.
!
! \ingroup disphandle
```

<a id="sym-1845853"></a>

## NvAPI_GetAssociatedNvidiaDisplayName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6919 · prototype

```
NVAPI_INTERFACE NvAPI_GetAssociatedNvidiaDisplayName(NvDisplayHandle NvDispHandle,NvAPI_ShortString szDisplayName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetAssociatedNVidiaDisplayName

!  For a given NVIDIA display handle, this function returns a string (such as "\\.\DISPLAY1") to identify the display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT          Either argument is NULL
! \retval NVAPI_OK                       *pNvDispHandle is now valid
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND   No NVIDIA device maps to that display name
! \ingroup dispcontrol
```

<a id="sym-1845854"></a>

## NvAPI_GetUnAttachedAssociatedDisplayName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6937 · prototype

```
NVAPI_INTERFACE NvAPI_GetUnAttachedAssociatedDisplayName(NvUnAttachedDisplayHandle hNvUnAttachedDisp,NvAPI_ShortString szDisplayName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetUnAttachedAssociatedDisplayName

!  This function returns the display name given, for example, "\\DISPLAY1", using the unattached NVIDIA display handle
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 95
!
! \retval NVAPI_INVALID_ARGUMENT          Either argument is NULL
! \retval NVAPI_OK                       *pNvDispHandle is now valid
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND   No NVIDIA device maps to that display name
! \ingroup dispcontrol
```

<a id="sym-1845855"></a>

## NvAPI_EnableHWCursor

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6955 · prototype

```
NVAPI_INTERFACE NvAPI_EnableHWCursor(NvDisplayHandle hNvDisplay)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_EnableHWCursor

!  This function enables hardware cursor support
!
! SUPPORTED OS:  Do not use this function. It is not supported on Windows 10 and higher OS versions.
!
!
!
! \since Release: 80
!
! \return NVAPI_ERROR or NVAPI_OK
! \ingroup dispcontrol
```

<a id="sym-1845856"></a>

## NvAPI_DisableHWCursor

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6971 · prototype

```
NVAPI_INTERFACE NvAPI_DisableHWCursor(NvDisplayHandle hNvDisplay)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DisableHWCursor

! This function disables hardware cursor support
!
! SUPPORTED OS:  Do not use this function. It is not supported on Windows 10 and higher OS versions.
!
!
! \since Release: 80
!
! \return  NVAPI_ERROR or NVAPI_OK
! \ingroup dispcontrol
```

<a id="sym-1845857"></a>

## NvAPI_GetVBlankCounter

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 6987 · prototype

```
NVAPI_INTERFACE NvAPI_GetVBlankCounter(NvDisplayHandle hNvDisplay,NvU32 * pCounter)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetVBlankCounter

!  This function gets the V-blank counter
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 80
!
! \return NVAPI_ERROR or NVAPI_OK
! \ingroup dispcontrol
```

<a id="sym-1845858"></a>

## NvAPI_SetRefreshRateOverride

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 7017 · prototype

```
NVAPI_INTERFACE NvAPI_SetRefreshRateOverride(NvDisplayHandle hNvDisplay,NvU32 outputsMask,float refreshRate,NvU32 bSetDeferred)
```

Комментарий исходника

```

FUNCTION NAME:  NvAPI_SetRefreshRateOverride

!  This function overrides the refresh rate on the given display/outputsMask.
!  The new refresh rate can be applied right away in this API call or deferred to be applied with the
!  next OS modeset. The override is good for only one modeset (regardless whether it's deferred or immediate).
!
!
! SUPPORTED OS:  Do not use this function. It is not supported on Windows 10 and higher OS versions.
!
!
! \since Release: 80
!
!  \param [in] hNvDisplay    The NVIDIA display handle. It can be NVAPI_DEFAULT_HANDLE or a handle
!                           enumerated from NvAPI_EnumNVidiaDisplayHandle().
!  \param [in] outputsMask  A set of bits that identify all target outputs which are associated with the NVIDIA
!                           display handle to apply the refresh rate override. When SLI is enabled, the
!                           outputsMask only applies to the GPU that is driving the display output.
!  \param [in] refreshRate  The override value. "0.0" means cancel the override.
!  \param [in] bSetDeferred
!              - "0": Apply the refresh rate override immediately in this API call.\p
!              - "1": Apply refresh rate at the next OS modeset.
!
!  \retval  NVAPI_INVALID_ARGUMENT hNvDisplay or outputsMask is invalid
!  \retval  NVAPI_OK               The refresh rate override is correct set
!  \retval  NVAPI_ERROR            The operation failed
!  \ingroup dispcontrol
```

<a id="sym-1845859"></a>

## NvAPI_GetAssociatedDisplayOutputId

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 7040 · prototype

```
NVAPI_INTERFACE NvAPI_GetAssociatedDisplayOutputId(NvDisplayHandle hNvDisplay,NvU32 * pOutputId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetAssociatedDisplayOutputId

! This function gets the active outputId associated with the display handle.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 90
!
! \param [in]  hNvDisplay  NVIDIA Display selection. It can be NVAPI_DEFAULT_HANDLE or a handle enumerated from NvAPI_EnumNVidiaDisplayHandle().
! \param [out] outputId    The active display output ID associated with the selected display handle hNvDisplay.
!                          The outputid will have only one bit set. In the case of Clone or Span mode, this will indicate the
!                          display outputId of the primary display that the GPU is driving. See \ref handles.
!
! \retval  NVAPI_OK                      Call successful.
! \retval  NVAPI_NVIDIA_DEVICE_NOT_FOUND No NVIDIA GPU driving a display was found.
! \retval  NVAPI_EXPECTED_DISPLAY_HANDLE hNvDisplay is not a valid display handle.
! \ingroup dispcontrol
```

<a id="sym-1845860"></a>

## NvAPI_GetDisplayPortInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 7120 · prototype

```
NVAPI_INTERFACE NvAPI_GetDisplayPortInfo(__in_opt NvDisplayHandle hNvDisplay,__in NvU32 outputId,__inout NV_DISPLAY_PORT_INFO * pInfo)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_GetDisplayPortInfo

! \fn NvAPI_GetDisplayPortInfo(__in_opt NvDisplayHandle hNvDisplay, __in NvU32 outputId, __inout NV_DISPLAY_PORT_INFO *pInfo)
! DESCRIPTION:     This function returns the current DisplayPort-related information on the specified device (monitor).
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 165
!
! \param [in]     hvDisplay     NVIDIA Display selection. It can be NVAPI_DEFAULT_HANDLE or a handle enumerated from NvAPI_EnumNVidiaDisplayHandle().
!                               This parameter is ignored when the outputId is a NvAPI displayId.
! \param [in]     outputId      This can either be the connection bit mask or the NvAPI displayId. When the legacy connection bit mask is passed,
!                               it should have exactly 1 bit set to indicate a single display. If it's "0" then the default outputId from
!                               NvAPI_GetAssociatedDisplayOutputId() will be used. See \ref handles.
! \param [out]    pInfo         The DisplayPort information
!
! \retval         NVAPI_OK                Completed request
! \retval         NVAPI_ERROR             Miscellaneous error occurred
! \retval         NVAPI_INVALID_ARGUMENT  Invalid input parameter.


! \ingroup        dispcontrol
```

<a id="sym-1845861"></a>

## NvAPI_SetDisplayPort

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 7177 · prototype

```
NVAPI_INTERFACE NvAPI_SetDisplayPort(NvDisplayHandle hNvDisplay,NvU32 outputId,NV_DISPLAY_PORT_CONFIG * pCfg)
```

Комментарий исходника

```
! \ingroup          dispcontrol
```

<a id="sym-1845862"></a>

## NvAPI_GetHDMISupportInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 7258 · prototype

```
NVAPI_INTERFACE NvAPI_GetHDMISupportInfo(__in_opt NvDisplayHandle hNvDisplay,__in NvU32 outputId,__inout NV_HDMI_SUPPORT_INFO * pInfo)
```

Комментарий исходника

```
! \ingroup dispcontrol
```

<a id="sym-1845863"></a>

## NvAPI_Disp_InfoFrameControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 7743 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_InfoFrameControl(__in NvU32 displayId,__inout NV_INFOFRAME_DATA * pInfoframeData)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_InfoFrameControl

! DESCRIPTION:     This API controls the InfoFrame values.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     displayId         Monitor Identifier
! \param [in,out] pInfoframeData    Contains data corresponding to InfoFrame
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
!
! \ingroup dispcontrol
```

<a id="sym-1845864"></a>

## NvAPI_Disp_ColorControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 7927 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_ColorControl(NvU32 displayId,NV_COLOR_DATA * pColorData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845865"></a>

## NvAPI_Disp_GetHdrCapabilities

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8132 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetHdrCapabilities(__in NvU32 displayId,__inout NV_HDR_CAPABILITIES * pHdrCapabilities)
```

Комментарий исходника

```
! \ingroup dispcontrol
! @{

FUNCTION NAME:   NvAPI_Disp_GetHdrCapabilities

! \fn NvAPI_Disp_GetHdrCapabilities(NvU32 displayId, NV_HDR_CAPABILITIES  *pHdrCapabilities)
! DESCRIPTION:    This API gets High Dynamic Range (HDR) capabilities of the display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     displayId           Monitor Identifier
! \param [in,out] pHdrCapabilities    display's HDR capabilities
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845866"></a>

## NvAPI_Disp_HdrColorControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8252 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_HdrColorControl(__in NvU32 displayId,__inout NV_HDR_COLOR_DATA * pHdrColorData)
```

Комментарий исходника

```
! \ingroup dispcontrol
! @{

FUNCTION NAME:   NvAPI_Disp_HdrColorControl

! \fn NvAPI_Disp_HdrColorControl(NvU32 displayId, NV_HDR_COLOR_DATA *pHdrColorData)
! DESCRIPTION:    This API configures High Dynamic Range (HDR) and Extended Dynamic Range (EDR) output.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     displayId         Monitor Identifier
! \param [in,out] pHdrColorData     HDR configuration data
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845867"></a>

## NvAPI_Disp_SetSourceColorSpace

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8279 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_SetSourceColorSpace(__in NvU32 displayId,__in NV_COLORSPACE_TYPE colorSpaceType)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_SetSourceColorSpace

! \fn NvAPI_Disp_SetSourceColorSpace(__in NvU32 displayId, __in NV_SOURCE_COLORSPACE colorSpace)
! DESCRIPTION:    This API sets colorspace of the source identified by the process id of the caller
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [in] displayId               Monitor Identifier
! \param [in] colorSpaceType          Source colorspace type
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845868"></a>

## NvAPI_Disp_GetSourceColorSpace

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8302 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetSourceColorSpace(__in NvU32 displayId,__inout NV_COLORSPACE_TYPE * pColorSpaceType,NvU64 sourcePID)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_GetSourceColorSpace

! \fn NvAPI_Disp_GetSourceColorSpace(__in NvU32 displayId, __inout NV_SOURCE_COLORSPACE* pColorSpace)
! DESCRIPTION:    This API gets colorspace of the source identified by the process id.
!                 Set sourcePID = NV_SOURCE_PID_CURRENT to use the process id of the caller.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [in]  displayId              Monitor Identifier
! \param [out] pColorSpaceType        Source colorspace type
! \param [in]  sourcePID              Source process id (PID)
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845869"></a>

## NvAPI_Disp_SetSourceHdrMetadata

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8349 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_SetSourceHdrMetadata(__in NvU32 displayId,__in NV_HDR_METADATA * pMetadata)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_SetSourceHdrMetadata

! \fn NvAPI_Disp_SetSourceHdrMetadata(__in NvU32 displayId, __in NV_HDR_METADATA* pMetadata)
! DESCRIPTION:    This API sets HDR metadata of the source identified by the process id of the caller
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [in] displayId       Monitor Identifier
! \param [in] pMetadata       HDR metadata
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845870"></a>

## NvAPI_Disp_GetSourceHdrMetadata

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8370 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetSourceHdrMetadata(__in NvU32 displayId,__inout NV_HDR_METADATA * pMetadata,NvU64 sourcePID)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_GetSourceHdrMetadata

! \fn NvAPI_NvAPI_Disp_GetSourceHdrMetadata(__in NvU32 displayId, __inout NV_HDR_METADATA* pMetadata)
! DESCRIPTION:    This API gets HDR metadata of the source identified by the process id of the caller
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [in]  displayId      Monitor Identifier
! \param [out] pMetadata      HDR metadata
! \param [in]  sourcePID      Source process id (PID)
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845871"></a>

## NvAPI_Disp_SetOutputMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8400 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_SetOutputMode(__in NvU32 displayId,__inout NV_DISPLAY_OUTPUT_MODE * pDisplayMode)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_SetOutputMode

! \fn NvAPI_Disp_SetOutputMode(__in NvU32 displayId, __inout NV_DISPLAY_OUTPUT_MODE* pDisplayMode)
! DESCRIPTION:    This API sets display output mode and returns the display output mode used by the OS before the API call.
!                 Only one application at a time can override OS display output mode.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [in]      displayId      Display identifier
! \param [in, out] pDisplayMode   New/original display output mode
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_RESOURCE_IN_USE     the output mode can't be changed as it is already overriden by another application.
```

<a id="sym-1845872"></a>

## NvAPI_Disp_GetOutputMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8420 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetOutputMode(__in NvU32 displayId,__inout NV_DISPLAY_OUTPUT_MODE * pDisplayMode)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_GetOutputMode

! \fn NvAPI_Disp_GetOutputMode(__in NvU32 displayId, __inout NV_DISPLAY_OUTPUT_MODE* pDisplayMode)
! DESCRIPTION:    This API gets display output mode.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [in]  displayId      Display identifier
! \param [out] pDisplayMode   Current display output mode
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845873"></a>

## NvAPI_Disp_SetHdrToneMapping

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8446 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_SetHdrToneMapping(__in NvU32 displayId,__in NV_HDR_TONEMAPPING_METHOD hdrTonemapping)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_SetHdrToneMapping

! \fn NvAPI_Disp_SetHdrToneMapping(__in NvU32 displayId, __in NV_HDR_TONEMAPPING_METHOD hdrTonemapping)
! DESCRIPTION:    This API sets HDR tonemapping method for the display
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [in] displayId       Display identifier
! \param [in] hdrTonemapping  HDR tonemapping method
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845874"></a>

## NvAPI_Disp_GetHdrToneMapping

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8466 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetHdrToneMapping(__in NvU32 displayId,__inout NV_HDR_TONEMAPPING_METHOD * pHdrTonemapping)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_GetHdrToneMapping

! \fn NvAPI_Disp_GetHdrToneMapping(__in NvU32 displayId, __inout NV_HDR_TONEMAPPING_METHOD* pHdrTonemapping)
! DESCRIPTION:    This API gets HDR tonemapping method for the display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [in]  displayId          display identifier
! \param [out] pHdrTonemapping    HDR tonemapping method
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845875"></a>

## NvAPI_Disp_GetColorimetry

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8510 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetColorimetry(__in NvU32 displayId,__inout NV_DISPLAY_COLORIMETRY * pColorimetry)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_Disp_GetColorimetry

! \fn NvAPI_Disp_GetColorimetry(__in NvU32 displayId, __inout NV_DISPLAY_COLORIMETRY* pColorimetry)
! DESCRIPTION:    This API gets colorimetry parameters for the display.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 580
!
! \param [in]  displayId          display identifier
! \param [out] pColorimetry       display colorimetry
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
```

<a id="sym-1845876"></a>

## NvAPI_DISP_GetTiming

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8569 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetTiming(__in NvU32 displayId,__in NV_TIMING_INPUT * timingInput,__out NV_TIMING * pTiming)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_GetTiming

! DESCRIPTION:  This function calculates the timing from the visible width/height/refresh-rate and timing type info.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
!
! \param [in]   displayId     Display ID of the display.
! \param [in]   timingInput   Inputs used for calculating the timing.
! \param [out]  pTiming       Pointer to the NV_TIMING structure.
!
! \return        This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!                specific meaning for this API, they are listed below.
!
! \ingroup dispcontrol
```

<a id="sym-1845877"></a>

## NvAPI_DISP_GetMonitorCapabilities

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8702 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetMonitorCapabilities(__in NvU32 displayId,__inout NV_MONITOR_CAPABILITIES * pMonitorCapabilities)
```

Комментарий исходника

```
! SUPPORTED OS:  Windows 10 and higher
!
! \ingroup dispcontrol
```

<a id="sym-1845878"></a>

## NvAPI_DISP_GetMonitorColorCapabilities

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8758 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetMonitorColorCapabilities(__in NvU32 displayId,__inout_ecount_part_opt (* pColorCapsCount,* pColorCapsCount)NV_MONITOR_COLOR_CAPS * pMonitorColorCapabilities,__inout NvU32 * pColorCapsCount)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_GetMonitorColorCapabilities

! DESCRIPTION:    This API returns all the color formats and bit depth values supported by a given DP monitor.
!
! USAGE:         Sequence of calls which caller should make to get the information.
!                1. First call NvAPI_DISP_GetMonitorColorCapabilities() with pMonitorColorCapabilities as NULL to get the count.
!                2. Allocate memory for color caps(NV_MONITOR_COLOR_CAPS) array.
!                3. Call NvAPI_DISP_GetMonitorColorCapabilities() again with the pointer to the memory allocated to get all the
!                   color capabilities.
!
!                Note :
!                1. pColorCapsCount should never be NULL, else the API will fail with NVAPI_INVALID_ARGUMENT.
!                2. *pColorCapsCount returned from the API will always be the actual count in any/every call.
!                3. Memory size to be allocated should be (*pColorCapsCount * sizeof(NV_MONITOR_COLOR_CAPS)).
!                4. If the memory allocated is less than what is required to return all the timings, this API will return the
!                   amount of information which can fit in user provided buffer and API will return NVAPI_INSUFFICIENT_BUFFER.
!                5. If the caller specifies a greater value for *pColorCapsCount in second call to NvAPI_DISP_GetMonitorColorCapabilities()
!                   than what was returned from first call, the API will return only the actual number of elements in the color
!                   capabilities array and the extra buffer will remain unused.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      displayId                  Monitor Identifier
! \param [in, out] pMonitorColorCapabilities  The monitor color capabilities information
! \param [in, out] pColorCapsCount            - During input, the number of elements allocated for the pMonitorColorCapabilities pointer
!                                             - During output, the actual number of color data elements the monitor supports
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
!
! \retval         NVAPI_INSUFFICIENT_BUFFER   The input buffer size is not sufficient to hold the total contents. In this case
!                                             *pColorCapsCount will hold the required amount of elements.
! \retval         NVAPI_INVALID_DISPLAY_ID    The input monitor is either not connected or is not a DP panel.
!
! \ingroup dispcontrol
!
```

<a id="sym-1845879"></a>

## NvAPI_DISP_EnumCustomDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8807 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_EnumCustomDisplay(__in NvU32 displayId,__in NvU32 index,__inout NV_CUSTOM_DISPLAY * pCustDisp)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_EnumCustomDisplay

! DESCRIPTION:    This API enumerates the custom timing specified by the enum index.
!                 The client should keep enumerating until it returns NVAPI_END_ENUMERATION.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [in]     displayId   Dispaly ID of the display.
! \param [in]     index       Enum index
! \param [inout]  pCustDisp   Pointer to the NV_CUSTOM_DISPLAY structure
!
! \return        This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!                specific meaning for this API, they are listed below.
! \retval        NVAPI_INVALID_DISPLAY_ID:   Custom Timing is not supported on the Display, whose display id is passed
!
! \ingroup dispcontrol
```

<a id="sym-1845880"></a>

## NvAPI_DISP_TryCustomDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8839 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_TryCustomDisplay(__in_ecount (count)NvU32 * pDisplayIds,__in NvU32 count,__in_ecount (count)NV_CUSTOM_DISPLAY * pCustDisp)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_TryCustomDisplay

! DESCRIPTION:    This API is used to set up a custom display without saving the configuration on multiple displays.
!
! \note
!  All the members of srcPartition, present in NV_CUSTOM_DISPLAY structure, should have their range in (0.0,1.0).
!  In clone mode the timings can applied to both the target monitors but only one target at a time. \n
!  For the secondary target the applied timings works under the following conditions:
!  - If the secondary monitor EDID supports the selected timing, OR
!  - If the selected custom timings can be scaled by the secondary monitor for the selected source resolution on the primary, OR
!  - If the selected custom timings matches the existing source resolution on the primary.
!  Setting up a custom display on non-active but connected monitors is supported only for Win7 and above.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
!
! \param [in]    pDisplayIds    Array of the target display Dispaly IDs - See \ref handles.
! \param [in]    count          Total number of the incoming Display IDs and corresponding NV_CUSTOM_DISPLAY structure. This is for the multi-head support.
! \param [in]    pCustDisp      Pointer to the NV_CUSTOM_DISPLAY structure array.
!
! \return        This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!                specific meaning for this API, they are listed below.
! \retval        NVAPI_INVALID_DISPLAY_ID:   Custom Timing is not supported on the Display, whose display id is passed
!
! \ingroup dispcontrol
```

<a id="sym-1845881"></a>

## NvAPI_DISP_DeleteCustomDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8862 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_DeleteCustomDisplay(__in_ecount (count)NvU32 * pDisplayIds,__in NvU32 count,__in NV_CUSTOM_DISPLAY * pCustDisp)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_DeleteCustomDisplay

! DESCRIPTION:    This function deletes the custom display configuration, specified from the registry for  all the displays whose display IDs are passed.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
!
! \param [in]     pDisplayIds     Array of Dispaly IDs on which custom display configuration is to be saved.
! \param [in]     count           Total number of the incoming Dispaly IDs. This is for the multi-head support.
! \param [in]     pCustDisp       Pointer to the NV_CUSTOM_DISPLAY structure
!
! \return        This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!                specific meaning for this API, they are listed below.
! \retval        NVAPI_INVALID_DISPLAY_ID:   Custom Timing is not supported on the Display, whose display id is passed
!
! \ingroup dispcontrol
```

<a id="sym-1845882"></a>

## NvAPI_DISP_SaveCustomDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8889 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_SaveCustomDisplay(__in_ecount (count)NvU32 * pDisplayIds,__in NvU32 count,__in NvU32 isThisOutputIdOnly,__in NvU32 isThisMonitorIdOnly)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_SaveCustomDisplay

! DESCRIPTION:    This function saves the current hardware display configuration on the specified Display IDs as a custom display configuration.
!                 This function should be called right after NvAPI_DISP_TryCustomDisplay() to save the custom display from the current
!                 hardware context. This function will not do anything if the custom display configuration is not tested on the hardware.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
!
! \param [in]     pDisplayIds         Array of Dispaly IDs on which custom display configuration is to be saved.
! \param [in]     count               Total number of the incoming Dispaly IDs. This is for the multi-head support.
! \param [in]     isThisOutputIdOnly  If set, the saved custom display will only be applied on the monitor with the same outputId (see \ref handles).
! \param [in]     isThisMonitorIdOnly If set, the saved custom display will only be applied on the monitor with the same EDID ID or
!                                     the same TV connector in case of analog TV.
!
! \return        This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!                specific meaning for this API, they are listed below.
! \retval        NVAPI_INVALID_DISPLAY_ID:   Custom Timing is not supported on the Display, whose display id is passed
!
! \ingroup dispcontrol
```

<a id="sym-1845883"></a>

## NvAPI_DISP_RevertCustomDisplayTrial

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8913 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_RevertCustomDisplayTrial(__in_ecount (count)NvU32 * pDisplayIds,__in NvU32 count)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_RevertCustomDisplayTrial

! DESCRIPTION:    This API is used to restore the display configuration, that was changed by calling NvAPI_DISP_TryCustomDisplay(). This function
!                 must be called only after a custom display configuration is tested on the hardware, using NvAPI_DISP_TryCustomDisplay(),
!                 otherwise no action is taken. On Vista, NvAPI_DISP_RevertCustomDisplayTrial should be called with an active display that
!                 was affected during the NvAPI_DISP_TryCustomDisplay() call, per GPU.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
!
! \param [in]    pDisplayIds   Pointer to display Id, of an active display.
! \param [in]    count         Total number of incoming Display IDs. For future use only. Currently it is expected to be passed as 1.
!
! \return        This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!                specific meaning for this API, they are listed below.
!
! \ingroup dispcontrol
```

<a id="sym-1845884"></a>

## NvAPI_GetView

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8941 · prototype

```
NvAPI_GetView(NvDisplayHandle hNvDisplay,NV_VIEW_TARGET_INFO * pTargets,NvU32 * pTargetMaskCount,NV_TARGET_VIEW_MODE * pTargetView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845885"></a>

## NvAPI_GetViewEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8977 · prototype

```
NvAPI_GetViewEx(NvDisplayHandle hNvDisplay,NV_DISPLAY_PATH_INFO * pPathInfo,NvU32 * pPathCount,NV_TARGET_VIEW_MODE * pTargetViewMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845886"></a>

## NvAPI_GetSupportedViews

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 8999 · prototype

```
NVAPI_INTERFACE NvAPI_GetSupportedViews(NvDisplayHandle hNvDisplay,NV_TARGET_VIEW_MODE * pTargetViews,NvU32 * pViewCount)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_GetSupportedViews

!  This API lets caller enumerate all the supported NVIDIA display views - nView and Dualview modes.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 85
!
!  \param [in]     hNvDisplay             NVIDIA Display selection. It can be #NVAPI_DEFAULT_HANDLE or a handle enumerated from
!                                         NvAPI_EnumNVidiaDisplayHandle().
!  \param [out]    pTargetViews           Array of supported views. Can be NULL to retrieve the pViewCount first.
!  \param [in,out] pViewCount             Count of supported views.
!
!  \retval         NVAPI_OK               Completed request
!  \retval         NVAPI_ERROR            Miscellaneous error occurred
!  \retval         NVAPI_INVALID_ARGUMENT Invalid input parameter.
! \ingroup dispcontrol
```

<a id="sym-1845887"></a>

## NvAPI_DISP_GetDisplayIdByDisplayName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9025 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetDisplayIdByDisplayName(const char * displayName,NvU32 * displayId)
```

Комментарий исходника

```
! SUPPORTED OS:  Windows 10 and higher
!


FUNCTION NAME:   NvAPI_DISP_GetDisplayIdByDisplayName

! DESCRIPTION:     This API retrieves the Display Id of a given display by
!                  display name. The display must be active to retrieve the
!                  displayId. In the case of clone mode or Surround gaming,
!                  the primary or top-left display will be returned.
!
! \param [in]     displayName  Name of display (Eg: "\\DISPLAY1" to
!                              retrieve the displayId for.
! \param [out]    displayId    Display ID of the requested display.
!
! retval ::NVAPI_OK:                          Capabilties have been returned.
! retval ::NVAPI_INVALID_ARGUMENT:            One or more args passed in are invalid.
! retval ::NVAPI_API_NOT_INTIALIZED:          The NvAPI API needs to be initialized first
! retval ::NVAPI_NO_IMPLEMENTATION:           This entrypoint not available
! retval ::NVAPI_ERROR:                       Miscellaneous error occurred
!
! \ingroup dispcontrol
```

<a id="sym-1845888"></a>

## NvAPI_DISP_GetDisplayConfig

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9058 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetDisplayConfig(__inout NvU32 * pathInfoCount,__out_ecount_full_opt (* pathInfoCount)NV_DISPLAYCONFIG_PATH_INFO * pathInfo)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_GetDisplayConfig

! DESCRIPTION:     This API lets caller retrieve the current global display
!                  configuration.
!       USAGE:     The caller might have to call this three times to fetch all the required configuration details as follows:
!                  First  Pass: Caller should Call NvAPI_DISP_GetDisplayConfig() with pathInfo set to NULL to fetch pathInfoCount.
!                  Second Pass: Allocate memory for pathInfo with respect to the number of pathInfoCount(from First Pass) to fetch
!                               targetInfoCount. If sourceModeInfo is needed allocate memory or it can be initialized to NULL.
!             Third  Pass(Optional, only required if target information is required): Allocate memory for targetInfo with respect
!                               to number of targetInfoCount(from Second Pass).
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in,out]  pathInfoCount    Number of elements in pathInfo array, returns number of valid topologies, this cannot be null.
! \param [in,out]  pathInfo         Array of path information
!
! \return    This API can return any of the error codes enumerated in #NvAPI_Status. If there are return error codes with
!            specific meaning for this API, they are listed below.
!
! \retval    NVAPI_INVALID_ARGUMENT  -   Invalid input parameter. Following can be the reason for this return value:
!                                        -# pathInfoCount is NULL.
!                                        -# *pathInfoCount is 0 and pathInfo is not NULL.
!                                        -# *pathInfoCount is not 0 and pathInfo is NULL.
! \retval    NVAPI_DEVICE_BUSY       -   ModeSet has not yet completed. Please wait and call it again.
!
! \ingroup dispcontrol
```

<a id="sym-1845889"></a>

## NvAPI_DISP_SetDisplayConfig

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9091 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_SetDisplayConfig(__in NvU32 pathInfoCount,__in_ecount (pathInfoCount)NV_DISPLAYCONFIG_PATH_INFO * pathInfo,__in NvU32 flags)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_SetDisplayConfig


! DESCRIPTION:     This API lets caller apply a global display configuration
!                  across multiple GPUs.
!
!                  If all sourceIds are zero, then NvAPI will pick up sourceId's based on the following criteria :
!                  - If user provides sourceModeInfo then we are trying to assign 0th sourceId always to GDIPrimary.
!                     This is needed since active windows always moves along with 0th sourceId.
!                  - For rest of the paths, we are incrementally assigning the sourceId per adapter basis.
!                  - If user doesn't provide sourceModeInfo then NVAPI just picks up some default sourceId's in incremental order.
!                  Note : NVAPI will not intelligently choose the sourceIDs for any configs that does not need a modeset.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      pathInfoCount   Number of supplied elements in pathInfo
! \param [in]      pathInfo        Array of path information
! \param [in]      flags           A bitwise OR of supported flags from NV_DISPLAYCONFIG_FLAGS.
!
! \retval ::NVAPI_OK - completed request
! \retval ::NVAPI_API_NOT_INTIALIZED - NVAPI not initialized
! \retval ::NVAPI_ERROR - miscellaneous error occurred
! \retval ::NVAPI_INVALID_ARGUMENT - Invalid input parameter.
!
! \ingroup dispcontrol
```

<a id="sym-1845890"></a>

## NvAPI_DISP_GetEdidData

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9151 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetEdidData(__in NvU32 displayId,__inout NV_EDID_DATA * pEdidParams,__inout NV_EDID_FLAG * pFlag)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DISP_GetEdidData

! \code
!   DESCRIPTION:   This API returns the EDID data for the specified display Id.
!                  (NvAPI_GPU_GetConnectedDisplayIds() can be used to get the DisplayIds).
!
!   USAGE:         The caller has to call this API two times to fetch the required details as follows:
!                  First Pass : Caller should call NvAPI_DISP_GetEdidData() with pEdidParams->pEDID set to NULL,
!                               to get the size of the EDID buffer in pEdidParams->sizeOfEDID.
!                  Second Pass: Allocate memory for the EDID buffer of the size - pEdidParams->sizeOfEDID,
!                               and call the API again to get the EDID buffer populated.
!
!
!   \param [in]     displayId     - NVIDIA Display ID
!   \param [inout]  pEdidParams   - Pointer to the structure that contains - pointer to EDID buffer and its size
!   \param [inout]  pFlag         - The type of EDID to be retrieved (IN).
!                                   To only retrieve the EDID type, the user should send pEdidParams->pEDID as NULL and
!                                   pEdidParams->sizeOfEDID as 0.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 400
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
!          NVAPI_INSUFFICIENT_BUFFER: Reallocate buffer with pEdidParams->sizeOfEDID and call again to get complete data.
!                                     In this case pEdidParams->pEDID contains undefined data.
!                                     This error occurs only when pEdidParams->pEDID is present.
! \endcode
! \ingroup dispcontrol
```

<a id="sym-1845891"></a>

## NvAPI_DISP_GetAdaptiveSyncData

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9192 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetAdaptiveSyncData(__in NvU32 displayId,__inout NV_GET_ADAPTIVE_SYNC_DATA * pAdaptiveSyncData)
```

Комментарий исходника

```


! \fn NvAPI_DISP_GetAdaptiveSyncData(__in NvU32 displayId, __inout NV_GET_ADAPTIVE_SYNC_DATA *pAdaptiveSyncData)
! \code
! DESCRIPTION:    This function is used to get data for the Adaptive Sync Display.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 415
!
! \param [in]       displayId            - display id of the display
! \param [inout]    pAdaptiveSyncData    - A pointer to NV_GET_ADAPTIVE_SYNC_DATA, containing the information about the values of parameters that are to be retrieved on given display.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status. If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode

! \ingroup dispcontrol
```

<a id="sym-1845892"></a>

## NvAPI_DISP_SetAdaptiveSyncData

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9234 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_SetAdaptiveSyncData(__in NvU32 displayId,__in NV_SET_ADAPTIVE_SYNC_DATA * pAdaptiveSyncData)
```

Комментарий исходника

```


! \fn NvAPI_DISP_SetAdaptiveSyncData(__in NvU32 displayId, __in NV_SET_ADAPTIVE_SYNC_DATA *pAdaptiveSyncData)
! \code
! DESCRIPTION:    This function is used to set data for Adaptive Sync Display.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 415
!
! \param [in]       displayId            - display id of the display
! \param [in]       pAdaptiveSyncData    - A pointer to NV_SET_ADAPTIVE_SYNC_DATA, containing the information about the values of parameters that are to be set on given display.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status. If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode

! \ingroup dispcontrol
```

<a id="sym-1845893"></a>

## NvAPI_DISP_GetVirtualRefreshRateData

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9282 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetVirtualRefreshRateData(__in NvU32 displayId,__inout NV_GET_VIRTUAL_REFRESH_RATE_DATA * pVirtualRefreshRateData)
```

Комментарий исходника

```


! \fn NvAPI_DISP_GetVirtualRefreshRateData(__in NvU32 displayId, __inout NV_GET_VIRTUAL_REFRESH_RATE_DATA *pVirtualRefreshRateData)
! \code
! DESCRIPTION:    This function is used to get Virtual Refresh Rate data for a VRR Capable Display.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 510
!
! \param [in]       displayId                  - display id of the display
! \param [inout]    pVirtualRefreshRateData    - A pointer to NV_GET_VIRTUAL_REFRESH_RATE_DATA, containing the information about the values of parameters that are to be retrieved on given display.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status. If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode

! \ingroup dispcontrol
```

<a id="sym-1845894"></a>

## NvAPI_DISP_SetVirtualRefreshRateData

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9329 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_SetVirtualRefreshRateData(__in NvU32 displayId,__in NV_SET_VIRTUAL_REFRESH_RATE_DATA * pVirtualRefreshRateData)
```

Комментарий исходника

```


! \fn NvAPI_DISP_SetVirtualRefreshRateData(__in NvU32 displayId, __in NV_SET_VIRTUAL_REFRESH_RATE_DATA *pVirtualRefreshRateData)
! \code
! DESCRIPTION:    This function is used to set Virtual Refresh Rate data for a VRR Capable Display.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 510
!
! \param [in]       displayId                  - display id of the display
! \param [inout]    pVirtualRefreshRateData    - A pointer to NV_SET_VIRTUAL_REFRESH_RATE_DATA, containing the information about the values of parameters that are to be retrieved on given display.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status. If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode

! \ingroup dispcontrol
```

<a id="sym-1845895"></a>

## NvAPI_DISP_SetPreferredStereoDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9369 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_SetPreferredStereoDisplay(__in NV_SET_PREFERRED_STEREO_DISPLAY * pPreferredStereoDisplay)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_SetPreferredStereoDisplay

! DESCRIPTION: Specifies a display output that drives the 3pin DIN output signal
!              in a workstation stereo system environment.
!              If display output is specified as a displayId of 0, the preferred
!              stereo display target is reset to the driver default selection.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 470
!
! \param [in]      pPreferredStereoDisplay        Pointer to a NV_SET_PREFERRED_STEREO_DISPLAY structure
!
! \retval ::NVAPI_OK  completed request
! \retval ::NVAPI_ERROR  miscellaneous error occurred
! \retval ::NVAPI_INVALID_ARGUMENT  Invalid input parameter.
! \retval ::NVAPI_INVALID_USER_PRIVILEGE       - The application will require Administrator privileges to access this API.
!                                                The application can be elevated to a higher permission level by selecting "Run as Administrator".
! \ingroup dispcontrol
```

<a id="sym-1845896"></a>

## NvAPI_DISP_GetPreferredStereoDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9405 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetPreferredStereoDisplay(__inout NV_GET_PREFERRED_STEREO_DISPLAY * pPreferredStereoDisplay)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_DISP_GetPreferredStereoDisplay

! DESCRIPTION: Queries the displayId of the display output driving the 3pin
!              DIN stereo signal, if any.
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 470
!
! \param [inout]     pPreferredStereoDisplay        Pointer to a NV_GET_PREFERRED_STEREO_DISPLAY structure
!
! \retval ::NVAPI_OK  completed request
! \retval ::NVAPI_ERROR  miscellaneous error occurred
! \retval ::NVAPI_INVALID_ARGUMENT  Invalid input parameter.
! \retval ::NVAPI_INVALID_POINTER   An invalid pointer was passed as an argument (probably NULL).
! \ingroup dispcontrol
```

<a id="sym-1845897"></a>

## NvAPI_DISP_GetNvManagedDedicatedDisplays

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9453 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetNvManagedDedicatedDisplays(__inout NvU32 * pDedicatedDisplayCount,__inout NV_MANAGED_DEDICATED_DISPLAY_INFO * pDedicatedDisplays)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DISP_GetNvManagedDedicatedDisplays

!   DESCRIPTION: This API returns the count of dedicated displays managed by
!                the Nvidia driver, and specific driver info of each display.
!                This API does not return VR displays.
!
! HOW TO USE: 1) First make a call NvAPI_DISP_GetNvManagedDedicatedDisplays to get the number of dedicated displays managed by the Nvidia driver
!                by passing pDedicatedDisplays as NULL.
!                On call success:
!             2) Allocate memory based on pDisplayCount, then call NvAPI_DISP_GetNvManagedDedicatedDisplays to populate pDedicatedDisplays.
!
! \since Release: 495
!
! \param [in/out]   pDedicatedDisplayCount    The count of dedicated displays managed by the Nvidia driver.
! \param [in/out]   pDedicatedDisplays        Pointer to an array of NV_MANAGED_DEDICATED_DISPLAY_INFO data structure.
!
! \retval ::NVAPI_OK                    The call succeeded.
! \retval ::NVAPI_ERROR                 The call failed.
! \retval ::NVAPI_NO_IMPLEMENTATION     The API is not implemented in current driver.
! \retval ::NVAPI_OUT_OF_MEMORY         Could not allocate sufficient memory to complete the call.
! \retval ::NVAPI_INVALID_POINTER       An invalid pointer was passed as an argument.
! \retval ::NVAPI_API_NOT_INITIALIZED   NvAPI was not initialized.
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION The version of NV_MANAGED_DEDICATED_DISPLAY_INFO structure is invalid.
!
! \ingroup gpu
```

<a id="sym-1845898"></a>

## NvAPI_DISP_AcquireDedicatedDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9485 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_AcquireDedicatedDisplay(__in NvU32 displayId,__inout NvU64 * pDisplaySourceHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DISP_AcquireDedicatedDisplay

!   DESCRIPTION: This API requests exclusive access to the specified dedicated
!                display managed by the Nvidia driver. If the call succeeds, a handle
!                is returned which could be opened as a DisplaySource.
!                The call fails if the display is not managed by the Nvidia driver.
!                The call fails if the display has already been acquired by another process.
!
! \since Release: 495
!
! \param [in]       displayId             Display ID of the dedicated display to be acquired.
! \param [in/out]   pDisplaySourceHandle  Pointer to memory that receives the shared handle to a DisplaySource.
!
! \retval ::NVAPI_OK                    The call succeeded.
! \retval ::NVAPI_ERROR                 The call failed.
! \retval ::NVAPI_NO_IMPLEMENTATION     The API not implemented.
! \retval ::NVAPI_INVALID_POINTER       An invalid pointer was passed as an argument.
! \retval ::NVAPI_API_NOT_INITIALIZED   NvAPI not initialized.
! \retval ::NVAPI_INVALID_DISPLAY_ID    An invalid displayId was passed as an argument.
! \retval ::NVAPI_UNREGISTERED_RESOURCE The display is not managed by the Nvidia driver.
! \retval ::NVAPI_RESOURCE_IN_USE       The display has already been acquired by another process.
!
! \ingroup dispcontrol
```

<a id="sym-1845899"></a>

## NvAPI_DISP_ReleaseDedicatedDisplay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9511 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_ReleaseDedicatedDisplay(__in NvU32 displayId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DISP_ReleaseDedicatedDisplay

!   DESCRIPTION: This API releases the exclusive ownership of a specific dedicated
!                display previously acquired by the process.
!
! \since Release: 495
!
! \param [in]   displayId               Display ID of the dedicated display to be released.
!
! \retval ::NVAPI_OK                    The call succeeded.
! \retval ::NVAPI_ERROR                 The call failed.
! \retval ::NVAPI_NO_IMPLEMENTATION     The API not implemented.
! \retval ::NVAPI_API_NOT_INITIALIZED   NvAPI not initialized.
! \retval ::NVAPI_UNREGISTERED_RESOURCE The display is not managed by the Nvidia driver.
! \retval ::NVAPI_DDISPLAY_NOT_ACQUIRED The display is not acquired by the process.
!
! \ingroup dispcontrol
```

<a id="sym-1845900"></a>

## NvAPI_DISP_GetNvManagedDedicatedDisplayMetadata

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9563 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetNvManagedDedicatedDisplayMetadata(__inout NV_MANAGED_DEDICATED_DISPLAY_METADATA * pDedicatedDisplayMetadata)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DISP_GetNvManagedDedicatedDisplayMetadata

!   DESCRIPTION: This API returns metadata which has been set for the display connector in question.
!                Main use case would be to query the data for an Nvidia managed dedicated display.
!                The function will work for any valid displayId though.
!
! \since Release: 550
!
! \param [in/out] pDedicatedDisplayMetadata   Data structure containing input and output data.
!
! \retval ::NVAPI_OK                          The call succeeded.
! \retval ::NVAPI_ERROR                       The call failed.
! \retval ::NVAPI_NO_IMPLEMENTATION           The API is not implemented in current driver.
! \retval ::NVAPI_NOT_SUPPORTED               The API is not supported on the current operating system or gpu.
! \retval ::NVAPI_OUT_OF_MEMORY               There wasn't sufficient memory to complete the call.
! \retval ::NVAPI_INVALID_POINTER             An invalid pointer was passed as an argument.
! \retval ::NVAPI_API_NOT_INITIALIZED         NvAPI was not initialized.
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION The version of the NV_MANAGED_DEDICATED_DISPLAY_METADATA structure is invalid.
!
! \ingroup gpu
```

<a id="sym-1845901"></a>

## NvAPI_DISP_SetNvManagedDedicatedDisplayMetadata

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9594 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_SetNvManagedDedicatedDisplayMetadata(__inout NV_MANAGED_DEDICATED_DISPLAY_METADATA * pDedicatedDisplayMetadata)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DISP_SetNvManagedDedicatedDisplayMetadata

!   DESCRIPTION: This API allows to set metadata for the display connector in question.
!                Main use case would be to set the data for an Nvidia managed dedicated display.
!                The function will work for any valid displayId though.
!
! \since Release: 550
!
! \param [in/out] pDedicatedDisplayMetadata   Data structure containing input and output data.
!
! \retval ::NVAPI_OK                          The call succeeded.
! \retval ::NVAPI_ERROR                       The call failed.
! \retval ::NVAPI_NO_IMPLEMENTATION           The API is not implemented in current driver.
! \retval ::NVAPI_NOT_SUPPORTED               The API is not supported on the current operating system or gpu.
! \retval ::NVAPI_OUT_OF_MEMORY               There wasn't sufficient memory to complete the call.
! \retval ::NVAPI_INVALID_POINTER             An invalid pointer was passed as an argument.
! \retval ::NVAPI_API_NOT_INITIALIZED         NvAPI was not initialized.
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION The version of the NV_MANAGED_DEDICATED_DISPLAY_METADATA structure is invalid.
! \retval ::NVAPI_INVALID_USER_PRIVILEGE      The caller doesn't have the required administrator privileges to access this API.
! \retval ::NVAPI_INVALID_ARGUMENT            Characters in pDedicatedDisplayMetadata->name are out of the allowed range.
!
! \ingroup gpu
```

<a id="sym-1845902"></a>

## NvAPI_Disp_GetDisplayIdInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9637 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetDisplayIdInfo(__in NvU32 displayId,__inout NV_DISPLAY_ID_INFO_DATA * pDisplayIdInfoData)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Disp_GetDisplayIdInfo

! DESCRIPTION: This API returns information related to the given displayId.
!              It returns adapterId and targetId (AdapterRelativeId) corresponding to the given displayId.
!              If the displayId is part of a display grid (Mosaic/Surround), then every displayId that is part of the same display grid
!              outputs the same (adapterId, targetId) pair, and no other displayId outputs this pair.
!              Otherwise, the (adapterId, targetId) pair is unique to this displayId.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 530
!
! \param [in]    displayId             DisplayId of the display.
! \param [inout] pDisplayIdInfoData    Pointer to the NV_DISPLAY_ID_INFO_DATA structure.
!
! \return     This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dispcontrol
```

<a id="sym-1845903"></a>

## NvAPI_Disp_GetDisplayIdsFromTarget

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9685 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetDisplayIdsFromTarget(__inout NV_TARGET_INFO_DATA * pTargetInfoData)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Disp_GetDisplayIdsFromTarget

! DESCRIPTION: This API returns displayId(s) corresponding to the given target.
!              If the input (targetId, adapterId) pair is a display grid (Mosaic/Surround), then the output contains the displayId of every display
!              that is part of the display grid. Otherwise, it contains exactly one displayId.
!              These displayId values are unique to this (targetId, adapterId) pair.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 530
!
! \param [inout] pTargetInfoData       Pointer to the NV_TARGET_INFO_DATA structure.
!
! \return     This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dispcontrol
```

<a id="sym-1845904"></a>

## NvAPI_Disp_GetVRRInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 9726 · prototype

```
NVAPI_INTERFACE NvAPI_Disp_GetVRRInfo(__in NvU32 displayId,__inout NV_GET_VRR_INFO * pVrrInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Disp_GetVRRInfo

! DESCRIPTION: This API returns Variable Refresh Rate(VRR) information for the given display ID.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 525
!
! \param [inout] pVrrInfo       Pointer to the NV_GET_VRR_INFO structure.
!
! \return     This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dispcontrol
```

<a id="sym-1845905"></a>

## NvAPI_Mosaic_GetSupportedTopoInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10072 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_GetSupportedTopoInfo(NV_MOSAIC_SUPPORTED_TOPO_INFO * pSupportedTopoInfo,NV_MOSAIC_TOPO_TYPE type)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_GetSupportedTopoInfo

! DESCRIPTION:     This API returns information on the topologies and display resolutions
!                  supported by Mosaic mode.
!
!                  NOTE: Not all topologies returned can be set immediately.
!                        See 'OUT' Notes below.
!
!                  Once you get the list of supported topologies, you can call
!                  NvAPI_Mosaic_GetTopoGroup() with one of the Mosaic topologies if you need
!                  more information about it.
!
!     <b>'IN' Notes:</b>  pSupportedTopoInfo->version must be set before calling this function.
!                  If the specified version is not supported by this implementation,
!                  an error will be returned (NVAPI_INCOMPATIBLE_STRUCT_VERSION).
!
!     <b>'OUT' Notes:</b> Some of the topologies returned might not be valid for one reason or
!                  another.  It could be due to mismatched or missing displays.  It
!                  could also be because the required number of GPUs is not found.
!                  At a high level, you can see if the topology is valid and can be enabled
!                  by looking at the pSupportedTopoInfo->topoBriefs[xxx].isPossible flag.
!                  If this is true, the topology can be enabled. If it
!                  is false, you can find out why it cannot be enabled by getting the
!                  details of the topology via NvAPI_Mosaic_GetTopoGroup().  From there,
!                  look at the validityMask of the individual topologies.  The bits can
!                  be tested against the NV_MOSAIC_TOPO_VALIDITY_* bits.
!
!                  It is possible for this function to return NVAPI_OK with no topologies
!                  listed in the return structure.  If this is the case, it means that
!                  the current hardware DOES support Mosaic, but with the given configuration
!                  no valid topologies were found.  This most likely means that SLI was not
!                  enabled for the hardware. Once enabled, you should see valid topologies
!                  returned from this function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
!
! \param [in,out]  pSupportedTopoInfo  Information about what topologies and display resolutions
!                                      are supported for Mosaic.
! \param [in]      type                The type of topologies the caller is interested in
!                                      getting. See NV_MOSAIC_TOPO_TYPE for possible values.
!
! \retval ::NVAPI_OK                          No errors in returning supported topologies.
! \retval ::NVAPI_NOT_SUPPORTED               Mosaic is not supported with the existing hardware.
! \retval ::NVAPI_INVALID_ARGUMENT            One or more arguments passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first.
! \retval ::NVAPI_NO_IMPLEMENTATION           This entrypoint not available.
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION The version of the structure passed in is not
compatible with this entry point.
! \retval ::NVAPI_ERROR:                      Miscellaneous error occurred.
!
! \ingroup mosaicapi
```

<a id="sym-1845906"></a>

## NvAPI_Mosaic_GetTopoGroup

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10116 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_GetTopoGroup(NV_MOSAIC_TOPO_BRIEF * pTopoBrief,NV_MOSAIC_TOPO_GROUP * pTopoGroup)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_GetTopoGroup

! DESCRIPTION:     This API returns a structure filled with the details
!                  of the specified Mosaic topology.
!
!                  If the pTopoBrief passed in matches the current topology,
!                  then information in the brief and group structures
!                  will reflect what is current. Thus the brief would have
!                  the current 'enable' status, and the group would have the
!                  current overlap values. If there is no match, then the
!                  returned brief has an 'enable' status of FALSE (since it
!                  is obviously not enabled), and the overlap values will be 0.
!
!     <b>'IN' Notes:</b>  pTopoGroup->version must be set before calling this function.
!                  If the specified version is not supported by this implementation,
!                  an error will be returned (NVAPI_INCOMPATIBLE_STRUCT_VERSION).
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [in]     pTopoBrief        The topology for getting the details
!                                   This must be one of the topology briefs
!                                   returned from NvAPI_Mosaic_GetSupportedTopoInfo().
! \param [in,out] pTopoGroup        The topology details matching the brief
!
! \retval ::NVAPI_OK                          Details were retrieved successfully.
! \retval ::NVAPI_NOT_SUPPORTED               Mosaic is not supported with the existing hardware.
! \retval ::NVAPI_INVALID_ARGUMENT            One or more argumentss passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first.
! \retval ::NVAPI_NO_IMPLEMENTATION           This entrypoint not available.
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION The version of the structure passed in is not
compatible with this entry point.
! \retval ::NVAPI_ERROR:                      Miscellaneous error occurred.
!
! \ingroup mosaicapi
```

<a id="sym-1845907"></a>

## NvAPI_Mosaic_GetOverlapLimits

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10153 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_GetOverlapLimits(NV_MOSAIC_TOPO_BRIEF * pTopoBrief,NV_MOSAIC_DISPLAY_SETTING * pDisplaySetting,NvS32 * pMinOverlapX,NvS32 * pMaxOverlapX,NvS32 * pMinOverlapY,NvS32 * pMaxOverlapY)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_GetOverlapLimits

! DESCRIPTION:     This API returns the X and Y overlap limits required if
!                  the given Mosaic topology and display settings are to be used.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [in]   pTopoBrief          The topology for getting limits
!                                   This must be one of the topo briefs
!                                   returned from NvAPI_Mosaic_GetSupportedTopoInfo().
! \param [in]   pDisplaySetting     The display settings for getting the limits.
!                                   This must be one of the settings
!                                   returned from NvAPI_Mosaic_GetSupportedTopoInfo().
! \param [out]  pMinOverlapX        X overlap minimum
! \param [out]  pMaxOverlapX        X overlap maximum
! \param [out]  pMinOverlapY        Y overlap minimum
! \param [out]  pMaxOverlapY        Y overlap maximum
!
! \retval ::NVAPI_OK                          Details were retrieved successfully.
! \retval ::NVAPI_NOT_SUPPORTED               Mosaic is not supported with the existing hardware.
! \retval ::NVAPI_INVALID_ARGUMENT            One or more argumentss passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first.
! \retval ::NVAPI_NO_IMPLEMENTATION           This entrypoint not available.
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION The version of the structure passed in is not
!                                             compatible with this entry point.
! \retval ::NVAPI_ERROR                       Miscellaneous error occurred.
!
! \ingroup mosaicapi
```

<a id="sym-1845908"></a>

## NvAPI_Mosaic_SetCurrentTopo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10201 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_SetCurrentTopo(NV_MOSAIC_TOPO_BRIEF * pTopoBrief,NV_MOSAIC_DISPLAY_SETTING * pDisplaySetting,NvS32 overlapX,NvS32 overlapY,NvU32 enable)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_SetCurrentTopo

! DESCRIPTION:     This API sets the Mosaic topology and performs a mode switch
!                  using the given display settings.
!
!                  If NVAPI_OK is returned, the current Mosaic topology was set
!                  correctly.  Any other status returned means the
!                  topology was not set, and remains what it was before this
!                  function was called.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [in]     pTopoBrief        The topology to set. This must be one of the topologies returned from
!                                   NvAPI_Mosaic_GetSupportedTopoInfo(), and it must have an isPossible value of 1.
! \param [in]     pDisplaySetting   The per display settings to be used in the Mosaic mode. This must be one of the
!                                   settings returned from NvAPI_Mosaic_GetSupportedTopoInfo().
! \param [in]     overlapX          The pixel overlap to use between horizontal displays (use positive a number for
!                                   overlap, or a negative number to create a gap.) If the overlap is out of bounds
!                                   for what is possible given the topo and display setting, the overlap will be clamped.
! \param [in]     overlapY          The pixel overlap to use between vertical displays (use positive a number for
!                                   overlap, or a negative number to create a gap.) If the overlap is out of bounds for
!                                   what is possible given the topo and display setting, the overlap will be clamped.
! \param [in]     enable            If 1, the topology being set will also be enabled, meaning that the mode set will
!                                   occur.  \n
!                                   If 0, you don't want to be in Mosaic mode right now, but want to set the current
!                                   Mosaic topology so you can enable it later with NvAPI_Mosaic_EnableCurrentTopo().
!
! \retval  ::NVAPI_OK                          The Mosaic topology was set.
! \retval  ::NVAPI_NOT_SUPPORTED               Mosaic is not supported with the existing hardware.
! \retval  ::NVAPI_INVALID_ARGUMENT            One or more argumentss passed in are invalid.
! \retval  ::NVAPI_TOPO_NOT_POSSIBLE           The topology passed in is not currently possible.
! \retval  ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first.
! \retval  ::NVAPI_NO_IMPLEMENTATION           This entrypoint not available.
! \retval  ::NVAPI_INCOMPATIBLE_STRUCT_VERSION The version of the structure passed in is not
!                                              compatible with this entrypoint.
! \retval  ::NVAPI_MODE_CHANGE_FAILED          There was an error changing the display mode.
! \retval  ::NVAPI_ERROR                       Miscellaneous error occurred.
!
! \ingroup mosaicapi
```

<a id="sym-1845909"></a>

## NvAPI_Mosaic_GetCurrentTopo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10236 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_GetCurrentTopo(NV_MOSAIC_TOPO_BRIEF * pTopoBrief,NV_MOSAIC_DISPLAY_SETTING * pDisplaySetting,NvS32 * pOverlapX,NvS32 * pOverlapY)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_GetCurrentTopo

! DESCRIPTION:     This API returns information for the current Mosaic topology.
!                  This includes topology, display settings, and overlap values.
!
!                  You can call NvAPI_Mosaic_GetTopoGroup() with the topology
!                  if you require more information.
!
!                  If there isn't a current topology, then pTopoBrief->topo will
!                  be NV_MOSAIC_TOPO_NONE.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [out]     pTopoBrief       The current Mosaic topology
! \param [out]     pDisplaySetting  The current per-display settings
! \param [out]     pOverlapX        The pixel overlap between horizontal displays
! \param [out]     pOverlapY        The pixel overlap between vertical displays
!
! \retval ::NVAPI_OK                          Success getting current info.
! \retval ::NVAPI_NOT_SUPPORTED               Mosaic is not supported with the existing hardware.
! \retval ::NVAPI_INVALID_ARGUMENT            One or more argumentss passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first.
! \retval ::NVAPI_NO_IMPLEMENTATION           This entry point not available.
! \retval ::NVAPI_ERROR                       Miscellaneous error occurred.
!
! \ingroup mosaicapi
```

<a id="sym-1845910"></a>

## NvAPI_Mosaic_EnableCurrentTopo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10271 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_EnableCurrentTopo(NvU32 enable)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_EnableCurrentTopo

! DESCRIPTION:     This API enables or disables the current Mosaic topology
!                  based on the setting of the incoming 'enable' parameter.
!
!                  An "enable" setting enables the current (previously set) Mosaic topology.
!                  Note that when the current Mosaic topology is retrieved, it must have an isPossible value of 1 or
!                  an error will occur.
!
!                  A "disable" setting disables the current Mosaic topology.
!                  The topology information will persist, even across reboots.
!                  To re-enable the Mosaic topology, call this function
!                  again with the enable parameter set to 1.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [in]   enable               1 to enable the current Mosaic topo, 0 to disable it.
!
! \retval ::NVAPI_OK                 The Mosaic topo was enabled/disabled.
! \retval ::NVAPI_NOT_SUPPORTED      Mosaic is not supported with the existing hardware.
! \retval ::NVAPI_INVALID_ARGUMENT   One or more arguments passed in are invalid.
! \retval ::NVAPI_TOPO_NOT_POSSIBLE  The current topology is not currently possible.
! \retval ::NVAPI_MODE_CHANGE_FAILED There was an error changing the display mode.
! \retval ::NVAPI_ERROR:             Miscellaneous error occurred.
!
! \ingroup mosaicapi
```

<a id="sym-1845911"></a>

## NvAPI_Mosaic_SetDisplayGrids

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10425 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_SetDisplayGrids(__in_ecount (gridCount)NV_MOSAIC_GRID_TOPO * pGridTopologies,__in NvU32 gridCount,__in NvU32 setTopoFlags)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_SetDisplayGrids

! DESCRIPTION:     Sets a new display topology, replacing any existing topologies
!                  that use the same displays.
!
!                  This function will look for an SLI configuration that will
!                  allow the display topology to work.
!
!                  To revert to a single display, specify that display as a 1x1
!                  grid.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      pGridTopologies    The topology details to set.
! \param [in]      gridCount          The number of elements in the pGridTopologies array.
! \param [in]      setTopoFlags       Zero or more of the NVAPI_MOSAIC_SETDISPLAYTOPO_FLAG_*
!                                     flags.
!
!
! \retval ::NVAPI_OK                          Capabilities have been returned.
! \retval ::NVAPI_INVALID_ARGUMENT            One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first
! \retval ::NVAPI_NO_IMPLEMENTATION           This entrypoint not available
! \retval ::NVAPI_NO_ACTIVE_SLI_TOPOLOGY      No matching GPU topologies could be found.
! \retval ::NVAPI_TOPO_NOT_POSSIBLE           One or more of the display grids are not valid.
! \retval ::NVAPI_ERROR                       Miscellaneous error occurred
! \ingroup mosaicapi
```

<a id="sym-1845912"></a>

## NvAPI_Mosaic_ValidateDisplayGrids

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10500 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_ValidateDisplayGrids(__in NvU32 setTopoFlags,__in_ecount (gridCount)NV_MOSAIC_GRID_TOPO * pGridTopologies,__inout_ecount_full (gridCount)NV_MOSAIC_DISPLAY_TOPO_STATUS * pTopoStatus,__in NvU32 gridCount)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_ValidateDisplayGrids

! DESCRIPTION:     Determines if a list of grid topologies is valid. It will choose an SLI
!                  configuration in the same way that NvAPI_Mosaic_SetDisplayGrids() does.
!
!                  On return, each element in the pTopoStatus array will contain any errors or
!                  warnings about each grid topology. If any error flags are set, then the topology
!                  is not valid. If any warning flags are set, then the topology is valid, but
!                  sub-optimal.
!
!                  If the ALLOW_INVALID flag is set, then it will continue to validate the grids
!                  even if no SLI configuration will allow all of the grids. In this case, a grid
!                  grid with no matching GPU topology will have the error
!                  flags NO_GPU_TOPOLOGY or NOT_SUPPORTED set.
!
!                  If the ALLOW_INVALID flag is not set and no matching SLI configuration is
!                  found, then it will skip the rest of the validation and return
!                  NVAPI_NO_ACTIVE_SLI_TOPOLOGY.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      setTopoFlags       Zero or more of the NVAPI_MOSAIC_SETDISPLAYTOPO_FLAG_*
!                                     flags.
! \param [in]      pGridTopologies    The array of grid topologies to verify.
! \param [in,out]  pTopoStatus        The array of problems and warnings with each grid topology.
! \param [in]      gridCount          The number of elements in the pGridTopologies and
!                                     pTopoStatus arrays.
!
!
! \retval ::NVAPI_OK:                          Capabilities have been returned.
! \retval ::NVAPI_INVALID_ARGUMENT:            One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED:          The NvAPI API needs to be initialized first
! \retval ::NVAPI_NO_IMPLEMENTATION:           This entrypoint not available
! \retval ::NVAPI_NO_ACTIVE_SLI_TOPOLOGY:      No matching GPU topologies could be found.
! \retval ::NVAPI_ERROR:                       Miscellaneous error occurred
!
! \ingroup mosaicapi
```

<a id="sym-1845913"></a>

## NvAPI_Mosaic_EnumDisplayModes

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10535 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_EnumDisplayModes(__in NV_MOSAIC_GRID_TOPO * pGridTopology,__inout_ecount_part_opt (* pDisplayCount,* pDisplayCount)NV_MOSAIC_DISPLAY_SETTING * pDisplaySettings,__inout NvU32 * pDisplayCount)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_EnumDisplayModes

! DESCRIPTION:     Determines the set of available display modes for a given grid topology.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      pGridTopology         The grid topology to use.
! \param [in,out]  pDisplaySettings      A pointer to an array of display settings to populate,
!                                        or NULL to find out the total number of available modes.
! \param [in,out]  pDisplayCount         If pDisplaySettings is not NULL, then pDisplayCount
!                                        should point to the number of elements in the
!                                        pDisplaySettings array. On return, it will contain the
!                                        number of modes that were actually returned. If
!                                        pDisplaySettings is NULL, then pDisplayCount will receive
!                                        the total number of modes that are available.
!
!
! \retval ::NVAPI_OK                          Capabilities have been returned.
! \retval ::NVAPI_INVALID_ARGUMENT            One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first
! \retval ::NVAPI_NO_IMPLEMENTATION           This entrypoint not available
! \retval ::NVAPI_ERROR                       Miscellaneous error occurred
!
! \ingroup mosaciapi
```

<a id="sym-1845914"></a>

## NvAPI_Mosaic_EnumDisplayGrids

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10568 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_EnumDisplayGrids(__inout_ecount_part_opt (* pGridCount,* pGridCount)NV_MOSAIC_GRID_TOPO * pGridTopologies,__inout NvU32 * pGridCount)
```

Комментарий исходника

```
! SUPPORTED OS:  Windows 10 and higher
!


FUNCTION NAME:   NvAPI_Mosaic_EnumDisplayGrids

! DESCRIPTION:     Enumerates the current active grid topologies. This includes Mosaic, IG, and
!                  Panoramic topologies, as well as single displays.
!
!                  If pGridTopologies is NULL, then pGridCount will be set to the number of active
!                  grid topologies.
!
!                  If pGridTopologies is not NULL, then pGridCount contains the maximum number of
!                  grid topologies to return. On return, pGridCount will be set to the number of
!                  grid topologies that were returned.
!
! \param [out]     pGridTopologies   The list of active grid topologies.
! \param [in,out]  pGridCount        A pointer to the number of grid topologies returned.
!
! \retval ::NVAPI_OK                          Capabilties have been returned.
! \retval ::NVAPI_END_ENUMERATION             There are no more topologies to return.
! \retval ::NVAPI_INVALID_ARGUMENT            One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first
! \retval ::NVAPI_NO_IMPLEMENTATION           This entrypoint not available
! \retval ::NVAPI_ERROR                       Miscellaneous error occurred
!
! \ingroup mosaicapi
```

<a id="sym-1845915"></a>

## NvAPI_GetSupportedMosaicTopologies

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10673 · prototype

```
NVAPI_INTERFACE NvAPI_GetSupportedMosaicTopologies(NV_MOSAIC_SUPPORTED_TOPOLOGIES * pMosaicTopos)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_GetSupportedMosaicTopologies

! DESCRIPTION:     This API returns all valid Mosaic topologies.
!
! SUPPORTED OS:  Do not use this function. It is not supported on Windows 10 and higher OS versions.
!
!
! \since Release: 177
!
! \param [out] pMosaicTopos                   An array of valid Mosaic topologies.
!
! \retval      NVAPI_OK                       Call succeeded; 1 or more topologies were returned
! \retval      NVAPI_INVALID_ARGUMENT         One or more arguments are invalid
! \retval      NVAPI_MIXED_TARGET_TYPES       Mosaic topology is only possible with all targets of the same NV_GPU_OUTPUT_TYPE.
! \retval      NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \retval      NVAPI_NOT_SUPPORTED            Mosaic is not supported with GPUs on this system.
! \retval      NVAPI_NO_ACTIVE_SLI_TOPOLOGY   SLI is not enabled, yet needs to be, in order for this function to succeed.
!
! \ingroup     mosaicapi
```

<a id="sym-1845916"></a>

## NvAPI_GetCurrentMosaicTopology

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10697 · prototype

```
NVAPI_INTERFACE NvAPI_GetCurrentMosaicTopology(NV_MOSAIC_TOPOLOGY * pMosaicTopo,NvU32 * pEnabled)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_GetCurrentMosaicTopology

! DESCRIPTION:     This API gets the current Mosaic topology.
!
! SUPPORTED OS:  Do not use this function. It is not supported on Windows 10 and higher OS versions.
!
!
! \since Release: 177
!
! \param [out] pMosaicTopo                    The current Mosaic topology
! \param [out] pEnabled                       TRUE if returned topology is currently enabled, else FALSE
!
! \retval      NVAPI_OK                       Call succeeded
! \retval      NVAPI_INVALID_ARGUMENT         One or more arguments are invalid
! \retval      NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \retval      NVAPI_NOT_SUPPORTED            Mosaic is not supported with GPUs on this system.
! \retval      NVAPI_NO_ACTIVE_SLI_TOPOLOGY   SLI is not enabled, yet needs to be, in order for this function to succeed.
!
! \ingroup     mosaicapi
```

<a id="sym-1845917"></a>

## NvAPI_SetCurrentMosaicTopology

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10722 · prototype

```
NVAPI_INTERFACE NvAPI_SetCurrentMosaicTopology(NV_MOSAIC_TOPOLOGY * pMosaicTopo)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_SetCurrentMosaicTopology

! DESCRIPTION:     This API sets the Mosaic topology, and enables it so that the
!                  Mosaic display settings are enumerated upon request.
!
! SUPPORTED OS:  Do not use this function. It is not supported on Windows 10 and higher OS versions.
!
!
! \since Release: 177
!
! \param [in]  pMosaicTopo                    A valid Mosaic topology
!
! \retval      NVAPI_OK                       Call succeeded
! \retval      NVAPI_INVALID_ARGUMENT         One or more arguments are invalid
! \retval      NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \retval      NVAPI_NOT_SUPPORTED            Mosaic is not supported with GPUs on this system.
! \retval      NVAPI_NO_ACTIVE_SLI_TOPOLOGY   SLI is not enabled, yet needs to be, in order for this function to succeed.
!
! \ingroup     mosaicapi
```

<a id="sym-1845918"></a>

## NvAPI_EnableCurrentMosaicTopology

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10749 · prototype

```
NVAPI_INTERFACE NvAPI_EnableCurrentMosaicTopology(NvU32 enable)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_EnableCurrentMosaicTopology

! DESCRIPTION:    This API enables or disables the current Mosaic topology.
!                 When enabling, the last Mosaic topology will be set.
!
!                  - If enabled, enumeration of display settings will include valid Mosaic resolutions.
!                  - If disabled, enumeration of display settings will not include Mosaic resolutions.
!
! SUPPORTED OS:  Do not use this function. It is not supported on Windows 10 and higher OS versions.
!
!
! \since Release: 177
!
! \param [in]  enable                         TRUE to enable the Mosaic Topology, FALSE to disable it.
!
! \retval      NVAPI_OK                       Call succeeded
! \retval      NVAPI_INVALID_ARGUMENT         One or more arguments are invalid
! \retval      NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \retval      NVAPI_NOT_SUPPORTED            Mosaic is not supported with GPUs on this system.
! \retval      NVAPI_NO_ACTIVE_SLI_TOPOLOGY   SLI is not enabled, yet needs to be, in order for this function to succeed.
!
! \ingroup     mosaicapi
```

<a id="sym-1845919"></a>

## NvAPI_GSync_EnumSyncDevices

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10783 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_EnumSyncDevices(__out NvGSyncDeviceHandle nvGSyncHandles[NVAPI_MAX_GSYNC_DEVICES],__out NvU32 * gsyncCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_EnumSyncDevices

!   DESCRIPTION: This API returns an array of Sync device handles. A Sync device handle represents a
!                single Sync device on the system.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [out] nvGSyncHandles-  The caller provides an array of handles, which must contain at least
!                               NVAPI_MAX_GSYNC_DEVICES elements. The API will zero out the entire array and then fill in one
!                               or more handles. If an error occurs, the array is invalid.
! \param [out] *gsyncCount-     The caller provides the storage space. NvAPI_GSync_EnumSyncDevices
!                               sets *gsyncCount to indicate how many of the elements in the nvGSyncHandles[] array are valid.
!                               If an error occurs, *gsyncCount will be set to zero.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_ARGUMENT         nvGSyncHandles or gsyncCount is NULL.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND  The queried Graphics system does not have any Sync Device.
!
! \ingroup gsyncapi
```

<a id="sym-1845920"></a>

## NvAPI_GSync_QueryCapabilities

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10860 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_QueryCapabilities(__in NvGSyncDeviceHandle hNvGSyncDevice,__inout NV_GSYNC_CAPABILITIES * pNvGSyncCapabilities)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_QueryCapabilities

!   DESCRIPTION: This API returns the capabilities of the Sync device.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [in]    hNvGSyncDevice-        The handle for a Sync device for which the capabilities will be queried.
! \param [inout] *pNvGSyncCapabilities- The caller provides the storage space. NvAPI_GSync_QueryCapabilities() sets
!                                       *pNvGSyncCapabilities to the version and capabilities details of the Sync device
!                                       If an error occurs, *pNvGSyncCapabilities will be set to NULL.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_ARGUMENT         hNvGSyncDevice is NULL.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND  The queried Graphics system does not have any Sync Device.
!
! \ingroup gsyncapi
```

<a id="sym-1845921"></a>

## NvAPI_GSync_GetTopology

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10954 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_GetTopology(__in NvGSyncDeviceHandle hNvGSyncDevice,__inout_opt NvU32 * gsyncGpuCount,__inout_ecount_part_opt (* gsyncGpuCount,* gsyncGpuCount)NV_GSYNC_GPU * gsyncGPUs,__inout_opt NvU32 * gsyncDisplayCount,__inout_ecount_part_opt (* gsyncDisplayCount,* gsyncDisplayCount)NV_GSYNC_DISPLAY * gsyncDisplays)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_GetTopology

!   DESCRIPTION: This API returns the topology for the specified Sync device.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [in]       hNvGSyncDevice-     The caller provides the handle for a Sync device for which the topology will be queried.
! \param [in, out]  gsyncGpuCount-      It returns number of GPUs connected to Sync device
! \param [in, out]  gsyncGPUs-          It returns info about GPUs connected to Sync device
! \param [in, out]  gsyncDisplayCount-  It returns number of active displays that belongs to Sync device
! \param [in, out]  gsyncDisplays-      It returns info about all active displays that belongs to Sync device
!
! HOW TO USE: 1) make a call to get the number of GPUs connected OR displays synced through Sync device
!                by passing the gsyncGPUs OR gsyncDisplays as NULL respectively. Both gsyncGpuCount and gsyncDisplayCount can be retrieved in same call by passing
!                both gsyncGPUs and gsyncDisplays as NULL
!                On call success:
!             2) Allocate memory based on gsyncGpuCount(for gsyncGPUs) and/or gsyncDisplayCount(for gsyncDisplays) then make a call to populate gsyncGPUs and/or gsyncDisplays respectively.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_ARGUMENT               hNvGSyncDevice is NULL.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND        The queried Graphics system does not have any Sync Device.
! \retval ::NVAPI_INSUFFICIENT_BUFFER            When the actual number of GPUs/displays in the topology exceed the number of elements allocated for SyncGPUs/SyncDisplays respectively.
!
! \ingroup gsyncapi
```

<a id="sym-1845922"></a>

## NvAPI_GSync_SetSyncStateSettings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 10988 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_SetSyncStateSettings(__in NvU32 gsyncDisplayCount,__inout_ecount (gsyncDisplayCount)NV_GSYNC_DISPLAY * pGsyncDisplays,__in NvU32 flags)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_SetSyncStateSettings

!   DESCRIPTION: Sets a new sync state for the displays in system.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [in]  gsyncDisplayCount-			The number of displays in gsyncDisplays.
! \param [in]  pGsyncDisplays-			The caller provides the structure containing all displays that need to be synchronized in the system.
!											The displays that are not part of pGsyncDisplays, will be un-synchronized.
! \param [in]  flags-						Reserved for future use.
!
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_INVALID_ARGUMENT			If the display topology or count not valid.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND		The queried Graphics system does not have any Sync Device.
! \retval ::NVAPI_INVALID_SYNC_TOPOLOGY       1.If any mosaic grid is partial.
!                                             2.If timing(HVisible/VVisible/refreshRate) applied of any display is different.
!                                             3.If There is a across GPU mosaic grid in system and that is not a part of pGsyncDisplays.
! \retval ::NVAPI_INVALID_USER_PRIVILEGE      The application will require Administrator privileges to access this API.
!                                             The application can be elevated to a higher permission level by selecting "Run as Administrator".
!
! \ingroup gsyncapi
```

<a id="sym-1845923"></a>

## NvAPI_GSync_GetControlParameters

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11100 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_GetControlParameters(__in NvGSyncDeviceHandle hNvGSyncDevice,__inout NV_GSYNC_CONTROL_PARAMS * pGsyncControls)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_GetControlParameters

!   DESCRIPTION: This API queries for sync control parameters as defined in NV_GSYNC_CONTROL_PARAMS.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [in]    hNvGSyncDevice-   The caller provides the handle of the Sync device for which to get parameters
! \param [inout] *pGsyncControls-  The caller provides the storage space. NvAPI_GSync_GetControlParameters() populates *pGsyncControls with values.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_ARGUMENT          hNvGSyncDevice is NULL.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND   The queried Graphics system does not have any Sync Device.
!
! \ingroup gsyncapi
```

<a id="sym-1845924"></a>

## NvAPI_GSync_SetControlParameters

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11127 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_SetControlParameters(__in NvGSyncDeviceHandle hNvGSyncDevice,__inout NV_GSYNC_CONTROL_PARAMS * pGsyncControls)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_SetControlParameters

!   DESCRIPTION: This API sets control parameters as defined in NV_SYNC_CONTROL_PARAMS.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [in]  hNvGSyncDevice-   The caller provides the handle of the Sync device for which to get parameters
! \param [inout]  *pGsyncControls-  The caller provides NV_GSYNC_CONTROL_PARAMS. skew and startDelay will be updated to the applied values.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_ARGUMENT          hNvGSyncDevice is NULL.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND   The queried Graphics system does not have any Sync Device.
! \retval ::NVAPI_INVALID_USER_PRIVILEGE    The application will require Administrator privileges to access this API.
!                                           The application can be elevated to a higher permission level by selecting "Run as Administrator".
!
! \ingroup gsyncapi
```

<a id="sym-1845925"></a>

## NvAPI_GSync_AdjustSyncDelay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11161 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_AdjustSyncDelay(__in NvGSyncDeviceHandle hNvGSyncDevice,__in NVAPI_GSYNC_DELAY_TYPE delayType,__inout NV_GSYNC_DELAY * pGsyncDelay,__out_opt NvU32 * syncSteps)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_AdjustSyncDelay

!   DESCRIPTION: This API adjusts the skew and startDelay to the closest possible values. Use this API before calling NvAPI_GSync_SetControlParameters for skew or startDelay.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 319
!
! \param [in]  hNvGSyncDevice-   	The caller provides the handle of the Sync device for which to get parameters
! \param [in]  delayType-   		Specifies whether the delay is syncSkew or startupDelay.
! \param [inout]  *pGsyncDelay-  	The caller provides NV_GSYNC_DELAY. skew and startDelay will be adjusted and updated to the closest values.
! \param [out]  *syncSteps-  		This parameter is optional. It returns the sync delay in unit steps. If 0, it means either the NV_GSYNC_DELAY::numPixels is less than NV_GSYNC_DELAY::minPixels or NV_GSYNC_DELAY::numOfLines exceeds the NV_GSYNC_DELAY::maxLines.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup gsyncapi
```

<a id="sym-1845926"></a>

## NvAPI_GSync_GetSyncStatus

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11200 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_GetSyncStatus(__in NvGSyncDeviceHandle hNvGSyncDevice,__in NvPhysicalGpuHandle hPhysicalGpu,__inout NV_GSYNC_STATUS * status)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_GetSyncStatus

!   DESCRIPTION: This API queries the sync status of a GPU - timing, stereosync and sync signal availability.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [in]  hNvGSyncDevice-     Handle of the Sync device
! \param [in]  hPhysicalGpu-       GPU to be queried for sync status.
! \param [out] *status-            The caller provides the storage space. NvAPI_GSync_GetSyncStatus() populates *status with
!                                  values - timing, stereosync and signal availability. On error, *status is set to NULL.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_ARGUMENT          hNvGSyncDevice is NULL / SyncTarget is NULL.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND   The queried Graphics system does not have any G-Sync Device.
!
! \ingroup gsyncapi
```

<a id="sym-1845927"></a>

## NvAPI_GSync_GetStatusParameters

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11272 · prototype

```
NVAPI_INTERFACE NvAPI_GSync_GetStatusParameters(NvGSyncDeviceHandle hNvGSyncDevice,NV_GSYNC_STATUS_PARAMS * pStatusParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GSync_GetStatusParameters

!   DESCRIPTION: This API queries for sync status parameters as defined in NV_GSYNC_STATUS_PARAMS.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 313
!
! \param [in]  hNvGSyncDevice   The caller provides the handle of the GSync device for which to get parameters
! \param [out] *pStatusParams   The caller provides the storage space. NvAPI_GSync_GetStatusParameters populates *pStatusParams with
!                               values.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_INVALID_ARGUMENT            hNvGSyncDevice is NULL / pStatusParams is NULL.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND     The queried Graphics system does not have any GSync Device.
!
! \ingroup gsyncapi
```

<a id="sym-1845928"></a>

## NvAPI_D3D9_RegisterResource

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11299 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_RegisterResource(IDirect3DResource9 * pResource)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_D3D9_RegisterResource

! DESCRIPTION:    This API binds a resource (surface/texture) so that it can be retrieved
!                 internally by NVAPI.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \param [in]     pResource      surface/texture
!
! \return ::NVAPI_OK, ::NVAPI_ERROR
!
! \ingroup dx
```

<a id="sym-1845929"></a>

## NvAPI_D3D9_UnregisterResource

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11318 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_UnregisterResource(IDirect3DResource9 * pResource)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_D3D9_UnregisterResource

! DESCRIPTION:     This API unbinds a resource (surface/texture) after use.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     pResource    surface/texture
!
! \return ::NVAPI_OK, ::NVAPI_ERROR
!
! \ingroup dx
```

<a id="sym-1845930"></a>

## NvAPI_D3D9_AliasSurfaceAsTexture

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11369 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_AliasSurfaceAsTexture(IDirect3DDevice9 * pDev,IDirect3DSurface9 * pSurface,IDirect3DTexture9 ** ppTexture,DWORD dwFlag)
```

Комментарий исходника

```
! \ingroup dx
```

<a id="sym-1845931"></a>

## NvAPI_D3D9_StretchRectEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11407 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_StretchRectEx(IDirect3DDevice9 * pDevice,IDirect3DResource9 * pSourceResource,CONST RECT * pSourceRect,IDirect3DResource9 * pDestResource,CONST RECT * pDestRect,D3DTEXTUREFILTERTYPE Filter)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_D3D9_StretchRectEx

! DESCRIPTION:     This API copies the contents of the source resource to the destination
!                  resource.  This function can convert
!                  between a wider range of surfaces than
!                  IDirect3DDevice9::StretchRect.  For example, it can copy
!                  from a depth/stencil surface to a texture.
!
!                  The source and destination resources *must* be registered
!                  with NvAPI before being used with NvAPI_D3D9_StretchRectEx().
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     pDevice             The D3D device that owns the objects.
! \param [in]     pSourceResource     Pointer to the source resource.
! \param [in]     pSrcRect            Defines the rectangle on the source to copy from.  If NULL, copy from the entire resource.
! \param [in]     pDestResource       Pointer to the destination resource.
! \param [in]     pDstRect            Defines the rectangle on the destination to copy to.  If NULL, copy to the entire resource.
! \param [in]     Filter              Choose a filtering method: D3DTEXF_NONE, D3DTEXF_POINT, D3DTEXF_LINEAR.
!
! \retval ::NVAPI_OK                       completed request
! \retval ::NVAPI_INVALID_POINTER          An invalid pointer was passed as an argument (probably NULL)
! \retval ::NVAPI_INVALID_ARGUMENT         One of the arguments was invalid
! \retval ::NVAPI_UNREGISTERED_RESOURCE    a resource was passed in without being registered
! \retval ::NVAPI_ERROR                    error occurred
!
! \ingroup dx
```

<a id="sym-1845932"></a>

## NvAPI_D3D9_ClearRT

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11440 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_ClearRT(IDirect3DDevice9 * pDevice,NvU32 dwNumRects,CONST RECT * pRects,float r,float g,float b,float a)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_D3D9_ClearRT

! DESCRIPTION:     This API Clears the currently bound render target(s) with the
!                  given color
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     pDevice             The D3D device that owns the objects.
! \param [in]     dwNumRects          The no of rectangles to clear. If 0, clear the entire surface (clipped to viewport)
! \param [in]     pRects              Defines the rectangles to clear.  Should be NULL if dwNumRects == 0
! \param [in]     r                   red component of the clear color
! \param [in]     g                   green component of the clear color
! \param [in]     b                   blue component of the clear color
! \param [in]     a                   alpha component of the clear color
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1845933"></a>

## NvAPI_D3D9_GetSurfaceHandle

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11475 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_GetSurfaceHandle(IDirect3DSurface9 * pSurface,NVDX_ObjectHandle * pHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_GetSurfaceHandle

!  This function gets the handle of a given surface. This handle uniquely
!  identifies the surface through all NvAPI entries.
!
!
! \since Release: 313
!
! \param [in]     pSurface  Surface to be identified
! \param [out]    pHandle    Will be filled by the return handle
!
! \return An int which could be an NvAPI status or DX HRESULT code
! \ingroup dx
```

<a id="sym-1845934"></a>

## NvAPI_D3D9_VideoSetStereoInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11542 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_VideoSetStereoInfo(IDirect3DDevice9 * pDev,NV_DX_VIDEO_STEREO_INFO * pStereoInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845935"></a>

## NvAPI_D3D10_SetDepthBoundsTest

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11571 · prototype

```
NVAPI_INTERFACE NvAPI_D3D10_SetDepthBoundsTest(ID3D10Device * pDev,NvU32 bEnable,float fMinDepth,float fMaxDepth)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D10_SetDepthBoundsTest

!   DESCRIPTION: This function enables/disables the depth bounds test.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!   \param [in]  pDev         The device to set the depth bounds test
!   \param [in]  bEnable      Enable(non-zero)/disable(zero) the depth bounds test
!   \param [in]  fMinDepth    The minimum depth for the depth bounds test
!   \param [in]  fMaxDepth    The maximum depth for the depth bounds test \n
!                             The valid values for fMinDepth and fMaxDepth
!                             are such that 0 <= fMinDepth <= fMaxDepth <= 1
!
!   \return NVAPI_OK if the depth bounds test was correctly enabled or disabled
!
!   \ingroup dx
```

<a id="sym-1845936"></a>

## NvAPI_D3D11_IsNvShaderExtnOpCodeSupported

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11609 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_IsNvShaderExtnOpCodeSupported(__in IUnknown * pDev,__in NvU32 opCode,__out bool * pSupported)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_IsNvShaderExtnOpCodeSupported

!   DESCRIPTION: This function checks if a nv HLSL shader extension opcode is
!                supported on current hardware. List of opcodes is in nvShaderExtnEnums.h
!                To use Nvidia HLSL extensions the application must include nvHLSLExtns.h
!                in the hlsl shader code. See nvHLSLExtns.h for more details on supported opcodes.
!
!                This function can be called from a different thread than the one calling immediate device setstate functions.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]        pDev         The device on which to query for support,
!                                 should be a ID3D11Device+ device
! \param [in]        opCode       the opcode to check
! \param [out]       pSupported   true if supported, false otherwise
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::         NVAPI_OK if the call succeeded
!
! \ingroup dx
```

<a id="sym-1845937"></a>

## NvAPI_D3D11_SetNvShaderExtnSlot

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11645 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_SetNvShaderExtnSlot(__in IUnknown * pDev,__in NvU32 uavSlot)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_SetNvShaderExtnSlot

!   DESCRIPTION: This function sets the fake UAV slot that is used by Nvidia HLSL
!                shader extensions globally. All createShader calls made to the driver after
!                setting this slot would treat writes/reads to this UAV in a
!                different way. Applications are expected to bind null UAV to this slot.
!                The same slot is used for all shader stages.
!                To disable shader extensions the app need to set this uav slot to 0xFFFFFFFF.
!                To use Nvidia HLSL extensions the application must include nvHLSLExtns.h
!                in the hlsl shader code. See nvHLSLExtns.h for more details.
!
!                This function can be called from a different thread than the one calling immediate device setstate functions.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]        pDev         The device for which to set the extension slot
!                                 should be a ID3D11Device+ device
! \param [in]        uavSlot      the uav slot to use
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::         NVAPI_OK    : success, the uavSlot was set sucessfully
!
! \ingroup dx
```

<a id="sym-1845938"></a>

## NvAPI_D3D12_SetNvShaderExtnSlotSpace

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11683 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetNvShaderExtnSlotSpace(__in IUnknown * pDev,__in NvU32 uavSlot,__in NvU32 uavSpace)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_SetNvShaderExtnSlotSpace

!   DESCRIPTION: This function is specifically created for ray tracing since we do not
!                currently support PSOs with DXR.
!                This function sets the device's fake UAV slot and space that is used by Nvidia HLSL
!                shader extensions globally. All state objects created by the driver after
!                setting this slot would treat writes/reads to this UAV in a
!                different way. Applications are expected to bind null UAV to this slot.
!                The same slot is used for all shader stages.
!                To disable shader extensions the app need to set this uav slot to 0xFFFFFFFF.
!                To use Nvidia HLSL extensions the application must include nvHLSLExtns.h
!                in the hlsl shader code. See nvHLSLExtns.h for more details.
!
!                This function can be called from a different thread than the one calling immediate device setstate functions.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]        pDev         The device for which to set the extension slot
!                                 should be a ID3D12Device+ device
! \param [in]        uavSlot      The uav slot to use
! \param [in]        uavSpace     The uav space to use
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::         NVAPI_OK    : success, the uavSlot and uavSpace were set sucessfully
!
! \ingroup dx
```

<a id="sym-1845939"></a>

## NvAPI_D3D12_SetNvShaderExtnSlotSpaceLocalThread

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11722 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetNvShaderExtnSlotSpaceLocalThread(__in IUnknown * pDev,__in NvU32 uavSlot,__in NvU32 uavSpace)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_SetNvShaderExtnSlotSpaceLocalThread

!   DESCRIPTION: This function is specifically created for ray tracing shaders since we do not
!                currently support PSOs with DXR.
!                This function sets the device's fake UAV slot that is used by Nvidia HLSL
!                shader extensions on local thread. All state objects created by the driver
!                on the same thread that call this function after setting this slot would treat writes/reads
!                to this UAV in a different way.
!                Applications are expected to bind null UAV to this slot.
!                The same slot is used for all shader stages for the device.
!                To disable shader extensions the app may set this uav slot to 0xFFFFFFFF.
!                To use Nvidia HLSL extensions the application must include nvHLSLExtns.h
!                in the hlsl shader code. See nvHLSLExtns.h for more details.
!
!                This function can be called from a different thread than the one calling immediate device setstate functions.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \since Release: 387
!
! \param [in]        pDev         The device for which to set the extension slot
!                                 should be a ID3D12Device+ device
! \param [in]        uavSlot      the uav slot to use
! \param [in]        uavSpace     the uav space to use
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::         NVAPI_OK    : success, the uavSlot and uavSpace were set sucessfully
!
! \ingroup dx
```

<a id="sym-1845940"></a>

## NvAPI_D3D11_SetNvShaderExtnSlotLocalThread

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11761 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_SetNvShaderExtnSlotLocalThread(__in IUnknown * pDev,__in NvU32 uavSlot)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_SetNvShaderExtnSlotLocalThread

!   DESCRIPTION: This function sets the fake UAV slot that is used by Nvidia HLSL
!                shader extensions on local thread. All createShader calls on the same thread
!                that calls this function after setting this slot would treat writes/reads
!                to this UAV in a different way.
!                Applications are expected to bind null UAV to this slot.
!                The same slot is used for all shader stages.
!                To disable shader extensions the app may set this uav slot to 0xFFFFFFFF.
!                To use Nvidia HLSL extensions the application must include nvHLSLExtns.h
!                in the hlsl shader code. See nvHLSLExtns.h for more details.
!
!                This function can be called from a different thread than the one calling immediate device setstate functions.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 387
!
! \param [in]        pDev         The device for which to set the extension slot
!                                 should be a ID3D11Device+ device
! \param [in]        uavSlot      the uav slot to use
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::         NVAPI_OK    : success, the uavSlot was set sucessfully
!
! \ingroup dx
```

<a id="sym-1845941"></a>

## NvAPI_D3D11_BeginUAVOverlapEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11794 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_BeginUAVOverlapEx(__in IUnknown * pDeviceOrContext,__in NvU32 insertWFIFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845942"></a>

## NvAPI_D3D11_BeginUAVOverlap

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11818 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_BeginUAVOverlap(__in IUnknown * pDeviceOrContext)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_BeginUAVOverlap

!   DESCRIPTION: Causes the driver to skip synchronization that is normally needed when accessing UAVs.
!                Applications must use this with caution otherwise this might cause data hazards when
!                multiple draw calls/compute shader launches are accessing same memory locations
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]        *pDeviceOrContext     pointer to D3D11 device, or D3D11 device context
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1845943"></a>

## NvAPI_D3D11_EndUAVOverlap

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11841 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_EndUAVOverlap(__in IUnknown * pDeviceOrContext)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_EndUAVOverlap

!   DESCRIPTION: Re-enables driver synchronization between calls that access same UAVs
!                See NvAPI_D3D_BeginUAVOverlap for more details.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]        *pDeviceOrContext     pointer to D3D11 device, or D3D11 device context
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1845944"></a>

## NvAPI_D3D11_GetResourceHandle

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11868 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_GetResourceHandle(ID3D11Device * pDev,ID3D11Resource * pResource,NVDX_ObjectHandle * phObject)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_GetResourceHandle

! \code
!   DESCRIPTION: This function retrieves a driver handle to a DX10 resource
!
!         INPUT:  pDev         The device on which the resource was created
!                 pResource    The resource for which we want to retrieve a
!                              driver handle.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!        OUTPUT:  phObject     Pointer to an NvAPI handle to be populated
!                              on success
!
! RETURN STATUS: NVAPI_OK if and only if phObject was populated with a valid
!                driver handle
! \endcode
! \ingroup nsightapi
```

<a id="sym-1845945"></a>

## NvAPI_D3D_SetFPSIndicatorState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11892 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetFPSIndicatorState(IUnknown * pDev,NvU8 doEnable)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_SetFPSIndicatorState

!   DESCRIPTION: Display an overlay that tracks the number of times the app presents per second, or,
!      the number of frames-per-second (FPS)
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in] bool    Whether or not to enable the fps indicator.
!
! \return ::NVAPI_OK,
!         ::NVAPI_ERROR
!
! \ingroup dx
```

<a id="sym-1845946"></a>

## NvAPI_D3D9_Present

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11936 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_Present(IDirect3DDevice9 * pDevice,IDirect3DSwapChain9 * pSwapChain,const RECT * pSourceRect,const RECT * pDestRect,HWND hDestWindowOverride,const RGNDATA * pDirtyRegion)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_Present

! DESCRIPTION: This API presents the contents of the next buffer in the sequence of back buffers
!              owned by a IDirect3DDevice9 device.
!              This Present operation supports using a SwapGroup and SwapBarrier on the SwapChain
!              that owns the back buffer to be presented.
!
!          NOTE: NvAPI_D3D9_Present is a wrapper of the method IDirect3DDevice9::Present which
!                additionally notifies the D3D driver of the SwapChain used by the runtime for
!                presentation, thus allowing the D3D driver to apply SwapGroup and SwapBarrier
!                functionality to that SwapChain.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]    pDevice     The IDirect3DDevice9 interface that is used to issue the Present,
!                using the following IDirect3DDevice9::Present input parameters
! \param [in]    pSwapChain   Optional pointer to a IDirect3DSwapChain9 interface. If provided, the presentation is executed
!                             using this interface (i.e. pSwapChain->Present()) for the given swapchain only.
!                             If NULL, the presentation is executed on the device for all swapchains as in pDevice->Present()
! \param [in]    pSourceRect  A pointer to a RECT structure containing the source rectangle.
!                             If NULL, the entire source surface is presented.
! \param [in]    pDestRect      A pointer to a RECT structure containing the destination rectangle, in window client coordinates.
!                   If NULL, the entire client area is filled.
! \param [in]    hDestWindowOverride  A pointer to a destination window whose client area is taken as the target for this presentation.
!                                     If this value is NULL, then the hWndDeviceWindow member of D3DPRESENT_PARAMTERS is taken.
! \param [in]    pDirtyRegion (IN)   A pointer to a region to be presented. It must be NULL unless the swap chain was reated with
!                                    D3DSWAPEFFECT_COPY. If this value is non-NULL, the contained region is expressed in back buffer coordinates.
!
! \retval ::NVAPI_OK                 the Present operation was successfully executed
! \retval ::NVAPI_D3D_DEVICE_LOST    D3D device status is D3DERR_DEVICELOST or D3DERR_DEVICENOTRESET, the caller has to reset device
! \retval ::NVAPI_DEVICE_BUSY        the Present operation failed with an error other than D3DERR_DEVICELOST or D3DERR_DEVICENOTRESET
! \retval ::NVAPI_ERROR              the communication with the D3D driver failed, SwapGroup/SwapBarrier may not be possible.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI was not yet initialized.
!
!\ingroup dx
```

<a id="sym-1845947"></a>

## NvAPI_D3D9_QueryFrameCount

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11964 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_QueryFrameCount(IDirect3DDevice9 * pDevice,NvU32 * pFrameCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_QueryFrameCount

!   DESCRIPTION: This API queries the universal framecounter of the Quadro-Sync master device.
!
! \param [in]   pDevice            The caller provides the DX9 device that has access to the Quadro-Sync device
! \param [out]  pFrameCount        The caller provides the storage space where the framecount is stored.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                  *pFrameCount populated with framecount value.
! \retval ::NVAPI_ERROR               The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT    One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845948"></a>

## NvAPI_D3D9_ResetFrameCount

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 11987 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_ResetFrameCount(IDirect3DDevice9 * pDevice)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_ResetFrameCount

!   DESCRIPTION: This API resets the universal framecounter on the Quadro-Sync master device.
!
! \param [in]   pDevice            The caller provides the DX9 device that has access to the Quadro-Sync device
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                   framecounter has been reset
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845949"></a>

## NvAPI_D3D9_QueryMaxSwapGroup

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12011 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_QueryMaxSwapGroup(IDirect3DDevice9 * pDevice,NvU32 * pMaxGroups,NvU32 * pMaxBarriers)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_QueryMaxSwapGroup

!   DESCRIPTION: This API queries the number of supported SwapGroups and SwapBarriers in the graphics system.
!
! \param [in]   pDevice              The caller provides the DirectX 9 device that is used as a swapgroup client
! \param [out]  pMaxGroups           The caller provides the storage space where the number of available SwapGroups is stored.
! \param [out]  pMaxBarriers         The caller provides the storage space where the number of available SwapBarriers is stored.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                   the number of SwapGroups and SwapBarriers has been stored
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845950"></a>

## NvAPI_D3D9_QuerySwapGroup

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12039 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_QuerySwapGroup(IDirect3DDevice9 * pDevice,IDirect3DSwapChain9 * pSwapChain,NvU32 * pSwapGroup,NvU32 * pSwapBarrier)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_QuerySwapGroup

!   DESCRIPTION: This API queries the current SwapGroup and SwapBarrier that a SwapChain of a specific client device is bound to.
!
! \param [in]   pDevice            The caller provides the DirectX 9 device that is used as a swapgroup client
! \param [in]   pSwapChain         The caller provides the IDirect3DSwapChain9 interface as a handle to the SwapChain
!                                  that belongs to the swapgroup client device
! \param [out]  pSwapGroup         The caller provides the storage space where the current SwapGroup is stored.
! \param [out]  pSwapBarrier       The caller provides the storage space where the current SwapBarrier is stored.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                   the current SwapGroup and SwapBarrier has been stored
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845951"></a>

## NvAPI_D3D9_JoinSwapGroup

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12074 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_JoinSwapGroup(IDirect3DDevice9 * pDevice,IDirect3DSwapChain9 * pSwapChain,NvU32 group,BOOL blocking)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_JoinSwapGroup

!   DESCRIPTION: This API causes the SwapChain of a SwapGroup client to join or leave the specified SwapGroup.
!
! \param [in]    pDevice               The caller provides the DirectX 9 device that is used as a swapgroup client
! \param [in]    pSwapChain            The caller provides the IDirect3DSwapChain9 interface as a handle to the SwapChain
!                                      that belongs to the swapgroup client device
! \param [in]    group                 The caller specifies the SwapGroup which the SwapChain should join.
!                                      - If the value of group is zero, the SwapChain leaves the SwapGroup.
!                                      - The SwapChain joins a SwapGroup if the SwapGroup number is a positive integer less than or
!                                        equal to the maximum number of SwapGroups queried by NvAPI_SwapGroup_QueryMaxSwapGroup.
! \param [in]    blocking              The caller specifies that a presentation of this SwapChain should return immediately or block
!                                      until all members of the SwapGroup are ready and the presentation was actually executed.
!                                      A boolean value of false means the Present operation returns immediately and a value of true
!                                      means the Present operation is blocking.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                   the SwapChain joined/left the SwapGroup accordingly
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845952"></a>

## NvAPI_D3D9_BindSwapBarrier

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12104 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_BindSwapBarrier(IDirect3DDevice9 * pDevice,NvU32 group,NvU32 barrier)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_BindSwapBarrier

!   DESCRIPTION: This API causes a SwapGroup to be bound to or released from the specified SwapBarrier.
!
! \param [in]    pDevice    The caller provides the DirectX 9 device that is used as a swapgroup client
! \param [in]    group      The caller specifies the SwapGroup to be bound to the SwapBarrier.
! \param [in]    barrier    The caller specifies the SwapBarrier that the SwapGroup should be bound to.
!                              - If the value of barrier is zero, the SwapGroup will be released from the SwapBarrier.
!                              - The SwapGroup will be bound to the SwapBarrier if the value of barrier is a positive
!                                integer less than or equal to the maximum number of SwapBarriers queried by NvAPI_SwapGroup_QueryMaxSwapGroup.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                  the SwapGroup is bound to or released from the specified SwapBarrier
! \retval ::NVAPI_ERROR               The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT    One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845953"></a>

## NvAPI_D3D_SetVerticalSyncMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12140 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetVerticalSyncMode(__in IUnknown * pDevice,__in NVAPI_VSYNC_MODE vsyncMode)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_SetVerticalSyncMode

!   DESCRIPTION: This API set the vertical sync mode for the given device context.
!
! \param [in]    pDevice    The caller provides the device and can be either IDirect3DDevice9 or ID3D10Device or ID3D10Device1 or ID3D11Device.
! \param [in]    vsyncMode  The caller specifies the NVAPI_VSYNC_MODE to be set.
!
! SUPPORTED OS:  Do not use this function. It is not supported on Windows 10 and higher OS versions.
!
!
! RETURN STATUS: This API can return any of the error codes enumerated in #NvAPI_Status.
!                If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1845954"></a>

## NvAPI_D3D1x_Present

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12180 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_Present(IUnknown * pDevice,IDXGISwapChain * pSwapChain,UINT SyncInterval,UINT Flags)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_Present

! DESCRIPTION: Presents the contents of the next buffer in the sequence of back buffers
!              owned by a D3D device.
!              This Present operation supports using a SwapGroup and SwapBarrier on the SwapChain
!              that owns the back buffer to be presented.
!
!          NOTE: NvAPI_D3D1x_Present is a wrapper of the method IDXGISwapChain::Present which
!                additionally notifies the D3D driver of the SwapChain used by the runtime for
!                presentation, thus allowing the D3D driver to apply SwapGroup and SwapBarrier
!                functionality to that SwapChain.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     pDevice          The D3D device interface that is used to issue the Present operation,
!                                 using the following IDirect3DDevice9::Present input parameters.
!                                  pDevice can be either ID3D10Device or ID3D10Device1 or ID3D11Device or ID3D12Device.
! \param [in]     pSwapChain       The IDXGISwapChain interface that is intended to present
! \param [in]     SyncInterval     An integer that specifies the how to synchronize presentation of a frame with the vertical blank.
!                                          Values are:
!                                          - 0:  The presentation occurs immediately, there is no synchronization.
!                                          - 1,2,3,4 : Synchronize presentation after the n'th vertical blank.
! \param [in]     Flags            An integer value that contains swap-chain presentation options as defined in DXGI_PRESENT.
!
! \retval ::NVAPI_OK                 the Present operation was successfully executed
! \retval ::NVAPI_DEVICE_BUSY        the Present operation failed with an error DXGI_ERROR_DEVICE_RESET or DXGI_ERROR_DEVICE_REMOVED,
DXGI_STATUS_OCCLUDED, or D3DDDIERR_DEVICEREMOVED.
! \retval ::NVAPI_ERROR              the communication with the D3D driver failed, SwapGroup/SwapBarrier may not be possible.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845955"></a>

## NvAPI_D3D1x_QueryFrameCount

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12207 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_QueryFrameCount(IUnknown * pDevice,NvU32 * pFrameCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_QueryFrameCount

!   DESCRIPTION: This API queries the universal framecounter of the Quadro-Sync master device.
!
! \param [in]    pDevice           The caller provides the D3D device that has access to the Quadro-Sync device,
!                                  pDevice can be either ID3D10Device or ID3D10Device1 or ID3D11Device or ID3D12Device.
! \param [out]   pFrameCount       The caller provides the storage space where the framecount is stored.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                   *pFrameCount populated with framecount value.
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845956"></a>

## NvAPI_D3D1x_ResetFrameCount

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12231 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_ResetFrameCount(IUnknown * pDevice)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_ResetFrameCount

!   DESCRIPTION: This API resets the universal framecounter on the Quadro-Sync master device.
!
! \param [in]    pDevice         The caller provides the D3D device that has access to the Quadro-Sync device,
!                                pDevice can be either ID3D10Device or ID3D10Device1 or ID3D11Device or ID3D12Device.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                   framecounter has been reset
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     pDevice arg passed in is invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845957"></a>

## NvAPI_D3D1x_QueryMaxSwapGroup

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12256 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_QueryMaxSwapGroup(IUnknown * pDevice,NvU32 * pMaxGroups,NvU32 * pMaxBarriers)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_QueryMaxSwapGroup

!   DESCRIPTION: This API queries the number of supported SwapGroups and SwapBarriers in the graphics system.
!
! \param [in]    pDevice        The caller provides the D3D device that is intended to use SwapGroup functionality.
!                               pDevice can be either ID3D10Device or ID3D10Device1 or ID3D11Device or ID3D12Device.
! \param [out]   pMaxGroups     The caller provides the storage space where the number of available SwapGroups is stored.
! \param [out]   pMaxBarriers   The caller provides the storage space where the number of available SwapBarriers is stored.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                  the number of SwapGroups and SwapBarriers has been stored
! \retval ::NVAPI_ERROR               The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT    One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845958"></a>

## NvAPI_D3D1x_QuerySwapGroup

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12285 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_QuerySwapGroup(IUnknown * pDevice,IDXGISwapChain * pSwapChain,NvU32 * pSwapGroup,NvU32 * pSwapBarrier)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_QuerySwapGroup

!   DESCRIPTION: This API queries the current SwapGroup and SwapBarrier that a SwapChain of a specific client device is bound to.
!
! \param [in]    pDevice            The caller provides the D3D device that owns the SwapChain used as a SwapGroup client.
!                                   pDevice can be either ID3D10Device or ID3D10Device1 or ID3D11Device or ID3D12Device.
! \param [in]    pSwapChain         The IDXGISwapChain interface that is used as the SwapGroup client.
!
! \param [out]   pSwapGroup         The caller provides the storage space where the current SwapGroup is stored.
! \param [out]   pSwapBarrier       The caller provides the storage space where the current SwapBarrier is stored.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                   the current SwapGroup and SwapBarrier has been stored
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845959"></a>

## NvAPI_D3D1x_JoinSwapGroup

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12320 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_JoinSwapGroup(IUnknown * pDevice,IDXGISwapChain * pSwapChain,NvU32 group,BOOL blocking)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_JoinSwapGroup

!   DESCRIPTION: This API causes the SwapChain of a SwapGroup client to join or leave the specified SwapGroup.
!
! \param [in]   pDevice            The caller provides the D3D device that owns the SwapChain used as a SwapGroup client.
!                                  pDevice can be either ID3D10Device or ID3D10Device1 or ID3D11Device or ID3D12Device.
! \param [in]   pSwapChain         The IDXGISwapChain interface that is used as the SwapGroup client.
! \param [in]   group              The caller specifies the SwapGroup which the SwapChain should join.
!                                      - If the value of group is zero, the SwapChain leaves the SwapGroup.
!                                      - The SwapChain joins a SwapGroup if the SwapGroup number is a positive integer less than or
!                                        equal to the maximum number of SwapGroups queried by NvAPI_SwapGroup_QueryMaxSwapGroup.
! \param [in]   blocking           The caller specifies that a presentation of this SwapChain should return immediately or block
!                                  until all members of the SwapGroup are ready and the presentation was actually executed.
!                                  A boolean value of false means the Present operation returns immediately and a value of true
!                                  means the Present operation is blocking.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                   the SwapChain joined/left the SwapGroup accordingly
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845960"></a>

## NvAPI_D3D1x_BindSwapBarrier

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12350 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_BindSwapBarrier(IUnknown * pDevice,NvU32 group,NvU32 barrier)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_BindSwapBarrier

!   DESCRIPTION: This API causes a SwapGroup to be bound to or released from the specified SwapBarrier.
!
! \param [in]   pDevice            The caller provides the D3D device that owns the SwapChain used as a SwapGroup client.
!                                  pDevice can be either ID3D10Device or ID3D10Device1 or ID3D11Device or ID3D12Device.
! \param [in]   group              The caller specifies the SwapGroup to be bound to the SwapBarrier.
! \param [in]   barrier            The caller specifies the SwapBarrier that the SwapGroup should be bound to.
!                                      - If the value of barrier is zero, the SwapGroup releases the SwapBarrier.
!                                      - The SwapGroup will be bound to the SwapBarrier if the value of barrier is a positive
!                                        integer less than or equal to the maximum number of SwapBarriers queried by NvAPI_D3D1x_QueryMaxSwapGroup.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \retval ::NVAPI_OK                  the SwapGroup is bound to the specified SwapBarrier
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INITIALIZED  NvAPI was not yet initialized.
!
! \ingroup dx
```

<a id="sym-1845961"></a>

## NvAPI_D3D12_QueryPresentBarrierSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12377 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_QueryPresentBarrierSupport(__in ID3D12Device * pDevice,__out bool * pSupported)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_QueryPresentBarrierSupport

!   DESCRIPTION: This API returns if presentBarrier feature is supported on the specified device.
!
! \since Release: 470
!
! \param [in]     pDevice               The ID3D12Device device which owns the SwapChain as a PresentBarrier client.
! \param [out]    pSupported            Pointer to a boolean returning true if supported, false otherwise.
!
! \return ::NVAPI_OK                     the call succeeded
! \return ::NVAPI_ERROR                  the call failed
! \return ::NVAPI_NO_IMPLEMENTATION      the API is not implemented
! \return ::NVAPI_INVALID_POINTER        an invalid pointer was passed as an argument
! \retval ::NVAPI_API_NOT_INITIALIZED    NvAPI not initialized
!
! \ingroup dx
```

<a id="sym-1845962"></a>

## NvAPI_D3D12_CreatePresentBarrierClient

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12406 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreatePresentBarrierClient(__in ID3D12Device * pDevice,__in IDXGISwapChain * pSwapChain,__out NvPresentBarrierClientHandle * pPresentBarrierClient)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_CreatePresentBarrierClient

!   DESCRIPTION: This API returns an NvPresentBarrierClientHandle handle, which
!                owns the swapchain to be synchronized through PresentBarrier.
!                This handle is used in other PresentBarrier functions.
!
! \since Release: 470
!
! \param [in]   pDevice                  The ID3D12Device device which owns the SwapChain as a PresentBarrier client.
! \param [in]   pSwapChain               The IDXGISwapChain interface that presentBarrier is operated on.
! \param [OUT]  pPresentBarrierClient    Pointer to an NvPresentBarrierClientHandle handle created by the driver
!                                        on success.
!
! \return ::NVAPI_OK                     the call succeeded
! \return ::NVAPI_ERROR                  the call failed
! \return ::NVAPI_INVALID_POINTER        an invalid pointer was passed as an argument
! \return ::NVAPI_NO_IMPLEMENTATION      the API is not implemented
! \retval ::NVAPI_API_NOT_INITIALIZED    NvAPI not initialized
!
! \ingroup dx
```

<a id="sym-1845963"></a>

## NvAPI_D3D12_RegisterPresentBarrierResources

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12450 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_RegisterPresentBarrierResources(__in NvPresentBarrierClientHandle presentBarrierClient,__in ID3D12Fence * pFence,__in ID3D12Resource ** ppResources,__in NvU32 numResources)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_RegisterPresentBarrierResources

!   DESCRIPTION: This API registers scanout resources of a presentBarrier client
!                to the presentBarrier, and a fence object which is used for
!                presentBarrier synchronization. Once the registration has completed
!                successfully, it is not allowed to add additional resources, i.e. the
!                number of back buffers and fence object are not allowed to be
!                changed. However, application must call this function whenever the
!                back buffers are changed, e.g. ResizeBuffers() is called.
!
! \since Release: 470
!
! \param [in]   presentBarrierClient The NvPresentBarrierClientHandle client handle that owns the resources.
! \param [in]   pFence               An ID3D12Fence object created by the application and used for present
!                                    synchronization through presentBarrier. Application must wait on this
!                                    fence to ensure the scanout resources are ready for use in the next
!                                    rendering loop. The fence is only signaled by the driver and must not
!                                    be signaled through any other queue command. The fence value must be
!                                    monotonically increasing on every present call, and tracked by the
!                                    application.
! \param [in]   ppResources          An array of ID3D12Resource to be synchronized through presentBarrier, and
!                                    the size is specified by numResources.
! \param [in]   numResources         The number of ID3D12Resource elements in ppResources.
!
! \return ::NVAPI_OK                     the call succeeded
! \return ::NVAPI_ERROR                  the call failed
! \return ::NVAPI_NO_IMPLEMENTATION      the API is not implemented
! \return ::NVAPI_INVALID_POINTER        an invalid pointer was passed as an argument
! \return ::NVAPI_INVALID_HANDLE         an invalid NvPresentBarrierClientHandle was passed as an argument
! \return ::NVAPI_INVALID_ARGUMENT       an invalid number of resources was passed as an argument
! \retval ::NVAPI_API_NOT_INITIALIZED    NvAPI not initialized
!
! \ingroup dx
```

<a id="sym-1845964"></a>

## NvAPI_DestroyPresentBarrierClient

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12477 · prototype

```
NVAPI_INTERFACE NvAPI_DestroyPresentBarrierClient(__in NvPresentBarrierClientHandle presentBarrierClient)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DestroyPresentBarrierClient

!   DESCRIPTION: This API destroys a presentBarrier client, and must be called
!                after client leaves presentBarrier to avoid memory leak.
!
! \since Release: 470
!
! \param [in]   presentBarrierClient     An NvPresentBarrierClientHandle handle created by NvAPI_xxxx_CreatedPresentBarrierClient
!
! \return ::NVAPI_OK                     the call succeeded
! \return ::NVAPI_INVALID_HANDLE         an invalid NvPresentBarrierClientHandle was passed as an argument
! \return ::NVAPI_NO_IMPLEMENTATION      the API is not implemented
! \retval ::NVAPI_API_NOT_INITIALIZED    NvAPI not initialized
!
! \ingroup gpu
```

<a id="sym-1845965"></a>

## NvAPI_JoinPresentBarrier

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12513 · prototype

```
NVAPI_INTERFACE NvAPI_JoinPresentBarrier(__in NvPresentBarrierClientHandle presentBarrierClient,__in NV_JOIN_PRESENT_BARRIER_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_JoinPresentBarrier

!   DESCRIPTION: This API adds a registered PresentBarrier client to the presentBarrier.
!                If the call suceeds, image present of the registered scanout resources
!                from this client is under the synchronization of presentBarrier.
!
! \since Release: 470
!
! \param [in]  presentBarrierClient     An NvPresentBarrierClientHandle handle created by NvAPI_xxxx_CreatedPresentBarrierClient
! \param [in]  pParams                  Parameters to joining presentBarrier.
!
! \retval ::NVAPI_OK                    the call succeeded
! \retval ::NVAPI_ERROR                 the call failed
! \retval ::NVAPI_NO_IMPLEMENTATION     the interface is not implemented
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION the version of data structure is not correct
! \retval ::NVAPI_INVALID_HANDLE        an invalid NvPresentBarrierClientHandle was passed as an argument
! \retval ::NVAPI_INVALID_POINTER       an invalid pointer was passed as an argument (probably NULL)
! \retval ::NVAPI_API_NOT_INITIALIZED   NvAPI not initialized
!
! \ingroup gpu
```

<a id="sym-1845966"></a>

## NvAPI_LeavePresentBarrier

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12538 · prototype

```
NVAPI_INTERFACE NvAPI_LeavePresentBarrier(__in NvPresentBarrierClientHandle presentBarrierClient)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_LeavePresentBarrier

!   DESCRIPTION: This API removes a registered client from presentBarrier. If this
!                client does not join presentBarrier, this function does nothing.
!
! \since Release: 470
!
! \param [in]  presentBarrierClient     An NvPresentBarrierClientHandle handle created by NvAPI_xxxxx_CreatePresentBarrierClient.
!
! \retval ::NVAPI_OK                    the call succeeded
! \retval ::NVAPI_ERROR                 the call failed
! \retval ::NVAPI_NO_IMPLEMENTATION     the interface is not implemented
! \retval ::NVAPI_INVALID_HANDLE        an invalid NvPresentBarrierClientHandle was passed as an argument
! \retval ::NVAPI_API_NOT_INITIALIZED   NvAPI not initialized
!
! \ingroup gpu
```

<a id="sym-1845967"></a>

## NvAPI_QueryPresentBarrierFrameStatistics

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12608 · prototype

```
NVAPI_INTERFACE NvAPI_QueryPresentBarrierFrameStatistics(__in NvPresentBarrierClientHandle presentBarrierClient,__out NV_PRESENT_BARRIER_FRAME_STATISTICS * pFrameStats)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_QueryPresentBarrierFrameStatistics

!   DESCRIPTION: This API returns the presentBarrier frame statistics of last
!                present call from this client. If the client did not join
!                presentBarrier, the SyncMode is returned as PRESENT_BARRIER_NOT_JOINED,
!                and all other fields are reset. Driver does not retain any
!                presentBarrier info of the client once it leaves presentBarrier.
!
! \since Release: 470
!
! \param [in]   presentBarrierClient    An NvPresentBarrierClientHandle handle created by NvAPI_xxxxx_CreatePresentBarrierClient.
! \param [out]  pFrameStats             Pointer to NV_PRESENT_BARRIER_FRAME_STATISTICS structure about presentBarrier statistics.
!
! \retval ::NVAPI_OK                    the call succeeded
! \retval ::NVAPI_ERROR                 the call failed
! \retval ::NVAPI_NO_IMPLEMENTATION     the interface is not implemented
! \retval ::NVAPI_INVALID_HANDLE        an invalid NvPresentBarrierClientHandle was passed as an argument
! \retval ::NVAPI_INVALID_POINTER       an invalid pointer was passed as an argument (probably NULL)
! \retval ::NVAPI_INCOMPATIBLE_STRUCT_VERSION invalid version of frameStatistics params
! \retval ::NVAPI_API_NOT_INITIALIZED   NvAPI not initialized
!
! \ingroup gpu
```

<a id="sym-1845968"></a>

## NvAPI_D3D12_CreateDDisplayPresentBarrierClient

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12638 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateDDisplayPresentBarrierClient(__in ID3D12Device * pDevice,__in NvU32 sourceId,__out NvPresentBarrierClientHandle * pPresentBarrierClient)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_CreateDDisplayPresentBarrierClient

!   DESCRIPTION: This API returns an NvPresentBarrierClientHandle handle.
!
! \since Release: 510
!
! \param [in]   pDevice                  The ID3D12Device device which executes the rendering commands of this PresentBarrier
!                                        client. It must be created on the same adapter as DisplayDevice.
! \param [in]   sourceId                 The adapter-relative identifier for the DisplaySource obtained from DisplaySource.SourceId().
! \param [OUT]  pPresentBarrierClient    Pointer to an NvPresentBarrierClientHandle handle created by the driver on success.
!
! \return ::NVAPI_OK                     the call succeeded
! \return ::NVAPI_ERROR                  the call failed
! \return ::NVAPI_INVALID_POINTER        an invalid pointer was passed as an argument
! \return ::NVAPI_INVALID_HANDLE         the input displaySource handle is not owned by the process
! \return ::NVAPI_NOT_SUPPORTED          PresentBarrier featue is not supported on this configuration
! \return ::NVAPI_NO_IMPLEMENTATION      the API is not implemented
! \retval ::NVAPI_API_NOT_INITIALIZED    NvAPI not initialized
!
! \ingroup dx
```

<a id="sym-1845969"></a>

## NvAPI_D3D11_CreateRasterizerState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12710 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateRasterizerState(__in ID3D11Device * pDevice,__in const NvAPI_D3D11_RASTERIZER_DESC_EX * pRasterizerDesc,__out ID3D11RasterizerState ** ppRasterizerState)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_CreateRasterizerState

! \code
!   DESCRIPTION: This function is an extension of ID3D11Device::CreateRasterizerState with additional raster states
!
!                If programmable sample positions is used, to decompress the surface using the currently bound
!                programmable sample positions, use function NvAPI_D3D11_DecompressView.
!
!                This function is  free-threaded create compatible i.e. it can be called from a different thread
!                than the one calling immediate device setstate functions.
!
!         \param [in]        pDevice             current d3d device
!         \param [in]        pRasterizerDesc     Rasterizer state description of type NVAPI_D3D11_RASTERIZER_DESC_EX
!         \param [out]       ppRasterizerState   ID3D11RasterizerState
!
!
! \return ::NVAPI_OK     if the call succeeds.
! \endcode
! \ingroup dx
```

<a id="sym-1845970"></a>

## NvAPI_D3D_ConfigureAnsel

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12778 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_ConfigureAnsel(__in IUnknown * pDevice,__in NVAPI_ANSEL_CONFIGURATION_STRUCT * pNLSConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845971"></a>

## NvAPI_D3D11_CreateTiledTexture2DArray

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12824 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateTiledTexture2DArray(__in ID3D11Device * pDevice,__in const D3D11_TEXTURE2D_DESC * pDesc,__in const D3D11_SUBRESOURCE_DATA * pInitialData,__out ID3D11Texture2D ** ppTexture2D)
```

Комментарий исходника

```
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845972"></a>

## NvAPI_D3D11_CheckFeatureSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12872 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CheckFeatureSupport(__in ID3D11Device * pDevice,__in NV_D3D11_FEATURE Feature,__out void * pFeatureSupportData,__in UINT FeatureSupportDataSize)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_CheckFeatureSupport

!   DESCRIPTION: This function gets information about the features that are supported by the current graphics driver.
!
!
!
! \param [in]        pDevice                 The device on which to query for support.
! \param [in]        Feature                 A member of the NvAPI_D3D11_FEATURE enumerated type that describes which feature to query for suppor.
! \param [in]        pFeatureSupportData     Upon completion of the method, the passed structure is filled with data that describes the feature support.
! \param [out]       FeatureSupportDataSize  The size of the structure passed to the pFeatureSupportData parameter.
!
! \since Release: 410
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
! \retval ::         Returns NVAPI_OK if successful; returns NVAPI_INVALID_ARGUMENT if an unsupported data type is passed to the pFeatureSupportData parameter
!                    or a size mismatch is detected for the FeatureSupportDataSize parameter;
!
! \ingroup dx
```

<a id="sym-1845973"></a>

## NvAPI_D3D11_CreateImplicitMSAATexture2D

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12911 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateImplicitMSAATexture2D(__in ID3D11Device * pDevice,__in const D3D11_TEXTURE2D_DESC * pDesc,__out ID3D11Texture2D ** ppTexture2D)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_CreateImplicitMSAATexture2D

! \since Release: 410

! \code
!   DESCRIPTION: NvAPI_D3D11_CreateImplicitMSAATexture2D is a simple wrapper of ID3D11Device::CreateTexture2D
!                which allows to create multisampled 2D texture that is exposed to DX runtime as non-multisampled texture.
!
!         \param [in]       pDevice      Current d3d device
!         \param [in]       pDesc        A pointer to a D3D11_TEXTURE2D_DESC structure that describes a 2D texture resource.
!                                        To create a typeless resource that can be interpreted at runtime into different,
!                                        compatible formats, specify a typeless format in the texture description.
!                                        To generatemipmap levels automatically, set the number of mipmap levels to 0.
!                                        SampleDesc.SampleCount specifies actual resource sample count, while D3D runtime object
!                                        sees resource as non-multisampled.
!
!         \param [out]      ppTexture2D  A pointer to a buffer that receives a pointer to a ID3D11Texture2D interface for the
!                                        created texture.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  See MSDN for the API specific error codes.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845974"></a>

## NvAPI_D3D12_CreateCommittedImplicitMSAATexture2D

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 12949 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCommittedImplicitMSAATexture2D(__in ID3D12Device * pDevice,__in const D3D12_HEAP_PROPERTIES * pHeapProperties,D3D12_HEAP_FLAGS HeapFlags,__in const D3D12_RESOURCE_DESC * pDesc,D3D12_RESOURCE_STATES InitialResourceState,__in_opt const D3D12_CLEAR_VALUE * pOptimizedClearValue,REFIID riidResource,__out void ** ppvResource)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_CreateImplicitMSAATexture2D

! \since Release: 410

! \code
!   DESCRIPTION: NvAPI_D3D12_CreateCommittedImplicitMSAATexture2D is a simple wrapper of ID3D12Device::CreateCommittedResource
!                which allows to create multisampled 2D texture that is exposed to DX runtime as non-multisampled texture.
!
!         \param [in]       pDevice      Current d3d device
!         \param [in]       pDesc        A pointer to a D3D12_RESOURCE_DESC structure that describes a 2D texture resource.
!                                        To create a typeless resource that can be interpreted at runtime into different,
!                                        compatible formats, specify a typeless format in the texture description.
!                                        To generatemipmap levels automatically, set the number of mipmap levels to 0.
!                                        SampleDesc.SampleCount specifies actual resource sample count, while D3D runtime object
!                                        sees resource as non-multisampled.
!         \param [in]       pHeapProperties, HeapFlags, InitialResourceState, pOptimizedClearValue, riidResource  See D3D12 docs
!
!         \param [out]      ppResource   Same ID3D12Device::CreateCommittedResource
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  See MSDN for the API specific error codes.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845975"></a>

## NvAPI_D3D11_ResolveSubresourceRegion

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13005 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_ResolveSubresourceRegion(__in ID3D11Device * pDevice,__in ID3D11Texture2D * pDstResource,__in UINT DstSubresource,__in UINT DstX,__in UINT DstY,__in ID3D11Texture2D * pSrcResource,__in UINT SrcSubresource,__in_opt const RECT * pSrcRect,__in DXGI_FORMAT Format,__in NV_RESOLVE_MODE ResolveMode)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_ResolveSubresourceRegion

! \since Release: 410

! \code
!   DESCRIPTION: NvAPI_D3D11_ResolveSubresourceRegion is D3D11 an analog of D3D12 ResolveSubresourceRegion.
!
!         \param [in]       pDstResource    Destination resource. Must be a created with the D3D11_USAGE_DEFAULT flag and be single-sampled.
!         \param [in]       DstSubresource  A zero-based index, that identifies the destination subresource. Use D3D11CalcSubresource to calculate the index.
!         \param [in]       DstX            The X coordinate of the left-most edge of the destination region.
!                                           The width of the destination region is the same as the width of the source rect.
!
!         \param [in]       DstY            The Y coordinate of the top-most edge of the destination region.
!                                           The height of the destination region is the same as the height of the source rect.
!
!         \param [in]       pSrcResource    Source resource. Must be multisampled.
!         \param [in]       SrcSubresource  The source subresource of the source resource.
!         \param [in]       pSrcRect        Specifies the rectangular region of the source resource to be resolved.
!                                           Passing NULL for pSrcRect specifies that the entire subresource is to be resolved.
!
!         \param [in]       Format          A DXGI_FORMAT that indicates how the multisampled resource will be resolved to a single-sampled resource.
!         \param [in]       ResolveMode     Specifies the operation used to resolve the source samples. NV_RESOLVE_MODE_SAMPLE_0 is the only supported mode.
!                                           NV_RESOLVE_MODE_SAMPLE_0 outputs sample 0 and discards all other samples.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  See MSDN for the API specific error codes.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845976"></a>

## NvAPI_D3D12_ResolveSubresourceRegion

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13056 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_ResolveSubresourceRegion(__in ID3D12GraphicsCommandList1 * pCommandList,__in ID3D12Resource * pDstResource,__in UINT DstSubresource,__in UINT DstX,__in UINT DstY,__in ID3D12Resource * pSrcResource,__in UINT SrcSubresource,__in_opt RECT * pSrcRect,__in DXGI_FORMAT Format,__in NV_RESOLVE_MODE ResolveMode)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_ResolveSubresourceRegion

! \since Release: 410

! \code
!   DESCRIPTION: NvAPI_D3D12_ResolveSubresourceRegion is D3D11 an analog of D3D12 ResolveSubresourceRegion.
!
!         \param [in]       pDstResource    Destination resource. Must be a created with the D3D11_USAGE_DEFAULT flag and be single-sampled.
!         \param [in]       DstSubresource  A zero-based index, that identifies the destination subresource. Use D3D11CalcSubresource to calculate the index.
!         \param [in]       DstX            The X coordinate of the left-most edge of the destination region.
!                                           The width of the destination region is the same as the width of the source rect.
!
!         \param [in]       DstY            The Y coordinate of the top-most edge of the destination region.
!                                           The height of the destination region is the same as the height of the source rect.
!
!         \param [in]       pSrcResource    Source resource. Must be multisampled.
!         \param [in]       SrcSubresource  The source subresource of the source resource.
!         \param [in]       pSrcRect        Specifies the rectangular region of the source resource to be resolved.
!                                           Passing NULL for pSrcRect specifies that the entire subresource is to be resolved.
!
!         \param [in]       Format          A DXGI_FORMAT that indicates how the multisampled resource will be resolved to a single-sampled resource.
!         \param [in]       ResolveMode     Specifies the operation used to resolve the source samples. NV_RESOLVE_MODE_SAMPLE_0 is the only supported mode.
!                                           NV_RESOLVE_MODE_SAMPLE_0 outputs sample 0 and discards all other samples.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  See MSDN for the API specific error codes.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845977"></a>

## NvAPI_D3D11_TiledTexture2DArrayGetDesc

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13100 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_TiledTexture2DArrayGetDesc(__in ID3D11Texture2D * pTiledTexture2DArray,__out D3D11_TEXTURE2D_DESC * pDesc)
```

Комментарий исходника

```
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845978"></a>

## NvAPI_D3D11_UpdateTileMappings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13141 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_UpdateTileMappings(__in ID3D11DeviceContext2 * pDeviceContext,__in ID3D11Resource * pTiledResource,__in UINT NumTiledResourceRegions,__in const D3D11_TILED_RESOURCE_COORDINATE * pTiledResourceRegionStartCoordinates,__in const D3D11_TILE_REGION_SIZE * pTiledResourceRegionSizes,__in ID3D11Buffer * pTilePool,__in UINT NumRanges,__in const UINT * pRangeFlags,__in const UINT * pTilePoolStartOffsets,__in const UINT * pRangeTileCounts,__in UINT Flags)
```

Комментарий исходника

```
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845979"></a>

## NvAPI_D3D11_CopyTileMappings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13189 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CopyTileMappings(__in ID3D11DeviceContext * pDeviceContext,__in ID3D11Resource * pDestTiledResource,__in const D3D11_TILED_RESOURCE_COORDINATE * pDestRegionStartCoordinate,__in ID3D11Resource * pSourceTiledResource,__in const D3D11_TILED_RESOURCE_COORDINATE * pSourceRegionStartCoordinate,__in const D3D11_TILE_REGION_SIZE * pTileRegionSize,__in UINT Flags)
```

Комментарий исходника

```
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845980"></a>

## NvAPI_D3D11_TiledResourceBarrier

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13229 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_TiledResourceBarrier(__in ID3D11DeviceContext * pDeviceContext,__in ID3D11Resource * pTiledResourceAccessBeforeBarrier,__in ID3D11Resource * pTiledResourceAccessAfterBarrier)
```

Комментарий исходника

```
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845981"></a>

## NvAPI_D3D11_AliasMSAATexture2DAsNonMSAA

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13266 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_AliasMSAATexture2DAsNonMSAA(__in ID3D11Device * pDevice,__in ID3D11Texture2D * pInputTex,__out ID3D11Texture2D ** ppOutTex)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_AliasMSAATexture2DAsNonMSAA

! \code
!   DESCRIPTION: This function allows creating (aliasing) a non-MSAA Texture2D object using the same memory as the given multi-sampled
!                texture (pInputTex). The surface created would be bloated in width and height but it will have SampleCount = 1
!                For 2X MSAA: OutTex.Width = InputTex.Width * 2, outTex.Height = InputTex.Height
!                For 4X MSAA: OutTex.Width = InputTex.Width * 2, outTex.Height = InputTex.Height * 2
!                For 8X MSAA: OutTex.Width = InputTex.Width * 4, outTex.Height = InputTex.Height * 2
!                Only textures SampleQuality = 0 can be aliased as Non MSAA
!                The app should ensure that original texture is released only after the aliased copy is released.
!
!                This function is  free-threaded create compatible i.e. it can be called from a different thread
!                than the one calling immediate device setstate functions.
!
!         \param [in]        pDevice             current d3d device
!         \param [in]        pInputTex           The MultiSampled Texture2D resource that is being aliased
!         \param [out]       ppOutTex            The aliased non AA copy MultiSampled Texture2D resource
!
!
! \return :: NVAPI_OK                   if the call succeeds.
! \endcode
! \ingroup dx
```

<a id="sym-1845982"></a>

## NvAPI_D3D11_CreateGeometryShaderEx_2

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13411 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateGeometryShaderEx_2(__in ID3D11Device * pDevice,__in const void * pShaderBytecode,__in SIZE_T BytecodeLength,__in_opt ID3D11ClassLinkage * pClassLinkage,__in const NvAPI_D3D11_CREATE_GEOMETRY_SHADER_EX * pCreateGeometryShaderExArgs,__out ID3D11GeometryShader ** ppGeometryShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845983"></a>

## NvAPI_D3D11_CreateVertexShaderEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13492 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateVertexShaderEx(__in ID3D11Device * pDevice,__in const void * pShaderBytecode,__in SIZE_T BytecodeLength,__in_opt ID3D11ClassLinkage * pClassLinkage,__in const NvAPI_D3D11_CREATE_VERTEX_SHADER_EX * pCreateVertexShaderExArgs,__out ID3D11VertexShader ** ppVertexShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845984"></a>

## NvAPI_D3D11_CreateHullShaderEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13564 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateHullShaderEx(__in ID3D11Device * pDevice,__in const void * pShaderBytecode,__in SIZE_T BytecodeLength,__in_opt ID3D11ClassLinkage * pClassLinkage,__in const NvAPI_D3D11_CREATE_HULL_SHADER_EX * pCreateHullShaderExArgs,__out ID3D11HullShader ** ppHullShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845985"></a>

## NvAPI_D3D11_CreateDomainShaderEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13645 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateDomainShaderEx(__in ID3D11Device * pDevice,__in const void * pShaderBytecode,__in SIZE_T BytecodeLength,__in_opt ID3D11ClassLinkage * pClassLinkage,__in const NvAPI_D3D11_CREATE_DOMAIN_SHADER_EX * pCreateDomainShaderExArgs,__out ID3D11DomainShader ** ppDomainShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845986"></a>

## NvAPI_D3D11_CreatePixelShaderEx_2

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13716 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreatePixelShaderEx_2(__in ID3D11Device * pDevice,__in const void * pShaderBytecode,__in SIZE_T BytecodeLength,__in_opt ID3D11ClassLinkage * pClassLinkage,__in const NvAPI_D3D11_CREATE_PIXEL_SHADER_EX * pCreatePixelShaderExArgs,__out ID3D11PixelShader ** ppPixelShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845987"></a>

## NvAPI_D3D11_CreateFastGeometryShaderExplicit

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13811 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateFastGeometryShaderExplicit(__in ID3D11Device * pDevice,__in const void * pShaderBytecode,__in SIZE_T BytecodeLength,__in_opt ID3D11ClassLinkage * pClassLinkage,__in const NvAPI_D3D11_CREATE_FASTGS_EXPLICIT_DESC * pCreateFastGSArgs,__out ID3D11GeometryShader ** ppGeometryShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845988"></a>

## NvAPI_D3D11_CreateFastGeometryShader

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13856 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateFastGeometryShader(__in ID3D11Device * pDevice,__in const void * pShaderBytecode,__in SIZE_T BytecodeLength,__in_opt ID3D11ClassLinkage * pClassLinkage,__out ID3D11GeometryShader ** ppGeometryShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845989"></a>

## NvAPI_D3D11_DecompressView

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 13888 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_DecompressView(__in ID3D11Device * pDevice,__in ID3D11DeviceContext * pDeviceContext,__in ID3D11View * pView)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_DecompressView

! \code
!   DESCRIPTION: This function is used to decompress a surface using the currently bound programmable sample positions.
!
!                This is needed:
!                  - When writing to a surface in a region previously rendered by different sample positions and no clear was done.
!                  - When reading a surface in a shader that was rendered using non-standard sample positions.
!                  - When copying from a surface that was rendered using non-standard sample positions.
!
!         \param [in]        pDevice             Current d3d11 device
!         \param [in]        pDeviceContext      Current d3d11 device context
!         \param [in]        pView               Current view to decompress
!
!
! \return ::NVAPI_OK     if the call succeeds.
! \endcode
! \ingroup dx
```

<a id="sym-1845990"></a>

## NvAPI_D3D12_CreateGraphicsPipelineState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14155 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateGraphicsPipelineState(__in ID3D12Device * pDevice,__in const D3D12_GRAPHICS_PIPELINE_STATE_DESC * pPSODesc,NvU32 numExtensions,__in const NVAPI_D3D12_PSO_EXTENSION_DESC ** ppExtensions,__out ID3D12PipelineState ** ppPSO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845991"></a>

## NvAPI_D3D12_CreateComputePipelineState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14187 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateComputePipelineState(__in ID3D12Device * pDevice,__in const D3D12_COMPUTE_PIPELINE_STATE_DESC * pPSODesc,NvU32 numExtensions,__in const NVAPI_D3D12_PSO_EXTENSION_DESC ** ppExtensions,__out ID3D12PipelineState ** ppPSO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845992"></a>

## NvAPI_D3D12_SetDepthBoundsTestValues

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14219 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetDepthBoundsTestValues(__in ID3D12GraphicsCommandList * pCommandList,__in const float minDepth,__in const float maxDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845993"></a>

## NvAPI_D3D12_CreateReservedResource

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14273 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateReservedResource(__in ID3D12Device * pDevice,__in const D3D12_RESOURCE_DESC * pDesc,__in D3D12_RESOURCE_STATES InitialState,__in const D3D12_CLEAR_VALUE * pOptimizedClearValue,__in REFIID riid,__out void ** ppvResource,__in bool bTexture2DArrayMipPack,__in ID3D12Heap * pHeap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845994"></a>

## NvAPI_D3D12_CreateHeap

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14312 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateHeap(__in ID3D12Device * pDevice,__in const D3D12_HEAP_DESC * pDesc,__in REFIID riid,__out void ** ppvHeap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845995"></a>

## NvAPI_D3D12_CreateHeap2

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14365 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateHeap2(__in ID3D12Device * pDevice,__in const D3D12_HEAP_DESC * pDesc,__in const NV_HEAP_PARAMS * pNVHeapParams,__in REFIID riid,__out void ** ppvHeap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1845996"></a>

## NvAPI_D3D12_QueryCpuVisibleVidmem

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14398 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_QueryCpuVisibleVidmem(__in ID3D12Device * pDevice,__out NvU64 * pTotalBytes,__out NvU64 * pFreeBytes)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_QueryCpuVisibleVidmem

! \since Release: 465

! \code
!   DESCRIPTION: NvAPI_D3D12_QueryCpuVisibleVidmem queries total bytes and unused bytes in
!                cpu visible vdmem
!
!         \param [in]        pDevice                A pointer to D3D12 device.
!         \param [out]       pTotalBytes            Total bytes in cpu visible vidmem
!         \param [out]       pFreeBytes             Unused bytes in cpu visible vidmem
!
! SUPPORTED OS:  Windows 10 and higher
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845997"></a>

## NvAPI_D3D12_ReservedResourceGetDesc

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14431 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_ReservedResourceGetDesc(__in ID3D12Resource * pReservedResource,__out D3D12_RESOURCE_DESC * pDesc)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_ReservedResourceGetDesc

! \since Release: 375

! \code
!   DESCRIPTION: NvAPI_D3D12_ReservedResourceGetDesc is an simple wrapper of ID3D12Resource::GetDesc when pReservedResource is created by NvAPI_D3D12_CreateReservedResource.
!                Runtime doesn't know the created resource is actually a tiled resource if bTexture2DArrayMipPack = true in NvAPI_D3D12_CreateReservedResource.
!                So calling ID3D12Resource::GetDesc on such resource will get a desc with D3D12_TEXTURE_LAYOUT_UNKNOWN in Layout instead of D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE.
!                This wrapper API just set Layout to D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE if Layout is D3D12_TEXTURE_LAYOUT_UNKNOWN.
!
!         \param [in]        pReservedResource  Pointer of reserved resource to get resource desc from.
!         \param [out]       pDesc              Pointer to a resource description.
! SUPPORTED OS:  Windows 10
!
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845998"></a>

## NvAPI_D3D12_UpdateTileMappings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14472 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_UpdateTileMappings(__in ID3D12CommandQueue * pCommandQueue,__in ID3D12Resource * pResource,__in UINT NumResourceRegions,__in const D3D12_TILED_RESOURCE_COORDINATE * pResourceRegionStartCoordinates,__in const D3D12_TILE_REGION_SIZE * pResourceRegionSizes,__in ID3D12Heap * pHeap,__in UINT NumRanges,__in const D3D12_TILE_RANGE_FLAGS * pRangeFlags,__in const UINT * pHeapRangeStartOffsets,__in const UINT * pRangeTileCounts,__in D3D12_TILE_MAPPING_FLAGS Flags)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_UpdateTileMappings

! \since Release: 375

! \code
!   DESCRIPTION: NvAPI_D3D12_UpdateTileMappings is an extension of ID3D12CommandQueue::UpdateTileMappings.
!                pTiledResource must be created by NvAPI_D3D12_CreateReservedResource.
!                pTilePool must be created by NvAPI_D3D12_CreateHeap.
!
!         \param [in]        pCommandQueue                        A pointer to ID3D12CommandQueue.
!         \param [in]        pTiledResource                       A pointer to the tiled resource created by NvAPI_D3D12_CreateReservedResource.
!         \param [in]        NumTiledResourceRegions              The number of tiled resource regions.
!         \param [in]        pTiledResourceRegionStartCoordinates An array of D3D12_TILED_RESOURCE_COORDINATE structures that describe the starting coordinates of the tiled resource regions. Cannot be NULL.
!         \param [in]        pTiledResourceRegionSizes            An array of D3D12_TILE_REGION_SIZE structures that describe the sizes of the tiled resource regions. Cannot be NULL.
!         \param [in]        pTilePool                            A pointer to the resource heap created by NvAPI_D3D12_CreateHeap.
!         \param [in]        NumRanges                            The number of tile-pool ranges.
!         \param [in]        pRangeFlags                          A pointer to an array of D3D12_TILE_RANGE_FLAGS values that describes each tile range.
!         \param [in]        pTilePoolStartOffsets                An array of offsets into the tile pool. These are 0-based tile offsets, counting in tiles (not bytes).
!         \param [in]        pRangeTileCounts                     An array of values that specify the number of tiles in each tile-pool range.
!         \param [in]        Flags                                A combination of D3D12_TILE_MAPPING_FLAGS values that are combined by using a bitwise OR operation.
! SUPPORTED OS:  Windows 10
!
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1845999"></a>

## NvAPI_D3D12_CopyTileMappings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14518 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CopyTileMappings(__in ID3D12CommandQueue * pCommandQueue,__in ID3D12Resource * pDstResource,__in const D3D12_TILED_RESOURCE_COORDINATE * pDstRegionStartCoordinate,__in ID3D12Resource * pSrcResource,__in const D3D12_TILED_RESOURCE_COORDINATE * pSrcRegionStartCoordinate,__in const D3D12_TILE_REGION_SIZE * pRegionSize,__in D3D12_TILE_MAPPING_FLAGS Flags)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_CopyTileMappings

! \since Release: 375

! \code
!   DESCRIPTION: NvAPI_D3D12_CopyTileMappings is an extension of ID3D12CommandQueue::CopyTileMappings
!                pDstResource and pSrcResource must be created by NvAPI_D3D12_CreateReservedResource.
!
!         \param [in]        pCommandQueue                        A pointer to ID3D12CommandQueue.
!         \param [in]        pDstResource                         Tiled resource created by NvAPI_D3D12_CreateReservedResource to copy tile mappings into.
!         \param [in]        pDstRegionStartCoordinate            A pointer to a D3D12_TILED_RESOURCE_COORDINATE structure that describes the starting coordinates of the destination reserved resource.
!         \param [in]        pSrcResource                         Tiled resource created by NvAPI_D3D12_CreateReservedResource to copy tile mappings from.
!         \param [in]        pSourceRegionStartCoordinate         A pointer to a D3D12_TILED_RESOURCE_COORDINATE structure that describes the starting coordinates of the source reserved resource.
!         \param [in]        pTileRegionSize                      A pointer to a D3D12_TILE_REGION_SIZE structure that describes the size of the reserved region.
!         \param [in]        Flags                                One member of D3D12_TILE_MAPPING_FLAGS.
! SUPPORTED OS:  Windows 10
!
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

<a id="sym-1846000"></a>

## NvAPI_D3D12_ResourceAliasingBarrier

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14556 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_ResourceAliasingBarrier(__in ID3D12GraphicsCommandList * pCommandList,__in UINT NumBarriers,__in const D3D12_RESOURCE_BARRIER * pBarriers)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_ResourceAliasingBarrier

! \since Release: 375

! \code
!   DESCRIPTION: NvAPI_D3D12_ResourceAliasingBarrier is an extension of ID3D12GraphicsCommandList::ResourceBarrier, but only for D3D12_RESOURCE_ALIASING_BARRIER.
!                Both resource in pBarriers must be created by NvAPI_D3D12_CreateReservedTexture2DArray.
!
!         \param [in]        pCommandList                            A pointer to ID3D12GraphicsCommandList.
!         \param [in]        NumBarriers                             The number of submitted barrier descriptions.
!         \param [in]        pBarriers                               Pointer to an array of barrier descriptions with D3D12_RESOURCE_ALIASING_BARRIER type only.
! SUPPORTED OS:  Windows 10
!
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \endcode
! \ingroup dx
```

