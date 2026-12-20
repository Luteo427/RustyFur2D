# Записи 534001–535000

[По модулям](README.md) · [Предыдущий том](symbols-0534.md) · [Следующий том](symbols-0536.md)

<a id="sym-534001"></a>

## Ort::detail::HardwareDeviceImpl::Vendor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1115 · prototype

```
const char * Ort::detail::HardwareDeviceImpl::Vendor() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534587)

<a id="sym-534002"></a>

## Ort::detail::HardwareDeviceImpl::Metadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1116 · prototype

```
ConstKeyValuePairs Ort::detail::HardwareDeviceImpl::Metadata() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534588)

<a id="sym-534003"></a>

## Ort::detail::EpDeviceImpl::EpName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1131 · prototype

```
const char * Ort::detail::EpDeviceImpl::EpName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534589)

<a id="sym-534004"></a>

## Ort::detail::EpDeviceImpl::EpVendor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1132 · prototype

```
const char * Ort::detail::EpDeviceImpl::EpVendor() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534590)

<a id="sym-534005"></a>

## Ort::detail::EpDeviceImpl::EpMetadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1133 · prototype

```
ConstKeyValuePairs Ort::detail::EpDeviceImpl::EpMetadata() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534591)

<a id="sym-534006"></a>

## Ort::detail::EpDeviceImpl::EpOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1134 · prototype

```
ConstKeyValuePairs Ort::detail::EpDeviceImpl::EpOptions() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534592)

<a id="sym-534007"></a>

## Ort::detail::EpDeviceImpl::Device

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1135 · prototype

```
ConstHardwareDevice Ort::detail::EpDeviceImpl::Device() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534593)

<a id="sym-534008"></a>

## Ort::detail::EpDeviceImpl::GetMemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1136 · prototype

```
ConstMemoryInfo Ort::detail::EpDeviceImpl::GetMemoryInfo(OrtDeviceMemoryType memory_type) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534594)

<a id="sym-534009"></a>

## Ort::detail::EpDeviceImpl::CreateSyncStream

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1137 · prototype

```
SyncStream Ort::detail::EpDeviceImpl::CreateSyncStream(ConstKeyValuePairs stream_options={}) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534595)

<a id="sym-534010"></a>

## Ort::EpDevice::EpDevice

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1149 · function

```
Ort::EpDevice::EpDevice(std::nullptr_t)
```

AST · строки 1149–1149

```
1149 Пустое тело функции.
```

<a id="sym-534011"></a>

## Ort::EpDevice::EpDevice

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1150 · function

```
Ort::EpDevice::EpDevice(OrtEpDevice * p)
```

AST · строки 1150–1150

```
1150 Инициализирует — : EpDeviceImpl<OrtEpDevice>{p}
1150 Пустое тело функции.
```

<a id="sym-534012"></a>

## Ort::EpDevice::EpDevice

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1153 · prototype

```
Ort::EpDevice::EpDevice(OrtEpFactory & ep_factory,ConstHardwareDevice & hardware_device,ConstKeyValuePairs ep_metadata={},ConstKeyValuePairs ep_options={})
```

[Разбор связанной реализации](symbols-0535.md#sym-534596)

Комментарий исходника

```
\brief Wraps OrtEpApi::CreateEpDevice
```

<a id="sym-534013"></a>

## Ort::GetModelCompatibilityForEpDevices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1163 · prototype

```
OrtCompiledModelCompatibility Ort::GetModelCompatibilityForEpDevices(const std::vector<ConstEpDevice> & ep_devices,const char * compatibility_info)
```

[Разбор связанной реализации](symbols-0535.md#sym-534623)

Комментарий исходника

```
\brief Validate a compiled model's compatibility for one or more EP devices.

Throws on error. Returns the resulting compatibility status.
/// \param ep_devices The EP devices to check compatibility against.
/// \param compatibility_info The compatibility string from the precompiled model to validate.
```

<a id="sym-534014"></a>

## Ort::GetCompatibilityInfoFromModelAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1182 · prototype

```
AllocatedStringPtr Ort::GetCompatibilityInfoFromModelAllocated(const ORTCHAR_T * model_path,const char * ep_type,OrtAllocator * allocator)
```

[Разбор связанной реализации](symbols-0535.md#sym-534624)

Комментарий исходника

```
\brief Extract EP compatibility info from a precompiled model file.

Parses the model file to extract the compatibility info string for a specific execution provider
from the model's metadata properties. This is only applicable to models that have been precompiled
for an EP. Standard ONNX models do not contain this information.

\note This operation parses the full ONNX ModelProto from disk.

\param model_path Path to the ONNX model file.
\param ep_type The execution provider type string. Must be non-empty.
                Use ConstEpDevice::EpName() to get this value.
\param allocator Allocator to use for the output string.
\return The compatibility info string, or nullptr if not found for this EP. Caller must free via allocator.
\throws Ort::Exception on error.
```

<a id="sym-534015"></a>

## Ort::GetCompatibilityInfoFromModelBytesAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1197 · prototype

```
AllocatedStringPtr Ort::GetCompatibilityInfoFromModelBytesAllocated(const void * model_data,size_t model_data_length,const char * ep_type,OrtAllocator * allocator)
```

[Разбор связанной реализации](symbols-0535.md#sym-534625)

Комментарий исходника

```
\brief Extract EP compatibility info from precompiled model bytes in memory.

Same as GetCompatibilityInfoFromModelAllocated but reads from a memory buffer.
Useful when precompiled models are loaded from encrypted storage, network, or other non-file sources.

\param model_data Pointer to the model data in memory.
\param model_data_length Size of the model data in bytes.
\param ep_type The execution provider type string. Must be non-empty.
\param allocator Allocator to use for the output string.
\return The compatibility info string, or nullptr if not found for this EP. Caller must free via allocator.
\throws Ort::Exception on error.
```

<a id="sym-534016"></a>

## Ort::detail::EpAssignedNodeImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1206 · prototype

```
std::string Ort::detail::EpAssignedNodeImpl::GetName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534599)

<a id="sym-534017"></a>

## Ort::detail::EpAssignedNodeImpl::GetDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1207 · prototype

```
std::string Ort::detail::EpAssignedNodeImpl::GetDomain() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534600)

<a id="sym-534018"></a>

## Ort::detail::EpAssignedNodeImpl::GetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1208 · prototype

```
std::string Ort::detail::EpAssignedNodeImpl::GetOperatorType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534601)

<a id="sym-534019"></a>

## Ort::detail::EpAssignedSubgraphImpl::GetEpName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1223 · prototype

```
std::string Ort::detail::EpAssignedSubgraphImpl::GetEpName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534597)

<a id="sym-534020"></a>

## Ort::detail::EpAssignedSubgraphImpl::GetNodes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1224 · prototype

```
std::vector<ConstEpAssignedNode> Ort::detail::EpAssignedSubgraphImpl::GetNodes() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534598)

<a id="sym-534021"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1239 · function

```
Ort::Env::Env(std::nullptr_t)
```

AST · строки 1239–1239

```
1239 Пустое тело функции.
```

<a id="sym-534022"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1242 · prototype

```
Ort::Env::Env(OrtLoggingLevel logging_level=ORT_LOGGING_LEVEL_WARNING,_In_ const char * logid="")
```

[Разбор связанной реализации](symbols-0535.md#sym-534602)

Комментарий исходника

```
\brief Wraps OrtApi::CreateEnv
```

<a id="sym-534023"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1245 · prototype

```
Ort::Env::Env(OrtLoggingLevel logging_level,const char * logid,OrtLoggingFunction logging_function,void * logger_param)
```

[Разбор связанной реализации](symbols-0535.md#sym-534603)

Комментарий исходника

```
\brief Wraps OrtApi::CreateEnvWithCustomLogger
```

<a id="sym-534024"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1248 · prototype

```
Ort::Env::Env(const OrtThreadingOptions * tp_options,OrtLoggingLevel logging_level=ORT_LOGGING_LEVEL_WARNING,_In_ const char * logid="")
```

[Разбор связанной реализации](symbols-0535.md#sym-534604)

Комментарий исходника

```
\brief Wraps OrtApi::CreateEnvWithGlobalThreadPools
```

<a id="sym-534025"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1251 · prototype

```
Ort::Env::Env(const OrtThreadingOptions * tp_options,OrtLoggingFunction logging_function,void * logger_param,OrtLoggingLevel logging_level=ORT_LOGGING_LEVEL_WARNING,_In_ const char * logid="")
```

[Разбор связанной реализации](symbols-0535.md#sym-534605)

Комментарий исходника

```
\brief Wraps OrtApi::CreateEnvWithCustomLoggerAndGlobalThreadPools
```

<a id="sym-534026"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1255 · prototype

```
Ort::Env::Env(const OrtEnvCreationOptions * options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534606)

Комментарий исходника

```
\brief Wraps OrtApi::CreateEnvWithOptions
```

<a id="sym-534027"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1258 · function

```
Ort::Env::Env(OrtEnv * p)
```

AST · строки 1258–1258

```
1258 Инициализирует — : Base<OrtEnv>{p}
1258 Пустое тело функции.
```

<a id="sym-534028"></a>

## Ort::Env::EnableTelemetryEvents

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1260 · prototype

```
Env & Ort::Env::EnableTelemetryEvents()
```

[Разбор связанной реализации](symbols-0535.md#sym-534607)

<a id="sym-534029"></a>

## Ort::Env::DisableTelemetryEvents

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1261 · prototype

```
Env & Ort::Env::DisableTelemetryEvents()
```

[Разбор связанной реализации](symbols-0535.md#sym-534608)

<a id="sym-534030"></a>

## Ort::Env::UpdateEnvWithCustomLogLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1263 · prototype

```
Env & Ort::Env::UpdateEnvWithCustomLogLevel(OrtLoggingLevel log_severity_level)
```

[Разбор связанной реализации](symbols-0535.md#sym-534609)

<a id="sym-534031"></a>

## Ort::Env::CreateAndRegisterAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1265 · prototype

```
Env & Ort::Env::CreateAndRegisterAllocator(const OrtMemoryInfo * mem_info,const OrtArenaCfg * arena_cfg)
```

[Разбор связанной реализации](symbols-0535.md#sym-534610)

<a id="sym-534032"></a>

## Ort::Env::CreateAndRegisterAllocatorV2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1267 · prototype

```
Env & Ort::Env::CreateAndRegisterAllocatorV2(const std::string & provider_type,const OrtMemoryInfo * mem_info,const std::unordered_map<std::string,std::string> & options,const OrtArenaCfg * arena_cfg)
```

[Разбор связанной реализации](symbols-0535.md#sym-534611)

<a id="sym-534033"></a>

## Ort::Env::RegisterAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1271 · prototype

```
Env & Ort::Env::RegisterAllocator(OrtAllocator * allocator)
```

[Разбор связанной реализации](symbols-0535.md#sym-534612)

<a id="sym-534034"></a>

## Ort::Env::UnregisterAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1273 · prototype

```
Env & Ort::Env::UnregisterAllocator(const OrtMemoryInfo * mem_info)
```

[Разбор связанной реализации](symbols-0535.md#sym-534613)

<a id="sym-534035"></a>

## Ort::Env::CreateSharedAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1275 · prototype

```
UnownedAllocator Ort::Env::CreateSharedAllocator(const OrtEpDevice * ep_device,OrtDeviceMemoryType mem_type,OrtAllocatorType allocator_type,const OrtKeyValuePairs * allocator_options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534618)

<a id="sym-534036"></a>

## Ort::Env::GetSharedAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1280 · prototype

```
UnownedAllocator Ort::Env::GetSharedAllocator(const OrtMemoryInfo * mem_info)
```

[Разбор связанной реализации](symbols-0535.md#sym-534619)

Комментарий исходника

```
Result may be nullptr
```

<a id="sym-534037"></a>

## Ort::Env::ReleaseSharedAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1282 · prototype

```
void Ort::Env::ReleaseSharedAllocator(const OrtEpDevice * ep_device,OrtDeviceMemoryType mem_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534620)

<a id="sym-534038"></a>

## Ort::Env::RegisterExecutionProviderLibrary

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1285 · prototype

```
Env & Ort::Env::RegisterExecutionProviderLibrary(const char * registration_name,const std::basic_string<ORTCHAR_T> & path)
```

[Разбор связанной реализации](symbols-0535.md#sym-534614)

<a id="sym-534039"></a>

## Ort::Env::UnregisterExecutionProviderLibrary

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1286 · prototype

```
Env & Ort::Env::UnregisterExecutionProviderLibrary(const char * registration_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534615)

<a id="sym-534040"></a>

## Ort::Env::GetEpDevices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1288 · prototype

```
std::vector<ConstEpDevice> Ort::Env::GetEpDevices() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534616)

<a id="sym-534041"></a>

## Ort::Env::CopyTensors

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1290 · prototype

```
Status Ort::Env::CopyTensors(const std::vector<Value> & src_tensors,const std::vector<Value> & dst_tensors,OrtSyncStream * stream) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534617)

<a id="sym-534042"></a>

## Ort::CustomOpDomain::CustomOpDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1302 · function

```
Ort::CustomOpDomain::CustomOpDomain(std::nullptr_t)
```

AST · строки 1302–1302

```
1302 Пустое тело функции.
```

<a id="sym-534043"></a>

## Ort::CustomOpDomain::CustomOpDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1305 · prototype

```
Ort::CustomOpDomain::CustomOpDomain(const char * domain)
```

[Разбор связанной реализации](symbols-0535.md#sym-534621)

Комментарий исходника

```
\brief Wraps OrtApi::CreateCustomOpDomain
```

<a id="sym-534044"></a>

## Ort::CustomOpDomain::Add

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1308 · prototype

```
void Ort::CustomOpDomain::Add(const OrtCustomOp * op)
```

[Разбор связанной реализации](symbols-0535.md#sym-534622)

Комментарий исходника

```
This does not take ownership of the op, simply registers it.
```

<a id="sym-534045"></a>

## Ort::LoraAdapter::LoraAdapter

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1316 · function

```
Ort::LoraAdapter::LoraAdapter(std::nullptr_t)
```

AST · строки 1316–1316

```
1316 Пустое тело функции.
```

<a id="sym-534046"></a>

## Ort::LoraAdapter::CreateLoraAdapter

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1323 · prototype

```
LoraAdapter Ort::LoraAdapter::CreateLoraAdapter(const std::basic_string<ORTCHAR_T> & adapter_path,OrtAllocator * allocator)
```

[Разбор связанной реализации](symbols-0535.md#sym-534626)

Комментарий исходника

```
\brief Wraps OrtApi::CreateLoraAdapter

The function attempts to load the adapter from the specified file
\param adapter_path The path to the Lora adapter
\param allocator optional pointer to a device allocator. If nullptr, the data stays on CPU. It would still
be copied to device if required by the model at inference time.
```

<a id="sym-534047"></a>

## Ort::LoraAdapter::CreateLoraAdapterFromArray

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1333 · prototype

```
LoraAdapter Ort::LoraAdapter::CreateLoraAdapterFromArray(const void * bytes,size_t num_bytes,OrtAllocator * allocator)
```

[Разбор связанной реализации](symbols-0535.md#sym-534627)

Комментарий исходника

```
\brief Wraps OrtApi::CreateLoraAdapterFromArray

The function attempts to load the adapter from the specified byte array.
\param bytes The byte array containing file LoraAdapter format
\param num_bytes The number of bytes in the byte array
\param allocator optional pointer to a device allocator. If nullptr, the data stays on CPU. It would still
be copied to device if required by the model at inference time.
```

<a id="sym-534048"></a>

## Ort::RunOptions::RunOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1341 · function

```
Ort::RunOptions::RunOptions(std::nullptr_t)
```

AST · строки 1341–1341

```
1341 Пустое тело функции.
```

<a id="sym-534049"></a>

## Ort::RunOptions::RunOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1342 · prototype

```
Ort::RunOptions::RunOptions()
```

[Разбор связанной реализации](symbols-0535.md#sym-534628)

<a id="sym-534050"></a>

## Ort::RunOptions::SetRunLogVerbosityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1344 · prototype

```
RunOptions & Ort::RunOptions::SetRunLogVerbosityLevel(int)
```

[Разбор связанной реализации](symbols-0535.md#sym-534629)

<a id="sym-534051"></a>

## Ort::RunOptions::GetRunLogVerbosityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1345 · prototype

```
int Ort::RunOptions::GetRunLogVerbosityLevel() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534631)

<a id="sym-534052"></a>

## Ort::RunOptions::SetRunLogSeverityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1347 · prototype

```
RunOptions & Ort::RunOptions::SetRunLogSeverityLevel(int)
```

[Разбор связанной реализации](symbols-0535.md#sym-534630)

<a id="sym-534053"></a>

## Ort::RunOptions::GetRunLogSeverityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1348 · prototype

```
int Ort::RunOptions::GetRunLogSeverityLevel() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534632)

<a id="sym-534054"></a>

## Ort::RunOptions::SetRunTag

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1350 · prototype

```
RunOptions & Ort::RunOptions::SetRunTag(const char * run_tag)
```

[Разбор связанной реализации](symbols-0535.md#sym-534633)

<a id="sym-534055"></a>

## Ort::RunOptions::GetRunTag

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1351 · prototype

```
const char * Ort::RunOptions::GetRunTag() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534634)

<a id="sym-534056"></a>

## Ort::RunOptions::AddConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1353 · prototype

```
RunOptions & Ort::RunOptions::AddConfigEntry(const char * config_key,const char * config_value)
```

[Разбор связанной реализации](symbols-0535.md#sym-534635)

<a id="sym-534057"></a>

## Ort::RunOptions::GetConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1354 · prototype

```
const char * Ort::RunOptions::GetConfigEntry(const char * config_key)
```

[Разбор связанной реализации](symbols-0535.md#sym-534636)

<a id="sym-534058"></a>

## Ort::RunOptions::SetTerminate

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1361 · prototype

```
RunOptions & Ort::RunOptions::SetTerminate()
```

[Разбор связанной реализации](symbols-0535.md#sym-534637)

Комментарий исходника

```
\brief Terminates all currently executing Session::Run calls that were made using this RunOptions instance

If a currently executing session needs to be force terminated, this can be called from another thread to force it to fail with an error
Wraps OrtApi::RunOptionsSetTerminate
```

<a id="sym-534059"></a>

## Ort::RunOptions::UnsetTerminate

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1367 · prototype

```
RunOptions & Ort::RunOptions::UnsetTerminate()
```

[Разбор связанной реализации](symbols-0535.md#sym-534638)

Комментарий исходника

```
\brief Clears the terminate flag so this RunOptions instance can be used in a new Session::Run call without it instantly terminating

Wraps OrtApi::RunOptionsUnsetTerminate
```

<a id="sym-534060"></a>

## Ort::RunOptions::AddActiveLoraAdapter

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1375 · prototype

```
RunOptions & Ort::RunOptions::AddActiveLoraAdapter(const LoraAdapter & adapter)
```

[Разбор связанной реализации](symbols-0535.md#sym-534639)

Комментарий исходника

```
\brief Add the LoraAdapter to the list of active adapters.
 The setting does not affect RunWithBinding() calls.

Wraps OrtApi::RunOptionsAddActiveLoraAdapter
\param adapter The LoraAdapter to be used as the active adapter
```

<a id="sym-534061"></a>

## Ort::RunOptions::SetSyncStream

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1384 · prototype

```
RunOptions & Ort::RunOptions::SetSyncStream(OrtSyncStream * stream)
```

[Разбор связанной реализации](symbols-0535.md#sym-534640)

Комментарий исходника

```
\brief Associate a sync stream with the run options.

When set, the EP uses this stream for execution, enabling proper
synchronization with imported external semaphores. Wraps OrtApi::RunOptionsSetSyncStream.

\param stream The OrtSyncStream to associate with these run options. May be nullptr to clear.
```

<a id="sym-534062"></a>

## Ort::detail::MakeCustomOpConfigEntryKey

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1390 · prototype

```
std::string Ort::detail::MakeCustomOpConfigEntryKey(const char * custom_op_name,const char * config)
```

[Разбор связанной реализации](symbols-0535.md#sym-534736)

Комментарий исходника

```
Utility function that returns a SessionOption config entry key for a specific custom operator.
Ex: custom_op.[custom_op_name].[config]
```

<a id="sym-534063"></a>

## Ort::CustomOpConfigs::CustomOpConfigs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1403 · prototype

```
Ort::CustomOpConfigs::CustomOpConfigs()
```

Явное объявление · строки 1403–1403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534064"></a>

## Ort::CustomOpConfigs::~CustomOpConfigs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1404 · prototype

```
Ort::CustomOpConfigs::~CustomOpConfigs()
```

Явное объявление · строки 1404–1404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534065"></a>

## Ort::CustomOpConfigs::CustomOpConfigs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1405 · prototype

```
Ort::CustomOpConfigs::CustomOpConfigs(const CustomOpConfigs &)
```

Явное объявление · строки 1405–1405

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534066"></a>

## Ort::CustomOpConfigs::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1406 · prototype

```
CustomOpConfigs & Ort::CustomOpConfigs::operator =(const CustomOpConfigs &)
```

Явное объявление · строки 1406–1406

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-534067"></a>

## Ort::CustomOpConfigs::CustomOpConfigs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1407 · prototype

```
Ort::CustomOpConfigs::CustomOpConfigs(CustomOpConfigs && o)
```

Явное объявление · строки 1407–1407

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534068"></a>

## Ort::CustomOpConfigs::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1408 · prototype

```
CustomOpConfigs & Ort::CustomOpConfigs::operator =(CustomOpConfigs && o)
```

Явное объявление · строки 1408–1408

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-534069"></a>

## Ort::CustomOpConfigs::AddConfig

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1418 · prototype

```
CustomOpConfigs & Ort::CustomOpConfigs::AddConfig(const char * custom_op_name,const char * config_key,const char * config_value)
```

[Разбор связанной реализации](symbols-0535.md#sym-534737)

Комментарий исходника

```
\brief Adds a session configuration entry/value for a specific custom operator.

\param custom_op_name The name of the custom operator for which to add a configuration entry.
                      Must match the name returned by the CustomOp's GetName() method.
\param config_key The name of the configuration entry.
\param config_value The value of the configuration entry.
\return A reference to this object to enable call chaining.
```

<a id="sym-534070"></a>

## Ort::CustomOpConfigs::GetFlattenedConfigs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1428 · prototype

```
const std::unordered_map<std::string,std::string> & Ort::CustomOpConfigs::GetFlattenedConfigs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534738)

Комментарий исходника

```
\brief Returns a flattened map of custom operator configuration entries and their values.

The keys has been flattened to include both the custom operator name and the configuration entry key name.
For example, a prior call to AddConfig("my_op", "key", "value") corresponds to the flattened key/value pair
{"my_op.key", "value"}.

\return An unordered map of flattened configurations.
```

<a id="sym-534071"></a>

## Ort::detail::ConstSessionOptionsImpl::Clone

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1447 · prototype

```
SessionOptions Ort::detail::ConstSessionOptionsImpl::Clone() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534655)

<a id="sym-534072"></a>

## Ort::detail::ConstSessionOptionsImpl::GetConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1449 · prototype

```
std::string Ort::detail::ConstSessionOptionsImpl::GetConfigEntry(const char * config_key) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534656)

<a id="sym-534073"></a>

## Ort::detail::ConstSessionOptionsImpl::HasConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1450 · prototype

```
bool Ort::detail::ConstSessionOptionsImpl::HasConfigEntry(const char * config_key) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534657)

<a id="sym-534074"></a>

## Ort::detail::ConstSessionOptionsImpl::GetConfigEntryOrDefault

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1451 · prototype

```
std::string Ort::detail::ConstSessionOptionsImpl::GetConfigEntryOrDefault(const char * config_key,const std::string & def) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534658)

<a id="sym-534075"></a>

## Ort::detail::SessionOptionsImpl::SetIntraOpNumThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1459 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetIntraOpNumThreads(int intra_op_num_threads)
```

Реализация для этой записи пока не установлена.

<a id="sym-534076"></a>

## Ort::detail::SessionOptionsImpl::SetInterOpNumThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1460 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetInterOpNumThreads(int inter_op_num_threads)
```

Реализация для этой записи пока не установлена.

<a id="sym-534077"></a>

## Ort::detail::SessionOptionsImpl::SetGraphOptimizationLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1461 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetGraphOptimizationLevel(GraphOptimizationLevel graph_optimization_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-534078"></a>

## Ort::detail::SessionOptionsImpl::SetDeterministicCompute

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1462 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetDeterministicCompute(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-534079"></a>

## Ort::detail::SessionOptionsImpl::EnableCpuMemArena

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1464 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::EnableCpuMemArena()
```

Реализация для этой записи пока не установлена.

<a id="sym-534080"></a>

## Ort::detail::SessionOptionsImpl::DisableCpuMemArena

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1465 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::DisableCpuMemArena()
```

Реализация для этой записи пока не установлена.

<a id="sym-534081"></a>

## Ort::detail::SessionOptionsImpl::SetOptimizedModelFilePath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1467 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetOptimizedModelFilePath(const ORTCHAR_T * optimized_model_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-534082"></a>

## Ort::detail::SessionOptionsImpl::EnableProfiling

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1469 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::EnableProfiling(const ORTCHAR_T * profile_file_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-534083"></a>

## Ort::detail::SessionOptionsImpl::DisableProfiling

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1470 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::DisableProfiling()
```

Реализация для этой записи пока не установлена.

<a id="sym-534084"></a>

## Ort::detail::SessionOptionsImpl::EnableOrtCustomOps

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1472 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::EnableOrtCustomOps()
```

Реализация для этой записи пока не установлена.

<a id="sym-534085"></a>

## Ort::detail::SessionOptionsImpl::EnableMemPattern

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1474 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::EnableMemPattern()
```

Реализация для этой записи пока не установлена.

<a id="sym-534086"></a>

## Ort::detail::SessionOptionsImpl::DisableMemPattern

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1475 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::DisableMemPattern()
```

Реализация для этой записи пока не установлена.

<a id="sym-534087"></a>

## Ort::detail::SessionOptionsImpl::SetExecutionMode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1477 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetExecutionMode(ExecutionMode execution_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-534088"></a>

## Ort::detail::SessionOptionsImpl::SetLoadCancellationFlag

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1479 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetLoadCancellationFlag(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-534089"></a>

## Ort::detail::SessionOptionsImpl::SetLogId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1481 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetLogId(const char * logid)
```

Реализация для этой записи пока не установлена.

<a id="sym-534090"></a>

## Ort::detail::SessionOptionsImpl::SetLogSeverityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1482 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetLogSeverityLevel(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-534091"></a>

## Ort::detail::SessionOptionsImpl::Add

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1484 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::Add(OrtCustomOpDomain * custom_op_domain)
```

Реализация для этой записи пока не установлена.

<a id="sym-534092"></a>

## Ort::detail::SessionOptionsImpl::DisablePerSessionThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1486 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::DisablePerSessionThreads()
```

Реализация для этой записи пока не установлена.

<a id="sym-534093"></a>

## Ort::detail::SessionOptionsImpl::AddConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1488 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AddConfigEntry(const char * config_key,const char * config_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1577](symbols-0535.md#sym-534702)

<a id="sym-534094"></a>

## Ort::detail::SessionOptionsImpl::AddInitializer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1490 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AddInitializer(const char * name,const OrtValue * ort_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-534095"></a>

## Ort::detail::SessionOptionsImpl::AddExternalInitializers

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1491 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AddExternalInitializers(const std::vector<std::string> & names,const std::vector<Value> & ort_values)
```

Реализация для этой записи пока не установлена.

<a id="sym-534096"></a>

## Ort::detail::SessionOptionsImpl::AddExternalInitializersFromFilesInMemory

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1492 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AddExternalInitializersFromFilesInMemory(const std::vector<std::basic_string<ORTCHAR_T>> & external_initializer_file_names,const std::vector<char * > & external_initializer_file_buffer_array,const std::vector<size_t> & external_initializer_file_lengths)
```

Реализация для этой записи пока не установлена.

<a id="sym-534097"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CPU

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1496 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CPU(int use_arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-534098"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CUDA

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1497 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CUDA(const OrtCUDAProviderOptions & provider_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-534099"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CUDA_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1498 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CUDA_V2(const OrtCUDAProviderOptionsV2 & provider_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-534100"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_ROCM

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1499 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_ROCM(const OrtROCMProviderOptions & provider_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-534101"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_OpenVINO

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1500 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_OpenVINO(const OrtOpenVINOProviderOptions & provider_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-534102"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_OpenVINO_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1502 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_OpenVINO_V2(const std::unordered_map<std::string,std::string> & provider_options={})
```

Комментарий исходника

```
< Wraps OrtApi::SessionOptionsAppendExecutionProvider_OpenVINO_V2
```

<a id="sym-534103"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_TensorRT

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1503 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_TensorRT(const OrtTensorRTProviderOptions & provider_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-534104"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_TensorRT_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1504 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_TensorRT_V2(const OrtTensorRTProviderOptionsV2 & provider_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-534105"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_MIGraphX

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1505 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_MIGraphX(const OrtMIGraphXProviderOptions & provider_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-534106"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CANN

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1507 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CANN(const OrtCANNProviderOptions & provider_options)
```

Комментарий исходника

```
Wraps OrtApi::SessionOptionsAppendExecutionProvider_CANN
```

<a id="sym-534107"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_Dnnl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1509 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_Dnnl(const OrtDnnlProviderOptions & provider_options)
```

Комментарий исходника

```
Wraps OrtApi::SessionOptionsAppendExecutionProvider_Dnnl
```

<a id="sym-534108"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1511 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider(const std::string & provider_name,const std::unordered_map<std::string,std::string> & provider_options={})
```

Комментарий исходника

```
Wraps OrtApi::SessionOptionsAppendExecutionProvider. Currently supports QNN, SNPE and XNNPACK.
```

<a id="sym-534109"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1516 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_V2(Env & env,const std::vector<ConstEpDevice> & ep_devices,const KeyValuePairs & ep_options)
```

Комментарий исходника

```
Append EPs that have been registered previously with the OrtEnv.
Wraps OrtApi::SessionOptionsAppendExecutionProvider_V2
```

<a id="sym-534110"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1520 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_V2(Env & env,const std::vector<ConstEpDevice> & ep_devices,const std::unordered_map<std::string,std::string> & ep_options)
```

Комментарий исходника

```
Append EPs that have been registered previously with the OrtEnv.
Wraps OrtApi::SessionOptionsAppendExecutionProvider_V2
```

<a id="sym-534111"></a>

## Ort::detail::SessionOptionsImpl::SetEpSelectionPolicy

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1524 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetEpSelectionPolicy(OrtExecutionProviderDevicePolicy policy)
```

Комментарий исходника

```
Wraps OrtApi::SessionOptionsSetEpSelectionPolicy
```

<a id="sym-534112"></a>

## Ort::detail::SessionOptionsImpl::SetEpSelectionPolicy

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1527 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetEpSelectionPolicy(EpSelectionDelegate delegate,void * state=nullptr)
```

Комментарий исходника

```
Wraps OrtApi::SessionOptionsSetEpSelectionPolicyDelegate
```

<a id="sym-534113"></a>

## Ort::detail::SessionOptionsImpl::SetCustomCreateThreadFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1529 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetCustomCreateThreadFn(OrtCustomCreateThreadFn ort_custom_create_thread_fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-534114"></a>

## Ort::detail::SessionOptionsImpl::SetCustomThreadCreationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1530 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetCustomThreadCreationOptions(void * ort_custom_thread_creation_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-534115"></a>

## Ort::detail::SessionOptionsImpl::SetCustomJoinThreadFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1531 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::SetCustomJoinThreadFn(OrtCustomJoinThreadFn ort_custom_join_thread_fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-534116"></a>

## Ort::detail::SessionOptionsImpl::RegisterCustomOpsLibrary

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1536 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::RegisterCustomOpsLibrary(const ORTCHAR_T * library_name,const CustomOpConfigs & custom_op_configs={})
```

Комментарий исходника

```
< Registers the custom operator from the specified shared library via OrtApi::RegisterCustomOpsLibrary_V2.
< The custom operator configurations are optional. If provided, custom operator configs are set via
< OrtApi::AddSessionConfigEntry.
```

<a id="sym-534117"></a>

## Ort::detail::SessionOptionsImpl::RegisterCustomOpsUsingFunction

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1538 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::RegisterCustomOpsUsingFunction(const char * function_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-534118"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_VitisAI

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1541 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_VitisAI(const std::unordered_map<std::string,std::string> & provider_options={})
```

Комментарий исходника

```
< Wraps OrtApi::SessionOptionsAppendExecutionProvider_VitisAI
```

<a id="sym-534119"></a>

## Ort::detail::SessionOptionsImpl::AddFreeDimensionOverride

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1544 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AddFreeDimensionOverride(const char * dim_denotation,int64_t dim_value)
```

Комментарий исходника

```
< Wraps OrtApi::AddFreeDimensionOverride
```

<a id="sym-534120"></a>

## Ort::detail::SessionOptionsImpl::AddFreeDimensionOverrideByName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1547 · prototype

```
SessionOptionsImpl & Ort::detail::SessionOptionsImpl::AddFreeDimensionOverrideByName(const char * dim_name,int64_t dim_value)
```

Комментарий исходника

```
< Wraps OrtApi::AddFreeDimensionOverrideByName
```

<a id="sym-534121"></a>

## Ort::SessionOptions::SessionOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1558 · function

```
Ort::SessionOptions::SessionOptions(std::nullptr_t)
```

AST · строки 1558–1558

```
1558 Пустое тело функции.
```

<a id="sym-534122"></a>

## Ort::SessionOptions::SessionOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1559 · prototype

```
Ort::SessionOptions::SessionOptions()
```

[Разбор связанной реализации](symbols-0535.md#sym-534735)

<a id="sym-534123"></a>

## Ort::SessionOptions::SessionOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1560 · function

```
Ort::SessionOptions::SessionOptions(OrtSessionOptions * p)
```

AST · строки 1560–1560

```
1560 Инициализирует — : SessionOptionsImpl<OrtSessionOptions>{p}
1560 Пустое тело функции.
```

<a id="sym-534124"></a>

## Ort::SessionOptions::GetUnowned

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1561 · function

```
UnownedSessionOptions Ort::SessionOptions::GetUnowned() const
```

AST · строки 1561–1561

```
1561 Возвращает UnownedSessionOptions{this->p_}
```

<a id="sym-534125"></a>

## Ort::SessionOptions::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1562 · function

```
ConstSessionOptions Ort::SessionOptions::GetConst() const
```

AST · строки 1562–1562

```
1562 Возвращает ConstSessionOptions{this->p_}
```

<a id="sym-534126"></a>

## Ort::ModelCompilationOptions::ModelCompilationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1573 · function

```
Ort::ModelCompilationOptions::ModelCompilationOptions(std::nullptr_t)
```

AST · строки 1573–1573

```
1573 Пустое тело функции.
```

<a id="sym-534127"></a>

## Ort::ModelCompilationOptions::ModelCompilationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1575 · prototype

```
Ort::ModelCompilationOptions::ModelCompilationOptions(const Env & env,const SessionOptions & session_options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534641)

<a id="sym-534128"></a>

## Ort::ModelCompilationOptions::ModelCompilationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1576 · prototype

```
Ort::ModelCompilationOptions::ModelCompilationOptions(const Env & env,ConstSessionOptions session_options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534642)

<a id="sym-534129"></a>

## Ort::ModelCompilationOptions::SetInputModelPath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1578 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetInputModelPath(const ORTCHAR_T * input_model_path)
```

[Разбор связанной реализации](symbols-0535.md#sym-534644)

<a id="sym-534130"></a>

## Ort::ModelCompilationOptions::SetInputModelFromBuffer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1579 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetInputModelFromBuffer(const void * input_model_data,size_t input_model_data_size)
```

[Разбор связанной реализации](symbols-0535.md#sym-534645)

<a id="sym-534131"></a>

## Ort::ModelCompilationOptions::SetEpContextEmbedMode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1581 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetEpContextEmbedMode(bool embed_ep_context_in_model)
```

[Разбор связанной реализации](symbols-0535.md#sym-534652)

<a id="sym-534132"></a>

## Ort::ModelCompilationOptions::SetOutputModelPath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1582 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelPath(const ORTCHAR_T * output_model_path)
```

[Разбор связанной реализации](symbols-0535.md#sym-534646)

<a id="sym-534133"></a>

## Ort::ModelCompilationOptions::SetOutputModelExternalInitializersFile

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1583 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelExternalInitializersFile(const ORTCHAR_T * file_path,size_t initializer_size_threshold)
```

[Разбор связанной реализации](symbols-0535.md#sym-534648)

<a id="sym-534134"></a>

## Ort::ModelCompilationOptions::SetOutputModelGetInitializerLocationFunc

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1587 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelGetInitializerLocationFunc(OrtGetInitializerLocationFunc get_initializer_location_func,void * state)
```

[Разбор связанной реализации](symbols-0535.md#sym-534649)

Комментарий исходника

```
< Wraps OrtApi::ModelCompilationOptions_SetOutputModelGetInitializerLocationFunc
```

<a id="sym-534135"></a>

## Ort::ModelCompilationOptions::SetOutputModelBuffer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1591 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelBuffer(OrtAllocator * allocator,void ** output_model_buffer_ptr,size_t * output_model_buffer_size_ptr)
```

[Разбор связанной реализации](symbols-0535.md#sym-534650)

<a id="sym-534136"></a>

## Ort::ModelCompilationOptions::SetOutputModelWriteFunc

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1595 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelWriteFunc(OrtWriteBufferFunc write_func,void * state)
```

[Разбор связанной реализации](symbols-0535.md#sym-534651)

Комментарий исходника

```
< Wraps OrtApi::ModelCompilationOptions_SetOutputModelWriteFunc
```

<a id="sym-534137"></a>

## Ort::ModelCompilationOptions::SetEpContextBinaryInformation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1597 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetEpContextBinaryInformation(const ORTCHAR_T * output_directory,const ORTCHAR_T * model_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534647)

<a id="sym-534138"></a>

## Ort::ModelCompilationOptions::SetFlags

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1599 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetFlags(uint32_t flags)
```

[Разбор связанной реализации](symbols-0535.md#sym-534653)

<a id="sym-534139"></a>

## Ort::ModelCompilationOptions::SetGraphOptimizationLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1601 · prototype

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetGraphOptimizationLevel(GraphOptimizationLevel graph_optimization_level)
```

[Разбор связанной реализации](symbols-0535.md#sym-534654)

<a id="sym-534140"></a>

## Ort::CompileModel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1610 · prototype

```
Status Ort::CompileModel(const Env & env,const ModelCompilationOptions & model_compilation_options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534643)

Комментарий исходника

```
\brief Compiles an input model to generate a model with EPContext nodes that execute EP-specific kernels. Wraps OrtApi::CompileModels.

\param env: ORT environment object.
\param model_compilation_options: Compilation options for a model.
\return A Status indicating success or failure.
```

<a id="sym-534141"></a>

## Ort::ModelMetadata::ModelMetadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1619 · function

```
Ort::ModelMetadata::ModelMetadata(std::nullptr_t)
```

AST · строки 1619–1619

```
1619 Пустое тело функции.
```

<a id="sym-534142"></a>

## Ort::ModelMetadata::GetProducerNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1627 · prototype

```
AllocatedStringPtr Ort::ModelMetadata::GetProducerNameAllocated(OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534747)

Комментарий исходника

```
\brief Returns a copy of the producer name.

\param allocator to allocate memory for the copy of the name returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534143"></a>

## Ort::ModelMetadata::GetGraphNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1635 · prototype

```
AllocatedStringPtr Ort::ModelMetadata::GetGraphNameAllocated(OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534748)

Комментарий исходника

```
\brief Returns a copy of the graph name.

\param allocator to allocate memory for the copy of the name returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534144"></a>

## Ort::ModelMetadata::GetDomainAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1643 · prototype

```
AllocatedStringPtr Ort::ModelMetadata::GetDomainAllocated(OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534749)

Комментарий исходника

```
\brief Returns a copy of the domain name.

\param allocator to allocate memory for the copy of the name returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534145"></a>

## Ort::ModelMetadata::GetDescriptionAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1651 · prototype

```
AllocatedStringPtr Ort::ModelMetadata::GetDescriptionAllocated(OrtAllocator * allocator) const
```

Комментарий исходника

```
\brief Returns a copy of the description.

\param allocator to allocate memory for the copy of the string returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534146"></a>

## Ort::ModelMetadata::GetGraphDescriptionAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1659 · prototype

```
AllocatedStringPtr Ort::ModelMetadata::GetGraphDescriptionAllocated(OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534751)

Комментарий исходника

```
\brief Returns a copy of the graph description.

\param allocator to allocate memory for the copy of the string returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534147"></a>

## Ort::ModelMetadata::GetCustomMetadataMapKeysAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1667 · prototype

```
std::vector<AllocatedStringPtr> Ort::ModelMetadata::GetCustomMetadataMapKeysAllocated(OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534753)

Комментарий исходника

```
\brief Returns a vector of copies of the custom metadata keys.

\param allocator to allocate memory for the copy of the string returned
\return a instance std::vector of smart pointers that would deallocate the buffers when out of scope.
 The OrtAllocator instance must be valid at the point of memory release.
```

<a id="sym-534148"></a>

## Ort::ModelMetadata::LookupCustomMetadataMapAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1678 · prototype

```
AllocatedStringPtr Ort::ModelMetadata::LookupCustomMetadataMapAllocated(const char * key,OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534752)

Комментарий исходника

```
\brief Looks up a value by a key in the Custom Metadata map

\param key zero terminated string key to lookup
\param allocator to allocate memory for the copy of the string returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 maybe nullptr if key is not found.

 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534149"></a>

## Ort::ModelMetadata::GetVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1680 · prototype

```
int64_t Ort::ModelMetadata::GetVersion() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534755)

<a id="sym-534150"></a>

## Ort::detail::ConstSessionImpl::GetInputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1694 · prototype

```
size_t Ort::detail::ConstSessionImpl::GetInputCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534706)

<a id="sym-534151"></a>

## Ort::detail::ConstSessionImpl::GetOutputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1695 · prototype

```
size_t Ort::detail::ConstSessionImpl::GetOutputCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534707)

<a id="sym-534152"></a>

## Ort::detail::ConstSessionImpl::GetOverridableInitializerCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1696 · prototype

```
size_t Ort::detail::ConstSessionImpl::GetOverridableInitializerCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534708)

<a id="sym-534153"></a>

## Ort::detail::ConstSessionImpl::GetInputNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1698 · prototype

```
std::vector<std::string> Ort::detail::ConstSessionImpl::GetInputNames() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534709)

<a id="sym-534154"></a>

## Ort::detail::ConstSessionImpl::GetOutputNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1699 · prototype

```
std::vector<std::string> Ort::detail::ConstSessionImpl::GetOutputNames() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534710)

<a id="sym-534155"></a>

## Ort::detail::ConstSessionImpl::GetOverridableInitializerNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1700 · prototype

```
std::vector<std::string> Ort::detail::ConstSessionImpl::GetOverridableInitializerNames() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534711)

<a id="sym-534156"></a>

## Ort::detail::ConstSessionImpl::GetMemoryInfoForInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1702 · prototype

```
std::vector<ConstMemoryInfo> Ort::detail::ConstSessionImpl::GetMemoryInfoForInputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534712)

<a id="sym-534157"></a>

## Ort::detail::ConstSessionImpl::GetMemoryInfoForOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1703 · prototype

```
std::vector<ConstMemoryInfo> Ort::detail::ConstSessionImpl::GetMemoryInfoForOutputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534713)

<a id="sym-534158"></a>

## Ort::detail::ConstSessionImpl::GetEpDeviceForInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1704 · prototype

```
std::vector<ConstEpDevice> Ort::detail::ConstSessionImpl::GetEpDeviceForInputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534717)

<a id="sym-534159"></a>

## Ort::detail::ConstSessionImpl::GetEpDeviceForOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1705 · prototype

```
std::vector<ConstEpDevice> Ort::detail::ConstSessionImpl::GetEpDeviceForOutputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534718)

<a id="sym-534160"></a>

## Ort::detail::ConstSessionImpl::GetInputNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1714 · prototype

```
AllocatedStringPtr Ort::detail::ConstSessionImpl::GetInputNameAllocated(size_t index,OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534714)

Комментарий исходника

```
\brief Returns a copy of input name at the specified index.

\param index must less than the value returned by GetInputCount()
\param allocator to allocate memory for the copy of the name returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534161"></a>

## Ort::detail::ConstSessionImpl::GetOutputNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1723 · prototype

```
AllocatedStringPtr Ort::detail::ConstSessionImpl::GetOutputNameAllocated(size_t index,OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534715)

Комментарий исходника

```
\brief Returns a copy of output name at then specified index.

\param index must less than the value returned by GetOutputCount()
\param allocator to allocate memory for the copy of the name returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534162"></a>

## Ort::detail::ConstSessionImpl::GetOverridableInitializerNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1732 · prototype

```
AllocatedStringPtr Ort::detail::ConstSessionImpl::GetOverridableInitializerNameAllocated(size_t index,OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534716)

Комментарий исходника

```
\brief Returns a copy of the overridable initializer name at then specified index.

\param index must less than the value returned by GetOverridableInitializerCount()
\param allocator to allocate memory for the copy of the name returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534163"></a>

## Ort::detail::ConstSessionImpl::GetProfilingStartTimeNs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1734 · prototype

```
uint64_t Ort::detail::ConstSessionImpl::GetProfilingStartTimeNs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534719)

<a id="sym-534164"></a>

## Ort::detail::ConstSessionImpl::GetModelMetadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1735 · prototype

```
ModelMetadata Ort::detail::ConstSessionImpl::GetModelMetadata() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534720)

<a id="sym-534165"></a>

## Ort::detail::ConstSessionImpl::GetInputTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1737 · prototype

```
TypeInfo Ort::detail::ConstSessionImpl::GetInputTypeInfo(size_t index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534721)

<a id="sym-534166"></a>

## Ort::detail::ConstSessionImpl::GetOutputTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1738 · prototype

```
TypeInfo Ort::detail::ConstSessionImpl::GetOutputTypeInfo(size_t index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534722)

<a id="sym-534167"></a>

## Ort::detail::ConstSessionImpl::GetOverridableInitializerTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1739 · prototype

```
TypeInfo Ort::detail::ConstSessionImpl::GetOverridableInitializerTypeInfo(size_t index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534723)

<a id="sym-534168"></a>

## Ort::detail::ConstSessionImpl::GetOpset

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1741 · prototype

```
int Ort::detail::ConstSessionImpl::GetOpset(const std::string & domain) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534724)

<a id="sym-534169"></a>

## Ort::detail::ConstSessionImpl::GetInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1743 · prototype

```
std::vector<ValueInfo> Ort::detail::ConstSessionImpl::GetInputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534725)

<a id="sym-534170"></a>

## Ort::detail::ConstSessionImpl::GetOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1744 · prototype

```
std::vector<ValueInfo> Ort::detail::ConstSessionImpl::GetOutputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534726)

<a id="sym-534171"></a>

## Ort::detail::ConstSessionImpl::GetEpGraphAssignmentInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1750 · prototype

```
std::vector<ConstEpAssignedSubgraph> Ort::detail::ConstSessionImpl::GetEpGraphAssignmentInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534727)

Комментарий исходника

```
\brief Returns information on the subgraph/nodes assigned to execution providers in the session.

\return A list of ConstEpAssignedSubgraph instances.
```

<a id="sym-534172"></a>

## Ort::detail::SessionImpl::Run

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1775 · prototype

```
std::vector<Value> Ort::detail::SessionImpl::Run(const RunOptions & run_options,const char * const * input_names,const Value * input_values,size_t input_count,const char * const * output_names,size_t output_count)
```

[Разбор связанной реализации](symbols-0535.md#sym-534728)

Комментарий исходника

```
\brief Run the model returning results in an Ort allocated vector.

Wraps OrtApi::Run

The caller provides a list of inputs and a list of the desired outputs to return.

See the output logs for more information on warnings/errors that occur while processing the model.
Common errors are.. (TODO)

\param[in] run_options
\param[in] input_names Array of null terminated strings of length input_count that is the list of input names
\param[in] input_values Array of Value objects of length input_count that is the list of input values
\param[in] input_count Number of inputs (the size of the input_names & input_values arrays)
\param[in] output_names Array of C style strings of length output_count that is the list of output names
\param[in] output_count Number of outputs (the size of the output_names array)
\return A std::vector of Value objects that directly maps to the output_names array (eg. output_name[0] is the first entry of the returned vector)
```

<a id="sym-534173"></a>

## Ort::detail::SessionImpl::Run

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1781 · prototype

```
void Ort::detail::SessionImpl::Run(const RunOptions & run_options,const char * const * input_names,const Value * input_values,size_t input_count,const char * const * output_names,Value * output_values,size_t output_count)
```

[Разбор связанной реализации](symbols-0535.md#sym-534729)

Комментарий исходника

```
\brief Run the model returning results in user provided outputs
Same as Run(const RunOptions&, const char* const*, const Value*, size_t,const char* const*, size_t)
```

<a id="sym-534174"></a>

## Ort::detail::SessionImpl::Run

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1784 · prototype

```
void Ort::detail::SessionImpl::Run(const RunOptions & run_options,const IoBinding &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534730)

<a id="sym-534175"></a>

## Ort::detail::SessionImpl::RunAsync

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1805 · prototype

```
void Ort::detail::SessionImpl::RunAsync(const RunOptions & run_options,const char * const * input_names,const Value * input_values,size_t input_count,const char * const * output_names,Value * output_values,size_t output_count,RunAsyncCallbackFn callback,void * user_data)
```

[Разбор связанной реализации](symbols-0535.md#sym-534731)

Комментарий исходника

```
\brief Run the model asynchronously in a thread owned by intra op thread pool

Wraps OrtApi::RunAsync

\param[in] run_options
\param[in] input_names Array of null terminated UTF8 encoded strings of the input names
\param[in] input_values Array of Value objects of length input_count
\param[in] input_count Number of elements in the input_names and inputs arrays
\param[in] output_names Array of null terminated UTF8 encoded strings of the output names
\param[out] output_values Array of provided Values to be filled with outputs.
            On calling RunAsync, output_values[i] could either be initialized by a null pointer or a preallocated OrtValue*.
            Later, on invoking the callback, each output_values[i] of null will be filled with an OrtValue* allocated by onnxruntime.
            Then, an OrtValue** pointer will be casted from output_values, and pass to the callback.
            NOTE: it is customer's duty to finally release output_values and each of its member,
            regardless of whether the member (Ort::Value) is allocated by onnxruntime or preallocated by the customer.
\param[in] output_count Number of elements in the output_names and outputs array
\param[in] callback Callback function on model run completion
\param[in] user_data User data that pass back to the callback
```

<a id="sym-534176"></a>

## Ort::detail::SessionImpl::EndProfilingAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1814 · prototype

```
AllocatedStringPtr Ort::detail::SessionImpl::EndProfilingAllocated(OrtAllocator * allocator)
```

[Разбор связанной реализации](symbols-0535.md#sym-534732)

Комментарий исходника

```
\brief End profiling and return a copy of the profiling file name.

\param allocator to allocate memory for the copy of the string returned
\return a instance of smart pointer that would deallocate the buffer when out of scope.
 The OrtAllocator instances must be valid at the point of memory release.
```

<a id="sym-534177"></a>

## Ort::detail::SessionImpl::SetEpDynamicOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1827 · prototype

```
void Ort::detail::SessionImpl::SetEpDynamicOptions(const char * const * keys,const char * const * values,size_t kv_len)
```

[Разбор связанной реализации](symbols-0535.md#sym-534733)

Комментарий исходника

```
\brief Set DynamicOptions for EPs (Execution Providers)

Wraps OrtApi::SetEpDynamicOptions

Valid options can be found in `include\onnxruntime\core\session\onnxruntime_session_options_config_keys.h`
Look for `kOrtEpDynamicOptions`

\param[in] keys Array of null terminated UTF8 encoded strings of EP dynamic option keys
\param[in] values Array of null terminated UTF8 encoded string of EP dynamic option values
\param[in] kv_len Number of elements in the keys and values arrays
```

<a id="sym-534178"></a>

## Ort::detail::SessionImpl::FinalizeModelEditorSession

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1829 · prototype

```
void Ort::detail::SessionImpl::FinalizeModelEditorSession(const Model & model,const SessionOptions & options,OrtPrepackedWeightsContainer * prepacked_weights_container=nullptr)
```

[Разбор связанной реализации](symbols-0535.md#sym-534734)

<a id="sym-534179"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1843 · function

```
Ort::Session::Session(std::nullptr_t)
```

AST · строки 1843–1843

```
1843 Пустое тело функции.
```

<a id="sym-534180"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1844 · function

```
Ort::Session::Session(OrtSession * p)
```

AST · строки 1844–1844

```
1844 Инициализирует — : SessionImpl{p}
1844 Пустое тело функции.
```

<a id="sym-534181"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1846 · prototype

```
Ort::Session::Session(const Env & env,const ORTCHAR_T * model_path,const SessionOptions & options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534739)

<a id="sym-534182"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1849 · prototype

```
Ort::Session::Session(const Env & env,const ORTCHAR_T * model_path,const SessionOptions & options,OrtPrepackedWeightsContainer * prepacked_weights_container)
```

[Разбор связанной реализации](symbols-0535.md#sym-534740)

Комментарий исходника

```
Wraps OrtApi::CreateSessionWithPrepackedWeightsContainer
```

<a id="sym-534183"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1853 · prototype

```
Ort::Session::Session(const Env & env,const void * model_data,size_t model_data_length,const SessionOptions & options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534741)

Комментарий исходника

```
Wraps OrtApi::CreateSessionFromArray
```

<a id="sym-534184"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1856 · prototype

```
Ort::Session::Session(const Env & env,const void * model_data,size_t model_data_length,const SessionOptions & options,OrtPrepackedWeightsContainer * prepacked_weights_container)
```

[Разбор связанной реализации](symbols-0535.md#sym-534742)

Комментарий исходника

```
Wraps OrtApi::CreateSessionFromArrayWithPrepackedWeightsContainer
```

<a id="sym-534185"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1861 · prototype

```
Ort::Session::Session(const Env & env,const Model & model,const SessionOptions & options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534743)

Комментарий исходника

```
Wraps OrtModelEditorApi::CreateSessionFromModel
```

<a id="sym-534186"></a>

## Ort::Session::CreateModelEditorSession

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1864 · prototype

```
Session Ort::Session::CreateModelEditorSession(const Env & env,const ORTCHAR_T * model_path,const SessionOptions & options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534744)

Комментарий исходника

```
Wraps OrtModelEditorApi::CreateModelEditorSession
```

<a id="sym-534187"></a>

## Ort::Session::CreateModelEditorSession

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1867 · prototype

```
Session Ort::Session::CreateModelEditorSession(const Env & env,const void * model_data,size_t model_data_length,const SessionOptions & options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534745)

Комментарий исходника

```
Wraps OrtModelEditorApi::CreateModelEditorSession
```

<a id="sym-534188"></a>

## Ort::Session::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1871 · function

```
ConstSession Ort::Session::GetConst() const
```

AST · строки 1871–1871

```
1871 Возвращает ConstSession{this->p_}
```

<a id="sym-534189"></a>

## Ort::Session::GetUnowned

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1872 · function

```
UnownedSession Ort::Session::GetUnowned() const
```

AST · строки 1872–1872

```
1872 Возвращает UnownedSession{this->p_}
```

<a id="sym-534190"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetElementType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1881 · prototype

```
ONNXTensorElementDataType Ort::detail::TensorTypeAndShapeInfoImpl::GetElementType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534763)

<a id="sym-534191"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetElementCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1882 · prototype

```
size_t Ort::detail::TensorTypeAndShapeInfoImpl::GetElementCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534764)

<a id="sym-534192"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetDimensionsCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1884 · prototype

```
size_t Ort::detail::TensorTypeAndShapeInfoImpl::GetDimensionsCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534766)

<a id="sym-534193"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetDimensions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1890 · prototype

```
void Ort::detail::TensorTypeAndShapeInfoImpl::GetDimensions(int64_t * values,size_t values_count) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534767)

Комментарий исходника

```
\deprecated use GetShape() returning std::vector
[[deprecated]]
This interface is unsafe to use
```

<a id="sym-534194"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetSymbolicDimensions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1892 · prototype

```
void Ort::detail::TensorTypeAndShapeInfoImpl::GetSymbolicDimensions(const char ** values,size_t values_count) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534768)

<a id="sym-534195"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetSymbolicDimensions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1893 · prototype

```
std::vector<const char * > Ort::detail::TensorTypeAndShapeInfoImpl::GetSymbolicDimensions() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534769)

<a id="sym-534196"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::HasShape

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1895 · prototype

```
bool Ort::detail::TensorTypeAndShapeInfoImpl::HasShape() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534765)

<a id="sym-534197"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetShape

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1896 · prototype

```
std::vector<int64_t> Ort::detail::TensorTypeAndShapeInfoImpl::GetShape() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534770)

<a id="sym-534198"></a>

## Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1911 · function

```
Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo(std::nullptr_t)
```

AST · строки 1911–1911

```
1911 Пустое тело функции.
```

<a id="sym-534199"></a>

## Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1913 · function

```
Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo(OrtTensorTypeAndShapeInfo * p)
```

AST · строки 1913–1913

```
1913 Инициализирует — : TensorTypeAndShapeInfoImpl{p}
1913 Пустое тело функции.
```

<a id="sym-534200"></a>

## Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1918 · prototype

```
Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo(ONNXTensorElementDataType element_type,const std::vector<int64_t> & dims,const std::vector<std::string> * symbolic_dims=nullptr)
```

[Разбор связанной реализации](symbols-0535.md#sym-534756)

Комментарий исходника

```
Create a TensorTypeAndShapeInfo object with the specified element type and dimensions
symbolic_dims are optional, but should be 1:1 with dims.
The value in symbolic_dims will be used for all entries in dims that are -1.
```

<a id="sym-534201"></a>

## Ort::TensorTypeAndShapeInfo::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1922 · function

```
ConstTensorTypeAndShapeInfo Ort::TensorTypeAndShapeInfo::GetConst() const
```

AST · строки 1922–1922

```
1922 Возвращает ConstTensorTypeAndShapeInfo{this->p_}
```

<a id="sym-534202"></a>

## Ort::detail::SequenceTypeInfoImpl::GetSequenceElementType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1930 · prototype

```
TypeInfo Ort::detail::SequenceTypeInfoImpl::GetSequenceElementType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534775)

<a id="sym-534203"></a>

## Ort::SequenceTypeInfo::SequenceTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1944 · function

```
Ort::SequenceTypeInfo::SequenceTypeInfo(std::nullptr_t)
```

AST · строки 1944–1944

```
1944 Пустое тело функции.
```

<a id="sym-534204"></a>

## Ort::SequenceTypeInfo::SequenceTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1945 · function

```
Ort::SequenceTypeInfo::SequenceTypeInfo(OrtSequenceTypeInfo * p)
```

AST · строки 1945–1945

```
1945 Инициализирует — : SequenceTypeInfoImpl<OrtSequenceTypeInfo>{p}
1945 Пустое тело функции.
```

<a id="sym-534205"></a>

## Ort::SequenceTypeInfo::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1946 · function

```
ConstSequenceTypeInfo Ort::SequenceTypeInfo::GetConst() const
```

AST · строки 1946–1946

```
1946 Возвращает ConstSequenceTypeInfo{this->p_}
```

<a id="sym-534206"></a>

## Ort::detail::OptionalTypeInfoImpl::GetOptionalElementType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1954 · prototype

```
TypeInfo Ort::detail::OptionalTypeInfoImpl::GetOptionalElementType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534776)

<a id="sym-534207"></a>

## Ort::detail::MapTypeInfoImpl::GetMapKeyType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1967 · prototype

```
ONNXTensorElementDataType Ort::detail::MapTypeInfoImpl::GetMapKeyType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534777)

<a id="sym-534208"></a>

## Ort::detail::MapTypeInfoImpl::GetMapValueType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1968 · prototype

```
TypeInfo Ort::detail::MapTypeInfoImpl::GetMapValueType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534778)

<a id="sym-534209"></a>

## Ort::MapTypeInfo::MapTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1982 · function

```
Ort::MapTypeInfo::MapTypeInfo(std::nullptr_t)
```

AST · строки 1982–1982

```
1982 Пустое тело функции.
```

<a id="sym-534210"></a>

## Ort::MapTypeInfo::MapTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1983 · function

```
Ort::MapTypeInfo::MapTypeInfo(OrtMapTypeInfo * p)
```

AST · строки 1983–1983

```
1983 Инициализирует — : MapTypeInfoImpl<OrtMapTypeInfo>{p}
1983 Пустое тело функции.
```

<a id="sym-534211"></a>

## Ort::MapTypeInfo::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1984 · function

```
ConstMapTypeInfo Ort::MapTypeInfo::GetConst() const
```

AST · строки 1984–1984

```
1984 Возвращает ConstMapTypeInfo{this->p_}
```

<a id="sym-534212"></a>

## Ort::detail::TypeInfoImpl::GetTensorTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1993 · prototype

```
ConstTensorTypeAndShapeInfo Ort::detail::TypeInfoImpl::GetTensorTypeAndShapeInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534771)

<a id="sym-534213"></a>

## Ort::detail::TypeInfoImpl::GetSequenceTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1994 · prototype

```
ConstSequenceTypeInfo Ort::detail::TypeInfoImpl::GetSequenceTypeInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534772)

<a id="sym-534214"></a>

## Ort::detail::TypeInfoImpl::GetMapTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1995 · prototype

```
ConstMapTypeInfo Ort::detail::TypeInfoImpl::GetMapTypeInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534773)

<a id="sym-534215"></a>

## Ort::detail::TypeInfoImpl::GetOptionalTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1996 · prototype

```
ConstOptionalTypeInfo Ort::detail::TypeInfoImpl::GetOptionalTypeInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534779)

<a id="sym-534216"></a>

## Ort::detail::TypeInfoImpl::GetONNXType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1998 · prototype

```
ONNXType Ort::detail::TypeInfoImpl::GetONNXType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534774)

<a id="sym-534217"></a>

## Ort::TypeInfo::TypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2017 · function

```
Ort::TypeInfo::TypeInfo(std::nullptr_t)
```

AST · строки 2017–2017

```
2017 Пустое тело функции.
```

<a id="sym-534218"></a>

## Ort::TypeInfo::TypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2018 · function

```
Ort::TypeInfo::TypeInfo(OrtTypeInfo * p)
```

AST · строки 2018–2018

```
2018 Инициализирует — : TypeInfoImpl<OrtTypeInfo>{p}
2018 Пустое тело функции.
```

<a id="sym-534219"></a>

## Ort::TypeInfo::CreateTensorInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2021 · prototype

```
TypeInfo Ort::TypeInfo::CreateTensorInfo(ConstTensorTypeAndShapeInfo tensor_info)
```

[Разбор связанной реализации](symbols-0535.md#sym-534758)

<a id="sym-534220"></a>

## Ort::TypeInfo::CreateSparseTensorInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2022 · prototype

```
TypeInfo Ort::TypeInfo::CreateSparseTensorInfo(ConstTensorTypeAndShapeInfo sparse_tensor_info)
```

[Разбор связанной реализации](symbols-0535.md#sym-534759)

<a id="sym-534221"></a>

## Ort::TypeInfo::CreateSequenceTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2023 · prototype

```
TypeInfo Ort::TypeInfo::CreateSequenceTypeInfo(ConstTypeInfo sequence_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534760)

<a id="sym-534222"></a>

## Ort::TypeInfo::CreateMapTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2024 · prototype

```
TypeInfo Ort::TypeInfo::CreateMapTypeInfo(ONNXTensorElementDataType key_type,ConstTypeInfo value_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534761)

<a id="sym-534223"></a>

## Ort::TypeInfo::CreateOptionalTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2025 · prototype

```
TypeInfo Ort::TypeInfo::CreateOptionalTypeInfo(ConstTypeInfo contained_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534762)

<a id="sym-534224"></a>

## Ort::TypeInfo::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2028 · function

```
ConstTypeInfo Ort::TypeInfo::GetConst() const
```

AST · строки 2028–2028

```
2028 Возвращает ConstTypeInfo{this->p_}
```

<a id="sym-534225"></a>

## Ort::detail::ConstValueImpl::GetOpaqueData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2065 · prototype

```
void Ort::detail::ConstValueImpl::GetOpaqueData(const char * domain,const char * type_name,R &) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534780)

Комментарий исходника

```
<summary>
Obtains a pointer to a user defined data for experimental purposes
</summary>
```

<a id="sym-534226"></a>

## Ort::detail::ConstValueImpl::IsTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2067 · prototype

```
bool Ort::detail::ConstValueImpl::IsTensor() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534781)

<a id="sym-534227"></a>

## Ort::detail::ConstValueImpl::HasValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2068 · prototype

```
bool Ort::detail::ConstValueImpl::HasValue() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534782)

<a id="sym-534228"></a>

## Ort::detail::ConstValueImpl::GetCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2070 · prototype

```
size_t Ort::detail::ConstValueImpl::GetCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534783)

<a id="sym-534229"></a>

## Ort::detail::ConstValueImpl::GetValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2071 · prototype

```
Value Ort::detail::ConstValueImpl::GetValue(int index,OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534784)

<a id="sym-534230"></a>

## Ort::detail::ConstValueImpl::GetStringTensorDataLength

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2079 · prototype

```
size_t Ort::detail::ConstValueImpl::GetStringTensorDataLength() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534785)

Комментарий исходника

```
<summary>
This API returns a full length of string data contained within either a tensor or a sparse Tensor.
For sparse tensor it returns a full length of stored non-empty strings (values). The API is useful
for allocating necessary memory and calling GetStringTensorContent().
</summary>
<returns>total length of UTF-8 encoded bytes contained. No zero terminators counted.</returns>
```

<a id="sym-534231"></a>

## Ort::detail::ConstValueImpl::GetStringTensorContent

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2095 · prototype

```
void Ort::detail::ConstValueImpl::GetStringTensorContent(void * buffer,size_t buffer_length,size_t * offsets,size_t offsets_count) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534795)

Комментарий исходника

```
<summary>
The API copies all of the UTF-8 encoded string data contained within a tensor or a sparse tensor
into a supplied buffer. Use GetStringTensorDataLength() to find out the length of the buffer to allocate.
The user must also allocate offsets buffer with the number of entries equal to that of the contained
strings.

Strings are always assumed to be on CPU, no X-device copy.
</summary>
<param name="buffer">user allocated buffer</param>
<param name="buffer_length">length in bytes of the allocated buffer</param>
<param name="offsets">a pointer to the offsets user allocated buffer</param>
<param name="offsets_count">count of offsets, must be equal to the number of strings contained.
that can be obtained from the shape of the tensor or from GetSparseTensorValuesTypeAndShapeInfo()
for sparse tensors</param>
```

<a id="sym-534232"></a>

## Ort::detail::ConstValueImpl::GetTensorData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2104 · prototype

```
const R * Ort::detail::ConstValueImpl::GetTensorData() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534788)

Комментарий исходника

```
<summary>
Returns a const typed pointer to the tensor contained data.
No type checking is performed, the caller must ensure the type matches the tensor type.
</summary>
<typeparam name="T"></typeparam>
<returns>const pointer to data, no copies made</returns>
```

<a id="sym-534233"></a>

## Ort::detail::ConstValueImpl::GetTensorRawData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2110 · prototype

```
const void * Ort::detail::ConstValueImpl::GetTensorRawData() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534789)

Комментарий исходника

```
<summary>
Returns a non-typed pointer to a tensor contained data.
</summary>
<returns>const pointer to data, no copies made</returns>
```

<a id="sym-534234"></a>

## Ort::detail::ConstValueImpl::GetTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2118 · prototype

```
TypeInfo Ort::detail::ConstValueImpl::GetTypeInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534790)

Комментарий исходника

```
<summary>
The API returns type information for data contained in a tensor. For sparse
tensors it returns type information for contained non-zero values.
It returns dense shape for sparse tensors.
</summary>
<returns>TypeInfo</returns>
```

<a id="sym-534235"></a>

## Ort::detail::ConstValueImpl::GetTensorTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2126 · prototype

```
TensorTypeAndShapeInfo Ort::detail::ConstValueImpl::GetTensorTypeAndShapeInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534791)

Комментарий исходника

```
<summary>
The API returns type information for data contained in a tensor. For sparse
tensors it returns type information for contained non-zero values.
It returns dense shape for sparse tensors.
</summary>
<returns>TensorTypeAndShapeInfo</returns>
```

<a id="sym-534236"></a>

## Ort::detail::ConstValueImpl::GetTensorMemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2132 · prototype

```
ConstMemoryInfo Ort::detail::ConstValueImpl::GetTensorMemoryInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534792)

Комментарий исходника

```
<summary>
This API returns information about the memory allocation used to hold data.
</summary>
<returns>Non owning instance of MemoryInfo</returns>
```

<a id="sym-534237"></a>

## Ort::detail::ConstValueImpl::GetStringTensorElement

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2142 · prototype

```
void Ort::detail::ConstValueImpl::GetStringTensorElement(size_t buffer_length,size_t element_index,void * buffer) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534793)

Комментарий исходника

```
<summary>
The API copies UTF-8 encoded bytes for the requested string element
contained within a tensor or a sparse tensor into a provided buffer.
Use GetStringTensorElementLength() to obtain the length of the buffer to allocate.
</summary>
<param name="buffer_length"></param>
<param name="element_index"></param>
<param name="buffer"></param>
```

<a id="sym-534238"></a>

## Ort::detail::ConstValueImpl::GetStringTensorElement

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2150 · prototype

```
std::string Ort::detail::ConstValueImpl::GetStringTensorElement(size_t element_index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534794)

Комментарий исходника

```
<summary>
Returns string tensor UTF-8 encoded string element.
Use of this API is recommended over GetStringTensorElement() that takes void* buffer pointer.
</summary>
<param name="element_index"></param>
<returns>std::string</returns>
```

<a id="sym-534239"></a>

## Ort::detail::ConstValueImpl::GetStringTensorElementLength

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2158 · prototype

```
size_t Ort::detail::ConstValueImpl::GetStringTensorElementLength(size_t element_index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534786)

Комментарий исходника

```
<summary>
The API returns a byte length of UTF-8 encoded string element
contained in either a tensor or a spare tensor values.
</summary>
<param name="element_index"></param>
<returns>byte length for the specified string element</returns>
```

<a id="sym-534240"></a>

## Ort::detail::ConstValueImpl::GetTensorSizeInBytes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2166 · prototype

```
size_t Ort::detail::ConstValueImpl::GetTensorSizeInBytes() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534787)

Комментарий исходника

```
<summary>
Returns the total size of the tensor data in bytes. Throws an exception if the OrtValue
does not contain a tensor or if it contains a tensor that contains strings.
For numeric tensors, this is sizeof(element_type) * total_element_count.
</summary>
<returns>The total size of the tensor data in bytes</returns>
```

<a id="sym-534241"></a>

## Ort::detail::ConstValueImpl::GetSparseFormat

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2175 · prototype

```
OrtSparseFormat Ort::detail::ConstValueImpl::GetSparseFormat() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534796)

Комментарий исходника

```
<summary>
The API returns the sparse data format this OrtValue holds in a sparse tensor.
If the sparse tensor was not fully constructed, i.e. Use*() or Fill*() API were not used
the value returned is ORT_SPARSE_UNDEFINED.
</summary>
<returns>Format enum</returns>
```

<a id="sym-534242"></a>

## Ort::detail::ConstValueImpl::GetSparseTensorValuesTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2182 · prototype

```
TensorTypeAndShapeInfo Ort::detail::ConstValueImpl::GetSparseTensorValuesTypeAndShapeInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534797)

Комментарий исходника

```
<summary>
The API returns type and shape information for stored non-zero values of the
sparse tensor. Use GetSparseTensorValues() to obtain values buffer pointer.
</summary>
<returns>TensorTypeAndShapeInfo values information</returns>
```

<a id="sym-534243"></a>

## Ort::detail::ConstValueImpl::GetSparseTensorIndicesTypeShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2191 · prototype

```
TensorTypeAndShapeInfo Ort::detail::ConstValueImpl::GetSparseTensorIndicesTypeShapeInfo(OrtSparseIndicesFormat format) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534798)

Комментарий исходника

```
<summary>
The API returns type and shape information for the specified indices. Each supported
indices have their own enum values even if a give format has more than one kind of indices.
Use GetSparseTensorIndicesData() to obtain pointer to indices buffer.
</summary>
<param name="format">enum requested</param>
<returns>type and shape information</returns>
```

<a id="sym-534244"></a>

## Ort::detail::ConstValueImpl::GetSparseTensorIndicesData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2203 · prototype

```
const R * Ort::detail::ConstValueImpl::GetSparseTensorIndicesData(OrtSparseIndicesFormat indices_format,size_t & num_indices) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534799)

Комментарий исходника

```
<summary>
The API retrieves a pointer to the internal indices buffer. The API merely performs
a convenience data type casting on the return type pointer. Make sure you are requesting
the right type, use GetSparseTensorIndicesTypeShapeInfo();
</summary>
<typeparam name="T">type to cast to</typeparam>
<param name="indices_format">requested indices kind</param>
<param name="num_indices">number of indices entries</param>
<returns>Pinter to the internal sparse tensor buffer containing indices. Do not free this pointer.</returns>
```

<a id="sym-534245"></a>

## Ort::detail::ConstValueImpl::IsSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2209 · prototype

```
bool Ort::detail::ConstValueImpl::IsSparseTensor() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534800)

Комментарий исходника

```
<summary>
Returns true if the OrtValue contains a sparse tensor
</summary>
<returns></returns>
```

<a id="sym-534246"></a>

## Ort::detail::ConstValueImpl::GetSparseTensorValues

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2220 · prototype

```
const R * Ort::detail::ConstValueImpl::GetSparseTensorValues() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534801)

Комментарий исходника

```
<summary>
The API returns a pointer to an internal buffer of the sparse tensor
containing non-zero values. The API merely does casting. Make sure you
are requesting the right data type by calling GetSparseTensorValuesTypeAndShapeInfo()
first.
</summary>
<typeparam name="T">numeric data types only. Use GetStringTensor*() to retrieve strings.</typeparam>
<returns>a pointer to the internal values buffer. Do not free this pointer.</returns>
```

<a id="sym-534247"></a>

## Ort::detail::ConstValueImpl::GetTensorElementTypeAndShapeDataReference

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2235 · prototype

```
void Ort::detail::ConstValueImpl::GetTensorElementTypeAndShapeDataReference(ONNXTensorElementDataType & elem_type,Shape & shape) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534802)

Комментарий исходника

```
<summary>
Returns the tensor's element type and a reference to the tensor's internal shape data. The shape data is owned
by the Ort::Value and becomes invalid when the Ort::Value is destroyed or if the underlying shape data is
updated or reallocated.

For a scalar, shape.shape is nullptr and shape.shape_len is 0.

Wraps OrtApi::GetTensorElementTypeAndShapeDataReference.
</summary>
<param name="elem_type">Output parameter set to the element's data type.</param>
<param name="shape">Output parameter set to the OrtValue instance's shape data and number of elements.</param>
```

<a id="sym-534248"></a>

## Ort::detail::ValueImpl::GetTensorMutableData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2249 · prototype

```
R * Ort::detail::ValueImpl::GetTensorMutableData()
```

[Разбор связанной реализации](symbols-0535.md#sym-534807)

Комментарий исходника

```
<summary>
Returns a non-const typed pointer to an OrtValue/Tensor contained buffer
No type checking is performed, the caller must ensure the type matches the tensor type.
</summary>
<returns>non-const pointer to data, no copies made</returns>
```

<a id="sym-534249"></a>

## Ort::detail::ValueImpl::GetTensorMutableRawData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2255 · prototype

```
void * Ort::detail::ValueImpl::GetTensorMutableRawData()
```

[Разбор связанной реализации](symbols-0535.md#sym-534806)

Комментарий исходника

```
<summary>
Returns a non-typed non-const pointer to a tensor contained data.
</summary>
<returns>pointer to data, no copies made</returns>
```

<a id="sym-534250"></a>

## Ort::detail::ValueImpl::At

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2265 · prototype

```
R & Ort::detail::ValueImpl::At(const std::vector<int64_t> & location)
```

[Разбор связанной реализации](symbols-0535.md#sym-534808)

Комментарий исходника

```
<summary>
Obtain a reference to an element of data at the location specified
by the vector of dims.
</summary>
<typeparam name="R"></typeparam>
<param name="location">[in] expressed by a vector of dimensions offsets</param>
<returns></returns>
```

<a id="sym-534251"></a>

## Ort::detail::ValueImpl::FillStringTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2272 · prototype

```
void Ort::detail::ValueImpl::FillStringTensor(const char * const * s,size_t s_len)
```

[Разбор связанной реализации](symbols-0535.md#sym-534803)

Комментарий исходника

```
<summary>
Set all strings at once in a string tensor
</summary>
<param name="s">[in] An array of strings. Each string in this array must be null terminated.</param>
<param name="s_len">[in] Count of strings in s (Must match the size of \p value's tensor shape)</param>
```

<a id="sym-534252"></a>

## Ort::detail::ValueImpl::FillStringTensorElement

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2279 · prototype

```
void Ort::detail::ValueImpl::FillStringTensorElement(const char * s,size_t index)
```

[Разбор связанной реализации](symbols-0535.md#sym-534804)

Комментарий исходника

```
<summary>
Set a single string in a string tensor
</summary>
<param name="s">[in] A null terminated UTF-8 encoded string</param>
<param name="index">[in] Index of the string in the tensor to set</param>
```

<a id="sym-534253"></a>

## Ort::detail::ValueImpl::GetResizedStringTensorElementBuffer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2293 · prototype

```
char * Ort::detail::ValueImpl::GetResizedStringTensorElementBuffer(size_t index,size_t buffer_length)
```

[Разбор связанной реализации](symbols-0535.md#sym-534805)

Комментарий исходника

```
<summary>
Allocate if necessary and obtain a pointer to a UTF-8
encoded string element buffer indexed by the flat element index,
of the specified length.

This API is for advanced usage. It avoids a need to construct
an auxiliary array of string pointers, and allows to write data directly
(do not zero terminate).
</summary>
<param name="index"></param>
<param name="buffer_length"></param>
<returns>a pointer to a writable buffer</returns>
```

<a id="sym-534254"></a>

## Ort::detail::ValueImpl::UseCooIndices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2304 · prototype

```
void Ort::detail::ValueImpl::UseCooIndices(int64_t * indices_data,size_t indices_num)
```

[Разбор связанной реализации](symbols-0535.md#sym-534809)

Комментарий исходника

```
<summary>
Supplies COO format specific indices and marks the contained sparse tensor as being a COO format tensor.
Values are supplied with a CreateSparseTensor() API. The supplied indices are not copied and the user
allocated buffers lifespan must eclipse that of the OrtValue.
The location of the indices is assumed to be the same as specified by OrtMemoryInfo argument at the creation time.
</summary>
<param name="indices_data">pointer to the user allocated buffer with indices. Use nullptr for fully sparse tensors.</param>
<param name="indices_num">number of indices entries. Use 0 for fully sparse tensors</param>
```

<a id="sym-534255"></a>

## Ort::detail::ValueImpl::UseCsrIndices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2316 · prototype

```
void Ort::detail::ValueImpl::UseCsrIndices(int64_t * inner_data,size_t inner_num,int64_t * outer_data,size_t outer_num)
```

[Разбор связанной реализации](symbols-0535.md#sym-534810)

Комментарий исходника

```
<summary>
Supplies CSR format specific indices and marks the contained sparse tensor as being a CSR format tensor.
Values are supplied with a CreateSparseTensor() API. The supplied indices are not copied and the user
allocated buffers lifespan must eclipse that of the OrtValue.
The location of the indices is assumed to be the same as specified by OrtMemoryInfo argument at the creation time.
</summary>
<param name="inner_data">pointer to the user allocated buffer with inner indices or nullptr for fully sparse tensors</param>
<param name="inner_num">number of csr inner indices or 0 for fully sparse tensors</param>
<param name="outer_data">pointer to the user allocated buffer with outer indices or nullptr for fully sparse tensors</param>
<param name="outer_num">number of csr outer indices or 0 for fully sparse tensors</param>
```

<a id="sym-534256"></a>

## Ort::detail::ValueImpl::UseBlockSparseIndices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2326 · prototype

```
void Ort::detail::ValueImpl::UseBlockSparseIndices(const Shape & indices_shape,int32_t * indices_data)
```

[Разбор связанной реализации](symbols-0535.md#sym-534811)

Комментарий исходника

```
<summary>
Supplies BlockSparse format specific indices and marks the contained sparse tensor as being a BlockSparse format tensor.
Values are supplied with a CreateSparseTensor() API. The supplied indices are not copied and the user
allocated buffers lifespan must eclipse that of the OrtValue.
The location of the indices is assumed to be the same as specified by OrtMemoryInfo argument at the creation time.
</summary>
<param name="indices_shape">indices shape or a {0} for fully sparse</param>
<param name="indices_data">user allocated buffer with indices or nullptr for fully spare tensors</param>
```

<a id="sym-534257"></a>

## Ort::detail::ValueImpl::FillSparseTensorCoo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2337 · prototype

```
void Ort::detail::ValueImpl::FillSparseTensorCoo(const OrtMemoryInfo * data_mem_info,const OrtSparseValuesParam & values_param,const int64_t * indices_data,size_t indices_num)
```

[Разбор связанной реализации](symbols-0535.md#sym-534812)

Комментарий исходника

```
<summary>
The API will allocate memory using the allocator instance supplied to the CreateSparseTensor() API
and copy the values and COO indices into it. If data_mem_info specifies that the data is located
at difference device than the allocator, a X-device copy will be performed if possible.
</summary>
<param name="data_mem_info">specified buffer memory description</param>
<param name="values_param">values buffer information.</param>
<param name="indices_data">coo indices buffer or nullptr for fully sparse data</param>
<param name="indices_num">number of COO indices or 0 for fully sparse data</param>
```

<a id="sym-534258"></a>

## Ort::detail::ValueImpl::FillSparseTensorCsr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2351 · prototype

```
void Ort::detail::ValueImpl::FillSparseTensorCsr(const OrtMemoryInfo * data_mem_info,const OrtSparseValuesParam & values,const int64_t * inner_indices_data,size_t inner_indices_num,const int64_t * outer_indices_data,size_t outer_indices_num)
```

[Разбор связанной реализации](symbols-0535.md#sym-534813)

Комментарий исходника

```
<summary>
The API will allocate memory using the allocator instance supplied to the CreateSparseTensor() API
and copy the values and CSR indices into it. If data_mem_info specifies that the data is located
at difference device than the allocator, a X-device copy will be performed if possible.
</summary>
<param name="data_mem_info">specified buffer memory description</param>
<param name="values">values buffer information</param>
<param name="inner_indices_data">csr inner indices pointer or nullptr for fully sparse tensors</param>
<param name="inner_indices_num">number of csr inner indices or 0 for fully sparse tensors</param>
<param name="outer_indices_data">pointer to csr indices data or nullptr for fully sparse tensors</param>
<param name="outer_indices_num">number of csr outer indices or 0</param>
```

<a id="sym-534259"></a>

## Ort::detail::ValueImpl::FillSparseTensorBlockSparse

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2365 · prototype

```
void Ort::detail::ValueImpl::FillSparseTensorBlockSparse(const OrtMemoryInfo * data_mem_info,const OrtSparseValuesParam & values,const Shape & indices_shape,const int32_t * indices_data)
```

[Разбор связанной реализации](symbols-0535.md#sym-534814)

Комментарий исходника

```
<summary>
The API will allocate memory using the allocator instance supplied to the CreateSparseTensor() API
and copy the values and BlockSparse indices into it. If data_mem_info specifies that the data is located
at difference device than the allocator, a X-device copy will be performed if possible.
</summary>
<param name="data_mem_info">specified buffer memory description</param>
<param name="values">values buffer information</param>
<param name="indices_shape">indices shape. use {0} for fully sparse tensors</param>
<param name="indices_data">pointer to indices data or nullptr for fully sparse tensors</param>
```

<a id="sym-534260"></a>

## Ort::Value::Value

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2387 · function

```
Ort::Value::Value(std::nullptr_t)
```

AST · строки 2387–2387

```
2387 Пустое тело функции.
```

<a id="sym-534261"></a>

## Ort::Value::Value

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2388 · prototype

```
Ort::Value::Value(Value &&)
```

Явное объявление · строки 2388–2388

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534262"></a>

## Ort::Value::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2389 · prototype

```
Value & Ort::Value::operator =(Value &&)
```

Явное объявление · строки 2389–2389

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-534263"></a>

## Ort::Value::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2391 · function

```
ConstValue Ort::Value::GetConst() const
```

AST · строки 2391–2391

```
2391 Возвращает ConstValue{this->p_}
```

<a id="sym-534264"></a>

## Ort::Value::GetUnowned

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2392 · function

```
UnownedValue Ort::Value::GetUnowned() const
```

AST · строки 2392–2392

```
2392 Возвращает UnownedValue{this->p_}
```

<a id="sym-534265"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2403 · prototype

```
Value Ort::Value::CreateTensor(const OrtMemoryInfo * info,T * p_data,size_t p_data_element_count,const int64_t * shape,size_t shape_len)
```

[Разбор связанной реализации](symbols-0535.md#sym-534815)

Комментарий исходника

```
\brief Creates a tensor with a user supplied buffer. Wraps OrtApi::CreateTensorWithDataAsOrtValue.
\tparam T The numeric datatype. This API is not suitable for strings.
\param info Memory description of where the p_data buffer resides (CPU vs GPU etc).
\param p_data Pointer to the data buffer.
\param p_data_element_count The number of elements in the data buffer.
\param shape Pointer to the tensor shape dimensions.
\param shape_len The number of tensor shape dimensions.
```

<a id="sym-534266"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2415 · prototype

```
Value Ort::Value::CreateTensor(const OrtMemoryInfo * info,void * p_data,size_t p_data_byte_count,const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534816)

Комментарий исходника

```
\brief Creates a tensor with a user supplied buffer. Wraps OrtApi::CreateTensorWithDataAsOrtValue.

\param info Memory description of where the p_data buffer resides (CPU vs GPU etc).
\param p_data Pointer to the data buffer.
\param p_data_byte_count The number of bytes in the data buffer.
\param shape Pointer to the tensor shape dimensions.
\param shape_len The number of tensor shape dimensions.
\param type The data type.
```

<a id="sym-534267"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2428 · prototype

```
Value Ort::Value::CreateTensor(OrtAllocator * deleter,void * p_data,size_t p_data_byte_count,const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534817)

Комментарий исходника

```
\brief Creates a tensor with a user supplied buffer. Wraps OrtApi::CreateTensorWithDataAndDeleterAsOrtValue.

\param deleter OrtAllocator that will be used to free the buffer when no longer required.
\param p_data Pointer to the data buffer.
\param p_data_byte_count The number of bytes in the data buffer.
\param shape Pointer to the tensor shape dimensions.
\param shape_len The number of tensor shape dimensions.
\param type The data type.
```

<a id="sym-534268"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2444 · prototype

```
Value Ort::Value::CreateTensor(OrtAllocator * allocator,const int64_t * shape,size_t shape_len)
```

[Разбор связанной реализации](symbols-0535.md#sym-534818)

Комментарий исходника

```
\brief Creates an OrtValue with a tensor using a supplied OrtAllocator. Wraps OrtApi::CreateTensorAsOrtValue.
        This overload will allocate the buffer for the tensor according to the supplied shape and data type.
        The allocated buffer will be owned by the returned OrtValue and will be freed when the OrtValue is released.
        The input data would need to be copied into the allocated buffer.
        This API is not suitable for strings.

\tparam T The numeric datatype. This API is not suitable for strings.
\param allocator The allocator to use.
\param shape Pointer to the tensor shape dimensions.
\param shape_len The number of tensor shape dimensions.
```

<a id="sym-534269"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2457 · prototype

```
Value Ort::Value::CreateTensor(OrtAllocator * allocator,const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534819)

Комментарий исходника

```
\brief Creates an OrtValue with a tensor using the supplied OrtAllocator.
  Wraps OrtApi::CreateTensorAsOrtValue.
  The allocated buffer will be owned by the returned OrtValue and will be freed when the OrtValue is released.
  The input data would need to be copied into the allocated buffer.
  This API is not suitable for strings.

\param allocator The allocator to use.
\param shape Pointer to the tensor shape dimensions.
\param shape_len The number of tensor shape dimensions.
\param type The data type.
```

<a id="sym-534270"></a>

## Ort::Value::CreateMap

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2468 · prototype

```
Value Ort::Value::CreateMap(const Value & keys,const Value & values)
```

[Разбор связанной реализации](symbols-0535.md#sym-534824)

Комментарий исходника

```
\brief Creates an OrtValue with a Map Onnx type representation.
 The API would ref-count the supplied OrtValues and they will be released
 when the returned OrtValue is released. The caller may release keys and values after the call
 returns.

\param keys an OrtValue containing a tensor with primitive data type keys.
\param values an OrtValue that may contain a tensor. Ort currently supports only primitive data type values.
```

<a id="sym-534271"></a>

## Ort::Value::CreateSequence

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2477 · prototype

```
Value Ort::Value::CreateSequence(const std::vector<Value> & values)
```

[Разбор связанной реализации](symbols-0535.md#sym-534825)

Комментарий исходника

```
\brief Creates an OrtValue with a Sequence Onnx type representation.
 The API would ref-count the supplied OrtValues and they will be released
 when the returned OrtValue is released. The caller may release the values after the call
 returns.

\param values a vector of OrtValues that must have the same Onnx value type.
```

<a id="sym-534272"></a>

## Ort::Value::CreateOpaque

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2488 · prototype

```
Value Ort::Value::CreateOpaque(const char * domain,const char * type_name,const T & value)
```

[Разбор связанной реализации](symbols-0535.md#sym-534826)

Комментарий исходника

```
\brief Creates an OrtValue wrapping an Opaque type.
 This is used for experimental support of non-tensor types.

\tparam T - the type of the value.
\param domain - zero terminated utf-8 string. Domain of the type.
\param type_name - zero terminated utf-8 string. Name of the type.
\param value - the value to be wrapped.
```

<a id="sym-534273"></a>

## Ort::Value::CreateSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2502 · prototype

```
Value Ort::Value::CreateSparseTensor(const OrtMemoryInfo * info,T * p_data,const Shape & dense_shape,const Shape & values_shape)
```

[Разбор связанной реализации](symbols-0535.md#sym-534820)

Комментарий исходника

```
<summary>
This is a simple forwarding method to the other overload that helps deducing
data type enum value from the type of the buffer.
</summary>
<typeparam name="T">numeric datatype. This API is not suitable for strings.</typeparam>
<param name="info">Memory description where the user buffers reside (CPU vs GPU etc)</param>
<param name="p_data">pointer to the user supplied buffer, use nullptr for fully sparse tensors</param>
<param name="dense_shape">a would be dense shape of the tensor</param>
<param name="values_shape">non zero values shape. Use a single 0 shape for fully sparse tensors.</param>
<returns></returns>
```

<a id="sym-534274"></a>

## Ort::Value::CreateSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2521 · prototype

```
Value Ort::Value::CreateSparseTensor(const OrtMemoryInfo * info,void * p_data,const Shape & dense_shape,const Shape & values_shape,ONNXTensorElementDataType type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534821)

Комментарий исходника

```
<summary>
Creates an OrtValue instance containing SparseTensor. This constructs
a sparse tensor that makes use of user allocated buffers. It does not make copies
of the user provided data and does not modify it. The lifespan of user provided buffers should
eclipse the life span of the resulting OrtValue. This call constructs an instance that only contain
a pointer to non-zero values. To fully populate the sparse tensor call Use<Format>Indices() API below
to supply a sparse format specific indices.
This API is not suitable for string data. Use CreateSparseTensor() with allocator specified so strings
can be properly copied into the allocated buffer.
</summary>
<param name="info">Memory description where the user buffers reside (CPU vs GPU etc)</param>
<param name="p_data">pointer to the user supplied buffer, use nullptr for fully sparse tensors</param>
<param name="dense_shape">a would be dense shape of the tensor</param>
<param name="values_shape">non zero values shape. Use a single 0 shape for fully sparse tensors.</param>
<param name="type">data type</param>
<returns>Ort::Value instance containing SparseTensor</returns>
```

<a id="sym-534275"></a>

## Ort::Value::CreateSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2534 · prototype

```
Value Ort::Value::CreateSparseTensor(OrtAllocator * allocator,const Shape & dense_shape)
```

[Разбор связанной реализации](symbols-0535.md#sym-534822)

Комментарий исходника

```
<summary>
This is a simple forwarding method to the below CreateSparseTensor.
This helps to specify data type enum in terms of C++ data type.
Use CreateSparseTensor<T>
</summary>
<typeparam name="T">numeric data type only. String data enum must be specified explicitly.</typeparam>
<param name="allocator">allocator to use</param>
<param name="dense_shape">a would be dense shape of the tensor</param>
<returns>Ort::Value</returns>
```

<a id="sym-534276"></a>

## Ort::Value::CreateSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2547 · prototype

```
Value Ort::Value::CreateSparseTensor(OrtAllocator * allocator,const Shape & dense_shape,ONNXTensorElementDataType type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534823)

Комментарий исходника

```
<summary>
Creates an instance of OrtValue containing sparse tensor. The created instance has no data.
The data must be supplied by on of the FillSparseTensor<Format>() methods that take both non-zero values
and indices. The data will be copied into a buffer that would be allocated using the supplied allocator.
Use this API to create OrtValues that contain sparse tensors with all supported data types including
strings.
</summary>
<param name="allocator">allocator to use. The allocator lifespan must eclipse that of the resulting OrtValue</param>
<param name="dense_shape">a would be dense shape of the tensor</param>
<param name="type">data type</param>
<returns>an instance of Ort::Value</returns>
```

<a id="sym-534277"></a>

## Ort::detail::binding_utils::GetOutputNamesHelper

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2555 · prototype

```
std::vector<std::string> Ort::detail::binding_utils::GetOutputNamesHelper(const OrtIoBinding * binding,OrtAllocator *)
```

[Разбор связанной реализации](symbols-0535.md#sym-534547)

Комментарий исходника

```
Bring these out of template
```

<a id="sym-534278"></a>

## Ort::detail::binding_utils::GetOutputValuesHelper

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2556 · prototype

```
std::vector<Value> Ort::detail::binding_utils::GetOutputValuesHelper(const OrtIoBinding * binding,OrtAllocator *)
```

[Разбор связанной реализации](symbols-0535.md#sym-534548)

<a id="sym-534279"></a>

## Ort::detail::ConstIoBindingImpl::GetOutputNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2564 · prototype

```
std::vector<std::string> Ort::detail::ConstIoBindingImpl::GetOutputNames() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534536)

<a id="sym-534280"></a>

## Ort::detail::ConstIoBindingImpl::GetOutputNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2565 · prototype

```
std::vector<std::string> Ort::detail::ConstIoBindingImpl::GetOutputNames(OrtAllocator *) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534537)

<a id="sym-534281"></a>

## Ort::detail::ConstIoBindingImpl::GetOutputValues

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2566 · prototype

```
std::vector<Value> Ort::detail::ConstIoBindingImpl::GetOutputValues() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534538)

<a id="sym-534282"></a>

## Ort::detail::ConstIoBindingImpl::GetOutputValues

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2567 · prototype

```
std::vector<Value> Ort::detail::ConstIoBindingImpl::GetOutputValues(OrtAllocator *) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534539)

<a id="sym-534283"></a>

## Ort::detail::IoBindingImpl::BindInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2575 · prototype

```
void Ort::detail::IoBindingImpl::BindInput(const char * name,const Value &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534540)

<a id="sym-534284"></a>

## Ort::detail::IoBindingImpl::BindOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2576 · prototype

```
void Ort::detail::IoBindingImpl::BindOutput(const char * name,const Value &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534541)

<a id="sym-534285"></a>

## Ort::detail::IoBindingImpl::BindOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2577 · prototype

```
void Ort::detail::IoBindingImpl::BindOutput(const char * name,const OrtMemoryInfo *)
```

[Разбор связанной реализации](symbols-0535.md#sym-534542)

<a id="sym-534286"></a>

## Ort::detail::IoBindingImpl::ClearBoundInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2578 · prototype

```
void Ort::detail::IoBindingImpl::ClearBoundInputs()
```

[Разбор связанной реализации](symbols-0535.md#sym-534543)

<a id="sym-534287"></a>

## Ort::detail::IoBindingImpl::ClearBoundOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2579 · prototype

```
void Ort::detail::IoBindingImpl::ClearBoundOutputs()
```

[Разбор связанной реализации](symbols-0535.md#sym-534544)

<a id="sym-534288"></a>

## Ort::detail::IoBindingImpl::SynchronizeInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2580 · prototype

```
void Ort::detail::IoBindingImpl::SynchronizeInputs()
```

[Разбор связанной реализации](symbols-0535.md#sym-534545)

<a id="sym-534289"></a>

## Ort::detail::IoBindingImpl::SynchronizeOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2581 · prototype

```
void Ort::detail::IoBindingImpl::SynchronizeOutputs()
```

[Разбор связанной реализации](symbols-0535.md#sym-534546)

<a id="sym-534290"></a>

## Ort::IoBinding::IoBinding

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2593 · function

```
Ort::IoBinding::IoBinding(std::nullptr_t)
```

AST · строки 2593–2593

```
2593 Пустое тело функции.
```

<a id="sym-534291"></a>

## Ort::IoBinding::IoBinding

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2594 · prototype

```
Ort::IoBinding::IoBinding(Session & session)
```

[Разбор связанной реализации](symbols-0535.md#sym-534549)

<a id="sym-534292"></a>

## Ort::IoBinding::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2595 · function

```
ConstIoBinding Ort::IoBinding::GetConst() const
```

AST · строки 2595–2595

```
2595 Возвращает ConstIoBinding{this->p_}
```

<a id="sym-534293"></a>

## Ort::IoBinding::GetUnowned

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2596 · function

```
UnownedIoBinding Ort::IoBinding::GetUnowned() const
```

AST · строки 2596–2596

```
2596 Возвращает UnownedIoBinding{this->p_}
```

<a id="sym-534294"></a>

## Ort::ArenaCfg::ArenaCfg

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2604 · function

```
Ort::ArenaCfg::ArenaCfg(std::nullptr_t)
```

AST · строки 2604–2604

```
2604 Пустое тело функции.
```

<a id="sym-534295"></a>

## Ort::ArenaCfg::ArenaCfg

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2613 · prototype

```
Ort::ArenaCfg::ArenaCfg(size_t max_mem,int arena_extend_strategy,int initial_chunk_size_bytes,int max_dead_bytes_per_chunk)
```

[Разбор связанной реализации](symbols-0535.md#sym-534550)

Комментарий исходника

```
Wraps OrtApi::CreateArenaCfg
\param max_mem - use 0 to allow ORT to choose the default
\param arena_extend_strategy -  use -1 to allow ORT to choose the default, 0 = kNextPowerOfTwo, 1 = kSameAsRequested
\param initial_chunk_size_bytes - use -1 to allow ORT to choose the default
\param max_dead_bytes_per_chunk - use -1 to allow ORT to choose the default
See docs/C_API.md for details on what the following parameters mean and how to choose these values
```

<a id="sym-534296"></a>

## Ort::ArenaCfg::ArenaCfg

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2619 · prototype

```
Ort::ArenaCfg::ArenaCfg(const std::unordered_map<std::string,size_t> & arena_config)
```

[Разбор связанной реализации](symbols-0535.md#sym-534551)

Комментарий исходника

```
Wraps Ort::CreateArenaCfgV2
See C API for details on what the following parameters mean and how to choose these values
```

<a id="sym-534297"></a>

## Ort::detail::ConstOpAttrImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2634 · prototype

```
std::string Ort::detail::ConstOpAttrImpl::GetName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534857)

Комментарий исходника

```
Wraps OrtApi::OpAttr_GetName
```

<a id="sym-534298"></a>

## Ort::detail::ConstOpAttrImpl::GetType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2636 · prototype

```
OrtOpAttrType Ort::detail::ConstOpAttrImpl::GetType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534858)

Комментарий исходника

```
Wraps OrtApi::OpAttr_GetType
```

<a id="sym-534299"></a>

## Ort::detail::ConstOpAttrImpl::GetValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2642 · prototype

```
Status Ort::detail::ConstOpAttrImpl::GetValue(R & out) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534854)

Комментарий исходника

```
Wraps OrtApi::ReadAttr for a single value
This does not support Tensor Attribute
Call GetTensorAttributeAsOrtValue() instead.
```

<a id="sym-534300"></a>

## Ort::detail::ConstOpAttrImpl::GetValueArray

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2646 · prototype

```
Status Ort::detail::ConstOpAttrImpl::GetValueArray(std::vector<R> & out) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534855)

Комментарий исходника

```
Wraps OrtApi::ReadAttr for an array of values
```

<a id="sym-534301"></a>

## Ort::detail::ConstOpAttrImpl::GetTensorAttributeAsOrtValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2648 · prototype

```
Status Ort::detail::ConstOpAttrImpl::GetTensorAttributeAsOrtValue(Value &) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534856)

Комментарий исходника

```
Wraps OrtApi::OpAttr_GetTensorAttributeAsOrtValue
```

<a id="sym-534302"></a>

## Ort::OpAttr::OpAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2661 · prototype

```
Ort::OpAttr::OpAttr()
```

Явное объявление · строки 2661–2661

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534303"></a>

## Ort::OpAttr::OpAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2662 · function

```
Ort::OpAttr::OpAttr(std::nullptr_t)
```

AST · строки 2662–2662

```
2662 Пустое тело функции.
```

<a id="sym-534304"></a>

## Ort::OpAttr::OpAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2663 · prototype

```
Ort::OpAttr::OpAttr(const char * name,const void * data,int len,OrtOpAttrType type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534859)

<a id="sym-534305"></a>

## Ort::OpAttr::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2665 · function

```
ConstOpAttr Ort::OpAttr::GetConst() const
```

AST · строки 2665–2665

```
2665 Возвращает ConstOpAttr{this->p_}
```

<a id="sym-534306"></a>

## Ort::Logger::Logger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2752 · prototype

```
Ort::Logger::Logger()
```

Явное объявление · строки 2752–2752

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534307"></a>

## Ort::Logger::Logger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2757 · function

```
Ort::Logger::Logger(std::nullptr_t)
```

AST · строки 2757–2757

```
2757 Пустое тело функции.
```

<a id="sym-534308"></a>

## Ort::Logger::Logger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2765 · prototype

```
Ort::Logger::Logger(const OrtLogger * logger)
```

[Разбор связанной реализации](symbols-0535.md#sym-534827)

Комментарий исходника

```
Creates a logger from an ::OrtLogger instance. Caches the logger's current severity level by calling
OrtApi::Logger_GetLoggingSeverityLevel. Throws an exception if OrtApi::Logger_GetLoggingSeverityLevel fails.

\param logger The ::OrtLogger to wrap.
```

<a id="sym-534309"></a>

## Ort::Logger::~Logger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2767 · prototype

```
Ort::Logger::~Logger()
```

Явное объявление · строки 2767–2767

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534310"></a>

## Ort::Logger::Logger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2769 · prototype

```
Ort::Logger::Logger(const Logger &)
```

Явное объявление · строки 2769–2769

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534311"></a>

## Ort::Logger::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2770 · prototype

```
Logger & Ort::Logger::operator =(const Logger &)
```

Явное объявление · строки 2770–2770

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-534312"></a>

## Ort::Logger::Logger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2772 · prototype

```
Ort::Logger::Logger(Logger && v)
```

Явное объявление · строки 2772–2772

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534313"></a>

## Ort::Logger::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2773 · prototype

```
Logger & Ort::Logger::operator =(Logger && v)
```

Явное объявление · строки 2773–2773

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-534314"></a>

## Ort::Logger::GetLoggingSeverityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2780 · prototype

```
OrtLoggingLevel Ort::Logger::GetLoggingSeverityLevel() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534828)

Комментарий исходника

```
Returns the logger's current severity level from the cached member.

\return The current ::OrtLoggingLevel.
```

<a id="sym-534315"></a>

## Ort::Logger::LogMessage

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2794 · prototype

```
Status Ort::Logger::LogMessage(OrtLoggingLevel log_severity_level,const ORTCHAR_T * file_path,int line_number,const char * func_name,const char * message) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534829)

Комментарий исходника

```
Logs the provided message via OrtApi::Logger_LogMessage. Use the ORT_CXX_LOG or ORT_CXX_LOG_NOEXCEPT
macros to properly set the source code location and to use the cached severity level to potentially bypass
calls to the underlying C API.

\param log_severity_level The message's logging severity level.
\param file_path The filepath of the file in which the message is logged. Usually the value of ORT_FILE.
\param line_number The file line number in which the message is logged. Usually the value of __LINE__.
\param func_name The name of the function in which the message is logged. Usually the value of __FUNCTION__.
\param message The message to log.
\return A Ort::Status value to indicate error or success.
```

<a id="sym-534316"></a>

## Ort::Logger::LogFormattedMessage

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2812 · prototype

```
Status Ort::Logger::LogFormattedMessage(OrtLoggingLevel log_severity_level,const ORTCHAR_T * file_path,int line_number,const char * func_name,const char * format,Args &&...args) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534830)

Комментарий исходника

```
Logs a printf-like formatted message via OrtApi::Logger_LogMessage. Use the ORT_CXX_LOGF or ORT_CXX_LOGF_NOEXCEPT
macros to properly set the source code location and to use the cached severity level to potentially bypass
calls to the underlying C API. Returns an error status if a formatting error occurs.

\param log_severity_level The message's logging severity level.
\param file_path The filepath of the file in which the message is logged. Usually the value of ORT_FILE.
\param line_number The file line number in which the message is logged. Usually the value of __LINE__.
\param func_name The name of the function in which the message is logged. Usually the value of __FUNCTION__.
\param format A null-terminated UTF-8 format string forwarded to a printf-like function.
              Refer to https://en.cppreference.com/w/cpp/io/c/fprintf for information on valid formats.
\param args Zero or more variadic arguments referenced by the format string.
\return A Ort::Status value to indicate error or success.
```

<a id="sym-534317"></a>

## Ort::KernelContext::KernelContext

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2827 · prototype

```
Ort::KernelContext::KernelContext(OrtKernelContext * context)
```

[Разбор связанной реализации](symbols-0535.md#sym-534831)

<a id="sym-534318"></a>

## Ort::KernelContext::GetInputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2828 · prototype

```
size_t Ort::KernelContext::GetInputCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534832)

<a id="sym-534319"></a>

## Ort::KernelContext::GetOutputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2829 · prototype

```
size_t Ort::KernelContext::GetOutputCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534833)

<a id="sym-534320"></a>

## Ort::KernelContext::GetInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2832 · prototype

```
ConstValue Ort::KernelContext::GetInput(size_t index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534834)

Комментарий исходника

```
If input is optional and is not present, the method returns an empty ConstValue
which can be compared to nullptr.
```

<a id="sym-534321"></a>

## Ort::KernelContext::GetOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2835 · prototype

```
UnownedValue Ort::KernelContext::GetOutput(size_t index,const int64_t * dim_values,size_t dim_count) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534835)

Комментарий исходника

```
If output is optional and is not present, the method returns an empty UnownedValue
which can be compared to nullptr.
```

<a id="sym-534322"></a>

## Ort::KernelContext::GetOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2836 · prototype

```
UnownedValue Ort::KernelContext::GetOutput(size_t index,const std::vector<int64_t> & dims) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534836)

<a id="sym-534323"></a>

## Ort::KernelContext::GetGPUComputeStream

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2837 · prototype

```
void * Ort::KernelContext::GetGPUComputeStream() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534837)

<a id="sym-534324"></a>

## Ort::KernelContext::GetLogger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2838 · prototype

```
Logger Ort::KernelContext::GetLogger() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534839)

<a id="sym-534325"></a>

## Ort::KernelContext::GetAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2839 · prototype

```
Ort::Allocator Ort::KernelContext::GetAllocator(const OrtMemoryInfo & memory_info) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534838)

<a id="sym-534326"></a>

## Ort::KernelContext::GetOrtKernelContext

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2840 · function

```
OrtKernelContext * Ort::KernelContext::GetOrtKernelContext() const
```

AST · строки 2840–2840

```
2840 Возвращает ctx_
```

<a id="sym-534327"></a>

## Ort::KernelContext::ParallelFor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2841 · prototype

```
void Ort::KernelContext::ParallelFor(void (* fn)(void *,size_t),size_t total,size_t num_batch,void * usr_data) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534840)

<a id="sym-534328"></a>

## Ort::detail::attr_utils::GetAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2851 · prototype

```
void Ort::detail::attr_utils::GetAttr(const OrtKernelInfo * p,const char * name,float &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534876)

<a id="sym-534329"></a>

## Ort::detail::attr_utils::GetAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2852 · prototype

```
void Ort::detail::attr_utils::GetAttr(const OrtKernelInfo * p,const char * name,int64_t &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534877)

<a id="sym-534330"></a>

## Ort::detail::attr_utils::GetAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2853 · prototype

```
void Ort::detail::attr_utils::GetAttr(const OrtKernelInfo * p,const char * name,std::string &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534878)

<a id="sym-534331"></a>

## Ort::detail::attr_utils::GetAttrs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2854 · prototype

```
void Ort::detail::attr_utils::GetAttrs(const OrtKernelInfo * p,const char * name,std::vector<float> &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534879)

<a id="sym-534332"></a>

## Ort::detail::attr_utils::GetAttrs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2855 · prototype

```
void Ort::detail::attr_utils::GetAttrs(const OrtKernelInfo * p,const char * name,std::vector<int64_t> &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534880)

<a id="sym-534333"></a>

## Ort::detail::KernelInfoImpl::Copy

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2863 · prototype

```
KernelInfo Ort::detail::KernelInfoImpl::Copy() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534860)

<a id="sym-534334"></a>

## Ort::detail::KernelInfoImpl::GetAttribute

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2866 · function

```
R Ort::detail::KernelInfoImpl::GetAttribute(const char * name) const
```

AST · строки 2866–2870

```
2867 Объявляет — R val;
2868 Вызывает attr_utils::GetAttr(this->p_, name, val)
2869 Возвращает val
```

<a id="sym-534335"></a>

## Ort::detail::KernelInfoImpl::GetAttributes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2873 · function

```
std::vector<R> Ort::detail::KernelInfoImpl::GetAttributes(const char * name) const
```

AST · строки 2873–2877

```
2874 Объявляет — std::vector<R> result;
2875 Вызывает attr_utils::GetAttrs(this->p_, name, result)
2876 Возвращает result
```

<a id="sym-534336"></a>

## Ort::detail::KernelInfoImpl::GetTensorAttribute

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2879 · prototype

```
Value Ort::detail::KernelInfoImpl::GetTensorAttribute(const char * name,OrtAllocator * allocator) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534867)

<a id="sym-534337"></a>

## Ort::detail::KernelInfoImpl::GetInputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2881 · prototype

```
size_t Ort::detail::KernelInfoImpl::GetInputCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534861)

<a id="sym-534338"></a>

## Ort::detail::KernelInfoImpl::GetOutputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2882 · prototype

```
size_t Ort::detail::KernelInfoImpl::GetOutputCount() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534862)

<a id="sym-534339"></a>

## Ort::detail::KernelInfoImpl::GetInputName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2884 · prototype

```
std::string Ort::detail::KernelInfoImpl::GetInputName(size_t index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534863)

<a id="sym-534340"></a>

## Ort::detail::KernelInfoImpl::GetOutputName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2885 · prototype

```
std::string Ort::detail::KernelInfoImpl::GetOutputName(size_t index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534864)

<a id="sym-534341"></a>

## Ort::detail::KernelInfoImpl::GetInputTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2887 · prototype

```
TypeInfo Ort::detail::KernelInfoImpl::GetInputTypeInfo(size_t index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534865)

<a id="sym-534342"></a>

## Ort::detail::KernelInfoImpl::GetOutputTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2888 · prototype

```
TypeInfo Ort::detail::KernelInfoImpl::GetOutputTypeInfo(size_t index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534866)

<a id="sym-534343"></a>

## Ort::detail::KernelInfoImpl::GetTensorConstantInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2890 · prototype

```
ConstValue Ort::detail::KernelInfoImpl::GetTensorConstantInput(size_t index,int * is_constant) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534868)

<a id="sym-534344"></a>

## Ort::detail::KernelInfoImpl::GetNodeName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2892 · prototype

```
std::string Ort::detail::KernelInfoImpl::GetNodeName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534869)

<a id="sym-534345"></a>

## Ort::detail::KernelInfoImpl::GetLogger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2893 · prototype

```
Logger Ort::detail::KernelInfoImpl::GetLogger() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534870)

<a id="sym-534346"></a>

## Ort::detail::KernelInfoImpl::GetConfigEntries

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2895 · prototype

```
KeyValuePairs Ort::detail::KernelInfoImpl::GetConfigEntries() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534871)

<a id="sym-534347"></a>

## Ort::detail::KernelInfoImpl::GetOperatorDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2897 · prototype

```
std::string Ort::detail::KernelInfoImpl::GetOperatorDomain() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534872)

<a id="sym-534348"></a>

## Ort::detail::KernelInfoImpl::GetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2898 · prototype

```
std::string Ort::detail::KernelInfoImpl::GetOperatorType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534873)

<a id="sym-534349"></a>

## Ort::detail::KernelInfoImpl::GetOperatorSinceVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2899 · prototype

```
int Ort::detail::KernelInfoImpl::GetOperatorSinceVersion() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534874)

<a id="sym-534350"></a>

## Ort::detail::KernelInfoImpl::GetEp

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2900 · prototype

```
const OrtEp * Ort::detail::KernelInfoImpl::GetEp() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534875)

<a id="sym-534351"></a>

## Ort::KernelInfo::KernelInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2916 · function

```
Ort::KernelInfo::KernelInfo(std::nullptr_t)
```

AST · строки 2916–2916

```
2916 Пустое тело функции.
```

<a id="sym-534352"></a>

## Ort::KernelInfo::KernelInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2917 · prototype

```
Ort::KernelInfo::KernelInfo(OrtKernelInfo * info)
```

[Разбор связанной реализации](symbols-0535.md#sym-534881)

<a id="sym-534353"></a>

## Ort::KernelInfo::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2918 · function

```
ConstKernelInfo Ort::KernelInfo::GetConst() const
```

AST · строки 2918–2918

```
2918 Возвращает ConstKernelInfo{this->p_}
```

<a id="sym-534354"></a>

## Ort::Op::Op

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2928 · function

```
Ort::Op::Op(std::nullptr_t)
```

AST · строки 2928–2928

```
2928 Пустое тело функции.
```

<a id="sym-534355"></a>

## Ort::Op::Op

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2930 · prototype

```
Ort::Op::Op(OrtOp *)
```

[Разбор связанной реализации](symbols-0535.md#sym-534882)

<a id="sym-534356"></a>

## Ort::Op::Create

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2932 · prototype

```
Op Ort::Op::Create(const OrtKernelInfo * info,const char * op_name,const char * domain,int version,const char ** type_constraint_names,const ONNXTensorElementDataType * type_constraint_values,size_t type_constraint_count,const OpAttr * attr_values,size_t attr_count,size_t input_count,size_t output_count)
```

[Разбор связанной реализации](symbols-0535.md#sym-534883)

<a id="sym-534357"></a>

## Ort::Op::Invoke

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2940 · prototype

```
void Ort::Op::Invoke(const OrtKernelContext * context,const Value * input_values,size_t input_count,Value * output_values,size_t output_count)
```

[Разбор связанной реализации](symbols-0535.md#sym-534884)

<a id="sym-534358"></a>

## Ort::Op::Invoke

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2947 · prototype

```
void Ort::Op::Invoke(const OrtKernelContext * context,const OrtValue * const * input_values,size_t input_count,OrtValue * const * output_values,size_t output_count)
```

[Разбор связанной реализации](symbols-0535.md#sym-534885)

Комментарий исходника

```
For easier refactoring
```

<a id="sym-534359"></a>

## Ort::ShapeInferContext::SymbolicInteger::SymbolicInteger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2959 · function

```
Ort::ShapeInferContext::SymbolicInteger::SymbolicInteger(int64_t i)
```

AST · строки 2959–2959

```
2959 Инициализирует — : i_(i), is_int_(true)
2959 Пустое тело функции.
```

<a id="sym-534360"></a>

## Ort::ShapeInferContext::SymbolicInteger::SymbolicInteger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2960 · function

```
Ort::ShapeInferContext::SymbolicInteger::SymbolicInteger(const char * s)
```

AST · строки 2960–2960

```
2960 Инициализирует — : s_(s), is_int_(false)
2960 Пустое тело функции.
```

<a id="sym-534361"></a>

## Ort::ShapeInferContext::SymbolicInteger::SymbolicInteger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2961 · prototype

```
Ort::ShapeInferContext::SymbolicInteger::SymbolicInteger(const SymbolicInteger &)
```

Явное объявление · строки 2961–2961

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534362"></a>

## Ort::ShapeInferContext::SymbolicInteger::SymbolicInteger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2962 · prototype

```
Ort::ShapeInferContext::SymbolicInteger::SymbolicInteger(SymbolicInteger &&)
```

Явное объявление · строки 2962–2962

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534363"></a>

## Ort::ShapeInferContext::SymbolicInteger::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2964 · prototype

```
SymbolicInteger & Ort::ShapeInferContext::SymbolicInteger::operator =(const SymbolicInteger &)
```

Явное объявление · строки 2964–2964

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-534364"></a>

## Ort::ShapeInferContext::SymbolicInteger::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2965 · prototype

```
SymbolicInteger & Ort::ShapeInferContext::SymbolicInteger::operator =(SymbolicInteger &&)
```

Явное объявление · строки 2965–2965

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-534365"></a>

## Ort::ShapeInferContext::SymbolicInteger::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2967 · function

```
bool Ort::ShapeInferContext::SymbolicInteger::operator ==(const SymbolicInteger & dim) const
```

AST · строки 2967–2976

```
2968 Если (is_int_ == dim.is_int_)
2969   Если (is_int_)
2970     Возвращает i_ == dim.i_
2971   Иначе
2972     Возвращает std::string{s_} == std::string{dim.s_}
2975 Возвращает false
```

<a id="sym-534366"></a>

## Ort::ShapeInferContext::SymbolicInteger::IsInt

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2978 · function

```
bool Ort::ShapeInferContext::SymbolicInteger::IsInt() const
```

AST · строки 2978–2978

```
2978 Возвращает is_int_
```

<a id="sym-534367"></a>

## Ort::ShapeInferContext::SymbolicInteger::AsInt

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2979 · function

```
int64_t Ort::ShapeInferContext::SymbolicInteger::AsInt() const
```

AST · строки 2979–2979

```
2979 Возвращает i_
```

<a id="sym-534368"></a>

## Ort::ShapeInferContext::SymbolicInteger::AsSym

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2980 · function

```
const char * Ort::ShapeInferContext::SymbolicInteger::AsSym() const
```

AST · строки 2980–2980

```
2980 Возвращает s_
```

<a id="sym-534369"></a>

## Ort::ShapeInferContext::ShapeInferContext

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2994 · prototype

```
Ort::ShapeInferContext::ShapeInferContext(const OrtApi * ort_api,OrtShapeInferContext * ctx)
```

[Разбор связанной реализации](symbols-0535.md#sym-534891)

<a id="sym-534370"></a>

## Ort::ShapeInferContext::GetInputShape

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2996 · function

```
const Shape & Ort::ShapeInferContext::GetInputShape(size_t indice) const
```

Возвращает результат input_shapes_.at с аргументами indice. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2996–2996

```
2996 Возвращает input_shapes_.at(indice)
```

<a id="sym-534371"></a>

## Ort::ShapeInferContext::GetInputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 2998 · function

```
size_t Ort::ShapeInferContext::GetInputCount() const
```

Возвращает результат input_shapes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2998–2998

```
2998 Возвращает input_shapes_.size()
```

<a id="sym-534372"></a>

## Ort::ShapeInferContext::SetOutputShape

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3000 · prototype

```
Status Ort::ShapeInferContext::SetOutputShape(size_t indice,const Shape & shape,ONNXTensorElementDataType type=ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT)
```

[Разбор связанной реализации](symbols-0535.md#sym-534892)

<a id="sym-534373"></a>

## Ort::ShapeInferContext::GetAttrInt

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3002 · prototype

```
int64_t Ort::ShapeInferContext::GetAttrInt(const char * attr_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534894)

<a id="sym-534374"></a>

## Ort::ShapeInferContext::GetAttrInts

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3005 · prototype

```
Ints Ort::ShapeInferContext::GetAttrInts(const char * attr_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534895)

<a id="sym-534375"></a>

## Ort::ShapeInferContext::GetAttrFloat

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3007 · prototype

```
float Ort::ShapeInferContext::GetAttrFloat(const char * attr_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534896)

<a id="sym-534376"></a>

## Ort::ShapeInferContext::GetAttrFloats

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3010 · prototype

```
Floats Ort::ShapeInferContext::GetAttrFloats(const char * attr_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534897)

<a id="sym-534377"></a>

## Ort::ShapeInferContext::GetAttrString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3012 · prototype

```
std::string Ort::ShapeInferContext::GetAttrString(const char * attr_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534898)

<a id="sym-534378"></a>

## Ort::ShapeInferContext::GetAttrStrings

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3015 · prototype

```
Strings Ort::ShapeInferContext::GetAttrStrings(const char * attr_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534899)

<a id="sym-534379"></a>

## Ort::ShapeInferContext::GetAttrHdl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3018 · prototype

```
ConstOpAttr Ort::ShapeInferContext::GetAttrHdl(const char * attr_name) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534900)

<a id="sym-534380"></a>

## Ort::CustomOpBase::CustomOpBase

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3030 · function

```
Ort::CustomOpBase::CustomOpBase()
```

Текст тела в диапазоне Ctags · строки 3030–3093

```
3031 Строка реализации — OrtCustomOp::version = ORT_API_VERSION;
3032 Строка реализации — OrtCustomOp::GetName = [](const OrtCustomOp* this_) { return static_cast<const TOp*>(this_)->GetName(); };
3034 Строка реализации — OrtCustomOp::GetExecutionProviderType = [](const OrtCustomOp* this_) { return static_cast<const TOp*>(this_)->GetExecutionProviderType(); };
3036 Строка реализации — OrtCustomOp::GetInputTypeCount = [](const OrtCustomOp* this_) { return static_cast<const TOp*>(this_)->GetInputTypeCount(); };
3037 Строка реализации — OrtCustomOp::GetInputType = [](const OrtCustomOp* this_, size_t index) { return static_cast<const TOp*>(this_)->GetInputType(index); };
3038 Строка реализации — OrtCustomOp::GetInputMemoryType = [](const OrtCustomOp* this_, size_t index) { return static_cast<const TOp*>(this_)->GetInputMemoryType(index); };
3040 Строка реализации — OrtCustomOp::GetOutputTypeCount = [](const OrtCustomOp* this_) { return static_cast<const TOp*>(this_)->GetOutputTypeCount(); };
3041 Строка реализации — OrtCustomOp::GetOutputType = [](const OrtCustomOp* this_, size_t index) { return static_cast<const TOp*>(this_)->GetOutputType(index); };
3043 Директива препроцессора — #if defined(_MSC_VER) && !defined(__clang__)
3044 Директива препроцессора — #pragma warning(push)
3045 Директива препроцессора — #pragma warning(disable : 26409)
3046 Директива препроцессора — #endif
3047 Строка реализации — OrtCustomOp::KernelDestroy = [](void* op_kernel) { delete static_cast<TKernel*>(op_kernel); };
3048 Директива препроцессора — #if defined(_MSC_VER) && !defined(__clang__)
3049 Директива препроцессора — #pragma warning(pop)
3050 Директива препроцессора — #endif
3051 Строка реализации — OrtCustomOp::GetInputCharacteristic = [](const OrtCustomOp* this_, size_t index) { return static_cast<const TOp*>(this_)->GetInputCharacteristic(index); };
3052 Строка реализации — OrtCustomOp::GetOutputCharacteristic = [](const OrtCustomOp* this_, size_t index) { return static_cast<const TOp*>(this_)->GetOutputCharacteristic(index); };
3054 Строка реализации — OrtCustomOp::GetVariadicInputMinArity = [](const OrtCustomOp* this_) { return static_cast<const TOp*>(this_)->GetVariadicInputMinArity(); };
3055 Строка реализации — OrtCustomOp::GetVariadicInputHomogeneity = [](const OrtCustomOp* this_) { return static_cast<int>(static_cast<const TOp*>(this_)->GetVariadicInputHomogeneity()); };
3056 Строка реализации — OrtCustomOp::GetVariadicOutputMinArity = [](const OrtCustomOp* this_) { return static_cast<const TOp*>(this_)->GetVariadicOutputMinArity(); };
3057 Строка реализации — OrtCustomOp::GetVariadicOutputHomogeneity = [](const OrtCustomOp* this_) { return static_cast<int>(static_cast<const TOp*>(this_)->GetVariadicOutputHomogeneity()); };
3058 Директива препроцессора — #ifdef __cpp_if_constexpr
3059 Условие в исходнике — if constexpr (WithStatus) {
3060 Директива препроцессора — #else
3061 Условие в исходнике — if (WithStatus) {
3062 Директива препроцессора — #endif
3063 Строка реализации — OrtCustomOp::CreateKernelV2 = [](const OrtCustomOp* this_, const OrtApi* api, const OrtKernelInfo* info, void** op_kernel) -> OrtStatusPtr {
3064 Возвращает — return static_cast<const TOp*>(this_)->CreateKernelV2(*api, info, op_kernel);
3066 Строка реализации — OrtCustomOp::KernelComputeV2 = [](void* op_kernel, OrtKernelContext* context) -> OrtStatusPtr {
3067 Возвращает — return static_cast<TKernel*>(op_kernel)->ComputeV2(context);
3069 Строка реализации — } else {
3070 Строка реализации — OrtCustomOp::CreateKernelV2 = nullptr;
3071 Строка реализации — OrtCustomOp::KernelComputeV2 = nullptr;
3073 Строка реализации — OrtCustomOp::CreateKernel = [](const OrtCustomOp* this_, const OrtApi* api, const OrtKernelInfo* info) { return static_cast<const TOp*>(this_)->CreateKernel(*api, info); };
3074 Строка реализации — OrtCustomOp::KernelCompute = [](void* op_kernel, OrtKernelContext* context) {
3075 Строка реализации — static_cast<TKernel*>(op_kernel)->Compute(context);
3079 Строка реализации — SetShapeInferFn<TOp>(0);
3081 Строка реализации — OrtCustomOp::GetStartVersion = [](const OrtCustomOp* this_) {
3082 Возвращает — return static_cast<const TOp*>(this_)->start_ver_;
3085 Строка реализации — OrtCustomOp::GetEndVersion = [](const OrtCustomOp* this_) {
3086 Возвращает — return static_cast<const TOp*>(this_)->end_ver_;
3089 Строка реализации — OrtCustomOp::GetMayInplace = nullptr;
3090 Строка реализации — OrtCustomOp::ReleaseMayInplace = nullptr;
3091 Строка реализации — OrtCustomOp::GetAliasMap = nullptr;
3092 Строка реализации — OrtCustomOp::ReleaseAliasMap = nullptr;
```

<a id="sym-534381"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30302

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3032 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30302(const OrtCustomOp* this_)
```

Лямбда AST · строки 3032–3032

```
3032 Захват лямбды — []
3032 Возвращает static_cast<const TOp*>(this_)->GetName()
```

<a id="sym-534382"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30402

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3034 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30402(const OrtCustomOp* this_)
```

Лямбда AST · строки 3034–3034

```
3034 Захват лямбды — []
3034 Возвращает static_cast<const TOp*>(this_)->GetExecutionProviderType()
```

<a id="sym-534383"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30502

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3036 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30502(const OrtCustomOp* this_)
```

Лямбда AST · строки 3036–3036

```
3036 Захват лямбды — []
3036 Возвращает static_cast<const TOp*>(this_)->GetInputTypeCount()
```

<a id="sym-534384"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30602

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3037 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30602(const OrtCustomOp* this_, size_t index)
```

Лямбда AST · строки 3037–3037

```
3037 Захват лямбды — []
3037 Возвращает static_cast<const TOp*>(this_)->GetInputType(index)
```

<a id="sym-534385"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30702

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3038 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30702(const OrtCustomOp* this_, size_t index)
```

Лямбда AST · строки 3038–3038

```
3038 Захват лямбды — []
3038 Возвращает static_cast<const TOp*>(this_)->GetInputMemoryType(index)
```

<a id="sym-534386"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30802

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3040 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30802(const OrtCustomOp* this_)
```

Лямбда AST · строки 3040–3040

```
3040 Захват лямбды — []
3040 Возвращает static_cast<const TOp*>(this_)->GetOutputTypeCount()
```

<a id="sym-534387"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30902

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3041 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30902(const OrtCustomOp* this_, size_t index)
```

Лямбда AST · строки 3041–3041

```
3041 Захват лямбды — []
3041 Возвращает static_cast<const TOp*>(this_)->GetOutputType(index)
```

<a id="sym-534388"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30a02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3047 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30a02(void* op_kernel)
```

Лямбда AST · строки 3047–3047

```
3047 Захват лямбды — []
3047 Операция — delete static_cast<TKernel*>(op_kernel)
```

<a id="sym-534389"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30b02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3051 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30b02(const OrtCustomOp* this_, size_t index)
```

Лямбда AST · строки 3051–3051

```
3051 Захват лямбды — []
3051 Возвращает static_cast<const TOp*>(this_)->GetInputCharacteristic(index)
```

<a id="sym-534390"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30c02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3052 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30c02(const OrtCustomOp* this_, size_t index)
```

Лямбда AST · строки 3052–3052

```
3052 Захват лямбды — []
3052 Возвращает static_cast<const TOp*>(this_)->GetOutputCharacteristic(index)
```

<a id="sym-534391"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30d02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3054 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30d02(const OrtCustomOp* this_)
```

Лямбда AST · строки 3054–3054

```
3054 Захват лямбды — []
3054 Возвращает static_cast<const TOp*>(this_)->GetVariadicInputMinArity()
```

<a id="sym-534392"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30e02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3055 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30e02(const OrtCustomOp* this_)
```

Лямбда AST · строки 3055–3055

```
3055 Захват лямбды — []
3055 Возвращает static_cast<int>(static_cast<const TOp*>(this_)->GetVariadicInputHomogeneity())
```

<a id="sym-534393"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f30f02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3056 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f30f02(const OrtCustomOp* this_)
```

Лямбда AST · строки 3056–3056

```
3056 Захват лямбды — []
3056 Возвращает static_cast<const TOp*>(this_)->GetVariadicOutputMinArity()
```

<a id="sym-534394"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f31002

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3057 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f31002(const OrtCustomOp* this_)
```

Лямбда AST · строки 3057–3057

```
3057 Захват лямбды — []
3057 Возвращает static_cast<int>(static_cast<const TOp*>(this_)->GetVariadicOutputHomogeneity())
```

<a id="sym-534395"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f31102

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3063 · function

```
OrtStatusPtr Ort::CustomOpBase::CustomOpBase::__anon27d599f31102(const OrtCustomOp* this_, const OrtApi* api, const OrtKernelInfo* info, void** op_kernel)
```

Лямбда AST · строки 3063–3065

```
3063 Захват лямбды — []
3064 Возвращает static_cast<const TOp*>(this_)->CreateKernelV2(*api, info, op_kernel)
```

<a id="sym-534396"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f31202

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3066 · function

```
OrtStatusPtr Ort::CustomOpBase::CustomOpBase::__anon27d599f31202(void* op_kernel, OrtKernelContext* context)
```

Лямбда AST · строки 3066–3068

```
3066 Захват лямбды — []
3067 Возвращает static_cast<TKernel*>(op_kernel)->ComputeV2(context)
```

<a id="sym-534397"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f31302

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3073 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f31302(const OrtCustomOp* this_, const OrtApi* api, const OrtKernelInfo* info)
```

Лямбда AST · строки 3073–3073

```
3073 Захват лямбды — []
3073 Возвращает static_cast<const TOp*>(this_)->CreateKernel(*api, info)
```

<a id="sym-534398"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f31402

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3074 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f31402(void* op_kernel, OrtKernelContext* context)
```

Лямбда AST · строки 3074–3076

```
3074 Захват лямбды — []
3075 Вызывает static_cast<TKernel*>(op_kernel)->Compute(context)
```

<a id="sym-534399"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f31502

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3081 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f31502(const OrtCustomOp* this_)
```

Лямбда AST · строки 3081–3083

```
3081 Захват лямбды — []
3082 Возвращает static_cast<const TOp*>(this_)->start_ver_
```

<a id="sym-534400"></a>

## Ort::CustomOpBase::CustomOpBase::__anon27d599f31602

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3085 · function

```
Ort::CustomOpBase::CustomOpBase::__anon27d599f31602(const OrtCustomOp* this_)
```

Лямбда AST · строки 3085–3087

```
3085 Захват лямбды — []
3086 Возвращает static_cast<const TOp*>(this_)->end_ver_
```

<a id="sym-534401"></a>

## Ort::CustomOpBase::GetExecutionProviderType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3096 · function

```
const char * Ort::CustomOpBase::GetExecutionProviderType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 3096–3096

```
3096 Возвращает nullptr
```

<a id="sym-534402"></a>

## Ort::CustomOpBase::GetInputCharacteristic

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3100 · function

```
OrtCustomOpInputOutputCharacteristic Ort::CustomOpBase::GetInputCharacteristic(size_t) const
```

AST · строки 3100–3102

```
3101 Возвращает OrtCustomOpInputOutputCharacteristic::INPUT_OUTPUT_REQUIRED
```

<a id="sym-534403"></a>

## Ort::CustomOpBase::GetOutputCharacteristic

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3104 · function

```
OrtCustomOpInputOutputCharacteristic Ort::CustomOpBase::GetOutputCharacteristic(size_t) const
```

AST · строки 3104–3106

```
3105 Возвращает OrtCustomOpInputOutputCharacteristic::INPUT_OUTPUT_REQUIRED
```

<a id="sym-534404"></a>

## Ort::CustomOpBase::GetInputMemoryType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3109 · function

```
OrtMemType Ort::CustomOpBase::GetInputMemoryType(size_t) const
```

AST · строки 3109–3111

```
3110 Возвращает OrtMemTypeDefault
```

<a id="sym-534405"></a>

## Ort::CustomOpBase::GetVariadicInputMinArity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3115 · function

```
int Ort::CustomOpBase::GetVariadicInputMinArity() const
```

AST · строки 3115–3117

```
3116 Возвращает 1
```

<a id="sym-534406"></a>

## Ort::CustomOpBase::GetVariadicInputHomogeneity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3121 · function

```
bool Ort::CustomOpBase::GetVariadicInputHomogeneity() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3121–3123

```
3122 Возвращает true
```

<a id="sym-534407"></a>

## Ort::CustomOpBase::GetVariadicOutputMinArity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3127 · function

```
int Ort::CustomOpBase::GetVariadicOutputMinArity() const
```

AST · строки 3127–3129

```
3128 Возвращает 1
```

<a id="sym-534408"></a>

## Ort::CustomOpBase::GetVariadicOutputHomogeneity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3133 · function

```
bool Ort::CustomOpBase::GetVariadicOutputHomogeneity() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3133–3135

```
3134 Возвращает true
```

<a id="sym-534409"></a>

## Ort::CustomOpBase::GetSessionConfigKeys

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3140 · function

```
std::vector<std::string> Ort::CustomOpBase::GetSessionConfigKeys() const
```

AST · строки 3140–3142

```
3141 Возвращает std::vector<std::string>{}
```

<a id="sym-534410"></a>

## Ort::CustomOpBase::SetShapeInferFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3148 · function

```
decltype(& C::InferOutputShape) Ort::CustomOpBase::SetShapeInferFn(decltype(& C::InferOutputShape) )
```

AST · строки 3148–3154

```
3149 Записывает в OrtCustomOp::InferOutputShapeFn значение [](const OrtCustomOp*, OrtShapeInferContext* ort_ctx) -> OrtStatusPtr { ShapeInferContext ctx(&GetApi(), ort_ctx); return C::InferOutputShape(ctx); }
3153 Возвращает {}
```

<a id="sym-534411"></a>

## Ort::CustomOpBase::SetShapeInferFn::__anon27d599f31702

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3149 · function

```
OrtStatusPtr Ort::CustomOpBase::SetShapeInferFn::__anon27d599f31702(const OrtCustomOp*, OrtShapeInferContext* ort_ctx)
```

Лямбда AST · строки 3149–3152

```
3149 Захват лямбды — []
3150 Объявляет — ShapeInferContext ctx(&GetApi(), ort_ctx);
3151 Возвращает C::InferOutputShape(ctx)
```

<a id="sym-534412"></a>

## Ort::CustomOpBase::SetShapeInferFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3157 · function

```
void Ort::CustomOpBase::SetShapeInferFn(...)
```

AST · строки 3157–3159

```
3158 Записывает в OrtCustomOp::InferOutputShapeFn значение {}
```

<a id="sym-534413"></a>

## Ort::CustomOpBase::GetSessionConfigs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3163 · prototype

```
void Ort::CustomOpBase::GetSessionConfigs(std::unordered_map<std::string,std::string> & out,ConstSessionOptions options) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534890)

Комментарий исходника

```
Helper function that returns a map of session config entries specified by CustomOpBase::GetSessionConfigKeys.
```

<a id="sym-534414"></a>

## Ort::detail::ConstValueInfoImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3180 · prototype

```
std::string Ort::detail::ConstValueInfoImpl::GetName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534922)

Комментарий исходника

```
< A wrapper around OrtApi::GetValueInfoName
```

<a id="sym-534415"></a>

## Ort::detail::ConstValueInfoImpl::TypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3182 · prototype

```
ConstTypeInfo Ort::detail::ConstValueInfoImpl::TypeInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534923)

Комментарий исходника

```
< A wrapper around OrtApi::GetValueInfoTypeInfo
```

<a id="sym-534416"></a>

## Ort::detail::ConstValueInfoImpl::GetProducerNode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3184 · prototype

```
ValueInfoConsumerProducerInfo Ort::detail::ConstValueInfoImpl::GetProducerNode() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534924)

Комментарий исходника

```
< Wraps OrtApi::ValueInfo_GetProducerNode
```

<a id="sym-534417"></a>

## Ort::detail::ConstValueInfoImpl::GetConsumers

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3186 · prototype

```
std::vector<ValueInfoConsumerProducerInfo> Ort::detail::ConstValueInfoImpl::GetConsumers() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534925)

Комментарий исходника

```
< A wrapper around OrtApi::ValueInfo_GetValueConsumers
```

<a id="sym-534418"></a>

## Ort::detail::ConstValueInfoImpl::GetInitializer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3188 · prototype

```
Status Ort::detail::ConstValueInfoImpl::GetInitializer(ConstValue & value) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534926)

Комментарий исходника

```
< A wrapper around OrtApi::ValueInfo_GetInitializerValue
```

<a id="sym-534419"></a>

## Ort::detail::ConstValueInfoImpl::GetExternalInitializerInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3190 · prototype

```
Status Ort::detail::ConstValueInfoImpl::GetExternalInitializerInfo(ExternalInitializerInfo & info) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534927)

Комментарий исходника

```
< A wrapper around OrtApi::ValueInfo_GetExternalInitializerInfo
```

<a id="sym-534420"></a>

## Ort::detail::ConstValueInfoImpl::IsRequiredGraphInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3192 · prototype

```
bool Ort::detail::ConstValueInfoImpl::IsRequiredGraphInput() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534928)

Комментарий исходника

```
< A wrapper around OrtApi::ValueInfo_IsRequiredGraphInput
```

<a id="sym-534421"></a>

## Ort::detail::ConstValueInfoImpl::IsOptionalGraphInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3194 · prototype

```
bool Ort::detail::ConstValueInfoImpl::IsOptionalGraphInput() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534929)

Комментарий исходника

```
< A wrapper around OrtApi::ValueInfo_IsOptionalGraphInput
```

<a id="sym-534422"></a>

## Ort::detail::ConstValueInfoImpl::IsGraphOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3196 · prototype

```
bool Ort::detail::ConstValueInfoImpl::IsGraphOutput() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534930)

Комментарий исходника

```
< A wrapper around OrtApi::ValueInfo_IsGraphOutput
```

<a id="sym-534423"></a>

## Ort::detail::ConstValueInfoImpl::IsConstantInitializer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3198 · prototype

```
bool Ort::detail::ConstValueInfoImpl::IsConstantInitializer() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534931)

Комментарий исходника

```
< A wrapper around OrtApi::ValueInfo_IsConstantInitializer
```

<a id="sym-534424"></a>

## Ort::detail::ConstValueInfoImpl::IsFromOuterScope

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3200 · prototype

```
bool Ort::detail::ConstValueInfoImpl::IsFromOuterScope() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534932)

Комментарий исходника

```
< A wrapper around OrtApi::ValueInfo_IsFromOuterScope
```

<a id="sym-534425"></a>

## Ort::ValueInfo::ValueInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3211 · prototype

```
Ort::ValueInfo::ValueInfo()
```

Явное объявление · строки 3211–3211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534426"></a>

## Ort::ValueInfo::ValueInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3212 · function

```
Ort::ValueInfo::ValueInfo(std::nullptr_t)
```

AST · строки 3212–3212

```
3212 Пустое тело функции.
```

<a id="sym-534427"></a>

## Ort::ValueInfo::ValueInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3214 · function

```
Ort::ValueInfo::ValueInfo(OrtValueInfo * p)
```

AST · строки 3214–3214

```
3214 Инициализирует — : ConstValueInfoImpl<OrtValueInfo>{p}
3214 Пустое тело функции.
```

<a id="sym-534428"></a>

## Ort::ValueInfo::ValueInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3218 · prototype

```
Ort::ValueInfo::ValueInfo(const std::string & name,const ConstTypeInfo & type_info)
```

[Разбор связанной реализации](symbols-0535.md#sym-534921)

Комментарий исходника

```
Create ValueInfo for a tensor
```

<a id="sym-534429"></a>

## Ort::ValueInfo::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3220 · function

```
ConstValueInfo Ort::ValueInfo::GetConst() const
```

AST · строки 3220–3220

```
3220 Возвращает ConstValueInfo{this->p_}
```

<a id="sym-534430"></a>

## Ort::detail::ConstNodeImpl::GetId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3237 · prototype

```
size_t Ort::detail::ConstNodeImpl::GetId() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534903)

Комментарий исходника

```
<Wraps OrtApi::Node_GetId
```

<a id="sym-534431"></a>

## Ort::detail::ConstNodeImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3239 · prototype

```
std::string Ort::detail::ConstNodeImpl::GetName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534904)

Комментарий исходника

```
<Wraps OrtApi::Node_GetName
```

<a id="sym-534432"></a>

## Ort::detail::ConstNodeImpl::GetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3241 · prototype

```
std::string Ort::detail::ConstNodeImpl::GetOperatorType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534905)

Комментарий исходника

```
<Wraps OrtApi::Node_GetOperatorType
```

<a id="sym-534433"></a>

## Ort::detail::ConstNodeImpl::GetDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3243 · prototype

```
std::string Ort::detail::ConstNodeImpl::GetDomain() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534906)

Комментарий исходника

```
<Wraps OrtApi::Node_GetDomain
```

<a id="sym-534434"></a>

## Ort::detail::ConstNodeImpl::GetSinceVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3245 · prototype

```
int Ort::detail::ConstNodeImpl::GetSinceVersion() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534907)

Комментарий исходника

```
<Wraps OrtApi::Node_GetSinceVersion
```

<a id="sym-534435"></a>

## Ort::detail::ConstNodeImpl::GetInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3248 · prototype

```
std::vector<ConstValueInfo> Ort::detail::ConstNodeImpl::GetInputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534908)

Комментарий исходника

```
<Wraps OrtApi::Node_Inputs
```

<a id="sym-534436"></a>

## Ort::detail::ConstNodeImpl::GetOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3250 · prototype

```
std::vector<ConstValueInfo> Ort::detail::ConstNodeImpl::GetOutputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534909)

Комментарий исходника

```
<Wraps OrtApi::Node_Outputs
```

<a id="sym-534437"></a>

## Ort::detail::ConstNodeImpl::GetImplicitInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3252 · prototype

```
std::vector<ConstValueInfo> Ort::detail::ConstNodeImpl::GetImplicitInputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534910)

Комментарий исходника

```
<Wraps OrtApi::Node_ImplicitInputs
```

<a id="sym-534438"></a>

## Ort::detail::ConstNodeImpl::GetAttributes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3254 · prototype

```
std::vector<ConstOpAttr> Ort::detail::ConstNodeImpl::GetAttributes() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534911)

Комментарий исходника

```
<Wraps OrtApi::Node_GetAttributes
```

<a id="sym-534439"></a>

## Ort::detail::ConstNodeImpl::GetAttributeByName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3257 · prototype

```
Status Ort::detail::ConstNodeImpl::GetAttributeByName(const std::string & name,ConstOpAttr & attr) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534912)

Комментарий исходника

```
<Wraps OrtApi::Node_GetAttributeByName
Please, read C API doc for details
```

<a id="sym-534440"></a>

## Ort::detail::ConstNodeImpl::GetSubgraphs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3259 · prototype

```
std::vector<AttrNameSubgraph> Ort::detail::ConstNodeImpl::GetSubgraphs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534913)

Комментарий исходника

```
<Wraps OrtApi::Node_GetSubgraphs
```

<a id="sym-534441"></a>

## Ort::detail::ConstNodeImpl::GetGraph

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3262 · prototype

```
ConstGraphImpl<detail::Unowned<const OrtGraph>> Ort::detail::ConstNodeImpl::GetGraph() const
```

Комментарий исходника

```
<Wraps OrtApi::Node_GetGraph
ConstGraph is not available yet
```

<a id="sym-534442"></a>

## Ort::detail::ConstNodeImpl::GetEpName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3264 · prototype

```
std::string Ort::detail::ConstNodeImpl::GetEpName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534915)

Комментарий исходника

```
<Wraps OrtApi::Node_GetEpName
```

<a id="sym-534443"></a>

## Ort::Node::Node

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3274 · prototype

```
Ort::Node::Node()
```

Явное объявление · строки 3274–3274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-534444"></a>

## Ort::Node::Node

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3275 · function

```
Ort::Node::Node(std::nullptr_t)
```

AST · строки 3275–3275

```
3275 Пустое тело функции.
```

<a id="sym-534445"></a>

## Ort::Node::Node

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3276 · function

```
Ort::Node::Node(OrtNode * p)
```

AST · строки 3276–3276

```
3276 Инициализирует — : ConstNodeImpl<OrtNode>{p}
3276 Пустое тело функции.
```

<a id="sym-534446"></a>

## Ort::Node::Node

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3279 · prototype

```
Ort::Node::Node(const std::string & operator_name,const std::string & operator_domain,const std::string & node_name,const std::vector<std::string> & input_names,const std::vector<std::string> & output_names)
```

[Разбор связанной реализации](symbols-0535.md#sym-534920)

<a id="sym-534447"></a>

## Ort::Node::Node

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3287 · prototype

```
Ort::Node::Node(const std::string & operator_name,const std::string & operator_domain,const std::string & node_name,const std::vector<std::string> & input_names,const std::vector<std::string> & output_names,std::vector<OpAttr> & attributes)
```

[Разбор связанной реализации](symbols-0535.md#sym-534919)

Комментарий исходника

```
<summary>
Wraps CreateNode. Node takes ownership of attributes on success and updates the OpAttr in `attributes` to do so.
</summary>
```

<a id="sym-534448"></a>

## Ort::Node::Init

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3294 · prototype

```
void Ort::Node::Init(const std::string & operator_name,const std::string & operator_domain,const std::string & node_name,const std::vector<std::string> & input_names,const std::vector<std::string> & output_names,std::vector<OpAttr> & attributes,OrtNode * & node)
```

[Разбор связанной реализации](symbols-0535.md#sym-534916)

<a id="sym-534449"></a>

## Ort::detail::ConstGraphImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3325 · prototype

```
std::string Ort::detail::ConstGraphImpl::GetName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534934)

Комментарий исходника

```
<Wraps OrtApi::Graph_GetName
```

<a id="sym-534450"></a>

## Ort::detail::ConstGraphImpl::GetModelPath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3327 · prototype

```
std::basic_string<ORTCHAR_T> Ort::detail::ConstGraphImpl::GetModelPath() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534935)

Комментарий исходника

```
<Wraps OrtApi::Graph_GetModelPath
```

<a id="sym-534451"></a>

## Ort::detail::ConstGraphImpl::GetOnnxIRVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3329 · prototype

```
int64_t Ort::detail::ConstGraphImpl::GetOnnxIRVersion() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534936)

Комментарий исходника

```
<Wraps OrtApi::Graph_GetOnnxIRVersion
```

<a id="sym-534452"></a>

## Ort::detail::ConstGraphImpl::GetOperatorSets

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3331 · prototype

```
std::vector<OperatorSet> Ort::detail::ConstGraphImpl::GetOperatorSets() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534937)

Комментарий исходника

```
<Wraps OrtApi::Graph_GetOperatorSets
```

<a id="sym-534453"></a>

## Ort::detail::ConstGraphImpl::GetInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3333 · prototype

```
std::vector<ConstValueInfo> Ort::detail::ConstGraphImpl::GetInputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534938)

Комментарий исходника

```
<Wraps OrtApi::Graph_Inputs
```

<a id="sym-534454"></a>

## Ort::detail::ConstGraphImpl::GetOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3335 · prototype

```
std::vector<ConstValueInfo> Ort::detail::ConstGraphImpl::GetOutputs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534939)

Комментарий исходника

```
<Wraps OrtApi::Graph_Outputs
```

<a id="sym-534455"></a>

## Ort::detail::ConstGraphImpl::GetInitializers

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3337 · prototype

```
std::vector<ConstValueInfo> Ort::detail::ConstGraphImpl::GetInitializers() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534940)

Комментарий исходника

```
<Wraps OrtApi::Graph_Initializers
```

<a id="sym-534456"></a>

## Ort::detail::ConstGraphImpl::GetNodes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3339 · prototype

```
std::vector<ConstNode> Ort::detail::ConstGraphImpl::GetNodes() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534941)

Комментарий исходника

```
<Wraps OrtApi::Graph_GetNodes
```

<a id="sym-534457"></a>

## Ort::detail::ConstGraphImpl::GetParentNode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3341 · prototype

```
ConstNode Ort::detail::ConstGraphImpl::GetParentNode() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534942)

Комментарий исходника

```
<Wraps OrtApi::Graph_GetParentGraph
```

<a id="sym-534458"></a>

## Ort::detail::ConstGraphImpl::GetGraphView

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3343 · prototype

```
Graph Ort::detail::ConstGraphImpl::GetGraphView(const std::vector<ConstNode> & nodes) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534943)

Комментарий исходника

```
<Wraps OrtApi::Graph_GetGraphView
```

<a id="sym-534459"></a>

## Ort::detail::ConstGraphImpl::GetModelMetadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3345 · prototype

```
ModelMetadata Ort::detail::ConstGraphImpl::GetModelMetadata() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534933)

Комментарий исходника

```
<Wraps OrtApi::Graph_GetModelMetadata
```

<a id="sym-534460"></a>

## Ort::detail::GraphImpl::SetInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3355 · prototype

```
void Ort::detail::GraphImpl::SetInputs(std::vector<ValueInfo> & inputs)
```

[Разбор связанной реализации](symbols-0535.md#sym-534945)

Комментарий исходника

```
<Wraps GetModelEditorApi().SetGraphInputs()
```

<a id="sym-534461"></a>

## Ort::detail::GraphImpl::SetOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3357 · prototype

```
void Ort::detail::GraphImpl::SetOutputs(std::vector<ValueInfo> & outputs)
```

[Разбор связанной реализации](symbols-0535.md#sym-534948)

Комментарий исходника

```
<Wraps GetModelEditorApi().SetGraphOutputs()
```

<a id="sym-534462"></a>

## Ort::detail::GraphImpl::AddInitializer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3359 · prototype

```
void Ort::detail::GraphImpl::AddInitializer(const std::string & name,Value & initializer,bool data_is_external)
```

[Разбор связанной реализации](symbols-0535.md#sym-534951)

Комментарий исходника

```
<Wraps GetModelEditorApi().AddInitializerToGraph()
```

<a id="sym-534463"></a>

## Ort::detail::GraphImpl::AddNode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3361 · prototype

```
void Ort::detail::GraphImpl::AddNode(Node & node)
```

[Разбор связанной реализации](symbols-0535.md#sym-534952)

Комментарий исходника

```
<Wraps GetModelEditorApi().AddNodeToGraph()
```

<a id="sym-534464"></a>

## Ort::Graph::Graph

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3379 · function

```
Ort::Graph::Graph(std::nullptr_t)
```

AST · строки 3379–3379

```
3379 Пустое тело функции.
```

<a id="sym-534465"></a>

## Ort::Graph::Graph

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3380 · function

```
Ort::Graph::Graph(OrtGraph * p)
```

AST · строки 3380–3380

```
3380 Инициализирует — : GraphImpl<OrtGraph>{p}
3380 Пустое тело функции.
```

<a id="sym-534466"></a>

## Ort::Graph::Graph

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3383 · prototype

```
Ort::Graph::Graph()
```

[Разбор связанной реализации](symbols-0535.md#sym-534954)

Комментарий исходника

```
<Wraps GetModelEditorApi().CreateGraph()
```

<a id="sym-534467"></a>

## Ort::detail::ModelImpl::AddGraph

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3395 · prototype

```
void Ort::detail::ModelImpl::AddGraph(Graph & graph)
```

[Разбор связанной реализации](symbols-0535.md#sym-534953)

Комментарий исходника

```
<Wraps GetModelEditorApi().AddGraphToModel()
```

<a id="sym-534468"></a>

## Ort::Model::Model

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3409 · function

```
Ort::Model::Model(std::nullptr_t)
```

AST · строки 3409–3409

```
3409 Пустое тело функции.
```

<a id="sym-534469"></a>

## Ort::Model::Model

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3410 · function

```
Ort::Model::Model(OrtModel * p)
```

AST · строки 3410–3410

```
3410 Инициализирует — : ModelImpl<OrtModel>{p}
3410 Пустое тело функции.
```

<a id="sym-534470"></a>

## Ort::Model::Model

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3414 · prototype

```
Ort::Model::Model(const std::vector<DomainOpsetPair> & opsets)
```

[Разбор связанной реализации](symbols-0535.md#sym-534955)

Комментарий исходника

```
< Wraps GetModelEditorApi().CreateModel()
```

<a id="sym-534471"></a>

## Ort::detail::ConstKernelDefImpl::GetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3425 · prototype

```
const char * Ort::detail::ConstKernelDefImpl::GetOperatorType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534956)

Комментарий исходника

```
< Wraps OrtEpApi::KernelDef_GetOperatorType
```

<a id="sym-534472"></a>

## Ort::detail::ConstKernelDefImpl::GetDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3428 · prototype

```
const char * Ort::detail::ConstKernelDefImpl::GetDomain() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534957)

Комментарий исходника

```
< Wraps OrtEpApi::KernelDef_GetDomain
```

<a id="sym-534473"></a>

## Ort::detail::ConstKernelDefImpl::GetSinceVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3431 · prototype

```
std::pair<int,int> Ort::detail::ConstKernelDefImpl::GetSinceVersion() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534958)

Комментарий исходника

```
< Wraps OrtEpApi::KernelDef_GetSinceVersion
```

<a id="sym-534474"></a>

## Ort::detail::ConstKernelDefImpl::GetExecutionProvider

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3434 · prototype

```
const char * Ort::detail::ConstKernelDefImpl::GetExecutionProvider() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534959)

Комментарий исходника

```
< Wraps OrtEpApi::KernelDef_GetExecutionProvider
```

<a id="sym-534475"></a>

## Ort::detail::ConstKernelDefImpl::GetInputMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3437 · prototype

```
OrtMemType Ort::detail::ConstKernelDefImpl::GetInputMemType(size_t input_index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534960)

Комментарий исходника

```
< Wraps OrtEpApi::KernelDef_GetInputMemType
```

<a id="sym-534476"></a>

## Ort::detail::ConstKernelDefImpl::GetOutputMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3440 · prototype

```
OrtMemType Ort::detail::ConstKernelDefImpl::GetOutputMemType(size_t output_index) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534961)

Комментарий исходника

```
< Wraps OrtEpApi::KernelDef_GetOutputMemType
```

<a id="sym-534477"></a>

## Ort::KernelDef::KernelDef

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3450 · function

```
Ort::KernelDef::KernelDef(std::nullptr_t)
```

AST · строки 3450–3450

```
3450 Пустое тело функции.
```

<a id="sym-534478"></a>

## Ort::KernelDef::KernelDef

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3451 · function

```
Ort::KernelDef::KernelDef(OrtKernelDef * p)
```

AST · строки 3451–3451

```
3451 Инициализирует — : detail::ConstKernelDefImpl<OrtKernelDef>{p}
3451 Пустое тело функции.
```

<a id="sym-534479"></a>

## Ort::KernelDef::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3453 · function

```
ConstKernelDef Ort::KernelDef::GetConst() const
```

AST · строки 3453–3453

```
3453 Возвращает ConstKernelDef{this->p_}
```

<a id="sym-534480"></a>

## Ort::KernelDefBuilder::KernelDefBuilder

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3461 · prototype

```
Ort::KernelDefBuilder::KernelDefBuilder()
```

[Разбор связанной реализации](symbols-0535.md#sym-534962)

<a id="sym-534481"></a>

## Ort::KernelDefBuilder::KernelDefBuilder

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3462 · function

```
Ort::KernelDefBuilder::KernelDefBuilder(std::nullptr_t)
```

AST · строки 3462–3462

```
3462 Пустое тело функции.
```

<a id="sym-534482"></a>

## Ort::KernelDefBuilder::KernelDefBuilder

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3463 · prototype

```
Ort::KernelDefBuilder::KernelDefBuilder(OrtKernelDefBuilder * ort_kernel_def_builder)
```

[Разбор связанной реализации](symbols-0535.md#sym-534963)

<a id="sym-534483"></a>

## Ort::KernelDefBuilder::SetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3465 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::SetOperatorType(const char * op_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534964)

<a id="sym-534484"></a>

## Ort::KernelDefBuilder::SetDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3466 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::SetDomain(const char * domain)
```

[Разбор связанной реализации](symbols-0535.md#sym-534965)

<a id="sym-534485"></a>

## Ort::KernelDefBuilder::SetSinceVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3467 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::SetSinceVersion(int since_version_start,int since_version_end)
```

[Разбор связанной реализации](symbols-0535.md#sym-534966)

<a id="sym-534486"></a>

## Ort::KernelDefBuilder::SetExecutionProvider

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3468 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::SetExecutionProvider(const char * ep_name)
```

[Разбор связанной реализации](symbols-0535.md#sym-534967)

<a id="sym-534487"></a>

## Ort::KernelDefBuilder::SetInputMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3469 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::SetInputMemType(size_t input_index,OrtMemType mem_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534968)

<a id="sym-534488"></a>

## Ort::KernelDefBuilder::SetOutputMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3470 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::SetOutputMemType(size_t output_index,OrtMemType mem_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534969)

<a id="sym-534489"></a>

## Ort::KernelDefBuilder::AddTypeConstraint

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3471 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::AddTypeConstraint(const char * arg_name,const OrtDataType * data_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534970)

<a id="sym-534490"></a>

## Ort::KernelDefBuilder::AddTypeConstraint

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3472 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::AddTypeConstraint(const char * arg_name,const std::vector<const OrtDataType * > & data_types)
```

[Разбор связанной реализации](symbols-0535.md#sym-534971)

<a id="sym-534491"></a>

## Ort::KernelDefBuilder::AddInputOutputAlias

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3473 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::AddInputOutputAlias(int input_index,int output_index)
```

[Разбор связанной реализации](symbols-0535.md#sym-534972)

<a id="sym-534492"></a>

## Ort::KernelDefBuilder::AddInputOutputAliases

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3474 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::AddInputOutputAliases(const std::vector<int> & input_indices,const std::vector<int> & output_indices)
```

[Разбор связанной реализации](symbols-0535.md#sym-534973)

<a id="sym-534493"></a>

## Ort::KernelDefBuilder::AddInputOutputMutableAlias

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3476 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::AddInputOutputMutableAlias(int input_index,int output_index)
```

[Разбор связанной реализации](symbols-0535.md#sym-534974)

<a id="sym-534494"></a>

## Ort::KernelDefBuilder::AddInputOutputMutableAliases

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3477 · prototype

```
KernelDefBuilder & Ort::KernelDefBuilder::AddInputOutputMutableAliases(const std::vector<int> & input_indices,const std::vector<int> & output_indices)
```

[Разбор связанной реализации](symbols-0535.md#sym-534975)

<a id="sym-534495"></a>

## Ort::KernelDefBuilder::Build

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3480 · prototype

```
KernelDef Ort::KernelDefBuilder::Build()
```

[Разбор связанной реализации](symbols-0535.md#sym-534976)

<a id="sym-534496"></a>

## Ort::KernelRegistry::KernelRegistry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3489 · prototype

```
Ort::KernelRegistry::KernelRegistry()
```

[Разбор связанной реализации](symbols-0535.md#sym-534977)

Комментарий исходника

```
< Wrapper around OrtEpApi::CreateKernelRegistry
```

<a id="sym-534497"></a>

## Ort::KernelRegistry::KernelRegistry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3492 · function

```
Ort::KernelRegistry::KernelRegistry(std::nullptr_t)
```

AST · строки 3492–3492

```
3492 Пустое тело функции.
```

<a id="sym-534498"></a>

## Ort::KernelRegistry::KernelRegistry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3495 · prototype

```
Ort::KernelRegistry::KernelRegistry(OrtKernelRegistry * ort_kernel_registry)
```

[Разбор связанной реализации](symbols-0535.md#sym-534978)

Комментарий исходника

```
< Take ownership of a pointer created with the C API.
```

<a id="sym-534499"></a>

## Ort::KernelRegistry::AddKernel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3498 · prototype

```
Status Ort::KernelRegistry::AddKernel(const OrtKernelDef * kernel_def,OrtKernelCreateFunc kernel_create_func,void * kernel_create_func_state)
```

[Разбор связанной реализации](symbols-0535.md#sym-534979)

Комментарий исходника

```
< Wraps KernelRegistry_AddKernel
```

<a id="sym-534500"></a>

## Ort::detail::SharedPrePackedWeightCacheImpl::StoreWeightData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3509 · prototype

```
Status Ort::detail::SharedPrePackedWeightCacheImpl::StoreWeightData(void ** buffer_data_ptrs,size_t * buffer_sizes,size_t num_buffers)
```

[Разбор связанной реализации](symbols-0535.md#sym-534980)

Комментарий исходника

```
< Wraps SharedPrePackedWeightCache_StoreWeightData
```

<a id="sym-534501"></a>

## Ort::GetEnvConfigEntries

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 3532 · prototype

```
Ort::KeyValuePairs Ort::GetEnvConfigEntries()
```

[Разбор связанной реализации](symbols-0535.md#sym-534981)

Комментарий исходника

```
< Wraps OrtEpApi::GetEnvConfigEntries()
```

<a id="sym-534502"></a>

## Ort::detail::ThrowStatus

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 37 · function

```
void Ort::detail::ThrowStatus(const Status & st)
```

AST · строки 37–41

```
38 Объявляет — std::string error_message = st.GetErrorMessage();
39 Объявляет — OrtErrorCode error_code = st.GetErrorCode();
40 Вызывает ORT_CXX_API_THROW(std::move(error_message), error_code)
```

<a id="sym-534503"></a>

## Ort::ThrowOnError

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 44 · function

```
void Ort::ThrowOnError(OrtStatus * ort_status)
```

AST · строки 44–49

```
45 Если (ort_status)
46   Объявляет — Ort::Status st(ort_status);
47   Вызывает detail::ThrowStatus(st)
```

<a id="sym-534504"></a>

## Ort::ThrowOnError

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 51 · function

```
void Ort::ThrowOnError(const Status & st)
```

AST · строки 51–55

```
52 Если (st)
53   Вызывает detail::ThrowStatus(st)
```

<a id="sym-534505"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 57 · function

```
Ort::Status::Status(OrtStatus * status)
```

AST с фрагментами · строки 57–57

```
57 Инициализирует — : detail::Base<OrtStatus>{status}
57 Пустое тело функции.
```

<a id="sym-534506"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 60 · function

```
Ort::Status::Status(const std::exception & e)
```

AST · строки 60–62

```
61 Записывает в p_ значение GetApi().CreateStatus(ORT_FAIL, e.what())
```

<a id="sym-534507"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 64 · function

```
Ort::Status::Status(const Exception & e)
```

AST · строки 64–66

```
65 Записывает в p_ значение GetApi().CreateStatus(e.GetOrtErrorCode(), e.what())
```

<a id="sym-534508"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 68 · function

```
Ort::Status::Status(const char * message,OrtErrorCode code)
```

AST · строки 68–70

```
69 Записывает в p_ значение GetApi().CreateStatus(code, message)
```

<a id="sym-534509"></a>

## Ort::Status::GetErrorMessage

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 72 · function

```
std::string Ort::Status::GetErrorMessage() const
```

AST · строки 72–75

```
73 Объявляет — std::string message(GetApi().GetErrorMessage(p_));
74 Возвращает message
```

<a id="sym-534510"></a>

## Ort::Status::GetErrorCode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 77 · function

```
OrtErrorCode Ort::Status::GetErrorCode() const
```

AST · строки 77–79

```
78 Возвращает GetApi().GetErrorCode(p_)
```

<a id="sym-534511"></a>

## Ort::Status::IsOK

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 81 · function

```
bool Ort::Status::IsOK() const
```

AST · строки 81–83

```
82 Возвращает (p_ == nullptr)
```

<a id="sym-534512"></a>

## Ort::BFloat16_t::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 158 · function

```
bool Ort::BFloat16_t::operator ==(const BFloat16_t & rhs) const
```

AST · строки 158–164

```
159 Если (IsNaN() || rhs.IsNaN())
161   Возвращает false
163 Возвращает val == rhs.val
```

<a id="sym-534513"></a>

## Ort::BFloat16_t::operator <

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 166 · function

```
bool Ort::BFloat16_t::operator <(const BFloat16_t & rhs) const
```

AST · строки 166–180

```
167 Если (IsNaN() || rhs.IsNaN())
169   Возвращает false
172 Объявляет — const bool left_is_negative = IsNegative();
173 Если (left_is_negative != rhs.IsNegative())
177   Возвращает left_is_negative && !AreZero(*this, rhs)
179 Возвращает (val != rhs.val) && ((val < rhs.val) ^ left_is_negative)
```

<a id="sym-534514"></a>

## Ort::MemoryAllocation::MemoryAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 182 · function

```
Ort::MemoryAllocation::MemoryAllocation(OrtAllocator * allocator,void * p,size_t size)
```

AST · строки 182–184

```
183 Инициализирует — : allocator_(allocator), p_(p), size_(size)
183 Пустое тело функции.
```

<a id="sym-534515"></a>

## Ort::MemoryAllocation::~MemoryAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 186 · function

```
Ort::MemoryAllocation::~MemoryAllocation()
```

AST · строки 186–192

```
187 Если (p_ != nullptr)
189   Объявляет — auto ret = GetApi().AllocatorFree(allocator_, p_);
190   Вызывает static_cast<void>(ret)
```

<a id="sym-534516"></a>

## Ort::MemoryAllocation::MemoryAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 194 · function

```
Ort::MemoryAllocation::MemoryAllocation(MemoryAllocation && o)
```

AST · строки 194–196

```
194 Инициализирует — : allocator_(nullptr), p_(nullptr), size_(0)
195 Записывает в *this значение std::move(o)
```

<a id="sym-534517"></a>

## Ort::MemoryAllocation::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 198 · function

```
MemoryAllocation & Ort::MemoryAllocation::operator =(MemoryAllocation && o)
```

Границы Ctags · строки 198–216

```
199 Объявляет — OrtAllocator* alloc = nullptr;
200 Объявляет — void* p = nullptr;
201 Объявляет — size_t sz = 0;
204 Вызывает std::swap(alloc, allocator_)
205 Вызывает std::swap(p, p_)
206 Вызывает std::swap(sz, size_)
209 Вызывает std::swap(allocator_, o.allocator_)
210 Вызывает std::swap(p_, o.p_)
211 Вызывает std::swap(size_, o.size_)
214 Объявляет — MemoryAllocation this_alloc(alloc, p, sz);
215 Возвращает *this
```

<a id="sym-534518"></a>

## Ort::detail::AllocatorImpl::Alloc

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 221 · function

```
void * Ort::detail::AllocatorImpl::Alloc(size_t size)
```

AST · строки 221–225

```
222 Объявляет — void* out;
223 Вызывает ThrowOnError(GetApi().AllocatorAlloc(this->p_, size, &out))
224 Возвращает out
```

<a id="sym-534519"></a>

## Ort::detail::AllocatorImpl::GetAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 228 · function

```
MemoryAllocation Ort::detail::AllocatorImpl::GetAllocation(size_t size)
```

AST · строки 228–233

```
229 Объявляет — void* out;
230 Вызывает ThrowOnError(GetApi().AllocatorAlloc(this->p_, size, &out))
231 Объявляет — MemoryAllocation result(this->p_, out, size);
232 Возвращает result
```

<a id="sym-534520"></a>

## Ort::detail::AllocatorImpl::Free

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 236 · function

```
void Ort::detail::AllocatorImpl::Free(void * p)
```

AST · строки 236–238

```
237 Вызывает ThrowOnError(GetApi().AllocatorFree(this->p_, p))
```

<a id="sym-534521"></a>

## Ort::detail::AllocatorImpl::GetInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 241 · function

```
ConstMemoryInfo Ort::detail::AllocatorImpl::GetInfo() const
```

AST · строки 241–245

```
242 Объявляет — const OrtMemoryInfo* out;
243 Вызывает ThrowOnError(GetApi().AllocatorGetInfo(this->p_, &out))
244 Возвращает ConstMemoryInfo{out}
```

<a id="sym-534522"></a>

## Ort::detail::AllocatorImpl::GetStats

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 248 · function

```
KeyValuePairs Ort::detail::AllocatorImpl::GetStats() const
```

AST · строки 248–252

```
249 Объявляет — OrtKeyValuePairs* out;
250 Вызывает ThrowOnError(GetApi().AllocatorGetStats(this->p_, &out))
251 Возвращает KeyValuePairs(out)
```

<a id="sym-534523"></a>

## Ort::AllocatorWithDefaultOptions::AllocatorWithDefaultOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 255 · function

```
Ort::AllocatorWithDefaultOptions::AllocatorWithDefaultOptions()
```

AST · строки 255–257

```
256 Вызывает ThrowOnError(GetApi().GetAllocatorWithDefaultOptions(&this->p_))
```

<a id="sym-534524"></a>

## Ort::Allocator::Allocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 259 · function

```
Ort::Allocator::Allocator(const Session & sess,const OrtMemoryInfo * mem_info)
```

AST · строки 259–261

```
260 Вызывает ThrowOnError(GetApi().CreateAllocator(sess, mem_info, &this->p_))
```

<a id="sym-534525"></a>

## Ort::detail::MemoryInfoImpl::GetAllocatorName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 266 · function

```
std::string Ort::detail::MemoryInfoImpl::GetAllocatorName() const
```

AST · строки 266–270

```
267 Объявляет — const char* name = nullptr;
268 Вызывает ThrowOnError(GetApi().MemoryInfoGetName(this->p_, &name))
269 Возвращает std::string(name)
```

<a id="sym-534526"></a>

## Ort::detail::MemoryInfoImpl::GetAllocatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 273 · function

```
OrtAllocatorType Ort::detail::MemoryInfoImpl::GetAllocatorType() const
```

AST · строки 273–277

```
274 Объявляет — OrtAllocatorType type;
275 Вызывает ThrowOnError(GetApi().MemoryInfoGetType(this->p_, &type))
276 Возвращает type
```

<a id="sym-534527"></a>

## Ort::detail::MemoryInfoImpl::GetDeviceId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 280 · function

```
int Ort::detail::MemoryInfoImpl::GetDeviceId() const
```

AST · строки 280–284

```
281 Объявляет — int id = 0;
282 Вызывает ThrowOnError(GetApi().MemoryInfoGetId(this->p_, &id))
283 Возвращает id
```

<a id="sym-534528"></a>

## Ort::detail::MemoryInfoImpl::GetDeviceType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 287 · function

```
OrtMemoryInfoDeviceType Ort::detail::MemoryInfoImpl::GetDeviceType() const
```

AST · строки 287–291

```
288 Объявляет — OrtMemoryInfoDeviceType type;
289 Вызывает GetApi().MemoryInfoGetDeviceType(this->p_, &type)
290 Возвращает type
```

<a id="sym-534529"></a>

## Ort::detail::MemoryInfoImpl::GetMemoryType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 294 · function

```
OrtMemType Ort::detail::MemoryInfoImpl::GetMemoryType() const
```

AST · строки 294–298

```
295 Объявляет — OrtMemType type;
296 Вызывает ThrowOnError(GetApi().MemoryInfoGetMemType(this->p_, &type))
297 Возвращает type
```

<a id="sym-534530"></a>

## Ort::detail::MemoryInfoImpl::GetDeviceMemoryType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 301 · function

```
OrtDeviceMemoryType Ort::detail::MemoryInfoImpl::GetDeviceMemoryType() const
```

AST · строки 301–303

```
302 Возвращает GetApi().MemoryInfoGetDeviceMemType(this->p_)
```

<a id="sym-534531"></a>

## Ort::detail::MemoryInfoImpl::GetVendorId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 306 · function

```
uint32_t Ort::detail::MemoryInfoImpl::GetVendorId() const
```

AST · строки 306–308

```
307 Возвращает GetApi().MemoryInfoGetVendorId(this->p_)
```

<a id="sym-534532"></a>

## Ort::detail::MemoryInfoImpl::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 312 · function

```
bool Ort::detail::MemoryInfoImpl::operator ==(const MemoryInfoImpl<U> & o) const
```

AST · строки 312–316

```
313 Объявляет — int comp_result = 0;
314 Вызывает ThrowOnError(Ort::GetApi().CompareMemoryInfo(this->p_, o, &comp_result))
315 Возвращает comp_result == 0
```

<a id="sym-534533"></a>

## Ort::MemoryInfo::CreateCpu

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 320 · function

```
MemoryInfo Ort::MemoryInfo::CreateCpu(OrtAllocatorType type,OrtMemType mem_type)
```

AST · строки 320–324

```
321 Объявляет — OrtMemoryInfo* p;
322 Вызывает ThrowOnError(GetApi().CreateCpuMemoryInfo(type, mem_type, &p))
323 Возвращает MemoryInfo(p)
```

<a id="sym-534534"></a>

## Ort::MemoryInfo::MemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 326 · function

```
Ort::MemoryInfo::MemoryInfo(const char * name,OrtAllocatorType type,int id,OrtMemType mem_type)
```

AST · строки 326–328

```
327 Вызывает ThrowOnError(GetApi().CreateMemoryInfo(name, type, id, mem_type, &this->p_))
```

<a id="sym-534535"></a>

## Ort::MemoryInfo::MemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 330 · function

```
Ort::MemoryInfo::MemoryInfo(const char * name,OrtMemoryInfoDeviceType device_type,uint32_t vendor_id,uint32_t device_id,OrtDeviceMemoryType mem_type,size_t alignment,OrtAllocatorType allocator_type)
```

AST · строки 330–334

```
332 Вызывает ThrowOnError(GetApi().CreateMemoryInfo_V2(name, device_type, vendor_id, device_id, mem_type, alignment, allocator_type, &this->p_))
```

<a id="sym-534536"></a>

## Ort::detail::ConstIoBindingImpl::GetOutputNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 338 · function

```
std::vector<std::string> Ort::detail::ConstIoBindingImpl::GetOutputNames() const
```

AST · строки 338–341

```
339 Объявляет — AllocatorWithDefaultOptions allocator;
340 Возвращает binding_utils::GetOutputNamesHelper(this->p_, allocator)
```

<a id="sym-534537"></a>

## Ort::detail::ConstIoBindingImpl::GetOutputNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 344 · function

```
std::vector<std::string> Ort::detail::ConstIoBindingImpl::GetOutputNames(OrtAllocator * allocator) const
```

Возвращает результат binding_utils::GetOutputNamesHelper с аргументами this->p_, allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–346

```
345 Возвращает binding_utils::GetOutputNamesHelper(this->p_, allocator)
```

<a id="sym-534538"></a>

## Ort::detail::ConstIoBindingImpl::GetOutputValues

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 349 · function

```
std::vector<Value> Ort::detail::ConstIoBindingImpl::GetOutputValues() const
```

AST · строки 349–352

```
350 Объявляет — AllocatorWithDefaultOptions allocator;
351 Возвращает binding_utils::GetOutputValuesHelper(this->p_, allocator)
```

<a id="sym-534539"></a>

## Ort::detail::ConstIoBindingImpl::GetOutputValues

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 355 · function

```
std::vector<Value> Ort::detail::ConstIoBindingImpl::GetOutputValues(OrtAllocator * allocator) const
```

Возвращает результат binding_utils::GetOutputValuesHelper с аргументами this->p_, allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–357

```
356 Возвращает binding_utils::GetOutputValuesHelper(this->p_, allocator)
```

<a id="sym-534540"></a>

## Ort::detail::IoBindingImpl::BindInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 360 · function

```
void Ort::detail::IoBindingImpl::BindInput(const char * name,const Value & value)
```

AST · строки 360–362

```
361 Вызывает ThrowOnError(GetApi().BindInput(this->p_, name, value))
```

<a id="sym-534541"></a>

## Ort::detail::IoBindingImpl::BindOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 365 · function

```
void Ort::detail::IoBindingImpl::BindOutput(const char * name,const Value & value)
```

AST · строки 365–367

```
366 Вызывает ThrowOnError(GetApi().BindOutput(this->p_, name, value))
```

<a id="sym-534542"></a>

## Ort::detail::IoBindingImpl::BindOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 370 · function

```
void Ort::detail::IoBindingImpl::BindOutput(const char * name,const OrtMemoryInfo * mem_info)
```

AST · строки 370–372

```
371 Вызывает ThrowOnError(GetApi().BindOutputToDevice(this->p_, name, mem_info))
```

<a id="sym-534543"></a>

## Ort::detail::IoBindingImpl::ClearBoundInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 375 · function

```
void Ort::detail::IoBindingImpl::ClearBoundInputs()
```

AST · строки 375–377

```
376 Вызывает GetApi().ClearBoundInputs(this->p_)
```

<a id="sym-534544"></a>

## Ort::detail::IoBindingImpl::ClearBoundOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 380 · function

```
void Ort::detail::IoBindingImpl::ClearBoundOutputs()
```

AST · строки 380–382

```
381 Вызывает GetApi().ClearBoundOutputs(this->p_)
```

<a id="sym-534545"></a>

## Ort::detail::IoBindingImpl::SynchronizeInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 385 · function

```
void Ort::detail::IoBindingImpl::SynchronizeInputs()
```

AST · строки 385–387

```
386 Вызывает ThrowOnError(GetApi().SynchronizeBoundInputs(this->p_))
```

<a id="sym-534546"></a>

## Ort::detail::IoBindingImpl::SynchronizeOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 390 · function

```
void Ort::detail::IoBindingImpl::SynchronizeOutputs()
```

AST · строки 390–392

```
391 Вызывает ThrowOnError(GetApi().SynchronizeBoundOutputs(this->p_))
```

<a id="sym-534547"></a>

## Ort::detail::binding_utils::GetOutputNamesHelper

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 395 · function

```
std::vector<std::string> Ort::detail::binding_utils::GetOutputNamesHelper(const OrtIoBinding * binding,OrtAllocator * allocator)
```

AST · строки 395–420

```
396 Объявляет — std::vector<std::string> result;
397 Объявляет — auto free_fn = detail::AllocatedFree(allocator);
398 Операция — using Ptr = std::unique_ptr<void, decltype(free_fn)>;
400 Объявляет — char* buffer = nullptr;
401 Объявляет — size_t* lengths = nullptr;
402 Объявляет — size_t count = 0;
403 Вызывает ThrowOnError(GetApi().GetBoundOutputNames(binding, allocator, &buffer, &lengths, &count))
405 Если (count == 0)
406   Возвращает result
409 Объявляет — Ptr buffer_g(buffer, free_fn);
410 Объявляет — Ptr lengths_g(lengths, free_fn);
412 Вызывает result.reserve(count)
413 Цикл — for (size_t i = 0; i < count; ++i)
414   Объявляет — auto sz = *lengths;
415   Вызывает result.emplace_back(buffer, sz)
416   Обновляет buffer операцией += с sz
417   Операция — ++lengths
419 Возвращает result
```

<a id="sym-534548"></a>

## Ort::detail::binding_utils::GetOutputValuesHelper

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 422 · function

```
std::vector<Value> Ort::detail::binding_utils::GetOutputValuesHelper(const OrtIoBinding * binding,OrtAllocator * allocator)
```

AST · строки 422–439

```
423 Объявляет — std::vector<Value> result;
424 Объявляет — size_t output_count = 0;
426 Объявляет — OrtValue** output_buffer = nullptr;
427 Вызывает ThrowOnError(GetApi().GetBoundOutputValues(binding, allocator, &output_buffer, &output_count))
428 Если (output_count == 0)
429   Возвращает result
432 Объявляет — std::unique_ptr<void, AllocatedFree> buffer_g(output_buffer, AllocatedFree(allocator));
434 Вызывает result.reserve(output_count)
435 Цикл — for (size_t i = 0; i < output_count; ++i)
436   Вызывает result.emplace_back(output_buffer[i])
438 Возвращает result
```

<a id="sym-534549"></a>

## Ort::IoBinding::IoBinding

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 444 · function

```
Ort::IoBinding::IoBinding(Session & session)
```

AST · строки 444–446

```
445 Вызывает ThrowOnError(GetApi().CreateIoBinding(session, &this->p_))
```

<a id="sym-534550"></a>

## Ort::ArenaCfg::ArenaCfg

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 448 · function

```
Ort::ArenaCfg::ArenaCfg(size_t max_mem,int arena_extend_strategy,int initial_chunk_size_bytes,int max_dead_bytes_per_chunk)
```

AST · строки 448–450

```
449 Вызывает ThrowOnError(GetApi().CreateArenaCfg(max_mem, arena_extend_strategy, initial_chunk_size_bytes, max_dead_bytes_per_chunk, &p_))
```

<a id="sym-534551"></a>

## Ort::ArenaCfg::ArenaCfg

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 452 · function

```
Ort::ArenaCfg::ArenaCfg(const std::unordered_map<std::string,size_t> & arena_config)
```

AST · строки 452–462

```
453 Объявляет — std::vector<const char*> keys;
454 Объявляет — std::vector<size_t> values;
455 Вызывает keys.reserve(arena_config.size())
456 Вызывает values.reserve(arena_config.size())
457 Перебор — for (const auto& kv : arena_config)
458   Вызывает keys.push_back(kv.first.c_str())
459   Вызывает values.push_back(kv.second)
461 Вызывает ThrowOnError(GetApi().CreateArenaCfgV2(keys.data(), values.data(), arena_config.size(), &p_))
```

<a id="sym-534552"></a>

## Ort::ThreadingOptions::ThreadingOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 464 · function

```
Ort::ThreadingOptions::ThreadingOptions()
```

AST · строки 464–466

```
465 Вызывает ThrowOnError(GetApi().CreateThreadingOptions(&p_))
```

<a id="sym-534553"></a>

## Ort::ThreadingOptions::SetGlobalIntraOpNumThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 468 · function

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalIntraOpNumThreads(int intra_op_num_threads)
```

Границы Ctags · строки 468–471

```
469 Вызывает ThrowOnError(GetApi().SetGlobalIntraOpNumThreads(p_, intra_op_num_threads))
470 Возвращает *this
```

<a id="sym-534554"></a>

## Ort::ThreadingOptions::SetGlobalInterOpNumThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 473 · function

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalInterOpNumThreads(int inter_op_num_threads)
```

Границы Ctags · строки 473–476

```
474 Вызывает ThrowOnError(GetApi().SetGlobalInterOpNumThreads(p_, inter_op_num_threads))
475 Возвращает *this
```

<a id="sym-534555"></a>

## Ort::ThreadingOptions::SetGlobalSpinControl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 478 · function

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalSpinControl(int allow_spinning)
```

Границы Ctags · строки 478–481

```
479 Вызывает ThrowOnError(GetApi().SetGlobalSpinControl(p_, allow_spinning))
480 Возвращает *this
```

<a id="sym-534556"></a>

## Ort::ThreadingOptions::SetGlobalDenormalAsZero

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 483 · function

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalDenormalAsZero()
```

Границы Ctags · строки 483–486

```
484 Вызывает ThrowOnError(GetApi().SetGlobalDenormalAsZero(p_))
485 Возвращает *this
```

<a id="sym-534557"></a>

## Ort::ThreadingOptions::SetGlobalCustomCreateThreadFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 488 · function

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalCustomCreateThreadFn(OrtCustomCreateThreadFn ort_custom_create_thread_fn)
```

Границы Ctags · строки 488–491

```
489 Вызывает ThrowOnError(GetApi().SetGlobalCustomCreateThreadFn(p_, ort_custom_create_thread_fn))
490 Возвращает *this
```

<a id="sym-534558"></a>

## Ort::ThreadingOptions::SetGlobalCustomThreadCreationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 493 · function

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalCustomThreadCreationOptions(void * ort_custom_thread_creation_options)
```

Границы Ctags · строки 493–496

```
494 Вызывает ThrowOnError(GetApi().SetGlobalCustomThreadCreationOptions(p_, ort_custom_thread_creation_options))
495 Возвращает *this
```

<a id="sym-534559"></a>

## Ort::ThreadingOptions::SetGlobalCustomJoinThreadFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 498 · function

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalCustomJoinThreadFn(OrtCustomJoinThreadFn ort_custom_join_thread_fn)
```

Границы Ctags · строки 498–501

```
499 Вызывает ThrowOnError(GetApi().SetGlobalCustomJoinThreadFn(p_, ort_custom_join_thread_fn))
500 Возвращает *this
```

<a id="sym-534560"></a>

## Ort::TensorRTProviderOptions::TensorRTProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 503 · function

```
Ort::TensorRTProviderOptions::TensorRTProviderOptions()
```

AST · строки 503–505

```
504 Вызывает ThrowOnError(GetApi().CreateTensorRTProviderOptions(&this->p_))
```

<a id="sym-534561"></a>

## Ort::TensorRTProviderOptions::Update

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 507 · function

```
void Ort::TensorRTProviderOptions::Update(const std::unordered_map<std::string,std::string> & options)
```

AST · строки 507–517

```
508 Объявляет — std::vector<const char*> keys;
509 Объявляет — std::vector<const char*> values;
510 Вызывает keys.reserve(options.size())
511 Вызывает values.reserve(options.size())
512 Перебор — for (const auto& kv : options)
513   Вызывает keys.push_back(kv.first.c_str())
514   Вызывает values.push_back(kv.second.c_str())
516 Вызывает ThrowOnError(GetApi().UpdateTensorRTProviderOptions(p_, keys.data(), values.data(), options.size()))
```

<a id="sym-534562"></a>

## Ort::TensorRTProviderOptions::UpdateWithValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 519 · function

```
void Ort::TensorRTProviderOptions::UpdateWithValue(const char * key,void * value)
```

AST · строки 519–521

```
520 Вызывает ThrowOnError(GetApi().UpdateTensorRTProviderOptionsWithValue(p_, key, value))
```

<a id="sym-534563"></a>

## Ort::TensorRTProviderOptions::GetOptionByName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 523 · function

```
void * Ort::TensorRTProviderOptions::GetOptionByName(const char * name) const
```

AST · строки 523–527

```
524 Объявляет — void* value = nullptr;
525 Вызывает ThrowOnError(GetApi().GetTensorRTProviderOptionsByName(p_, name, &value))
526 Возвращает value
```

<a id="sym-534564"></a>

## Ort::TensorRTProviderOptions::GetTensorRTProviderOptionsAsString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 529 · function

```
std::string Ort::TensorRTProviderOptions::GetTensorRTProviderOptionsAsString() const
```

AST · строки 529–535

```
530 Объявляет — AllocatorWithDefaultOptions allocator;
531 Объявляет — char* options_str = nullptr;
532 Вызывает ThrowOnError(GetApi().GetTensorRTProviderOptionsAsString(p_, allocator, &options_str))
533 Объявляет — std::unique_ptr<void, detail::AllocatedFree> options_str_g(options_str, detail::AllocatedFree(allocator));
534 Возвращает std::string(options_str)
```

<a id="sym-534565"></a>

## Ort::CUDAProviderOptions::CUDAProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 537 · function

```
Ort::CUDAProviderOptions::CUDAProviderOptions()
```

AST · строки 537–539

```
538 Вызывает ThrowOnError(GetApi().CreateCUDAProviderOptions(&this->p_))
```

<a id="sym-534566"></a>

## Ort::CUDAProviderOptions::Update

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 541 · function

```
void Ort::CUDAProviderOptions::Update(const std::unordered_map<std::string,std::string> & options)
```

AST · строки 541–551

```
542 Объявляет — std::vector<const char*> keys;
543 Объявляет — std::vector<const char*> values;
544 Вызывает keys.reserve(options.size())
545 Вызывает values.reserve(options.size())
546 Перебор — for (const auto& kv : options)
547   Вызывает keys.push_back(kv.first.c_str())
548   Вызывает values.push_back(kv.second.c_str())
550 Вызывает ThrowOnError(GetApi().UpdateCUDAProviderOptions(p_, keys.data(), values.data(), options.size()))
```

<a id="sym-534567"></a>

## Ort::CUDAProviderOptions::GetCUDAProviderOptionsAsString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 553 · function

```
std::string Ort::CUDAProviderOptions::GetCUDAProviderOptionsAsString() const
```

AST · строки 553–559

```
554 Объявляет — AllocatorWithDefaultOptions allocator;
555 Объявляет — char* options_str = nullptr;
556 Вызывает ThrowOnError(GetApi().GetCUDAProviderOptionsAsString(p_, allocator, &options_str))
557 Объявляет — std::unique_ptr<void, detail::AllocatedFree> options_str_g(options_str, detail::AllocatedFree(allocator));
558 Возвращает std::string(options_str)
```

<a id="sym-534568"></a>

## Ort::CUDAProviderOptions::UpdateWithValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 561 · function

```
void Ort::CUDAProviderOptions::UpdateWithValue(const char * key,void * value)
```

AST · строки 561–563

```
562 Вызывает ThrowOnError(GetApi().UpdateCUDAProviderOptionsWithValue(p_, key, value))
```

<a id="sym-534569"></a>

## Ort::CUDAProviderOptions::GetOptionByName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 565 · function

```
void * Ort::CUDAProviderOptions::GetOptionByName(const char * name) const
```

AST · строки 565–569

```
566 Объявляет — void* value = nullptr;
567 Вызывает ThrowOnError(GetApi().GetCUDAProviderOptionsByName(p_, name, &value))
568 Возвращает value
```

<a id="sym-534570"></a>

## Ort::PrepackedWeightsContainer::PrepackedWeightsContainer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 571 · function

```
Ort::PrepackedWeightsContainer::PrepackedWeightsContainer()
```

AST · строки 571–573

```
572 Вызывает ThrowOnError(GetApi().CreatePrepackedWeightsContainer(&this->p_))
```

<a id="sym-534571"></a>

## Ort::detail::ConstExternalInitializerInfoImpl::GetFilePath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 578 · function

```
const std::basic_string<ORTCHAR_T> Ort::detail::ConstExternalInitializerInfoImpl::GetFilePath() const
```

AST · строки 578–580

```
579 Возвращает GetApi().ExternalInitializerInfo_GetFilePath(this->p_)
```

<a id="sym-534572"></a>

## Ort::detail::ConstExternalInitializerInfoImpl::GetFileOffset

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 583 · function

```
int64_t Ort::detail::ConstExternalInitializerInfoImpl::GetFileOffset() const
```

AST · строки 583–585

```
584 Возвращает GetApi().ExternalInitializerInfo_GetFileOffset(this->p_)
```

<a id="sym-534573"></a>

## Ort::detail::ConstExternalInitializerInfoImpl::GetByteSize

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 588 · function

```
size_t Ort::detail::ConstExternalInitializerInfoImpl::GetByteSize() const
```

AST · строки 588–590

```
589 Возвращает GetApi().ExternalInitializerInfo_GetByteSize(this->p_)
```

<a id="sym-534574"></a>

## Ort::ExternalInitializerInfo::ExternalInitializerInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 593 · function

```
Ort::ExternalInitializerInfo::ExternalInitializerInfo(const ORTCHAR_T * filepath,int64_t file_offset,size_t byte_size)
```

AST · строки 593–596

```
595 Вызывает ThrowOnError(GetApi().CreateExternalInitializerInfo(filepath, file_offset, byte_size, &this->p_))
```

<a id="sym-534575"></a>

## Ort::ExternalInitializerInfo::Create

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 598 · function

```
Status Ort::ExternalInitializerInfo::Create(const ORTCHAR_T * filepath,int64_t file_offset,size_t byte_size,ExternalInitializerInfo & out)
```

AST · строки 598–609

```
600 Объявляет — OrtExternalInitializerInfo* info = nullptr;
601 Объявляет — OrtStatus* status = GetApi().CreateExternalInitializerInfo(filepath, file_offset, byte_size, &info);
602 Если (status != nullptr)
603   Возвращает Status{status}
606 Записывает в out значение ExternalInitializerInfo(info)
608 Возвращает Status{nullptr}
```

<a id="sym-534576"></a>

## Ort::detail::KeyValuePairsImpl::GetValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 613 · function

```
const char * Ort::detail::KeyValuePairsImpl::GetValue(const char * key) const
```

AST · строки 613–615

```
614 Возвращает GetApi().GetKeyValue(this->p_, key)
```

<a id="sym-534577"></a>

## Ort::detail::KeyValuePairsImpl::GetKeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 618 · function

```
std::unordered_map<std::string,std::string> Ort::detail::KeyValuePairsImpl::GetKeyValuePairs() const
```

AST · строки 618–633

```
619 Объявляет — std::unordered_map<std::string, std::string> out;
621 Объявляет — size_t num_pairs = 0;
622 Объявляет — const char* const* keys = nullptr;
623 Объявляет — const char* const* values = nullptr;
624 Вызывает GetApi().GetKeyValuePairs(this->p_, &keys, &values, &num_pairs)
625 Если (num_pairs > 0)
626   Вызывает out.reserve(num_pairs)
627   Цикл — for (size_t i = 0; i < num_pairs; ++i)
628     Вызывает out.emplace(keys[i], values[i])
632 Возвращает out
```

<a id="sym-534578"></a>

## Ort::detail::KeyValuePairsImpl::GetKeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 636 · function

```
void Ort::detail::KeyValuePairsImpl::GetKeyValuePairs(std::vector<const char * > & keys,std::vector<const char * > & values) const
```

AST · строки 636–651

```
638 Вызывает keys.clear()
639 Вызывает values.clear()
641 Объявляет — size_t num_pairs = 0;
642 Объявляет — const char* const* keys_ptr = nullptr;
643 Объявляет — const char* const* values_ptr = nullptr;
644 Вызывает GetApi().GetKeyValuePairs(this->p_, &keys_ptr, &values_ptr, &num_pairs)
645 Если (num_pairs > 0)
646   Вызывает keys.resize(num_pairs)
647   Вызывает values.resize(num_pairs)
648   Вызывает std::copy(keys_ptr, keys_ptr + num_pairs, keys.begin())
649   Вызывает std::copy(values_ptr, values_ptr + num_pairs, values.begin())
```

<a id="sym-534579"></a>

## Ort::KeyValuePairs::KeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 654 · function

```
Ort::KeyValuePairs::KeyValuePairs()
```

AST · строки 654–656

```
655 Вызывает GetApi().CreateKeyValuePairs(&p_)
```

<a id="sym-534580"></a>

## Ort::KeyValuePairs::KeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 658 · function

```
Ort::KeyValuePairs::KeyValuePairs(const std::unordered_map<std::string,std::string> & kv_pairs)
```

AST · строки 658–663

```
659 Вызывает GetApi().CreateKeyValuePairs(&p_)
660 Перебор — for (const auto& kv : kv_pairs)
661   Вызывает GetApi().AddKeyValuePair(this->p_, kv.first.c_str(), kv.second.c_str())
```

<a id="sym-534581"></a>

## Ort::KeyValuePairs::Add

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 665 · function

```
void Ort::KeyValuePairs::Add(const char * key,const char * value)
```

AST · строки 665–667

```
666 Вызывает GetApi().AddKeyValuePair(this->p_, key, value)
```

<a id="sym-534582"></a>

## Ort::KeyValuePairs::Remove

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 669 · function

```
void Ort::KeyValuePairs::Remove(const char * key)
```

AST · строки 669–671

```
670 Вызывает GetApi().RemoveKeyValuePair(this->p_, key)
```

<a id="sym-534583"></a>

## Ort::detail::SyncStreamImpl::GetHandle

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 675 · function

```
void * Ort::detail::SyncStreamImpl::GetHandle()
```

AST · строки 675–677

```
676 Возвращает GetApi().SyncStream_GetHandle(this->p_)
```

<a id="sym-534584"></a>

## Ort::detail::HardwareDeviceImpl::Type

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 682 · function

```
OrtHardwareDeviceType Ort::detail::HardwareDeviceImpl::Type() const
```

AST · строки 682–684

```
683 Возвращает GetApi().HardwareDevice_Type(this->p_)
```

<a id="sym-534585"></a>

## Ort::detail::HardwareDeviceImpl::VendorId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 687 · function

```
uint32_t Ort::detail::HardwareDeviceImpl::VendorId() const
```

AST · строки 687–689

```
688 Возвращает GetApi().HardwareDevice_VendorId(this->p_)
```

<a id="sym-534586"></a>

## Ort::detail::HardwareDeviceImpl::DeviceId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 692 · function

```
uint32_t Ort::detail::HardwareDeviceImpl::DeviceId() const
```

AST · строки 692–694

```
693 Возвращает GetApi().HardwareDevice_DeviceId(this->p_)
```

<a id="sym-534587"></a>

## Ort::detail::HardwareDeviceImpl::Vendor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 697 · function

```
const char * Ort::detail::HardwareDeviceImpl::Vendor() const
```

AST · строки 697–699

```
698 Возвращает GetApi().HardwareDevice_Vendor(this->p_)
```

<a id="sym-534588"></a>

## Ort::detail::HardwareDeviceImpl::Metadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 702 · function

```
ConstKeyValuePairs Ort::detail::HardwareDeviceImpl::Metadata() const
```

AST · строки 702–704

```
703 Возвращает ConstKeyValuePairs{GetApi().HardwareDevice_Metadata(this->p_)}
```

<a id="sym-534589"></a>

## Ort::detail::EpDeviceImpl::EpName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 707 · function

```
const char * Ort::detail::EpDeviceImpl::EpName() const
```

AST · строки 707–709

```
708 Возвращает GetApi().EpDevice_EpName(this->p_)
```

<a id="sym-534590"></a>

## Ort::detail::EpDeviceImpl::EpVendor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 712 · function

```
const char * Ort::detail::EpDeviceImpl::EpVendor() const
```

AST · строки 712–714

```
713 Возвращает GetApi().EpDevice_EpVendor(this->p_)
```

<a id="sym-534591"></a>

## Ort::detail::EpDeviceImpl::EpMetadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 717 · function

```
ConstKeyValuePairs Ort::detail::EpDeviceImpl::EpMetadata() const
```

AST · строки 717–719

```
718 Возвращает ConstKeyValuePairs(GetApi().EpDevice_EpMetadata(this->p_))
```

<a id="sym-534592"></a>

## Ort::detail::EpDeviceImpl::EpOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 722 · function

```
ConstKeyValuePairs Ort::detail::EpDeviceImpl::EpOptions() const
```

AST · строки 722–724

```
723 Возвращает ConstKeyValuePairs(GetApi().EpDevice_EpOptions(this->p_))
```

<a id="sym-534593"></a>

## Ort::detail::EpDeviceImpl::Device

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 727 · function

```
ConstHardwareDevice Ort::detail::EpDeviceImpl::Device() const
```

AST · строки 727–729

```
728 Возвращает ConstHardwareDevice(GetApi().EpDevice_Device(this->p_))
```

<a id="sym-534594"></a>

## Ort::detail::EpDeviceImpl::GetMemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 732 · function

```
ConstMemoryInfo Ort::detail::EpDeviceImpl::GetMemoryInfo(OrtDeviceMemoryType memory_type) const
```

AST · строки 732–735

```
733 Объявляет — const auto* mem_info = GetApi().EpDevice_MemoryInfo(this->p_, memory_type);
734 Возвращает ConstMemoryInfo{mem_info}
```

<a id="sym-534595"></a>

## Ort::detail::EpDeviceImpl::CreateSyncStream

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 738 · function

```
SyncStream Ort::detail::EpDeviceImpl::CreateSyncStream(ConstKeyValuePairs stream_options) const
```

AST · строки 738–742

```
739 Объявляет — OrtSyncStream* stream = nullptr;
740 Вызывает ThrowOnError(GetApi().CreateSyncStreamForEpDevice(this->p_, stream_options, &stream))
741 Возвращает SyncStream{stream}
```

<a id="sym-534596"></a>

## Ort::EpDevice::EpDevice

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 745 · function

```
Ort::EpDevice::EpDevice(OrtEpFactory & ep_factory,ConstHardwareDevice & hardware_device,ConstKeyValuePairs ep_metadata,ConstKeyValuePairs ep_options)
```

AST · строки 745–748

```
747 Вызывает ThrowOnError(GetEpApi().CreateEpDevice(&ep_factory, hardware_device, ep_metadata, ep_options, &p_))
```

<a id="sym-534597"></a>

## Ort::detail::EpAssignedSubgraphImpl::GetEpName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 752 · function

```
std::string Ort::detail::EpAssignedSubgraphImpl::GetEpName() const
```

AST · строки 752–758

```
753 Объявляет — const char* ep_name = nullptr;
756 Вызывает ThrowOnError(GetApi().EpAssignedSubgraph_GetEpName(this->p_, &ep_name))
757 Возвращает std::string(ep_name)
```

<a id="sym-534598"></a>

## Ort::detail::EpAssignedSubgraphImpl::GetNodes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 761 · function

```
std::vector<ConstEpAssignedNode> Ort::detail::EpAssignedSubgraphImpl::GetNodes() const
```

AST · строки 761–775

```
762 Объявляет — size_t num_ep_nodes = 0;
763 Объявляет — const OrtEpAssignedNode* const* ep_node_ptrs = nullptr;
764 Вызывает ThrowOnError(GetApi().EpAssignedSubgraph_GetNodes(this->p_, &ep_node_ptrs, &num_ep_nodes))
766 Объявляет — std::vector<ConstEpAssignedNode> ep_nodes;
767 Если (num_ep_nodes > 0)
768   Вызывает ep_nodes.reserve(num_ep_nodes)
769   Цикл — for (size_t i = 0; i < num_ep_nodes; ++i)
770     Вызывает ep_nodes.emplace_back(ep_node_ptrs[i])
774 Возвращает ep_nodes
```

<a id="sym-534599"></a>

## Ort::detail::EpAssignedNodeImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 778 · function

```
std::string Ort::detail::EpAssignedNodeImpl::GetName() const
```

AST · строки 778–784

```
779 Объявляет — const char* node_name = nullptr;
782 Вызывает ThrowOnError(GetApi().EpAssignedNode_GetName(this->p_, &node_name))
783 Возвращает std::string(node_name)
```

<a id="sym-534600"></a>

## Ort::detail::EpAssignedNodeImpl::GetDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 787 · function

```
std::string Ort::detail::EpAssignedNodeImpl::GetDomain() const
```

AST · строки 787–793

```
788 Объявляет — const char* domain = nullptr;
791 Вызывает ThrowOnError(GetApi().EpAssignedNode_GetDomain(this->p_, &domain))
792 Возвращает std::string(domain)
```

<a id="sym-534601"></a>

## Ort::detail::EpAssignedNodeImpl::GetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 796 · function

```
std::string Ort::detail::EpAssignedNodeImpl::GetOperatorType() const
```

AST · строки 796–802

```
797 Объявляет — const char* op_type = nullptr;
800 Вызывает ThrowOnError(GetApi().EpAssignedNode_GetOperatorType(this->p_, &op_type))
801 Возвращает std::string(op_type)
```

<a id="sym-534602"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 805 · function

```
Ort::Env::Env(OrtLoggingLevel logging_level,_In_ const char * logid)
```

AST · строки 805–812

```
806 Вызывает ThrowOnError(GetApi().CreateEnv(logging_level, logid, &p_))
807 Если (strcmp(logid, "onnxruntime-node") == 0)
808   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_NODEJS))
809 Иначе
810   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_CPLUSPLUS))
```

<a id="sym-534603"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 814 · function

```
Ort::Env::Env(OrtLoggingLevel logging_level,const char * logid,OrtLoggingFunction logging_function,void * logger_param)
```

AST · строки 814–821

```
815 Вызывает ThrowOnError(GetApi().CreateEnvWithCustomLogger(logging_function, logger_param, logging_level, logid, &p_))
816 Если (strcmp(logid, "onnxruntime-node") == 0)
817   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_NODEJS))
818 Иначе
819   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_CPLUSPLUS))
```

<a id="sym-534604"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 823 · function

```
Ort::Env::Env(const OrtThreadingOptions * tp_options,OrtLoggingLevel logging_level,_In_ const char * logid)
```

AST · строки 823–830

```
824 Вызывает ThrowOnError(GetApi().CreateEnvWithGlobalThreadPools(logging_level, logid, tp_options, &p_))
825 Если (strcmp(logid, "onnxruntime-node") == 0)
826   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_NODEJS))
827 Иначе
828   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_CPLUSPLUS))
```

<a id="sym-534605"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 832 · function

```
Ort::Env::Env(const OrtThreadingOptions * tp_options,OrtLoggingFunction logging_function,void * logger_param,OrtLoggingLevel logging_level,_In_ const char * logid)
```

AST · строки 832–840

```
834 Вызывает ThrowOnError(GetApi().CreateEnvWithCustomLoggerAndGlobalThreadPools(logging_function, logger_param, logging_level, logid, tp_options, &p_))
835 Если (strcmp(logid, "onnxruntime-node") == 0)
836   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_NODEJS))
837 Иначе
838   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_CPLUSPLUS))
```

<a id="sym-534606"></a>

## Ort::Env::Env

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 842 · function

```
Ort::Env::Env(const OrtEnvCreationOptions * options)
```

AST · строки 842–849

```
843 Вызывает ThrowOnError(GetApi().CreateEnvWithOptions(options, &p_))
844 Если (strcmp(options->log_id, "onnxruntime-node") == 0)
845   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_NODEJS))
846 Иначе
847   Вызывает ThrowOnError(GetApi().SetLanguageProjection(p_, OrtLanguageProjection::ORT_PROJECTION_CPLUSPLUS))
```

<a id="sym-534607"></a>

## Ort::Env::EnableTelemetryEvents

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 851 · function

```
Env & Ort::Env::EnableTelemetryEvents()
```

Границы Ctags · строки 851–854

```
852 Вызывает ThrowOnError(GetApi().EnableTelemetryEvents(p_))
853 Возвращает *this
```

<a id="sym-534608"></a>

## Ort::Env::DisableTelemetryEvents

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 856 · function

```
Env & Ort::Env::DisableTelemetryEvents()
```

Границы Ctags · строки 856–859

```
857 Вызывает ThrowOnError(GetApi().DisableTelemetryEvents(p_))
858 Возвращает *this
```

<a id="sym-534609"></a>

## Ort::Env::UpdateEnvWithCustomLogLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 861 · function

```
Env & Ort::Env::UpdateEnvWithCustomLogLevel(OrtLoggingLevel log_severity_level)
```

Границы Ctags · строки 861–864

```
862 Вызывает ThrowOnError(GetApi().UpdateEnvWithCustomLogLevel(p_, log_severity_level))
863 Возвращает *this
```

<a id="sym-534610"></a>

## Ort::Env::CreateAndRegisterAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 866 · function

```
Env & Ort::Env::CreateAndRegisterAllocator(const OrtMemoryInfo * mem_info,const OrtArenaCfg * arena_cfg)
```

Границы Ctags · строки 866–869

```
867 Вызывает ThrowOnError(GetApi().CreateAndRegisterAllocator(p_, mem_info, arena_cfg))
868 Возвращает *this
```

<a id="sym-534611"></a>

## Ort::Env::CreateAndRegisterAllocatorV2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 871 · function

```
Env & Ort::Env::CreateAndRegisterAllocatorV2(const std::string & provider_type,const OrtMemoryInfo * mem_info,const std::unordered_map<std::string,std::string> & options,const OrtArenaCfg * arena_cfg)
```

Границы Ctags · строки 871–884

```
872 Объявляет — std::vector<const char*> keys, values;
873 Объявляет — auto num_entries = options.size();
874 Если (num_entries > 0)
875   Вызывает keys.reserve(num_entries)
876   Вызывает values.reserve(num_entries)
877   Перебор — for (const auto& entry : options)
878     Вызывает keys.push_back(entry.first.c_str())
879     Вызывает values.push_back(entry.second.c_str())
882 Вызывает ThrowOnError(GetApi().CreateAndRegisterAllocatorV2(p_, provider_type.c_str(), mem_info, arena_cfg, keys.data(), values.data(), num_entries))
883 Возвращает *this
```

<a id="sym-534612"></a>

## Ort::Env::RegisterAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 886 · function

```
Env & Ort::Env::RegisterAllocator(OrtAllocator * allocator)
```

Границы Ctags · строки 886–889

```
887 Вызывает ThrowOnError(GetApi().RegisterAllocator(p_, allocator))
888 Возвращает *this
```

<a id="sym-534613"></a>

## Ort::Env::UnregisterAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 891 · function

```
Env & Ort::Env::UnregisterAllocator(const OrtMemoryInfo * mem_info)
```

Границы Ctags · строки 891–894

```
892 Вызывает ThrowOnError(GetApi().UnregisterAllocator(p_, mem_info))
893 Возвращает *this
```

<a id="sym-534614"></a>

## Ort::Env::RegisterExecutionProviderLibrary

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 896 · function

```
Env & Ort::Env::RegisterExecutionProviderLibrary(const char * registration_name,const std::basic_string<ORTCHAR_T> & path)
```

Границы Ctags · строки 896–900

```
898 Вызывает ThrowOnError(GetApi().RegisterExecutionProviderLibrary(p_, registration_name, path.c_str()))
899 Возвращает *this
```

<a id="sym-534615"></a>

## Ort::Env::UnregisterExecutionProviderLibrary

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 902 · function

```
Env & Ort::Env::UnregisterExecutionProviderLibrary(const char * registration_name)
```

Границы Ctags · строки 902–905

```
903 Вызывает ThrowOnError(GetApi().UnregisterExecutionProviderLibrary(p_, registration_name))
904 Возвращает *this
```

<a id="sym-534616"></a>

## Ort::Env::GetEpDevices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 907 · function

```
std::vector<ConstEpDevice> Ort::Env::GetEpDevices() const
```

AST · строки 907–921

```
908 Объявляет — size_t num_devices = 0;
909 Объявляет — const OrtEpDevice* const* device_ptrs = nullptr;
910 Вызывает ThrowOnError(GetApi().GetEpDevices(p_, &device_ptrs, &num_devices))
912 Объявляет — std::vector<ConstEpDevice> devices;
913 Если (num_devices > 0)
914   Вызывает devices.reserve(num_devices)
915   Цикл — for (size_t i = 0; i < num_devices; ++i)
916     Вызывает devices.emplace_back(device_ptrs[i])
920 Возвращает devices
```

<a id="sym-534617"></a>

## Ort::Env::CopyTensors

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 923 · function

```
Status Ort::Env::CopyTensors(const std::vector<Value> & src_tensors,const std::vector<Value> & dst_tensors,OrtSyncStream * stream) const
```

AST · строки 923–937

```
926 Если (src_tensors.size() != dst_tensors.size())
927   Возвращает Status("Source and destination tensor vectors must have the same size", ORT_INVALID_ARGUMENT)
929 Если (src_tensors.empty())
930   Возвращает Status(nullptr)
933 Объявляет — const OrtValue* const* src_tensors_ptr = reinterpret_cast<const OrtValue* const*>(src_tensors.data());
934 Объявляет — OrtValue* const* dst_tensors_ptr = reinterpret_cast<OrtValue* const*>(dst_tensors.data());
935 Объявляет — OrtStatus* status = GetApi().CopyTensors(p_, src_tensors_ptr, dst_tensors_ptr, stream, src_tensors.size());
936 Возвращает Status(status)
```

<a id="sym-534618"></a>

## Ort::Env::CreateSharedAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 939 · function

```
UnownedAllocator Ort::Env::CreateSharedAllocator(const OrtEpDevice * ep_device,OrtDeviceMemoryType mem_type,OrtAllocatorType allocator_type,const OrtKeyValuePairs * allocator_options)
```

AST · строки 939–945

```
942 Объявляет — OrtAllocator* p;
943 Вызывает ThrowOnError(GetApi().CreateSharedAllocator(p_, ep_device, mem_type, allocator_type, allocator_options, &p))
944 Возвращает UnownedAllocator{p}
```

<a id="sym-534619"></a>

## Ort::Env::GetSharedAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 947 · function

```
UnownedAllocator Ort::Env::GetSharedAllocator(const OrtMemoryInfo * mem_info)
```

AST · строки 947–951

```
948 Объявляет — OrtAllocator* p;
949 Вызывает ThrowOnError(GetApi().GetSharedAllocator(p_, mem_info, &p))
950 Возвращает UnownedAllocator{p}
```

<a id="sym-534620"></a>

## Ort::Env::ReleaseSharedAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 953 · function

```
void Ort::Env::ReleaseSharedAllocator(const OrtEpDevice * ep_device,OrtDeviceMemoryType mem_type)
```

AST · строки 953–956

```
955 Вызывает ThrowOnError(GetApi().ReleaseSharedAllocator(p_, ep_device, mem_type))
```

<a id="sym-534621"></a>

## Ort::CustomOpDomain::CustomOpDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 958 · function

```
Ort::CustomOpDomain::CustomOpDomain(const char * domain)
```

AST · строки 958–960

```
959 Вызывает ThrowOnError(GetApi().CreateCustomOpDomain(domain, &p_))
```

<a id="sym-534622"></a>

## Ort::CustomOpDomain::Add

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 962 · function

```
void Ort::CustomOpDomain::Add(const OrtCustomOp * op)
```

AST · строки 962–964

```
963 Вызывает ThrowOnError(GetApi().CustomOpDomain_Add(p_, op))
```

<a id="sym-534623"></a>

## Ort::GetModelCompatibilityForEpDevices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 966 · function

```
OrtCompiledModelCompatibility Ort::GetModelCompatibilityForEpDevices(const std::vector<ConstEpDevice> & ep_devices,const char * compatibility_info)
```

AST · строки 966–984

```
969 Если (ep_devices.empty())
970   Вызывает ORT_CXX_API_THROW("ep_devices is empty", ORT_INVALID_ARGUMENT)
973 Объявляет — std::vector<const OrtEpDevice*> ptrs;
974 Вызывает ptrs.reserve(ep_devices.size())
975 Перебор — for (const auto& d : ep_devices)
975   Вызывает ptrs.push_back(d)
977 Объявляет — OrtCompiledModelCompatibility status = OrtCompiledModelCompatibility_EP_NOT_APPLICABLE;
978 Вызывает ThrowOnError(GetApi().GetModelCompatibilityForEpDevices( reinterpret_cast<const OrtEpDevice* const*>(ptrs.data()), ptrs.size(), compatibility_info, &status))
983 Возвращает status
```

<a id="sym-534624"></a>

## Ort::GetCompatibilityInfoFromModelAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 986 · function

```
AllocatedStringPtr Ort::GetCompatibilityInfoFromModelAllocated(const ORTCHAR_T * model_path,const char * ep_type,OrtAllocator * allocator)
```

AST · строки 986–991

```
988 Объявляет — char* compat_info = nullptr;
989 Вызывает ThrowOnError(GetApi().GetCompatibilityInfoFromModel(model_path, ep_type, allocator, &compat_info))
990 Возвращает AllocatedStringPtr(compat_info, detail::AllocatedFree(allocator))
```

<a id="sym-534625"></a>

## Ort::GetCompatibilityInfoFromModelBytesAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 993 · function

```
AllocatedStringPtr Ort::GetCompatibilityInfoFromModelBytesAllocated(const void * model_data,size_t model_data_length,const char * ep_type,OrtAllocator * allocator)
```

AST · строки 993–998

```
995 Объявляет — char* compat_info = nullptr;
996 Вызывает ThrowOnError(GetApi().GetCompatibilityInfoFromModelBytes(model_data, model_data_length, ep_type, allocator, &compat_info))
997 Возвращает AllocatedStringPtr(compat_info, detail::AllocatedFree(allocator))
```

<a id="sym-534626"></a>

## Ort::LoraAdapter::CreateLoraAdapter

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1000 · function

```
LoraAdapter Ort::LoraAdapter::CreateLoraAdapter(const std::basic_string<ORTCHAR_T> & adapter_path,OrtAllocator * allocator)
```

AST · строки 1000–1005

```
1002 Объявляет — OrtLoraAdapter* p;
1003 Вызывает ThrowOnError(GetApi().CreateLoraAdapter(adapter_path.c_str(), allocator, &p))
1004 Возвращает LoraAdapter{p}
```

<a id="sym-534627"></a>

## Ort::LoraAdapter::CreateLoraAdapterFromArray

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1007 · function

```
LoraAdapter Ort::LoraAdapter::CreateLoraAdapterFromArray(const void * bytes,size_t num_bytes,OrtAllocator * allocator)
```

AST · строки 1007–1012

```
1009 Объявляет — OrtLoraAdapter* p;
1010 Вызывает ThrowOnError(GetApi().CreateLoraAdapterFromArray(bytes, num_bytes, allocator, &p))
1011 Возвращает LoraAdapter{p}
```

<a id="sym-534628"></a>

## Ort::RunOptions::RunOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1014 · function

```
Ort::RunOptions::RunOptions()
```

AST · строки 1014–1016

```
1015 Вызывает ThrowOnError(GetApi().CreateRunOptions(&p_))
```

<a id="sym-534629"></a>

## Ort::RunOptions::SetRunLogVerbosityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1018 · function

```
RunOptions & Ort::RunOptions::SetRunLogVerbosityLevel(int level)
```

Границы Ctags · строки 1018–1021

```
1019 Вызывает ThrowOnError(GetApi().RunOptionsSetRunLogVerbosityLevel(p_, level))
1020 Возвращает *this
```

<a id="sym-534630"></a>

## Ort::RunOptions::SetRunLogSeverityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1023 · function

```
RunOptions & Ort::RunOptions::SetRunLogSeverityLevel(int level)
```

Границы Ctags · строки 1023–1026

```
1024 Вызывает ThrowOnError(GetApi().RunOptionsSetRunLogSeverityLevel(p_, level))
1025 Возвращает *this
```

<a id="sym-534631"></a>

## Ort::RunOptions::GetRunLogVerbosityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1028 · function

```
int Ort::RunOptions::GetRunLogVerbosityLevel() const
```

AST · строки 1028–1032

```
1029 Объявляет — int out;
1030 Вызывает ThrowOnError(GetApi().RunOptionsGetRunLogVerbosityLevel(p_, &out))
1031 Возвращает out
```

<a id="sym-534632"></a>

## Ort::RunOptions::GetRunLogSeverityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1034 · function

```
int Ort::RunOptions::GetRunLogSeverityLevel() const
```

AST · строки 1034–1038

```
1035 Объявляет — int out;
1036 Вызывает ThrowOnError(GetApi().RunOptionsGetRunLogSeverityLevel(p_, &out))
1037 Возвращает out
```

<a id="sym-534633"></a>

## Ort::RunOptions::SetRunTag

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1040 · function

```
RunOptions & Ort::RunOptions::SetRunTag(const char * run_tag)
```

Границы Ctags · строки 1040–1043

```
1041 Вызывает ThrowOnError(GetApi().RunOptionsSetRunTag(p_, run_tag))
1042 Возвращает *this
```

<a id="sym-534634"></a>

## Ort::RunOptions::GetRunTag

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1045 · function

```
const char * Ort::RunOptions::GetRunTag() const
```

AST · строки 1045–1049

```
1046 Объявляет — const char* out;
1047 Вызывает ThrowOnError(GetApi().RunOptionsGetRunTag(p_, &out))
1048 Возвращает out
```

<a id="sym-534635"></a>

## Ort::RunOptions::AddConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1051 · function

```
RunOptions & Ort::RunOptions::AddConfigEntry(const char * config_key,const char * config_value)
```

Границы Ctags · строки 1051–1054

```
1052 Вызывает ThrowOnError(GetApi().AddRunConfigEntry(p_, config_key, config_value))
1053 Возвращает *this
```

<a id="sym-534636"></a>

## Ort::RunOptions::GetConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1056 · function

```
const char * Ort::RunOptions::GetConfigEntry(const char * config_key)
```

AST · строки 1056–1058

```
1057 Возвращает GetApi().GetRunConfigEntry(p_, config_key)
```

<a id="sym-534637"></a>

## Ort::RunOptions::SetTerminate

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1060 · function

```
RunOptions & Ort::RunOptions::SetTerminate()
```

Границы Ctags · строки 1060–1063

```
1061 Вызывает ThrowOnError(GetApi().RunOptionsSetTerminate(p_))
1062 Возвращает *this
```

<a id="sym-534638"></a>

## Ort::RunOptions::UnsetTerminate

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1065 · function

```
RunOptions & Ort::RunOptions::UnsetTerminate()
```

Границы Ctags · строки 1065–1068

```
1066 Вызывает ThrowOnError(GetApi().RunOptionsUnsetTerminate(p_))
1067 Возвращает *this
```

<a id="sym-534639"></a>

## Ort::RunOptions::AddActiveLoraAdapter

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1070 · function

```
RunOptions & Ort::RunOptions::AddActiveLoraAdapter(const LoraAdapter & adapter)
```

Границы Ctags · строки 1070–1073

```
1071 Вызывает ThrowOnError(GetApi().RunOptionsAddActiveLoraAdapter(p_, adapter))
1072 Возвращает *this
```

<a id="sym-534640"></a>

## Ort::RunOptions::SetSyncStream

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1075 · function

```
RunOptions & Ort::RunOptions::SetSyncStream(OrtSyncStream * stream)
```

Границы Ctags · строки 1075–1078

```
1076 Вызывает GetApi().RunOptionsSetSyncStream(p_, stream)
1077 Возвращает *this
```

<a id="sym-534641"></a>

## Ort::ModelCompilationOptions::ModelCompilationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1080 · function

```
Ort::ModelCompilationOptions::ModelCompilationOptions(const Env & env,const SessionOptions & session_options)
```

AST · строки 1080–1082

```
1081 Вызывает ThrowOnError(GetCompileApi().CreateModelCompilationOptionsFromSessionOptions(env, session_options, &this->p_))
```

<a id="sym-534642"></a>

## Ort::ModelCompilationOptions::ModelCompilationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1084 · function

```
Ort::ModelCompilationOptions::ModelCompilationOptions(const Env & env,ConstSessionOptions session_options)
```

AST · строки 1084–1086

```
1085 Вызывает ThrowOnError(GetCompileApi().CreateModelCompilationOptionsFromSessionOptions(env, session_options, &this->p_))
```

<a id="sym-534643"></a>

## Ort::CompileModel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1088 · function

```
Status Ort::CompileModel(const Env & env,const ModelCompilationOptions & model_compilation_options)
```

AST · строки 1088–1090

```
1089 Возвращает Ort::Status(GetCompileApi().CompileModel(env, model_compilation_options))
```

<a id="sym-534644"></a>

## Ort::ModelCompilationOptions::SetInputModelPath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1092 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetInputModelPath(const ORTCHAR_T * input_model_path)
```

Границы Ctags · строки 1092–1096

```
1094 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetInputModelPath(this->p_, input_model_path))
1095 Возвращает *this
```

<a id="sym-534645"></a>

## Ort::ModelCompilationOptions::SetInputModelFromBuffer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1098 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetInputModelFromBuffer(const void * input_model_data,size_t input_model_data_size)
```

Границы Ctags · строки 1098–1103

```
1100 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetInputModelFromBuffer(this->p_, input_model_data, input_model_data_size))
1102 Возвращает *this
```

<a id="sym-534646"></a>

## Ort::ModelCompilationOptions::SetOutputModelPath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1105 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelPath(const ORTCHAR_T * output_model_path)
```

Границы Ctags · строки 1105–1109

```
1107 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetOutputModelPath(this->p_, output_model_path))
1108 Возвращает *this
```

<a id="sym-534647"></a>

## Ort::ModelCompilationOptions::SetEpContextBinaryInformation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1111 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetEpContextBinaryInformation(const ORTCHAR_T * output_directory,const ORTCHAR_T * model_name)
```

Границы Ctags · строки 1111–1118

```
1113 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetEpContextBinaryInformation( this->p_, output_directory, model_name))
1117 Возвращает *this
```

<a id="sym-534648"></a>

## Ort::ModelCompilationOptions::SetOutputModelExternalInitializersFile

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1120 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelExternalInitializersFile(const ORTCHAR_T * file_path,size_t initializer_size_threshold)
```

Границы Ctags · строки 1120–1127

```
1122 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetOutputModelExternalInitializersFile( this->p_, file_path, initializer_size_threshold))
1126 Возвращает *this
```

<a id="sym-534649"></a>

## Ort::ModelCompilationOptions::SetOutputModelGetInitializerLocationFunc

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1130 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelGetInitializerLocationFunc(OrtGetInitializerLocationFunc get_initializer_location_func,void * state)
```

AST · строки 1130–1137

```
1132 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetOutputModelGetInitializerLocationFunc( this->p_, get_initializer_location_func, state))
1136 Возвращает *this
```

<a id="sym-534650"></a>

## Ort::ModelCompilationOptions::SetOutputModelBuffer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1139 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelBuffer(OrtAllocator * allocator,void ** output_model_buffer_ptr,size_t * output_model_buffer_size_ptr)
```

Границы Ctags · строки 1139–1145

```
1141 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetOutputModelBuffer(this->p_, allocator, output_model_buffer_ptr, output_model_buffer_size_ptr))
1144 Возвращает *this
```

<a id="sym-534651"></a>

## Ort::ModelCompilationOptions::SetOutputModelWriteFunc

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1147 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetOutputModelWriteFunc(OrtWriteBufferFunc write_func,void * state)
```

Границы Ctags · строки 1147–1151

```
1149 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetOutputModelWriteFunc(this->p_, write_func, state))
1150 Возвращает *this
```

<a id="sym-534652"></a>

## Ort::ModelCompilationOptions::SetEpContextEmbedMode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1153 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetEpContextEmbedMode(bool embed_ep_context_in_model)
```

Границы Ctags · строки 1153–1159

```
1155 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetEpContextEmbedMode( this->p_, embed_ep_context_in_model))
1158 Возвращает *this
```

<a id="sym-534653"></a>

## Ort::ModelCompilationOptions::SetFlags

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1161 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetFlags(uint32_t flags)
```

Границы Ctags · строки 1161–1164

```
1162 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetFlags(this->p_, flags))
1163 Возвращает *this
```

<a id="sym-534654"></a>

## Ort::ModelCompilationOptions::SetGraphOptimizationLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1166 · function

```
ModelCompilationOptions & Ort::ModelCompilationOptions::SetGraphOptimizationLevel(GraphOptimizationLevel graph_optimization_level)
```

Границы Ctags · строки 1166–1171

```
1168 Вызывает Ort::ThrowOnError(GetCompileApi().ModelCompilationOptions_SetGraphOptimizationLevel(this->p_, graph_optimization_level))
1170 Возвращает *this
```

<a id="sym-534655"></a>

## Ort::detail::ConstSessionOptionsImpl::Clone

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1176 · function

```
Ort::SessionOptions Ort::detail::ConstSessionOptionsImpl::Clone() const
```

AST · строки 1176–1180

```
1177 Объявляет — OrtSessionOptions* out;
1178 Вызывает ThrowOnError(GetApi().CloneSessionOptions(this->p_, &out))
1179 Возвращает SessionOptions{out}
```

<a id="sym-534656"></a>

## Ort::detail::ConstSessionOptionsImpl::GetConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1183 · function

```
std::string Ort::detail::ConstSessionOptionsImpl::GetConfigEntry(const char * config_key) const
```

AST · строки 1183–1194

```
1184 Объявляет — size_t size = 0;
1186 Вызывает Ort::ThrowOnError(GetApi().GetSessionConfigEntry(this->p_, config_key, nullptr, &size))
1188 Объявляет — std::string out;
1189 Вызывает out.resize(size)
1190 Вызывает Ort::ThrowOnError(GetApi().GetSessionConfigEntry(this->p_, config_key, &out[0], &size))
1191 Вызывает out.resize(size - 1)
1193 Возвращает out
```

<a id="sym-534657"></a>

## Ort::detail::ConstSessionOptionsImpl::HasConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1197 · function

```
bool Ort::detail::ConstSessionOptionsImpl::HasConfigEntry(const char * config_key) const
```

AST · строки 1197–1201

```
1198 Объявляет — int out = 0;
1199 Вызывает Ort::ThrowOnError(GetApi().HasSessionConfigEntry(this->p_, config_key, &out))
1200 Возвращает static_cast<bool>(out)
```

<a id="sym-534658"></a>

## Ort::detail::ConstSessionOptionsImpl::GetConfigEntryOrDefault

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1204 · function

```
std::string Ort::detail::ConstSessionOptionsImpl::GetConfigEntryOrDefault(const char * config_key,const std::string & def) const
```

AST · строки 1204–1211

```
1206 Если (!this->HasConfigEntry(config_key))
1207   Возвращает def
1210 Возвращает this->GetConfigEntry(config_key)
```

<a id="sym-534659"></a>

## Ort::detail::SessionOptionsImpl::SetIntraOpNumThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1214 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetIntraOpNumThreads(int intra_op_num_threads)
```

Границы Ctags · строки 1214–1217

```
1215 Вызывает ThrowOnError(GetApi().SetIntraOpNumThreads(this->p_, intra_op_num_threads))
1216 Возвращает *this
```

<a id="sym-534660"></a>

## Ort::detail::SessionOptionsImpl::SetInterOpNumThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1220 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetInterOpNumThreads(int inter_op_num_threads)
```

Границы Ctags · строки 1220–1223

```
1221 Вызывает ThrowOnError(GetApi().SetInterOpNumThreads(this->p_, inter_op_num_threads))
1222 Возвращает *this
```

<a id="sym-534661"></a>

## Ort::detail::SessionOptionsImpl::SetGraphOptimizationLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1226 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetGraphOptimizationLevel(GraphOptimizationLevel graph_optimization_level)
```

Границы Ctags · строки 1226–1229

```
1227 Вызывает ThrowOnError(GetApi().SetSessionGraphOptimizationLevel(this->p_, graph_optimization_level))
1228 Возвращает *this
```

<a id="sym-534662"></a>

## Ort::detail::SessionOptionsImpl::SetDeterministicCompute

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1232 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetDeterministicCompute(bool value)
```

Границы Ctags · строки 1232–1235

```
1233 Вызывает ThrowOnError(GetApi().SetDeterministicCompute(this->p_, value))
1234 Возвращает *this
```

<a id="sym-534663"></a>

## Ort::detail::SessionOptionsImpl::SetOptimizedModelFilePath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1238 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetOptimizedModelFilePath(const ORTCHAR_T * optimized_model_filepath)
```

Границы Ctags · строки 1238–1241

```
1239 Вызывает ThrowOnError(GetApi().SetOptimizedModelFilePath(this->p_, optimized_model_filepath))
1240 Возвращает *this
```

<a id="sym-534664"></a>

## Ort::detail::SessionOptionsImpl::EnableProfiling

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1244 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::EnableProfiling(const ORTCHAR_T * profile_file_prefix)
```

Границы Ctags · строки 1244–1247

```
1245 Вызывает ThrowOnError(GetApi().EnableProfiling(this->p_, profile_file_prefix))
1246 Возвращает *this
```

<a id="sym-534665"></a>

## Ort::detail::SessionOptionsImpl::DisableProfiling

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1250 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::DisableProfiling()
```

Границы Ctags · строки 1250–1253

```
1251 Вызывает ThrowOnError(GetApi().DisableProfiling(this->p_))
1252 Возвращает *this
```

<a id="sym-534666"></a>

## Ort::detail::SessionOptionsImpl::EnableOrtCustomOps

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1256 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::EnableOrtCustomOps()
```

Границы Ctags · строки 1256–1259

```
1257 Вызывает ThrowOnError(GetApi().EnableOrtCustomOps(this->p_))
1258 Возвращает *this
```

<a id="sym-534667"></a>

## Ort::detail::SessionOptionsImpl::EnableMemPattern

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1262 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::EnableMemPattern()
```

Границы Ctags · строки 1262–1265

```
1263 Вызывает ThrowOnError(GetApi().EnableMemPattern(this->p_))
1264 Возвращает *this
```

<a id="sym-534668"></a>

## Ort::detail::SessionOptionsImpl::DisableMemPattern

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1268 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::DisableMemPattern()
```

Границы Ctags · строки 1268–1271

```
1269 Вызывает ThrowOnError(GetApi().DisableMemPattern(this->p_))
1270 Возвращает *this
```

<a id="sym-534669"></a>

## Ort::detail::SessionOptionsImpl::EnableCpuMemArena

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1274 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::EnableCpuMemArena()
```

Границы Ctags · строки 1274–1277

```
1275 Вызывает ThrowOnError(GetApi().EnableCpuMemArena(this->p_))
1276 Возвращает *this
```

<a id="sym-534670"></a>

## Ort::detail::SessionOptionsImpl::DisableCpuMemArena

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1280 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::DisableCpuMemArena()
```

Границы Ctags · строки 1280–1283

```
1281 Вызывает ThrowOnError(GetApi().DisableCpuMemArena(this->p_))
1282 Возвращает *this
```

<a id="sym-534671"></a>

## Ort::detail::SessionOptionsImpl::SetExecutionMode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1286 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetExecutionMode(ExecutionMode execution_mode)
```

Границы Ctags · строки 1286–1289

```
1287 Вызывает ThrowOnError(GetApi().SetSessionExecutionMode(this->p_, execution_mode))
1288 Возвращает *this
```

<a id="sym-534672"></a>

## Ort::detail::SessionOptionsImpl::SetLoadCancellationFlag

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1292 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetLoadCancellationFlag(bool value)
```

Границы Ctags · строки 1292–1295

```
1293 Вызывает ThrowOnError(GetApi().SessionOptionsSetLoadCancellationFlag(this->p_, value))
1294 Возвращает *this
```

<a id="sym-534673"></a>

## Ort::detail::SessionOptionsImpl::SetLogId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1298 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetLogId(const char * logid)
```

Границы Ctags · строки 1298–1301

```
1299 Вызывает ThrowOnError(GetApi().SetSessionLogId(this->p_, logid))
1300 Возвращает *this
```

<a id="sym-534674"></a>

## Ort::detail::SessionOptionsImpl::SetLogSeverityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1304 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetLogSeverityLevel(int level)
```

Границы Ctags · строки 1304–1307

```
1305 Вызывает ThrowOnError(GetApi().SetSessionLogSeverityLevel(this->p_, level))
1306 Возвращает *this
```

<a id="sym-534675"></a>

## Ort::detail::SessionOptionsImpl::Add

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1310 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::Add(OrtCustomOpDomain * custom_op_domain)
```

Границы Ctags · строки 1310–1313

```
1311 Вызывает ThrowOnError(GetApi().AddCustomOpDomain(this->p_, custom_op_domain))
1312 Возвращает *this
```

<a id="sym-534676"></a>

## Ort::detail::SessionOptionsImpl::AddConfigEntry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1316 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AddConfigEntry(const char * config_key,const char * config_value)
```

Границы Ctags · строки 1316–1319

```
1317 Вызывает ThrowOnError(GetApi().AddSessionConfigEntry(this->p_, config_key, config_value))
1318 Возвращает *this
```

<a id="sym-534677"></a>

## Ort::detail::SessionOptionsImpl::AddInitializer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1322 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AddInitializer(const char * name,const OrtValue * ort_val)
```

Границы Ctags · строки 1322–1325

```
1323 Вызывает ThrowOnError(GetApi().AddInitializer(this->p_, name, ort_val))
1324 Возвращает *this
```

<a id="sym-534678"></a>

## Ort::detail::SessionOptionsImpl::DisablePerSessionThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1328 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::DisablePerSessionThreads()
```

Границы Ctags · строки 1328–1331

```
1329 Вызывает ThrowOnError(GetApi().DisablePerSessionThreads(this->p_))
1330 Возвращает *this
```

<a id="sym-534679"></a>

## Ort::detail::SessionOptionsImpl::AddExternalInitializers

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1334 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AddExternalInitializers(const std::vector<std::string> & names,const std::vector<Value> & ort_values)
```

Границы Ctags · строки 1334–1350

```
1336 Объявляет — const size_t inputs_num = names.size();
1337 Если (inputs_num != ort_values.size())
1338   Вызывает ORT_CXX_API_THROW("Expecting names and ort_values to have the same length", ORT_INVALID_ARGUMENT)
1340 Объявляет — std::vector<const char*> names_ptr;
1341 Объявляет — std::vector<const OrtValue*> ort_values_ptrs;
1342 Вызывает names_ptr.reserve(inputs_num)
1343 Вызывает ort_values_ptrs.reserve(inputs_num)
1344 Цикл — for (size_t i = 0; i < inputs_num; ++i)
1345   Вызывает names_ptr.push_back(names[i].c_str())
1346   Вызывает ort_values_ptrs.push_back(ort_values[i])
1348 Вызывает ThrowOnError(GetApi().AddExternalInitializers(this->p_, names_ptr.data(), ort_values_ptrs.data(), inputs_num))
1349 Возвращает *this
```

<a id="sym-534680"></a>

## Ort::detail::SessionOptionsImpl::AddExternalInitializersFromFilesInMemory

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1353 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AddExternalInitializersFromFilesInMemory(const std::vector<std::basic_string<ORTCHAR_T>> & file_names,const std::vector<char * > & buffer_array,const std::vector<size_t> & file_lengths)
```

Границы Ctags · строки 1353–1371

```
1356 Объявляет — const size_t inputs_num = file_names.size();
1357 Если (inputs_num != buffer_array.size())
1358   Вызывает ORT_CXX_API_THROW("Expecting names and buffer_array to have the same length", ORT_INVALID_ARGUMENT)
1360 Если (inputs_num != file_lengths.size())
1361   Вызывает ORT_CXX_API_THROW("Expecting names and file_lengths to have the same length", ORT_INVALID_ARGUMENT)
1363 Объявляет — std::vector<const ORTCHAR_T*> names_ptr;
1364 Вызывает names_ptr.reserve(inputs_num)
1365 Цикл — for (size_t i = 0; i < inputs_num; ++i)
1366   Вызывает names_ptr.push_back(file_names[i].c_str())
1368 Вызывает ThrowOnError(GetApi().AddExternalInitializersFromFilesInMemory(this->p_, names_ptr.data(), buffer_array.data(), file_lengths.data(), inputs_num))
1370 Возвращает *this
```

<a id="sym-534681"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CPU

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1374 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CPU(int use_arena)
```

Границы Ctags · строки 1374–1377

```
1375 Вызывает ThrowOnError(OrtSessionOptionsAppendExecutionProvider_CPU(this->p_, use_arena))
1376 Возвращает *this
```

<a id="sym-534682"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CUDA

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1380 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CUDA(const OrtCUDAProviderOptions & provider_options)
```

Границы Ctags · строки 1380–1383

```
1381 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_CUDA(this->p_, &provider_options))
1382 Возвращает *this
```

<a id="sym-534683"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CUDA_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1386 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CUDA_V2(const OrtCUDAProviderOptionsV2 & provider_options)
```

Границы Ctags · строки 1386–1389

```
1387 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_CUDA_V2(this->p_, &provider_options))
1388 Возвращает *this
```

<a id="sym-534684"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_ROCM

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1392 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_ROCM(const OrtROCMProviderOptions & provider_options)
```

Границы Ctags · строки 1392–1395

```
1393 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_ROCM(this->p_, &provider_options))
1394 Возвращает *this
```

<a id="sym-534685"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_TensorRT

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1398 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_TensorRT(const OrtTensorRTProviderOptions & provider_options)
```

Границы Ctags · строки 1398–1401

```
1399 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_TensorRT(this->p_, &provider_options))
1400 Возвращает *this
```

<a id="sym-534686"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_TensorRT_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1404 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_TensorRT_V2(const OrtTensorRTProviderOptionsV2 & provider_options)
```

Границы Ctags · строки 1404–1407

```
1405 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_TensorRT_V2(this->p_, &provider_options))
1406 Возвращает *this
```

<a id="sym-534687"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_MIGraphX

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1410 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_MIGraphX(const OrtMIGraphXProviderOptions & provider_options)
```

Границы Ctags · строки 1410–1413

```
1411 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_MIGraphX(this->p_, &provider_options))
1412 Возвращает *this
```

<a id="sym-534688"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CANN

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1416 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_CANN(const OrtCANNProviderOptions & provider_options)
```

Границы Ctags · строки 1416–1419

```
1417 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_CANN(this->p_, &provider_options))
1418 Возвращает *this
```

<a id="sym-534689"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_Dnnl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1422 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_Dnnl(const OrtDnnlProviderOptions & provider_options)
```

Границы Ctags · строки 1422–1425

```
1423 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_Dnnl(this->p_, &provider_options))
1424 Возвращает *this
```

<a id="sym-534690"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1428 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider(const std::string & provider_name,const std::unordered_map<std::string,std::string> & provider_options)
```

Границы Ctags · строки 1428–1447

```
1431 Объявляет — auto num_entries = provider_options.size();
1432 Объявляет — std::vector<const char*> keys, values;
1433 Если (num_entries > 0)
1434   Вызывает keys.reserve(num_entries)
1435   Вызывает values.reserve(num_entries)
1437   Перебор — for (const auto& entry : provider_options)
1438     Вызывает keys.push_back(entry.first.c_str())
1439     Вызывает values.push_back(entry.second.c_str())
1443 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider(this->p_, provider_name.c_str(), keys.data(), values.data(), num_entries))
1446 Возвращает *this
```

<a id="sym-534691"></a>

## Ort::detail::__anonbb6a84780111::SessionOptionsAppendEP

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1451 · function

```
void Ort::detail::__anonbb6a84780111::SessionOptionsAppendEP(detail::SessionOptionsImpl<T> & session_options,Env & env,const std::vector<ConstEpDevice> & ep_devices,const std::vector<const char * > & ep_options_keys,const std::vector<const char * > & ep_options_values)
```

AST · строки 1451–1464

```
1455 Объявляет — std::vector<const OrtEpDevice*> ep_devices_ptrs;
1456 Вызывает ep_devices_ptrs.reserve(ep_devices.size())
1457 Перебор — for (const auto& ep_device : ep_devices)
1458   Вызывает ep_devices_ptrs.push_back(ep_device)
1461 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_V2( session_options, env, ep_devices_ptrs.data(), ep_devices_ptrs.size(), ep_options_keys.data(), ep_options_values.data(), ep_options_keys.size()))
```

<a id="sym-534692"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1468 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_V2(Env & env,const std::vector<ConstEpDevice> & ep_devices,const KeyValuePairs & ep_options)
```

Границы Ctags · строки 1468–1476

```
1470 Объявляет — std::vector<const char*> ep_options_keys, ep_options_values;
1471 Вызывает ep_options.GetKeyValuePairs(ep_options_keys, ep_options_values)
1473 Вызывает SessionOptionsAppendEP(*this, env, ep_devices, ep_options_keys, ep_options_values)
1475 Возвращает *this
```

<a id="sym-534693"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1479 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_V2(Env & env,const std::vector<ConstEpDevice> & ep_devices,const std::unordered_map<std::string,std::string> & ep_options)
```

Границы Ctags · строки 1479–1494

```
1482 Объявляет — std::vector<const char*> ep_options_keys, ep_options_values;
1483 Вызывает ep_options_keys.reserve(ep_options.size())
1484 Вызывает ep_options_values.reserve(ep_options.size())
1486 Перебор — for (const auto& [key, value] : ep_options)
1487   Вызывает ep_options_keys.push_back(key.c_str())
1488   Вызывает ep_options_values.push_back(value.c_str())
1491 Вызывает SessionOptionsAppendEP(*this, env, ep_devices, ep_options_keys, ep_options_values)
1493 Возвращает *this
```

<a id="sym-534694"></a>

## Ort::detail::SessionOptionsImpl::SetEpSelectionPolicy

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1497 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetEpSelectionPolicy(OrtExecutionProviderDevicePolicy policy)
```

Границы Ctags · строки 1497–1500

```
1498 Вызывает ThrowOnError(GetApi().SessionOptionsSetEpSelectionPolicy(this->p_, policy))
1499 Возвращает *this
```

<a id="sym-534695"></a>

## Ort::detail::SessionOptionsImpl::SetEpSelectionPolicy

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1503 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetEpSelectionPolicy(EpSelectionDelegate delegate,void * state)
```

Границы Ctags · строки 1503–1506

```
1504 Вызывает ThrowOnError(GetApi().SessionOptionsSetEpSelectionPolicyDelegate(this->p_, delegate, state))
1505 Возвращает *this
```

<a id="sym-534696"></a>

## Ort::detail::SessionOptionsImpl::SetCustomCreateThreadFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1509 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetCustomCreateThreadFn(OrtCustomCreateThreadFn ort_custom_create_thread_fn)
```

Границы Ctags · строки 1509–1512

```
1510 Вызывает ThrowOnError(GetApi().SessionOptionsSetCustomCreateThreadFn(this->p_, ort_custom_create_thread_fn))
1511 Возвращает *this
```

<a id="sym-534697"></a>

## Ort::detail::SessionOptionsImpl::SetCustomThreadCreationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1515 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetCustomThreadCreationOptions(void * ort_custom_thread_creation_options)
```

Границы Ctags · строки 1515–1518

```
1516 Вызывает ThrowOnError(GetApi().SessionOptionsSetCustomThreadCreationOptions(this->p_, ort_custom_thread_creation_options))
1517 Возвращает *this
```

<a id="sym-534698"></a>

## Ort::detail::SessionOptionsImpl::SetCustomJoinThreadFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1521 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::SetCustomJoinThreadFn(OrtCustomJoinThreadFn ort_custom_join_thread_fn)
```

Границы Ctags · строки 1521–1524

```
1522 Вызывает ThrowOnError(GetApi().SessionOptionsSetCustomJoinThreadFn(this->p_, ort_custom_join_thread_fn))
1523 Возвращает *this
```

<a id="sym-534699"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_OpenVINO

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1527 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_OpenVINO(const OrtOpenVINOProviderOptions & provider_options)
```

Границы Ctags · строки 1527–1530

```
1528 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_OpenVINO(this->p_, &provider_options))
1529 Возвращает *this
```

<a id="sym-534700"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_OpenVINO_V2

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1533 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_OpenVINO_V2(const std::unordered_map<std::string,std::string> & provider_options)
```

Границы Ctags · строки 1533–1550

```
1534 Объявляет — auto num_entries = provider_options.size();
1535 Объявляет — std::vector<const char*> keys, values;
1536 Если (num_entries > 0)
1537   Вызывает keys.reserve(num_entries)
1538   Вызывает values.reserve(num_entries)
1540   Перебор — for (const auto& entry : provider_options)
1541     Вызывает keys.push_back(entry.first.c_str())
1542     Вызывает values.push_back(entry.second.c_str())
1546 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_OpenVINO_V2(this->p_, keys.data(), values.data(), num_entries))
1549 Возвращает *this
```

<a id="sym-534701"></a>

## Ort::detail::SessionOptionsImpl::AppendExecutionProvider_VitisAI

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1553 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AppendExecutionProvider_VitisAI(const std::unordered_map<std::string,std::string> & provider_options)
```

Границы Ctags · строки 1553–1569

```
1554 Объявляет — auto num_entries = provider_options.size();
1555 Объявляет — std::vector<const char*> keys, values;
1556 Если (num_entries > 0)
1557   Вызывает keys.reserve(num_entries)
1558   Вызывает values.reserve(num_entries)
1560   Перебор — for (const auto& entry : provider_options)
1561     Вызывает keys.push_back(entry.first.c_str())
1562     Вызывает values.push_back(entry.second.c_str())
1566 Вызывает ThrowOnError(GetApi().SessionOptionsAppendExecutionProvider_VitisAI(this->p_, keys.data(), values.data(), num_entries))
1568 Возвращает *this
```

<a id="sym-534702"></a>

## Ort::detail::SessionOptionsImpl::RegisterCustomOpsLibrary

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1572 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::RegisterCustomOpsLibrary(const ORTCHAR_T * library_name,const CustomOpConfigs & custom_op_configs)
```

Границы Ctags · строки 1572–1582

```
1576 Перебор — for (const auto& config_iter : custom_op_configs.GetFlattenedConfigs())
1577   Вызывает AddConfigEntry(config_iter.first.c_str(), config_iter.second.c_str())
1580 Вызывает ThrowOnError(GetApi().RegisterCustomOpsLibrary_V2(this->p_, library_name))
1581 Возвращает *this
```

<a id="sym-534703"></a>

## Ort::detail::SessionOptionsImpl::RegisterCustomOpsUsingFunction

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1585 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::RegisterCustomOpsUsingFunction(const char * registration_function_name)
```

Границы Ctags · строки 1585–1588

```
1586 Вызывает ThrowOnError(GetApi().RegisterCustomOpsUsingFunction(this->p_, registration_function_name))
1587 Возвращает *this
```

<a id="sym-534704"></a>

## Ort::detail::SessionOptionsImpl::AddFreeDimensionOverride

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1591 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AddFreeDimensionOverride(const char * dim_denotation,int64_t dim_value)
```

Границы Ctags · строки 1591–1594

```
1592 Вызывает ThrowOnError(GetApi().AddFreeDimensionOverrideByName(this->p_, dim_denotation, dim_value))
1593 Возвращает *this
```

<a id="sym-534705"></a>

## Ort::detail::SessionOptionsImpl::AddFreeDimensionOverrideByName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1597 · function

```
SessionOptionsImpl<T> & Ort::detail::SessionOptionsImpl::AddFreeDimensionOverrideByName(const char * dim_name,int64_t dim_value)
```

Границы Ctags · строки 1597–1600

```
1598 Вызывает ThrowOnError(GetApi().AddFreeDimensionOverrideByName(this->p_, dim_name, dim_value))
1599 Возвращает *this
```

<a id="sym-534706"></a>

## Ort::detail::ConstSessionImpl::GetInputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1604 · function

```
size_t Ort::detail::ConstSessionImpl::GetInputCount() const
```

AST · строки 1604–1608

```
1605 Объявляет — size_t out;
1606 Вызывает ThrowOnError(GetApi().SessionGetInputCount(this->p_, &out))
1607 Возвращает out
```

<a id="sym-534707"></a>

## Ort::detail::ConstSessionImpl::GetOutputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1611 · function

```
size_t Ort::detail::ConstSessionImpl::GetOutputCount() const
```

AST · строки 1611–1615

```
1612 Объявляет — size_t out;
1613 Вызывает ThrowOnError(GetApi().SessionGetOutputCount(this->p_, &out))
1614 Возвращает out
```

<a id="sym-534708"></a>

## Ort::detail::ConstSessionImpl::GetOverridableInitializerCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1618 · function

```
size_t Ort::detail::ConstSessionImpl::GetOverridableInitializerCount() const
```

AST · строки 1618–1622

```
1619 Объявляет — size_t out;
1620 Вызывает ThrowOnError(GetApi().SessionGetOverridableInitializerCount(this->p_, &out))
1621 Возвращает out
```

<a id="sym-534709"></a>

## Ort::detail::ConstSessionImpl::GetInputNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1625 · function

```
std::vector<std::string> Ort::detail::ConstSessionImpl::GetInputNames() const
```

AST · строки 1625–1640

```
1626 Объявляет — AllocatorWithDefaultOptions allocator;
1628 Объявляет — auto num_inputs = GetInputCount();
1629 Объявляет — std::vector<std::string> input_names;
1630 Вызывает input_names.reserve(num_inputs)
1632 Цикл — for (size_t i = 0; i < num_inputs; ++i)
1633   Объявляет — char* name;
1634   Вызывает ThrowOnError(GetApi().SessionGetInputName(this->p_, i, allocator, &name))
1635   Вызывает input_names.emplace_back(name)
1636   Вызывает allocator.Free(name)
1639 Возвращает input_names
```

<a id="sym-534710"></a>

## Ort::detail::ConstSessionImpl::GetOutputNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1643 · function

```
std::vector<std::string> Ort::detail::ConstSessionImpl::GetOutputNames() const
```

AST · строки 1643–1658

```
1644 Объявляет — AllocatorWithDefaultOptions allocator;
1646 Объявляет — auto num_inputs = GetOutputCount();
1647 Объявляет — std::vector<std::string> output_names;
1648 Вызывает output_names.reserve(num_inputs)
1650 Цикл — for (size_t i = 0; i < num_inputs; ++i)
1651   Объявляет — char* name;
1652   Вызывает ThrowOnError(GetApi().SessionGetOutputName(this->p_, i, allocator, &name))
1653   Вызывает output_names.emplace_back(name)
1654   Вызывает allocator.Free(name)
1657 Возвращает output_names
```

<a id="sym-534711"></a>

## Ort::detail::ConstSessionImpl::GetOverridableInitializerNames

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1661 · function

```
std::vector<std::string> Ort::detail::ConstSessionImpl::GetOverridableInitializerNames() const
```

AST · строки 1661–1675

```
1662 Объявляет — AllocatorWithDefaultOptions allocator;
1664 Объявляет — auto num_initializers = GetOverridableInitializerCount();
1665 Объявляет — std::vector<std::string> initializer_names;
1666 Вызывает initializer_names.reserve(num_initializers)
1668 Цикл — for (size_t i = 0; i < num_initializers; ++i)
1669   Объявляет — char* name;
1670   Вызывает ThrowOnError(GetApi().SessionGetOverridableInitializerName(this->p_, i, allocator, &name))
1671   Вызывает initializer_names.emplace_back(name)
1674 Возвращает initializer_names
```

<a id="sym-534712"></a>

## Ort::detail::ConstSessionImpl::GetMemoryInfoForInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1678 · function

```
std::vector<ConstMemoryInfo> Ort::detail::ConstSessionImpl::GetMemoryInfoForInputs() const
```

AST · строки 1678–1693

```
1679 Операция — static_assert(sizeof(ConstMemoryInfo) == sizeof(OrtMemoryInfo*), "ConstMemoryInfo must be compatible with OrtMemoryInfo*");
1682 Объявляет — auto num_inputs = GetInputCount();
1683 Объявляет — std::vector<ConstMemoryInfo> mem_infos;
1684 Если (num_inputs > 0)
1685   Вызывает mem_infos.resize(num_inputs)
1687   Вызывает ThrowOnError(GetApi().SessionGetMemoryInfoForInputs(this->p_, reinterpret_cast<const OrtMemoryInfo**>(mem_infos.data()), num_inputs))
1692 Возвращает mem_infos
```

<a id="sym-534713"></a>

## Ort::detail::ConstSessionImpl::GetMemoryInfoForOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1696 · function

```
std::vector<ConstMemoryInfo> Ort::detail::ConstSessionImpl::GetMemoryInfoForOutputs() const
```

AST · строки 1696–1710

```
1697 Операция — static_assert(sizeof(ConstMemoryInfo) == sizeof(OrtMemoryInfo*), "ConstMemoryInfo must be compatible with OrtMemoryInfo*");
1700 Объявляет — auto num_outputs = GetOutputCount();
1701 Объявляет — std::vector<ConstMemoryInfo> mem_infos;
1702 Если (num_outputs > 0)
1703   Вызывает mem_infos.resize(num_outputs)
1705   Вызывает ThrowOnError(GetApi().SessionGetMemoryInfoForOutputs(this->p_, reinterpret_cast<const OrtMemoryInfo**>(mem_infos.data()), num_outputs))
1709 Возвращает mem_infos
```

<a id="sym-534714"></a>

## Ort::detail::ConstSessionImpl::GetInputNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1713 · function

```
AllocatedStringPtr Ort::detail::ConstSessionImpl::GetInputNameAllocated(size_t index,OrtAllocator * allocator) const
```

AST · строки 1713–1717

```
1714 Объявляет — char* out;
1715 Вызывает ThrowOnError(GetApi().SessionGetInputName(this->p_, index, allocator, &out))
1716 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534715"></a>

## Ort::detail::ConstSessionImpl::GetOutputNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1720 · function

```
AllocatedStringPtr Ort::detail::ConstSessionImpl::GetOutputNameAllocated(size_t index,OrtAllocator * allocator) const
```

AST · строки 1720–1724

```
1721 Объявляет — char* out;
1722 Вызывает ThrowOnError(GetApi().SessionGetOutputName(this->p_, index, allocator, &out))
1723 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534716"></a>

## Ort::detail::ConstSessionImpl::GetOverridableInitializerNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1727 · function

```
AllocatedStringPtr Ort::detail::ConstSessionImpl::GetOverridableInitializerNameAllocated(size_t index,OrtAllocator * allocator) const
```

AST · строки 1727–1731

```
1728 Объявляет — char* out;
1729 Вызывает ThrowOnError(GetApi().SessionGetOverridableInitializerName(this->p_, index, allocator, &out))
1730 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534717"></a>

## Ort::detail::ConstSessionImpl::GetEpDeviceForInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1734 · function

```
std::vector<ConstEpDevice> Ort::detail::ConstSessionImpl::GetEpDeviceForInputs() const
```

AST · строки 1734–1744

```
1735 Объявляет — auto num_inputs = GetInputCount();
1736 Объявляет — std::vector<ConstEpDevice> input_devices;
1737 Если (num_inputs > 0)
1738   Вызывает input_devices.resize(num_inputs)
1739   Вызывает ThrowOnError(GetApi().SessionGetEpDeviceForInputs(this->p_, reinterpret_cast<const OrtEpDevice**>(input_devices.data()), num_inputs))
1743 Возвращает input_devices
```

<a id="sym-534718"></a>

## Ort::detail::ConstSessionImpl::GetEpDeviceForOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1747 · function

```
std::vector<ConstEpDevice> Ort::detail::ConstSessionImpl::GetEpDeviceForOutputs() const
```

AST · строки 1747–1757

```
1748 Объявляет — auto num_outputs = GetOutputCount();
1749 Объявляет — std::vector<ConstEpDevice> output_devices;
1750 Если (num_outputs > 0)
1751   Вызывает output_devices.resize(num_outputs)
1752   Вызывает ThrowOnError(GetApi().SessionGetEpDeviceForOutputs(this->p_, reinterpret_cast<const OrtEpDevice**>(output_devices.data()), num_outputs))
1756 Возвращает output_devices
```

<a id="sym-534719"></a>

## Ort::detail::ConstSessionImpl::GetProfilingStartTimeNs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1760 · function

```
uint64_t Ort::detail::ConstSessionImpl::GetProfilingStartTimeNs() const
```

AST · строки 1760–1764

```
1761 Объявляет — uint64_t out;
1762 Вызывает ThrowOnError(GetApi().SessionGetProfilingStartTimeNs(this->p_, &out))
1763 Возвращает out
```

<a id="sym-534720"></a>

## Ort::detail::ConstSessionImpl::GetModelMetadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1767 · function

```
ModelMetadata Ort::detail::ConstSessionImpl::GetModelMetadata() const
```

AST · строки 1767–1771

```
1768 Объявляет — OrtModelMetadata* out;
1769 Вызывает ThrowOnError(GetApi().SessionGetModelMetadata(this->p_, &out))
1770 Возвращает ModelMetadata{out}
```

<a id="sym-534721"></a>

## Ort::detail::ConstSessionImpl::GetInputTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1774 · function

```
TypeInfo Ort::detail::ConstSessionImpl::GetInputTypeInfo(size_t index) const
```

AST · строки 1774–1778

```
1775 Объявляет — OrtTypeInfo* out;
1776 Вызывает ThrowOnError(GetApi().SessionGetInputTypeInfo(this->p_, index, &out))
1777 Возвращает TypeInfo{out}
```

<a id="sym-534722"></a>

## Ort::detail::ConstSessionImpl::GetOutputTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1781 · function

```
TypeInfo Ort::detail::ConstSessionImpl::GetOutputTypeInfo(size_t index) const
```

AST · строки 1781–1785

```
1782 Объявляет — OrtTypeInfo* out;
1783 Вызывает ThrowOnError(GetApi().SessionGetOutputTypeInfo(this->p_, index, &out))
1784 Возвращает TypeInfo{out}
```

<a id="sym-534723"></a>

## Ort::detail::ConstSessionImpl::GetOverridableInitializerTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1788 · function

```
TypeInfo Ort::detail::ConstSessionImpl::GetOverridableInitializerTypeInfo(size_t index) const
```

AST · строки 1788–1792

```
1789 Объявляет — OrtTypeInfo* out;
1790 Вызывает ThrowOnError(GetApi().SessionGetOverridableInitializerTypeInfo(this->p_, index, &out))
1791 Возвращает TypeInfo{out}
```

<a id="sym-534724"></a>

## Ort::detail::ConstSessionImpl::GetOpset

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1796 · function

```
int Ort::detail::ConstSessionImpl::GetOpset(const std::string & domain) const
```

AST · строки 1796–1800

```
1797 Объявляет — int opset;
1798 Вызывает ThrowOnError(GetModelEditorApi().SessionGetOpsetForDomain(this->p_, domain.c_str(), &opset))
1799 Возвращает opset
```

<a id="sym-534725"></a>

## Ort::detail::ConstSessionImpl::GetInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1804 · function

```
std::vector<ValueInfo> Ort::detail::ConstSessionImpl::GetInputs() const
```

AST · строки 1804–1816

```
1805 Объявляет — const std::vector<std::string> input_names = GetInputNames();
1807 Объявляет — std::vector<ValueInfo> inputs;
1808 Вызывает inputs.reserve(input_names.size())
1810 Цикл — for (size_t i = 0; i < input_names.size(); ++i)
1811   Объявляет — auto type_info = GetInputTypeInfo(i);
1812   Вызывает inputs.emplace_back(ValueInfo{input_names[i], type_info.GetConst()})
1815 Возвращает inputs
```

<a id="sym-534726"></a>

## Ort::detail::ConstSessionImpl::GetOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1819 · function

```
std::vector<ValueInfo> Ort::detail::ConstSessionImpl::GetOutputs() const
```

AST · строки 1819–1831

```
1820 Объявляет — const std::vector<std::string> output_names = GetOutputNames();
1822 Объявляет — std::vector<ValueInfo> outputs;
1823 Вызывает outputs.reserve(output_names.size())
1825 Цикл — for (size_t i = 0; i < output_names.size(); ++i)
1826   Объявляет — auto type_info = GetOutputTypeInfo(i);
1827   Вызывает outputs.emplace_back(ValueInfo{output_names[i], type_info.GetConst()})
1830 Возвращает outputs
```

<a id="sym-534727"></a>

## Ort::detail::ConstSessionImpl::GetEpGraphAssignmentInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1834 · function

```
std::vector<ConstEpAssignedSubgraph> Ort::detail::ConstSessionImpl::GetEpGraphAssignmentInfo() const
```

AST · строки 1834–1848

```
1835 Объявляет — size_t num_ep_subgraphs = 0;
1836 Объявляет — const OrtEpAssignedSubgraph* const* ep_subgraph_ptrs = nullptr;
1837 Вызывает ThrowOnError(GetApi().Session_GetEpGraphAssignmentInfo(this->p_, &ep_subgraph_ptrs, &num_ep_subgraphs))
1839 Объявляет — std::vector<ConstEpAssignedSubgraph> ep_subgraphs;
1840 Если (num_ep_subgraphs > 0)
1841   Вызывает ep_subgraphs.reserve(num_ep_subgraphs)
1842   Цикл — for (size_t i = 0; i < num_ep_subgraphs; ++i)
1843     Вызывает ep_subgraphs.emplace_back(ep_subgraph_ptrs[i])
1847 Возвращает ep_subgraphs
```

<a id="sym-534728"></a>

## Ort::detail::SessionImpl::Run

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1851 · function

```
std::vector<Value> Ort::detail::SessionImpl::Run(const RunOptions & run_options,const char * const * input_names,const Value * input_values,size_t input_count,const char * const * output_names,size_t output_count)
```

AST · строки 1851–1859

```
1853 Объявляет — std::vector<Value> output_values;
1854 Вызывает output_values.reserve(output_count)
1855 Цикл — for (size_t i = 0; i < output_count; i++)
1856   Вызывает output_values.emplace_back(nullptr)
1857 Вызывает Run(run_options, input_names, input_values, input_count, output_names, output_values.data(), output_count)
1858 Возвращает output_values
```

<a id="sym-534729"></a>

## Ort::detail::SessionImpl::Run

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1862 · function

```
void Ort::detail::SessionImpl::Run(const RunOptions & run_options,const char * const * input_names,const Value * input_values,size_t input_count,const char * const * output_names,Value * output_values,size_t output_count)
```

AST · строки 1862–1868

```
1864 Операция — static_assert(sizeof(Value) == sizeof(OrtValue*), "Value is really just an array of OrtValue* in memory, so we can reinterpret_cast safely");
1865 Объявляет — auto ort_input_values = reinterpret_cast<const OrtValue* const*>(input_values);
1866 Объявляет — auto ort_output_values = reinterpret_cast<OrtValue**>(output_values);
1867 Вызывает ThrowOnError(GetApi().Run(this->p_, run_options, input_names, ort_input_values, input_count, output_names, output_count, ort_output_values))
```

<a id="sym-534730"></a>

## Ort::detail::SessionImpl::Run

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1871 · function

```
void Ort::detail::SessionImpl::Run(const RunOptions & run_options,const IoBinding & io_binding)
```

AST · строки 1871–1873

```
1872 Вызывает ThrowOnError(GetApi().RunWithBinding(this->p_, run_options, io_binding))
```

<a id="sym-534731"></a>

## Ort::detail::SessionImpl::RunAsync

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1876 · function

```
void Ort::detail::SessionImpl::RunAsync(const RunOptions & run_options,const char * const * input_names,const Value * input_values,size_t input_count,const char * const * output_names,Value * output_values,size_t output_count,RunAsyncCallbackFn callback,void * user_data)
```

AST · строки 1876–1883

```
1878 Объявляет — auto ort_input_values = reinterpret_cast<const OrtValue* const*>(input_values);
1879 Объявляет — auto ort_output_values = reinterpret_cast<OrtValue**>(output_values);
1880 Вызывает ThrowOnError(GetApi().RunAsync(this->p_, run_options, input_names, ort_input_values, input_count, output_names, output_count, ort_output_values, callback, user_data))
```

<a id="sym-534732"></a>

## Ort::detail::SessionImpl::EndProfilingAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1886 · function

```
AllocatedStringPtr Ort::detail::SessionImpl::EndProfilingAllocated(OrtAllocator * allocator)
```

AST · строки 1886–1890

```
1887 Объявляет — char* out = nullptr;
1888 Вызывает ThrowOnError(GetApi().SessionEndProfiling(this->p_, allocator, &out))
1889 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534733"></a>

## Ort::detail::SessionImpl::SetEpDynamicOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1893 · function

```
void Ort::detail::SessionImpl::SetEpDynamicOptions(const char * const * keys,const char * const * values,size_t kv_len)
```

AST · строки 1893–1895

```
1894 Вызывает ThrowOnError(GetApi().SetEpDynamicOptions(this->p_, keys, values, kv_len))
```

<a id="sym-534734"></a>

## Ort::detail::SessionImpl::FinalizeModelEditorSession

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1899 · function

```
void Ort::detail::SessionImpl::FinalizeModelEditorSession(const Model & model,const SessionOptions & options,OrtPrepackedWeightsContainer * prepacked_weights_container)
```

AST · строки 1899–1903

```
1901 Вызывает ThrowOnError(GetModelEditorApi().ApplyModelToModelEditorSession(this->p_, model))
1902 Вызывает ThrowOnError(GetModelEditorApi().FinalizeModelEditorSession(this->p_, options, prepacked_weights_container))
```

<a id="sym-534735"></a>

## Ort::SessionOptions::SessionOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1908 · function

```
Ort::SessionOptions::SessionOptions()
```

AST · строки 1908–1910

```
1909 Вызывает ThrowOnError(GetApi().CreateSessionOptions(&this->p_))
```

<a id="sym-534736"></a>

## Ort::detail::MakeCustomOpConfigEntryKey

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1913 · function

```
std::string Ort::detail::MakeCustomOpConfigEntryKey(const char * custom_op_name,const char * config)
```

AST · строки 1913–1921

```
1914 Объявляет — std::string config_key = "custom_op.";
1916 Обновляет config_key операцией += с custom_op_name
1917 Обновляет config_key операцией += с "."
1918 Обновляет config_key операцией += с config
1920 Возвращает config_key
```

<a id="sym-534737"></a>

## Ort::CustomOpConfigs::AddConfig

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1923 · function

```
CustomOpConfigs & Ort::CustomOpConfigs::AddConfig(const char * custom_op_name,const char * config_key,const char * config_value)
```

Границы Ctags · строки 1923–1927

```
1924 Объявляет — const std::string full_flat_key = detail::MakeCustomOpConfigEntryKey(custom_op_name, config_key);
1925 Записывает в flat_configs_[full_flat_key] значение config_value
1926 Возвращает *this
```

<a id="sym-534738"></a>

## Ort::CustomOpConfigs::GetFlattenedConfigs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1929 · function

```
const std::unordered_map<std::string,std::string> & Ort::CustomOpConfigs::GetFlattenedConfigs() const
```

Границы Ctags · строки 1929–1931

```
1930 Возвращает flat_configs_
```

<a id="sym-534739"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1933 · function

```
Ort::Session::Session(const Env & env,const ORTCHAR_T * model_path,const SessionOptions & options)
```

AST · строки 1933–1935

```
1934 Вызывает ThrowOnError(GetApi().CreateSession(env, model_path, options, &this->p_))
```

<a id="sym-534740"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1937 · function

```
Ort::Session::Session(const Env & env,const ORTCHAR_T * model_path,const SessionOptions & options,OrtPrepackedWeightsContainer * prepacked_weights_container)
```

AST · строки 1937–1940

```
1939 Вызывает ThrowOnError(GetApi().CreateSessionWithPrepackedWeightsContainer(env, model_path, options, prepacked_weights_container, &this->p_))
```

<a id="sym-534741"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1942 · function

```
Ort::Session::Session(const Env & env,const void * model_data,size_t model_data_length,const SessionOptions & options)
```

AST · строки 1942–1944

```
1943 Вызывает ThrowOnError(GetApi().CreateSessionFromArray(env, model_data, model_data_length, options, &this->p_))
```

<a id="sym-534742"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1946 · function

```
Ort::Session::Session(const Env & env,const void * model_data,size_t model_data_length,const SessionOptions & options,OrtPrepackedWeightsContainer * prepacked_weights_container)
```

AST · строки 1946–1950

```
1948 Вызывает ThrowOnError(GetApi().CreateSessionFromArrayWithPrepackedWeightsContainer(env, model_data, model_data_length, options, prepacked_weights_container, &this->p_))
```

<a id="sym-534743"></a>

## Ort::Session::Session

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1953 · function

```
Ort::Session::Session(const Env & env,const Model & model,const SessionOptions & options)
```

AST · строки 1953–1955

```
1954 Вызывает ThrowOnError(GetModelEditorApi().CreateSessionFromModel(env, model, options, &this->p_))
```

<a id="sym-534744"></a>

## Ort::Session::CreateModelEditorSession

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1958 · function

```
Session Ort::Session::CreateModelEditorSession(const Env & env,const ORTCHAR_T * model_path,const SessionOptions & options)
```

AST · строки 1958–1963

```
1960 Объявляет — OrtSession* session = nullptr;
1961 Вызывает ThrowOnError(GetModelEditorApi().CreateModelEditorSession(env, model_path, options, &session))
1962 Возвращает Session(session)
```

<a id="sym-534745"></a>

## Ort::Session::CreateModelEditorSession

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1966 · function

```
Session Ort::Session::CreateModelEditorSession(const Env & env,const void * model_data,size_t model_data_length,const SessionOptions & options)
```

AST · строки 1966–1972

```
1968 Объявляет — OrtSession* session = nullptr;
1969 Вызывает ThrowOnError(GetModelEditorApi().CreateModelEditorSessionFromArray(env, model_data, model_data_length, options, &session))
1971 Возвращает Session(session)
```

<a id="sym-534746"></a>

## Ort::FinalizeModelEditorSession

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1974 · prototype

```
void Ort::FinalizeModelEditorSession(const Model & model,const SessionOptions & options,OrtPrepackedWeightsContainer * prepacked_weights_container)
```

Реализация для этой записи пока не установлена.

<a id="sym-534747"></a>

## Ort::ModelMetadata::GetProducerNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1978 · function

```
AllocatedStringPtr Ort::ModelMetadata::GetProducerNameAllocated(OrtAllocator * allocator) const
```

AST · строки 1978–1982

```
1979 Объявляет — char* out;
1980 Вызывает ThrowOnError(GetApi().ModelMetadataGetProducerName(p_, allocator, &out))
1981 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534748"></a>

## Ort::ModelMetadata::GetGraphNameAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1984 · function

```
AllocatedStringPtr Ort::ModelMetadata::GetGraphNameAllocated(OrtAllocator * allocator) const
```

AST · строки 1984–1988

```
1985 Объявляет — char* out;
1986 Вызывает ThrowOnError(GetApi().ModelMetadataGetGraphName(p_, allocator, &out))
1987 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534749"></a>

## Ort::ModelMetadata::GetDomainAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1990 · function

```
AllocatedStringPtr Ort::ModelMetadata::GetDomainAllocated(OrtAllocator * allocator) const
```

AST · строки 1990–1994

```
1991 Объявляет — char* out;
1992 Вызывает ThrowOnError(GetApi().ModelMetadataGetDomain(p_, allocator, &out))
1993 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534750"></a>

## Ort::Ort::ModelMetadata::GetDescriptionAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 1996 · function

```
AllocatedStringPtr Ort::Ort::ModelMetadata::GetDescriptionAllocated(OrtAllocator * allocator) const
```

Границы Ctags · строки 1996–2000

```
1997 Объявляет — char* out;
1998 Вызывает ThrowOnError(GetApi().ModelMetadataGetDescription(p_, allocator, &out))
1999 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534751"></a>

## Ort::ModelMetadata::GetGraphDescriptionAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2002 · function

```
AllocatedStringPtr Ort::ModelMetadata::GetGraphDescriptionAllocated(OrtAllocator * allocator) const
```

AST · строки 2002–2006

```
2003 Объявляет — char* out;
2004 Вызывает ThrowOnError(GetApi().ModelMetadataGetGraphDescription(p_, allocator, &out))
2005 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534752"></a>

## Ort::ModelMetadata::LookupCustomMetadataMapAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2008 · function

```
AllocatedStringPtr Ort::ModelMetadata::LookupCustomMetadataMapAllocated(const char * key,OrtAllocator * allocator) const
```

AST · строки 2008–2012

```
2009 Объявляет — char* out;
2010 Вызывает ThrowOnError(GetApi().ModelMetadataLookupCustomMetadataMap(p_, allocator, key, &out))
2011 Возвращает AllocatedStringPtr(out, detail::AllocatedFree(allocator))
```

<a id="sym-534753"></a>

## Ort::ModelMetadata::GetCustomMetadataMapKeysAllocated

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2014 · function

```
std::vector<AllocatedStringPtr> Ort::ModelMetadata::GetCustomMetadataMapKeysAllocated(OrtAllocator * allocator) const
```

AST · строки 2014–2037

```
2015 Объявляет — auto deletor = detail::AllocatedFree(allocator);
2016 Объявляет — std::vector<AllocatedStringPtr> result;
2018 Объявляет — char** out = nullptr;
2019 Объявляет — int64_t num_keys = 0;
2020 Вызывает ThrowOnError(GetApi().ModelMetadataGetCustomMetadataMapKeys(p_, allocator, &out, &num_keys))
2021 Если (num_keys <= 0)
2022   Возвращает result
2026 Объявляет — std::unique_ptr<void, decltype(deletor)> array_guard(out, deletor);
2028 Объявляет — auto strings_deletor = [&deletor, num_keys](char** out) { for(int64_t i = 0; i < num_keys; ++i) deletor(out[i]); };
2029 Объявляет — std::unique_ptr<char*, decltype(strings_deletor)> strings_guard(out, strings_deletor);
2030 Вызывает result.reserve(static_cast<size_t>(num_keys))
2031 Вызывает strings_guard.release()
2032 Цикл — for (int64_t i = 0; i < num_keys; ++i)
2033   Вызывает result.push_back(AllocatedStringPtr(out[i], deletor))
2036 Возвращает result
```

<a id="sym-534754"></a>

## Ort::ModelMetadata::GetCustomMetadataMapKeysAllocated::__anonbb6a84780202

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2028 · function

```
Ort::ModelMetadata::GetCustomMetadataMapKeysAllocated::__anonbb6a84780202(char** out)
```

Лямбда AST · строки 2028–2028

```
2028 Захват лямбды — [&deletor, num_keys]
2028 Цикл — for(int64_t i = 0; i < num_keys; ++i)
2028   Вызывает deletor(out[i])
```

<a id="sym-534755"></a>

## Ort::ModelMetadata::GetVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2039 · function

```
int64_t Ort::ModelMetadata::GetVersion() const
```

AST · строки 2039–2043

```
2040 Объявляет — int64_t out;
2041 Вызывает ThrowOnError(GetApi().ModelMetadataGetVersion(p_, &out))
2042 Возвращает out
```

<a id="sym-534756"></a>

## Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2045 · function

```
Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo(ONNXTensorElementDataType element_type,const std::vector<int64_t> & dims,const std::vector<std::string> * symbolic_dims)
```

AST · строки 2045–2059

```
2048 Вызывает ThrowOnError(GetApi().CreateTensorTypeAndShapeInfo(&p_))
2049 Вызывает ThrowOnError(GetApi().SetTensorElementType(p_, element_type))
2050 Вызывает ThrowOnError(GetApi().SetDimensions(p_, dims.data(), dims.size()))
2052 Если (symbolic_dims)
2053   Объявляет — std::vector<const char*> symbolic_dims_cstr;
2054   Вызывает symbolic_dims_cstr.reserve(symbolic_dims->size())
2055   Вызывает std::transform(symbolic_dims->begin(), symbolic_dims->end(), std::back_inserter(symbolic_dims_cstr), [](const std::string& s) { return s.c_str(); })
2057   Вызывает ThrowOnError(GetApi().SetSymbolicDimensions(p_, symbolic_dims_cstr.data(), symbolic_dims_cstr.size()))
```

<a id="sym-534757"></a>

## Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo::__anonbb6a84780302

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2056 · function

```
Ort::TensorTypeAndShapeInfo::TensorTypeAndShapeInfo::__anonbb6a84780302(const std::string& s)
```

Лямбда AST · строки 2056–2056

```
2056 Захват лямбды — []
2056 Возвращает s.c_str()
```

<a id="sym-534758"></a>

## Ort::TypeInfo::CreateTensorInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2063 · function

```
TypeInfo Ort::TypeInfo::CreateTensorInfo(ConstTensorTypeAndShapeInfo tensor_type_and_shape_info)
```

AST · строки 2063–2067

```
2064 Объявляет — OrtTypeInfo* output = nullptr;
2065 Вызывает ThrowOnError(GetModelEditorApi().CreateTensorTypeInfo(tensor_type_and_shape_info, &output))
2066 Возвращает TypeInfo{output}
```

<a id="sym-534759"></a>

## Ort::TypeInfo::CreateSparseTensorInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2070 · function

```
TypeInfo Ort::TypeInfo::CreateSparseTensorInfo(ConstTensorTypeAndShapeInfo sparse_tensor_type_and_shape_info)
```

AST · строки 2070–2074

```
2071 Объявляет — OrtTypeInfo* output = nullptr;
2072 Вызывает ThrowOnError(GetModelEditorApi().CreateSparseTensorTypeInfo(sparse_tensor_type_and_shape_info, &output))
2073 Возвращает TypeInfo{output}
```

<a id="sym-534760"></a>

## Ort::TypeInfo::CreateSequenceTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2077 · function

```
TypeInfo Ort::TypeInfo::CreateSequenceTypeInfo(ConstTypeInfo sequence_type)
```

AST · строки 2077–2081

```
2078 Объявляет — OrtTypeInfo* output;
2079 Вызывает ThrowOnError(GetModelEditorApi().CreateSequenceTypeInfo(sequence_type, &output))
2080 Возвращает TypeInfo{output}
```

<a id="sym-534761"></a>

## Ort::TypeInfo::CreateMapTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2084 · function

```
TypeInfo Ort::TypeInfo::CreateMapTypeInfo(ONNXTensorElementDataType key_type,ConstTypeInfo value_type)
```

AST · строки 2084–2088

```
2085 Объявляет — OrtTypeInfo* output;
2086 Вызывает ThrowOnError(GetModelEditorApi().CreateMapTypeInfo(key_type, value_type, &output))
2087 Возвращает TypeInfo{output}
```

<a id="sym-534762"></a>

## Ort::TypeInfo::CreateOptionalTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2091 · function

```
TypeInfo Ort::TypeInfo::CreateOptionalTypeInfo(ConstTypeInfo contained_type)
```

AST · строки 2091–2095

```
2092 Объявляет — OrtTypeInfo* output;
2093 Вызывает ThrowOnError(GetModelEditorApi().CreateOptionalTypeInfo(contained_type, &output))
2094 Возвращает TypeInfo{output}
```

<a id="sym-534763"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetElementType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2101 · function

```
ONNXTensorElementDataType Ort::detail::TensorTypeAndShapeInfoImpl::GetElementType() const
```

AST · строки 2101–2105

```
2102 Объявляет — ONNXTensorElementDataType out;
2103 Вызывает ThrowOnError(GetApi().GetTensorElementType(this->p_, &out))
2104 Возвращает out
```

<a id="sym-534764"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetElementCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2108 · function

```
size_t Ort::detail::TensorTypeAndShapeInfoImpl::GetElementCount() const
```

AST · строки 2108–2112

```
2109 Объявляет — size_t out;
2110 Вызывает ThrowOnError(GetApi().GetTensorShapeElementCount(this->p_, &out))
2111 Возвращает out
```

<a id="sym-534765"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::HasShape

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2115 · function

```
bool Ort::detail::TensorTypeAndShapeInfoImpl::HasShape() const
```

AST · строки 2115–2117

```
2116 Возвращает GetApi().TensorTypeAndShape_HasShape(this->p_)
```

<a id="sym-534766"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetDimensionsCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2120 · function

```
size_t Ort::detail::TensorTypeAndShapeInfoImpl::GetDimensionsCount() const
```

AST · строки 2120–2124

```
2121 Объявляет — size_t out;
2122 Вызывает ThrowOnError(GetApi().GetDimensionsCount(this->p_, &out))
2123 Возвращает out
```

<a id="sym-534767"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetDimensions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2127 · function

```
void Ort::detail::TensorTypeAndShapeInfoImpl::GetDimensions(int64_t * values,size_t values_count) const
```

AST · строки 2127–2129

```
2128 Вызывает ThrowOnError(GetApi().GetDimensions(this->p_, values, values_count))
```

<a id="sym-534768"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetSymbolicDimensions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2132 · function

```
void Ort::detail::TensorTypeAndShapeInfoImpl::GetSymbolicDimensions(const char ** values,size_t values_count) const
```

AST · строки 2132–2134

```
2133 Вызывает ThrowOnError(GetApi().GetSymbolicDimensions(this->p_, values, values_count))
```

<a id="sym-534769"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetSymbolicDimensions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2137 · function

```
std::vector<const char * > Ort::detail::TensorTypeAndShapeInfoImpl::GetSymbolicDimensions() const
```

AST · строки 2137–2145

```
2138 Объявляет — std::vector<const char*> out;
2139 Объявляет — size_t dim_count = GetDimensionsCount();
2140 Если (dim_count > 0)
2141   Вызывает out.resize(dim_count, nullptr)
2142   Вызывает ThrowOnError(GetApi().GetSymbolicDimensions(this->p_, out.data(), out.size()))
2144 Возвращает out
```

<a id="sym-534770"></a>

## Ort::detail::TensorTypeAndShapeInfoImpl::GetShape

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2148 · function

```
std::vector<int64_t> Ort::detail::TensorTypeAndShapeInfoImpl::GetShape() const
```

AST · строки 2148–2152

```
2149 Объявляет — std::vector<int64_t> out(GetDimensionsCount(), -1);
2150 Вызывает ThrowOnError(GetApi().GetDimensions(this->p_, out.data(), out.size()))
2151 Возвращает out
```

<a id="sym-534771"></a>

## Ort::detail::TypeInfoImpl::GetTensorTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2155 · function

```
ConstTensorTypeAndShapeInfo Ort::detail::TypeInfoImpl::GetTensorTypeAndShapeInfo() const
```

AST · строки 2155–2159

```
2156 Объявляет — const OrtTensorTypeAndShapeInfo* out;
2157 Вызывает ThrowOnError(GetApi().CastTypeInfoToTensorInfo(this->p_, &out))
2158 Возвращает ConstTensorTypeAndShapeInfo{out}
```

<a id="sym-534772"></a>

## Ort::detail::TypeInfoImpl::GetSequenceTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2162 · function

```
ConstSequenceTypeInfo Ort::detail::TypeInfoImpl::GetSequenceTypeInfo() const
```

AST · строки 2162–2166

```
2163 Объявляет — const OrtSequenceTypeInfo* out;
2164 Вызывает ThrowOnError(GetApi().CastTypeInfoToSequenceTypeInfo(this->p_, &out))
2165 Возвращает ConstSequenceTypeInfo{out}
```

<a id="sym-534773"></a>

## Ort::detail::TypeInfoImpl::GetMapTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2169 · function

```
ConstMapTypeInfo Ort::detail::TypeInfoImpl::GetMapTypeInfo() const
```

AST · строки 2169–2173

```
2170 Объявляет — const OrtMapTypeInfo* out;
2171 Вызывает ThrowOnError(GetApi().CastTypeInfoToMapTypeInfo(this->p_, &out))
2172 Возвращает ConstMapTypeInfo{out}
```

<a id="sym-534774"></a>

## Ort::detail::TypeInfoImpl::GetONNXType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2176 · function

```
ONNXType Ort::detail::TypeInfoImpl::GetONNXType() const
```

AST · строки 2176–2180

```
2177 Объявляет — ONNXType out;
2178 Вызывает ThrowOnError(GetApi().GetOnnxTypeFromTypeInfo(this->p_, &out))
2179 Возвращает out
```

<a id="sym-534775"></a>

## Ort::detail::SequenceTypeInfoImpl::GetSequenceElementType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2183 · function

```
TypeInfo Ort::detail::SequenceTypeInfoImpl::GetSequenceElementType() const
```

AST · строки 2183–2187

```
2184 Объявляет — OrtTypeInfo* output;
2185 Вызывает ThrowOnError(GetApi().GetSequenceElementType(this->p_, &output))
2186 Возвращает TypeInfo{output}
```

<a id="sym-534776"></a>

## Ort::detail::OptionalTypeInfoImpl::GetOptionalElementType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2190 · function

```
TypeInfo Ort::detail::OptionalTypeInfoImpl::GetOptionalElementType() const
```

AST · строки 2190–2194

```
2191 Объявляет — OrtTypeInfo* info;
2192 Вызывает ThrowOnError(GetApi().GetOptionalContainedTypeInfo(this->p_, &info))
2193 Возвращает TypeInfo{info}
```

<a id="sym-534777"></a>

## Ort::detail::MapTypeInfoImpl::GetMapKeyType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2197 · function

```
ONNXTensorElementDataType Ort::detail::MapTypeInfoImpl::GetMapKeyType() const
```

AST · строки 2197–2201

```
2198 Объявляет — ONNXTensorElementDataType out;
2199 Вызывает ThrowOnError(GetApi().GetMapKeyType(this->p_, &out))
2200 Возвращает out
```

<a id="sym-534778"></a>

## Ort::detail::MapTypeInfoImpl::GetMapValueType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2204 · function

```
TypeInfo Ort::detail::MapTypeInfoImpl::GetMapValueType() const
```

AST · строки 2204–2208

```
2205 Объявляет — OrtTypeInfo* output;
2206 Вызывает ThrowOnError(GetApi().GetMapValueType(this->p_, &output))
2207 Возвращает TypeInfo{output}
```

<a id="sym-534779"></a>

## Ort::detail::TypeInfoImpl::GetOptionalTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2211 · function

```
ConstOptionalTypeInfo Ort::detail::TypeInfoImpl::GetOptionalTypeInfo() const
```

AST · строки 2211–2215

```
2212 Объявляет — const OrtOptionalTypeInfo* info;
2213 Вызывает ThrowOnError(GetApi().CastTypeInfoToOptionalTypeInfo(this->p_, &info))
2214 Возвращает ConstOptionalTypeInfo{info}
```

<a id="sym-534780"></a>

## Ort::detail::ConstValueImpl::GetOpaqueData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2223 · function

```
void Ort::detail::ConstValueImpl::GetOpaqueData(const char * domain,const char * type_name,R & out) const
```

AST · строки 2223–2225

```
2224 Вызывает ThrowOnError(GetApi().GetOpaqueValue(domain, type_name, this->p_, &out, sizeof(R)))
```

<a id="sym-534781"></a>

## Ort::detail::ConstValueImpl::IsTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2228 · function

```
bool Ort::detail::ConstValueImpl::IsTensor() const
```

AST · строки 2228–2232

```
2229 Объявляет — int out;
2230 Вызывает ThrowOnError(GetApi().IsTensor(this->p_, &out))
2231 Возвращает out != 0
```

<a id="sym-534782"></a>

## Ort::detail::ConstValueImpl::HasValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2235 · function

```
bool Ort::detail::ConstValueImpl::HasValue() const
```

AST · строки 2235–2239

```
2236 Объявляет — int out;
2237 Вызывает ThrowOnError(GetApi().HasValue(this->p_, &out))
2238 Возвращает out != 0
```

<a id="sym-534783"></a>

## Ort::detail::ConstValueImpl::GetCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2242 · function

```
size_t Ort::detail::ConstValueImpl::GetCount() const
```

AST · строки 2242–2246

```
2243 Объявляет — size_t out;
2244 Вызывает ThrowOnError(GetApi().GetValueCount(this->p_, &out))
2245 Возвращает out
```

<a id="sym-534784"></a>

## Ort::detail::ConstValueImpl::GetValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2249 · function

```
Value Ort::detail::ConstValueImpl::GetValue(int index,OrtAllocator * allocator) const
```

AST · строки 2249–2253

```
2250 Объявляет — OrtValue* out;
2251 Вызывает ThrowOnError(GetApi().GetValue(this->p_, index, allocator, &out))
2252 Возвращает Value{out}
```

<a id="sym-534785"></a>

## Ort::detail::ConstValueImpl::GetStringTensorDataLength

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2256 · function

```
size_t Ort::detail::ConstValueImpl::GetStringTensorDataLength() const
```

AST · строки 2256–2260

```
2257 Объявляет — size_t out;
2258 Вызывает ThrowOnError(GetApi().GetStringTensorDataLength(this->p_, &out))
2259 Возвращает out
```

<a id="sym-534786"></a>

## Ort::detail::ConstValueImpl::GetStringTensorElementLength

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2263 · function

```
size_t Ort::detail::ConstValueImpl::GetStringTensorElementLength(size_t element_index) const
```

AST · строки 2263–2267

```
2264 Объявляет — size_t out;
2265 Вызывает ThrowOnError(GetApi().GetStringTensorElementLength(this->p_, element_index, &out))
2266 Возвращает out
```

<a id="sym-534787"></a>

## Ort::detail::ConstValueImpl::GetTensorSizeInBytes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2270 · function

```
size_t Ort::detail::ConstValueImpl::GetTensorSizeInBytes() const
```

AST · строки 2270–2274

```
2271 Объявляет — size_t out;
2272 Вызывает ThrowOnError(GetApi().GetTensorSizeInBytes(this->p_, &out))
2273 Возвращает out
```

<a id="sym-534788"></a>

## Ort::detail::ConstValueImpl::GetTensorData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2278 · function

```
const R * Ort::detail::ConstValueImpl::GetTensorData() const
```

AST · строки 2278–2282

```
2279 Объявляет — const R* out;
2280 Вызывает ThrowOnError(GetApi().GetTensorData(this->p_, reinterpret_cast<const void**>(&out)))
2281 Возвращает out
```

<a id="sym-534789"></a>

## Ort::detail::ConstValueImpl::GetTensorRawData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2285 · function

```
const void * Ort::detail::ConstValueImpl::GetTensorRawData() const
```

AST · строки 2285–2289

```
2286 Объявляет — const void* out;
2287 Вызывает ThrowOnError(GetApi().GetTensorData(this->p_, &out))
2288 Возвращает out
```

<a id="sym-534790"></a>

## Ort::detail::ConstValueImpl::GetTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2292 · function

```
TypeInfo Ort::detail::ConstValueImpl::GetTypeInfo() const
```

AST · строки 2292–2296

```
2293 Объявляет — OrtTypeInfo* output;
2294 Вызывает ThrowOnError(GetApi().GetTypeInfo(this->p_, &output))
2295 Возвращает TypeInfo{output}
```

<a id="sym-534791"></a>

## Ort::detail::ConstValueImpl::GetTensorTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2299 · function

```
TensorTypeAndShapeInfo Ort::detail::ConstValueImpl::GetTensorTypeAndShapeInfo() const
```

AST · строки 2299–2303

```
2300 Объявляет — OrtTensorTypeAndShapeInfo* output;
2301 Вызывает ThrowOnError(GetApi().GetTensorTypeAndShape(this->p_, &output))
2302 Возвращает TensorTypeAndShapeInfo{output}
```

<a id="sym-534792"></a>

## Ort::detail::ConstValueImpl::GetTensorMemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2306 · function

```
ConstMemoryInfo Ort::detail::ConstValueImpl::GetTensorMemoryInfo() const
```

AST · строки 2306–2310

```
2307 Объявляет — const OrtMemoryInfo* mem_info;
2308 Вызывает ThrowOnError(GetApi().GetTensorMemoryInfo(this->p_, &mem_info))
2309 Возвращает ConstMemoryInfo(mem_info)
```

<a id="sym-534793"></a>

## Ort::detail::ConstValueImpl::GetStringTensorElement

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2313 · function

```
void Ort::detail::ConstValueImpl::GetStringTensorElement(size_t buffer_length,size_t element_index,void * buffer) const
```

AST · строки 2313–2315

```
2314 Вызывает ThrowOnError(GetApi().GetStringTensorElement(this->p_, buffer_length, element_index, buffer))
```

<a id="sym-534794"></a>

## Ort::detail::ConstValueImpl::GetStringTensorElement

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2318 · function

```
std::string Ort::detail::ConstValueImpl::GetStringTensorElement(size_t element_index) const
```

AST · строки 2318–2326

```
2319 Объявляет — size_t buffer_length;
2320 Вызывает ThrowOnError(GetApi().GetStringTensorElementLength(this->p_, element_index, &buffer_length))
2322 Объявляет — std::string s;
2323 Вызывает s.resize(buffer_length)
2324 Вызывает ThrowOnError(GetApi().GetStringTensorElement(this->p_, buffer_length, element_index, &s[0]))
2325 Возвращает s
```

<a id="sym-534795"></a>

## Ort::detail::ConstValueImpl::GetStringTensorContent

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2329 · function

```
void Ort::detail::ConstValueImpl::GetStringTensorContent(void * buffer,size_t buffer_length,size_t * offsets,size_t offsets_count) const
```

AST · строки 2329–2331

```
2330 Вызывает ThrowOnError(GetApi().GetStringTensorContent(this->p_, buffer, buffer_length, offsets, offsets_count))
```

<a id="sym-534796"></a>

## Ort::detail::ConstValueImpl::GetSparseFormat

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2335 · function

```
OrtSparseFormat Ort::detail::ConstValueImpl::GetSparseFormat() const
```

AST · строки 2335–2339

```
2336 Объявляет — OrtSparseFormat format;
2337 Вызывает ThrowOnError(GetApi().GetSparseTensorFormat(this->p_, &format))
2338 Возвращает format
```

<a id="sym-534797"></a>

## Ort::detail::ConstValueImpl::GetSparseTensorValuesTypeAndShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2342 · function

```
TensorTypeAndShapeInfo Ort::detail::ConstValueImpl::GetSparseTensorValuesTypeAndShapeInfo() const
```

AST · строки 2342–2346

```
2343 Объявляет — OrtTensorTypeAndShapeInfo* output;
2344 Вызывает ThrowOnError(GetApi().GetSparseTensorValuesTypeAndShape(this->p_, &output))
2345 Возвращает TensorTypeAndShapeInfo{output}
```

<a id="sym-534798"></a>

## Ort::detail::ConstValueImpl::GetSparseTensorIndicesTypeShapeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2349 · function

```
TensorTypeAndShapeInfo Ort::detail::ConstValueImpl::GetSparseTensorIndicesTypeShapeInfo(OrtSparseIndicesFormat indices_format) const
```

AST · строки 2349–2353

```
2350 Объявляет — OrtTensorTypeAndShapeInfo* output;
2351 Вызывает ThrowOnError(GetApi().GetSparseTensorIndicesTypeShape(this->p_, indices_format, &output))
2352 Возвращает TensorTypeAndShapeInfo{output}
```

<a id="sym-534799"></a>

## Ort::detail::ConstValueImpl::GetSparseTensorIndicesData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2357 · function

```
const R * Ort::detail::ConstValueImpl::GetSparseTensorIndicesData(OrtSparseIndicesFormat indices_format,size_t & num_indices) const
```

AST · строки 2357–2361

```
2358 Объявляет — const void* out;
2359 Вызывает ThrowOnError(GetApi().GetSparseTensorIndices(this->p_, indices_format, &num_indices, &out))
2360 Возвращает reinterpret_cast<const R*>(out)
```

<a id="sym-534800"></a>

## Ort::detail::ConstValueImpl::IsSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2364 · function

```
bool Ort::detail::ConstValueImpl::IsSparseTensor() const
```

AST · строки 2364–2368

```
2365 Объявляет — int out;
2366 Вызывает ThrowOnError(GetApi().IsSparseTensor(this->p_, &out))
2367 Возвращает out != 0
```

<a id="sym-534801"></a>

## Ort::detail::ConstValueImpl::GetSparseTensorValues

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2372 · function

```
const R * Ort::detail::ConstValueImpl::GetSparseTensorValues() const
```

AST · строки 2372–2376

```
2373 Объявляет — const void* out;
2374 Вызывает ThrowOnError(GetApi().GetSparseTensorValues(this->p_, &out))
2375 Возвращает reinterpret_cast<const R*>(out)
```

<a id="sym-534802"></a>

## Ort::detail::ConstValueImpl::GetTensorElementTypeAndShapeDataReference

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2381 · function

```
void Ort::detail::ConstValueImpl::GetTensorElementTypeAndShapeDataReference(ONNXTensorElementDataType & elem_type,Shape & shape) const
```

AST · строки 2381–2385

```
2383 Вызывает ThrowOnError(GetApi().GetTensorElementTypeAndShapeDataReference(this->p_, &elem_type, &shape.shape, &shape.shape_len))
```

<a id="sym-534803"></a>

## Ort::detail::ValueImpl::FillStringTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2388 · function

```
void Ort::detail::ValueImpl::FillStringTensor(const char * const * s,size_t s_len)
```

AST · строки 2388–2390

```
2389 Вызывает ThrowOnError(GetApi().FillStringTensor(this->p_, s, s_len))
```

<a id="sym-534804"></a>

## Ort::detail::ValueImpl::FillStringTensorElement

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2393 · function

```
void Ort::detail::ValueImpl::FillStringTensorElement(const char * s,size_t index)
```

AST · строки 2393–2395

```
2394 Вызывает ThrowOnError(GetApi().FillStringTensorElement(this->p_, s, index))
```

<a id="sym-534805"></a>

## Ort::detail::ValueImpl::GetResizedStringTensorElementBuffer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2398 · function

```
char * Ort::detail::ValueImpl::GetResizedStringTensorElementBuffer(size_t index,size_t buffer_length)
```

AST · строки 2398–2402

```
2399 Объявляет — char* result;
2400 Вызывает ThrowOnError(GetApi().GetResizedStringTensorElementBuffer(this->p_, index, buffer_length, &result))
2401 Возвращает result
```

<a id="sym-534806"></a>

## Ort::detail::ValueImpl::GetTensorMutableRawData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2405 · function

```
void * Ort::detail::ValueImpl::GetTensorMutableRawData()
```

AST · строки 2405–2409

```
2406 Объявляет — void* out;
2407 Вызывает ThrowOnError(GetApi().GetTensorMutableData(this->p_, &out))
2408 Возвращает out
```

<a id="sym-534807"></a>

## Ort::detail::ValueImpl::GetTensorMutableData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2413 · function

```
R * Ort::detail::ValueImpl::GetTensorMutableData()
```

AST · строки 2413–2417

```
2414 Объявляет — R* out;
2415 Вызывает ThrowOnError(GetApi().GetTensorMutableData(this->p_, (void**)&out))
2416 Возвращает out
```

<a id="sym-534808"></a>

## Ort::detail::ValueImpl::At

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2421 · function

```
R & Ort::detail::ValueImpl::At(const std::vector<int64_t> & location)
```

Границы Ctags · строки 2421–2426

```
2422 Операция — static_assert(!std::is_same<T, std::string>::value, "this api does not support std::string");
2423 Объявляет — R* out;
2424 Вызывает ThrowOnError(GetApi().TensorAt(this->p_, location.data(), location.size(), (void**)&out))
2425 Возвращает *out
```

<a id="sym-534809"></a>

## Ort::detail::ValueImpl::UseCooIndices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2430 · function

```
void Ort::detail::ValueImpl::UseCooIndices(int64_t * indices_data,size_t indices_num)
```

AST · строки 2430–2432

```
2431 Вызывает ThrowOnError(GetApi().UseCooIndices(this->p_, indices_data, indices_num))
```

<a id="sym-534810"></a>

## Ort::detail::ValueImpl::UseCsrIndices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2435 · function

```
void Ort::detail::ValueImpl::UseCsrIndices(int64_t * inner_data,size_t inner_num,int64_t * outer_data,size_t outer_num)
```

AST · строки 2435–2437

```
2436 Вызывает ThrowOnError(GetApi().UseCsrIndices(this->p_, inner_data, inner_num, outer_data, outer_num))
```

<a id="sym-534811"></a>

## Ort::detail::ValueImpl::UseBlockSparseIndices

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2440 · function

```
void Ort::detail::ValueImpl::UseBlockSparseIndices(const Shape & indices_shape,int32_t * indices_data)
```

AST · строки 2440–2442

```
2441 Вызывает ThrowOnError(GetApi().UseBlockSparseIndices(this->p_, indices_shape.shape, indices_shape.shape_len, indices_data))
```

<a id="sym-534812"></a>

## Ort::detail::ValueImpl::FillSparseTensorCoo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2445 · function

```
void Ort::detail::ValueImpl::FillSparseTensorCoo(const OrtMemoryInfo * mem_info,const OrtSparseValuesParam & values_param,const int64_t * indices_data,size_t indices_num)
```

AST · строки 2445–2450

```
2447 Вызывает ThrowOnError(GetApi().FillSparseTensorCoo(this->p_, mem_info, values_param.values_shape, values_param.values_shape_len, values_param.data.p_data, indices_data, indices_num))
```

<a id="sym-534813"></a>

## Ort::detail::ValueImpl::FillSparseTensorCsr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2453 · function

```
void Ort::detail::ValueImpl::FillSparseTensorCsr(const OrtMemoryInfo * data_mem_info,const OrtSparseValuesParam & values,const int64_t * inner_indices_data,size_t inner_indices_num,const int64_t * outer_indices_data,size_t outer_indices_num)
```

AST · строки 2453–2460

```
2457 Вызывает ThrowOnError(GetApi().FillSparseTensorCsr(this->p_, data_mem_info, values.values_shape, values.values_shape_len, values.data.p_data, inner_indices_data, inner_indices_num, outer_indices_data, outer_indices_num))
```

<a id="sym-534814"></a>

## Ort::detail::ValueImpl::FillSparseTensorBlockSparse

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2463 · function

```
void Ort::detail::ValueImpl::FillSparseTensorBlockSparse(const OrtMemoryInfo * data_mem_info,const OrtSparseValuesParam & values,const Shape & indices_shape,const int32_t * indices_data)
```

AST · строки 2463–2470

```
2467 Вызывает ThrowOnError(GetApi().FillSparseTensorBlockSparse(this->p_, data_mem_info, values.values_shape, values.values_shape_len, values.data.p_data, indices_shape.shape, indices_shape.shape_len, indices_data))
```

<a id="sym-534815"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2477 · function

```
Value Ort::Value::CreateTensor(const OrtMemoryInfo * info,T * p_data,size_t p_data_element_count,const int64_t * shape,size_t shape_len)
```

AST · строки 2477–2480

```
2479 Возвращает CreateTensor(info, p_data, p_data_element_count * sizeof(T), shape, shape_len, TypeToTensorType<T>::type)
```

<a id="sym-534816"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2482 · function

```
Value Ort::Value::CreateTensor(const OrtMemoryInfo * info,void * p_data,size_t p_data_byte_count,const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type)
```

AST · строки 2482–2488

```
2485 Объявляет — OrtValue* out;
2486 Вызывает ThrowOnError(GetApi().CreateTensorWithDataAsOrtValue(info, p_data, p_data_byte_count, shape, shape_len, type, &out))
2487 Возвращает Value{out}
```

<a id="sym-534817"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2490 · function

```
Value Ort::Value::CreateTensor(OrtAllocator * deleter,void * p_data,size_t p_data_byte_count,const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type)
```

AST · строки 2490–2497

```
2493 Объявляет — OrtValue* out;
2494 Вызывает ThrowOnError(GetApi().CreateTensorWithDataAndDeleterAsOrtValue(deleter, p_data, p_data_byte_count, shape, shape_len, type, &out))
2496 Возвращает Value{out}
```

<a id="sym-534818"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2500 · function

```
Value Ort::Value::CreateTensor(OrtAllocator * allocator,const int64_t * shape,size_t shape_len)
```

Возвращает результат CreateTensor с аргументами allocator, shape, shape_len, TypeToTensorType<T>::type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2500–2502

```
2501 Возвращает CreateTensor(allocator, shape, shape_len, TypeToTensorType<T>::type)
```

<a id="sym-534819"></a>

## Ort::Value::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2504 · function

```
Value Ort::Value::CreateTensor(OrtAllocator * allocator,const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type)
```

AST · строки 2504–2509

```
2506 Объявляет — OrtValue* out;
2507 Вызывает ThrowOnError(GetApi().CreateTensorAsOrtValue(allocator, shape, shape_len, type, &out))
2508 Возвращает Value{out}
```

<a id="sym-534820"></a>

## Ort::Value::CreateSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2514 · function

```
Value Ort::Value::CreateSparseTensor(const OrtMemoryInfo * info,T * p_data,const Shape & dense_shape,const Shape & values_shape)
```

Возвращает результат CreateSparseTensor с аргументами info, p_data, dense_shape, values_shape, TypeToTensorType<T>::type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2514–2517

```
2516 Возвращает CreateSparseTensor(info, p_data, dense_shape, values_shape, TypeToTensorType<T>::type)
```

<a id="sym-534821"></a>

## Ort::Value::CreateSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2519 · function

```
Value Ort::Value::CreateSparseTensor(const OrtMemoryInfo * info,void * p_data,const Shape & dense_shape,const Shape & values_shape,ONNXTensorElementDataType type)
```

AST · строки 2519–2526

```
2521 Объявляет — OrtValue* out;
2522 Вызывает ThrowOnError(GetApi().CreateSparseTensorWithValuesAsOrtValue(info, p_data, dense_shape.shape, dense_shape.shape_len, values_shape.shape, values_shape.shape_len, type, &out))
2525 Возвращает Value{out}
```

<a id="sym-534822"></a>

## Ort::Value::CreateSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2529 · function

```
Value Ort::Value::CreateSparseTensor(OrtAllocator * allocator,const Shape & dense_shape)
```

Возвращает результат CreateSparseTensor с аргументами allocator, dense_shape, TypeToTensorType<T>::type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2529–2531

```
2530 Возвращает CreateSparseTensor(allocator, dense_shape, TypeToTensorType<T>::type)
```

<a id="sym-534823"></a>

## Ort::Value::CreateSparseTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2533 · function

```
Value Ort::Value::CreateSparseTensor(OrtAllocator * allocator,const Shape & dense_shape,ONNXTensorElementDataType type)
```

AST · строки 2533–2538

```
2535 Объявляет — OrtValue* out;
2536 Вызывает ThrowOnError(GetApi().CreateSparseTensorAsOrtValue(allocator, dense_shape.shape, dense_shape.shape_len, type, &out))
2537 Возвращает Value{out}
```

<a id="sym-534824"></a>

## Ort::Value::CreateMap

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2541 · function

```
Value Ort::Value::CreateMap(const Value & keys,const Value & values)
```

AST · строки 2541–2546

```
2542 Объявляет — OrtValue* out;
2543 Объявляет — const OrtValue* inputs[2] = {keys, values};
2544 Вызывает ThrowOnError(GetApi().CreateValue(inputs, 2, ONNX_TYPE_MAP, &out))
2545 Возвращает Value{out}
```

<a id="sym-534825"></a>

## Ort::Value::CreateSequence

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2548 · function

```
Value Ort::Value::CreateSequence(const std::vector<Value> & values)
```

AST · строки 2548–2553

```
2549 Объявляет — OrtValue* out;
2550 Объявляет — std::vector<const OrtValue*> values_ort{values.data(), values.data() + values.size()};
2551 Вызывает ThrowOnError(GetApi().CreateValue(values_ort.data(), values_ort.size(), ONNX_TYPE_SEQUENCE, &out))
2552 Возвращает Value{out}
```

<a id="sym-534826"></a>

## Ort::Value::CreateOpaque

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2556 · function

```
Value Ort::Value::CreateOpaque(const char * domain,const char * type_name,const T & data_container)
```

AST · строки 2556–2560

```
2557 Объявляет — OrtValue* out;
2558 Вызывает ThrowOnError(GetApi().CreateOpaqueValue(domain, type_name, &data_container, sizeof(T), &out))
2559 Возвращает Value{out}
```

<a id="sym-534827"></a>

## Ort::Logger::Logger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2565 · function

```
Ort::Logger::Logger(const OrtLogger * logger)
```

AST · строки 2565–2567

```
2565 Инициализирует — : logger_(logger)
2566 Вызывает Ort::ThrowOnError(GetApi().Logger_GetLoggingSeverityLevel(this->logger_, &this->cached_severity_level_))
```

<a id="sym-534828"></a>

## Ort::Logger::GetLoggingSeverityLevel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2569 · function

```
OrtLoggingLevel Ort::Logger::GetLoggingSeverityLevel() const
```

AST · строки 2569–2571

```
2570 Возвращает cached_severity_level_
```

<a id="sym-534829"></a>

## Ort::Logger::LogMessage

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2573 · function

```
Status Ort::Logger::LogMessage(OrtLoggingLevel log_severity_level,const ORTCHAR_T * file_path,int line_number,const char * func_name,const char * message) const
```

AST · строки 2573–2578

```
2575 Объявляет — OrtStatus* status = GetApi().Logger_LogMessage(logger_, log_severity_level, message, file_path, line_number, func_name);
2577 Возвращает Status{status}
```

<a id="sym-534830"></a>

## Ort::Logger::LogFormattedMessage

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2593 · function

```
Status Ort::Logger::LogFormattedMessage(OrtLoggingLevel log_severity_level,const ORTCHAR_T * file_path,int line_number,const char * func_name,const char * format,Args &&...args) const
```

AST · строки 2593–2623

```
2596 Объявляет — int msg_len = std::snprintf(nullptr, 0U, format, std::forward<Args>(args)...);
2598 Если (msg_len < 0)
2599   Возвращает Status("Failed to log message due to formatting error", OrtErrorCode::ORT_FAIL)
2602 Объявляет — OrtStatus* status = nullptr;
2603 Объявляет — const size_t buffer_size = static_cast<size_t>(msg_len) + 1U;
2605 Объявляет — constexpr size_t kStackBufferSize = 1024;
2607 Если (buffer_size < kStackBufferSize)
2608   Объявляет — char buffer[kStackBufferSize];
2609   Вызывает snprintf(buffer, kStackBufferSize, format, std::forward<Args>(args)...)
2610   Записывает в status значение GetApi().Logger_LogMessage(logger_, log_severity_level, buffer, file_path, line_number, func_name)
2611 Иначе
2613   Ветка препроцессора — #if (__cplusplus >= 201402L) || (_MSC_VER >= 1900)
2614     Объявляет — auto buffer = std::make_unique<char[]>(buffer_size);
2615     Ветка препроцессора — #else
2616       Объявляет — std::unique_ptr<char[]> buffer(new char[buffer_size]);
2618   Вызывает std::snprintf(buffer.get(), buffer_size, format, std::forward<Args>(args)...)
2619   Записывает в status значение GetApi().Logger_LogMessage(logger_, log_severity_level, buffer.get(), file_path, line_number, func_name)
2622 Возвращает Status{status}
```

<a id="sym-534831"></a>

## Ort::KernelContext::KernelContext

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2631 · function

```
Ort::KernelContext::KernelContext(OrtKernelContext * context)
```

AST · строки 2631–2632

```
2631 Инициализирует — : ctx_(context)
2631 Пустое тело функции.
```

<a id="sym-534832"></a>

## Ort::KernelContext::GetInputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2634 · function

```
size_t Ort::KernelContext::GetInputCount() const
```

AST · строки 2634–2638

```
2635 Объявляет — size_t out = 0;
2636 Вызывает Ort::ThrowOnError(GetApi().KernelContext_GetInputCount(ctx_, &out))
2637 Возвращает out
```

<a id="sym-534833"></a>

## Ort::KernelContext::GetOutputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2640 · function

```
size_t Ort::KernelContext::GetOutputCount() const
```

AST · строки 2640–2644

```
2641 Объявляет — size_t out = 0;
2642 Вызывает Ort::ThrowOnError(GetApi().KernelContext_GetOutputCount(ctx_, &out))
2643 Возвращает out
```

<a id="sym-534834"></a>

## Ort::KernelContext::GetInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2646 · function

```
ConstValue Ort::KernelContext::GetInput(size_t index) const
```

AST · строки 2646–2650

```
2647 Объявляет — const OrtValue* out = nullptr;
2648 Вызывает Ort::ThrowOnError(GetApi().KernelContext_GetInput(ctx_, index, &out))
2649 Возвращает ConstValue{out}
```

<a id="sym-534835"></a>

## Ort::KernelContext::GetOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2652 · function

```
UnownedValue Ort::KernelContext::GetOutput(size_t index,const int64_t * dim_values,size_t dim_count) const
```

AST · строки 2652–2656

```
2653 Объявляет — OrtValue* out = nullptr;
2654 Вызывает Ort::ThrowOnError(GetApi().KernelContext_GetOutput(ctx_, index, dim_values, dim_count, &out))
2655 Возвращает UnownedValue(out)
```

<a id="sym-534836"></a>

## Ort::KernelContext::GetOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2658 · function

```
UnownedValue Ort::KernelContext::GetOutput(size_t index,const std::vector<int64_t> & dims) const
```

AST · строки 2658–2662

```
2659 Объявляет — OrtValue* out = nullptr;
2660 Вызывает Ort::ThrowOnError(GetApi().KernelContext_GetOutput(ctx_, index, dims.data(), dims.size(), &out))
2661 Возвращает UnownedValue(out)
```

<a id="sym-534837"></a>

## Ort::KernelContext::GetGPUComputeStream

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2664 · function

```
void * Ort::KernelContext::GetGPUComputeStream() const
```

AST · строки 2664–2668

```
2665 Объявляет — void* out = nullptr;
2666 Вызывает Ort::ThrowOnError(GetApi().KernelContext_GetGPUComputeStream(ctx_, &out))
2667 Возвращает out
```

<a id="sym-534838"></a>

## Ort::KernelContext::GetAllocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2670 · function

```
Ort::Allocator Ort::KernelContext::GetAllocator(const OrtMemoryInfo & memory_info) const
```

AST · строки 2670–2674

```
2671 Объявляет — OrtAllocator* out = nullptr;
2672 Вызывает Ort::ThrowOnError(GetApi().KernelContext_GetAllocator(ctx_, &memory_info, &out))
2673 Возвращает Ort::Allocator{out}
```

<a id="sym-534839"></a>

## Ort::KernelContext::GetLogger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2676 · function

```
Logger Ort::KernelContext::GetLogger() const
```

AST · строки 2676–2680

```
2677 Объявляет — const OrtLogger* out = nullptr;
2678 Вызывает ThrowOnError(GetApi().KernelContext_GetLogger(this->ctx_, &out))
2679 Возвращает Logger{out}
```

<a id="sym-534840"></a>

## Ort::KernelContext::ParallelFor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2682 · function

```
void Ort::KernelContext::ParallelFor(void (* fn)(void *,size_t),size_t total,size_t num_batch,void * usr_data) const
```

AST · строки 2682–2684

```
2683 Вызывает ThrowOnError(GetApi().KernelContext_ParallelFor(ctx_, fn, total, num_batch, usr_data))
```

<a id="sym-534841"></a>

## Ort::detail::TypeToAttrType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2689 · prototype

```
OrtOpAttrType Ort::detail::TypeToAttrType()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0535.md#sym-534842) · [вариант 2](symbols-0535.md#sym-534843)

<a id="sym-534842"></a>

## Ort::detail::TypeToAttrType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2692 · function

```
OrtOpAttrType Ort::detail::TypeToAttrType()
```

AST · строки 2692–2694

```
2693 Возвращает OrtOpAttrType::ORT_OP_ATTR_INT
```

<a id="sym-534843"></a>

## Ort::detail::TypeToAttrType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2697 · function

```
OrtOpAttrType Ort::detail::TypeToAttrType()
```

AST · строки 2697–2699

```
2698 Возвращает OrtOpAttrType::ORT_OP_ATTR_FLOAT
```

<a id="sym-534844"></a>

## Ort::detail::TypeToAttrsType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2702 · prototype

```
OrtOpAttrType Ort::detail::TypeToAttrsType()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0535.md#sym-534845) · [вариант 2](symbols-0535.md#sym-534846)

<a id="sym-534845"></a>

## Ort::detail::TypeToAttrsType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2705 · function

```
OrtOpAttrType Ort::detail::TypeToAttrsType()
```

AST · строки 2705–2707

```
2706 Возвращает OrtOpAttrType::ORT_OP_ATTR_INTS
```

<a id="sym-534846"></a>

## Ort::detail::TypeToAttrsType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2710 · function

```
OrtOpAttrType Ort::detail::TypeToAttrsType()
```

AST · строки 2710–2712

```
2711 Возвращает OrtOpAttrType::ORT_OP_ATTR_FLOATS
```

<a id="sym-534847"></a>

## Ort::detail::CheckAttrType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2714 · function

```
Status Ort::detail::CheckAttrType(const OrtOpAttr * attr,OrtOpAttrType requested_type)
```

AST · строки 2714–2724

```
2715 Объявляет — OrtOpAttrType type;
2716 Объявляет — Ort::Status status(GetApi().OpAttr_GetType(attr, &type));
2717 Если (!status.IsOK())
2717   Возвращает status
2718 Если (requested_type != type)
2719   Объявляет — std::string msg = "Attribute type mismatch: expected " + std::to_string(requested_type) + ", but got " + std::to_string(type);
2721   Возвращает Ort::Status(msg.c_str(), OrtErrorCode::ORT_INVALID_ARGUMENT)
2723 Возвращает Ort::Status{}
```

<a id="sym-534848"></a>

## Ort::detail::GetDataSize

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2726 · function

```
size_t Ort::detail::GetDataSize(const OrtOpAttr * attr,OrtOpAttrType attr_type)
```

AST · строки 2726–2732

```
2727 Объявляет — size_t result{};
2730 Объявляет — [[maybe_unused]] Status status{GetApi().ReadOpAttr(attr, attr_type, nullptr, 0, &result)};
2731 Возвращает result
```

<a id="sym-534849"></a>

## Ort::detail::GetNumericValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2735 · function

```
Ort::Status Ort::detail::GetNumericValue(const OrtOpAttr * attr,T & out)
```

AST · строки 2735–2739

```
2736 Операция — static_assert(std::is_arithmetic<T>::value, "T must be an arithmetic type");
2737 Объявляет — size_t size{};
2738 Возвращает Ort::Status{GetApi().ReadOpAttr(attr, TypeToAttrType<T>(), &out, sizeof(out), &size)}
```

<a id="sym-534850"></a>

## Ort::detail::GetValueImpl::GetValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2743 · function

```
Status Ort::detail::GetValueImpl::GetValue(const OrtOpAttr * attr,T & out)
```

AST · строки 2743–2745

```
2744 Возвращает GetNumericValue<T>(attr, out)
```

<a id="sym-534851"></a>

## Ort::detail::GetValueImpl::GetValues

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2746 · function

```
Status Ort::detail::GetValueImpl::GetValues(const OrtOpAttr * attr,std::vector<T> & out)
```

AST · строки 2746–2763

```
2750 Объявляет — constexpr auto deduced_type = TypeToAttrsType<T>();
2751 Объявляет — auto status = CheckAttrType(attr, deduced_type);
2752 Если (!status.IsOK())
2752   Возвращает status
2753 Объявляет — auto size = GetDataSize(attr, deduced_type);
2754 Объявляет — std::vector<T> result;
2755 Если (size > 0)
2756   Вызывает result.resize(size / sizeof(T))
2757   Записывает в status значение Status{GetApi().ReadOpAttr( attr, deduced_type, result.data(), size, &size)}
2759   Если (!status.IsOK())
2759     Возвращает status
2761 Вызывает out.swap(result)
2762 Возвращает status
```

<a id="sym-534852"></a>

## Ort::detail::GetValueImpl::GetValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2769 · function

```
Status Ort::detail::GetValueImpl::GetValue(const OrtOpAttr * attr,std::string & out)
```

AST · строки 2769–2787

```
2773 Объявляет — auto status = CheckAttrType(attr, OrtOpAttrType::ORT_OP_ATTR_STRING);
2774 Если (!status.IsOK())
2774   Возвращает status
2775 Объявляет — auto size = GetDataSize(attr, OrtOpAttrType::ORT_OP_ATTR_STRING);
2776 Объявляет — std::string result;
2777 Если (size > 0)
2778   Вызывает result.resize(size)
2780   Объявляет — auto* buffer = &result[0];
2781   Записывает в status значение Status{GetApi().ReadOpAttr( attr, OrtOpAttrType::ORT_OP_ATTR_STRING, buffer, size, &size)}
2783   Если (!status.IsOK())
2783     Возвращает status
2785 Вызывает out.swap(result)
2786 Возвращает status
```

<a id="sym-534853"></a>

## Ort::detail::GetValueImpl::GetValues

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2788 · function

```
Status Ort::detail::GetValueImpl::GetValues(const OrtOpAttr * attr,std::vector<std::string> & out)
```

AST · строки 2788–2810

```
2789 Объявляет — auto status = CheckAttrType(attr, OrtOpAttrType::ORT_OP_ATTR_STRINGS);
2790 Если (!status.IsOK())
2790   Возвращает status
2792 Объявляет — std::vector<std::string> result;
2793 Объявляет — size_t total_buffer_size = GetDataSize(attr, OrtOpAttrType::ORT_OP_ATTR_STRINGS);
2794 Если (total_buffer_size > 0)
2796   Объявляет — std::vector<char> buffer(total_buffer_size);
2797   Записывает в status значение Status{GetApi().ReadOpAttr(attr, OrtOpAttrType::ORT_OP_ATTR_STRINGS, buffer.data(), total_buffer_size, &total_buffer_size)}
2799   Если (!status.IsOK())
2799     Возвращает status
2801   Объявляет — const char* data = buffer.data();
2802   Объявляет — const char* end = data + total_buffer_size;
2803   Цикл с условием — while (data < end)
2804     Вызывает result.emplace_back(data)
2805     Обновляет data операцией += с result.back().size() + 1
2808 Вызывает out.swap(result)
2809 Возвращает status
```

<a id="sym-534854"></a>

## Ort::detail::ConstOpAttrImpl::GetValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2815 · function

```
Status Ort::detail::ConstOpAttrImpl::GetValue(R & out) const
```

AST · строки 2815–2817

```
2816 Возвращает GetValueImpl<R>::GetValue(this->p_, out)
```

<a id="sym-534855"></a>

## Ort::detail::ConstOpAttrImpl::GetValueArray

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2821 · function

```
Status Ort::detail::ConstOpAttrImpl::GetValueArray(std::vector<R> & out) const
```

AST · строки 2821–2823

```
2822 Возвращает GetValueImpl<R>::GetValues(this->p_, out)
```

<a id="sym-534856"></a>

## Ort::detail::ConstOpAttrImpl::GetTensorAttributeAsOrtValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2826 · function

```
Status Ort::detail::ConstOpAttrImpl::GetTensorAttributeAsOrtValue(Value & out) const
```

AST · строки 2826–2832

```
2827 Объявляет — OrtValue* tensor_value = nullptr;
2828 Объявляет — auto status = Status(GetApi().OpAttr_GetTensorAttributeAsOrtValue(this->p_, &tensor_value));
2829 Если (!status.IsOK())
2829   Возвращает status
2830 Записывает в out значение Value{tensor_value}
2831 Возвращает status
```

<a id="sym-534857"></a>

## Ort::detail::ConstOpAttrImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2835 · function

```
std::string Ort::detail::ConstOpAttrImpl::GetName() const
```

AST · строки 2835–2842

```
2836 Объявляет — const char* name = nullptr;
2837 Вызывает ThrowOnError(GetApi().OpAttr_GetName(this->p_, &name))
2838 Если (name != nullptr)
2839   Возвращает name
2841 Возвращает {}
```

<a id="sym-534858"></a>

## Ort::detail::ConstOpAttrImpl::GetType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2845 · function

```
OrtOpAttrType Ort::detail::ConstOpAttrImpl::GetType() const
```

AST · строки 2845–2849

```
2846 Объявляет — OrtOpAttrType type;
2847 Вызывает ThrowOnError(GetApi().OpAttr_GetType(this->p_, &type))
2848 Возвращает type
```

<a id="sym-534859"></a>

## Ort::OpAttr::OpAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2852 · function

```
Ort::OpAttr::OpAttr(const char * name,const void * data,int len,OrtOpAttrType type)
```

AST · строки 2852–2854

```
2853 Вызывает Ort::ThrowOnError(GetApi().CreateOpAttr(name, data, len, type, &p_))
```

<a id="sym-534860"></a>

## Ort::detail::KernelInfoImpl::Copy

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2858 · function

```
KernelInfo Ort::detail::KernelInfoImpl::Copy() const
```

AST · строки 2858–2862

```
2859 Объявляет — OrtKernelInfo* info_copy = nullptr;
2860 Вызывает Ort::ThrowOnError(GetApi().CopyKernelInfo(this->p_, &info_copy))
2861 Возвращает KernelInfo{info_copy}
```

<a id="sym-534861"></a>

## Ort::detail::KernelInfoImpl::GetInputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2865 · function

```
size_t Ort::detail::KernelInfoImpl::GetInputCount() const
```

AST · строки 2865–2869

```
2866 Объявляет — size_t out = 0;
2867 Вызывает ThrowOnError(GetApi().KernelInfo_GetInputCount(this->p_, &out))
2868 Возвращает out
```

<a id="sym-534862"></a>

## Ort::detail::KernelInfoImpl::GetOutputCount

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2872 · function

```
size_t Ort::detail::KernelInfoImpl::GetOutputCount() const
```

AST · строки 2872–2876

```
2873 Объявляет — size_t out = 0;
2874 Вызывает ThrowOnError(GetApi().KernelInfo_GetOutputCount(this->p_, &out))
2875 Возвращает out
```

<a id="sym-534863"></a>

## Ort::detail::KernelInfoImpl::GetInputName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2879 · function

```
std::string Ort::detail::KernelInfoImpl::GetInputName(size_t index) const
```

AST · строки 2879–2891

```
2880 Объявляет — size_t size = 0;
2883 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetInputName(this->p_, index, nullptr, &size))
2885 Объявляет — std::string out;
2886 Вызывает out.resize(size)
2887 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetInputName(this->p_, index, &out[0], &size))
2888 Вызывает out.resize(size - 1)
2890 Возвращает out
```

<a id="sym-534864"></a>

## Ort::detail::KernelInfoImpl::GetOutputName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2894 · function

```
std::string Ort::detail::KernelInfoImpl::GetOutputName(size_t index) const
```

AST · строки 2894–2906

```
2895 Объявляет — size_t size = 0;
2898 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetOutputName(this->p_, index, nullptr, &size))
2900 Объявляет — std::string out;
2901 Вызывает out.resize(size)
2902 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetOutputName(this->p_, index, &out[0], &size))
2903 Вызывает out.resize(size - 1)
2905 Возвращает out
```

<a id="sym-534865"></a>

## Ort::detail::KernelInfoImpl::GetInputTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2909 · function

```
TypeInfo Ort::detail::KernelInfoImpl::GetInputTypeInfo(size_t index) const
```

AST · строки 2909–2913

```
2910 Объявляет — OrtTypeInfo* out = nullptr;
2911 Вызывает ThrowOnError(GetApi().KernelInfo_GetInputTypeInfo(this->p_, index, &out))
2912 Возвращает TypeInfo{out}
```

<a id="sym-534866"></a>

## Ort::detail::KernelInfoImpl::GetOutputTypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2916 · function

```
TypeInfo Ort::detail::KernelInfoImpl::GetOutputTypeInfo(size_t index) const
```

AST · строки 2916–2920

```
2917 Объявляет — OrtTypeInfo* out = nullptr;
2918 Вызывает ThrowOnError(GetApi().KernelInfo_GetOutputTypeInfo(this->p_, index, &out))
2919 Возвращает TypeInfo{out}
```

<a id="sym-534867"></a>

## Ort::detail::KernelInfoImpl::GetTensorAttribute

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2923 · function

```
Value Ort::detail::KernelInfoImpl::GetTensorAttribute(const char * name,OrtAllocator * allocator) const
```

AST · строки 2923–2927

```
2924 Объявляет — OrtValue* out = nullptr;
2925 Вызывает ThrowOnError(GetApi().KernelInfoGetAttribute_tensor(this->p_, name, allocator, &out))
2926 Возвращает Value{out}
```

<a id="sym-534868"></a>

## Ort::detail::KernelInfoImpl::GetTensorConstantInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2930 · function

```
ConstValue Ort::detail::KernelInfoImpl::GetTensorConstantInput(size_t index,int * is_constant) const
```

AST · строки 2930–2934

```
2931 Объявляет — const OrtValue* out = nullptr;
2932 Вызывает ThrowOnError(GetApi().KernelInfoGetConstantInput_tensor(this->p_, index, is_constant, &out))
2933 Возвращает ConstValue{out}
```

<a id="sym-534869"></a>

## Ort::detail::KernelInfoImpl::GetNodeName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2937 · function

```
std::string Ort::detail::KernelInfoImpl::GetNodeName() const
```

AST · строки 2937–2949

```
2938 Объявляет — size_t size = 0;
2941 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetNodeName(this->p_, nullptr, &size))
2943 Объявляет — std::string out;
2944 Вызывает out.resize(size)
2945 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetNodeName(this->p_, &out[0], &size))
2946 Вызывает out.resize(size - 1)
2948 Возвращает out
```

<a id="sym-534870"></a>

## Ort::detail::KernelInfoImpl::GetLogger

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2952 · function

```
Logger Ort::detail::KernelInfoImpl::GetLogger() const
```

AST · строки 2952–2956

```
2953 Объявляет — const OrtLogger* out = nullptr;
2954 Вызывает ThrowOnError(GetApi().KernelInfo_GetLogger(this->p_, &out))
2955 Возвращает Logger{out}
```

<a id="sym-534871"></a>

## Ort::detail::KernelInfoImpl::GetConfigEntries

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2959 · function

```
KeyValuePairs Ort::detail::KernelInfoImpl::GetConfigEntries() const
```

AST · строки 2959–2963

```
2960 Объявляет — OrtKeyValuePairs* out = nullptr;
2961 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetConfigEntries(this->p_, &out))
2962 Возвращает KeyValuePairs{out}
```

<a id="sym-534872"></a>

## Ort::detail::KernelInfoImpl::GetOperatorDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2966 · function

```
std::string Ort::detail::KernelInfoImpl::GetOperatorDomain() const
```

AST · строки 2966–2978

```
2967 Объявляет — size_t size = 0;
2970 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetOperatorDomain(this->p_, nullptr, &size))
2972 Объявляет — std::string out;
2973 Вызывает out.resize(size)
2974 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetOperatorDomain(this->p_, &out[0], &size))
2975 Вызывает out.resize(size - 1)
2977 Возвращает out
```

<a id="sym-534873"></a>

## Ort::detail::KernelInfoImpl::GetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2981 · function

```
std::string Ort::detail::KernelInfoImpl::GetOperatorType() const
```

AST · строки 2981–2993

```
2982 Объявляет — size_t size = 0;
2985 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetOperatorType(this->p_, nullptr, &size))
2987 Объявляет — std::string out;
2988 Вызывает out.resize(size)
2989 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetOperatorType(this->p_, &out[0], &size))
2990 Вызывает out.resize(size - 1)
2992 Возвращает out
```

<a id="sym-534874"></a>

## Ort::detail::KernelInfoImpl::GetOperatorSinceVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 2996 · function

```
int Ort::detail::KernelInfoImpl::GetOperatorSinceVersion() const
```

AST · строки 2996–3000

```
2997 Объявляет — int out = 0;
2998 Вызывает Ort::ThrowOnError(GetApi().KernelInfo_GetOperatorSinceVersion(this->p_, &out))
2999 Возвращает out
```

<a id="sym-534875"></a>

## Ort::detail::KernelInfoImpl::GetEp

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3003 · function

```
const OrtEp * Ort::detail::KernelInfoImpl::GetEp() const
```

AST · строки 3003–3007

```
3004 Объявляет — const OrtEp* ep = nullptr;
3005 Вызывает Ort::ThrowOnError(GetEpApi().KernelInfo_GetEp(this->p_, &ep))
3006 Возвращает ep
```

<a id="sym-534876"></a>

## Ort::detail::attr_utils::GetAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3009 · function

```
void Ort::detail::attr_utils::GetAttr(const OrtKernelInfo * p,const char * name,float & out)
```

AST · строки 3009–3011

```
3010 Вызывает Ort::ThrowOnError(GetApi().KernelInfoGetAttribute_float(p, name, &out))
```

<a id="sym-534877"></a>

## Ort::detail::attr_utils::GetAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3013 · function

```
void Ort::detail::attr_utils::GetAttr(const OrtKernelInfo * p,const char * name,int64_t & out)
```

AST · строки 3013–3015

```
3014 Вызывает Ort::ThrowOnError(GetApi().KernelInfoGetAttribute_int64(p, name, &out))
```

<a id="sym-534878"></a>

## Ort::detail::attr_utils::GetAttr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3017 · function

```
void Ort::detail::attr_utils::GetAttr(const OrtKernelInfo * p,const char * name,std::string & result)
```

AST · строки 3017–3027

```
3018 Объявляет — size_t size = 0;
3020 Вызывает Ort::ThrowOnError(GetApi().KernelInfoGetAttribute_string(p, name, nullptr, &size))
3022 Объявляет — std::string out;
3023 Вызывает out.resize(size)
3024 Вызывает Ort::ThrowOnError(GetApi().KernelInfoGetAttribute_string(p, name, &out[0], &size))
3025 Вызывает out.resize(size - 1)
3026 Вызывает out.swap(result)
```

<a id="sym-534879"></a>

## Ort::detail::attr_utils::GetAttrs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3029 · function

```
void Ort::detail::attr_utils::GetAttrs(const OrtKernelInfo * p,const char * name,std::vector<float> & result)
```

AST · строки 3029–3038

```
3030 Объявляет — size_t size = 0;
3032 Вызывает Ort::ThrowOnError(GetApi().KernelInfoGetAttributeArray_float(p, name, nullptr, &size))
3034 Объявляет — std::vector<float> out;
3035 Вызывает out.resize(size)
3036 Вызывает Ort::ThrowOnError(GetApi().KernelInfoGetAttributeArray_float(p, name, out.data(), &size))
3037 Вызывает out.swap(result)
```

<a id="sym-534880"></a>

## Ort::detail::attr_utils::GetAttrs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3040 · function

```
void Ort::detail::attr_utils::GetAttrs(const OrtKernelInfo * p,const char * name,std::vector<int64_t> & result)
```

AST · строки 3040–3050

```
3041 Объявляет — size_t size = 0;
3044 Вызывает Ort::ThrowOnError(GetApi().KernelInfoGetAttributeArray_int64(p, name, nullptr, &size))
3046 Объявляет — std::vector<int64_t> out;
3047 Вызывает out.resize(size)
3048 Вызывает Ort::ThrowOnError(GetApi().KernelInfoGetAttributeArray_int64(p, name, out.data(), &size))
3049 Вызывает out.swap(result)
```

<a id="sym-534881"></a>

## Ort::KernelInfo::KernelInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3053 · function

```
Ort::KernelInfo::KernelInfo(OrtKernelInfo * info)
```

AST · строки 3053–3053

```
3053 Инициализирует — : detail::KernelInfoImpl<OrtKernelInfo>{info}
3053 Пустое тело функции.
```

<a id="sym-534882"></a>

## Ort::Op::Op

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3055 · function

```
Ort::Op::Op(OrtOp * p)
```

AST · строки 3055–3055

```
3055 Инициализирует — : detail::Base<OrtOp>(p)
3055 Пустое тело функции.
```

<a id="sym-534883"></a>

## Ort::Op::Create

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3057 · function

```
Op Ort::Op::Create(const OrtKernelInfo * info,const char * op_name,const char * domain,int version,const char ** type_constraint_names,const ONNXTensorElementDataType * type_constraint_values,size_t type_constraint_count,const OpAttr * attr_values,size_t attr_count,size_t input_count,size_t output_count)
```

AST · строки 3057–3074

```
3063 Операция — static_assert(sizeof(OpAttr) == sizeof(OrtOpAttr*), "OpAttr's is expected to be just an array of OrtOpAttr in memory so we can reinterpret safely");
3065 Объявляет — auto attr_input_values = reinterpret_cast<const OrtOpAttr* const*>(attr_values);
3066 Объявляет — OrtOp* op;
3067 Вызывает Ort::ThrowOnError(GetApi().CreateOp(info, op_name, domain, version, type_constraint_names, type_constraint_values, static_cast<int>(type_constraint_count), attr_input_values, static_cast<int>(attr_count), static_cast<int>(input_count), static_cast<int>(output_count), &op))
3073 Возвращает Op{op}
```

<a id="sym-534884"></a>

## Ort::Op::Invoke

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3076 · function

```
void Ort::Op::Invoke(const OrtKernelContext * context,const Value * input_values,size_t input_count,Value * output_values,size_t output_count)
```

AST · строки 3076–3087

```
3081 Операция — static_assert(sizeof(Value) == sizeof(OrtValue*), "Value is really just an array of OrtValue* in memory, so we can reinterpret_cast safely");
3083 Объявляет — auto ort_input_values = reinterpret_cast<const OrtValue* const*>(input_values);
3084 Объявляет — auto ort_output_values = reinterpret_cast<OrtValue**>(output_values);
3085 Вызывает Ort::ThrowOnError(GetApi().InvokeOp(context, p_, ort_input_values, static_cast<int>(input_count), ort_output_values, static_cast<int>(output_count)))
```

<a id="sym-534885"></a>

## Ort::Op::Invoke

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3089 · function

```
void Ort::Op::Invoke(const OrtKernelContext * context,const OrtValue * const * input_values,size_t input_count,OrtValue * const * output_values,size_t output_count)
```

AST · строки 3089–3096

```
3094 Вызывает Ort::ThrowOnError(GetApi().InvokeOp(context, p_, input_values, static_cast<int>(input_count), output_values, static_cast<int>(output_count)))
```

<a id="sym-534886"></a>

## Ort::GetVersionString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3098 · function

```
std::string Ort::GetVersionString()
```

AST · строки 3098–3100

```
3099 Возвращает OrtGetApiBase()->GetVersionString()
```

<a id="sym-534887"></a>

## Ort::GetBuildInfoString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3102 · function

```
std::string Ort::GetBuildInfoString()
```

AST · строки 3102–3104

```
3103 Возвращает GetApi().GetBuildInfoString()
```

<a id="sym-534888"></a>

## Ort::GetAvailableProviders

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3106 · function

```
std::vector<std::string> Ort::GetAvailableProviders()
```

AST · строки 3106–3123

```
3107 Объявляет — char** providers;
3108 Объявляет — int len;
3110 Объявляет — auto release_fn = [&len](char** providers) { // This should always return nullptr. ThrowOnError(GetApi().ReleaseAvailableProviders(providers, len)); };
3115 Вызывает ThrowOnError(GetApi().GetAvailableProviders(&providers, &len))
3116 Объявляет — std::unique_ptr<char*, decltype(release_fn)> guard(providers, release_fn);
3117 Объявляет — std::vector<std::string> available_providers;
3118 Вызывает available_providers.reserve(static_cast<size_t>(len))
3119 Цикл — for (int i = 0; i < len; ++i)
3120   Вызывает available_providers.emplace_back(providers[i])
3122 Возвращает available_providers
```

<a id="sym-534889"></a>

## Ort::GetAvailableProviders::__anonbb6a84780402

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3110 · function

```
Ort::GetAvailableProviders::__anonbb6a84780402(char** providers)
```

Лямбда AST · строки 3110–3113

```
3110 Захват лямбды — [&len]
3112 Вызывает ThrowOnError(GetApi().ReleaseAvailableProviders(providers, len))
```

<a id="sym-534890"></a>

## Ort::CustomOpBase::GetSessionConfigs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3126 · function

```
void Ort::CustomOpBase::GetSessionConfigs(std::unordered_map<std::string,std::string> & out,ConstSessionOptions options) const
```

AST · строки 3126–3141

```
3128 Объявляет — const TOp* derived = static_cast<const TOp*>(this);
3129 Объявляет — std::vector<std::string> keys = derived->GetSessionConfigKeys();
3131 Вызывает out.reserve(keys.size())
3133 Объявляет — std::string config_entry_key = detail::MakeCustomOpConfigEntryKey(derived->GetName(), "");
3134 Объявляет — const size_t prefix_size = config_entry_key.length();
3136 Перебор — for (const auto& key : keys)
3137   Вызывает config_entry_key.resize(prefix_size)
3138   Вызывает config_entry_key.append(key)
3139   Записывает в out[key] значение options.GetConfigEntryOrDefault(config_entry_key.c_str(), "")
```

<a id="sym-534891"></a>

## Ort::ShapeInferContext::ShapeInferContext

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3143 · function

```
Ort::ShapeInferContext::ShapeInferContext(const OrtApi * ort_api,OrtShapeInferContext * ctx)
```

AST · строки 3143–3167

```
3144 Инициализирует — : ort_api_(ort_api), ctx_(ctx)
3145 Объявляет — size_t input_count = 0;
3146 Вызывает Ort::ThrowOnError(ort_api_->ShapeInferContext_GetInputCount(ctx_, &input_count))
3147 Цикл — for (size_t ith_input = 0; ith_input < input_count; ++ith_input)
3148   Объявляет — OrtTensorTypeAndShapeInfo* info{};
3149   Вызывает Ort::ThrowOnError(ort_api_->ShapeInferContext_GetInputTypeShape(ctx, ith_input, &info))
3150   Объявляет — TensorTypeAndShapeInfo type_shape_info(info);
3151   Объявляет — auto integer_shape = type_shape_info.GetShape();
3152   Объявляет — std::vector<const char*> symbolic_shape(integer_shape.size(), {});
3153   Если (!integer_shape.empty())
3154     Вызывает type_shape_info.GetSymbolicDimensions(&symbolic_shape[0], integer_shape.size())
3156   Объявляет — Shape shape;
3157   Цикл — for (size_t ith = 0; ith < integer_shape.size(); ++ith)
3158     Если (symbolic_shape[ith] && std::string{symbolic_shape[ith]}.size() > 0)
3159       Вызывает shape.emplace_back(symbolic_shape[ith])
3160     Иначе
3161       Вызывает shape.emplace_back(integer_shape[ith])
3164   Вызывает input_shapes_.push_back(std::move(shape))
3165   Вызывает type_shape_info.release()
```

<a id="sym-534892"></a>

## Ort::ShapeInferContext::SetOutputShape

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3169 · function

```
Status Ort::ShapeInferContext::SetOutputShape(size_t indice,const Shape & shape,ONNXTensorElementDataType type)
```

AST · строки 3169–3200

```
3170 Объявляет — OrtTensorTypeAndShapeInfo* info = {};
3171 Вызывает ORT_CXX_RETURN_ON_API_FAIL(ort_api_->CreateTensorTypeAndShapeInfo(&info))
3172 Вызывает ORT_CXX_RETURN_ON_API_FAIL(ort_api_->SetTensorElementType(info, type))
3174 Операция — using InfoPtr = std::unique_ptr<OrtTensorTypeAndShapeInfo, std::function<void(OrtTensorTypeAndShapeInfo*)>>;
3176 Объявляет — InfoPtr info_ptr(info, [this](OrtTensorTypeAndShapeInfo* obj) { ort_api_->ReleaseTensorTypeAndShapeInfo(obj); });
3180 Объявляет — std::vector<int64_t> integer_dims;
3181 Объявляет — std::vector<const char*> symbolic_dims;
3183 Перебор — for (const auto dim : shape)
3184   Если (dim.IsInt())
3185     Вызывает integer_dims.push_back(dim.AsInt())
3186     Вызывает symbolic_dims.push_back("")
3187   Иначе
3188     Если (!dim.AsSym() || std::string{dim.AsSym()}.empty())
3189       Вызывает ORT_CXX_API_THROW("Symbolic dim must not be an empty string", ORT_INVALID_ARGUMENT)
3191     Вызывает integer_dims.push_back(SymbolicInteger::INVALID_INT_DIM)
3192     Вызывает symbolic_dims.push_back(dim.AsSym())
3196 Вызывает ORT_CXX_RETURN_ON_API_FAIL(ort_api_->SetDimensions(info, integer_dims.data(), integer_dims.size()))
3197 Вызывает ORT_CXX_RETURN_ON_API_FAIL(ort_api_->SetSymbolicDimensions(info, symbolic_dims.data(), symbolic_dims.size()))
3198 Вызывает ORT_CXX_RETURN_ON_API_FAIL(ort_api_->ShapeInferContext_SetOutputTypeShape(ctx_, indice, info))
3199 Возвращает Status{nullptr}
```

<a id="sym-534893"></a>

## Ort::ShapeInferContext::SetOutputShape::__anonbb6a84780502

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3176 · function

```
Ort::ShapeInferContext::SetOutputShape::__anonbb6a84780502(OrtTensorTypeAndShapeInfo* obj)
```

Лямбда AST · строки 3176–3178

```
3176 Захват лямбды — [this]
3177 Вызывает ort_api_->ReleaseTensorTypeAndShapeInfo(obj)
```

<a id="sym-534894"></a>

## Ort::ShapeInferContext::GetAttrInt

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3202 · function

```
int64_t Ort::ShapeInferContext::GetAttrInt(const char * attr_name)
```

AST · строки 3202–3210

```
3203 Объявляет — auto attr = GetAttrHdl(attr_name);
3204 Объявляет — int64_t value;
3205 Объявляет — Status status = attr.GetValue<int64_t>(value);
3206 Если (!status.IsOK())
3207   Вызывает ORT_CXX_API_THROW("Getting int attribute failed: " + status.GetErrorMessage(), status.GetErrorCode())
3209 Возвращает value
```

<a id="sym-534895"></a>

## Ort::ShapeInferContext::GetAttrInts

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3212 · function

```
ShapeInferContext::Ints Ort::ShapeInferContext::GetAttrInts(const char * attr_name)
```

AST · строки 3212–3220

```
3213 Объявляет — auto attr = GetAttrHdl(attr_name);
3214 Объявляет — ShapeInferContext::Ints result;
3215 Объявляет — auto status = attr.GetValueArray<int64_t>(result);
3216 Если (!status.IsOK())
3217   Вызывает ORT_CXX_API_THROW("Getting ints attribute failed: " + status.GetErrorMessage(), status.GetErrorCode())
3219 Возвращает result
```

<a id="sym-534896"></a>

## Ort::ShapeInferContext::GetAttrFloat

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3222 · function

```
float Ort::ShapeInferContext::GetAttrFloat(const char * attr_name)
```

AST · строки 3222–3230

```
3223 Объявляет — auto attr = GetAttrHdl(attr_name);
3224 Объявляет — float value;
3225 Объявляет — Status status = attr.GetValue<float>(value);
3226 Если (!status.IsOK())
3227   Вызывает ORT_CXX_API_THROW("Getting float attribute failed: " + status.GetErrorMessage(), status.GetErrorCode())
3229 Возвращает value
```

<a id="sym-534897"></a>

## Ort::ShapeInferContext::GetAttrFloats

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3232 · function

```
ShapeInferContext::Floats Ort::ShapeInferContext::GetAttrFloats(const char * attr_name)
```

AST · строки 3232–3240

```
3233 Объявляет — auto attr = GetAttrHdl(attr_name);
3234 Объявляет — ShapeInferContext::Floats result;
3235 Объявляет — auto status = attr.GetValueArray<float>(result);
3236 Если (!status.IsOK())
3237   Вызывает ORT_CXX_API_THROW("Getting floats attribute failed: " + status.GetErrorMessage(), status.GetErrorCode())
3239 Возвращает result
```

<a id="sym-534898"></a>

## Ort::ShapeInferContext::GetAttrString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3242 · function

```
std::string Ort::ShapeInferContext::GetAttrString(const char * attr_name)
```

AST · строки 3242–3250

```
3243 Объявляет — auto attr = GetAttrHdl(attr_name);
3244 Объявляет — std::string value;
3245 Объявляет — Status status = attr.GetValue<std::string>(value);
3246 Если (!status.IsOK())
3247   Вызывает ORT_CXX_API_THROW("Getting string attribute failed: " + status.GetErrorMessage(), status.GetErrorCode())
3249 Возвращает value
```

<a id="sym-534899"></a>

## Ort::ShapeInferContext::GetAttrStrings

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3252 · function

```
ShapeInferContext::Strings Ort::ShapeInferContext::GetAttrStrings(const char * attr_name)
```

AST · строки 3252–3260

```
3253 Объявляет — auto attr = GetAttrHdl(attr_name);
3254 Объявляет — ShapeInferContext::Strings result;
3255 Объявляет — auto status = attr.GetValueArray<std::string>(result);
3256 Если (!status.IsOK())
3257   Вызывает ORT_CXX_API_THROW("Getting strings attribute failed: " + status.GetErrorMessage(), status.GetErrorCode())
3259 Возвращает result
```

<a id="sym-534900"></a>

## Ort::ShapeInferContext::GetAttrHdl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3262 · function

```
ConstOpAttr Ort::ShapeInferContext::GetAttrHdl(const char * attr_name) const
```

AST · строки 3262–3266

```
3263 Объявляет — const OrtOpAttr* attr_hdl = {};
3264 Вызывает Ort::ThrowOnError(ort_api_->ShapeInferContext_GetAttribute(ctx_, attr_name, &attr_hdl))
3265 Возвращает ConstOpAttr{attr_hdl}
```

<a id="sym-534901"></a>

## Ort::detail::StringsToCharPtrs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3269 · function

```
std::vector<const char * > Ort::detail::StringsToCharPtrs(const std::vector<std::string> & strings)
```

AST · строки 3269–3276

```
3270 Объявляет — std::vector<const char*> ptrs;
3271 Вызывает ptrs.reserve(strings.size())
3272 Вызывает std::transform(strings.begin(), strings.end(), std::back_inserter(ptrs), [](const std::string& s) { return s.c_str(); })
3275 Возвращает ptrs
```

<a id="sym-534902"></a>

## Ort::detail::StringsToCharPtrs::__anonbb6a84780602

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3273 · function

```
Ort::detail::StringsToCharPtrs::__anonbb6a84780602(const std::string& s)
```

Лямбда AST · строки 3273–3273

```
3273 Захват лямбды — []
3273 Возвращает s.c_str()
```

<a id="sym-534903"></a>

## Ort::detail::ConstNodeImpl::GetId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3281 · function

```
size_t Ort::detail::ConstNodeImpl::GetId() const
```

AST · строки 3281–3285

```
3282 Объявляет — size_t id;
3283 Вызывает ThrowOnError(GetApi().Node_GetId(this->p_, &id))
3284 Возвращает id
```

<a id="sym-534904"></a>

## Ort::detail::ConstNodeImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3288 · function

```
std::string Ort::detail::ConstNodeImpl::GetName() const
```

AST · строки 3288–3292

```
3289 Объявляет — const char* name;
3290 Вызывает ThrowOnError(GetApi().Node_GetName(this->p_, &name))
3291 Возвращает std::string(name)
```

<a id="sym-534905"></a>

## Ort::detail::ConstNodeImpl::GetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3295 · function

```
std::string Ort::detail::ConstNodeImpl::GetOperatorType() const
```

AST · строки 3295–3299

```
3296 Объявляет — const char* type;
3297 Вызывает ThrowOnError(GetApi().Node_GetOperatorType(this->p_, &type))
3298 Возвращает std::string(type)
```

<a id="sym-534906"></a>

## Ort::detail::ConstNodeImpl::GetDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3302 · function

```
std::string Ort::detail::ConstNodeImpl::GetDomain() const
```

AST · строки 3302–3306

```
3303 Объявляет — const char* domain;
3304 Вызывает ThrowOnError(GetApi().Node_GetDomain(this->p_, &domain))
3305 Возвращает std::string(domain)
```

<a id="sym-534907"></a>

## Ort::detail::ConstNodeImpl::GetSinceVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3309 · function

```
int Ort::detail::ConstNodeImpl::GetSinceVersion() const
```

AST · строки 3309–3313

```
3310 Объявляет — int since_version;
3311 Вызывает ThrowOnError(GetApi().Node_GetSinceVersion(this->p_, &since_version))
3312 Возвращает since_version
```

<a id="sym-534908"></a>

## Ort::detail::ConstNodeImpl::GetInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3316 · function

```
std::vector<ConstValueInfo> Ort::detail::ConstNodeImpl::GetInputs() const
```

AST · строки 3316–3326

```
3317 Операция — static_assert(sizeof(const OrtValueInfo*) == sizeof(ConstValueInfo));
3318 Объявляет — size_t num_vi;
3319 Вызывает ThrowOnError(GetApi().Node_GetNumInputs(this->p_, &num_vi))
3320 Объявляет — std::vector<ConstValueInfo> result;
3321 Если (num_vi > 0)
3322   Вызывает result.resize(num_vi)
3323   Вызывает ThrowOnError(GetApi().Node_GetInputs(this->p_, reinterpret_cast<const OrtValueInfo**>(result.data()), num_vi))
3325 Возвращает result
```

<a id="sym-534909"></a>

## Ort::detail::ConstNodeImpl::GetOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3329 · function

```
std::vector<ConstValueInfo> Ort::detail::ConstNodeImpl::GetOutputs() const
```

AST · строки 3329–3339

```
3330 Операция — static_assert(sizeof(const OrtValueInfo*) == sizeof(ConstValueInfo));
3331 Объявляет — size_t num_vi;
3332 Вызывает ThrowOnError(GetApi().Node_GetNumOutputs(this->p_, &num_vi))
3333 Объявляет — std::vector<ConstValueInfo> result;
3334 Если (num_vi > 0)
3335   Вызывает result.resize(num_vi)
3336   Вызывает ThrowOnError(GetApi().Node_GetOutputs(this->p_, reinterpret_cast<const OrtValueInfo**>(result.data()), num_vi))
3338 Возвращает result
```

<a id="sym-534910"></a>

## Ort::detail::ConstNodeImpl::GetImplicitInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3342 · function

```
std::vector<ConstValueInfo> Ort::detail::ConstNodeImpl::GetImplicitInputs() const
```

AST · строки 3342–3353

```
3343 Операция — static_assert(sizeof(const OrtValueInfo*) == sizeof(ConstValueInfo));
3344 Объявляет — size_t num_vi;
3345 Вызывает ThrowOnError(GetApi().Node_GetNumImplicitInputs(this->p_, &num_vi))
3346 Объявляет — std::vector<ConstValueInfo> result;
3347 Если (num_vi > 0)
3348   Вызывает result.resize(num_vi)
3349   Вызывает ThrowOnError(GetApi().Node_GetImplicitInputs(this->p_, reinterpret_cast<const OrtValueInfo**>(result.data()), num_vi))
3352 Возвращает result
```

<a id="sym-534911"></a>

## Ort::detail::ConstNodeImpl::GetAttributes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3356 · function

```
std::vector<ConstOpAttr> Ort::detail::ConstNodeImpl::GetAttributes() const
```

AST · строки 3356–3366

```
3357 Операция — static_assert(sizeof(const OrtOpAttr*) == sizeof(ConstOpAttr), "Must be the same size");
3358 Объявляет — size_t num_attrs;
3359 Вызывает ThrowOnError(GetApi().Node_GetNumAttributes(this->p_, &num_attrs))
3360 Объявляет — std::vector<ConstOpAttr> attrs;
3361 Если (num_attrs > 0)
3362   Вызывает attrs.resize(num_attrs)
3363   Вызывает ThrowOnError(GetApi().Node_GetAttributes(this->p_, reinterpret_cast<const OrtOpAttr**>(attrs.data()), num_attrs))
3365 Возвращает attrs
```

<a id="sym-534912"></a>

## Ort::detail::ConstNodeImpl::GetAttributeByName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3369 · function

```
Status Ort::detail::ConstNodeImpl::GetAttributeByName(const std::string & name,ConstOpAttr & out) const
```

AST · строки 3369–3374

```
3370 Объявляет — const OrtOpAttr* attr = nullptr;
3371 Объявляет — auto status = Status(GetApi().Node_GetAttributeByName(this->p_, name.c_str(), &attr));
3372 Записывает в out значение ConstOpAttr{attr}
3373 Возвращает status
```

<a id="sym-534913"></a>

## Ort::detail::ConstNodeImpl::GetSubgraphs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3377 · function

```
std::vector<AttrNameSubgraph> Ort::detail::ConstNodeImpl::GetSubgraphs() const
```

AST · строки 3377–3391

```
3378 Объявляет — size_t num_graphs;
3379 Вызывает ThrowOnError(GetApi().Node_GetNumSubgraphs(this->p_, &num_graphs))
3380 Объявляет — std::vector<AttrNameSubgraph> result;
3381 Если (num_graphs > 0)
3382   Объявляет — std::vector<const OrtGraph*> sub_graphs(num_graphs);
3383   Объявляет — std::vector<const char*> attr_names(num_graphs);
3384   Вызывает ThrowOnError(GetApi().Node_GetSubgraphs(this->p_, sub_graphs.data(), num_graphs, attr_names.data()))
3385   Вызывает result.reserve(num_graphs)
3386   Цикл — for (size_t i = 0; i < num_graphs; ++i)
3387     Вызывает result.push_back({std::string(attr_names[i]), ConstGraph{sub_graphs[i]}})
3390 Возвращает result
```

<a id="sym-534914"></a>

## Ort::detail::ConstNodeImpl::GetGraph

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3394 · function

```
ConstGraph Ort::detail::ConstNodeImpl::GetGraph() const
```

AST · строки 3394–3398

```
3395 Объявляет — const OrtGraph* graph;
3396 Вызывает ThrowOnError(GetApi().Node_GetGraph(this->p_, &graph))
3397 Возвращает ConstGraph{graph}
```

<a id="sym-534915"></a>

## Ort::detail::ConstNodeImpl::GetEpName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3401 · function

```
std::string Ort::detail::ConstNodeImpl::GetEpName() const
```

AST · строки 3401–3405

```
3402 Объявляет — const char* name;
3403 Вызывает ThrowOnError(GetApi().Node_GetEpName(this->p_, &name))
3404 Возвращает std::string(name)
```

<a id="sym-534916"></a>

## Ort::Node::Init

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3411 · function

```
void Ort::Node::Init(const std::string & operator_name,const std::string & operator_domain,const std::string & node_name,const std::vector<std::string> & input_names,const std::vector<std::string> & output_names,std::vector<OpAttr> & attributes,OrtNode * & node)
```

AST · строки 3411–3433

```
3417 Объявляет — auto inputs = detail::StringsToCharPtrs(input_names);
3418 Объявляет — auto outputs = detail::StringsToCharPtrs(output_names);
3420 Объявляет — std::vector<OrtOpAttr*> attributes_ptrs;
3421 Вызывает attributes_ptrs.reserve(attributes.size())
3422 Вызывает std::transform(attributes.begin(), attributes.end(), std::back_inserter(attributes_ptrs), [](OpAttr& attr) -> OrtOpAttr* { return attr; })
3425 Вызывает ThrowOnError(GetModelEditorApi().CreateNode(operator_name.c_str(), operator_domain.c_str(), node_name.c_str(), inputs.data(), inputs.size(), outputs.data(), outputs.size(), attributes_ptrs.data(), attributes_ptrs.size(), &node))
3432 Вызывает std::for_each(attributes.begin(), attributes.end(), [](OpAttr& attr) { attr.release(); })
```

<a id="sym-534917"></a>

## Ort::Node::Init::__anonbb6a84780702

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3423 · function

```
OrtOpAttr * Ort::Node::Init::__anonbb6a84780702(OpAttr& attr)
```

Лямбда AST · строки 3423–3423

```
3423 Захват лямбды — []
3423 Возвращает attr
```

<a id="sym-534918"></a>

## Ort::Node::Init::__anonbb6a84780802

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3432 · function

```
Ort::Node::Init::__anonbb6a84780802(OpAttr& attr)
```

Лямбда AST · строки 3432–3432

```
3432 Захват лямбды — []
3432 Вызывает attr.release()
```

<a id="sym-534919"></a>

## Ort::Node::Node

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3435 · function

```
Ort::Node::Node(const std::string & operator_name,const std::string & operator_domain,const std::string & node_name,const std::vector<std::string> & input_names,const std::vector<std::string> & output_names,std::vector<OpAttr> & attributes)
```

Передаёт управление Init с аргументами operator_name, operator_domain, node_name, input_names, output_names, attributes, p_. Сам вызов записан как отдельная инструкция.

AST · строки 3435–3441

```
3440 Вызывает Init(operator_name, operator_domain, node_name, input_names, output_names, attributes, p_)
```

<a id="sym-534920"></a>

## Ort::Node::Node

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3443 · function

```
Ort::Node::Node(const std::string & operator_name,const std::string & operator_domain,const std::string & node_name,const std::vector<std::string> & input_names,const std::vector<std::string> & output_names)
```

AST · строки 3443–3449

```
3447 Объявляет — std::vector<OpAttr> empty_attributes;
3448 Вызывает Init(operator_name, operator_domain, node_name, input_names, output_names, empty_attributes, p_)
```

<a id="sym-534921"></a>

## Ort::ValueInfo::ValueInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3450 · function

```
Ort::ValueInfo::ValueInfo(const std::string & name,const ConstTypeInfo & type_info)
```

AST · строки 3450–3452

```
3451 Вызывает ThrowOnError(GetModelEditorApi().CreateValueInfo(name.c_str(), type_info, &p_))
```

<a id="sym-534922"></a>

## Ort::detail::ConstValueInfoImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3457 · function

```
std::string Ort::detail::ConstValueInfoImpl::GetName() const
```

AST · строки 3457–3461

```
3458 Объявляет — const char* p = nullptr;
3459 Вызывает ThrowOnError(GetApi().GetValueInfoName(this->p_, &p))
3460 Возвращает std::string(p)
```

<a id="sym-534923"></a>

## Ort::detail::ConstValueInfoImpl::TypeInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3464 · function

```
ConstTypeInfo Ort::detail::ConstValueInfoImpl::TypeInfo() const
```

AST · строки 3464–3468

```
3465 Объявляет — const OrtTypeInfo* type_info = nullptr;
3466 Вызывает ThrowOnError(GetApi().GetValueInfoTypeInfo(this->p_, &type_info))
3467 Возвращает ConstTypeInfo{type_info}
```

<a id="sym-534924"></a>

## Ort::detail::ConstValueInfoImpl::GetProducerNode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3471 · function

```
ValueInfoConsumerProducerInfo Ort::detail::ConstValueInfoImpl::GetProducerNode() const
```

AST · строки 3471–3479

```
3472 Объявляет — ValueInfoConsumerProducerInfo info;
3473 Объявляет — const OrtNode* producer;
3474 Объявляет — size_t index;
3475 Вызывает ThrowOnError(GetApi().ValueInfo_GetValueProducer(this->p_, &producer, &index))
3476 Записывает в info.node значение ConstNode(producer)
3477 Записывает в info.index значение static_cast<int64_t>(index)
3478 Возвращает info
```

<a id="sym-534925"></a>

## Ort::detail::ConstValueInfoImpl::GetConsumers

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3482 · function

```
std::vector<ValueInfoConsumerProducerInfo> Ort::detail::ConstValueInfoImpl::GetConsumers() const
```

AST · строки 3482–3496

```
3483 Объявляет — size_t num = 0;
3484 Вызывает ThrowOnError(GetApi().ValueInfo_GetValueNumConsumers(this->p_, &num))
3485 Объявляет — std::vector<ValueInfoConsumerProducerInfo> out;
3486 Если (num > 0)
3487   Объявляет — std::vector<const OrtNode*> nodes(num);
3488   Объявляет — std::vector<int64_t> indices(num);
3489   Вызывает ThrowOnError(GetApi().ValueInfo_GetValueConsumers(this->p_, nodes.data(), indices.data(), num))
3490   Вызывает out.reserve(num)
3491   Цикл — for (size_t i = 0; i < num; ++i)
3492     Вызывает out.push_back({ConstNode{nodes[i]}, indices[i]})
3495 Возвращает out
```

<a id="sym-534926"></a>

## Ort::detail::ConstValueInfoImpl::GetInitializer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3499 · function

```
Status Ort::detail::ConstValueInfoImpl::GetInitializer(ConstValue & value) const
```

AST · строки 3499–3505

```
3500 Объявляет — const OrtValue* out = nullptr;
3501 Объявляет — auto status = Status(GetApi().ValueInfo_GetInitializerValue(this->p_, &out));
3502 Если (!status.IsOK())
3502   Возвращает status
3503 Записывает в value значение ConstValue{out}
3504 Возвращает status
```

<a id="sym-534927"></a>

## Ort::detail::ConstValueInfoImpl::GetExternalInitializerInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3508 · function

```
Status Ort::detail::ConstValueInfoImpl::GetExternalInitializerInfo(ExternalInitializerInfo & info) const
```

AST · строки 3508–3514

```
3509 Объявляет — OrtExternalInitializerInfo* out = nullptr;
3510 Объявляет — auto status = Status(GetApi().ValueInfo_GetExternalInitializerInfo(this->p_, &out));
3511 Если (!status.IsOK())
3511   Возвращает status
3512 Записывает в info значение ExternalInitializerInfo{out}
3513 Возвращает status
```

<a id="sym-534928"></a>

## Ort::detail::ConstValueInfoImpl::IsRequiredGraphInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3517 · function

```
bool Ort::detail::ConstValueInfoImpl::IsRequiredGraphInput() const
```

AST · строки 3517–3521

```
3518 Объявляет — bool out = false;
3519 Вызывает ThrowOnError(GetApi().ValueInfo_IsRequiredGraphInput(this->p_, &out))
3520 Возвращает out
```

<a id="sym-534929"></a>

## Ort::detail::ConstValueInfoImpl::IsOptionalGraphInput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3524 · function

```
bool Ort::detail::ConstValueInfoImpl::IsOptionalGraphInput() const
```

AST · строки 3524–3528

```
3525 Объявляет — bool out = false;
3526 Вызывает ThrowOnError(GetApi().ValueInfo_IsOptionalGraphInput(this->p_, &out))
3527 Возвращает out
```

<a id="sym-534930"></a>

## Ort::detail::ConstValueInfoImpl::IsGraphOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3531 · function

```
bool Ort::detail::ConstValueInfoImpl::IsGraphOutput() const
```

AST · строки 3531–3535

```
3532 Объявляет — bool out = false;
3533 Вызывает ThrowOnError(GetApi().ValueInfo_IsGraphOutput(this->p_, &out))
3534 Возвращает out
```

<a id="sym-534931"></a>

## Ort::detail::ConstValueInfoImpl::IsConstantInitializer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3538 · function

```
bool Ort::detail::ConstValueInfoImpl::IsConstantInitializer() const
```

AST · строки 3538–3542

```
3539 Объявляет — bool out = false;
3540 Вызывает ThrowOnError(GetApi().ValueInfo_IsConstantInitializer(this->p_, &out))
3541 Возвращает out
```

<a id="sym-534932"></a>

## Ort::detail::ConstValueInfoImpl::IsFromOuterScope

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3545 · function

```
bool Ort::detail::ConstValueInfoImpl::IsFromOuterScope() const
```

AST · строки 3545–3549

```
3546 Объявляет — bool out = false;
3547 Вызывает ThrowOnError(GetApi().ValueInfo_IsFromOuterScope(this->p_, &out))
3548 Возвращает out
```

<a id="sym-534933"></a>

## Ort::detail::ConstGraphImpl::GetModelMetadata

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3552 · function

```
ModelMetadata Ort::detail::ConstGraphImpl::GetModelMetadata() const
```

AST · строки 3552–3556

```
3553 Объявляет — OrtModelMetadata* out;
3554 Вызывает ThrowOnError(GetApi().Graph_GetModelMetadata(this->p_, &out))
3555 Возвращает ModelMetadata{out}
```

<a id="sym-534934"></a>

## Ort::detail::ConstGraphImpl::GetName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3559 · function

```
std::string Ort::detail::ConstGraphImpl::GetName() const
```

AST · строки 3559–3563

```
3560 Объявляет — const char* name;
3561 Вызывает ThrowOnError(GetApi().Graph_GetName(this->p_, &name))
3562 Возвращает std::string(name)
```

<a id="sym-534935"></a>

## Ort::detail::ConstGraphImpl::GetModelPath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3566 · function

```
std::basic_string<ORTCHAR_T> Ort::detail::ConstGraphImpl::GetModelPath() const
```

AST · строки 3566–3570

```
3567 Объявляет — const ORTCHAR_T* path;
3568 Вызывает ThrowOnError(GetApi().Graph_GetModelPath(this->p_, &path))
3569 Возвращает std::basic_string<ORTCHAR_T>(path)
```

<a id="sym-534936"></a>

## Ort::detail::ConstGraphImpl::GetOnnxIRVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3573 · function

```
int64_t Ort::detail::ConstGraphImpl::GetOnnxIRVersion() const
```

AST · строки 3573–3577

```
3574 Объявляет — int64_t version;
3575 Вызывает ThrowOnError(GetApi().Graph_GetOnnxIRVersion(this->p_, &version))
3576 Возвращает version
```

<a id="sym-534937"></a>

## Ort::detail::ConstGraphImpl::GetOperatorSets

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3580 · function

```
std::vector<OperatorSet> Ort::detail::ConstGraphImpl::GetOperatorSets() const
```

AST · строки 3580–3596

```
3581 Объявляет — size_t num_opsets;
3582 Вызывает ThrowOnError(GetApi().Graph_GetNumOperatorSets(this->p_, &num_opsets))
3583 Объявляет — std::vector<OperatorSet> result;
3584 Если (num_opsets > 0)
3585   Объявляет — std::vector<const char*> domains;
3586   Объявляет — std::vector<int64_t> versions;
3587   Вызывает domains.resize(num_opsets)
3588   Вызывает versions.resize(num_opsets)
3589   Вызывает ThrowOnError(GetApi().Graph_GetOperatorSets(this->p_, domains.data(), versions.data(), num_opsets))
3590   Вызывает result.reserve(num_opsets)
3591   Цикл — for (size_t i = 0; i < num_opsets; ++i)
3592     Вызывает result.push_back({domains[i], versions[i]})
3595 Возвращает result
```

<a id="sym-534938"></a>

## Ort::detail::ConstGraphImpl::GetInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3599 · function

```
std::vector<ConstValueInfo> Ort::detail::ConstGraphImpl::GetInputs() const
```

AST · строки 3599–3609

```
3600 Операция — static_assert(sizeof(const OrtValueInfo*) == sizeof(ConstValueInfo));
3601 Объявляет — size_t num_vi;
3602 Вызывает ThrowOnError(GetApi().Graph_GetNumInputs(this->p_, &num_vi))
3603 Объявляет — std::vector<ConstValueInfo> result;
3604 Если (num_vi > 0)
3605   Вызывает result.resize(num_vi)
3606   Вызывает ThrowOnError(GetApi().Graph_GetInputs(this->p_, reinterpret_cast<const OrtValueInfo**>(result.data()), num_vi))
3608 Возвращает result
```

<a id="sym-534939"></a>

## Ort::detail::ConstGraphImpl::GetOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3612 · function

```
std::vector<ConstValueInfo> Ort::detail::ConstGraphImpl::GetOutputs() const
```

AST · строки 3612–3622

```
3613 Операция — static_assert(sizeof(const OrtValueInfo*) == sizeof(ConstValueInfo));
3614 Объявляет — size_t num_vi;
3615 Вызывает ThrowOnError(GetApi().Graph_GetNumOutputs(this->p_, &num_vi))
3616 Объявляет — std::vector<ConstValueInfo> result;
3617 Если (num_vi > 0)
3618   Вызывает result.resize(num_vi)
3619   Вызывает ThrowOnError(GetApi().Graph_GetOutputs(this->p_, reinterpret_cast<const OrtValueInfo**>(result.data()), num_vi))
3621 Возвращает result
```

<a id="sym-534940"></a>

## Ort::detail::ConstGraphImpl::GetInitializers

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3625 · function

```
std::vector<ConstValueInfo> Ort::detail::ConstGraphImpl::GetInitializers() const
```

AST · строки 3625–3636

```
3626 Операция — static_assert(sizeof(const OrtValueInfo*) == sizeof(ConstValueInfo));
3627 Объявляет — size_t num_vi;
3628 Вызывает ThrowOnError(GetApi().Graph_GetNumInitializers(this->p_, &num_vi))
3629 Объявляет — std::vector<ConstValueInfo> result;
3630 Если (num_vi > 0)
3631   Вызывает result.resize(num_vi)
3632   Вызывает ThrowOnError(GetApi().Graph_GetInitializers(this->p_, reinterpret_cast<const OrtValueInfo**>(result.data()), num_vi))
3635 Возвращает result
```

<a id="sym-534941"></a>

## Ort::detail::ConstGraphImpl::GetNodes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3639 · function

```
std::vector<ConstNode> Ort::detail::ConstGraphImpl::GetNodes() const
```

AST · строки 3639–3649

```
3640 Операция — static_assert(sizeof(const OrtNode*) == sizeof(ConstNode));
3641 Объявляет — size_t num_nodes;
3642 Вызывает ThrowOnError(GetApi().Graph_GetNumNodes(this->p_, &num_nodes))
3643 Объявляет — std::vector<ConstNode> result;
3644 Если (num_nodes > 0)
3645   Вызывает result.resize(num_nodes)
3646   Вызывает ThrowOnError(GetApi().Graph_GetNodes(this->p_, reinterpret_cast<const OrtNode**>(result.data()), num_nodes))
3648 Возвращает result
```

<a id="sym-534942"></a>

## Ort::detail::ConstGraphImpl::GetParentNode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3652 · function

```
ConstNode Ort::detail::ConstGraphImpl::GetParentNode() const
```

AST · строки 3652–3656

```
3653 Объявляет — const OrtNode* parent;
3654 Вызывает ThrowOnError(GetApi().Graph_GetParentNode(this->p_, &parent))
3655 Возвращает ConstNode{parent}
```

<a id="sym-534943"></a>

## Ort::detail::ConstGraphImpl::GetGraphView

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3659 · function

```
Graph Ort::detail::ConstGraphImpl::GetGraphView(const std::vector<ConstNode> & nodes) const
```

AST · строки 3659–3668

```
3660 Объявляет — OrtGraph* graph_viewer;
3661 Объявляет — std::vector<const OrtNode*> inputs_ptrs;
3662 Вызывает inputs_ptrs.reserve(nodes.size())
3663 Вызывает std::transform(nodes.begin(), nodes.end(), std::back_inserter(inputs_ptrs), [](ConstNode n) -> const OrtNode* { return n; })
3665 Вызывает ThrowOnError(GetApi().Graph_GetGraphView(this->p_, inputs_ptrs.data(), nodes.size(), &graph_viewer))
3667 Возвращает Graph{graph_viewer}
```

<a id="sym-534944"></a>

## Ort::detail::ConstGraphImpl::GetGraphView::__anonbb6a84780902

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3664 · function

```
const OrtNode * Ort::detail::ConstGraphImpl::GetGraphView::__anonbb6a84780902(ConstNode n)
```

Лямбда AST · строки 3664–3664

```
3664 Захват лямбды — []
3664 Возвращает n
```

<a id="sym-534945"></a>

## Ort::detail::GraphImpl::SetInputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3672 · function

```
void Ort::detail::GraphImpl::SetInputs(std::vector<ValueInfo> & inputs)
```

AST · строки 3672–3682

```
3673 Объявляет — std::vector<OrtValueInfo*> inputs_ptrs;
3674 Вызывает inputs_ptrs.reserve(inputs.size())
3675 Вызывает std::transform(inputs.begin(), inputs.end(), std::back_inserter(inputs_ptrs), [](ValueInfo& vi) -> OrtValueInfo* { return vi; })
3678 Вызывает ThrowOnError(GetModelEditorApi().SetGraphInputs(this->p_, inputs_ptrs.data(), inputs_ptrs.size()))
3681 Вызывает std::for_each(inputs.begin(), inputs.end(), [](ValueInfo& vi) { vi.release(); })
```

<a id="sym-534946"></a>

## Ort::detail::GraphImpl::SetInputs::__anonbb6a84780a02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3676 · function

```
OrtValueInfo * Ort::detail::GraphImpl::SetInputs::__anonbb6a84780a02(ValueInfo& vi)
```

Лямбда AST · строки 3676–3676

```
3676 Захват лямбды — []
3676 Возвращает vi
```

<a id="sym-534947"></a>

## Ort::detail::GraphImpl::SetInputs::__anonbb6a84780b02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3681 · function

```
Ort::detail::GraphImpl::SetInputs::__anonbb6a84780b02(ValueInfo& vi)
```

Лямбда AST · строки 3681–3681

```
3681 Захват лямбды — []
3681 Вызывает vi.release()
```

<a id="sym-534948"></a>

## Ort::detail::GraphImpl::SetOutputs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3685 · function

```
void Ort::detail::GraphImpl::SetOutputs(std::vector<ValueInfo> & outputs)
```

AST · строки 3685–3695

```
3686 Объявляет — std::vector<OrtValueInfo*> outputs_ptrs;
3687 Вызывает outputs_ptrs.reserve(outputs.size())
3688 Вызывает std::transform(outputs.begin(), outputs.end(), std::back_inserter(outputs_ptrs), [](ValueInfo& vi) -> OrtValueInfo* { return vi; })
3691 Вызывает ThrowOnError(GetModelEditorApi().SetGraphOutputs(this->p_, outputs_ptrs.data(), outputs_ptrs.size()))
3694 Вызывает std::for_each(outputs.begin(), outputs.end(), [](ValueInfo& vi) { vi.release(); })
```

<a id="sym-534949"></a>

## Ort::detail::GraphImpl::SetOutputs::__anonbb6a84780c02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3689 · function

```
OrtValueInfo * Ort::detail::GraphImpl::SetOutputs::__anonbb6a84780c02(ValueInfo& vi)
```

Лямбда AST · строки 3689–3689

```
3689 Захват лямбды — []
3689 Возвращает vi
```

<a id="sym-534950"></a>

## Ort::detail::GraphImpl::SetOutputs::__anonbb6a84780d02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3694 · function

```
Ort::detail::GraphImpl::SetOutputs::__anonbb6a84780d02(ValueInfo& vi)
```

Лямбда AST · строки 3694–3694

```
3694 Захват лямбды — []
3694 Вызывает vi.release()
```

<a id="sym-534951"></a>

## Ort::detail::GraphImpl::AddInitializer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3698 · function

```
void Ort::detail::GraphImpl::AddInitializer(const std::string & name,Value & initializer,bool data_is_external)
```

AST · строки 3698–3703

```
3701 Вызывает ThrowOnError(GetModelEditorApi().AddInitializerToGraph(this->p_, name.c_str(), initializer, data_is_external))
3702 Вызывает initializer.release()
```

<a id="sym-534952"></a>

## Ort::detail::GraphImpl::AddNode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3706 · function

```
void Ort::detail::GraphImpl::AddNode(Node & node)
```

AST · строки 3706–3709

```
3708 Вызывает ThrowOnError(GetModelEditorApi().AddNodeToGraph(this->p_, node.release()))
```

<a id="sym-534953"></a>

## Ort::detail::ModelImpl::AddGraph

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3712 · function

```
void Ort::detail::ModelImpl::AddGraph(Graph & graph)
```

AST · строки 3712–3715

```
3714 Вызывает ThrowOnError(GetModelEditorApi().AddGraphToModel(this->p_, graph.release()))
```

<a id="sym-534954"></a>

## Ort::Graph::Graph

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3721 · function

```
Ort::Graph::Graph()
```

AST · строки 3721–3723

```
3722 Вызывает ThrowOnError(GetModelEditorApi().CreateGraph(&p_))
```

<a id="sym-534955"></a>

## Ort::Model::Model

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3725 · function

```
Ort::Model::Model(const std::vector<DomainOpsetPair> & opsets)
```

AST · строки 3725–3737

```
3726 Объявляет — std::vector<const char*> domains;
3727 Объявляет — std::vector<int> versions;
3728 Вызывает domains.reserve(opsets.size())
3729 Вызывает versions.reserve(opsets.size())
3731 Перебор — for (const auto& pair : opsets)
3732   Вызывает domains.push_back(pair.first.c_str())
3733   Вызывает versions.push_back(pair.second)
3736 Вызывает ThrowOnError(GetModelEditorApi().CreateModel(domains.data(), versions.data(), opsets.size(), &p_))
```

<a id="sym-534956"></a>

## Ort::detail::ConstKernelDefImpl::GetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3742 · function

```
const char * Ort::detail::ConstKernelDefImpl::GetOperatorType() const
```

AST · строки 3742–3744

```
3743 Возвращает GetEpApi().KernelDef_GetOperatorType(this->p_)
```

<a id="sym-534957"></a>

## Ort::detail::ConstKernelDefImpl::GetDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3747 · function

```
const char * Ort::detail::ConstKernelDefImpl::GetDomain() const
```

AST · строки 3747–3749

```
3748 Возвращает GetEpApi().KernelDef_GetDomain(this->p_)
```

<a id="sym-534958"></a>

## Ort::detail::ConstKernelDefImpl::GetSinceVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3752 · function

```
std::pair<int,int> Ort::detail::ConstKernelDefImpl::GetSinceVersion() const
```

AST · строки 3752–3758

```
3753 Объявляет — int start = 0;
3754 Объявляет — int end = 0;
3756 Вызывает ThrowOnError(GetEpApi().KernelDef_GetSinceVersion(this->p_, &start, &end))
3757 Возвращает std::pair<int, int>(start, end)
```

<a id="sym-534959"></a>

## Ort::detail::ConstKernelDefImpl::GetExecutionProvider

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3761 · function

```
const char * Ort::detail::ConstKernelDefImpl::GetExecutionProvider() const
```

AST · строки 3761–3763

```
3762 Возвращает GetEpApi().KernelDef_GetExecutionProvider(this->p_)
```

<a id="sym-534960"></a>

## Ort::detail::ConstKernelDefImpl::GetInputMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3766 · function

```
OrtMemType Ort::detail::ConstKernelDefImpl::GetInputMemType(size_t input_index) const
```

AST · строки 3766–3771

```
3767 Объявляет — OrtMemType mem_type{};
3768 Вызывает ThrowOnError(GetEpApi().KernelDef_GetInputMemType(this->p_, input_index, &mem_type))
3770 Возвращает mem_type
```

<a id="sym-534961"></a>

## Ort::detail::ConstKernelDefImpl::GetOutputMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3774 · function

```
OrtMemType Ort::detail::ConstKernelDefImpl::GetOutputMemType(size_t output_index) const
```

AST · строки 3774–3779

```
3775 Объявляет — OrtMemType mem_type{};
3776 Вызывает ThrowOnError(GetEpApi().KernelDef_GetOutputMemType(this->p_, output_index, &mem_type))
3778 Возвращает mem_type
```

<a id="sym-534962"></a>

## Ort::KernelDefBuilder::KernelDefBuilder

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3782 · function

```
Ort::KernelDefBuilder::KernelDefBuilder()
```

AST · строки 3782–3784

```
3783 Вызывает ThrowOnError(GetEpApi().CreateKernelDefBuilder(&p_))
```

<a id="sym-534963"></a>

## Ort::KernelDefBuilder::KernelDefBuilder

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3786 · function

```
Ort::KernelDefBuilder::KernelDefBuilder(OrtKernelDefBuilder * p)
```

AST с фрагментами · строки 3786–3786

```
3786 Инициализирует — : detail::Base<OrtKernelDefBuilder>{p}
3786 Пустое тело функции.
```

<a id="sym-534964"></a>

## Ort::KernelDefBuilder::SetOperatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3789 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::SetOperatorType(const char * op_type)
```

Границы Ctags · строки 3789–3792

```
3790 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_SetOperatorType(p_, op_type))
3791 Возвращает *this
```

<a id="sym-534965"></a>

## Ort::KernelDefBuilder::SetDomain

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3794 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::SetDomain(const char * domain)
```

Границы Ctags · строки 3794–3797

```
3795 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_SetDomain(p_, domain))
3796 Возвращает *this
```

<a id="sym-534966"></a>

## Ort::KernelDefBuilder::SetSinceVersion

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3799 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::SetSinceVersion(int since_version_start,int since_version_end)
```

Границы Ctags · строки 3799–3802

```
3800 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_SetSinceVersion(p_, since_version_start, since_version_end))
3801 Возвращает *this
```

<a id="sym-534967"></a>

## Ort::KernelDefBuilder::SetExecutionProvider

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3804 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::SetExecutionProvider(const char * ep_name)
```

Границы Ctags · строки 3804–3807

```
3805 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_SetExecutionProvider(p_, ep_name))
3806 Возвращает *this
```

<a id="sym-534968"></a>

## Ort::KernelDefBuilder::SetInputMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3809 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::SetInputMemType(size_t input_index,OrtMemType mem_type)
```

Границы Ctags · строки 3809–3812

```
3810 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_SetInputMemType(p_, input_index, mem_type))
3811 Возвращает *this
```

<a id="sym-534969"></a>

## Ort::KernelDefBuilder::SetOutputMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3814 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::SetOutputMemType(size_t output_index,OrtMemType mem_type)
```

Границы Ctags · строки 3814–3817

```
3815 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_SetOutputMemType(p_, output_index, mem_type))
3816 Возвращает *this
```

<a id="sym-534970"></a>

## Ort::KernelDefBuilder::AddTypeConstraint

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3819 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::AddTypeConstraint(const char * arg_name,const OrtDataType * data_type)
```

Границы Ctags · строки 3819–3823

```
3821 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_AddTypeConstraint(p_, arg_name, &data_type, 1))
3822 Возвращает *this
```

<a id="sym-534971"></a>

## Ort::KernelDefBuilder::AddTypeConstraint

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3825 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::AddTypeConstraint(const char * arg_name,const std::vector<const OrtDataType * > & data_types)
```

Границы Ctags · строки 3825–3829

```
3827 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_AddTypeConstraint(p_, arg_name, data_types.data(), data_types.size()))
3828 Возвращает *this
```

<a id="sym-534972"></a>

## Ort::KernelDefBuilder::AddInputOutputAlias

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3831 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::AddInputOutputAlias(int input_index,int output_index)
```

Границы Ctags · строки 3831–3834

```
3832 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_AddInputOutputAliases(p_, &input_index, &output_index, 1))
3833 Возвращает *this
```

<a id="sym-534973"></a>

## Ort::KernelDefBuilder::AddInputOutputAliases

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3836 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::AddInputOutputAliases(const std::vector<int> & input_indices,const std::vector<int> & output_indices)
```

Границы Ctags · строки 3836–3845

```
3838 Если (input_indices.size() != output_indices.size())
3839   Вызывает ORT_CXX_API_THROW("Expecting input and output indices to have the same element count", ORT_INVALID_ARGUMENT)
3842 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_AddInputOutputAliases(p_, input_indices.data(), output_indices.data(), input_indices.size()))
3844 Возвращает *this
```

<a id="sym-534974"></a>

## Ort::KernelDefBuilder::AddInputOutputMutableAlias

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3847 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::AddInputOutputMutableAlias(int input_index,int output_index)
```

Границы Ctags · строки 3847–3850

```
3848 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_AddInputOutputMutableAliases(p_, &input_index, &output_index, 1))
3849 Возвращает *this
```

<a id="sym-534975"></a>

## Ort::KernelDefBuilder::AddInputOutputMutableAliases

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3852 · function

```
KernelDefBuilder & Ort::KernelDefBuilder::AddInputOutputMutableAliases(const std::vector<int> & input_indices,const std::vector<int> & output_indices)
```

Границы Ctags · строки 3852–3861

```
3854 Если (input_indices.size() != output_indices.size())
3855   Вызывает ORT_CXX_API_THROW("Expecting input and output indices to have the same element count", ORT_INVALID_ARGUMENT)
3858 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_AddInputOutputMutableAliases(p_, input_indices.data(), output_indices.data(), input_indices.size()))
3860 Возвращает *this
```

<a id="sym-534976"></a>

## Ort::KernelDefBuilder::Build

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3863 · function

```
KernelDef Ort::KernelDefBuilder::Build()
```

AST · строки 3863–3867

```
3864 Объявляет — OrtKernelDef* kernel_def = nullptr;
3865 Вызывает ThrowOnError(GetEpApi().KernelDefBuilder_Build(p_, &kernel_def))
3866 Возвращает KernelDef(kernel_def)
```

<a id="sym-534977"></a>

## Ort::KernelRegistry::KernelRegistry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3869 · function

```
Ort::KernelRegistry::KernelRegistry()
```

AST · строки 3869–3871

```
3870 Вызывает ThrowOnError(GetEpApi().CreateKernelRegistry(&p_))
```

<a id="sym-534978"></a>

## Ort::KernelRegistry::KernelRegistry

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3873 · function

```
Ort::KernelRegistry::KernelRegistry(OrtKernelRegistry * p)
```

AST с фрагментами · строки 3873–3873

```
3873 Инициализирует — : detail::Base<OrtKernelRegistry>{p}
3873 Пустое тело функции.
```

<a id="sym-534979"></a>

## Ort::KernelRegistry::AddKernel

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3876 · function

```
Status Ort::KernelRegistry::AddKernel(const OrtKernelDef * kernel_def,OrtKernelCreateFunc kernel_create_func,void * kernel_create_func_state)
```

AST · строки 3876–3879

```
3878 Возвращает Status{GetEpApi().KernelRegistry_AddKernel(p_, kernel_def, kernel_create_func, kernel_create_func_state)}
```

<a id="sym-534980"></a>

## Ort::detail::SharedPrePackedWeightCacheImpl::StoreWeightData

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3883 · function

```
Status Ort::detail::SharedPrePackedWeightCacheImpl::StoreWeightData(void ** buffer_data_ptrs,size_t * buffer_sizes,size_t num_buffers)
```

AST · строки 3883–3887

```
3885 Возвращает Status{GetEpApi().SharedPrePackedWeightCache_StoreWeightData(this->p_, buffer_data_ptrs, buffer_sizes, num_buffers)}
```

<a id="sym-534981"></a>

## Ort::GetEnvConfigEntries

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_inline.h, строка 3890 · function

```
Ort::KeyValuePairs Ort::GetEnvConfigEntries()
```

AST · строки 3890–3895

```
3891 Объявляет — OrtKeyValuePairs* entries = nullptr;
3892 Вызывает Ort::ThrowOnError(GetEpApi().GetEnvConfigEntries(&entries))
3894 Возвращает Ort::KeyValuePairs{entries}
```

<a id="sym-534982"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 17 · prototype

```
ORT_RUNTIME_CLASS(Ep)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534983"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 18 · prototype

```
ORT_RUNTIME_CLASS(EpFactory)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534984"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 19 · prototype

```
ORT_RUNTIME_CLASS(EpGraphSupportInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534985"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 20 · prototype

```
ORT_RUNTIME_CLASS(MemoryDevice)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534986"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 21 · prototype

```
ORT_RUNTIME_CLASS(NodeComputeContext)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534987"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 23 · prototype

```
ORT_RUNTIME_CLASS(DataTransferImpl)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534988"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 24 · prototype

```
ORT_RUNTIME_CLASS(SyncNotificationImpl)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534989"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 25 · prototype

```
ORT_RUNTIME_CLASS(SyncStreamImpl)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534990"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 27 · prototype

```
ORT_RUNTIME_CLASS(ExternalResourceImporterImpl)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534991"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 86 · prototype

```
ORT_RUNTIME_CLASS(KernelRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1618)

Комментарий исходника

```
Opaque types for kernel-based EPs
```

<a id="sym-534992"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 87 · prototype

```
ORT_RUNTIME_CLASS(KernelDefBuilder)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534993"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 88 · prototype

```
ORT_RUNTIME_CLASS(KernelDef)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534994"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 89 · prototype

```
ORT_RUNTIME_CLASS(DataType)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534995"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 90 · prototype

```
ORT_RUNTIME_CLASS(SharedPrePackedWeightCache)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-534996"></a>

## OrtDataTransferImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 108 · prototype

```
OrtDataTransferImpl::ORT_API_T(void,Release,_In_ OrtDataTransferImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release the OrtDataTransferImpl instance.

This is called by ORT when the OrtDataTransferImpl instance is no longer needed.
The implementation should release any resources held by the instance.

\param[in] this_ptr Pointer to the OrtDataTransferImpl instance.

\since Version 1.23.
```

<a id="sym-534997"></a>

## OrtDataTransferImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 119 · prototype

```
OrtDataTransferImpl::ORT_API_T(bool,CanCopy,_In_ const OrtDataTransferImpl * this_ptr,_In_ const OrtMemoryDevice * src_memory_device,_In_ const OrtMemoryDevice * dst_memory_device)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Check if the implementation can copy between the source and destination memory devices.

\param[in] this_ptr Pointer to the OrtDataTransferImpl instance.
\param[in] src_memory_device Source OrtMemoryDevice to copy from.
\param[in] dst_memory_device Destination OrtMemoryDevice to copy to.
\return True if the implementation can copy between the devices.

\since Version 1.23.
```

<a id="sym-534998"></a>

## OrtDataTransferImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 138 · prototype

```
OrtDataTransferImpl::ORT_API2_STATUS(CopyTensors,_In_ OrtDataTransferImpl * this_ptr,_In_reads_ (num_tensors)const OrtValue ** src_tensors,_In_reads_ (num_tensors)OrtValue ** dst_tensors,_In_reads_ (num_tensors)OrtSyncStream ** streams,_In_ size_t num_tensors)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Copy tensors from src_tensors to dst_tensors using the provided streams.

The implementation can use the provided streams to perform asynchronous copies if supported.
If a stream is not available, the copy is performed synchronously.

\param[in] this_ptr Pointer to the OrtDataTransferImpl instance.
\param[in] src_tensors Array of source OrtValue pointers to copy from.
\param[in] dst_tensors Array of destination OrtValue pointers to copy to.
\param[in] streams Array of OrtSyncStream pointers for the copy operations, if the execution provider is stream
                   aware. nullptr if it is not.
\param[in] num_tensors Number of tensors to copy.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-534999"></a>

## OrtSyncNotificationImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 161 · prototype

```
OrtSyncNotificationImpl::ORT_API_T(void,Release,_In_ OrtSyncNotificationImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release the OrtSyncNotificationImpl instance.

This is called by ORT when the OrtSyncNotificationImpl instance is no longer needed.
The implementation should release any resources held by the instance.

\param[in] this_ptr Pointer to the OrtSyncNotificationImpl instance.

\since Version 1.23.
```

<a id="sym-535000"></a>

## OrtSyncNotificationImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 169 · prototype

```
OrtSyncNotificationImpl::ORT_API2_STATUS(Activate,_In_ OrtSyncNotificationImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Called by ORT to activate the notification.

\param[in] this_ptr Pointer to the OrtSyncNotificationImpl instance.

\since Version 1.23.
```

