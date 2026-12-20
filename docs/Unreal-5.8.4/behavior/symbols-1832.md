# Записи 1831001–1832000

[По модулям](README.md) · [Предыдущий том](symbols-1831.md) · [Следующий том](symbols-1833.md)

<a id="sym-1831001"></a>

## CompressBlocksBC1

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 118 · prototype

```
void CompressBlocksBC1(const rgba_surface * src,uint8_t * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831002"></a>

## CompressBlocksBC3

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 119 · prototype

```
void CompressBlocksBC3(const rgba_surface * src,uint8_t * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831003"></a>

## CompressBlocksBC4

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 120 · prototype

```
void CompressBlocksBC4(const rgba_surface * src,uint8_t * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831004"></a>

## CompressBlocksBC5

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 121 · prototype

```
void CompressBlocksBC5(const rgba_surface * src,uint8_t * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831005"></a>

## CompressBlocksBC6H

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 122 · prototype

```
void CompressBlocksBC6H(const rgba_surface * src,uint8_t * dst,bc6h_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831006"></a>

## CompressBlocksBC7

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 123 · prototype

```
void CompressBlocksBC7(const rgba_surface * src,uint8_t * dst,bc7_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831007"></a>

## CompressBlocksETC1

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 124 · prototype

```
void CompressBlocksETC1(const rgba_surface * src,uint8_t * dst,etc_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831008"></a>

## CompressBlocksASTC

Source/ThirdParty/Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/ispc_texcomp/ispc_texcomp.h, строка 125 · prototype

```
void CompressBlocksASTC(const rgba_surface * src,uint8_t * dst,astc_enc_settings * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831009"></a>

## oidnGetNumPhysicalDevices

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 55 · prototype

```
OIDN_API_NAMESPACE_BEGIN OIDN_API int oidnGetNumPhysicalDevices()
```

Комментарий исходника

```
Returns the number of supported physical devices.
```

<a id="sym-1831010"></a>

## oidnGetPhysicalDeviceBool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 58 · prototype

```
OIDN_API bool oidnGetPhysicalDeviceBool(int physicalDeviceID,const char * name)
```

Комментарий исходника

```
Gets a boolean parameter of the physical device.
```

<a id="sym-1831011"></a>

## oidnGetPhysicalDeviceInt

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 61 · prototype

```
OIDN_API int oidnGetPhysicalDeviceInt(int physicalDeviceID,const char * name)
```

Комментарий исходника

```
Gets an integer parameter of the physical device.
```

<a id="sym-1831012"></a>

## oidnGetPhysicalDeviceUInt

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 64 · function

```
unsigned int oidnGetPhysicalDeviceUInt(int physicalDeviceID,const char * name)
```

AST · строки 64–67

```
66 Возвращает (unsigned int)oidnGetPhysicalDeviceInt(physicalDeviceID, name)
```

<a id="sym-1831013"></a>

## oidnGetPhysicalDeviceString

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 70 · prototype

```
OIDN_API const char * oidnGetPhysicalDeviceString(int physicalDeviceID,const char * name)
```

Комментарий исходника

```
Gets a string parameter of the physical device.
```

<a id="sym-1831014"></a>

## oidnGetPhysicalDeviceData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 73 · prototype

```
OIDN_API const void * oidnGetPhysicalDeviceData(int physicalDeviceID,const char * name,size_t * byteSize)
```

Комментарий исходника

```
Gets an opaque data parameter of the physical device.
```

<a id="sym-1831015"></a>

## oidnIsCPUDeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 111 · prototype

```
OIDN_API bool oidnIsCPUDeviceSupported()
```

Комментарий исходника

```
Returns whether the CPU device is supported.
```

<a id="sym-1831016"></a>

## oidnIsSYCLDeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 115 · prototype

```
OIDN_API bool oidnIsSYCLDeviceSupported(const sycl::device * device)
```

Комментарий исходника

```
Returns whether the specified SYCL device is supported.
```

<a id="sym-1831017"></a>

## oidnIsCUDADeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 119 · prototype

```
OIDN_API bool oidnIsCUDADeviceSupported(int deviceID)
```

Комментарий исходника

```
Returns whether the specified CUDA device is supported.
```

<a id="sym-1831018"></a>

## oidnIsHIPDeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 122 · prototype

```
OIDN_API bool oidnIsHIPDeviceSupported(int deviceID)
```

Комментарий исходника

```
Returns whether the specified HIP device is supported.
```

<a id="sym-1831019"></a>

## oidnIsMetalDeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 125 · prototype

```
OIDN_API bool oidnIsMetalDeviceSupported(MTLDevice_id device)
```

Комментарий исходника

```
Returns whether the specified Metal device is supported.
```

<a id="sym-1831020"></a>

## oidnNewDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 128 · prototype

```
OIDN_API OIDNDevice oidnNewDevice(OIDNDeviceType type)
```

Комментарий исходника

```
Creates a device of the specified type.
```

<a id="sym-1831021"></a>

## oidnNewDeviceByID

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 131 · prototype

```
OIDN_API OIDNDevice oidnNewDeviceByID(int physicalDeviceID)
```

Комментарий исходника

```
Creates a device from a physical device specified by its ID (0 to oidnGetNumPhysicalDevices()-1).
```

<a id="sym-1831022"></a>

## oidnNewDeviceByUUID

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 134 · prototype

```
OIDN_API OIDNDevice oidnNewDeviceByUUID(const void * uuid)
```

Комментарий исходника

```
Creates a device from a physical device specified by its UUID.
```

<a id="sym-1831023"></a>

## oidnNewDeviceByLUID

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 137 · prototype

```
OIDN_API OIDNDevice oidnNewDeviceByLUID(const void * luid)
```

Комментарий исходника

```
Creates a device from a physical device specified by its LUID.
```

<a id="sym-1831024"></a>

## oidnNewDeviceByPCIAddress

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 140 · prototype

```
OIDN_API OIDNDevice oidnNewDeviceByPCIAddress(int pciDomain,int pciBus,int pciDevice,int pciFunction)
```

Комментарий исходника

```
Creates a device from a physical device specified by its PCI address.
```

<a id="sym-1831025"></a>

## oidnNewSYCLDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 147 · prototype

```
OIDN_API OIDNDevice oidnNewSYCLDevice(const sycl::queue * queues,int numQueues)
```

Комментарий исходника

```
Creates a device from the specified list of SYCL queues.
The queues should belong to different SYCL sub-devices (Xe Stack/Tile) of the same SYCL
root-device (GPU).
```

<a id="sym-1831026"></a>

## oidnNewCUDADevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 152 · prototype

```
OIDN_API OIDNDevice oidnNewCUDADevice(const int * deviceIDs,const cudaStream_t * streams,int numPairs)
```

Комментарий исходника

```
Creates a device from the specified pairs of CUDA device IDs and streams (null stream
corresponds to the default stream). Currently only one device ID/stream is supported.
```

<a id="sym-1831027"></a>

## oidnNewHIPDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 157 · prototype

```
OIDN_API OIDNDevice oidnNewHIPDevice(const int * deviceIDs,const hipStream_t * streams,int numPairs)
```

Комментарий исходника

```
Creates a device from the specified pairs of HIP device IDs and streams (null stream
corresponds to the default stream). Currently only one device ID/stream is supported.
```

<a id="sym-1831028"></a>

## oidnNewMetalDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 162 · prototype

```
OIDN_API OIDNDevice oidnNewMetalDevice(const MTLCommandQueue_id * commandQueues,int numQueues)
```

Комментарий исходника

```
Creates a device from the specified list of Metal command queues.
Currently only one queue is supported.
```

<a id="sym-1831029"></a>

## oidnRetainDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 165 · prototype

```
OIDN_API void oidnRetainDevice(OIDNDevice device)
```

Комментарий исходника

```
Retains the device (increments the reference count).
```

<a id="sym-1831030"></a>

## oidnReleaseDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 168 · prototype

```
OIDN_API void oidnReleaseDevice(OIDNDevice device)
```

Комментарий исходника

```
Releases the device (decrements the reference count).
```

<a id="sym-1831031"></a>

## oidnSetDeviceBool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 171 · prototype

```
OIDN_API void oidnSetDeviceBool(OIDNDevice device,const char * name,bool value)
```

Комментарий исходника

```
Sets a boolean parameter of the device.
```

<a id="sym-1831032"></a>

## oidnSetDevice1b

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 174 · function

```
OIDN_DEPRECATED ("oidnSetDevice1b is deprecated. Use oidnSetDeviceBool instead.")void oidnSetDevice1b(OIDNDevice device,const char * name,bool value)
```

Передаёт управление oidnSetDeviceBool с аргументами device, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает oidnSetDeviceBool(device, name, value)
```

<a id="sym-1831033"></a>

## oidnSetDeviceInt

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 180 · prototype

```
OIDN_API void oidnSetDeviceInt(OIDNDevice device,const char * name,int value)
```

Комментарий исходника

```
Sets an integer parameter of the device.
```

<a id="sym-1831034"></a>

## oidnSetDevice1i

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 183 · function

```
OIDN_DEPRECATED ("oidnSetDevice1i is deprecated. Use oidnSetDeviceInt instead.")void oidnSetDevice1i(OIDNDevice device,const char * name,int value)
```

Передаёт управление oidnSetDeviceInt с аргументами device, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает oidnSetDeviceInt(device, name, value)
```

<a id="sym-1831035"></a>

## oidnSetDeviceUInt

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 189 · function

```
void oidnSetDeviceUInt(OIDNDevice device,const char * name,unsigned int value)
```

AST · строки 189–192

```
191 Вызывает oidnSetDeviceInt(device, name, (int)value)
```

<a id="sym-1831036"></a>

## oidnGetDeviceBool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 195 · prototype

```
OIDN_API bool oidnGetDeviceBool(OIDNDevice device,const char * name)
```

Комментарий исходника

```
Gets a boolean parameter of the device.
```

<a id="sym-1831037"></a>

## oidnGetDevice1b

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 198 · function

```
OIDN_DEPRECATED ("oidnGetDevice1b is deprecated. Use oidnGetDeviceBool instead.")bool oidnGetDevice1b(OIDNDevice device,const char * name)
```

Возвращает результат oidnGetDeviceBool с аргументами device, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает oidnGetDeviceBool(device, name)
```

<a id="sym-1831038"></a>

## oidnGetDeviceInt

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 204 · prototype

```
OIDN_API int oidnGetDeviceInt(OIDNDevice device,const char * name)
```

Комментарий исходника

```
Gets an integer parameter of the device.
```

<a id="sym-1831039"></a>

## oidnGetDeviceUInt

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 207 · function

```
unsigned int oidnGetDeviceUInt(OIDNDevice device,const char * name)
```

AST · строки 207–210

```
209 Возвращает (unsigned int)oidnGetDeviceInt(device, name)
```

<a id="sym-1831040"></a>

## oidnGetDevice1i

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 213 · function

```
OIDN_DEPRECATED ("oidnGetDevice1i is deprecated. Use oidnGetDeviceInt instead.")int oidnGetDevice1i(OIDNDevice device,const char * name)
```

Возвращает результат oidnGetDeviceInt с аргументами device, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает oidnGetDeviceInt(device, name)
```

<a id="sym-1831041"></a>

## oidnSetDeviceErrorFunction

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 219 · prototype

```
OIDN_API void oidnSetDeviceErrorFunction(OIDNDevice device,OIDNErrorFunction func,void * userPtr)
```

Комментарий исходника

```
Sets the error callback function of the device.
```

<a id="sym-1831042"></a>

## oidnGetDeviceError

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 225 · prototype

```
OIDN_API OIDNError oidnGetDeviceError(OIDNDevice device,const char ** outMessage)
```

Комментарий исходника

```
Returns the first unqueried error code stored in the device for the current thread, optionally
also returning a string message (if not NULL), and clears the stored error. Can be called with
a NULL device as well to check for per-thread global errors (e.g. why a device creation or
physical device query has failed).
```

<a id="sym-1831043"></a>

## oidnCommitDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 229 · prototype

```
OIDN_API void oidnCommitDevice(OIDNDevice device)
```

Комментарий исходника

```
Commits all previous changes to the device.
Must be called before first using the device (e.g. creating filters).
```

<a id="sym-1831044"></a>

## oidnSyncDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 232 · prototype

```
OIDN_API void oidnSyncDevice(OIDNDevice device)
```

Комментарий исходника

```
Waits for all asynchronous operations running on the device to complete.
```

<a id="sym-1831045"></a>

## oidnNewBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 317 · prototype

```
OIDN_API OIDNBuffer oidnNewBuffer(OIDNDevice device,size_t byteSize)
```

Комментарий исходника

```
Creates a buffer accessible to both the host and device.
```

<a id="sym-1831046"></a>

## oidnNewBufferWithStorage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 320 · prototype

```
OIDN_API OIDNBuffer oidnNewBufferWithStorage(OIDNDevice device,size_t byteSize,OIDNStorage storage)
```

Комментарий исходника

```
Creates a buffer with the specified storage mode.
```

<a id="sym-1831047"></a>

## oidnNewSharedBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 323 · prototype

```
OIDN_API OIDNBuffer oidnNewSharedBuffer(OIDNDevice device,void * devPtr,size_t byteSize)
```

Комментарий исходника

```
Creates a shared buffer from memory allocated and owned by the user and accessible to the device.
```

<a id="sym-1831048"></a>

## oidnNewSharedBufferFromFD

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 326 · prototype

```
OIDN_API OIDNBuffer oidnNewSharedBufferFromFD(OIDNDevice device,OIDNExternalMemoryTypeFlag fdType,int fd,size_t byteSize)
```

Комментарий исходника

```
Creates a shared buffer by importing external memory from a POSIX file descriptor.
```

<a id="sym-1831049"></a>

## oidnNewSharedBufferFromWin32Handle

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 331 · prototype

```
OIDN_API OIDNBuffer oidnNewSharedBufferFromWin32Handle(OIDNDevice device,OIDNExternalMemoryTypeFlag handleType,void * handle,const void * name,size_t byteSize)
```

Комментарий исходника

```
Creates a shared buffer by importing external memory from a Win32 handle.
```

<a id="sym-1831050"></a>

## oidnNewSharedBufferFromMetal

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 337 · prototype

```
OIDN_API OIDNBuffer oidnNewSharedBufferFromMetal(OIDNDevice device,MTLBuffer_id buffer)
```

Комментарий исходника

```
Creates a shared buffer from a Metal buffer.
Only buffers with shared or private storage and hazard tracking are supported.
```

<a id="sym-1831051"></a>

## oidnGetBufferSize

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 340 · prototype

```
OIDN_API size_t oidnGetBufferSize(OIDNBuffer buffer)
```

Комментарий исходника

```
Gets the size of the buffer in bytes.
```

<a id="sym-1831052"></a>

## oidnGetBufferStorage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 343 · prototype

```
OIDN_API OIDNStorage oidnGetBufferStorage(OIDNBuffer buffer)
```

Комментарий исходника

```
Gets the storage mode of the buffer.
```

<a id="sym-1831053"></a>

## oidnGetBufferData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 348 · prototype

```
OIDN_API void * oidnGetBufferData(OIDNBuffer buffer)
```

Комментарий исходника

```
Gets a pointer to the buffer data, which is accessible to the device but not necessarily to
the host as well, depending on the storage mode. Null pointer may be returned if the buffer
is empty or getting a pointer to data with device storage is not supported by the device.
```

<a id="sym-1831054"></a>

## oidnReadBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 351 · prototype

```
OIDN_API void oidnReadBuffer(OIDNBuffer buffer,size_t byteOffset,size_t byteSize,void * dstHostPtr)
```

Комментарий исходника

```
Copies data from a region of the buffer to host memory.
```

<a id="sym-1831055"></a>

## oidnReadBufferAsync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 354 · prototype

```
OIDN_API void oidnReadBufferAsync(OIDNBuffer buffer,size_t byteOffset,size_t byteSize,void * dstHostPtr)
```

Комментарий исходника

```
Copies data from a region of the buffer to host memory asynchronously.
```

<a id="sym-1831056"></a>

## oidnWriteBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 358 · prototype

```
OIDN_API void oidnWriteBuffer(OIDNBuffer buffer,size_t byteOffset,size_t byteSize,const void * srcHostPtr)
```

Комментарий исходника

```
Copies data to a region of the buffer from host memory.
```

<a id="sym-1831057"></a>

## oidnWriteBufferAsync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 362 · prototype

```
OIDN_API void oidnWriteBufferAsync(OIDNBuffer buffer,size_t byteOffset,size_t byteSize,const void * srcHostPtr)
```

Комментарий исходника

```
Copies data to a region of the buffer from host memory asynchronously.
```

<a id="sym-1831058"></a>

## oidnRetainBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 366 · prototype

```
OIDN_API void oidnRetainBuffer(OIDNBuffer buffer)
```

Комментарий исходника

```
Retains the buffer (increments the reference count).
```

<a id="sym-1831059"></a>

## oidnReleaseBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 369 · prototype

```
OIDN_API void oidnReleaseBuffer(OIDNBuffer buffer)
```

Комментарий исходника

```
Releases the buffer (decrements the reference count).
```

<a id="sym-1831060"></a>

## oidnNewFilter

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 392 · prototype

```
OIDN_API OIDNFilter oidnNewFilter(OIDNDevice device,const char * type)
```

Комментарий исходника

```
Creates a filter of the specified type (e.g. "RT").
```

<a id="sym-1831061"></a>

## oidnRetainFilter

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 395 · prototype

```
OIDN_API void oidnRetainFilter(OIDNFilter filter)
```

Комментарий исходника

```
Retains the filter (increments the reference count).
```

<a id="sym-1831062"></a>

## oidnReleaseFilter

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 398 · prototype

```
OIDN_API void oidnReleaseFilter(OIDNFilter filter)
```

Комментарий исходника

```
Releases the filter (decrements the reference count).
```

<a id="sym-1831063"></a>

## oidnSetFilterImage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 402 · prototype

```
OIDN_API void oidnSetFilterImage(OIDNFilter filter,const char * name,OIDNBuffer buffer,OIDNFormat format,size_t width,size_t height,size_t byteOffset,size_t pixelByteStride,size_t rowByteStride)
```

Комментарий исходника

```
Sets an image parameter of the filter with data stored in a buffer.
If pixelByteStride and/or rowByteStride are zero, these will be computed automatically.
```

<a id="sym-1831064"></a>

## oidnSetSharedFilterImage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 410 · prototype

```
OIDN_API void oidnSetSharedFilterImage(OIDNFilter filter,const char * name,void * devPtr,OIDNFormat format,size_t width,size_t height,size_t byteOffset,size_t pixelByteStride,size_t rowByteStride)
```

Комментарий исходника

```
Sets an image parameter of the filter with data owned by the user and accessible to the device.
If pixelByteStride and/or rowByteStride are zero, these will be computed automatically.
```

<a id="sym-1831065"></a>

## oidnUnsetFilterImage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 417 · prototype

```
OIDN_API void oidnUnsetFilterImage(OIDNFilter filter,const char * name)
```

Комментарий исходника

```
Unsets an image parameter of the filter that was previously set.
```

<a id="sym-1831066"></a>

## oidnRemoveFilterImage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 420 · function

```
OIDN_DEPRECATED ("oidnRemoveFilterImage is deprecated. Use oidnUnsetFilterImage instead.")void oidnRemoveFilterImage(OIDNFilter filter,const char * name)
```

Передаёт управление oidnUnsetFilterImage с аргументами filter, name. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает oidnUnsetFilterImage(filter, name)
```

<a id="sym-1831067"></a>

## oidnSetSharedFilterData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 426 · prototype

```
OIDN_API void oidnSetSharedFilterData(OIDNFilter filter,const char * name,void * hostPtr,size_t byteSize)
```

Комментарий исходника

```
Sets an opaque data parameter of the filter owned by the user and accessible to the host.
```

<a id="sym-1831068"></a>

## oidnUpdateFilterData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 430 · prototype

```
OIDN_API void oidnUpdateFilterData(OIDNFilter filter,const char * name)
```

Комментарий исходника

```
Notifies the filter that the contents of an opaque data parameter has been changed.
```

<a id="sym-1831069"></a>

## oidnUnsetFilterData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 433 · prototype

```
OIDN_API void oidnUnsetFilterData(OIDNFilter filter,const char * name)
```

Комментарий исходника

```
Unsets an opaque data parameter of the filter that was previously set.
```

<a id="sym-1831070"></a>

## oidnRemoveFilterData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 436 · function

```
OIDN_DEPRECATED ("oidnRemoveFilterData is deprecated. Use oidnUnsetFilterData instead.")void oidnRemoveFilterData(OIDNFilter filter,const char * name)
```

Передаёт управление oidnUnsetFilterData с аргументами filter, name. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает oidnUnsetFilterData(filter, name)
```

<a id="sym-1831071"></a>

## oidnSetFilterBool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 442 · prototype

```
OIDN_API void oidnSetFilterBool(OIDNFilter filter,const char * name,bool value)
```

Комментарий исходника

```
Sets a boolean parameter of the filter.
```

<a id="sym-1831072"></a>

## oidnSetFilter1b

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 445 · function

```
OIDN_DEPRECATED ("oidnSetFilter1b is deprecated. Use oidnSetFilterBool instead.")void oidnSetFilter1b(OIDNFilter filter,const char * name,bool value)
```

Передаёт управление oidnSetFilterBool с аргументами filter, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает oidnSetFilterBool(filter, name, value)
```

<a id="sym-1831073"></a>

## oidnGetFilterBool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 451 · prototype

```
OIDN_API bool oidnGetFilterBool(OIDNFilter filter,const char * name)
```

Комментарий исходника

```
Gets a boolean parameter of the filter.
```

<a id="sym-1831074"></a>

## oidnGetFilter1b

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 454 · function

```
OIDN_DEPRECATED ("oidnGetFilter1b is deprecated. Use oidnGetFilterBool instead.")bool oidnGetFilter1b(OIDNFilter filter,const char * name)
```

Возвращает результат oidnGetFilterBool с аргументами filter, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает oidnGetFilterBool(filter, name)
```

<a id="sym-1831075"></a>

## oidnSetFilterInt

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 460 · prototype

```
OIDN_API void oidnSetFilterInt(OIDNFilter filter,const char * name,int value)
```

Комментарий исходника

```
Sets an integer parameter of the filter.
```

<a id="sym-1831076"></a>

## oidnSetFilter1i

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 463 · function

```
OIDN_DEPRECATED ("oidnSetFilter1i is deprecated. Use oidnSetFilterInt instead.")void oidnSetFilter1i(OIDNFilter filter,const char * name,int value)
```

Передаёт управление oidnSetFilterInt с аргументами filter, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает oidnSetFilterInt(filter, name, value)
```

<a id="sym-1831077"></a>

## oidnGetFilterInt

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 469 · prototype

```
OIDN_API int oidnGetFilterInt(OIDNFilter filter,const char * name)
```

Комментарий исходника

```
Gets an integer parameter of the filter.
```

<a id="sym-1831078"></a>

## oidnGetFilter1i

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 472 · function

```
OIDN_DEPRECATED ("oidnGetFilter1i is deprecated. Use oidnGetFilterInt instead.")int oidnGetFilter1i(OIDNFilter filter,const char * name)
```

Возвращает результат oidnGetFilterInt с аргументами filter, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает oidnGetFilterInt(filter, name)
```

<a id="sym-1831079"></a>

## oidnSetFilterFloat

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 478 · prototype

```
OIDN_API void oidnSetFilterFloat(OIDNFilter filter,const char * name,float value)
```

Комментарий исходника

```
Sets a float parameter of the filter.
```

<a id="sym-1831080"></a>

## oidnSetFilter1f

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 481 · function

```
OIDN_DEPRECATED ("oidnSetFilter1f is deprecated. Use oidnSetFilterFloat instead.")void oidnSetFilter1f(OIDNFilter filter,const char * name,float value)
```

Передаёт управление oidnSetFilterFloat с аргументами filter, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает oidnSetFilterFloat(filter, name, value)
```

<a id="sym-1831081"></a>

## oidnGetFilterFloat

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 487 · prototype

```
OIDN_API float oidnGetFilterFloat(OIDNFilter filter,const char * name)
```

Комментарий исходника

```
Gets a float parameter of the filter.
```

<a id="sym-1831082"></a>

## oidnGetFilter1f

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 490 · function

```
OIDN_DEPRECATED ("oidnGetFilter1f is deprecated. Use oidnGetFilterFloat instead.")float oidnGetFilter1f(OIDNFilter filter,const char * name)
```

Возвращает результат oidnGetFilterFloat с аргументами filter, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает oidnGetFilterFloat(filter, name)
```

<a id="sym-1831083"></a>

## oidnSetFilterProgressMonitorFunction

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 496 · prototype

```
OIDN_API void oidnSetFilterProgressMonitorFunction(OIDNFilter filter,OIDNProgressMonitorFunction func,void * userPtr)
```

Комментарий исходника

```
Sets the progress monitor callback function of the filter.
```

<a id="sym-1831084"></a>

## oidnCommitFilter

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 501 · prototype

```
OIDN_API void oidnCommitFilter(OIDNFilter filter)
```

Комментарий исходника

```
Commits all previous changes to the filter.
Must be called before first executing the filter.
```

<a id="sym-1831085"></a>

## oidnExecuteFilter

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 504 · prototype

```
OIDN_API void oidnExecuteFilter(OIDNFilter filter)
```

Комментарий исходника

```
Executes the filter.
```

<a id="sym-1831086"></a>

## oidnExecuteFilterAsync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 507 · prototype

```
OIDN_API void oidnExecuteFilterAsync(OIDNFilter filter)
```

Комментарий исходника

```
Executes the filter asynchronously.
```

<a id="sym-1831087"></a>

## oidnExecuteSYCLFilterAsync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.h, строка 512 · prototype

```
OIDN_API void oidnExecuteSYCLFilterAsync(OIDNFilter filter,const sycl::event * depEvents,int numDepEvents,sycl::event * doneEvent)
```

Комментарий исходника

```
Executes the filter of a SYCL device using the specified dependent events asynchronously, and
optionally returns an event for completion.
```

<a id="sym-1831088"></a>

## Flags::Flags

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 36 · function

```
Flags::Flags()
```

AST · строки 36–36

```
36 Инициализирует — : mask(0)
36 Пустое тело функции.
```

<a id="sym-1831089"></a>

## Flags::Flags

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 37 · function

```
Flags::Flags(FlagT flag)
```

AST · строки 37–37

```
37 Инициализирует — : mask(static_cast<MaskType>(flag))
37 Пустое тело функции.
```

<a id="sym-1831090"></a>

## Flags::Flags

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 38 · prototype

```
Flags::Flags(const Flags & b)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831091"></a>

## Flags::Flags

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 39 · function

```
Flags::Flags(MaskType mask)
```

AST · строки 39–39

```
39 Инициализирует — : mask(mask)
39 Пустое тело функции.
```

<a id="sym-1831092"></a>

## Flags::operator !

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 41 · function

```
bool Flags::operator !() const
```

Возвращает результат применения оператора ! к mask.

AST · строки 41–41

```
41 Возвращает !mask
```

<a id="sym-1831093"></a>

## Flags::operator &

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 43 · function

```
Flags Flags::operator &(const Flags & b) const
```

Возвращает результат Flags с аргументами mask & b.mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает Flags(mask & b.mask)
```

<a id="sym-1831094"></a>

## Flags::operator |

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 44 · function

```
Flags Flags::operator |(const Flags & b) const
```

Возвращает результат Flags с аргументами mask | b.mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает Flags(mask | b.mask)
```

<a id="sym-1831095"></a>

## Flags::operator ^

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 45 · function

```
Flags Flags::operator ^(const Flags & b) const
```

Возвращает результат Flags с аргументами mask ^ b.mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Flags(mask ^ b.mask)
```

<a id="sym-1831096"></a>

## Flags::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 47 · prototype

```
Flags & Flags::operator =(const Flags & b)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831097"></a>

## Flags::operator &=

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 49 · function

```
Flags & Flags::operator &=(const Flags & b)
```

Границы Ctags · строки 49–53

```
51 Обновляет mask операцией &= с b.mask
52 Возвращает *this
```

<a id="sym-1831098"></a>

## Flags::operator |=

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 55 · function

```
Flags & Flags::operator |=(const Flags & b)
```

Границы Ctags · строки 55–59

```
57 Обновляет mask операцией |= с b.mask
58 Возвращает *this
```

<a id="sym-1831099"></a>

## Flags::operator ^=

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 61 · function

```
Flags & Flags::operator ^=(const Flags & b)
```

Границы Ctags · строки 61–65

```
63 Обновляет mask операцией ^= с b.mask
64 Возвращает *this
```

<a id="sym-1831100"></a>

## Flags::operator ==

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 67 · function

```
bool Flags::operator ==(const Flags & b) const
```

Результат определяет оператор == для левого операнда mask и правого операнда b.mask.

AST · строки 67–67

```
67 Возвращает mask == b.mask
```

<a id="sym-1831101"></a>

## Flags::operator !=

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 68 · function

```
bool Flags::operator !=(const Flags & b) const
```

Результат определяет оператор != для левого операнда mask и правого операнда b.mask.

AST · строки 68–68

```
68 Возвращает mask != b.mask
```

<a id="sym-1831102"></a>

## Flags::operator bool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 70 · function

```
Flags::operator bool() const
```

Границы Ctags · строки 70–70

```
70 Возвращает mask
```

<a id="sym-1831103"></a>

## Flags::operator MaskType

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 71 · function

```
Flags::operator MaskType() const
```

Границы Ctags · строки 71–71

```
71 Возвращает mask
```

<a id="sym-1831104"></a>

## operator &

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 78 · function

```
Flags<FlagT> operator &(FlagT a,const Flags<FlagT> & b)
```

AST · строки 78–81

```
80 Возвращает Flags<FlagT>(a) & b
```

<a id="sym-1831105"></a>

## operator |

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 84 · function

```
Flags<FlagT> operator |(FlagT a,const Flags<FlagT> & b)
```

AST · строки 84–87

```
86 Возвращает Flags<FlagT>(a) | b
```

<a id="sym-1831106"></a>

## operator ^

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 90 · function

```
Flags<FlagT> operator ^(FlagT a,const Flags<FlagT> & b)
```

AST · строки 90–93

```
92 Возвращает Flags<FlagT>(a) ^ b
```

<a id="sym-1831107"></a>

## operator &

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 96 · function

```
Flags<FlagT> operator &(FlagT a,FlagT b)
```

AST · строки 96–99

```
98 Возвращает Flags<FlagT>(a) & b
```

<a id="sym-1831108"></a>

## operator |

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 102 · function

```
Flags<FlagT> operator |(FlagT a,FlagT b)
```

AST · строки 102–105

```
104 Возвращает Flags<FlagT>(a) | b
```

<a id="sym-1831109"></a>

## operator ^

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 108 · function

```
Flags<FlagT> operator ^(FlagT a,FlagT b)
```

AST · строки 108–111

```
110 Возвращает Flags<FlagT>(a) ^ b
```

<a id="sym-1831110"></a>

## BufferRef::BufferRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 200 · function

```
BufferRef::BufferRef()
```

AST · строки 200–200

```
200 Инициализирует — : handle(nullptr)
200 Пустое тело функции.
```

<a id="sym-1831111"></a>

## BufferRef::BufferRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 201 · function

```
BufferRef::BufferRef(OIDNBuffer handle)
```

AST · строки 201–201

```
201 Инициализирует — : handle(handle)
201 Пустое тело функции.
```

<a id="sym-1831112"></a>

## BufferRef::BufferRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 203 · function

```
BufferRef::BufferRef(const BufferRef & other)
```

AST · строки 203–207

```
203 Инициализирует — : handle(other.handle)
205 Если (handle)
206   Вызывает oidnRetainBuffer(handle)
```

<a id="sym-1831113"></a>

## BufferRef::BufferRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 209 · function

```
BufferRef::BufferRef(BufferRef && other)
```

AST · строки 209–212

```
209 Инициализирует — : handle(other.handle)
211 Записывает в other.handle значение nullptr
```

<a id="sym-1831114"></a>

## BufferRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 214 · function

```
BufferRef & BufferRef::operator =(const BufferRef & other)
```

Границы Ctags · строки 214–225

```
216 Если (&other != this)
218   Если (other.handle)
219     Вызывает oidnRetainBuffer(other.handle)
220   Если (handle)
221     Вызывает oidnReleaseBuffer(handle)
222   Записывает в handle значение other.handle
224 Возвращает *this
```

<a id="sym-1831115"></a>

## BufferRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 227 · function

```
BufferRef & BufferRef::operator =(BufferRef && other)
```

Границы Ctags · строки 227–231

```
229 Вызывает std::swap(handle, other.handle)
230 Возвращает *this
```

<a id="sym-1831116"></a>

## BufferRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 233 · function

```
BufferRef & BufferRef::operator =(OIDNBuffer other)
```

Границы Ctags · строки 233–241

```
235 Если (other)
236   Вызывает oidnRetainBuffer(other)
237 Если (handle)
238   Вызывает oidnReleaseBuffer(handle)
239 Записывает в handle значение other
240 Возвращает *this
```

<a id="sym-1831117"></a>

## BufferRef::~BufferRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 243 · function

```
BufferRef::~BufferRef()
```

AST · строки 243–247

```
245 Если (handle)
246   Вызывает oidnReleaseBuffer(handle)
```

<a id="sym-1831118"></a>

## BufferRef::getHandle

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 249 · function

```
OIDNBuffer BufferRef::getHandle() const
```

AST · строки 249–252

```
251 Возвращает handle
```

<a id="sym-1831119"></a>

## BufferRef::operator bool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 254 · function

```
BufferRef::operator bool() const
```

Результат определяет оператор != для левого операнда handle и правого операнда nullptr.

Границы Ctags · строки 254–257

```
256 Возвращает handle != nullptr
```

<a id="sym-1831120"></a>

## BufferRef::release

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 260 · function

```
void BufferRef::release()
```

AST · строки 260–267

```
262 Если (handle)
264   Вызывает oidnReleaseBuffer(handle)
265   Записывает в handle значение nullptr
```

<a id="sym-1831121"></a>

## BufferRef::getSize

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 270 · function

```
size_t BufferRef::getSize() const
```

Возвращает результат oidnGetBufferSize с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает oidnGetBufferSize(handle)
```

<a id="sym-1831122"></a>

## BufferRef::getStorage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 276 · function

```
Storage BufferRef::getStorage() const
```

AST · строки 276–279

```
278 Возвращает static_cast<Storage>(oidnGetBufferStorage(handle))
```

<a id="sym-1831123"></a>

## BufferRef::getData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 284 · function

```
void * BufferRef::getData() const
```

Возвращает результат oidnGetBufferData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает oidnGetBufferData(handle)
```

<a id="sym-1831124"></a>

## BufferRef::read

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 290 · function

```
void BufferRef::read(size_t byteOffset,size_t byteSize,void * dstHostPtr) const
```

Передаёт управление oidnReadBuffer с аргументами handle, byteOffset, byteSize, dstHostPtr. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает oidnReadBuffer(handle, byteOffset, byteSize, dstHostPtr)
```

<a id="sym-1831125"></a>

## BufferRef::readAsync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 296 · function

```
void BufferRef::readAsync(size_t byteOffset,size_t byteSize,void * dstHostPtr) const
```

Передаёт управление oidnReadBufferAsync с аргументами handle, byteOffset, byteSize, dstHostPtr. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает oidnReadBufferAsync(handle, byteOffset, byteSize, dstHostPtr)
```

<a id="sym-1831126"></a>

## BufferRef::write

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 302 · function

```
void BufferRef::write(size_t byteOffset,size_t byteSize,const void * srcHostPtr)
```

Передаёт управление oidnWriteBuffer с аргументами handle, byteOffset, byteSize, srcHostPtr. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает oidnWriteBuffer(handle, byteOffset, byteSize, srcHostPtr)
```

<a id="sym-1831127"></a>

## BufferRef::writeAsync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 308 · function

```
void BufferRef::writeAsync(size_t byteOffset,size_t byteSize,const void * srcHostPtr)
```

Передаёт управление oidnWriteBufferAsync с аргументами handle, byteOffset, byteSize, srcHostPtr. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает oidnWriteBufferAsync(handle, byteOffset, byteSize, srcHostPtr)
```

<a id="sym-1831128"></a>

## FilterRef::FilterRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 338 · function

```
FilterRef::FilterRef()
```

AST · строки 338–338

```
338 Инициализирует — : handle(nullptr)
338 Пустое тело функции.
```

<a id="sym-1831129"></a>

## FilterRef::FilterRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 339 · function

```
FilterRef::FilterRef(OIDNFilter handle)
```

AST · строки 339–339

```
339 Инициализирует — : handle(handle)
339 Пустое тело функции.
```

<a id="sym-1831130"></a>

## FilterRef::FilterRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 341 · function

```
FilterRef::FilterRef(const FilterRef & other)
```

AST · строки 341–345

```
341 Инициализирует — : handle(other.handle)
343 Если (handle)
344   Вызывает oidnRetainFilter(handle)
```

<a id="sym-1831131"></a>

## FilterRef::FilterRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 347 · function

```
FilterRef::FilterRef(FilterRef && other)
```

AST · строки 347–350

```
347 Инициализирует — : handle(other.handle)
349 Записывает в other.handle значение nullptr
```

<a id="sym-1831132"></a>

## FilterRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 352 · function

```
FilterRef & FilterRef::operator =(const FilterRef & other)
```

Границы Ctags · строки 352–363

```
354 Если (&other != this)
356   Если (other.handle)
357     Вызывает oidnRetainFilter(other.handle)
358   Если (handle)
359     Вызывает oidnReleaseFilter(handle)
360   Записывает в handle значение other.handle
362 Возвращает *this
```

<a id="sym-1831133"></a>

## FilterRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 365 · function

```
FilterRef & FilterRef::operator =(FilterRef && other)
```

Границы Ctags · строки 365–369

```
367 Вызывает std::swap(handle, other.handle)
368 Возвращает *this
```

<a id="sym-1831134"></a>

## FilterRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 371 · function

```
FilterRef & FilterRef::operator =(OIDNFilter other)
```

Границы Ctags · строки 371–379

```
373 Если (other)
374   Вызывает oidnRetainFilter(other)
375 Если (handle)
376   Вызывает oidnReleaseFilter(handle)
377 Записывает в handle значение other
378 Возвращает *this
```

<a id="sym-1831135"></a>

## FilterRef::~FilterRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 381 · function

```
FilterRef::~FilterRef()
```

AST · строки 381–385

```
383 Если (handle)
384   Вызывает oidnReleaseFilter(handle)
```

<a id="sym-1831136"></a>

## FilterRef::getHandle

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 387 · function

```
OIDNFilter FilterRef::getHandle() const
```

AST · строки 387–390

```
389 Возвращает handle
```

<a id="sym-1831137"></a>

## FilterRef::operator bool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 392 · function

```
FilterRef::operator bool() const
```

Результат определяет оператор != для левого операнда handle и правого операнда nullptr.

Границы Ctags · строки 392–395

```
394 Возвращает handle != nullptr
```

<a id="sym-1831138"></a>

## FilterRef::release

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 398 · function

```
void FilterRef::release()
```

AST · строки 398–405

```
400 Если (handle)
402   Вызывает oidnReleaseFilter(handle)
403   Записывает в handle значение nullptr
```

<a id="sym-1831139"></a>

## FilterRef::setImage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 408 · function

```
void FilterRef::setImage(const char * name,const BufferRef & buffer,Format format,size_t width,size_t height,size_t byteOffset=0,size_t pixelByteStride=0,size_t rowByteStride=0)
```

AST · строки 408–419

```
414 Вызывает oidnSetFilterImage(handle, name, buffer.getHandle(), static_cast<OIDNFormat>(format), width, height, byteOffset, pixelByteStride, rowByteStride)
```

<a id="sym-1831140"></a>

## FilterRef::setImage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 422 · function

```
void FilterRef::setImage(const char * name,void * devPtr,Format format,size_t width,size_t height,size_t byteOffset=0,size_t pixelByteStride=0,size_t rowByteStride=0)
```

AST · строки 422–433

```
428 Вызывает oidnSetSharedFilterImage(handle, name, devPtr, static_cast<OIDNFormat>(format), width, height, byteOffset, pixelByteStride, rowByteStride)
```

<a id="sym-1831141"></a>

## FilterRef::unsetImage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 436 · function

```
void FilterRef::unsetImage(const char * name)
```

Передаёт управление oidnUnsetFilterImage с аргументами handle, name. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает oidnUnsetFilterImage(handle, name)
```

<a id="sym-1831142"></a>

## FilterRef::removeImage

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 442 · function

```
OIDN_DEPRECATED ("removeImage is deprecated. Use unsetImage instead.")void FilterRef::removeImage(const char * name)
```

Передаёт управление oidnUnsetFilterImage с аргументами handle, name. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает oidnUnsetFilterImage(handle, name)
```

<a id="sym-1831143"></a>

## FilterRef::setData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 448 · function

```
void FilterRef::setData(const char * name,void * hostPtr,size_t byteSize)
```

Передаёт управление oidnSetSharedFilterData с аргументами handle, name, hostPtr, byteSize. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает oidnSetSharedFilterData(handle, name, hostPtr, byteSize)
```

<a id="sym-1831144"></a>

## FilterRef::updateData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 454 · function

```
void FilterRef::updateData(const char * name)
```

Передаёт управление oidnUpdateFilterData с аргументами handle, name. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает oidnUpdateFilterData(handle, name)
```

<a id="sym-1831145"></a>

## FilterRef::unsetData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 460 · function

```
void FilterRef::unsetData(const char * name)
```

Передаёт управление oidnUnsetFilterData с аргументами handle, name. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает oidnUnsetFilterData(handle, name)
```

<a id="sym-1831146"></a>

## FilterRef::removeData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 466 · function

```
OIDN_DEPRECATED ("removeData is deprecated. Use unsetData instead.")void FilterRef::removeData(const char * name)
```

Передаёт управление oidnUnsetFilterData с аргументами handle, name. Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает oidnUnsetFilterData(handle, name)
```

<a id="sym-1831147"></a>

## FilterRef::set

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 472 · function

```
void FilterRef::set(const char * name,bool value)
```

Передаёт управление oidnSetFilterBool с аргументами handle, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 472–475

```
474 Вызывает oidnSetFilterBool(handle, name, value)
```

<a id="sym-1831148"></a>

## FilterRef::set

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 478 · function

```
void FilterRef::set(const char * name,int value)
```

Передаёт управление oidnSetFilterInt с аргументами handle, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 478–481

```
480 Вызывает oidnSetFilterInt(handle, name, value)
```

<a id="sym-1831149"></a>

## FilterRef::set

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 483 · function

```
void FilterRef::set(const char * name,Quality value)
```

AST · строки 483–486

```
485 Вызывает oidnSetFilterInt(handle, name, static_cast<int>(value))
```

<a id="sym-1831150"></a>

## FilterRef::set

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 489 · function

```
void FilterRef::set(const char * name,float value)
```

Передаёт управление oidnSetFilterFloat с аргументами handle, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает oidnSetFilterFloat(handle, name, value)
```

<a id="sym-1831151"></a>

## FilterRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 496 · prototype

```
T FilterRef::get(const char * name) const
```

Комментарий исходника

```
Gets a parameter of the filter.
```

<a id="sym-1831152"></a>

## FilterRef::setProgressMonitorFunction

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 499 · function

```
void FilterRef::setProgressMonitorFunction(ProgressMonitorFunction func,void * userPtr=nullptr)
```

Передаёт управление oidnSetFilterProgressMonitorFunction с аргументами handle, func, userPtr. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает oidnSetFilterProgressMonitorFunction(handle, func, userPtr)
```

<a id="sym-1831153"></a>

## FilterRef::commit

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 505 · function

```
void FilterRef::commit()
```

Передаёт управление oidnCommitFilter с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает oidnCommitFilter(handle)
```

<a id="sym-1831154"></a>

## FilterRef::execute

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 511 · function

```
void FilterRef::execute()
```

Передаёт управление oidnExecuteFilter с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает oidnExecuteFilter(handle)
```

<a id="sym-1831155"></a>

## FilterRef::executeAsync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 517 · function

```
void FilterRef::executeAsync()
```

Передаёт управление oidnExecuteFilterAsync с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает oidnExecuteFilterAsync(handle)
```

<a id="sym-1831156"></a>

## FilterRef::executeAsync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 525 · function

```
sycl::event FilterRef::executeAsync(const std::vector<sycl::event> & depEvents)
```

AST · строки 525–530

```
527 Объявляет — sycl::event doneEvent;
528 Вызывает oidnExecuteSYCLFilterAsync(handle, depEvents.data(), static_cast<int>(depEvents.size()), &doneEvent)
529 Возвращает doneEvent
```

<a id="sym-1831157"></a>

## FilterRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 538 · function

```
bool FilterRef::get(const char * name) const
```

Возвращает результат oidnGetFilterBool с аргументами handle, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает oidnGetFilterBool(handle, name)
```

<a id="sym-1831158"></a>

## FilterRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 544 · function

```
int FilterRef::get(const char * name) const
```

Возвращает результат oidnGetFilterInt с аргументами handle, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает oidnGetFilterInt(handle, name)
```

<a id="sym-1831159"></a>

## FilterRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 550 · function

```
Quality FilterRef::get(const char * name) const
```

AST · строки 550–553

```
552 Возвращает static_cast<Quality>(oidnGetFilterInt(handle, name))
```

<a id="sym-1831160"></a>

## FilterRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 556 · function

```
float FilterRef::get(const char * name) const
```

Возвращает результат oidnGetFilterFloat с аргументами handle, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает oidnGetFilterFloat(handle, name)
```

<a id="sym-1831161"></a>

## DeviceRef::DeviceRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 616 · function

```
DeviceRef::DeviceRef()
```

AST · строки 616–616

```
616 Инициализирует — : handle(nullptr)
616 Пустое тело функции.
```

<a id="sym-1831162"></a>

## DeviceRef::DeviceRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 617 · function

```
DeviceRef::DeviceRef(OIDNDevice handle)
```

AST · строки 617–617

```
617 Инициализирует — : handle(handle)
617 Пустое тело функции.
```

<a id="sym-1831163"></a>

## DeviceRef::DeviceRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 619 · function

```
DeviceRef::DeviceRef(const DeviceRef & other)
```

AST · строки 619–623

```
619 Инициализирует — : handle(other.handle)
621 Если (handle)
622   Вызывает oidnRetainDevice(handle)
```

<a id="sym-1831164"></a>

## DeviceRef::DeviceRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 625 · function

```
DeviceRef::DeviceRef(DeviceRef && other)
```

AST · строки 625–628

```
625 Инициализирует — : handle(other.handle)
627 Записывает в other.handle значение nullptr
```

<a id="sym-1831165"></a>

## DeviceRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 630 · function

```
DeviceRef & DeviceRef::operator =(const DeviceRef & other)
```

Границы Ctags · строки 630–641

```
632 Если (&other != this)
634   Если (other.handle)
635     Вызывает oidnRetainDevice(other.handle)
636   Если (handle)
637     Вызывает oidnReleaseDevice(handle)
638   Записывает в handle значение other.handle
640 Возвращает *this
```

<a id="sym-1831166"></a>

## DeviceRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 643 · function

```
DeviceRef & DeviceRef::operator =(DeviceRef && other)
```

Границы Ctags · строки 643–647

```
645 Вызывает std::swap(handle, other.handle)
646 Возвращает *this
```

<a id="sym-1831167"></a>

## DeviceRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 649 · function

```
DeviceRef & DeviceRef::operator =(OIDNDevice other)
```

Границы Ctags · строки 649–657

```
651 Если (other)
652   Вызывает oidnRetainDevice(other)
653 Если (handle)
654   Вызывает oidnReleaseDevice(handle)
655 Записывает в handle значение other
656 Возвращает *this
```

<a id="sym-1831168"></a>

## DeviceRef::~DeviceRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 659 · function

```
DeviceRef::~DeviceRef()
```

AST · строки 659–663

```
661 Если (handle)
662   Вызывает oidnReleaseDevice(handle)
```

<a id="sym-1831169"></a>

## DeviceRef::getHandle

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 665 · function

```
OIDNDevice DeviceRef::getHandle() const
```

AST · строки 665–668

```
667 Возвращает handle
```

<a id="sym-1831170"></a>

## DeviceRef::operator bool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 670 · function

```
DeviceRef::operator bool() const
```

Результат определяет оператор != для левого операнда handle и правого операнда nullptr.

Границы Ctags · строки 670–673

```
672 Возвращает handle != nullptr
```

<a id="sym-1831171"></a>

## DeviceRef::release

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 676 · function

```
void DeviceRef::release()
```

AST · строки 676–683

```
678 Если (handle)
680   Вызывает oidnReleaseDevice(handle)
681   Записывает в handle значение nullptr
```

<a id="sym-1831172"></a>

## DeviceRef::set

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 686 · function

```
void DeviceRef::set(const char * name,bool value)
```

Передаёт управление oidnSetDeviceBool с аргументами handle, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 686–689

```
688 Вызывает oidnSetDeviceBool(handle, name, value)
```

<a id="sym-1831173"></a>

## DeviceRef::set

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 692 · function

```
void DeviceRef::set(const char * name,int value)
```

Передаёт управление oidnSetDeviceInt с аргументами handle, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает oidnSetDeviceInt(handle, name, value)
```

<a id="sym-1831174"></a>

## DeviceRef::set

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 698 · function

```
void DeviceRef::set(const char * name,unsigned int value)
```

Передаёт управление oidnSetDeviceUInt с аргументами handle, name, value. Сам вызов записан как отдельная инструкция.

AST · строки 698–701

```
700 Вызывает oidnSetDeviceUInt(handle, name, value)
```

<a id="sym-1831175"></a>

## DeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 705 · prototype

```
T DeviceRef::get(const char * name) const
```

Комментарий исходника

```
Gets a parameter of the device.
```

<a id="sym-1831176"></a>

## DeviceRef::setErrorFunction

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 708 · function

```
void DeviceRef::setErrorFunction(ErrorFunction func,void * userPtr=nullptr)
```

AST · строки 708–711

```
710 Вызывает oidnSetDeviceErrorFunction(handle, reinterpret_cast<OIDNErrorFunction>(func), userPtr)
```

<a id="sym-1831177"></a>

## DeviceRef::getError

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 716 · function

```
Error DeviceRef::getError()
```

AST · строки 716–719

```
718 Возвращает static_cast<Error>(oidnGetDeviceError(handle, nullptr))
```

<a id="sym-1831178"></a>

## DeviceRef::getError

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 723 · function

```
Error DeviceRef::getError(const char * & outMessage)
```

AST · строки 723–726

```
725 Возвращает static_cast<Error>(oidnGetDeviceError(handle, &outMessage))
```

<a id="sym-1831179"></a>

## DeviceRef::commit

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 730 · function

```
void DeviceRef::commit()
```

Передаёт управление oidnCommitDevice с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 730–733

```
732 Вызывает oidnCommitDevice(handle)
```

<a id="sym-1831180"></a>

## DeviceRef::sync

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 736 · function

```
void DeviceRef::sync()
```

Передаёт управление oidnSyncDevice с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 736–739

```
738 Вызывает oidnSyncDevice(handle)
```

<a id="sym-1831181"></a>

## DeviceRef::newBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 742 · function

```
BufferRef DeviceRef::newBuffer(size_t byteSize) const
```

Возвращает результат oidnNewBuffer с аргументами handle, byteSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает oidnNewBuffer(handle, byteSize)
```

<a id="sym-1831182"></a>

## DeviceRef::newBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 748 · function

```
BufferRef DeviceRef::newBuffer(size_t byteSize,Storage storage) const
```

AST · строки 748–751

```
750 Возвращает oidnNewBufferWithStorage(handle, byteSize, static_cast<OIDNStorage>(storage))
```

<a id="sym-1831183"></a>

## DeviceRef::newBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 755 · function

```
BufferRef DeviceRef::newBuffer(void * ptr,size_t byteSize) const
```

Возвращает результат oidnNewSharedBuffer с аргументами handle, ptr, byteSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает oidnNewSharedBuffer(handle, ptr, byteSize)
```

<a id="sym-1831184"></a>

## DeviceRef::newBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 761 · function

```
BufferRef DeviceRef::newBuffer(ExternalMemoryTypeFlag fdType,int fd,size_t byteSize) const
```

AST · строки 761–765

```
763 Возвращает oidnNewSharedBufferFromFD( handle, static_cast<OIDNExternalMemoryTypeFlag>(fdType), fd, byteSize)
```

<a id="sym-1831185"></a>

## DeviceRef::newBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 768 · function

```
BufferRef DeviceRef::newBuffer(ExternalMemoryTypeFlag handleType,void * handle,const void * name,size_t byteSize) const
```

AST · строки 768–772

```
770 Возвращает oidnNewSharedBufferFromWin32Handle( this->handle, static_cast<OIDNExternalMemoryTypeFlag>(handleType), handle, name, byteSize)
```

<a id="sym-1831186"></a>

## DeviceRef::newBuffer

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 777 · function

```
BufferRef DeviceRef::newBuffer(id<MTLBuffer> buffer) const
```

Возвращает результат oidnNewSharedBufferFromMetal с аргументами handle, buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает oidnNewSharedBufferFromMetal(handle, buffer)
```

<a id="sym-1831187"></a>

## DeviceRef::newFilter

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 784 · function

```
FilterRef DeviceRef::newFilter(const char * type) const
```

Возвращает результат oidnNewFilter с аргументами handle, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает oidnNewFilter(handle, type)
```

<a id="sym-1831188"></a>

## DeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 794 · function

```
bool DeviceRef::get(const char * name) const
```

Возвращает результат oidnGetDeviceBool с аргументами handle, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает oidnGetDeviceBool(handle, name)
```

<a id="sym-1831189"></a>

## DeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 800 · function

```
int DeviceRef::get(const char * name) const
```

Возвращает результат oidnGetDeviceInt с аргументами handle, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает oidnGetDeviceInt(handle, name)
```

<a id="sym-1831190"></a>

## DeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 806 · function

```
unsigned int DeviceRef::get(const char * name) const
```

Возвращает результат oidnGetDeviceUInt с аргументами handle, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–809

```
808 Возвращает oidnGetDeviceUInt(handle, name)
```

<a id="sym-1831191"></a>

## DeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 812 · function

```
DeviceType DeviceRef::get(const char * name) const
```

AST · строки 812–815

```
814 Возвращает static_cast<DeviceType>(oidnGetDeviceInt(handle, name))
```

<a id="sym-1831192"></a>

## DeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 818 · function

```
ExternalMemoryTypeFlags DeviceRef::get(const char * name) const
```

AST · строки 818–821

```
820 Возвращает ExternalMemoryTypeFlags(oidnGetDeviceInt(handle, name))
```

<a id="sym-1831193"></a>

## getError

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 824 · function

```
Error getError()
```

AST · строки 824–827

```
826 Возвращает static_cast<Error>(oidnGetDeviceError(nullptr, nullptr))
```

<a id="sym-1831194"></a>

## getError

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 831 · function

```
Error getError(const char * & outMessage)
```

AST · строки 831–834

```
833 Возвращает static_cast<Error>(oidnGetDeviceError(nullptr, &outMessage))
```

<a id="sym-1831195"></a>

## isCPUDeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 837 · function

```
bool isCPUDeviceSupported()
```

Возвращает результат oidnIsCPUDeviceSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает oidnIsCPUDeviceSupported()
```

<a id="sym-1831196"></a>

## isSYCLDeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 844 · function

```
bool isSYCLDeviceSupported(const sycl::device & device)
```

Возвращает результат oidnIsSYCLDeviceSupported с аргументами &device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает oidnIsSYCLDeviceSupported(&device)
```

<a id="sym-1831197"></a>

## isCUDADeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 851 · function

```
bool isCUDADeviceSupported(int deviceID)
```

Возвращает результат oidnIsCUDADeviceSupported с аргументами deviceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–854

```
853 Возвращает oidnIsCUDADeviceSupported(deviceID)
```

<a id="sym-1831198"></a>

## isHIPDeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 857 · function

```
bool isHIPDeviceSupported(int deviceID)
```

Возвращает результат oidnIsHIPDeviceSupported с аргументами deviceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает oidnIsHIPDeviceSupported(deviceID)
```

<a id="sym-1831199"></a>

## isMetalDeviceSupported

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 863 · function

```
bool isMetalDeviceSupported(MTLDevice_id device)
```

Возвращает результат oidnIsMetalDeviceSupported с аргументами device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает oidnIsMetalDeviceSupported(device)
```

<a id="sym-1831200"></a>

## newDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 869 · function

```
DeviceRef newDevice(DeviceType type=DeviceType::Default)
```

AST · строки 869–872

```
871 Возвращает DeviceRef(oidnNewDevice(static_cast<OIDNDeviceType>(type)))
```

<a id="sym-1831201"></a>

## newDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 875 · function

```
DeviceRef newDevice(int physicalDeviceID)
```

AST · строки 875–878

```
877 Возвращает DeviceRef(oidnNewDeviceByID(physicalDeviceID))
```

<a id="sym-1831202"></a>

## newDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 881 · function

```
DeviceRef newDevice(const UUID & uuid)
```

AST · строки 881–884

```
883 Возвращает DeviceRef(oidnNewDeviceByUUID(uuid.bytes))
```

<a id="sym-1831203"></a>

## newDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 887 · function

```
DeviceRef newDevice(const LUID & luid)
```

AST · строки 887–890

```
889 Возвращает DeviceRef(oidnNewDeviceByLUID(luid.bytes))
```

<a id="sym-1831204"></a>

## newDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 893 · function

```
DeviceRef newDevice(int pciDomain,int pciBus,int pciDevice,int pciFunction)
```

AST · строки 893–896

```
895 Возвращает DeviceRef(oidnNewDeviceByPCIAddress(pciDomain, pciBus, pciDevice, pciFunction))
```

<a id="sym-1831205"></a>

## newSYCLDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 900 · function

```
DeviceRef newSYCLDevice(const sycl::queue & queue)
```

AST · строки 900–903

```
902 Возвращает DeviceRef(oidnNewSYCLDevice(&queue, 1))
```

<a id="sym-1831206"></a>

## newSYCLDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 908 · function

```
DeviceRef newSYCLDevice(const std::vector<sycl::queue> & queues)
```

AST · строки 908–911

```
910 Возвращает DeviceRef(oidnNewSYCLDevice(queues.data(), static_cast<int>(queues.size())))
```

<a id="sym-1831207"></a>

## newCUDADevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 916 · function

```
DeviceRef newCUDADevice(int deviceID,cudaStream_t stream)
```

AST · строки 916–919

```
918 Возвращает DeviceRef(oidnNewCUDADevice(&deviceID, &stream, 1))
```

<a id="sym-1831208"></a>

## newCUDADevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 923 · function

```
DeviceRef newCUDADevice(const std::vector<int> & deviceIDs,const std::vector<cudaStream_t> & streams)
```

AST · строки 923–929

```
926 Вызывает assert(deviceIDs.size() == streams.size())
927 Возвращает DeviceRef(oidnNewCUDADevice(deviceIDs.data(), streams.data(), static_cast<int>(streams.size())))
```

<a id="sym-1831209"></a>

## newHIPDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 933 · function

```
DeviceRef newHIPDevice(int deviceID,hipStream_t stream)
```

AST · строки 933–936

```
935 Возвращает DeviceRef(oidnNewHIPDevice(&deviceID, &stream, 1))
```

<a id="sym-1831210"></a>

## newHIPDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 940 · function

```
DeviceRef newHIPDevice(const std::vector<int> & deviceIDs,const std::vector<hipStream_t> & streams)
```

AST · строки 940–946

```
943 Вызывает assert(deviceIDs.size() == streams.size())
944 Возвращает DeviceRef(oidnNewHIPDevice(deviceIDs.data(), streams.data(), static_cast<int>(streams.size())))
```

<a id="sym-1831211"></a>

## newMetalDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 949 · function

```
DeviceRef newMetalDevice(MTLCommandQueue_id commandQueue)
```

AST · строки 949–952

```
951 Возвращает DeviceRef(oidnNewMetalDevice(&commandQueue, 1))
```

<a id="sym-1831212"></a>

## newMetalDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 956 · function

```
DeviceRef newMetalDevice(const std::vector<MTLCommandQueue_id> & commandQueues)
```

AST · строки 956–959

```
958 Возвращает DeviceRef(oidnNewMetalDevice(commandQueues.data(), static_cast<int>(commandQueues.size())))
```

<a id="sym-1831213"></a>

## PhysicalDeviceRef::PhysicalDeviceRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 968 · function

```
PhysicalDeviceRef::PhysicalDeviceRef()
```

AST · строки 968–968

```
968 Инициализирует — : id(-1)
968 Пустое тело функции.
```

<a id="sym-1831214"></a>

## PhysicalDeviceRef::PhysicalDeviceRef

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 969 · function

```
PhysicalDeviceRef::PhysicalDeviceRef(int id)
```

AST · строки 969–969

```
969 Инициализирует — : id(id)
969 Пустое тело функции.
```

<a id="sym-1831215"></a>

## PhysicalDeviceRef::operator =

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 971 · function

```
PhysicalDeviceRef & PhysicalDeviceRef::operator =(int other)
```

Границы Ctags · строки 971–975

```
973 Записывает в id значение other
974 Возвращает *this
```

<a id="sym-1831216"></a>

## PhysicalDeviceRef::getID

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 977 · function

```
int PhysicalDeviceRef::getID() const
```

AST · строки 977–980

```
979 Возвращает id
```

<a id="sym-1831217"></a>

## PhysicalDeviceRef::operator bool

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 982 · function

```
PhysicalDeviceRef::operator bool() const
```

Результат определяет оператор >= для левого операнда id и правого операнда 0.

Границы Ctags · строки 982–985

```
984 Возвращает id >= 0
```

<a id="sym-1831218"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 989 · prototype

```
T PhysicalDeviceRef::get(const char * name) const
```

Комментарий исходника

```
Gets a paramter of the physical device.
```

<a id="sym-1831219"></a>

## PhysicalDeviceRef::getData

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 992 · function

```
std::pair<const void *,size_t> PhysicalDeviceRef::getData(const char * name) const
```

AST · строки 992–997

```
994 Объявляет — size_t byteSize = 0;
995 Объявляет — const void* ptr = oidnGetPhysicalDeviceData(id, name, &byteSize);
996 Возвращает {ptr, byteSize}
```

<a id="sym-1831220"></a>

## PhysicalDeviceRef::newDevice

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1000 · function

```
DeviceRef PhysicalDeviceRef::newDevice()
```

AST · строки 1000–1003

```
1002 Возвращает DeviceRef(oidnNewDeviceByID(id))
```

<a id="sym-1831221"></a>

## getNumPhysicalDevices

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1010 · function

```
int getNumPhysicalDevices()
```

Возвращает результат oidnGetNumPhysicalDevices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1013

```
1012 Возвращает oidnGetNumPhysicalDevices()
```

<a id="sym-1831222"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1016 · function

```
bool PhysicalDeviceRef::get(const char * name) const
```

Возвращает результат oidnGetPhysicalDeviceBool с аргументами id, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1016–1019

```
1018 Возвращает oidnGetPhysicalDeviceBool(id, name)
```

<a id="sym-1831223"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1022 · function

```
int PhysicalDeviceRef::get(const char * name) const
```

Возвращает результат oidnGetPhysicalDeviceInt с аргументами id, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1022–1025

```
1024 Возвращает oidnGetPhysicalDeviceInt(id, name)
```

<a id="sym-1831224"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1028 · function

```
unsigned int PhysicalDeviceRef::get(const char * name) const
```

Возвращает результат oidnGetPhysicalDeviceUInt с аргументами id, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает oidnGetPhysicalDeviceUInt(id, name)
```

<a id="sym-1831225"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1034 · function

```
DeviceType PhysicalDeviceRef::get(const char * name) const
```

AST · строки 1034–1037

```
1036 Возвращает static_cast<DeviceType>(oidnGetPhysicalDeviceInt(id, name))
```

<a id="sym-1831226"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1040 · function

```
const char * PhysicalDeviceRef::get(const char * name) const
```

Возвращает результат oidnGetPhysicalDeviceString с аргументами id, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1043

```
1042 Возвращает oidnGetPhysicalDeviceString(id, name)
```

<a id="sym-1831227"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1046 · function

```
std::string PhysicalDeviceRef::get(const char * name) const
```

AST · строки 1046–1050

```
1048 Объявляет — const char* str = oidnGetPhysicalDeviceString(id, name);
1049 Возвращает str ? str : ""
```

<a id="sym-1831228"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1053 · function

```
UUID PhysicalDeviceRef::get(const char * name) const
```

AST · строки 1053–1065

```
1055 Объявляет — UUID uuid{};
1056 Объявляет — auto data = getData(name);
1057 Если (data.first != nullptr)
1059   Если (data.second == sizeof(uuid.bytes))
1060     Вызывает std::memcpy(uuid.bytes, data.first, sizeof(uuid.bytes))
1061   Иначе
1062     Вызывает getData("")
1064 Возвращает uuid
```

<a id="sym-1831229"></a>

## PhysicalDeviceRef::get

Source/ThirdParty/Intel/OIDN/include/OpenImageDenoise/oidn.hpp, строка 1068 · function

```
LUID PhysicalDeviceRef::get(const char * name) const
```

AST · строки 1068–1080

```
1070 Объявляет — LUID luid{};
1071 Объявляет — auto data = getData(name);
1072 Если (data.first != nullptr)
1074   Если (data.second == sizeof(luid.bytes))
1075     Вызывает std::memcpy(luid.bytes, data.first, sizeof(luid.bytes))
1076   Иначе
1077     Вызывает getData("")
1079 Возвращает luid
```

<a id="sym-1831230"></a>

## tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 64 · prototype

```
tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl()
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1831231"></a>

## tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 67 · function

```
tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl(const indexed_t<dim_range_type,Is> &...args)
```

AST · строки 67–67

```
67 Инициализирует — : my_dims{ {args...} }
67 Пустое тело функции.
```

<a id="sym-1831232"></a>

## tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 74 · function

```
tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl(const value_type (& size)[M],size_type grainsize=1)
```

AST · строки 74–78

```
74 Инициализирует — : #else blocked_nd_range_impl(const value_type (&size)[N], size_type grainsize = 1) : #endif my_dims { dim_range_type(0, size[Is], grainsize)... }
78 Пустое тело функции.
```

<a id="sym-1831233"></a>

## tbb::detail::d1::blocked_nd_range_impl::dim_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 81 · function

```
unsigned int tbb::detail::d1::blocked_nd_range_impl::dim_count()
```

AST · строки 81–81

```
81 Возвращает N
```

<a id="sym-1831234"></a>

## tbb::detail::d1::blocked_nd_range_impl::dim

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 84 · function

```
const dim_range_type & tbb::detail::d1::blocked_nd_range_impl::dim(unsigned int dimension) const
```

Границы Ctags · строки 84–87

```
85 Вызывает __TBB_ASSERT(dimension < N, "out of bound")
86 Возвращает my_dims[dimension]
```

<a id="sym-1831235"></a>

## tbb::detail::d1::blocked_nd_range_impl::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 94 · function

```
bool tbb::detail::d1::blocked_nd_range_impl::empty() const
```

AST · строки 94–98

```
95 Возвращает std::any_of(my_dims.begin(), my_dims.end(), [](const dim_range_type& d) { return d.empty(); })
```

<a id="sym-1831236"></a>

## tbb::detail::d1::blocked_nd_range_impl::empty::__anon0fbfddf40102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 95 · function

```
tbb::detail::d1::blocked_nd_range_impl::empty::__anon0fbfddf40102(const dim_range_type& d)
```

Лямбда AST · строки 95–97

```
95 Захват лямбды — []
96 Возвращает d.empty()
```

<a id="sym-1831237"></a>

## tbb::detail::d1::blocked_nd_range_impl::is_divisible

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 101 · function

```
bool tbb::detail::d1::blocked_nd_range_impl::is_divisible() const
```

AST · строки 101–105

```
102 Возвращает std::any_of(my_dims.begin(), my_dims.end(), [](const dim_range_type& d) { return d.is_divisible(); })
```

<a id="sym-1831238"></a>

## tbb::detail::d1::blocked_nd_range_impl::is_divisible::__anon0fbfddf40202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 102 · function

```
tbb::detail::d1::blocked_nd_range_impl::is_divisible::__anon0fbfddf40202(const dim_range_type& d)
```

Лямбда AST · строки 102–104

```
102 Захват лямбды — []
103 Возвращает d.is_divisible()
```

<a id="sym-1831239"></a>

## tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 107 · function

```
tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl(blocked_nd_range_impl & r,proportional_split proportion)
```

AST · строки 107–109

```
107 Инициализирует — : my_dims(r.my_dims)
108 Вызывает do_split(r, proportion)
```

<a id="sym-1831240"></a>

## tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 111 · function

```
tbb::detail::d1::blocked_nd_range_impl::blocked_nd_range_impl(blocked_nd_range_impl & r,split proportion)
```

AST · строки 111–113

```
111 Инициализирует — : my_dims(r.my_dims)
112 Вызывает do_split(r, proportion)
```

<a id="sym-1831241"></a>

## tbb::detail::d1::blocked_nd_range_impl::do_split

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 122 · function

```
void tbb::detail::d1::blocked_nd_range_impl::do_split(blocked_nd_range_impl & r,split_type proportion)
```

AST · строки 122–139

```
123 Операция — static_assert((std::is_same<split_type, split>::value || std::is_same<split_type, proportional_split>::value), "type of split object is incorrect");
125 Вызывает __TBB_ASSERT(r.is_divisible(), "can't split not divisible range")
127 Объявляет — auto my_it = std::max_element(my_dims.begin(), my_dims.end(), [](const dim_range_type& first, const dim_range_type& second) { return (first.size() * double(second.grainsize()) < second.size() * double(first.grainsize())); });
131 Объявляет — auto r_it = r.my_dims.begin() + (my_it - my_dims.begin());
133 Записывает в my_it->my_begin значение dim_range_type::do_split(*r_it, proportion)
137 Вызывает __TBB_ASSERT(!(my_it->my_begin < r_it->my_end) && !(r_it->my_end < my_it->my_begin), "blocked_range has been split incorrectly")
```

<a id="sym-1831242"></a>

## tbb::detail::d1::blocked_nd_range_impl::do_split::__anon0fbfddf40302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 127 · function

```
tbb::detail::d1::blocked_nd_range_impl::do_split::__anon0fbfddf40302(const dim_range_type& first, const dim_range_type& second)
```

Лямбда AST · строки 127–129

```
127 Захват лямбды — []
128 Возвращает (first.size() * double(second.grainsize()) < second.size() * double(first.grainsize()))
```

<a id="sym-1831243"></a>

## tbb::detail::d1::blocked_nd_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 167 · prototype

```
tbb::detail::d1::blocked_nd_range(blocked_range<Value>,blocked_range<Values>...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831244"></a>

## tbb::detail::d1::blocked_nd_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 172 · prototype

```
tbb::detail::d1::blocked_nd_range(const Value (&)[N],typename blocked_nd_range<Value,N>::size_type=1)
```

Комментарий исходника

```
blocked_nd_range(const value_type (&size)[N], size_type grainsize = 1)
```

<a id="sym-1831245"></a>

## tbb::detail::d1::blocked_nd_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 177 · prototype

```
tbb::detail::d1::blocked_nd_range(blocked_nd_range<Value,N>,oneapi::tbb::split)
```

Комментарий исходника

```
blocked_nd_range(blocked_nd_range<Value, N>&, oneapi::tbb::split)
```

<a id="sym-1831246"></a>

## tbb::detail::d1::blocked_nd_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_nd_range.h, строка 182 · prototype

```
tbb::detail::d1::blocked_nd_range(blocked_nd_range<Value,N>,oneapi::tbb::proportional_split)
```

Комментарий исходника

```
blocked_nd_range(blocked_nd_range<Value, N>&, oneapi::tbb::proportional_split)
```

<a id="sym-1831247"></a>

## tbb::detail::d1::blocked_range::blocked_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 55 · function

```
tbb::detail::d1::blocked_range::blocked_range(Value begin_,Value end_,size_type grainsize_=1)
```

AST · строки 55–59

```
55 Инициализирует — : my_end(end_), my_begin(begin_), my_grainsize(grainsize_)
58 Вызывает __TBB_ASSERT( my_grainsize>0, "grainsize must be positive" )
```

<a id="sym-1831248"></a>

## tbb::detail::d1::blocked_range::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 62 · function

```
const_iterator tbb::detail::d1::blocked_range::begin() const
```

AST · строки 62–62

```
62 Возвращает my_begin
```

<a id="sym-1831249"></a>

## tbb::detail::d1::blocked_range::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 65 · function

```
const_iterator tbb::detail::d1::blocked_range::end() const
```

AST · строки 65–65

```
65 Возвращает my_end
```

<a id="sym-1831250"></a>

## tbb::detail::d1::blocked_range::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 69 · function

```
size_type tbb::detail::d1::blocked_range::size() const
```

AST · строки 69–72

```
70 Вызывает __TBB_ASSERT( !(end()<begin()), "size() unspecified if end()<begin()" )
71 Возвращает size_type(my_end-my_begin)
```

<a id="sym-1831251"></a>

## tbb::detail::d1::blocked_range::grainsize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 75 · function

```
size_type tbb::detail::d1::blocked_range::grainsize() const
```

AST · строки 75–75

```
75 Возвращает my_grainsize
```

<a id="sym-1831252"></a>

## tbb::detail::d1::blocked_range::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 82 · function

```
bool tbb::detail::d1::blocked_range::empty() const
```

AST · строки 82–82

```
82 Возвращает !(my_begin<my_end)
```

<a id="sym-1831253"></a>

## tbb::detail::d1::blocked_range::is_divisible

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 86 · function

```
bool tbb::detail::d1::blocked_range::is_divisible() const
```

AST · строки 86–86

```
86 Возвращает my_grainsize<size()
```

<a id="sym-1831254"></a>

## tbb::detail::d1::blocked_range::blocked_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 91 · function

```
tbb::detail::d1::blocked_range::blocked_range(blocked_range & r,split)
```

AST · строки 91–98

```
91 Инициализирует — : my_end(r.my_end), my_begin(do_split(r, split())), my_grainsize(r.my_grainsize)
97 Вызывает __TBB_ASSERT( !(my_begin < r.my_end) && !(r.my_end < my_begin), "blocked_range has been split incorrectly" )
```

<a id="sym-1831255"></a>

## tbb::detail::d1::blocked_range::blocked_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 103 · function

```
tbb::detail::d1::blocked_range::blocked_range(blocked_range & r,proportional_split & proportion)
```

AST · строки 103–110

```
103 Инициализирует — : my_end(r.my_end), my_begin(do_split(r, proportion)), my_grainsize(r.my_grainsize)
109 Вызывает __TBB_ASSERT( !(my_begin < r.my_end) && !(r.my_end < my_begin), "blocked_range has been split incorrectly" )
```

<a id="sym-1831256"></a>

## tbb::detail::d1::blocked_range::do_split

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 119 · function

```
Value tbb::detail::d1::blocked_range::do_split(blocked_range & r,split)
```

AST · строки 119–125

```
121 Вызывает __TBB_ASSERT( r.is_divisible(), "cannot split blocked_range that is not divisible" )
122 Объявляет — Value middle = r.my_begin + (r.my_end - r.my_begin) / 2u;
123 Записывает в r.my_end значение middle
124 Возвращает middle
```

<a id="sym-1831257"></a>

## tbb::detail::d1::blocked_range::do_split

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range.h, строка 127 · function

```
Value tbb::detail::d1::blocked_range::do_split(blocked_range & r,proportional_split & proportion)
```

AST · строки 127–140

```
129 Вызывает __TBB_ASSERT( r.is_divisible(), "cannot split blocked_range that is not divisible" )
137 Объявляет — size_type right_part = size_type(float(r.size()) * float(proportion.right()) / float(proportion.left() + proportion.right()) + 0.5f);
139 Возвращает r.my_end = Value(r.my_end - right_part)
```

<a id="sym-1831258"></a>

## tbb::detail::d1::blocked_range2d::blocked_range2d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 48 · function

```
tbb::detail::d1::blocked_range2d::blocked_range2d(RowValue row_begin,RowValue row_end,typename row_range_type::size_type row_grainsize,ColValue col_begin,ColValue col_end,typename col_range_type::size_type col_grainsize)
```

AST · строки 48–52

```
49 Инициализирует — : my_rows(row_begin,row_end,row_grainsize), my_cols(col_begin,col_end,col_grainsize)
52 Пустое тело функции.
```

<a id="sym-1831259"></a>

## tbb::detail::d1::blocked_range2d::blocked_range2d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 54 · function

```
tbb::detail::d1::blocked_range2d::blocked_range2d(RowValue row_begin,RowValue row_end,ColValue col_begin,ColValue col_end)
```

AST · строки 54–58

```
55 Инициализирует — : my_rows(row_begin,row_end), my_cols(col_begin,col_end)
58 Пустое тело функции.
```

<a id="sym-1831260"></a>

## tbb::detail::d1::blocked_range2d::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 61 · function

```
bool tbb::detail::d1::blocked_range2d::empty() const
```

AST · строки 61–64

```
63 Возвращает my_rows.empty() || my_cols.empty()
```

<a id="sym-1831261"></a>

## tbb::detail::d1::blocked_range2d::is_divisible

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 67 · function

```
bool tbb::detail::d1::blocked_range2d::is_divisible() const
```

AST · строки 67–69

```
68 Возвращает my_rows.is_divisible() || my_cols.is_divisible()
```

<a id="sym-1831262"></a>

## tbb::detail::d1::blocked_range2d::blocked_range2d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 71 · function

```
tbb::detail::d1::blocked_range2d::blocked_range2d(blocked_range2d & r,split)
```

AST · строки 71–77

```
71 Инициализирует — : my_rows(r.my_rows), my_cols(r.my_cols)
75 Объявляет — split split_obj;
76 Вызывает do_split(r, split_obj)
```

<a id="sym-1831263"></a>

## tbb::detail::d1::blocked_range2d::blocked_range2d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 79 · function

```
tbb::detail::d1::blocked_range2d::blocked_range2d(blocked_range2d & r,proportional_split & proportion)
```

AST · строки 79–84

```
79 Инициализирует — : my_rows(r.my_rows), my_cols(r.my_cols)
83 Вызывает do_split(r, proportion)
```

<a id="sym-1831264"></a>

## tbb::detail::d1::blocked_range2d::rows

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 87 · function

```
const row_range_type & tbb::detail::d1::blocked_range2d::rows() const
```

Границы Ctags · строки 87–87

```
87 Возвращает my_rows
```

<a id="sym-1831265"></a>

## tbb::detail::d1::blocked_range2d::cols

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 90 · function

```
const col_range_type & tbb::detail::d1::blocked_range2d::cols() const
```

Границы Ctags · строки 90–90

```
90 Возвращает my_cols
```

<a id="sym-1831266"></a>

## tbb::detail::d1::blocked_range2d::do_split

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range2d.h, строка 94 · function

```
void tbb::detail::d1::blocked_range2d::do_split(blocked_range2d & r,Split & split_obj)
```

AST · строки 94–100

```
95 Если ( my_rows.size()*double(my_cols.grainsize()) < my_cols.size()*double(my_rows.grainsize()) )
96   Записывает в my_cols.my_begin значение col_range_type::do_split(r.my_cols, split_obj)
97 Иначе
98   Записывает в my_rows.my_begin значение row_range_type::do_split(r.my_rows, split_obj)
```

<a id="sym-1831267"></a>

## tbb::detail::d1::blocked_range3d::blocked_range3d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 51 · function

```
tbb::detail::d1::blocked_range3d::blocked_range3d(PageValue page_begin,PageValue page_end,RowValue row_begin,RowValue row_end,ColValue col_begin,ColValue col_end)
```

AST · строки 51–57

```
53 Инициализирует — : my_pages(page_begin,page_end), my_rows(row_begin,row_end), my_cols(col_begin,col_end)
57 Пустое тело функции.
```

<a id="sym-1831268"></a>

## tbb::detail::d1::blocked_range3d::blocked_range3d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 59 · function

```
tbb::detail::d1::blocked_range3d::blocked_range3d(PageValue page_begin,PageValue page_end,typename page_range_type::size_type page_grainsize,RowValue row_begin,RowValue row_end,typename row_range_type::size_type row_grainsize,ColValue col_begin,ColValue col_end,typename col_range_type::size_type col_grainsize)
```

AST · строки 59–65

```
61 Инициализирует — : my_pages(page_begin,page_end,page_grainsize), my_rows(row_begin,row_end,row_grainsize), my_cols(col_begin,col_end,col_grainsize)
65 Пустое тело функции.
```

<a id="sym-1831269"></a>

## tbb::detail::d1::blocked_range3d::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 68 · function

```
bool tbb::detail::d1::blocked_range3d::empty() const
```

AST · строки 68–71

```
70 Возвращает my_pages.empty() || my_rows.empty() || my_cols.empty()
```

<a id="sym-1831270"></a>

## tbb::detail::d1::blocked_range3d::is_divisible

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 74 · function

```
bool tbb::detail::d1::blocked_range3d::is_divisible() const
```

AST · строки 74–76

```
75 Возвращает my_pages.is_divisible() || my_rows.is_divisible() || my_cols.is_divisible()
```

<a id="sym-1831271"></a>

## tbb::detail::d1::blocked_range3d::blocked_range3d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 78 · function

```
tbb::detail::d1::blocked_range3d::blocked_range3d(blocked_range3d & r,split split_obj)
```

AST · строки 78–84

```
78 Инициализирует — : my_pages(r.my_pages), my_rows(r.my_rows), my_cols(r.my_cols)
83 Вызывает do_split(r, split_obj)
```

<a id="sym-1831272"></a>

## tbb::detail::d1::blocked_range3d::blocked_range3d

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 86 · function

```
tbb::detail::d1::blocked_range3d::blocked_range3d(blocked_range3d & r,proportional_split & proportion)
```

AST · строки 86–92

```
86 Инициализирует — : my_pages(r.my_pages), my_rows(r.my_rows), my_cols(r.my_cols)
91 Вызывает do_split(r, proportion)
```

<a id="sym-1831273"></a>

## tbb::detail::d1::blocked_range3d::pages

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 95 · function

```
const page_range_type & tbb::detail::d1::blocked_range3d::pages() const
```

Границы Ctags · строки 95–95

```
95 Возвращает my_pages
```

<a id="sym-1831274"></a>

## tbb::detail::d1::blocked_range3d::rows

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 98 · function

```
const row_range_type & tbb::detail::d1::blocked_range3d::rows() const
```

Границы Ctags · строки 98–98

```
98 Возвращает my_rows
```

<a id="sym-1831275"></a>

## tbb::detail::d1::blocked_range3d::cols

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 101 · function

```
const col_range_type & tbb::detail::d1::blocked_range3d::cols() const
```

Границы Ctags · строки 101–101

```
101 Возвращает my_cols
```

<a id="sym-1831276"></a>

## tbb::detail::d1::blocked_range3d::do_split

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_range3d.h, строка 105 · function

```
void tbb::detail::d1::blocked_range3d::do_split(blocked_range3d & r,Split & split_obj)
```

AST · строки 105–119

```
106 Если ( my_pages.size()*double(my_rows.grainsize()) < my_rows.size()*double(my_pages.grainsize()) )
107   Если ( my_rows.size()*double(my_cols.grainsize()) < my_cols.size()*double(my_rows.grainsize()) )
108     Записывает в my_cols.my_begin значение col_range_type::do_split(r.my_cols, split_obj)
109   Иначе
110     Записывает в my_rows.my_begin значение row_range_type::do_split(r.my_rows, split_obj)
112 Иначе
113   Если ( my_pages.size()*double(my_cols.grainsize()) < my_cols.size()*double(my_pages.grainsize()) )
114     Записывает в my_cols.my_begin значение col_range_type::do_split(r.my_cols, split_obj)
115   Иначе
116     Записывает в my_pages.my_begin значение page_range_type::do_split(r.my_pages, split_obj)
```

<a id="sym-1831277"></a>

## tbb::detail::d1::blocked_rangeNd_impl::blocked_rangeNd_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 69 · prototype

```
tbb::detail::d1::blocked_rangeNd_impl::blocked_rangeNd_impl()
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1831278"></a>

## tbb::detail::d1::blocked_rangeNd_impl::blocked_rangeNd_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 72 · function

```
tbb::detail::d1::blocked_rangeNd_impl::blocked_rangeNd_impl(const dim_type_helper<Is> &...args)
```

AST · строки 72–72

```
72 Инициализирует — : my_dims{ {args...} }
72 Пустое тело функции.
```

<a id="sym-1831279"></a>

## tbb::detail::d1::blocked_rangeNd_impl::ndims

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 75 · function

```
unsigned int tbb::detail::d1::blocked_rangeNd_impl::ndims()
```

AST · строки 75–75

```
75 Возвращает N
```

<a id="sym-1831280"></a>

## tbb::detail::d1::blocked_rangeNd_impl::dim

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 78 · function

```
const tbb::blocked_range<value_type> & tbb::detail::d1::blocked_rangeNd_impl::dim(unsigned int dimension) const
```

Границы Ctags · строки 78–81

```
79 Вызывает __TBB_ASSERT(dimension < N, "out of bound")
80 Возвращает my_dims[dimension]
```

<a id="sym-1831281"></a>

## tbb::detail::d1::blocked_rangeNd_impl::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 88 · function

```
bool tbb::detail::d1::blocked_rangeNd_impl::empty() const
```

AST · строки 88–92

```
89 Возвращает std::any_of(my_dims.begin(), my_dims.end(), [](const tbb::blocked_range<value_type>& d) { return d.empty(); })
```

<a id="sym-1831282"></a>

## tbb::detail::d1::blocked_rangeNd_impl::empty::__anon5f9834150102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 89 · function

```
tbb::detail::d1::blocked_rangeNd_impl::empty::__anon5f9834150102(const tbb::blocked_range<value_type>& d)
```

Лямбда AST · строки 89–91

```
89 Захват лямбды — []
90 Возвращает d.empty()
```

<a id="sym-1831283"></a>

## tbb::detail::d1::blocked_rangeNd_impl::is_divisible

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 95 · function

```
bool tbb::detail::d1::blocked_rangeNd_impl::is_divisible() const
```

AST · строки 95–99

```
96 Возвращает std::any_of(my_dims.begin(), my_dims.end(), [](const tbb::blocked_range<value_type>& d) { return d.is_divisible(); })
```

<a id="sym-1831284"></a>

## tbb::detail::d1::blocked_rangeNd_impl::is_divisible::__anon5f9834150202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 96 · function

```
tbb::detail::d1::blocked_rangeNd_impl::is_divisible::__anon5f9834150202(const tbb::blocked_range<value_type>& d)
```

Лямбда AST · строки 96–98

```
96 Захват лямбды — []
97 Возвращает d.is_divisible()
```

<a id="sym-1831285"></a>

## tbb::detail::d1::blocked_rangeNd_impl::blocked_rangeNd_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 101 · function

```
tbb::detail::d1::blocked_rangeNd_impl::blocked_rangeNd_impl(blocked_rangeNd_impl & r,proportional_split proportion)
```

AST · строки 101–103

```
101 Инициализирует — : my_dims(r.my_dims)
102 Вызывает do_split(r, proportion)
```

<a id="sym-1831286"></a>

## tbb::detail::d1::blocked_rangeNd_impl::blocked_rangeNd_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 105 · function

```
tbb::detail::d1::blocked_rangeNd_impl::blocked_rangeNd_impl(blocked_rangeNd_impl & r,split proportion)
```

AST · строки 105–107

```
105 Инициализирует — : my_dims(r.my_dims)
106 Вызывает do_split(r, proportion)
```

<a id="sym-1831287"></a>

## tbb::detail::d1::blocked_rangeNd_impl::do_split

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 116 · function

```
void tbb::detail::d1::blocked_rangeNd_impl::do_split(blocked_rangeNd_impl & r,split_type proportion)
```

AST · строки 116–132

```
117 Операция — static_assert((std::is_same<split_type, split>::value || std::is_same<split_type, proportional_split>::value), "type of split object is incorrect");
118 Вызывает __TBB_ASSERT(r.is_divisible(), "can't split not divisible range")
120 Объявляет — auto my_it = std::max_element(my_dims.begin(), my_dims.end(), [](const tbb::blocked_range<value_type>& first, const tbb::blocked_range<value_type>& second) { return (first.size() * second.grainsize() < second.size() * first.grainsize()); });
124 Объявляет — auto r_it = r.my_dims.begin() + (my_it - my_dims.begin());
126 Записывает в my_it->my_begin значение tbb::blocked_range<value_type>::do_split(*r_it, proportion)
130 Вызывает __TBB_ASSERT(!(my_it->my_begin < r_it->my_end) && !(r_it->my_end < my_it->my_begin), "blocked_range has been split incorrectly")
```

<a id="sym-1831288"></a>

## tbb::detail::d1::blocked_rangeNd_impl::do_split::__anon5f9834150302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/blocked_rangeNd.h, строка 120 · function

```
tbb::detail::d1::blocked_rangeNd_impl::do_split::__anon5f9834150302(const tbb::blocked_range<value_type>& first, const tbb::blocked_range<value_type>& second)
```

Лямбда AST · строки 120–122

```
120 Захват лямбды — []
121 Возвращает (first.size() * second.grainsize() < second.size() * first.grainsize())
```

<a id="sym-1831289"></a>

## tbb::detail::r1::cache_aligned_allocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 33 · prototype

```
TBB_EXPORT void * __TBB_EXPORTED_FUNC tbb::detail::r1::cache_aligned_allocate(std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831290"></a>

## tbb::detail::r1::cache_aligned_deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 34 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::cache_aligned_deallocate(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831291"></a>

## tbb::detail::r1::cache_line_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 35 · prototype

```
TBB_EXPORT std::size_t __TBB_EXPORTED_FUNC tbb::detail::r1::cache_line_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1831292"></a>

## tbb::detail::d1::cache_aligned_allocator::cache_aligned_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 49 · prototype

```
tbb::detail::d1::cache_aligned_allocator::cache_aligned_allocator()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831293"></a>

## tbb::detail::d1::cache_aligned_allocator::cache_aligned_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 50 · function

```
tbb::detail::d1::cache_aligned_allocator::cache_aligned_allocator(const cache_aligned_allocator<U> &)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1831294"></a>

## tbb::detail::d1::cache_aligned_allocator::allocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 53 · function

```
__TBB_nodiscard T * tbb::detail::d1::cache_aligned_allocator::allocate(std::size_t n)
```

AST · строки 53–55

```
54 Возвращает static_cast<T*>(r1::cache_aligned_allocate(n * sizeof(value_type)))
```

<a id="sym-1831295"></a>

## tbb::detail::d1::cache_aligned_allocator::deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 58 · function

```
void tbb::detail::d1::cache_aligned_allocator::deallocate(T * p,std::size_t)
```

Передаёт управление r1::cache_aligned_deallocate с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает r1::cache_aligned_deallocate(p)
```

<a id="sym-1831296"></a>

## tbb::detail::d1::cache_aligned_allocator::max_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 63 · function

```
std::size_t tbb::detail::d1::cache_aligned_allocator::max_size() const
```

AST · строки 63–65

```
64 Возвращает (~std::size_t(0) - r1::cache_line_size()) / sizeof(value_type)
```

<a id="sym-1831297"></a>

## tbb::detail::d1::cache_aligned_allocator::construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 78 · function

```
void tbb::detail::d1::cache_aligned_allocator::construct(U * p,Args &&...args)
```

AST · строки 78–79

```
79 Операция — ::new (p) U(std::forward<Args>(args)...)
```

<a id="sym-1831298"></a>

## tbb::detail::d1::cache_aligned_allocator::destroy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 80 · function

```
void tbb::detail::d1::cache_aligned_allocator::destroy(pointer p)
```

AST · строки 80–80

```
80 Вызывает p->~value_type()
```

<a id="sym-1831299"></a>

## tbb::detail::d1::cache_aligned_allocator::address

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 81 · function

```
pointer tbb::detail::d1::cache_aligned_allocator::address(reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 81–81

```
81 Возвращает &x
```

<a id="sym-1831300"></a>

## tbb::detail::d1::cache_aligned_allocator::address

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 82 · function

```
const_pointer tbb::detail::d1::cache_aligned_allocator::address(const_reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 82–82

```
82 Возвращает &x
```

<a id="sym-1831301"></a>

## tbb::detail::d1::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 100 · function

```
bool tbb::detail::d1::operator ==(const cache_aligned_allocator<T> &,const cache_aligned_allocator<U> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-1831302"></a>

## tbb::detail::d1::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 104 · function

```
bool tbb::detail::d1::operator !=(const cache_aligned_allocator<T> &,const cache_aligned_allocator<U> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-1831303"></a>

## tbb::detail::d1::cache_aligned_resource::cache_aligned_resource

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 112 · function

```
tbb::detail::d1::cache_aligned_resource::cache_aligned_resource()
```

AST · строки 112–112

```
112 Инициализирует — : cache_aligned_resource(std::pmr::get_default_resource())
112 Пустое тело функции.
```

<a id="sym-1831304"></a>

## tbb::detail::d1::cache_aligned_resource::cache_aligned_resource

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 113 · function

```
tbb::detail::d1::cache_aligned_resource::cache_aligned_resource(std::pmr::memory_resource * upstream)
```

AST · строки 113–113

```
113 Инициализирует — : m_upstream(upstream)
113 Пустое тело функции.
```

<a id="sym-1831305"></a>

## tbb::detail::d1::cache_aligned_resource::upstream_resource

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 115 · function

```
std::pmr::memory_resource * tbb::detail::d1::cache_aligned_resource::upstream_resource() const
```

AST · строки 115–117

```
116 Возвращает m_upstream
```

<a id="sym-1831306"></a>

## tbb::detail::d1::cache_aligned_resource::do_allocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 121 · function

```
void * tbb::detail::d1::cache_aligned_resource::do_allocate(std::size_t bytes,std::size_t alignment)
```

AST · строки 121–136

```
123 Объявляет — std::size_t cache_line_alignment = correct_alignment(alignment);
124 Объявляет — std::size_t space = correct_size(bytes) + cache_line_alignment;
125 Объявляет — std::uintptr_t base = reinterpret_cast<std::uintptr_t>(m_upstream->allocate(space));
126 Вызывает __TBB_ASSERT(base != 0, "Upstream resource returned nullptr.")
129 Объявляет — std::uintptr_t result = (base + cache_line_alignment) & ~(cache_line_alignment - 1);
130 Вызывает __TBB_ASSERT((result - base) >= sizeof(std::uintptr_t), "Can`t store a base pointer to the header")
131 Вызывает __TBB_ASSERT(space - (result - base) >= bytes, "Not enough space for the storage")
134 Записывает в (reinterpret_cast<std::uintptr_t*>(result))[-1] значение base
135 Возвращает reinterpret_cast<void*>(result)
```

<a id="sym-1831307"></a>

## tbb::detail::d1::cache_aligned_resource::do_deallocate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 138 · function

```
void tbb::detail::d1::cache_aligned_resource::do_deallocate(void * ptr,std::size_t bytes,std::size_t alignment)
```

AST · строки 138–144

```
139 Если (ptr)
141   Объявляет — std::uintptr_t base = (reinterpret_cast<std::uintptr_t*>(ptr))[-1];
142   Вызывает m_upstream->deallocate(reinterpret_cast<void*>(base), correct_size(bytes) + correct_alignment(alignment))
```

<a id="sym-1831308"></a>

## tbb::detail::d1::cache_aligned_resource::do_is_equal

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 146 · function

```
bool tbb::detail::d1::cache_aligned_resource::do_is_equal(const std::pmr::memory_resource & other) const
```

AST · строки 146–154

```
147 Если (this == &other)
147   Возвращает true
148 Ветка препроцессора — #if __TBB_USE_OPTIONAL_RTTI
149   Объявляет — const cache_aligned_resource* other_res = dynamic_cast<const cache_aligned_resource*>(&other);
150   Возвращает other_res && (upstream_resource() == other_res->upstream_resource())
151   Ветка препроцессора — #else
152     Возвращает false
```

<a id="sym-1831309"></a>

## tbb::detail::d1::cache_aligned_resource::correct_alignment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 156 · function

```
std::size_t tbb::detail::d1::cache_aligned_resource::correct_alignment(std::size_t alignment)
```

AST · строки 156–164

```
157 Вызывает __TBB_ASSERT(tbb::detail::is_power_of_two(alignment), "Alignment is not a power of 2")
158 Ветка препроцессора — #if __TBB_CPP17_HW_INTERFERENCE_SIZE_PRESENT
159   Объявляет — std::size_t cache_line_size = std::hardware_destructive_interference_size;
160   Ветка препроцессора — #else
161     Объявляет — std::size_t cache_line_size = r1::cache_line_size();
163 Возвращает alignment < cache_line_size ? cache_line_size : alignment
```

<a id="sym-1831310"></a>

## tbb::detail::d1::cache_aligned_resource::correct_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/cache_aligned_allocator.h, строка 166 · function

```
std::size_t tbb::detail::d1::cache_aligned_resource::correct_size(std::size_t bytes)
```

AST · строки 166–170

```
169 Возвращает bytes < sizeof(std::uintptr_t) ? sizeof(std::uintptr_t) : bytes
```

<a id="sym-1831311"></a>

## tbb::detail::d1::collaborative_call_stack_task::finalize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 40 · function

```
void tbb::detail::d1::collaborative_call_stack_task::finalize()
```

Передаёт управление m_wait_ctx.release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–42

```
41 Вызывает m_wait_ctx.release()
```

<a id="sym-1831312"></a>

## tbb::detail::d1::collaborative_call_stack_task::execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 43 · function

```
task * tbb::detail::d1::collaborative_call_stack_task::execute(d1::execution_data &)
```

AST · строки 43–47

```
44 Объявляет — task* res = d2::task_ptr_or_nullptr(m_func);
45 Вызывает finalize()
46 Возвращает res
```

<a id="sym-1831313"></a>

## tbb::detail::d1::collaborative_call_stack_task::cancel

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 48 · function

```
task * tbb::detail::d1::collaborative_call_stack_task::cancel(d1::execution_data &)
```

AST · строки 48–51

```
49 Вызывает finalize()
50 Возвращает nullptr
```

<a id="sym-1831314"></a>

## tbb::detail::d1::collaborative_call_stack_task::collaborative_call_stack_task

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 53 · function

```
tbb::detail::d1::collaborative_call_stack_task::collaborative_call_stack_task(const F & f,wait_context & wctx)
```

AST · строки 53–53

```
53 Инициализирует — : m_func(f), m_wait_ctx(wctx)
53 Пустое тело функции.
```

<a id="sym-1831315"></a>

## tbb::detail::d1::collaborative_once_runner::isolated_execute

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 75 · function

```
void tbb::detail::d1::collaborative_once_runner::isolated_execute(Fn f)
```

AST · строки 75–85

```
76 Объявляет — auto func = [f] { f(); // delegate_base requires bool returning functor while isolate_within_arena ignores the result return true; };
82 Объявляет — delegated_function<decltype(func)> delegate(func);
84 Вызывает r1::isolate_within_arena(delegate, reinterpret_cast<std::intptr_t>(this))
```

<a id="sym-1831316"></a>

## tbb::detail::d1::collaborative_once_runner::isolated_execute::__anondd523f890202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 76 · function

```
tbb::detail::d1::collaborative_once_runner::isolated_execute::__anondd523f890202
```

Лямбда AST · строки 76–80

```
76 Захват лямбды — [f]
77 Вызывает f()
79 Возвращает true
```

<a id="sym-1831317"></a>

## tbb::detail::d1::collaborative_once_runner::lifetime_guard::lifetime_guard

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 91 · function

```
tbb::detail::d1::collaborative_once_runner::lifetime_guard::lifetime_guard(collaborative_once_runner & r)
```

AST · строки 91–93

```
91 Инициализирует — : m_runner(r)
92 Операция — m_runner.m_ref_count++
```

<a id="sym-1831318"></a>

## tbb::detail::d1::collaborative_once_runner::lifetime_guard::~lifetime_guard

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 94 · function

```
tbb::detail::d1::collaborative_once_runner::lifetime_guard::~lifetime_guard()
```

AST · строки 94–96

```
95 Операция — m_runner.m_ref_count--
```

<a id="sym-1831319"></a>

## tbb::detail::d1::collaborative_once_runner::collaborative_once_runner

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 99 · function

```
tbb::detail::d1::collaborative_once_runner::collaborative_once_runner()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1831320"></a>

## tbb::detail::d1::collaborative_once_runner::~collaborative_once_runner

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 101 · function

```
tbb::detail::d1::collaborative_once_runner::~collaborative_once_runner()
```

AST · строки 101–106

```
102 Вызывает spin_wait_until_eq(m_ref_count, 0, std::memory_order_acquire)
103 Если (m_is_ready.load(std::memory_order_relaxed))
104   Вызывает m_storage.~storage_t()
```

<a id="sym-1831321"></a>

## tbb::detail::d1::collaborative_once_runner::to_bits

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 108 · function

```
std::uintptr_t tbb::detail::d1::collaborative_once_runner::to_bits()
```

AST · строки 108–110

```
109 Возвращает reinterpret_cast<std::uintptr_t>(this)
```

<a id="sym-1831322"></a>

## tbb::detail::d1::collaborative_once_runner::from_bits

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 112 · function

```
collaborative_once_runner * tbb::detail::d1::collaborative_once_runner::from_bits(std::uintptr_t bits)
```

AST · строки 112–115

```
113 Вызывает __TBB_ASSERT( (bits & collaborative_once_references_mask) == 0, "invalid pointer, last log2(max_nfs_size) bits must be zero" )
114 Возвращает reinterpret_cast<collaborative_once_runner*>(bits)
```

<a id="sym-1831323"></a>

## tbb::detail::d1::collaborative_once_runner::run_once

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 118 · function

```
void tbb::detail::d1::collaborative_once_runner::run_once(F && f)
```

AST · строки 118–135

```
119 Вызывает __TBB_ASSERT(!m_is_ready.load(std::memory_order_relaxed), "storage with task_arena and wait_context is already initialized")
121 Операция — new(&m_storage) storage_t()
122 Вызывает m_storage.m_arena.execute([&] { isolated_execute([&] { task_group_context context{ task_group_context::bound, task_group_context::default_traits | task_group_context::concurrent_wait }; collaborative_call_stack_task<F> t{ std::forward<F>(f), m_storage.m_wait_context }; // Set the ready flag after entering the execute body to prevent // moonlighting threads from occupying all slots inside the arena. m_is_ready.store(true, std::memory_order_release); execute_and_wait(t, context, m_storage.m_wait_context, context); }); })
```

<a id="sym-1831324"></a>

## tbb::detail::d1::collaborative_once_runner::run_once::__anondd523f890302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 122 · function

```
tbb::detail::d1::collaborative_once_runner::run_once::__anondd523f890302
```

Лямбда AST · строки 122–134

```
122 Захват лямбды — [&]
123 Вызывает isolated_execute([&] { task_group_context context{ task_group_context::bound, task_group_context::default_traits | task_group_context::concurrent_wait }; collaborative_call_stack_task<F> t{ std::forward<F>(f), m_storage.m_wait_context }; // Set the ready flag after entering the execute body to prevent // moonlighting threads from occupying all slots inside the arena. m_is_ready.store(true, std::memory_order_release); execute_and_wait(t, context, m_storage.m_wait_context, context); })
```

<a id="sym-1831325"></a>

## tbb::detail::d1::collaborative_once_runner::run_once::__anondd523f890302::__anondd523f890402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 123 · function

```
tbb::detail::d1::collaborative_once_runner::run_once::__anondd523f890302::__anondd523f890402
```

Лямбда AST · строки 123–133

```
123 Захват лямбды — [&]
124 Объявляет — task_group_context context{ task_group_context::bound, task_group_context::default_traits | task_group_context::concurrent_wait };
127 Объявляет — collaborative_call_stack_task<F> t{ std::forward<F>(f), m_storage.m_wait_context };
131 Вызывает m_is_ready.store(true, std::memory_order_release)
132 Вызывает execute_and_wait(t, context, m_storage.m_wait_context, context)
```

<a id="sym-1831326"></a>

## tbb::detail::d1::collaborative_once_runner::assist

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 137 · function

```
void tbb::detail::d1::collaborative_once_runner::assist()
```

AST · строки 137–148

```
139 Вызывает spin_wait_while_eq(m_is_ready, false)
140 Вызывает m_storage.m_arena.execute([&] { isolated_execute([&] { // We do not want to get an exception from user functor on moonlighting threads. // The exception is handled with the winner thread task_group_context stub_context; wait(m_storage.m_wait_context, stub_context); }); })
```

<a id="sym-1831327"></a>

## tbb::detail::d1::collaborative_once_runner::assist::__anondd523f890502

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 140 · function

```
tbb::detail::d1::collaborative_once_runner::assist::__anondd523f890502
```

Лямбда AST · строки 140–147

```
140 Захват лямбды — [&]
141 Вызывает isolated_execute([&] { // We do not want to get an exception from user functor on moonlighting threads. // The exception is handled with the winner thread task_group_context stub_context; wait(m_storage.m_wait_context, stub_context); })
```

<a id="sym-1831328"></a>

## tbb::detail::d1::collaborative_once_runner::assist::__anondd523f890502::__anondd523f890602

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 141 · function

```
tbb::detail::d1::collaborative_once_runner::assist::__anondd523f890502::__anondd523f890602
```

Лямбда AST · строки 141–146

```
141 Захват лямбды — [&]
144 Объявляет — task_group_context stub_context;
145 Вызывает wait(m_storage.m_wait_context, stub_context)
```

<a id="sym-1831329"></a>

## tbb::detail::d1::collaborative_once_flag::set_completion_state

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 165 · function

```
void tbb::detail::d1::collaborative_once_flag::set_completion_state(std::uintptr_t runner_bits,std::uintptr_t desired)
```

AST · строки 165–174

```
166 Объявляет — std::uintptr_t expected = runner_bits;
167 Тело цикла — do
168   Записывает в expected значение runner_bits
172   Вызывает spin_wait_until_eq(m_state, expected)
167 Условие продолжения — (!m_state.compare_exchange_strong(expected, desired))
```

<a id="sym-1831330"></a>

## tbb::detail::d1::collaborative_once_flag::do_collaborative_call_once

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 177 · function

```
void tbb::detail::d1::collaborative_once_flag::do_collaborative_call_once(Fn && f)
```

AST · строки 177–217

```
178 Объявляет — std::uintptr_t expected = m_state.load(std::memory_order_acquire);
179 Объявляет — collaborative_once_runner runner;
181 Тело цикла — do
182   Если (expected == state::uninitialized && m_state.compare_exchange_strong(expected, runner.to_bits()))
184     Вызывает runner.run_once([&] { try_call([&] { std::forward<Fn>(f)(); }).on_exception([&] { // Reset the state to uninitialized to allow other threads to try initialization again set_completion_state(runner.to_bits(), state::uninitialized); }); // We successfully executed functor set_completion_state(runner.to_bits(), state::done); })
194     Выходит из ближайшего цикла или switch — break;
195   Иначе
199     Тело цикла — do
200       Объявляет — auto max_value = expected | collaborative_once_references_mask;
201       Записывает в expected значение spin_wait_while_eq(m_state, max_value)
199     Условие продолжения — (expected > state::done && !m_state.compare_exchange_strong(expected, expected + 1))
205     Если (auto shared_runner = collaborative_once_runner::from_bits(expected & ~collaborative_once_references_mask))
206       Объявляет — collaborative_once_runner::lifetime_guard guard{*shared_runner};
207       Вызывает m_state.fetch_sub(1)
211       Вызывает shared_runner->assist()
214   Вызывает __TBB_ASSERT(m_state.load(std::memory_order_relaxed) != state::dead, "collaborative_once_flag has been prematurely destroyed")
181 Условие продолжения — (expected != state::done)
```

<a id="sym-1831331"></a>

## tbb::detail::d1::collaborative_once_flag::do_collaborative_call_once::__anondd523f890702

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 184 · function

```
tbb::detail::d1::collaborative_once_flag::do_collaborative_call_once::__anondd523f890702
```

Лямбда AST · строки 184–193

```
184 Захват лямбды — [&]
185 Вызывает try_call([&] { std::forward<Fn>(f)(); }).on_exception([&] { // Reset the state to uninitialized to allow other threads to try initialization again set_completion_state(runner.to_bits(), state::uninitialized); })
192 Вызывает set_completion_state(runner.to_bits(), state::done)
```

<a id="sym-1831332"></a>

## tbb::detail::d1::collaborative_once_flag::do_collaborative_call_once::__anondd523f890702::__anondd523f890802

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 185 · function

```
tbb::detail::d1::collaborative_once_flag::do_collaborative_call_once::__anondd523f890702::__anondd523f890802
```

Лямбда AST · строки 185–187

```
185 Захват лямбды — [&]
186 Вызывает std::forward<Fn>(f)()
```

<a id="sym-1831333"></a>

## tbb::detail::d1::collaborative_once_flag::do_collaborative_call_once::__anondd523f890702::__anondd523f890902

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 187 · function

```
tbb::detail::d1::collaborative_once_flag::do_collaborative_call_once::__anondd523f890702::__anondd523f890902
```

Лямбда AST · строки 187–190

```
187 Захват лямбды — [&]
189 Вызывает set_completion_state(runner.to_bits(), state::uninitialized)
```

<a id="sym-1831334"></a>

## tbb::detail::d1::collaborative_once_flag::~collaborative_once_flag

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 221 · function

```
tbb::detail::d1::collaborative_once_flag::~collaborative_once_flag()
```

Передаёт управление m_state.store с аргументами state::dead, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 221–223

```
222 Вызывает m_state.store(state::dead, std::memory_order_relaxed)
```

<a id="sym-1831335"></a>

## tbb::detail::d1::collaborative_call_once

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 229 · function

```
void tbb::detail::d1::collaborative_call_once(collaborative_once_flag & flag,Fn && fn,Args &&...args)
```

AST · строки 229–243

```
230 Вызывает __TBB_ASSERT(flag.m_state.load(std::memory_order_relaxed) != collaborative_once_flag::dead, "collaborative_once_flag has been prematurely destroyed")
232 Если (flag.m_state.load(std::memory_order_acquire) != collaborative_once_flag::done)
233   Ветка препроцессора — #if __TBB_GCC_PARAMETER_PACK_IN_LAMBDAS_BROKEN
236     Объявляет — auto stored_pack = save_pack(std::forward<Args>(args)...);
237     Объявляет — auto func = [&] { call(std::forward<Fn>(fn), std::move(stored_pack)); };
238     Ветка препроцессора — #else
239       Объявляет — auto func = [&] { fn(std::forward<Args>(args)...); };
241   Вызывает flag.do_collaborative_call_once(func)
```

<a id="sym-1831336"></a>

## tbb::detail::d1::collaborative_call_once::__anondd523f890a02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/collaborative_call_once.h, строка 237 · function

```
tbb::detail::d1::collaborative_call_once::__anondd523f890a02
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [&]
237 Вызывает call(std::forward<Fn>(fn), std::move(stored_pack))
```

<a id="sym-1831337"></a>

## tbb::detail::d1::combinable::combinable

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/combinable.h, строка 39 · prototype

```
tbb::detail::d1::combinable::combinable()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831338"></a>

## tbb::detail::d1::combinable::combinable

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/combinable.h, строка 42 · function

```
tbb::detail::d1::combinable::combinable(Finit _finit)
```

AST · строки 42–42

```
42 Инициализирует — : my_ets(_finit)
42 Пустое тело функции.
```

<a id="sym-1831339"></a>

## tbb::detail::d1::combinable::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/combinable.h, строка 44 · function

```
void tbb::detail::d1::combinable::clear()
```

Передаёт управление my_ets.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает my_ets.clear()
```

<a id="sym-1831340"></a>

## tbb::detail::d1::combinable::local

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/combinable.h, строка 46 · function

```
T & tbb::detail::d1::combinable::local()
```

Возвращает результат my_ets.local без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–46

```
46 Возвращает my_ets.local()
```

<a id="sym-1831341"></a>

## tbb::detail::d1::combinable::local

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/combinable.h, строка 48 · function

```
T & tbb::detail::d1::combinable::local(bool & exists)
```

Возвращает результат my_ets.local с аргументами exists. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает my_ets.local(exists)
```

<a id="sym-1831342"></a>

## tbb::detail::d1::combinable::combine

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/combinable.h, строка 52 · function

```
T tbb::detail::d1::combinable::combine(CombineFunc f_combine)
```

Возвращает результат my_ets.combine с аргументами f_combine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает my_ets.combine(f_combine)
```

<a id="sym-1831343"></a>

## tbb::detail::d1::combinable::combine_each

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/combinable.h, строка 56 · function

```
void tbb::detail::d1::combinable::combine_each(CombineFunc f_combine)
```

Передаёт управление my_ets.combine_each с аргументами f_combine. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает my_ets.combine_each(f_combine)
```

<a id="sym-1831344"></a>

## tbb::detail::d2::rehash_required

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 67 · function

```
bool tbb::detail::d2::rehash_required(hash_map_node_base<MutexType> * node_ptr)
```

AST · строки 67–69

```
68 Возвращает reinterpret_cast<void*>(node_ptr) == rehash_req_flag
```

<a id="sym-1831345"></a>

## tbb::detail::d2::empty_rehashed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 73 · function

```
bool tbb::detail::d2::empty_rehashed(hash_map_node_base<MutexType> * node_ptr)
```

AST · строки 73–75

```
74 Возвращает reinterpret_cast<void*>(node_ptr) == empty_rehashed_flag
```

<a id="sym-1831346"></a>

## tbb::detail::d2::hash_map_base::bucket::bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 92 · function

```
tbb::detail::d2::hash_map_base::bucket::bucket()
```

AST · строки 92–92

```
92 Инициализирует — : node_list(nullptr)
92 Пустое тело функции.
```

<a id="sym-1831347"></a>

## tbb::detail::d2::hash_map_base::bucket::bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 93 · function

```
tbb::detail::d2::hash_map_base::bucket::bucket(node_base * ptr)
```

AST · строки 93–93

```
93 Инициализирует — : node_list(ptr)
93 Пустое тело функции.
```

<a id="sym-1831348"></a>

## tbb::detail::d2::hash_map_base::hash_map_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 117 · function

```
tbb::detail::d2::hash_map_base::hash_map_base(const allocator_type & alloc)
```

AST · строки 117–128

```
117 Инициализирует — : my_allocator(alloc), my_mask(embedded_buckets - 1), my_size(0)
118 Цикл — for (size_type i = 0; i != embedded_buckets; ++i)
119   Вызывает my_embedded_segment[i].node_list.store(nullptr, std::memory_order_relaxed)
122 Цикл — for (size_type segment_index = 0; segment_index < pointers_per_table; ++segment_index)
123   Объявляет — auto argument = segment_index < embedded_block ? my_embedded_segment + segment_base(segment_index) : nullptr;
124   Вызывает my_table[segment_index].store(argument, std::memory_order_relaxed)
127 Вызывает __TBB_ASSERT( embedded_block <= first_block, "The first block number must include embedded blocks")
```

<a id="sym-1831349"></a>

## tbb::detail::d2::hash_map_base::segment_index_of

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 131 · function

```
segment_index_type tbb::detail::d2::hash_map_base::segment_index_of(size_type index)
```

AST · строки 131–133

```
132 Возвращает segment_index_type(tbb::detail::log2( index|1 ))
```

<a id="sym-1831350"></a>

## tbb::detail::d2::hash_map_base::segment_base

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 136 · function

```
segment_index_type tbb::detail::d2::hash_map_base::segment_base(segment_index_type k)
```

AST · строки 136–138

```
137 Возвращает (segment_index_type(1) << k & ~segment_index_type(1))
```

<a id="sym-1831351"></a>

## tbb::detail::d2::hash_map_base::segment_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 141 · function

```
size_type tbb::detail::d2::hash_map_base::segment_size(segment_index_type k)
```

AST · строки 141–143

```
142 Возвращает size_type(1) << k
```

<a id="sym-1831352"></a>

## tbb::detail::d2::hash_map_base::is_valid

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 146 · function

```
bool tbb::detail::d2::hash_map_base::is_valid(void * ptr)
```

AST · строки 146–148

```
147 Возвращает reinterpret_cast<uintptr_t>(ptr) > uintptr_t(63)
```

<a id="sym-1831353"></a>

## tbb::detail::d2::hash_map_base::init_buckets_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 151 · function

```
void tbb::detail::d2::hash_map_base::init_buckets_impl(segment_ptr_type ptr,size_type sz,const Args &...args)
```

AST · строки 151–155

```
152 Цикл — for (size_type i = 0; i < sz; ++i)
153   Вызывает bucket_allocator_traits::construct(my_allocator, ptr + i, args...)
```

<a id="sym-1831354"></a>

## tbb::detail::d2::hash_map_base::init_buckets

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 158 · function

```
void tbb::detail::d2::hash_map_base::init_buckets(segment_ptr_type ptr,size_type sz,bool is_initial)
```

AST · строки 158–164

```
159 Если (is_initial)
160   Вызывает init_buckets_impl(ptr, sz)
161 Иначе
162   Вызывает init_buckets_impl(ptr, sz, reinterpret_cast<node_base*>(rehash_req_flag))
```

<a id="sym-1831355"></a>

## tbb::detail::d2::hash_map_base::add_to_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 167 · function

```
void tbb::detail::d2::hash_map_base::add_to_bucket(bucket * b,node_base * n)
```

AST · строки 167–171

```
168 Вызывает __TBB_ASSERT(!rehash_required(b->node_list.load(std::memory_order_relaxed)), nullptr)
169 Записывает в n->next значение b->node_list.load(std::memory_order_relaxed)
170 Вызывает b->node_list.store(n, std::memory_order_relaxed)
```

<a id="sym-1831356"></a>

## tbb::detail::d2::hash_map_base::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 173 · function

```
const bucket_allocator_type & tbb::detail::d2::hash_map_base::get_allocator() const
```

Границы Ctags · строки 173–175

```
174 Возвращает my_allocator
```

<a id="sym-1831357"></a>

## tbb::detail::d2::hash_map_base::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 177 · function

```
bucket_allocator_type & tbb::detail::d2::hash_map_base::get_allocator()
```

Границы Ctags · строки 177–179

```
178 Возвращает my_allocator
```

<a id="sym-1831358"></a>

## tbb::detail::d2::hash_map_base::enable_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 182 · function

```
void tbb::detail::d2::hash_map_base::enable_segment(segment_index_type k,bool is_initial=false)
```

AST · строки 182–216

```
183 Вызывает __TBB_ASSERT( k, "Zero segment must be embedded" )
184 Объявляет — size_type sz;
185 Вызывает __TBB_ASSERT( !is_valid(my_table[k].load(std::memory_order_relaxed)), "Wrong concurrent assignment")
186 Если (k >= first_block)
187   Записывает в sz значение segment_size(k)
188   Объявляет — segment_ptr_type ptr = nullptr;
189   Вызывает try_call( [&] { ptr = bucket_allocator_traits::allocate(my_allocator, sz); } ).on_exception( [&] { my_table[k].store(nullptr, std::memory_order_relaxed); })
195   Вызывает __TBB_ASSERT(ptr, nullptr)
196   Вызывает init_buckets(ptr, sz, is_initial)
197   Вызывает my_table[k].store(ptr, std::memory_order_release)
198   Обновляет sz операцией <<= с 1
199 Иначе
200   Вызывает __TBB_ASSERT( k == embedded_block, "Wrong segment index" )
201   Записывает в sz значение segment_size(first_block)
202   Объявляет — segment_ptr_type ptr = nullptr;
203   Вызывает try_call( [&] { ptr = bucket_allocator_traits::allocate(my_allocator, sz - embedded_buckets); } ).on_exception( [&] { my_table[k].store(nullptr, std::memory_order_relaxed); })
209   Вызывает __TBB_ASSERT(ptr, nullptr)
210   Вызывает init_buckets(ptr, sz - embedded_buckets, is_initial)
211   Обновляет ptr операцией -= с segment_base(embedded_block)
212   Цикл — for(segment_index_type i = embedded_block; i < first_block; i++) // calc the offsets
213     Вызывает my_table[i].store(ptr + segment_base(i), std::memory_order_release)
215 Вызывает my_mask.store(sz-1, std::memory_order_release)
```

<a id="sym-1831359"></a>

## tbb::detail::d2::hash_map_base::enable_segment::__anon5dde73a60102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 189 · function

```
tbb::detail::d2::hash_map_base::enable_segment::__anon5dde73a60102
```

Лямбда AST · строки 189–191

```
189 Захват лямбды — [&]
190 Записывает в ptr значение bucket_allocator_traits::allocate(my_allocator, sz)
```

<a id="sym-1831360"></a>

## tbb::detail::d2::hash_map_base::enable_segment::__anon5dde73a60202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 191 · function

```
tbb::detail::d2::hash_map_base::enable_segment::__anon5dde73a60202
```

Лямбда AST · строки 191–193

```
191 Захват лямбды — [&]
192 Вызывает my_table[k].store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1831361"></a>

## tbb::detail::d2::hash_map_base::enable_segment::__anon5dde73a60302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 203 · function

```
tbb::detail::d2::hash_map_base::enable_segment::__anon5dde73a60302
```

Лямбда AST · строки 203–205

```
203 Захват лямбды — [&]
204 Записывает в ptr значение bucket_allocator_traits::allocate(my_allocator, sz - embedded_buckets)
```

<a id="sym-1831362"></a>

## tbb::detail::d2::hash_map_base::enable_segment::__anon5dde73a60402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 205 · function

```
tbb::detail::d2::hash_map_base::enable_segment::__anon5dde73a60402
```

Лямбда AST · строки 205–207

```
205 Захват лямбды — [&]
206 Вызывает my_table[k].store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1831363"></a>

## tbb::detail::d2::hash_map_base::delete_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 218 · function

```
void tbb::detail::d2::hash_map_base::delete_segment(segment_index_type s)
```

AST · строки 218–238

```
219 Объявляет — segment_ptr_type buckets_ptr = my_table[s].load(std::memory_order_relaxed);
220 Объявляет — size_type sz = segment_size( s ? s : 1 );
222 Объявляет — size_type deallocate_size = 0;
224 Если (s >= first_block)
225   Записывает в deallocate_size значение sz
226 Иначе
226   Если (s == embedded_block && embedded_block != first_block)
227     Записывает в deallocate_size значение segment_size(first_block) - embedded_buckets
230 Цикл — for (size_type i = 0; i < deallocate_size; ++i)
231   Вызывает bucket_allocator_traits::destroy(my_allocator, buckets_ptr + i)
233 Если (deallocate_size != 0)
234   Вызывает bucket_allocator_traits::deallocate(my_allocator, buckets_ptr, deallocate_size)
237 Если (s >= embedded_block)
237   Вызывает my_table[s].store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1831364"></a>

## tbb::detail::d2::hash_map_base::get_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 241 · function

```
bucket * tbb::detail::d2::hash_map_base::get_bucket(hashcode_type h) const
```

AST · строки 241–247

```
242 Объявляет — segment_index_type s = segment_index_of( h );
243 Обновляет h операцией -= с segment_base(s)
244 Объявляет — segment_ptr_type seg = my_table[s].load(std::memory_order_acquire);
245 Вызывает __TBB_ASSERT( is_valid(seg), "hashcode must be cut by valid mask for allocated segments" )
246 Возвращает &seg[h]
```

<a id="sym-1831365"></a>

## tbb::detail::d2::hash_map_base::mark_rehashed_levels

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 250 · function

```
void tbb::detail::d2::hash_map_base::mark_rehashed_levels(hashcode_type h)
```

AST · строки 250–257

```
251 Объявляет — segment_index_type s = segment_index_of( h );
252 Цикл с условием — while (segment_ptr_type seg = my_table[++s].load(std::memory_order_relaxed))
253   Если (rehash_required(seg[h].node_list.load(std::memory_order_relaxed)))
254     Вызывает seg[h].node_list.store(reinterpret_cast<node_base*>(empty_rehashed_flag), std::memory_order_relaxed)
255     Вызывает mark_rehashed_levels( h + ((hashcode_type)1<<s) )
```

<a id="sym-1831366"></a>

## tbb::detail::d2::hash_map_base::check_mask_race

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 261 · function

```
bool tbb::detail::d2::hash_map_base::check_mask_race(const hashcode_type h,hashcode_type & m) const
```

AST · строки 261–268

```
262 Объявляет — hashcode_type m_now, m_old = m;
263 Записывает в m_now значение my_mask.load(std::memory_order_acquire)
264 Если (m_old != m_now)
265   Возвращает check_rehashing_collision(h, m_old, m = m_now)
267 Возвращает false
```

<a id="sym-1831367"></a>

## tbb::detail::d2::hash_map_base::check_rehashing_collision

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 271 · function

```
bool tbb::detail::d2::hash_map_base::check_rehashing_collision(const hashcode_type h,hashcode_type m_old,hashcode_type m) const
```

AST · строки 271–286

```
272 Вызывает __TBB_ASSERT(m_old != m, nullptr)
273 Если ( (h & m_old) != (h & m) )
276   Цикл — for( ++m_old; !(h & m_old); m_old <<= 1 ) // at maximum few rounds depending on the first block size
277     Операция — ;
278   Записывает в m_old значение (m_old<<1) - 1
279   Вызывает __TBB_ASSERT((m_old&(m_old+1))==0 && m_old <= m, nullptr)
281   Если (!rehash_required(get_bucket(h & m_old)->node_list.load(std::memory_order_acquire)))
282     Возвращает true
285 Возвращает false
```

<a id="sym-1831368"></a>

## tbb::detail::d2::hash_map_base::insert_new_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 289 · function

```
segment_index_type tbb::detail::d2::hash_map_base::insert_new_node(bucket * b,node_base * n,hashcode_type mask)
```

AST · строки 289–303

```
290 Объявляет — size_type sz = ++my_size;
291 Вызывает add_to_bucket( b, n )
293 Если ( sz >= mask )
294   Объявляет — segment_index_type new_seg = tbb::detail::log2( mask+1 );
295   Вызывает __TBB_ASSERT( is_valid(my_table[new_seg-1].load(std::memory_order_relaxed)), "new allocations must not publish new mask until segment has allocated")
296   Объявляет — static const segment_ptr_type is_allocating = segment_ptr_type(2);
297   Объявляет — segment_ptr_type disabled = nullptr;
298   Если (!(my_table[new_seg].load(std::memory_order_acquire)) && my_table[new_seg].compare_exchange_strong(disabled, is_allocating))
300     Возвращает new_seg
302 Возвращает 0
```

<a id="sym-1831369"></a>

## tbb::detail::d2::hash_map_base::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 306 · function

```
void tbb::detail::d2::hash_map_base::reserve(size_type buckets)
```

AST · строки 306–314

```
307 Если ( !buckets-- )
307   Завершает вызов без значения
308 Объявляет — bool is_initial = !my_size.load(std::memory_order_relaxed);
309 Цикл — for (size_type m = my_mask.load(std::memory_order_relaxed); buckets > m; m = my_mask.load(std::memory_order_relaxed))
312   Вызывает enable_segment( segment_index_of( m+1 ), is_initial )
```

<a id="sym-1831370"></a>

## tbb::detail::d2::hash_map_base::internal_swap_content

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 317 · function

```
void tbb::detail::d2::hash_map_base::internal_swap_content(hash_map_base & table)
```

AST · строки 317–334

```
318 Объявляет — using std::swap;
319 Вызывает swap_atomics_relaxed(my_mask, table.my_mask)
320 Вызывает swap_atomics_relaxed(my_size, table.my_size)
322 Цикл — for(size_type i = 0; i < embedded_buckets; i++)
323   Объявляет — auto temp = my_embedded_segment[i].node_list.load(std::memory_order_relaxed);
324   Вызывает my_embedded_segment[i].node_list.store(table.my_embedded_segment[i].node_list.load(std::memory_order_relaxed), std::memory_order_relaxed)
326   Вызывает table.my_embedded_segment[i].node_list.store(temp, std::memory_order_relaxed)
328 Цикл — for(size_type i = embedded_block; i < pointers_per_table; i++)
329   Объявляет — auto temp = my_table[i].load(std::memory_order_relaxed);
330   Вызывает my_table[i].store(table.my_table[i].load(std::memory_order_relaxed), std::memory_order_relaxed)
332   Вызывает table.my_table[i].store(temp, std::memory_order_relaxed)
```

<a id="sym-1831371"></a>

## tbb::detail::d2::hash_map_base::internal_move

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 336 · function

```
void tbb::detail::d2::hash_map_base::internal_move(hash_map_base && other)
```

AST · строки 336–353

```
337 Вызывает my_mask.store(other.my_mask.load(std::memory_order_relaxed), std::memory_order_relaxed)
338 Вызывает other.my_mask.store(embedded_buckets - 1, std::memory_order_relaxed)
340 Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
341 Вызывает other.my_size.store(0, std::memory_order_relaxed)
343 Цикл — for (size_type i = 0; i < embedded_buckets; ++i)
344   Вызывает my_embedded_segment[i].node_list.store(other.my_embedded_segment[i].node_list, std::memory_order_relaxed)
345   Вызывает other.my_embedded_segment[i].node_list.store(nullptr, std::memory_order_relaxed)
348 Цикл — for (size_type i = embedded_block; i < pointers_per_table; ++i)
349   Вызывает my_table[i].store(other.my_table[i].load(std::memory_order_relaxed), std::memory_order_relaxed)
351   Вызывает other.my_table[i].store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1831372"></a>

## tbb::detail::d2::hash_map_iterator::hash_map_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 388 · function

```
tbb::detail::d2::hash_map_iterator::hash_map_iterator()
```

AST · строки 388–388

```
388 Инициализирует — : my_map(), my_index(), my_bucket(), my_node()
388 Пустое тело функции.
```

<a id="sym-1831373"></a>

## tbb::detail::d2::hash_map_iterator::hash_map_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 389 · function

```
tbb::detail::d2::hash_map_iterator::hash_map_iterator(const hash_map_iterator<Container,typename Container::value_type> & other)
```

AST · строки 389–394

```
389 Инициализирует — : my_map(other.my_map), my_index(other.my_index), my_bucket(other.my_bucket), my_node(other.my_node)
394 Пустое тело функции.
```

<a id="sym-1831374"></a>

## tbb::detail::d2::hash_map_iterator::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 396 · function

```
hash_map_iterator & tbb::detail::d2::hash_map_iterator::operator =(const hash_map_iterator<Container,typename Container::value_type> & other)
```

Границы Ctags · строки 396–402

```
397 Записывает в my_map значение other.my_map
398 Записывает в my_index значение other.my_index
399 Записывает в my_bucket значение other.my_bucket
400 Записывает в my_node значение other.my_node
401 Возвращает *this
```

<a id="sym-1831375"></a>

## tbb::detail::d2::hash_map_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 404 · function

```
Value & tbb::detail::d2::hash_map_iterator::operator *() const
```

Границы Ctags · строки 404–407

```
405 Вызывает __TBB_ASSERT( map_base::is_valid(my_node), "iterator uninitialized or at end of container?" )
406 Возвращает my_node->value()
```

<a id="sym-1831376"></a>

## tbb::detail::d2::hash_map_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 409 · function

```
Value * tbb::detail::d2::hash_map_iterator::operator ->() const
```

AST с фрагментами · строки 409–409

```
409 Возвращает &operator*()
```

<a id="sym-1831377"></a>

## tbb::detail::d2::hash_map_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 411 · function

```
hash_map_iterator & tbb::detail::d2::hash_map_iterator::operator ++()
```

Границы Ctags · строки 411–415

```
412 Записывает в my_node значение static_cast<node*>( my_node->next )
413 Если ( !my_node )
413   Вызывает advance_to_next_bucket()
414 Возвращает *this
```

<a id="sym-1831378"></a>

## tbb::detail::d2::hash_map_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 418 · function

```
hash_map_iterator tbb::detail::d2::hash_map_iterator::operator ++(int)
```

AST с фрагментами · строки 418–422

```
419 Объявляет — hash_map_iterator old(*this);
420 Фрагмент с неоднозначным синтаксисом — operator++()
420 Операция — ;
421 Возвращает old
```

<a id="sym-1831379"></a>

## tbb::detail::d2::hash_map_iterator::advance_to_next_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 439 · function

```
void tbb::detail::d2::hash_map_iterator::advance_to_next_bucket()
```

AST · строки 439–456

```
440 Объявляет — size_t k = my_index+1;
441 Вызывает __TBB_ASSERT( my_bucket, "advancing an invalid iterator?")
442 Цикл с условием — while (k <= my_map->my_mask.load(std::memory_order_relaxed))
444   Если ( k&(k-2) )
445     Операция — ++my_bucket
446   Иначе
446     Записывает в my_bucket значение my_map->get_bucket( k )
447   Объявляет — node_base *n = my_bucket->node_list.load(std::memory_order_relaxed);
448   Если ( map_base::is_valid(n) )
449     Записывает в my_node значение static_cast<node*>(n)
450     Записывает в my_index значение k
451     Завершает вызов без значения
453   Операция — ++k
455 Записывает в my_bucket значение nullptr
455 Записывает в my_node значение nullptr
455 Записывает в my_index значение k
```

<a id="sym-1831380"></a>

## tbb::detail::d2::hash_map_iterator::hash_map_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 470 · function

```
tbb::detail::d2::hash_map_iterator::hash_map_iterator(const Container & map,std::size_t index,const bucket * b,node_base * n)
```

AST · строки 470–479

```
470 Инициализирует — : my_map(&map), my_index(index), my_bucket(b), my_node(nullptr)
475 Если ( map_base::is_valid(n) )
476   Записывает в my_node значение static_cast<node*>(n)
477 Иначе
477   Если ( b )
478     Вызывает advance_to_next_bucket()
```

<a id="sym-1831381"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 492 · function

```
bool tbb::detail::d2::operator ==(const hash_map_iterator<Container,T> & i,const hash_map_iterator<Container,U> & j)
```

AST · строки 492–494

```
493 Возвращает i.my_node == j.my_node && i.my_map == j.my_map
```

<a id="sym-1831382"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 497 · function

```
bool tbb::detail::d2::operator !=(const hash_map_iterator<Container,T> & i,const hash_map_iterator<Container,U> & j)
```

AST · строки 497–499

```
498 Возвращает i.my_node != j.my_node || i.my_map != j.my_map
```

<a id="sym-1831383"></a>

## tbb::detail::d2::hash_map_range::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 514 · function

```
bool tbb::detail::d2::hash_map_range::empty() const
```

Результат определяет оператор == для левого операнда my_begin и правого операнда my_end.

AST · строки 514–514

```
514 Возвращает my_begin == my_end
```

<a id="sym-1831384"></a>

## tbb::detail::d2::hash_map_range::is_divisible

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 517 · function

```
bool tbb::detail::d2::hash_map_range::is_divisible() const
```

Результат определяет оператор != для левого операнда my_midpoint и правого операнда my_end.

AST · строки 517–519

```
518 Возвращает my_midpoint != my_end
```

<a id="sym-1831385"></a>

## tbb::detail::d2::hash_map_range::hash_map_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 522 · function

```
tbb::detail::d2::hash_map_range::hash_map_range(hash_map_range & r,split)
```

AST · строки 522–531

```
522 Инициализирует — : my_end(r.my_end), my_grainsize(r.my_grainsize)
526 Записывает в r.my_end значение my_begin = r.my_midpoint
527 Вызывает __TBB_ASSERT( !empty(), "Splitting despite the range is not divisible" )
528 Вызывает __TBB_ASSERT( !r.empty(), "Splitting despite the range is not divisible" )
529 Вызывает set_midpoint()
530 Вызывает r.set_midpoint()
```

<a id="sym-1831386"></a>

## tbb::detail::d2::hash_map_range::hash_map_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 534 · function

```
tbb::detail::d2::hash_map_range::hash_map_range(const map_type & map,size_type grainsize_=1)
```

AST · строки 534–541

```
534 Инициализирует — : my_begin( Iterator( map, 0, map.my_embedded_segment, map.my_embedded_segment->node_list.load(std::memory_order_relaxed) ) ), my_end( Iterator( map, map.my_mask.load(std::memory_order_relaxed) + 1, nullptr, nullptr ) ), my_grainsize( grainsize_ )
539 Вызывает __TBB_ASSERT( grainsize_>0, "grainsize must be positive" )
540 Вызывает set_midpoint()
```

<a id="sym-1831387"></a>

## tbb::detail::d2::hash_map_range::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 543 · function

```
Iterator tbb::detail::d2::hash_map_range::begin() const
```

AST · строки 543–543

```
543 Возвращает my_begin
```

<a id="sym-1831388"></a>

## tbb::detail::d2::hash_map_range::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 544 · function

```
Iterator tbb::detail::d2::hash_map_range::end() const
```

AST · строки 544–544

```
544 Возвращает my_end
```

<a id="sym-1831389"></a>

## tbb::detail::d2::hash_map_range::grainsize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 546 · function

```
size_type tbb::detail::d2::hash_map_range::grainsize() const
```

AST · строки 546–546

```
546 Возвращает my_grainsize
```

<a id="sym-1831390"></a>

## tbb::detail::d2::hash_map_range::set_midpoint

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 554 · prototype

```
void tbb::detail::d2::hash_map_range::set_midpoint() const
```

[Разбор связанной реализации](symbols-1832.md#sym-1831391)

Комментарий исходника

```
Set my_midpoint to point approximately half way between my_begin and my_end.
```

<a id="sym-1831391"></a>

## tbb::detail::d2::hash_map_range::set_midpoint

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 559 · function

```
void tbb::detail::d2::hash_map_range::set_midpoint() const
```

AST · строки 559–575

```
561 Объявляет — size_t m = my_end.my_index-my_begin.my_index;
562 Если ( m > my_grainsize )
563   Записывает в m значение my_begin.my_index + m/2u
564   Объявляет — auto b = my_begin.my_map->get_bucket(m);
565   Записывает в my_midpoint значение Iterator(*my_begin.my_map,m,b,b->node_list.load(std::memory_order_relaxed))
566 Иначе
567   Записывает в my_midpoint значение my_end
569 Вызывает __TBB_ASSERT( my_begin.my_index <= my_midpoint.my_index, "my_begin is after my_midpoint" )
571 Вызывает __TBB_ASSERT( my_midpoint.my_index <= my_end.my_index, "my_midpoint is after my_end" )
573 Вызывает __TBB_ASSERT( my_begin != my_midpoint || my_begin == my_end, "[my_begin, my_midpoint) range should not be empty" )
```

<a id="sym-1831392"></a>

## tbb::detail::d2::concurrent_hash_map::node::node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 649 · function

```
tbb::detail::d2::concurrent_hash_map::node::node()
```

AST · строки 649–649

```
649 Пустое тело функции.
```

<a id="sym-1831393"></a>

## tbb::detail::d2::concurrent_hash_map::node::~node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 650 · function

```
tbb::detail::d2::concurrent_hash_map::node::~node()
```

AST · строки 650–650

```
650 Пустое тело функции.
```

<a id="sym-1831394"></a>

## tbb::detail::d2::concurrent_hash_map::node::storage

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 651 · function

```
pointer tbb::detail::d2::concurrent_hash_map::node::storage()
```

Применяет унарный оператор & к my_value и возвращает результат.

AST · строки 651–651

```
651 Возвращает &my_value
```

<a id="sym-1831395"></a>

## tbb::detail::d2::concurrent_hash_map::node::value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 652 · function

```
value_type & tbb::detail::d2::concurrent_hash_map::node::value()
```

Границы Ctags · строки 652–652

```
652 Возвращает *storage()
```

<a id="sym-1831396"></a>

## tbb::detail::d2::concurrent_hash_map::delete_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 659 · function

```
void tbb::detail::d2::concurrent_hash_map::delete_node(node_base * n)
```

AST · строки 659–664

```
660 Объявляет — node_allocator_type node_allocator(this->get_allocator());
661 Вызывает node_allocator_traits::destroy(node_allocator, static_cast<node*>(n)->storage())
662 Вызывает node_allocator_traits::destroy(node_allocator, static_cast<node*>(n))
663 Вызывает node_allocator_traits::deallocate(node_allocator, static_cast<node*>(n), 1)
```

<a id="sym-1831397"></a>

## tbb::detail::d2::concurrent_hash_map::create_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 667 · function

```
node * tbb::detail::d2::concurrent_hash_map::create_node(bucket_allocator_type & allocator,Args &&...args)
```

AST · строки 667–679

```
668 Объявляет — node_allocator_type node_allocator(allocator);
669 Объявляет — node* node_ptr = node_allocator_traits::allocate(node_allocator, 1);
670 Объявляет — auto guard = make_raii_guard([&] { node_allocator_traits::destroy(node_allocator, node_ptr); node_allocator_traits::deallocate(node_allocator, node_ptr, 1); });
675 Вызывает node_allocator_traits::construct(node_allocator, node_ptr)
676 Вызывает node_allocator_traits::construct(node_allocator, node_ptr->storage(), std::forward<Args>(args)...)
677 Вызывает guard.dismiss()
678 Возвращает node_ptr
```

<a id="sym-1831398"></a>

## tbb::detail::d2::concurrent_hash_map::create_node::__anon5dde73a60602

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 670 · function

```
tbb::detail::d2::concurrent_hash_map::create_node::__anon5dde73a60602
```

Лямбда AST · строки 670–673

```
670 Захват лямбды — [&]
671 Вызывает node_allocator_traits::destroy(node_allocator, node_ptr)
672 Вызывает node_allocator_traits::deallocate(node_allocator, node_ptr, 1)
```

<a id="sym-1831399"></a>

## tbb::detail::d2::concurrent_hash_map::allocate_node_copy_construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 681 · function

```
node * tbb::detail::d2::concurrent_hash_map::allocate_node_copy_construct(bucket_allocator_type & allocator,const Key & key,const T * t)
```

Возвращает результат create_node с аргументами allocator, key, *t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–683

```
682 Возвращает create_node(allocator, key, *t)
```

<a id="sym-1831400"></a>

## tbb::detail::d2::concurrent_hash_map::allocate_node_move_construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 685 · function

```
node * tbb::detail::d2::concurrent_hash_map::allocate_node_move_construct(bucket_allocator_type & allocator,const Key & key,const T * t)
```

AST · строки 685–687

```
686 Возвращает create_node(allocator, key, std::move(*const_cast<T*>(t)))
```

<a id="sym-1831401"></a>

## tbb::detail::d2::concurrent_hash_map::allocate_node_default_construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 690 · function

```
node * tbb::detail::d2::concurrent_hash_map::allocate_node_default_construct(bucket_allocator_type & allocator,const K & key,const T *)
```

AST · строки 690–694

```
692 Возвращает create_node(allocator, std::piecewise_construct, std::forward_as_tuple(key), std::forward_as_tuple())
```

<a id="sym-1831402"></a>

## tbb::detail::d2::concurrent_hash_map::do_not_allocate_node

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 696 · function

```
node * tbb::detail::d2::concurrent_hash_map::do_not_allocate_node(bucket_allocator_type &,const Key &,const T *)
```

AST · строки 696–699

```
697 Вызывает __TBB_ASSERT(false,"this dummy function should not be called")
698 Возвращает nullptr
```

<a id="sym-1831403"></a>

## tbb::detail::d2::concurrent_hash_map::search_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 702 · function

```
node * tbb::detail::d2::concurrent_hash_map::search_bucket(const K & key,bucket * b) const
```

AST · строки 702–708

```
703 Объявляет — node *n = static_cast<node*>( b->node_list.load(std::memory_order_relaxed) );
704 Цикл с условием — while (this->is_valid(n) && !my_hash_compare.equal(key, n->value().first))
705   Записывает в n значение static_cast<node*>( n->next )
706 Вызывает __TBB_ASSERT(!rehash_required(n), "Search can be executed only for rehashed bucket")
707 Возвращает n
```

<a id="sym-1831404"></a>

## tbb::detail::d2::concurrent_hash_map::bucket_accessor::bucket_accessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 714 · function

```
tbb::detail::d2::concurrent_hash_map::bucket_accessor::bucket_accessor(concurrent_hash_map * base,const hashcode_type h,bool writer=false)
```

Передаёт управление acquire с аргументами  base, h, writer . Сам вызов записан как отдельная инструкция.

AST · строки 714–714

```
714 Вызывает acquire( base, h, writer )
```

<a id="sym-1831405"></a>

## tbb::detail::d2::concurrent_hash_map::bucket_accessor::acquire

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 716 · function

```
void tbb::detail::d2::concurrent_hash_map::bucket_accessor::acquire(concurrent_hash_map * base,const hashcode_type h,bool writer=false)
```

AST · строки 716–726

```
717 Записывает в my_b значение base->get_bucket( h )
719 Если (rehash_required(my_b->node_list.load(std::memory_order_acquire)) && bucket::scoped_type::try_acquire( my_b->mutex, /*write=*/true ) )
722   Если (rehash_required(my_b->node_list.load(std::memory_order_relaxed)))
722     Вызывает base->rehash_bucket(my_b, h)
724 Иначе
724   Вызывает bucket::scoped_type::acquire( my_b->mutex, writer )
725 Вызывает __TBB_ASSERT(!rehash_required(my_b->node_list.load(std::memory_order_relaxed)), nullptr)
```

<a id="sym-1831406"></a>

## tbb::detail::d2::concurrent_hash_map::bucket_accessor::operator () 

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 729 · function

```
bucket * tbb::detail::d2::concurrent_hash_map::bucket_accessor::operator () ()
```

AST · строки 729–729

```
729 Возвращает my_b
```

<a id="sym-1831407"></a>

## tbb::detail::d2::concurrent_hash_map::rehash_bucket

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 733 · function

```
void tbb::detail::d2::concurrent_hash_map::rehash_bucket(bucket * b_new,const hashcode_type hash)
```

AST · строки 733–767

```
734 Вызывает __TBB_ASSERT( hash > 1, "The lowermost buckets can't be rehashed" )
735 Вызывает b_new->node_list.store(reinterpret_cast<node_base*>(empty_rehashed_flag), std::memory_order_release)
736 Объявляет — hashcode_type mask = (hashcode_type(1) << tbb::detail::log2(hash)) - 1;
737 Объявляет — bucket_accessor b_old( this, hash & mask );
739 Записывает в mask значение (mask<<1) | 1
740 Вызывает __TBB_ASSERT( (mask&(mask+1))==0 && (hash & mask) == hash, nullptr )
741 Операция — restart: node_base* prev = nullptr;
743 Объявляет — node_base* curr = b_old()->node_list.load(std::memory_order_acquire);
744 Цикл с условием — while (this->is_valid(curr))
745   Объявляет — hashcode_type curr_node_hash = my_hash_compare.hash(static_cast<node*>(curr)->value().first);
747   Если ((curr_node_hash & mask) == hash)
748     Если (!b_old.is_writer())
749       Если (!b_old.upgrade_to_writer())
750         Переходит к метке — goto restart;
753     Объявляет — node_base* next = curr->next;
755     Если (prev == nullptr)
756       Вызывает b_old()->node_list.store(curr->next, std::memory_order_relaxed)
757     Иначе
758       Записывает в prev->next значение curr->next
760     Вызывает this->add_to_bucket(b_new, curr)
761     Записывает в curr значение next
762   Иначе
763     Записывает в prev значение curr
764     Записывает в curr значение curr->next
```

<a id="sym-1831408"></a>

## tbb::detail::d2::concurrent_hash_map::const_accessor::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 788 · function

```
bool tbb::detail::d2::concurrent_hash_map::const_accessor::empty() const
```

Возвращает результат применения оператора ! к my_node.

AST · строки 788–788

```
788 Возвращает !my_node
```

<a id="sym-1831409"></a>

## tbb::detail::d2::concurrent_hash_map::const_accessor::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 791 · function

```
void tbb::detail::d2::concurrent_hash_map::const_accessor::release()
```

AST · строки 791–796

```
792 Если ( my_node )
793   Вызывает node::scoped_type::release()
794   Записывает в my_node значение nullptr
```

<a id="sym-1831410"></a>

## tbb::detail::d2::concurrent_hash_map::const_accessor::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 799 · function

```
const_reference tbb::detail::d2::concurrent_hash_map::const_accessor::operator *() const
```

AST · строки 799–802

```
800 Вызывает __TBB_ASSERT( my_node, "attempt to dereference empty accessor" )
801 Возвращает my_node->value()
```

<a id="sym-1831411"></a>

## tbb::detail::d2::concurrent_hash_map::const_accessor::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 805 · function

```
const_pointer tbb::detail::d2::concurrent_hash_map::const_accessor::operator ->() const
```

AST с фрагментами · строки 805–807

```
806 Возвращает &operator*()
```

<a id="sym-1831412"></a>

## tbb::detail::d2::concurrent_hash_map::const_accessor::const_accessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 810 · function

```
tbb::detail::d2::concurrent_hash_map::const_accessor::const_accessor()
```

AST · строки 810–810

```
810 Инициализирует — : my_node(nullptr), my_hash()
810 Пустое тело функции.
```

<a id="sym-1831413"></a>

## tbb::detail::d2::concurrent_hash_map::const_accessor::~const_accessor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 813 · function

```
tbb::detail::d2::concurrent_hash_map::const_accessor::~const_accessor()
```

Выполняет присваивание my_node из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 813–815

```
814 Записывает в my_node значение nullptr
```

<a id="sym-1831414"></a>

## tbb::detail::d2::concurrent_hash_map::const_accessor::is_writer

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 817 · function

```
bool tbb::detail::d2::concurrent_hash_map::const_accessor::is_writer()
```

Возвращает результат node::scoped_type::is_writer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–817

```
817 Возвращает node::scoped_type::is_writer()
```

<a id="sym-1831415"></a>

## tbb::detail::d2::concurrent_hash_map::accessor::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 829 · function

```
reference tbb::detail::d2::concurrent_hash_map::accessor::operator *() const
```

AST · строки 829–832

```
830 Вызывает __TBB_ASSERT( this->my_node, "attempt to dereference empty accessor" )
831 Возвращает this->my_node->value()
```

<a id="sym-1831416"></a>

## tbb::detail::d2::concurrent_hash_map::accessor::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 835 · function

```
pointer tbb::detail::d2::concurrent_hash_map::accessor::operator ->() const
```

AST с фрагментами · строки 835–837

```
836 Возвращает &operator*()
```

<a id="sym-1831417"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 840 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(const hash_compare_type & compare,const allocator_type & a=allocator_type ())
```

AST · строки 840–843

```
841 Инициализирует — : base_type(a) , my_hash_compare(compare)
843 Пустое тело функции.
```

<a id="sym-1831418"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 845 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map()
```

AST · строки 845–845

```
845 Инициализирует — : concurrent_hash_map(hash_compare_type())
845 Пустое тело функции.
```

<a id="sym-1831419"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 847 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(const allocator_type & a)
```

AST · строки 847–849

```
848 Инициализирует — : concurrent_hash_map(hash_compare_type(), a)
849 Пустое тело функции.
```

<a id="sym-1831420"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 852 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(size_type n,const allocator_type & a=allocator_type ())
```

AST · строки 852–856

```
853 Инициализирует — : concurrent_hash_map(a)
855 Вызывает this->reserve(n)
```

<a id="sym-1831421"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 858 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(size_type n,const hash_compare_type & compare,const allocator_type & a=allocator_type ())
```

AST · строки 858–862

```
859 Инициализирует — : concurrent_hash_map(compare, a)
861 Вызывает this->reserve(n)
```

<a id="sym-1831422"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 865 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(const concurrent_hash_map & table)
```

AST · строки 865–873

```
866 Инициализирует — : concurrent_hash_map(node_allocator_traits::select_on_container_copy_construction(table.get_allocator()))
868 Вызывает try_call( [&] { internal_copy(table); }).on_exception( [&] { this->clear(); })
```

<a id="sym-1831423"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60702

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 868 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60702
```

Лямбда AST · строки 868–870

```
868 Захват лямбды — [&]
869 Вызывает internal_copy(table)
```

<a id="sym-1831424"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60802

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 870 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60802
```

Лямбда AST · строки 870–872

```
870 Захват лямбды — [&]
871 Вызывает this->clear()
```

<a id="sym-1831425"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 875 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(const concurrent_hash_map & table,const allocator_type & a)
```

AST · строки 875–883

```
876 Инициализирует — : concurrent_hash_map(a)
878 Вызывает try_call( [&] { internal_copy(table); }).on_exception( [&] { this->clear(); })
```

<a id="sym-1831426"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60902

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 878 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60902
```

Лямбда AST · строки 878–880

```
878 Захват лямбды — [&]
879 Вызывает internal_copy(table)
```

<a id="sym-1831427"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60a02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 880 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60a02
```

Лямбда AST · строки 880–882

```
880 Захват лямбды — [&]
881 Вызывает this->clear()
```

<a id="sym-1831428"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 886 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(concurrent_hash_map && table)
```

AST · строки 886–890

```
887 Инициализирует — : concurrent_hash_map(std::move(table.get_allocator()))
889 Вызывает this->internal_move(std::move(table))
```

<a id="sym-1831429"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 893 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(concurrent_hash_map && table,const allocator_type & a)
```

AST · строки 893–898

```
894 Инициализирует — : concurrent_hash_map(a)
896 Операция — using is_equal_type = typename node_allocator_traits::is_always_equal;
897 Вызывает internal_move_construct_with_allocator(std::move(table), a, is_equal_type())
```

<a id="sym-1831430"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 902 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(I first,I last,const allocator_type & a=allocator_type ())
```

AST · строки 902–910

```
903 Инициализирует — : concurrent_hash_map(a)
905 Вызывает try_call( [&] { internal_copy(first, last, std::distance(first, last)); }).on_exception( [&] { this->clear(); })
```

<a id="sym-1831431"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60b02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 905 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60b02
```

Лямбда AST · строки 905–907

```
905 Захват лямбды — [&]
906 Вызывает internal_copy(first, last, std::distance(first, last))
```

<a id="sym-1831432"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60c02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 907 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60c02
```

Лямбда AST · строки 907–909

```
907 Захват лямбды — [&]
908 Вызывает this->clear()
```

<a id="sym-1831433"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 913 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(I first,I last,const hash_compare_type & compare,const allocator_type & a=allocator_type ())
```

AST · строки 913–921

```
914 Инициализирует — : concurrent_hash_map(compare, a)
916 Вызывает try_call( [&] { internal_copy(first, last, std::distance(first, last)); }).on_exception( [&] { this->clear(); })
```

<a id="sym-1831434"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60d02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 916 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60d02
```

Лямбда AST · строки 916–918

```
916 Захват лямбды — [&]
917 Вызывает internal_copy(first, last, std::distance(first, last))
```

<a id="sym-1831435"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60e02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 918 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60e02
```

Лямбда AST · строки 918–920

```
918 Захват лямбды — [&]
919 Вызывает this->clear()
```

<a id="sym-1831436"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 923 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(std::initializer_list<value_type> il,const hash_compare_type & compare=hash_compare_type (),const allocator_type & a=allocator_type ())
```

AST · строки 923–931

```
924 Инициализирует — : concurrent_hash_map(compare, a)
926 Вызывает try_call( [&] { internal_copy(il.begin(), il.end(), il.size()); }).on_exception( [&] { this->clear(); })
```

<a id="sym-1831437"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60f02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 926 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a60f02
```

Лямбда AST · строки 926–928

```
926 Захват лямбды — [&]
927 Вызывает internal_copy(il.begin(), il.end(), il.size())
```

<a id="sym-1831438"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a61002

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 928 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map::__anon5dde73a61002
```

Лямбда AST · строки 928–930

```
928 Захват лямбды — [&]
929 Вызывает this->clear()
```

<a id="sym-1831439"></a>

## tbb::detail::d2::concurrent_hash_map::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 933 · function

```
tbb::detail::d2::concurrent_hash_map::concurrent_hash_map(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 933–934

```
934 Инициализирует — : concurrent_hash_map(il, hash_compare_type(), a)
934 Пустое тело функции.
```

<a id="sym-1831440"></a>

## tbb::detail::d2::concurrent_hash_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 937 · function

```
concurrent_hash_map & tbb::detail::d2::concurrent_hash_map::operator =(const concurrent_hash_map & table)
```

Границы Ctags · строки 937–944

```
938 Если ( this != &table )
939   Вызывает clear()
940   Вызывает copy_assign_allocators(this->my_allocator, table.my_allocator)
941   Вызывает internal_copy(table)
943 Возвращает *this
```

<a id="sym-1831441"></a>

## tbb::detail::d2::concurrent_hash_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 947 · function

```
concurrent_hash_map & tbb::detail::d2::concurrent_hash_map::operator =(concurrent_hash_map && table)
```

Границы Ctags · строки 947–955

```
948 Если ( this != &table )
949   Операция — using pocma_type = typename node_allocator_traits::propagate_on_container_move_assignment;
950   Операция — using is_equal_type = typename node_allocator_traits::is_always_equal;
951   Вызывает move_assign_allocators(this->my_allocator, table.my_allocator)
952   Вызывает internal_move_assign(std::move(table), tbb::detail::disjunction<is_equal_type, pocma_type>())
954 Возвращает *this
```

<a id="sym-1831442"></a>

## tbb::detail::d2::concurrent_hash_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 958 · function

```
concurrent_hash_map & tbb::detail::d2::concurrent_hash_map::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 958–962

```
959 Вызывает clear()
960 Вызывает internal_copy(il.begin(), il.end(), il.size())
961 Возвращает *this
```

<a id="sym-1831443"></a>

## tbb::detail::d2::concurrent_hash_map::rehash

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 967 · function

```
void tbb::detail::d2::concurrent_hash_map::rehash(size_type sz=0)
```

AST · строки 967–1010

```
968 Вызывает this->reserve(sz)
969 Объявляет — hashcode_type mask = this->my_mask.load(std::memory_order_relaxed);
970 Объявляет — hashcode_type b = (mask+1)>>1;
971 Вызывает __TBB_ASSERT((b&(b-1))==0, nullptr)
972 Объявляет — bucket *bp = this->get_bucket( b );
973 Цикл — for(; b <= mask; b++, bp++ )
974   Объявляет — node_base *n = bp->node_list.load(std::memory_order_relaxed);
975   Вызывает __TBB_ASSERT( this->is_valid(n) || empty_rehashed(n) || rehash_required(n), "Broken internal structure" )
976   Вызывает __TBB_ASSERT( *reinterpret_cast<intptr_t*>(&bp->mutex) == 0, "concurrent or unexpectedly terminated operation during rehash() execution" )
977   Если (rehash_required(n))
978     Объявляет — hashcode_type h = b;
978     Объявляет — bucket *b_old = bp;
979     Тело цикла — do
980       Вызывает __TBB_ASSERT( h > 1, "The lowermost buckets can't be rehashed" )
981       Объявляет — hashcode_type m = ( hashcode_type(1) << tbb::detail::log2( h ) ) - 1;
982       Записывает в b_old значение this->get_bucket( h &= m )
979     Условие продолжения — ( rehash_required(b_old->node_list.load(std::memory_order_relaxed)) )
985     Вызывает this->mark_rehashed_levels( h )
986     Объявляет — node_base* prev = nullptr;
987     Объявляет — node_base* curr = b_old->node_list.load(std::memory_order_relaxed);
988     Цикл с условием — while (this->is_valid(curr))
989       Объявляет — hashcode_type curr_node_hash = my_hash_compare.hash(static_cast<node*>(curr)->value().first);
991       Если ((curr_node_hash & mask) != h)
992         Объявляет — node_base* next = curr->next;
994         Если (prev == nullptr)
995           Вызывает b_old->node_list.store(curr->next, std::memory_order_relaxed)
996         Иначе
997           Записывает в prev->next значение curr->next
999         Объявляет — bucket *b_new = this->get_bucket(curr_node_hash & mask);
1000         Вызывает __TBB_ASSERT(!rehash_required(b_new->node_list.load(std::memory_order_relaxed)), "hash() function changed for key in table or internal error")
1001         Вызывает this->add_to_bucket(b_new, curr)
1002         Записывает в curr значение next
1003       Иначе
1004         Записывает в prev значение curr
1005         Записывает в curr значение curr->next
```

<a id="sym-1831444"></a>

## tbb::detail::d2::concurrent_hash_map::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1013 · function

```
void tbb::detail::d2::concurrent_hash_map::clear()
```

AST · строки 1013–1034

```
1014 Объявляет — hashcode_type m = this->my_mask.load(std::memory_order_relaxed);
1015 Вызывает __TBB_ASSERT((m&(m+1))==0, "data structure is invalid")
1016 Вызывает this->my_size.store(0, std::memory_order_relaxed)
1017 Объявляет — segment_index_type s = this->segment_index_of( m ) + 1;
1018 Вызывает __TBB_ASSERT( s == this->pointers_per_table || !this->my_table[s].load(std::memory_order_relaxed), "wrong mask or concurrent grow" )
1019 Цикл с условием — while(s != 0)
1020   Операция — s--
1021   Вызывает __TBB_ASSERT(this->is_valid(this->my_table[s].load(std::memory_order_relaxed)), "wrong mask or concurrent grow" )
1022   Объявляет — segment_ptr_type buckets_ptr = this->my_table[s].load(std::memory_order_relaxed);
1023   Объявляет — size_type sz = this->segment_size( s ? s : 1 );
1024   Цикл — for( segment_index_type i = 0; i < sz; i++ )
1025     Цикл — for( node_base *n = buckets_ptr[i].node_list.load(std::memory_order_relaxed); this->is_valid(n); n = buckets_ptr[i].node_list.load(std::memory_order_relaxed) )
1028       Вызывает buckets_ptr[i].node_list.store(n->next, std::memory_order_relaxed)
1029       Вызывает delete_node( n )
1031   Вызывает this->delete_segment(s)
1033 Вызывает this->my_mask.store(this->embedded_buckets - 1, std::memory_order_relaxed)
```

<a id="sym-1831445"></a>

## tbb::detail::d2::concurrent_hash_map::~concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1037 · function

```
tbb::detail::d2::concurrent_hash_map::~concurrent_hash_map()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1037–1037

```
1037 Вызывает clear()
```

<a id="sym-1831446"></a>

## tbb::detail::d2::concurrent_hash_map::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1042 · function

```
range_type tbb::detail::d2::concurrent_hash_map::range(size_type grainsize=1)
```

Возвращает результат range_type с аргументами  *this, grainsize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1044

```
1043 Возвращает range_type( *this, grainsize )
```

<a id="sym-1831447"></a>

## tbb::detail::d2::concurrent_hash_map::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1045 · function

```
const_range_type tbb::detail::d2::concurrent_hash_map::range(size_type grainsize=1) const
```

Возвращает результат const_range_type с аргументами  *this, grainsize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1045–1047

```
1046 Возвращает const_range_type( *this, grainsize )
```

<a id="sym-1831448"></a>

## tbb::detail::d2::concurrent_hash_map::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1052 · function

```
iterator tbb::detail::d2::concurrent_hash_map::begin()
```

AST · строки 1052–1052

```
1052 Возвращает iterator( *this, 0, this->my_embedded_segment, this->my_embedded_segment->node_list.load(std::memory_order_relaxed) )
```

<a id="sym-1831449"></a>

## tbb::detail::d2::concurrent_hash_map::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1053 · function

```
const_iterator tbb::detail::d2::concurrent_hash_map::begin() const
```

AST · строки 1053–1053

```
1053 Возвращает const_iterator( *this, 0, this->my_embedded_segment, this->my_embedded_segment->node_list.load(std::memory_order_relaxed) )
```

<a id="sym-1831450"></a>

## tbb::detail::d2::concurrent_hash_map::cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1054 · function

```
const_iterator tbb::detail::d2::concurrent_hash_map::cbegin() const
```

AST · строки 1054–1054

```
1054 Возвращает const_iterator( *this, 0, this->my_embedded_segment, this->my_embedded_segment->node_list.load(std::memory_order_relaxed) )
```

<a id="sym-1831451"></a>

## tbb::detail::d2::concurrent_hash_map::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1055 · function

```
iterator tbb::detail::d2::concurrent_hash_map::end()
```

Возвращает результат iterator с аргументами  *this, 0, nullptr, nullptr . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1055

```
1055 Возвращает iterator( *this, 0, nullptr, nullptr )
```

<a id="sym-1831452"></a>

## tbb::detail::d2::concurrent_hash_map::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1056 · function

```
const_iterator tbb::detail::d2::concurrent_hash_map::end() const
```

Возвращает результат const_iterator с аргументами  *this, 0, nullptr, nullptr . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1056–1056

```
1056 Возвращает const_iterator( *this, 0, nullptr, nullptr )
```

<a id="sym-1831453"></a>

## tbb::detail::d2::concurrent_hash_map::cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1057 · function

```
const_iterator tbb::detail::d2::concurrent_hash_map::cend() const
```

Возвращает результат const_iterator с аргументами  *this, 0, nullptr, nullptr . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1057

```
1057 Возвращает const_iterator( *this, 0, nullptr, nullptr )
```

<a id="sym-1831454"></a>

## tbb::detail::d2::concurrent_hash_map::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1058 · function

```
std::pair<iterator,iterator> tbb::detail::d2::concurrent_hash_map::equal_range(const Key & key)
```

AST · строки 1058–1058

```
1058 Возвращает internal_equal_range( key, end() )
```

<a id="sym-1831455"></a>

## tbb::detail::d2::concurrent_hash_map::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1059 · function

```
std::pair<const_iterator,const_iterator> tbb::detail::d2::concurrent_hash_map::equal_range(const Key & key) const
```

AST · строки 1059–1059

```
1059 Возвращает internal_equal_range( key, end() )
```

<a id="sym-1831456"></a>

## tbb::detail::d2::concurrent_hash_map::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1063 · function

```
std::enable_if<hash_compare_is_transparent<K>::value,std::pair<iterator,iterator>>::type tbb::detail::d2::concurrent_hash_map::equal_range(const K & key)
```

Границы Ctags · строки 1063–1065

```
1064 Возвращает internal_equal_range(key, end())
```

<a id="sym-1831457"></a>

## tbb::detail::d2::concurrent_hash_map::equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1069 · function

```
std::enable_if<hash_compare_is_transparent<K>::value,std::pair<const_iterator,const_iterator>>::type tbb::detail::d2::concurrent_hash_map::equal_range(const K & key) const
```

Границы Ctags · строки 1069–1071

```
1070 Возвращает internal_equal_range(key, end())
```

<a id="sym-1831458"></a>

## tbb::detail::d2::concurrent_hash_map::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1074 · function

```
size_type tbb::detail::d2::concurrent_hash_map::size() const
```

Возвращает результат this->my_size.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1074

```
1074 Возвращает this->my_size.load(std::memory_order_acquire)
```

<a id="sym-1831459"></a>

## tbb::detail::d2::concurrent_hash_map::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1077 · function

```
__TBB_nodiscard bool tbb::detail::d2::concurrent_hash_map::empty() const
```

AST · строки 1077–1077

```
1077 Возвращает size() == 0
```

<a id="sym-1831460"></a>

## tbb::detail::d2::concurrent_hash_map::max_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1080 · function

```
size_type tbb::detail::d2::concurrent_hash_map::max_size() const
```

AST · строки 1080–1082

```
1081 Возвращает allocator_traits_type::max_size(base_type::get_allocator())
```

<a id="sym-1831461"></a>

## tbb::detail::d2::concurrent_hash_map::bucket_count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1085 · function

```
size_type tbb::detail::d2::concurrent_hash_map::bucket_count() const
```

AST · строки 1085–1085

```
1085 Возвращает this->my_mask.load(std::memory_order_relaxed) + 1
```

<a id="sym-1831462"></a>

## tbb::detail::d2::concurrent_hash_map::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1088 · function

```
allocator_type tbb::detail::d2::concurrent_hash_map::get_allocator() const
```

Возвращает результат base_type::get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1088

```
1088 Возвращает base_type::get_allocator()
```

<a id="sym-1831463"></a>

## tbb::detail::d2::concurrent_hash_map::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1091 · function

```
void tbb::detail::d2::concurrent_hash_map::swap(concurrent_hash_map & table)
```

AST · строки 1091–1096

```
1092 Операция — using pocs_type = typename node_allocator_traits::propagate_on_container_swap;
1093 Операция — using is_equal_type = typename node_allocator_traits::is_always_equal;
1094 Вызывает swap_allocators(this->my_allocator, table.my_allocator)
1095 Вызывает internal_swap(table, tbb::detail::disjunction<pocs_type, is_equal_type>())
```

<a id="sym-1831464"></a>

## tbb::detail::d2::concurrent_hash_map::count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1103 · function

```
size_type tbb::detail::d2::concurrent_hash_map::count(const Key & key) const
```

AST · строки 1103–1105

```
1104 Возвращает const_cast<concurrent_hash_map*>(this)->lookup</*insert*/false>(key, nullptr, nullptr, /*write=*/false, &do_not_allocate_node)
```

<a id="sym-1831465"></a>

## tbb::detail::d2::concurrent_hash_map::count

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1109 · function

```
std::enable_if<hash_compare_is_transparent<K>::value,size_type>::type tbb::detail::d2::concurrent_hash_map::count(const K & key) const
```

Границы Ctags · строки 1109–1111

```
1110 Возвращает const_cast<concurrent_hash_map*>(this)->lookup</*insert*/false>(key, nullptr, nullptr, /*write=*/false, &do_not_allocate_node)
```

<a id="sym-1831466"></a>

## tbb::detail::d2::concurrent_hash_map::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1115 · function

```
bool tbb::detail::d2::concurrent_hash_map::find(const_accessor & result,const Key & key) const
```

AST · строки 1115–1118

```
1116 Вызывает result.release()
1117 Возвращает const_cast<concurrent_hash_map*>(this)->lookup</*insert*/false>(key, nullptr, &result, /*write=*/false, &do_not_allocate_node )
```

<a id="sym-1831467"></a>

## tbb::detail::d2::concurrent_hash_map::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1122 · function

```
bool tbb::detail::d2::concurrent_hash_map::find(accessor & result,const Key & key)
```

AST · строки 1122–1125

```
1123 Вызывает result.release()
1124 Возвращает lookup</*insert*/false>(key, nullptr, &result, /*write=*/true, &do_not_allocate_node)
```

<a id="sym-1831468"></a>

## tbb::detail::d2::concurrent_hash_map::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1129 · function

```
std::enable_if<hash_compare_is_transparent<K>::value,bool>::type tbb::detail::d2::concurrent_hash_map::find(const_accessor & result,const K & key)
```

AST · строки 1129–1132

```
1130 Вызывает result.release()
1131 Возвращает lookup</*insert*/false>(key, nullptr, &result, /*write=*/false, &do_not_allocate_node)
```

<a id="sym-1831469"></a>

## tbb::detail::d2::concurrent_hash_map::find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1136 · function

```
std::enable_if<hash_compare_is_transparent<K>::value,bool>::type tbb::detail::d2::concurrent_hash_map::find(accessor & result,const K & key)
```

AST · строки 1136–1139

```
1137 Вызывает result.release()
1138 Возвращает lookup</*insert*/false>(key, nullptr, &result, /*write=*/true, &do_not_allocate_node)
```

<a id="sym-1831470"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1143 · function

```
bool tbb::detail::d2::concurrent_hash_map::insert(const_accessor & result,const Key & key)
```

AST · строки 1143–1146

```
1144 Вызывает result.release()
1145 Возвращает lookup</*insert*/true>(key, nullptr, &result, /*write=*/false, &allocate_node_default_construct<>)
```

<a id="sym-1831471"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1150 · function

```
bool tbb::detail::d2::concurrent_hash_map::insert(accessor & result,const Key & key)
```

AST · строки 1150–1153

```
1151 Вызывает result.release()
1152 Возвращает lookup</*insert*/true>(key, nullptr, &result, /*write=*/true, &allocate_node_default_construct<>)
```

<a id="sym-1831472"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1158 · function

```
std::enable_if<hash_compare_is_transparent<K>::value && std::is_constructible<key_type,const K &>::value,bool>::type tbb::detail::d2::concurrent_hash_map::insert(const_accessor & result,const K & key)
```

AST · строки 1158–1161

```
1159 Вызывает result.release()
1160 Возвращает lookup</*insert*/true>(key, nullptr, &result, /*write=*/false, &allocate_node_default_construct<K>)
```

<a id="sym-1831473"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1166 · function

```
std::enable_if<hash_compare_is_transparent<K>::value && std::is_constructible<key_type,const K &>::value,bool>::type tbb::detail::d2::concurrent_hash_map::insert(accessor & result,const K & key)
```

AST · строки 1166–1169

```
1167 Вызывает result.release()
1168 Возвращает lookup</*insert*/true>(key, nullptr, &result, /*write=*/true, &allocate_node_default_construct<K>)
```

<a id="sym-1831474"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1173 · function

```
bool tbb::detail::d2::concurrent_hash_map::insert(const_accessor & result,const value_type & value)
```

AST · строки 1173–1176

```
1174 Вызывает result.release()
1175 Возвращает lookup</*insert*/true>(value.first, &value.second, &result, /*write=*/false, &allocate_node_copy_construct)
```

<a id="sym-1831475"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1180 · function

```
bool tbb::detail::d2::concurrent_hash_map::insert(accessor & result,const value_type & value)
```

AST · строки 1180–1183

```
1181 Вызывает result.release()
1182 Возвращает lookup</*insert*/true>(value.first, &value.second, &result, /*write=*/true, &allocate_node_copy_construct)
```

<a id="sym-1831476"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1187 · function

```
bool tbb::detail::d2::concurrent_hash_map::insert(const value_type & value)
```

AST · строки 1187–1189

```
1188 Возвращает lookup</*insert*/true>(value.first, &value.second, nullptr, /*write=*/false, &allocate_node_copy_construct)
```

<a id="sym-1831477"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1193 · function

```
bool tbb::detail::d2::concurrent_hash_map::insert(const_accessor & result,value_type && value)
```

AST · строки 1193–1195

```
1194 Возвращает generic_move_insert(result, std::move(value))
```

<a id="sym-1831478"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1199 · function

```
bool tbb::detail::d2::concurrent_hash_map::insert(accessor & result,value_type && value)
```

AST · строки 1199–1201

```
1200 Возвращает generic_move_insert(result, std::move(value))
```

<a id="sym-1831479"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1205 · function

```
bool tbb::detail::d2::concurrent_hash_map::insert(value_type && value)
```

AST · строки 1205–1207

```
1206 Возвращает generic_move_insert(accessor_not_used(), std::move(value))
```

<a id="sym-1831480"></a>

## tbb::detail::d2::concurrent_hash_map::emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1212 · function

```
bool tbb::detail::d2::concurrent_hash_map::emplace(const_accessor & result,Args &&...args)
```

AST · строки 1212–1214

```
1213 Возвращает generic_emplace(result, std::forward<Args>(args)...)
```

<a id="sym-1831481"></a>

## tbb::detail::d2::concurrent_hash_map::emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1219 · function

```
bool tbb::detail::d2::concurrent_hash_map::emplace(accessor & result,Args &&...args)
```

AST · строки 1219–1221

```
1220 Возвращает generic_emplace(result, std::forward<Args>(args)...)
```

<a id="sym-1831482"></a>

## tbb::detail::d2::concurrent_hash_map::emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1226 · function

```
bool tbb::detail::d2::concurrent_hash_map::emplace(Args &&...args)
```

AST · строки 1226–1228

```
1227 Возвращает generic_emplace(accessor_not_used(), std::forward<Args>(args)...)
```

<a id="sym-1831483"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1232 · function

```
void tbb::detail::d2::concurrent_hash_map::insert(I first,I last)
```

AST · строки 1232–1235

```
1233 Цикл — for ( ; first != last; ++first )
1234   Вызывает insert( *first )
```

<a id="sym-1831484"></a>

## tbb::detail::d2::concurrent_hash_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1238 · function

```
void tbb::detail::d2::concurrent_hash_map::insert(std::initializer_list<value_type> il)
```

AST · строки 1238–1240

```
1239 Вызывает insert( il.begin(), il.end() )
```

<a id="sym-1831485"></a>

## tbb::detail::d2::concurrent_hash_map::erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1244 · function

```
bool tbb::detail::d2::concurrent_hash_map::erase(const Key & key)
```

Возвращает результат internal_erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1244–1246

```
1245 Возвращает internal_erase(key)
```

<a id="sym-1831486"></a>

## tbb::detail::d2::concurrent_hash_map::erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1250 · function

```
std::enable_if<hash_compare_is_transparent<K>::value,bool>::type tbb::detail::d2::concurrent_hash_map::erase(const K & key)
```

Возвращает результат internal_erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1250–1252

```
1251 Возвращает internal_erase(key)
```

<a id="sym-1831487"></a>

## tbb::detail::d2::concurrent_hash_map::erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1256 · function

```
bool tbb::detail::d2::concurrent_hash_map::erase(const_accessor & item_accessor)
```

Возвращает результат exclude с аргументами  item_accessor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1256–1258

```
1257 Возвращает exclude( item_accessor )
```

<a id="sym-1831488"></a>

## tbb::detail::d2::concurrent_hash_map::erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1262 · function

```
bool tbb::detail::d2::concurrent_hash_map::erase(accessor & item_accessor)
```

Возвращает результат exclude с аргументами  item_accessor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1262–1264

```
1263 Возвращает exclude( item_accessor )
```

<a id="sym-1831489"></a>

## tbb::detail::d2::concurrent_hash_map::allocate_node_helper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1268 · function

```
node * tbb::detail::d2::concurrent_hash_map::allocate_node_helper(const K & key,const T * t,AllocateNodeType allocate_node,std::true_type)
```

AST · строки 1268–1270

```
1269 Возвращает allocate_node(base_type::get_allocator(), key, t)
```

<a id="sym-1831490"></a>

## tbb::detail::d2::concurrent_hash_map::allocate_node_helper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1273 · function

```
node * tbb::detail::d2::concurrent_hash_map::allocate_node_helper(const K &,const T *,AllocateNodeType,std::false_type)
```

AST · строки 1273–1276

```
1274 Вызывает __TBB_ASSERT(false, "allocate_node_helper with std::false_type should never been called")
1275 Возвращает nullptr
```

<a id="sym-1831491"></a>

## tbb::detail::d2::concurrent_hash_map::lookup

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1280 · function

```
bool tbb::detail::d2::concurrent_hash_map::lookup(const K & key,const T * t,const_accessor * result,bool write,AllocateNodeType allocate_node,node * tmp_n=nullptr)
```

AST · строки 1280–1363

```
1282 Вызывает __TBB_ASSERT( !result || !result->my_node, nullptr )
1283 Объявляет — bool return_value;
1284 Объявляет — hashcode_type const h = my_hash_compare.hash( key );
1285 Объявляет — hashcode_type m = this->my_mask.load(std::memory_order_acquire);
1286 Объявляет — segment_index_type grow_segment = 0;
1287 Объявляет — node *n;
1288 Операция — restart: {//lock scope __TBB_ASSERT((m&(m+1))==0, "data structure is invalid"); return_value = false; // get bucket bucket_accessor b( this, h & m ); // find a node n = search_bucket( key, b() ); if( OpInsert ) { // [opt] insert a key if( !n ) { if( !tmp_n ) { tmp_n = allocate_node_helper(key, t, allocate_node, std::integral_constant<bool, OpInsert>{}); } while ( !b.is_writer() && !b.upgrade_to_writer() ) { // TODO: improved insertion // Rerun search list, in case another thread inserted the intem during the upgrade n = search_bucket(key, b()); if (this->is_valid(n)) { // unfortunately, it did if (!b.downgrade_to_reader()) { // If the lock was downgraded with reacquiring the mutex // Rerun search list in case another thread removed the item during the downgrade n = search_bucket(key, b()); if (!this->is_valid(n)) { // Unfortunately, it did // We need to try upgrading to writer again continue; } } goto exists; } } if( this->check_mask_race(h, m) ) goto restart; // b.release() is done in ~b(). // insert and set flag to grow the container grow_segment = this->insert_new_node( b(), n = tmp_n, m ); tmp_n = nullptr; return_value = true; } } else { // find or count if( !n ) { if( this->check_mask_race( h, m ) ) goto restart; // b.release() is done in ~b(). TODO: replace by continue return false; } return_value = true; } exists: if( !result ) goto check_growth; // TODO: the following seems as generic/regular operation // acquire the item if( !result->try_acquire( n->mutex, write ) ) { for( tbb::detail::atomic_backoff backoff(true);; ) { if( result->try_acquire( n->mutex, write ) ) break; if( !backoff.bounded_pause() ) { // the wait takes really long, restart the operation b.release(); __TBB_ASSERT( !OpInsert || !return_value, "Can't acquire new item in locked bucket?" ); yield(); m = this->my_mask.load(std::memory_order_acquire); goto restart; } } } }
1353 Записывает в result->my_node значение n
1354 Записывает в result->my_hash значение h
1355 Операция — check_growth: // [opt] grow the container if( grow_segment ) { this->enable_segment( grow_segment ); }
1360 Если ( tmp_n )
1361   Вызывает delete_node( tmp_n )
1362 Возвращает return_value
```

<a id="sym-1831492"></a>

## tbb::detail::d2::concurrent_hash_map::accessor_not_used::release

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1365 · function

```
void tbb::detail::d2::concurrent_hash_map::accessor_not_used::release()
```

AST · строки 1365–1365

```
1365 Пустое тело функции.
```

<a id="sym-1831493"></a>

## tbb::detail::d2::accessor_location

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1366 · function

```
const_accessor * tbb::detail::d2::accessor_location(accessor_not_used const &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 1366–1366

```
1366 Возвращает nullptr
```

<a id="sym-1831494"></a>

## tbb::detail::d2::accessor_location

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1367 · function

```
const_accessor * tbb::detail::d2::accessor_location(const_accessor & a)
```

Применяет унарный оператор & к a и возвращает результат.

Границы Ctags · строки 1367–1367

```
1367 Возвращает &a
```

<a id="sym-1831495"></a>

## tbb::detail::d2::is_write_access_needed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1369 · function

```
bool tbb::detail::d2::is_write_access_needed(accessor const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1369–1369

```
1369 Возвращает true
```

<a id="sym-1831496"></a>

## tbb::detail::d2::is_write_access_needed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1370 · function

```
bool tbb::detail::d2::is_write_access_needed(const_accessor const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1370–1370

```
1370 Возвращает false
```

<a id="sym-1831497"></a>

## tbb::detail::d2::is_write_access_needed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1371 · function

```
bool tbb::detail::d2::is_write_access_needed(accessor_not_used const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1371–1371

```
1371 Возвращает false
```

<a id="sym-1831498"></a>

## tbb::detail::d2::concurrent_hash_map::generic_move_insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1374 · function

```
bool tbb::detail::d2::concurrent_hash_map::generic_move_insert(Accessor && result,value_type && value)
```

AST · строки 1374–1377

```
1375 Вызывает result.release()
1376 Возвращает lookup</*insert*/true>(value.first, &value.second, accessor_location(result), is_write_access_needed(result), &allocate_node_move_construct)
```

<a id="sym-1831499"></a>

## tbb::detail::d2::concurrent_hash_map::generic_emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1380 · function

```
bool tbb::detail::d2::concurrent_hash_map::generic_emplace(Accessor && result,Args &&...args)
```

AST · строки 1380–1384

```
1381 Вызывает result.release()
1382 Объявляет — node * node_ptr = create_node(base_type::get_allocator(), std::forward<Args>(args)...);
1383 Возвращает lookup</*insert*/true>(node_ptr->value().first, nullptr, accessor_location(result), is_write_access_needed(result), &do_not_allocate_node, node_ptr)
```

<a id="sym-1831500"></a>

## tbb::detail::d2::concurrent_hash_map::exclude

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1387 · function

```
bool tbb::detail::d2::concurrent_hash_map::exclude(const_accessor & item_accessor)
```

AST · строки 1387–1427

```
1388 Вызывает __TBB_ASSERT( item_accessor.my_node, nullptr )
1389 Объявляет — node_base *const exclude_node = item_accessor.my_node;
1390 Объявляет — hashcode_type const hash = item_accessor.my_hash;
1391 Объявляет — hashcode_type mask = this->my_mask.load(std::memory_order_acquire);
1392 Тело цикла — do
1394   Объявляет — bucket_accessor b( this, hash & mask, /*writer=*/true );
1395   Объявляет — node_base* prev = nullptr;
1396   Объявляет — node_base* curr = b()->node_list.load(std::memory_order_relaxed);
1398   Цикл с условием — while (curr && curr != exclude_node)
1399     Записывает в prev значение curr
1400     Записывает в curr значение curr->next
1403   Если (curr == nullptr)
1404     Если (this->check_mask_race(hash, mask))
1405       Переходит к следующей итерации — continue;
1406     Вызывает item_accessor.release()
1407     Возвращает false
1409   Вызывает __TBB_ASSERT( curr == exclude_node, nullptr )
1411   Если (prev == nullptr)
1412     Вызывает b()->node_list.store(curr->next, std::memory_order_relaxed)
1413   Иначе
1414     Записывает в prev->next значение curr->next
1417   Операция — this->my_size--
1418   Выходит из ближайшего цикла или switch — break;
1392 Условие продолжения — (true)
1420 Если (!item_accessor.is_writer())
1421   Вызывает item_accessor.upgrade_to_writer()
1424 Вызывает item_accessor.release()
1425 Вызывает delete_node(exclude_node)
1426 Возвращает true
```

<a id="sym-1831501"></a>

## tbb::detail::d2::concurrent_hash_map::internal_erase

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1430 · function

```
bool tbb::detail::d2::concurrent_hash_map::internal_erase(const K & key)
```

AST · строки 1430–1470

```
1431 Объявляет — node_base *erase_node;
1432 Объявляет — hashcode_type const hash = my_hash_compare.hash(key);
1433 Объявляет — hashcode_type mask = this->my_mask.load(std::memory_order_acquire);
1434 Операция — restart: {//lock scope // get bucket bucket_accessor b( this, hash & mask ); search: node_base* prev = nullptr; erase_node = b()->node_list.load(std::memory_order_relaxed); while (this->is_valid(erase_node) && !my_hash_compare.equal(key, static_cast<node*>(erase_node)->value().first ) ) { prev = erase_node; erase_node = erase_node->next; } if (erase_node == nullptr) { // not found, but mask could be changed if (this->check_mask_race(hash, mask)) goto restart; return false; } else if (!b.is_writer() && !b.upgrade_to_writer()) { if (this->check_mask_race(hash, mask)) // contended upgrade, check mask goto restart; goto search; } // remove from container if (prev == nullptr) { b()->node_list.store(erase_node->next, std::memory_order_relaxed); } else { prev->next = erase_node->next; } this->my_size--; }
1465 Объявляет — typename node::scoped_type item_locker( erase_node->mutex, /*write=*/true );
1468 Вызывает delete_node(erase_node)
1469 Возвращает true
```

<a id="sym-1831502"></a>

## tbb::detail::d2::concurrent_hash_map::internal_equal_range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1474 · function

```
std::pair<I,I> tbb::detail::d2::concurrent_hash_map::internal_equal_range(const K & key,I end_) const
```

AST · строки 1474–1489

```
1475 Объявляет — hashcode_type h = my_hash_compare.hash( key );
1476 Объявляет — hashcode_type m = this->my_mask.load(std::memory_order_relaxed);
1477 Вызывает __TBB_ASSERT((m&(m+1))==0, "data structure is invalid")
1478 Обновляет h операцией &= с m
1479 Объявляет — bucket *b = this->get_bucket( h );
1480 Цикл с условием — while (rehash_required(b->node_list.load(std::memory_order_relaxed)))
1481   Записывает в m значение ( hashcode_type(1) << tbb::detail::log2( h ) ) - 1
1482   Записывает в b значение this->get_bucket( h &= m )
1484 Объявляет — node *n = search_bucket( key, b );
1485 Если ( !n )
1486   Возвращает std::make_pair(end_, end_)
1487 Объявляет — iterator lower(*this, h, b, n), upper(lower);
1488 Возвращает std::make_pair(lower, ++upper)
```

<a id="sym-1831503"></a>

## tbb::detail::d2::concurrent_hash_map::internal_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1492 · function

```
void tbb::detail::d2::concurrent_hash_map::internal_copy(const concurrent_hash_map & source)
```

AST · строки 1492–1514

```
1493 Объявляет — hashcode_type mask = source.my_mask.load(std::memory_order_relaxed);
1494 Если ( this->my_mask.load(std::memory_order_relaxed) == mask )
1495   Вызывает this->reserve(source.my_size.load(std::memory_order_relaxed))
1496   Объявляет — bucket *dst = nullptr, *src = nullptr;
1497   Объявляет — bool rehashing_required = false;
1498   Цикл — for( hashcode_type k = 0; k <= mask; k++ )
1499     Если ( k & (k-2) )
1499       Операция — ++dst,src++
1500     Иначе
1500       Записывает в dst значение this->get_bucket( k )
1500       Записывает в src значение source.get_bucket( k )
1501     Вызывает __TBB_ASSERT(!rehash_required(dst->node_list.load(std::memory_order_relaxed)), "Invalid bucket in destination table")
1502     Объявляет — node *n = static_cast<node*>( src->node_list.load(std::memory_order_relaxed) );
1503     Если (rehash_required(n))
1504       Записывает в rehashing_required значение true
1505       Вызывает dst->node_list.store(reinterpret_cast<node_base*>(rehash_req_flag), std::memory_order_relaxed)
1506     Иначе
1506       Цикл — for(; n; n = static_cast<node*>( n->next ) )
1507         Объявляет — node* node_ptr = create_node(base_type::get_allocator(), n->value().first, n->value().second);
1508         Вызывает this->add_to_bucket( dst, node_ptr)
1509         Вызывает this->my_size.fetch_add(1, std::memory_order_relaxed)
1512   Если ( rehashing_required )
1512     Вызывает rehash()
1513 Иначе
1513   Вызывает internal_copy(source.begin(), source.end(), source.my_size.load(std::memory_order_relaxed))
```

<a id="sym-1831504"></a>

## tbb::detail::d2::concurrent_hash_map::internal_copy

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1517 · function

```
void tbb::detail::d2::concurrent_hash_map::internal_copy(I first,I last,size_type reserve_size)
```

AST · строки 1517–1532

```
1518 Вызывает this->reserve(reserve_size)
1519 Объявляет — hashcode_type m = this->my_mask.load(std::memory_order_relaxed);
1520 Цикл — for(; first != last; ++first)
1521   Объявляет — const auto& key = (*first).first;
1522   Объявляет — hashcode_type h = my_hash_compare.hash(key);
1523   Объявляет — bucket *b = this->get_bucket( h & m );
1524   Вызывает __TBB_ASSERT(!rehash_required(b->node_list.load(std::memory_order_relaxed)), "Invalid bucket in destination table")
1526   Если (search_bucket(key, b) == nullptr)
1527     Объявляет — node* node_ptr = create_node(base_type::get_allocator(), *first);
1528     Вызывает this->add_to_bucket( b, node_ptr )
1529     Операция — ++this->my_size
```

<a id="sym-1831505"></a>

## tbb::detail::d2::concurrent_hash_map::internal_move_construct_with_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1534 · function

```
void tbb::detail::d2::concurrent_hash_map::internal_move_construct_with_allocator(concurrent_hash_map && other,const allocator_type &,std::true_type)
```

AST · строки 1534–1538

```
1537 Вызывает this->internal_move(std::move(other))
```

<a id="sym-1831506"></a>

## tbb::detail::d2::concurrent_hash_map::internal_move_construct_with_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1540 · function

```
void tbb::detail::d2::concurrent_hash_map::internal_move_construct_with_allocator(concurrent_hash_map && other,const allocator_type & a,std::false_type)
```

AST · строки 1540–1553

```
1543 Если (a == other.get_allocator())
1544   Вызывает this->internal_move(std::move(other))
1545 Иначе
1546   Вызывает try_call( [&] { internal_copy(std::make_move_iterator(other.begin()), std::make_move_iterator(other.end()), other.size()); }).on_exception( [&] { this->clear(); })
```

<a id="sym-1831507"></a>

## tbb::detail::d2::concurrent_hash_map::internal_move_construct_with_allocator::__anon5dde73a61102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1546 · function

```
tbb::detail::d2::concurrent_hash_map::internal_move_construct_with_allocator::__anon5dde73a61102
```

Лямбда AST · строки 1546–1549

```
1546 Захват лямбды — [&]
1547 Вызывает internal_copy(std::make_move_iterator(other.begin()), std::make_move_iterator(other.end()), other.size())
```

<a id="sym-1831508"></a>

## tbb::detail::d2::concurrent_hash_map::internal_move_construct_with_allocator::__anon5dde73a61202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1549 · function

```
tbb::detail::d2::concurrent_hash_map::internal_move_construct_with_allocator::__anon5dde73a61202
```

Лямбда AST · строки 1549–1551

```
1549 Захват лямбды — [&]
1550 Вызывает this->clear()
```

<a id="sym-1831509"></a>

## tbb::detail::d2::concurrent_hash_map::internal_move_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1555 · function

```
void tbb::detail::d2::concurrent_hash_map::internal_move_assign(concurrent_hash_map && other,std::true_type)
```

AST · строки 1555–1559

```
1558 Вызывает this->internal_move(std::move(other))
```

<a id="sym-1831510"></a>

## tbb::detail::d2::concurrent_hash_map::internal_move_assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1561 · function

```
void tbb::detail::d2::concurrent_hash_map::internal_move_assign(concurrent_hash_map && other,std::false_type)
```

AST · строки 1561–1569

```
1562 Если (this->my_allocator == other.my_allocator)
1563   Вызывает this->internal_move(std::move(other))
1564 Иначе
1566   Вызывает internal_copy(std::make_move_iterator(other.begin()), std::make_move_iterator(other.end()), other.size())
```

<a id="sym-1831511"></a>

## tbb::detail::d2::concurrent_hash_map::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1571 · function

```
void tbb::detail::d2::concurrent_hash_map::internal_swap(concurrent_hash_map & other,std::true_type)
```

Передаёт управление this->internal_swap_content с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1571–1573

```
1572 Вызывает this->internal_swap_content(other)
```

<a id="sym-1831512"></a>

## tbb::detail::d2::concurrent_hash_map::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1575 · function

```
void tbb::detail::d2::concurrent_hash_map::internal_swap(concurrent_hash_map & other,std::false_type)
```

AST · строки 1575–1578

```
1576 Вызывает __TBB_ASSERT(this->my_allocator == other.my_allocator, nullptr)
1577 Вызывает this->internal_swap_content(other)
```

<a id="sym-1831513"></a>

## tbb::detail::d2::concurrent_hash_map::internal_fast_find

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1583 · function

```
const_pointer tbb::detail::d2::concurrent_hash_map::internal_fast_find(const Key & key) const
```

AST · строки 1583–1607

```
1584 Объявляет — hashcode_type h = my_hash_compare.hash( key );
1585 Объявляет — hashcode_type m = this->my_mask.load(std::memory_order_acquire);
1586 Объявляет — node *n;
1587 Операция — restart: __TBB_ASSERT((m&(m+1))==0, "data structure is invalid");
1589 Объявляет — bucket *b = this->get_bucket( h & m );
1591 Если (rehash_required(b->node_list.load(std::memory_order_acquire)))
1593   Объявляет — typename bucket::scoped_type lock;
1594   Если ( lock.try_acquire( b->mutex, /*write=*/true ) )
1595     Если (rehash_required(b->node_list.load(std::memory_order_relaxed)))
1596       Вызывает const_cast<concurrent_hash_map*>(this)->rehash_bucket( b, h & m )
1598   Иначе
1598     Вызывает lock.acquire( b->mutex, /*write=*/false )
1599   Вызывает __TBB_ASSERT(!rehash_required(b->node_list.load(std::memory_order_relaxed)), nullptr)
1601 Записывает в n значение search_bucket( key, b )
1602 Если ( n )
1603   Возвращает n->storage()
1604 Иначе
1604   Если ( this->check_mask_race( h, m ) )
1605     Переходит к метке — goto restart;
1606 Возвращает nullptr
```

<a id="sym-1831514"></a>

## tbb::detail::d2::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1617 · prototype

```
tbb::detail::d2::concurrent_hash_map(It,It,HashCompare=HashCompare (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831515"></a>

## tbb::detail::d2::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1623 · prototype

```
tbb::detail::d2::concurrent_hash_map(It,It,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831516"></a>

## tbb::detail::d2::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1631 · prototype

```
tbb::detail::d2::concurrent_hash_map(std::initializer_list<std::pair<Key,T>>,HashCompare=HashCompare (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831517"></a>

## tbb::detail::d2::concurrent_hash_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1636 · prototype

```
tbb::detail::d2::concurrent_hash_map(std::initializer_list<std::pair<Key,T>>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831518"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1642 · function

```
bool tbb::detail::d2::operator ==(const concurrent_hash_map<Key,T,HashCompare,A1> & a,const concurrent_hash_map<Key,T,HashCompare,A2> & b)
```

AST · строки 1642–1651

```
1643 Если (a.size() != b.size())
1643   Возвращает false
1644 Объявляет — typename concurrent_hash_map<Key, T, HashCompare, A1>::const_iterator i(a.begin()), i_end(a.end());
1645 Объявляет — typename concurrent_hash_map<Key, T, HashCompare, A2>::const_iterator j, j_end(b.end());
1646 Цикл — for(; i != i_end; ++i)
1647   Записывает в j значение b.equal_range(i->first).first
1648   Если ( j == j_end || !(i->second == j->second) )
1648     Возвращает false
1650 Возвращает true
```

<a id="sym-1831519"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1655 · function

```
bool tbb::detail::d2::operator !=(const concurrent_hash_map<Key,T,HashCompare,A1> & a,const concurrent_hash_map<Key,T,HashCompare,A2> & b)
```

AST · строки 1655–1656

```
1656 Возвращает !(a == b)
```

<a id="sym-1831520"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_hash_map.h, строка 1660 · function

```
void tbb::detail::d2::swap(concurrent_hash_map<Key,T,HashCompare,A> & a,concurrent_hash_map<Key,T,HashCompare,A> & b)
```

Передаёт управление a.swap с аргументами  b . Сам вызов записан как отдельная инструкция.

AST · строки 1660–1661

```
1661 Вызывает a.swap( b )
```

<a id="sym-1831521"></a>

## tbb::detail::d1::concurrent_lru_cache::concurrent_lru_cache

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 93 · function

```
tbb::detail::d1::concurrent_lru_cache::concurrent_lru_cache(value_function_type value_function,std::size_t cache_capacity)
```

AST · строки 93–96

```
94 Инициализирует — : my_value_function(value_function), my_history_list_capacity(cache_capacity)
95 Вызывает my_aggregator.initialize_handler(aggregator_function_type(this))
```

<a id="sym-1831522"></a>

## tbb::detail::d1::concurrent_lru_cache::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 98 · function

```
handle tbb::detail::d1::concurrent_lru_cache::operator [](key_type key)
```

AST · строки 98–110

```
99 Объявляет — retrieve_aggregator_operation op(key);
100 Вызывает my_aggregator.execute(&op)
102 Если (op.is_new_value_needed())
103   Записывает в op.result().second.my_value значение my_value_function(key)
104   Вызывает op.result().second.my_is_ready.store(true, std::memory_order_release)
105 Иначе
106   Вызывает spin_wait_while_eq(op.result().second.my_is_ready, false)
109 Возвращает handle(*this, op.result())
```

<a id="sym-1831523"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 114 · function

```
void tbb::detail::d1::concurrent_lru_cache::handle_operations(aggregator_operation * op_list)
```

AST · строки 114–122

```
115 Цикл с условием — while (op_list)
116   Вызывает op_list->cast_and_handle(*this)
117   Объявляет — aggregator_operation* prev_op = op_list;
118   Записывает в op_list значение op_list->next
120   Вызывает (prev_op->status).store(1, std::memory_order_release)
```

<a id="sym-1831524"></a>

## tbb::detail::d1::concurrent_lru_cache::signal_end_of_usage

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 124 · function

```
void tbb::detail::d1::concurrent_lru_cache::signal_end_of_usage(storage_map_reference_type map_record_ref)
```

AST · строки 124–127

```
125 Объявляет — signal_end_of_usage_aggregator_operation op(map_record_ref);
126 Вызывает my_aggregator.execute(&op)
```

<a id="sym-1831525"></a>

## tbb::detail::d1::concurrent_lru_cache::signal_end_of_usage_serial

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 129 · function

```
void tbb::detail::d1::concurrent_lru_cache::signal_end_of_usage_serial(storage_map_reference_type map_record_ref)
```

AST · строки 129–166

```
130 Объявляет — storage_map_iterator_type map_it = my_storage_map.find(map_record_ref.first);
132 Вызывает __TBB_ASSERT(map_it != my_storage_map.end(), "cache should not return past-end iterators to outer world")
134 Вызывает __TBB_ASSERT(&(*map_it) == &map_record_ref, "dangling reference has been returned to outside world: data race?")
136 Вызывает __TBB_ASSERT(std::find(my_history_list.begin(), my_history_list.end(), map_it) == my_history_list.end(), "object in use should not be in list of unused objects ")
140 Если (! --(map_it->second.my_ref_counter))
142   Если (my_history_list.size() >= my_history_list_capacity)
143     Если (my_history_list_capacity == 0)
145       Вызывает my_storage_map.erase(map_it)
146       Завершает вызов без значения
148     Объявляет — std::size_t number_of_elements_to_evict = 1 + my_history_list.size() - my_history_list_capacity;
150     Цикл — for (std::size_t i = 0; i < number_of_elements_to_evict; ++i)
151       Объявляет — storage_map_iterator_type map_it_to_evict = my_history_list.back();
153       Вызывает __TBB_ASSERT(map_it_to_evict->second.my_ref_counter == 0, "item to be evicted should not have a live references")
157       Вызывает my_history_list.pop_back()
158       Вызывает my_storage_map.erase(map_it_to_evict)
163   Вызывает my_history_list.push_front(map_it)
164   Записывает в map_it->second.my_history_list_iterator значение my_history_list.begin()
```

<a id="sym-1831526"></a>

## tbb::detail::d1::concurrent_lru_cache::retrieve_serial

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 168 · function

```
storage_map_reference_type tbb::detail::d1::concurrent_lru_cache::retrieve_serial(key_type key,bool & is_new_value_needed)
```

AST · строки 168–190

```
169 Объявляет — storage_map_iterator_type map_it = my_storage_map.find(key);
171 Если (map_it == my_storage_map.end())
172   Записывает в map_it значение my_storage_map.emplace_hint( map_it, std::piecewise_construct, std::make_tuple(key), std::make_tuple(value_type(), 0, my_history_list.end(), false))
174   Записывает в is_new_value_needed значение true
175 Иначе
176   Объявляет — history_list_iterator_type list_it = map_it->second.my_history_list_iterator;
177   Если (list_it != my_history_list.end())
178     Вызывает __TBB_ASSERT(map_it->second.my_ref_counter == 0, "item to be evicted should not have a live references")
183     Вызывает my_history_list.erase(list_it)
184     Записывает в map_it->second.my_history_list_iterator значение my_history_list.end()
188 Операция — ++(map_it->second.my_ref_counter)
189 Возвращает *map_it
```

<a id="sym-1831527"></a>

## tbb::detail::d1::concurrent_lru_cache::storage_map_value_type::storage_map_value_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 212 · function

```
tbb::detail::d1::concurrent_lru_cache::storage_map_value_type::storage_map_value_type(value_type const & value,ref_counter_type ref_counter,history_list_iterator_type history_list_iterator,bool is_ready)
```

AST · строки 212–216

```
215 Инициализирует — : my_value(value), my_ref_counter(ref_counter), my_history_list_iterator(history_list_iterator), my_is_ready(is_ready)
216 Пустое тело функции.
```

<a id="sym-1831528"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::handle_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 232 · function

```
tbb::detail::d1::concurrent_lru_cache::handle_object::handle_object()
```

AST · строки 232–233

```
233 Инициализирует — : my_lru_cache_ptr(nullptr), my_map_record_ptr(nullptr)
233 Пустое тело функции.
```

<a id="sym-1831529"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::handle_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 234 · function

```
tbb::detail::d1::concurrent_lru_cache::handle_object::handle_object(lru_cache_type & lru_cache_ref,storage_map_reference_type map_record_ref)
```

AST · строки 234–235

```
235 Инициализирует — : my_lru_cache_ptr(&lru_cache_ref), my_map_record_ptr(&map_record_ref)
235 Пустое тело функции.
```

<a id="sym-1831530"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::handle_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 237 · prototype

```
tbb::detail::d1::concurrent_lru_cache::handle_object::handle_object(handle_object &)
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1831531"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 238 · prototype

```
void tbb::detail::d1::concurrent_lru_cache::handle_object::operator =(handle_object &)
```

Явное объявление · строки 238–238

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1831532"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::handle_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 240 · function

```
tbb::detail::d1::concurrent_lru_cache::handle_object::handle_object(handle_object && other)
```

AST · строки 240–250

```
241 Инициализирует — : my_lru_cache_ptr(other.my_lru_cache_ptr), my_map_record_ptr(other.my_map_record_ptr)
243 Вызывает __TBB_ASSERT( (other.my_lru_cache_ptr != nullptr && other.my_map_record_ptr != nullptr) || (other.my_lru_cache_ptr == nullptr && other.my_map_record_ptr == nullptr), "invalid state of moving object?")
248 Записывает в other.my_lru_cache_ptr значение nullptr
249 Записывает в other.my_map_record_ptr значение nullptr
```

<a id="sym-1831533"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 252 · function

```
handle_object & tbb::detail::d1::concurrent_lru_cache::handle_object::operator =(handle_object && other)
```

Границы Ctags · строки 252–267

```
253 Вызывает __TBB_ASSERT( (other.my_lru_cache_ptr != nullptr && other.my_map_record_ptr != nullptr) || (other.my_lru_cache_ptr == nullptr && other.my_map_record_ptr == nullptr), "invalid state of moving object?")
258 Если (my_lru_cache_ptr)
259   Вызывает my_lru_cache_ptr->signal_end_of_usage(*my_map_record_ptr)
261 Записывает в my_lru_cache_ptr значение other.my_lru_cache_ptr
262 Записывает в my_map_record_ptr значение other.my_map_record_ptr
263 Записывает в other.my_lru_cache_ptr значение nullptr
264 Записывает в other.my_map_record_ptr значение nullptr
266 Возвращает *this
```

<a id="sym-1831534"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::~handle_object

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 269 · function

```
tbb::detail::d1::concurrent_lru_cache::handle_object::~handle_object()
```

AST · строки 269–272

```
270 Если (my_lru_cache_ptr)
271   Вызывает my_lru_cache_ptr->signal_end_of_usage(*my_map_record_ptr)
```

<a id="sym-1831535"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::operator bool

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 274 · function

```
tbb::detail::d1::concurrent_lru_cache::handle_object::operator bool() const
```

Границы Ctags · строки 274–276

```
275 Возвращает (my_lru_cache_ptr && my_map_record_ptr)
```

<a id="sym-1831536"></a>

## tbb::detail::d1::concurrent_lru_cache::handle_object::value

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 278 · function

```
value_type & tbb::detail::d1::concurrent_lru_cache::handle_object::value()
```

Границы Ctags · строки 278–283

```
279 Вызывает __TBB_ASSERT(my_lru_cache_ptr, "get value from already moved object?")
280 Вызывает __TBB_ASSERT(my_map_record_ptr, "get value from an invalid or already moved object?")
282 Возвращает my_map_record_ptr->second.my_value
```

<a id="sym-1831537"></a>

## tbb::detail::d1::concurrent_lru_cache::aggregator_operation::aggregator_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 303 · function

```
tbb::detail::d1::concurrent_lru_cache::aggregator_operation::aggregator_operation(op_type op)
```

AST · строки 303–303

```
303 Инициализирует — : my_op(op)
303 Пустое тело функции.
```

<a id="sym-1831538"></a>

## tbb::detail::d1::concurrent_lru_cache::aggregator_operation::cast_and_handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 309 · function

```
void tbb::detail::d1::concurrent_lru_cache::aggregator_operation::cast_and_handle(lru_cache_type & lru_cache_ref)
```

AST · строки 309–314

```
310 Если (my_op == op_type::retrieve)
311   Вызывает static_cast<retrieve_aggregator_operation*>(this)->handle(lru_cache_ref)
312 Иначе
313   Вызывает static_cast<signal_end_of_usage_aggregator_operation*>(this)->handle(lru_cache_ref)
```

<a id="sym-1831539"></a>

## tbb::detail::d1::concurrent_lru_cache::retrieve_aggregator_operation::retrieve_aggregator_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 326 · function

```
tbb::detail::d1::concurrent_lru_cache::retrieve_aggregator_operation::retrieve_aggregator_operation(key_type key)
```

AST · строки 326–328

```
327 Инициализирует — : aggregator_operation(aggregator_operation::op_type::retrieve), my_key(key), my_map_record_ptr(nullptr), my_is_new_value_needed(false)
328 Пустое тело функции.
```

<a id="sym-1831540"></a>

## tbb::detail::d1::concurrent_lru_cache::retrieve_aggregator_operation::handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 330 · function

```
void tbb::detail::d1::concurrent_lru_cache::retrieve_aggregator_operation::handle(lru_cache_type & lru_cache_ref)
```

AST · строки 330–332

```
331 Записывает в my_map_record_ptr значение &lru_cache_ref.retrieve_serial(my_key, my_is_new_value_needed)
```

<a id="sym-1831541"></a>

## tbb::detail::d1::concurrent_lru_cache::retrieve_aggregator_operation::result

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 334 · function

```
storage_map_reference_type tbb::detail::d1::concurrent_lru_cache::retrieve_aggregator_operation::result()
```

AST · строки 334–337

```
335 Вызывает __TBB_ASSERT(my_map_record_ptr, "Attempt to call result() before calling handle()")
336 Возвращает *my_map_record_ptr
```

<a id="sym-1831542"></a>

## tbb::detail::d1::concurrent_lru_cache::retrieve_aggregator_operation::is_new_value_needed

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 339 · function

```
bool tbb::detail::d1::concurrent_lru_cache::retrieve_aggregator_operation::is_new_value_needed()
```

AST · строки 339–339

```
339 Возвращает my_is_new_value_needed
```

<a id="sym-1831543"></a>

## tbb::detail::d1::concurrent_lru_cache::signal_end_of_usage_aggregator_operation::signal_end_of_usage_aggregator_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 350 · function

```
tbb::detail::d1::concurrent_lru_cache::signal_end_of_usage_aggregator_operation::signal_end_of_usage_aggregator_operation(storage_map_reference_type map_record_ref)
```

AST · строки 350–352

```
351 Инициализирует — : aggregator_operation(aggregator_operation::op_type::signal_end_of_usage), my_map_record_ref(map_record_ref)
352 Пустое тело функции.
```

<a id="sym-1831544"></a>

## tbb::detail::d1::concurrent_lru_cache::signal_end_of_usage_aggregator_operation::handle

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_lru_cache.h, строка 354 · function

```
void tbb::detail::d1::concurrent_lru_cache::signal_end_of_usage_aggregator_operation::handle(lru_cache_type & lru_cache_ref)
```

Передаёт управление lru_cache_ref.signal_end_of_usage_serial с аргументами my_map_record_ref. Сам вызов записан как отдельная инструкция.

AST · строки 354–356

```
355 Вызывает lru_cache_ref.signal_end_of_usage_serial(my_map_record_ref)
```

<a id="sym-1831545"></a>

## tbb::detail::d2::map_traits::value_compare::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 48 · function

```
bool tbb::detail::d2::map_traits::value_compare::operator ()(const value_type & lhs,const value_type & rhs) const
```

Возвращает результат comp с аргументами lhs.first, rhs.first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает comp(lhs.first, rhs.first)
```

<a id="sym-1831546"></a>

## tbb::detail::d2::map_traits::value_compare::value_compare

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 53 · function

```
tbb::detail::d2::map_traits::value_compare::value_compare(compare_type c)
```

AST · строки 53–53

```
53 Инициализирует — : comp(c)
53 Пустое тело функции.
```

<a id="sym-1831547"></a>

## tbb::detail::d2::map_traits::value_comp

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 60 · function

```
value_compare tbb::detail::d2::map_traits::value_comp(compare_type comp)
```

Возвращает результат value_compare с аргументами comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает value_compare(comp)
```

<a id="sym-1831548"></a>

## tbb::detail::d2::map_traits::get_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 62 · function

```
const key_type & tbb::detail::d2::map_traits::get_key(const_reference val)
```

Границы Ctags · строки 62–64

```
63 Возвращает val.first
```

<a id="sym-1831549"></a>

## tbb::detail::d2::concurrent_map::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 97 · prototype

```
tbb::detail::d2::concurrent_map::concurrent_map()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831550"></a>

## tbb::detail::d2::concurrent_map::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 98 · prototype

```
tbb::detail::d2::concurrent_map::concurrent_map(const concurrent_map &)
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831551"></a>

## tbb::detail::d2::concurrent_map::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 99 · function

```
tbb::detail::d2::concurrent_map::concurrent_map(const concurrent_map & other,const allocator_type & alloc)
```

AST · строки 99–99

```
99 Инициализирует — : base_type(other, alloc)
99 Пустое тело функции.
```

<a id="sym-1831552"></a>

## tbb::detail::d2::concurrent_map::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 100 · prototype

```
tbb::detail::d2::concurrent_map::concurrent_map(concurrent_map &&)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831553"></a>

## tbb::detail::d2::concurrent_map::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 101 · function

```
tbb::detail::d2::concurrent_map::concurrent_map(concurrent_map && other,const allocator_type & alloc)
```

AST · строки 101–101

```
101 Инициализирует — : base_type(std::move(other), alloc)
101 Пустое тело функции.
```

<a id="sym-1831554"></a>

## tbb::detail::d2::concurrent_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 103 · prototype

```
concurrent_map & tbb::detail::d2::concurrent_map::operator =(const concurrent_map &)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831555"></a>

## tbb::detail::d2::concurrent_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 104 · prototype

```
concurrent_map & tbb::detail::d2::concurrent_map::operator =(concurrent_map &&)
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831556"></a>

## tbb::detail::d2::concurrent_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 106 · function

```
concurrent_map & tbb::detail::d2::concurrent_map::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 106–109

```
107 Вызывает base_type::operator= (il)
108 Возвращает *this
```

<a id="sym-1831557"></a>

## tbb::detail::d2::concurrent_map::at

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 112 · function

```
mapped_type & tbb::detail::d2::concurrent_map::at(const key_type & key)
```

Границы Ctags · строки 112–119

```
113 Объявляет — iterator it = this->find(key);
115 Если (it == this->end())
116   Вызывает throw_exception(exception_id::invalid_key)
118 Возвращает it->second
```

<a id="sym-1831558"></a>

## tbb::detail::d2::concurrent_map::at

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 121 · function

```
const mapped_type & tbb::detail::d2::concurrent_map::at(const key_type & key) const
```

Границы Ctags · строки 121–123

```
122 Возвращает const_cast<concurrent_map*>(this)->at(key)
```

<a id="sym-1831559"></a>

## tbb::detail::d2::concurrent_map::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 125 · function

```
mapped_type & tbb::detail::d2::concurrent_map::operator [](const key_type & key)
```

Границы Ctags · строки 125–132

```
126 Объявляет — iterator it = this->find(key);
128 Если (it == this->end())
129   Записывает в it значение this->emplace(std::piecewise_construct, std::forward_as_tuple(key), std::tuple<>()).first
131 Возвращает it->second
```

<a id="sym-1831560"></a>

## tbb::detail::d2::concurrent_map::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 134 · function

```
mapped_type & tbb::detail::d2::concurrent_map::operator [](key_type && key)
```

Границы Ctags · строки 134–141

```
135 Объявляет — iterator it = this->find(key);
137 Если (it == this->end())
138   Записывает в it значение this->emplace(std::piecewise_construct, std::forward_as_tuple(std::move(key)), std::tuple<>()).first
140 Возвращает it->second
```

<a id="sym-1831561"></a>

## tbb::detail::d2::concurrent_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 147 · function

```
std::enable_if<std::is_constructible<value_type,P &&>::value,std::pair<iterator,bool>>::type tbb::detail::d2::concurrent_map::insert(P && value)
```

Границы Ctags · строки 147–150

```
149 Возвращает this->emplace(std::forward<P>(value))
```

<a id="sym-1831562"></a>

## tbb::detail::d2::concurrent_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 154 · function

```
std::enable_if<std::is_constructible<value_type,P &&>::value,iterator>::type tbb::detail::d2::concurrent_map::insert(const_iterator hint,P && value)
```

Границы Ctags · строки 154–157

```
156 Возвращает this->emplace_hint(hint, std::forward<P>(value))
```

<a id="sym-1831563"></a>

## tbb::detail::d2::concurrent_map::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 160 · function

```
void tbb::detail::d2::concurrent_map::merge(concurrent_map<key_type,mapped_type,OtherCompare,Allocator> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 160–162

```
161 Вызывает this->internal_merge(source)
```

<a id="sym-1831564"></a>

## tbb::detail::d2::concurrent_map::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 165 · function

```
void tbb::detail::d2::concurrent_map::merge(concurrent_map<key_type,mapped_type,OtherCompare,Allocator> && source)
```

AST · строки 165–167

```
166 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831565"></a>

## tbb::detail::d2::concurrent_map::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 170 · function

```
void tbb::detail::d2::concurrent_map::merge(concurrent_multimap<key_type,mapped_type,OtherCompare,Allocator> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 170–172

```
171 Вызывает this->internal_merge(source)
```

<a id="sym-1831566"></a>

## tbb::detail::d2::concurrent_map::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 175 · function

```
void tbb::detail::d2::concurrent_map::merge(concurrent_multimap<key_type,mapped_type,OtherCompare,Allocator> && source)
```

AST · строки 175–177

```
176 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831567"></a>

## tbb::detail::d2::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 188 · prototype

```
tbb::detail::d2::concurrent_map(It,It,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831568"></a>

## tbb::detail::d2::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 196 · prototype

```
tbb::detail::d2::concurrent_map(std::initializer_list<std::pair<Key,T>>,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831569"></a>

## tbb::detail::d2::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 202 · prototype

```
tbb::detail::d2::concurrent_map(It,It,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831570"></a>

## tbb::detail::d2::concurrent_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 208 · prototype

```
tbb::detail::d2::concurrent_map(std::initializer_list<std::pair<Key,T>>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831571"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 214 · function

```
void tbb::detail::d2::swap(concurrent_map<Key,Value,Compare,Allocator> & lhs,concurrent_map<Key,Value,Compare,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 214–218

```
217 Вызывает lhs.swap(rhs)
```

<a id="sym-1831572"></a>

## tbb::detail::d2::concurrent_multimap::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 248 · prototype

```
tbb::detail::d2::concurrent_multimap::concurrent_multimap()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831573"></a>

## tbb::detail::d2::concurrent_multimap::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 249 · prototype

```
tbb::detail::d2::concurrent_multimap::concurrent_multimap(const concurrent_multimap &)
```

Явное объявление · строки 249–249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831574"></a>

## tbb::detail::d2::concurrent_multimap::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 250 · function

```
tbb::detail::d2::concurrent_multimap::concurrent_multimap(const concurrent_multimap & other,const allocator_type & alloc)
```

AST · строки 250–250

```
250 Инициализирует — : base_type(other, alloc)
250 Пустое тело функции.
```

<a id="sym-1831575"></a>

## tbb::detail::d2::concurrent_multimap::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 251 · prototype

```
tbb::detail::d2::concurrent_multimap::concurrent_multimap(concurrent_multimap &&)
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831576"></a>

## tbb::detail::d2::concurrent_multimap::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 252 · function

```
tbb::detail::d2::concurrent_multimap::concurrent_multimap(concurrent_multimap && other,const allocator_type & alloc)
```

AST · строки 252–252

```
252 Инициализирует — : base_type(std::move(other), alloc)
252 Пустое тело функции.
```

<a id="sym-1831577"></a>

## tbb::detail::d2::concurrent_multimap::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 254 · prototype

```
concurrent_multimap & tbb::detail::d2::concurrent_multimap::operator =(const concurrent_multimap &)
```

Явное объявление · строки 254–254

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831578"></a>

## tbb::detail::d2::concurrent_multimap::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 255 · prototype

```
concurrent_multimap & tbb::detail::d2::concurrent_multimap::operator =(concurrent_multimap &&)
```

Явное объявление · строки 255–255

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831579"></a>

## tbb::detail::d2::concurrent_multimap::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 257 · function

```
concurrent_multimap & tbb::detail::d2::concurrent_multimap::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 257–260

```
258 Вызывает base_type::operator= (il)
259 Возвращает *this
```

<a id="sym-1831580"></a>

## tbb::detail::d2::concurrent_multimap::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 264 · function

```
std::enable_if<std::is_constructible<value_type,P &&>::value,std::pair<iterator,bool>>::type tbb::detail::d2::concurrent_multimap::insert(P && value)
```

Границы Ctags · строки 264–267

```
266 Возвращает this->emplace(std::forward<P>(value))
```

<a id="sym-1831581"></a>

## tbb::detail::d2::concurrent_multimap::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 271 · function

```
std::enable_if<std::is_constructible<value_type,P &&>::value,iterator>::type tbb::detail::d2::concurrent_multimap::insert(const_iterator hint,P && value)
```

Границы Ctags · строки 271–274

```
273 Возвращает this->emplace_hint(hint, std::forward<P>(value))
```

<a id="sym-1831582"></a>

## tbb::detail::d2::concurrent_multimap::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 277 · function

```
void tbb::detail::d2::concurrent_multimap::merge(concurrent_multimap<key_type,mapped_type,OtherCompare,Allocator> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 277–279

```
278 Вызывает this->internal_merge(source)
```

<a id="sym-1831583"></a>

## tbb::detail::d2::concurrent_multimap::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 282 · function

```
void tbb::detail::d2::concurrent_multimap::merge(concurrent_multimap<key_type,mapped_type,OtherCompare,Allocator> && source)
```

AST · строки 282–284

```
283 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831584"></a>

## tbb::detail::d2::concurrent_multimap::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 287 · function

```
void tbb::detail::d2::concurrent_multimap::merge(concurrent_map<key_type,mapped_type,OtherCompare,Allocator> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 287–289

```
288 Вызывает this->internal_merge(source)
```

<a id="sym-1831585"></a>

## tbb::detail::d2::concurrent_multimap::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 292 · function

```
void tbb::detail::d2::concurrent_multimap::merge(concurrent_map<key_type,mapped_type,OtherCompare,Allocator> && source)
```

AST · строки 292–294

```
293 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831586"></a>

## tbb::detail::d2::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 305 · prototype

```
tbb::detail::d2::concurrent_multimap(It,It,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831587"></a>

## tbb::detail::d2::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 313 · prototype

```
tbb::detail::d2::concurrent_multimap(std::initializer_list<std::pair<Key,T>>,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831588"></a>

## tbb::detail::d2::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 319 · prototype

```
tbb::detail::d2::concurrent_multimap(It,It,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831589"></a>

## tbb::detail::d2::concurrent_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 325 · prototype

```
tbb::detail::d2::concurrent_multimap(std::initializer_list<std::pair<Key,T>>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831590"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_map.h, строка 332 · function

```
void tbb::detail::d2::swap(concurrent_multimap<Key,Value,Compare,Allocator> & lhs,concurrent_multimap<Key,Value,Compare,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 332–336

```
335 Вызывает lhs.swap(rhs)
```

<a id="sym-1831591"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 52 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue()
```

AST · строки 52–52

```
52 Инициализирует — : concurrent_priority_queue(allocator_type{})
52 Пустое тело функции.
```

<a id="sym-1831592"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 54 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(const allocator_type & alloc)
```

AST · строки 54–58

```
55 Инициализирует — : mark(0), my_size(0), my_compare(), data(alloc)
57 Вызывает my_aggregator.initialize_handler(functor{this})
```

<a id="sym-1831593"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 60 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(const Compare & compare,const allocator_type & alloc=allocator_type ())
```

AST · строки 60–64

```
61 Инициализирует — : mark(0), my_size(0), my_compare(compare), data(alloc)
63 Вызывает my_aggregator.initialize_handler(functor{this})
```

<a id="sym-1831594"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 66 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(size_type init_capacity,const allocator_type & alloc=allocator_type ())
```

AST · строки 66–71

```
67 Инициализирует — : mark(0), my_size(0), my_compare(), data(alloc)
69 Вызывает data.reserve(init_capacity)
70 Вызывает my_aggregator.initialize_handler(functor{this})
```

<a id="sym-1831595"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 73 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(size_type init_capacity,const Compare & compare,const allocator_type & alloc=allocator_type ())
```

AST · строки 73–78

```
74 Инициализирует — : mark(0), my_size(0), my_compare(compare), data(alloc)
76 Вызывает data.reserve(init_capacity)
77 Вызывает my_aggregator.initialize_handler(functor{this})
```

<a id="sym-1831596"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 81 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(InputIterator begin,InputIterator end,const Compare & compare,const allocator_type & alloc=allocator_type ())
```

AST · строки 81–87

```
82 Инициализирует — : mark(0), my_compare(compare), data(begin, end, alloc)
84 Вызывает my_aggregator.initialize_handler(functor{this})
85 Вызывает heapify()
86 Вызывает my_size.store(data.size(), std::memory_order_relaxed)
```

<a id="sym-1831597"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 90 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(InputIterator begin,InputIterator end,const allocator_type & alloc=allocator_type ())
```

AST · строки 90–91

```
91 Инициализирует — : concurrent_priority_queue(begin, end, Compare(), alloc)
91 Пустое тело функции.
```

<a id="sym-1831598"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 93 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(std::initializer_list<value_type> init,const Compare & compare,const allocator_type & alloc=allocator_type ())
```

AST · строки 93–94

```
94 Инициализирует — : concurrent_priority_queue(init.begin(), init.end(), compare, alloc)
94 Пустое тело функции.
```

<a id="sym-1831599"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 96 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(std::initializer_list<value_type> init,const allocator_type & alloc=allocator_type ())
```

AST · строки 96–97

```
97 Инициализирует — : concurrent_priority_queue(init, Compare(), alloc)
97 Пустое тело функции.
```

<a id="sym-1831600"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 99 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(const concurrent_priority_queue & other)
```

AST · строки 99–104

```
100 Инициализирует — : mark(other.mark), my_size(other.my_size.load(std::memory_order_relaxed)), my_compare(other.my_compare), data(other.data)
103 Вызывает my_aggregator.initialize_handler(functor{this})
```

<a id="sym-1831601"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 106 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(const concurrent_priority_queue & other,const allocator_type & alloc)
```

AST · строки 106–111

```
107 Инициализирует — : mark(other.mark), my_size(other.my_size.load(std::memory_order_relaxed)), my_compare(other.my_compare), data(other.data, alloc)
110 Вызывает my_aggregator.initialize_handler(functor{this})
```

<a id="sym-1831602"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 113 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(concurrent_priority_queue && other)
```

AST · строки 113–118

```
114 Инициализирует — : mark(other.mark), my_size(other.my_size.load(std::memory_order_relaxed)), my_compare(other.my_compare), data(std::move(other.data))
117 Вызывает my_aggregator.initialize_handler(functor{this})
```

<a id="sym-1831603"></a>

## tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 120 · function

```
tbb::detail::d1::concurrent_priority_queue::concurrent_priority_queue(concurrent_priority_queue && other,const allocator_type & alloc)
```

AST · строки 120–125

```
121 Инициализирует — : mark(other.mark), my_size(other.my_size.load(std::memory_order_relaxed)), my_compare(other.my_compare), data(std::move(other.data), alloc)
124 Вызывает my_aggregator.initialize_handler(functor{this})
```

<a id="sym-1831604"></a>

## tbb::detail::d1::concurrent_priority_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 127 · function

```
concurrent_priority_queue & tbb::detail::d1::concurrent_priority_queue::operator =(const concurrent_priority_queue & other)
```

Границы Ctags · строки 127–134

```
128 Если (this != &other)
129   Записывает в data значение other.data
130   Записывает в mark значение other.mark
131   Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
133 Возвращает *this
```

<a id="sym-1831605"></a>

## tbb::detail::d1::concurrent_priority_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 136 · function

```
concurrent_priority_queue & tbb::detail::d1::concurrent_priority_queue::operator =(concurrent_priority_queue && other)
```

Границы Ctags · строки 136–144

```
137 Если (this != &other)
139   Записывает в data значение std::move(other.data)
140   Записывает в mark значение other.mark
141   Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
143 Возвращает *this
```

<a id="sym-1831606"></a>

## tbb::detail::d1::concurrent_priority_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 146 · function

```
concurrent_priority_queue & tbb::detail::d1::concurrent_priority_queue::operator =(std::initializer_list<value_type> init)
```

Границы Ctags · строки 146–149

```
147 Вызывает assign(init.begin(), init.end())
148 Возвращает *this
```

<a id="sym-1831607"></a>

## tbb::detail::d1::concurrent_priority_queue::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 152 · function

```
void tbb::detail::d1::concurrent_priority_queue::assign(InputIterator begin,InputIterator end)
```

AST · строки 152–157

```
153 Вызывает data.assign(begin, end)
154 Записывает в mark значение 0
155 Вызывает my_size.store(data.size(), std::memory_order_relaxed)
156 Вызывает heapify()
```

<a id="sym-1831608"></a>

## tbb::detail::d1::concurrent_priority_queue::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 159 · function

```
void tbb::detail::d1::concurrent_priority_queue::assign(std::initializer_list<value_type> init)
```

AST · строки 159–161

```
160 Вызывает assign(init.begin(), init.end())
```

<a id="sym-1831609"></a>

## tbb::detail::d1::concurrent_priority_queue::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 165 · function

```
__TBB_nodiscard bool tbb::detail::d1::concurrent_priority_queue::empty() const
```

AST · строки 165–165

```
165 Возвращает size() == 0
```

<a id="sym-1831610"></a>

## tbb::detail::d1::concurrent_priority_queue::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 170 · function

```
size_type tbb::detail::d1::concurrent_priority_queue::size() const
```

Возвращает результат my_size.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает my_size.load(std::memory_order_relaxed)
```

<a id="sym-1831611"></a>

## tbb::detail::d1::concurrent_priority_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 173 · function

```
void tbb::detail::d1::concurrent_priority_queue::push(const value_type & value)
```

AST · строки 173–178

```
174 Объявляет — cpq_operation op_data(value, PUSH_OP);
175 Вызывает my_aggregator.execute(&op_data)
176 Если (op_data.status == FAILED)
177   Вызывает throw_exception(exception_id::bad_alloc)
```

<a id="sym-1831612"></a>

## tbb::detail::d1::concurrent_priority_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 181 · function

```
void tbb::detail::d1::concurrent_priority_queue::push(value_type && value)
```

AST · строки 181–186

```
182 Объявляет — cpq_operation op_data(value, PUSH_RVALUE_OP);
183 Вызывает my_aggregator.execute(&op_data)
184 Если (op_data.status == FAILED)
185   Вызывает throw_exception(exception_id::bad_alloc)
```

<a id="sym-1831613"></a>

## tbb::detail::d1::concurrent_priority_queue::emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 190 · function

```
void tbb::detail::d1::concurrent_priority_queue::emplace(Args &&...args)
```

AST · строки 190–193

```
192 Вызывает push(value_type(std::forward<Args>(args)...))
```

<a id="sym-1831614"></a>

## tbb::detail::d1::concurrent_priority_queue::try_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 199 · function

```
bool tbb::detail::d1::concurrent_priority_queue::try_pop(value_type & value)
```

AST · строки 199–203

```
200 Объявляет — cpq_operation op_data(value, POP_OP);
201 Вызывает my_aggregator.execute(&op_data)
202 Возвращает op_data.status == SUCCEEDED
```

<a id="sym-1831615"></a>

## tbb::detail::d1::concurrent_priority_queue::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 206 · function

```
void tbb::detail::d1::concurrent_priority_queue::clear()
```

AST · строки 206–210

```
207 Вызывает data.clear()
208 Записывает в mark значение 0
209 Вызывает my_size.store(0, std::memory_order_relaxed)
```

<a id="sym-1831616"></a>

## tbb::detail::d1::concurrent_priority_queue::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 213 · function

```
void tbb::detail::d1::concurrent_priority_queue::swap(concurrent_priority_queue & other)
```

AST · строки 213–223

```
214 Если (this != &other)
215   Объявляет — using std::swap;
216   Вызывает swap(data, other.data)
217   Вызывает swap(mark, other.mark)
219   Объявляет — size_type sz = my_size.load(std::memory_order_relaxed);
220   Вызывает my_size.store(other.my_size.load(std::memory_order_relaxed), std::memory_order_relaxed)
221   Вызывает other.my_size.store(sz, std::memory_order_relaxed)
```

<a id="sym-1831617"></a>

## tbb::detail::d1::concurrent_priority_queue::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 225 · function

```
allocator_type tbb::detail::d1::concurrent_priority_queue::get_allocator() const
```

Возвращает результат data.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает data.get_allocator()
```

<a id="sym-1831618"></a>

## tbb::detail::d1::concurrent_priority_queue::cpq_operation::cpq_operation

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 237 · function

```
tbb::detail::d1::concurrent_priority_queue::cpq_operation::cpq_operation(const value_type & value,operation_type t)
```

AST · строки 237–238

```
238 Инициализирует — : type(t), elem(const_cast<value_type*>(&value))
238 Пустое тело функции.
```

<a id="sym-1831619"></a>

## tbb::detail::d1::concurrent_priority_queue::functor::functor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 244 · function

```
tbb::detail::d1::concurrent_priority_queue::functor::functor()
```

AST · строки 244–244

```
244 Инициализирует — : my_cpq(nullptr)
244 Пустое тело функции.
```

<a id="sym-1831620"></a>

## tbb::detail::d1::concurrent_priority_queue::functor::functor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 245 · function

```
tbb::detail::d1::concurrent_priority_queue::functor::functor(concurrent_priority_queue * cpq)
```

AST · строки 245–245

```
245 Инициализирует — : my_cpq(cpq)
245 Пустое тело функции.
```

<a id="sym-1831621"></a>

## tbb::detail::d1::concurrent_priority_queue::functor::operator ()

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 247 · function

```
void tbb::detail::d1::concurrent_priority_queue::functor::operator ()(cpq_operation * op_list)
```

AST · строки 247–250

```
248 Вызывает __TBB_ASSERT(my_cpq != nullptr, "Invalid functor")
249 Вызывает my_cpq->handle_operations(op_list)
```

<a id="sym-1831622"></a>

## tbb::detail::d1::concurrent_priority_queue::handle_operations

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 253 · function

```
void tbb::detail::d1::concurrent_priority_queue::handle_operations(cpq_operation * op_list)
```

AST с фрагментами · строки 253–341

```
254 Вызывает call_itt_notify(acquired, this)
255 Объявляет — cpq_operation* tmp, *pop_list = nullptr;
256 Вызывает __TBB_ASSERT(mark == data.size(), nullptr)
259 Цикл с условием — while(op_list)
268   Вызывает call_itt_notify(acquired, &(op_list->status))
269   Вызывает __TBB_ASSERT(op_list->type != INVALID_OP, nullptr)
271   Записывает в tmp значение op_list
272   Записывает в op_list значение op_list->next.load(std::memory_order_relaxed)
273   Если (tmp->type == POP_OP)
274     Если (mark < data.size() && my_compare(data[0], data.back()))
278       Записывает в *(tmp->elem) значение std::move(data.back())
279       Вызывает my_size.store(my_size.load(std::memory_order_relaxed) - 1, std::memory_order_relaxed)
280       Вызывает tmp->status.store(uintptr_t(SUCCEEDED), std::memory_order_release)
282       Вызывает data.pop_back()
283       Вызывает __TBB_ASSERT(mark <= data.size(), nullptr)
284     Иначе
285       Вызывает tmp->next.store(pop_list, std::memory_order_relaxed)
286       Записывает в pop_list значение tmp
288   Иначе
289     Вызывает __TBB_ASSERT(tmp->type == PUSH_OP || tmp->type == PUSH_RVALUE_OP, "Unknown operation")
290     Ветка препроцессора — #if TBB_USE_EXCEPTIONS
291       Фрагмент с неоднозначным синтаксисом — try
294     Если (tmp->type == PUSH_OP)
295       Вызывает push_back_helper(*(tmp->elem))
296     Иначе
297       Вызывает data.push_back(std::move(*(tmp->elem)))
299     Вызывает my_size.store(my_size.load(std::memory_order_relaxed) + 1, std::memory_order_relaxed)
300     Вызывает tmp->status.store(uintptr_t(SUCCEEDED), std::memory_order_release)
302     Ветка препроцессора — #if TBB_USE_EXCEPTIONS
303       Вложенное определение — catch(...) {
311 Цикл с условием — while(pop_list)
312   Записывает в tmp значение pop_list
313   Записывает в pop_list значение pop_list->next.load(std::memory_order_relaxed)
314   Вызывает __TBB_ASSERT(tmp->type == POP_OP, nullptr)
315   Если (data.empty())
316     Вызывает tmp->status.store(uintptr_t(FAILED), std::memory_order_release)
317   Иначе
318     Вызывает __TBB_ASSERT(mark <= data.size(), nullptr)
319     Если (mark < data.size() && my_compare(data[0], data.back()))
323       Записывает в *(tmp->elem) значение std::move(data.back())
324       Вызывает my_size.store(my_size.load(std::memory_order_relaxed) - 1, std::memory_order_relaxed)
325       Вызывает tmp->status.store(uintptr_t(SUCCEEDED), std::memory_order_release)
326       Вызывает data.pop_back()
327     Иначе
328       Записывает в *(tmp->elem) значение std::move(data[0])
329       Вызывает my_size.store(my_size.load(std::memory_order_relaxed) - 1, std::memory_order_relaxed)
330       Вызывает tmp->status.store(uintptr_t(SUCCEEDED), std::memory_order_release)
331       Вызывает reheap()
338 Если (mark < data.size())
338   Вызывает heapify()
339 Вызывает __TBB_ASSERT(mark == data.size(), nullptr)
340 Вызывает call_itt_notify(releasing, this)
```

<a id="sym-1831623"></a>

## tbb::detail::d1::concurrent_priority_queue::heapify

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 344 · function

```
void tbb::detail::d1::concurrent_priority_queue::heapify()
```

AST · строки 344–359

```
345 Если (!mark && data.size() > 0)
345   Записывает в mark значение 1
346 Цикл — for (; mark < data.size(); ++mark)
348   Объявляет — size_type cur_pos = mark;
349   Объявляет — value_type to_place = std::move(data[mark]);
350   Тело цикла — do
351     Объявляет — size_type parent = (cur_pos - 1) >> 1;
352     Если (!my_compare(data[parent], to_place))
353       Выходит из ближайшего цикла или switch — break;
354     Записывает в data[cur_pos] значение std::move(data[parent])
355     Записывает в cur_pos значение parent
350   Условие продолжения — (cur_pos)
357   Записывает в data[cur_pos] значение std::move(to_place)
```

<a id="sym-1831624"></a>

## tbb::detail::d1::concurrent_priority_queue::reheap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 363 · function

```
void tbb::detail::d1::concurrent_priority_queue::reheap()
```

AST · строки 363–381

```
364 Объявляет — size_type cur_pos = 0, child = 1;
366 Цикл с условием — while(child < mark)
367   Объявляет — size_type target = child;
368   Если (child + 1 < mark && my_compare(data[child], data[child + 1]))
369     Операция — ++target
371   Если (my_compare(data[target], data.back()))
372     Выходит из ближайшего цикла или switch — break;
373   Записывает в data[cur_pos] значение std::move(data[target])
374   Записывает в cur_pos значение target
375   Записывает в child значение (cur_pos << 1) + 1
377 Если (cur_pos != data.size() - 1)
378   Записывает в data[cur_pos] значение std::move(data.back())
379 Вызывает data.pop_back()
380 Если (mark > data.size())
380   Записывает в mark значение data.size()
```

<a id="sym-1831625"></a>

## tbb::detail::d1::concurrent_priority_queue::push_back_helper

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 383 · function

```
void tbb::detail::d1::concurrent_priority_queue::push_back_helper(const T & value)
```

Передаёт управление push_back_helper_impl с аргументами value, std::is_copy_constructible<T>{}. Сам вызов записан как отдельная инструкция.

AST · строки 383–385

```
384 Вызывает push_back_helper_impl(value, std::is_copy_constructible<T>{})
```

<a id="sym-1831626"></a>

## tbb::detail::d1::concurrent_priority_queue::push_back_helper_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 387 · function

```
void tbb::detail::d1::concurrent_priority_queue::push_back_helper_impl(const T & value,std::true_type)
```

Передаёт управление data.push_back с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 387–389

```
388 Вызывает data.push_back(value)
```

<a id="sym-1831627"></a>

## tbb::detail::d1::concurrent_priority_queue::push_back_helper_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 391 · function

```
void tbb::detail::d1::concurrent_priority_queue::push_back_helper_impl(const T &,std::false_type)
```

AST · строки 391–393

```
392 Вызывает __TBB_ASSERT(false, "error: calling tbb::concurrent_priority_queue.push(const value_type&) for move-only type")
```

<a id="sym-1831628"></a>

## tbb::detail::d1::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 429 · function

```
bool tbb::detail::d1::operator ==(const concurrent_priority_queue & lhs,const concurrent_priority_queue & rhs)
```

Результат определяет оператор == для левого операнда lhs.data и правого операнда rhs.data.

AST · строки 429–433

```
432 Возвращает lhs.data == rhs.data
```

<a id="sym-1831629"></a>

## tbb::detail::d1::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 436 · function

```
bool tbb::detail::d1::operator !=(const concurrent_priority_queue & lhs,const concurrent_priority_queue & rhs)
```

AST · строки 436–440

```
439 Возвращает !(lhs == rhs)
```

<a id="sym-1831630"></a>

## tbb::detail::d1::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 451 · prototype

```
tbb::detail::d1::concurrent_priority_queue(It,It,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831631"></a>

## tbb::detail::d1::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 457 · prototype

```
tbb::detail::d1::concurrent_priority_queue(It,It,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831632"></a>

## tbb::detail::d1::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 465 · prototype

```
tbb::detail::d1::concurrent_priority_queue(std::initializer_list<T>,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831633"></a>

## tbb::detail::d1::concurrent_priority_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 470 · prototype

```
tbb::detail::d1::concurrent_priority_queue(std::initializer_list<T>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831634"></a>

## tbb::detail::d1::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_priority_queue.h, строка 476 · function

```
void tbb::detail::d1::swap(concurrent_priority_queue<T,Compare,Allocator> & lhs,concurrent_priority_queue<T,Compare,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 476–480

```
479 Вызывает lhs.swap(rhs)
```

<a id="sym-1831635"></a>

## tbb::detail::d2::internal_try_pop_impl

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 32 · function

```
std::pair<bool,ticket_type> tbb::detail::d2::internal_try_pop_impl(void * dst,QueueRep & queue,Allocator & alloc)
```

AST · строки 32–47

```
33 Объявляет — ticket_type ticket{};
34 Тело цикла — do
36   Записывает в ticket значение queue.head_counter.load(std::memory_order_acquire)
37   Тело цикла — do
38     Если (static_cast<std::ptrdiff_t>(queue.tail_counter.load(std::memory_order_relaxed) - ticket) <= 0)
40       Возвращает { false, ticket }
37   Условие продолжения — (!queue.head_counter.compare_exchange_strong(ticket, ticket + 1))
34 Условие продолжения — (!queue.choose(ticket).pop(dst, ticket, queue, alloc))
46 Возвращает { true, ticket }
```

<a id="sym-1831636"></a>

## tbb::detail::d2::concurrent_queue::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 71 · function

```
tbb::detail::d2::concurrent_queue::concurrent_queue()
```

AST · строки 71–71

```
71 Инициализирует — : concurrent_queue(allocator_type())
71 Пустое тело функции.
```

<a id="sym-1831637"></a>

## tbb::detail::d2::concurrent_queue::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 73 · function

```
tbb::detail::d2::concurrent_queue::concurrent_queue(const allocator_type & a)
```

AST · строки 73–83

```
73 Инициализирует — : my_allocator(a), my_queue_representation(nullptr)
76 Записывает в my_queue_representation значение static_cast<queue_representation_type*>(r1::cache_aligned_allocate(sizeof(queue_representation_type)))
77 Вызывает queue_allocator_traits::construct(my_allocator, my_queue_representation)
79 Вызывает __TBB_ASSERT(is_aligned(my_queue_representation, max_nfs_size), "alignment error" )
80 Вызывает __TBB_ASSERT(is_aligned(&my_queue_representation->head_counter, max_nfs_size), "alignment error" )
81 Вызывает __TBB_ASSERT(is_aligned(&my_queue_representation->tail_counter, max_nfs_size), "alignment error" )
82 Вызывает __TBB_ASSERT(is_aligned(&my_queue_representation->array, max_nfs_size), "alignment error" )
```

<a id="sym-1831638"></a>

## tbb::detail::d2::concurrent_queue::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 86 · function

```
tbb::detail::d2::concurrent_queue::concurrent_queue(InputIterator begin,InputIterator end,const allocator_type & a=allocator_type ())
```

AST · строки 86–91

```
86 Инициализирует — : concurrent_queue(a)
89 Цикл — for (; begin != end; ++begin)
90   Вызывает push(*begin)
```

<a id="sym-1831639"></a>

## tbb::detail::d2::concurrent_queue::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 93 · function

```
tbb::detail::d2::concurrent_queue::concurrent_queue(std::initializer_list<value_type> init,const allocator_type & alloc=allocator_type ())
```

AST · строки 93–95

```
93 Инициализирует — : concurrent_queue(init.begin(), init.end(), alloc)
95 Пустое тело функции.
```

<a id="sym-1831640"></a>

## tbb::detail::d2::concurrent_queue::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 97 · function

```
tbb::detail::d2::concurrent_queue::concurrent_queue(const concurrent_queue & src,const allocator_type & a)
```

AST · строки 97–101

```
97 Инициализирует — : concurrent_queue(a)
100 Вызывает my_queue_representation->assign(*src.my_queue_representation, my_allocator, copy_construct_item)
```

<a id="sym-1831641"></a>

## tbb::detail::d2::concurrent_queue::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 103 · function

```
tbb::detail::d2::concurrent_queue::concurrent_queue(const concurrent_queue & src)
```

AST · строки 103–107

```
103 Инициализирует — : concurrent_queue(queue_allocator_traits::select_on_container_copy_construction(src.get_allocator()))
106 Вызывает my_queue_representation->assign(*src.my_queue_representation, my_allocator, copy_construct_item)
```

<a id="sym-1831642"></a>

## tbb::detail::d2::concurrent_queue::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 110 · function

```
tbb::detail::d2::concurrent_queue::concurrent_queue(concurrent_queue && src)
```

AST · строки 110–114

```
110 Инициализирует — : concurrent_queue(std::move(src.my_allocator))
113 Вызывает internal_swap(src)
```

<a id="sym-1831643"></a>

## tbb::detail::d2::concurrent_queue::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 116 · function

```
tbb::detail::d2::concurrent_queue::concurrent_queue(concurrent_queue && src,const allocator_type & a)
```

AST · строки 116–128

```
116 Инициализирует — : concurrent_queue(a)
121 Если (my_allocator == src.my_allocator)
122   Вызывает internal_swap(src)
123 Иначе
125   Вызывает my_queue_representation->assign(*src.my_queue_representation, my_allocator, move_construct_item)
126   Вызывает src.clear()
```

<a id="sym-1831644"></a>

## tbb::detail::d2::concurrent_queue::~concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 131 · function

```
tbb::detail::d2::concurrent_queue::~concurrent_queue()
```

AST · строки 131–136

```
132 Вызывает clear()
133 Вызывает my_queue_representation->clear(my_allocator)
134 Вызывает queue_allocator_traits::destroy(my_allocator, my_queue_representation)
135 Вызывает r1::cache_aligned_deallocate(my_queue_representation)
```

<a id="sym-1831645"></a>

## tbb::detail::d2::concurrent_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 138 · function

```
concurrent_queue & tbb::detail::d2::concurrent_queue::operator =(const concurrent_queue & other)
```

Границы Ctags · строки 138–146

```
140 Если (my_queue_representation != other.my_queue_representation)
141   Вызывает clear()
142   Записывает в my_allocator значение other.my_allocator
143   Вызывает my_queue_representation->assign(*other.my_queue_representation, my_allocator, copy_construct_item)
145 Возвращает *this
```

<a id="sym-1831646"></a>

## tbb::detail::d2::concurrent_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 148 · function

```
concurrent_queue & tbb::detail::d2::concurrent_queue::operator =(concurrent_queue && other)
```

Границы Ctags · строки 148–161

```
150 Если (my_queue_representation != other.my_queue_representation)
151   Вызывает clear()
152   Если (my_allocator == other.my_allocator)
153     Вызывает internal_swap(other)
154   Иначе
155     Вызывает my_queue_representation->assign(*other.my_queue_representation, other.my_allocator, move_construct_item)
156     Вызывает other.clear()
157     Записывает в my_allocator значение std::move(other.my_allocator)
160 Возвращает *this
```

<a id="sym-1831647"></a>

## tbb::detail::d2::concurrent_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 163 · function

```
concurrent_queue & tbb::detail::d2::concurrent_queue::operator =(std::initializer_list<value_type> init)
```

Границы Ctags · строки 163–166

```
164 Вызывает assign(init)
165 Возвращает *this
```

<a id="sym-1831648"></a>

## tbb::detail::d2::concurrent_queue::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 169 · function

```
void tbb::detail::d2::concurrent_queue::assign(InputIterator first,InputIterator last)
```

AST · строки 169–173

```
170 Объявляет — concurrent_queue src(first, last);
171 Вызывает clear()
172 Вызывает my_queue_representation->assign(*src.my_queue_representation, my_allocator, move_construct_item)
```

<a id="sym-1831649"></a>

## tbb::detail::d2::concurrent_queue::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 175 · function

```
void tbb::detail::d2::concurrent_queue::assign(std::initializer_list<value_type> init)
```

AST · строки 175–177

```
176 Вызывает assign(init.begin(), init.end())
```

<a id="sym-1831650"></a>

## tbb::detail::d2::concurrent_queue::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 179 · function

```
void tbb::detail::d2::concurrent_queue::swap(concurrent_queue & other)
```

AST · строки 179–183

```
181 Вызывает __TBB_ASSERT(my_allocator == other.my_allocator, "unequal allocators")
182 Вызывает internal_swap(other)
```

<a id="sym-1831651"></a>

## tbb::detail::d2::concurrent_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 186 · function

```
void tbb::detail::d2::concurrent_queue::push(const T & value)
```

Передаёт управление internal_push с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 186–188

```
187 Вызывает internal_push(value)
```

<a id="sym-1831652"></a>

## tbb::detail::d2::concurrent_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 190 · function

```
void tbb::detail::d2::concurrent_queue::push(T && value)
```

AST · строки 190–192

```
191 Вызывает internal_push(std::move(value))
```

<a id="sym-1831653"></a>

## tbb::detail::d2::concurrent_queue::emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 195 · function

```
void tbb::detail::d2::concurrent_queue::emplace(Args &&...args)
```

AST · строки 195–197

```
196 Вызывает internal_push(std::forward<Args>(args)...)
```

<a id="sym-1831654"></a>

## tbb::detail::d2::concurrent_queue::try_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 202 · function

```
bool tbb::detail::d2::concurrent_queue::try_pop(T & result)
```

Возвращает результат internal_try_pop с аргументами &result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает internal_try_pop(&result)
```

<a id="sym-1831655"></a>

## tbb::detail::d2::concurrent_queue::unsafe_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 207 · function

```
size_type tbb::detail::d2::concurrent_queue::unsafe_size() const
```

AST · строки 207–210

```
208 Объявляет — std::ptrdiff_t size = my_queue_representation->size();
209 Возвращает size < 0 ? 0 : size_type(size)
```

<a id="sym-1831656"></a>

## tbb::detail::d2::concurrent_queue::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 213 · function

```
__TBB_nodiscard bool tbb::detail::d2::concurrent_queue::empty() const
```

Возвращает результат my_queue_representation->empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–215

```
214 Возвращает my_queue_representation->empty()
```

<a id="sym-1831657"></a>

## tbb::detail::d2::concurrent_queue::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 218 · function

```
void tbb::detail::d2::concurrent_queue::clear()
```

Передаёт управление my_queue_representation->clear с аргументами my_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 218–220

```
219 Вызывает my_queue_representation->clear(my_allocator)
```

<a id="sym-1831658"></a>

## tbb::detail::d2::concurrent_queue::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 223 · function

```
allocator_type tbb::detail::d2::concurrent_queue::get_allocator() const
```

AST · строки 223–223

```
223 Возвращает my_allocator
```

<a id="sym-1831659"></a>

## tbb::detail::d2::concurrent_queue::unsafe_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 229 · function

```
iterator tbb::detail::d2::concurrent_queue::unsafe_begin()
```

AST · строки 229–229

```
229 Возвращает concurrent_queue_iterator_provider::get<iterator>(*this)
```

<a id="sym-1831660"></a>

## tbb::detail::d2::concurrent_queue::unsafe_end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 230 · function

```
iterator tbb::detail::d2::concurrent_queue::unsafe_end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает iterator()
```

<a id="sym-1831661"></a>

## tbb::detail::d2::concurrent_queue::unsafe_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 231 · function

```
const_iterator tbb::detail::d2::concurrent_queue::unsafe_begin() const
```

AST · строки 231–231

```
231 Возвращает concurrent_queue_iterator_provider::get<const_iterator>(*this)
```

<a id="sym-1831662"></a>

## tbb::detail::d2::concurrent_queue::unsafe_end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 232 · function

```
const_iterator tbb::detail::d2::concurrent_queue::unsafe_end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает const_iterator()
```

<a id="sym-1831663"></a>

## tbb::detail::d2::concurrent_queue::unsafe_cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 233 · function

```
const_iterator tbb::detail::d2::concurrent_queue::unsafe_cbegin() const
```

AST · строки 233–233

```
233 Возвращает concurrent_queue_iterator_provider::get<const_iterator>(*this)
```

<a id="sym-1831664"></a>

## tbb::detail::d2::concurrent_queue::unsafe_cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 234 · function

```
const_iterator tbb::detail::d2::concurrent_queue::unsafe_cend() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает const_iterator()
```

<a id="sym-1831665"></a>

## tbb::detail::d2::concurrent_queue::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 237 · function

```
void tbb::detail::d2::concurrent_queue::internal_swap(concurrent_queue & src)
```

AST · строки 237–240

```
238 Объявляет — using std::swap;
239 Вызывает swap(my_queue_representation, src.my_queue_representation)
```

<a id="sym-1831666"></a>

## tbb::detail::d2::concurrent_queue::internal_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 243 · function

```
void tbb::detail::d2::concurrent_queue::internal_push(Args &&...args)
```

AST · строки 243–246

```
244 Объявляет — ticket_type k = my_queue_representation->tail_counter++;
245 Вызывает my_queue_representation->choose(k).push(k, *my_queue_representation, my_allocator, std::forward<Args>(args)...)
```

<a id="sym-1831667"></a>

## tbb::detail::d2::concurrent_queue::internal_try_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 248 · function

```
bool tbb::detail::d2::concurrent_queue::internal_try_pop(void * dst)
```

AST · строки 248–250

```
249 Возвращает internal_try_pop_impl(dst, *my_queue_representation, my_allocator).first
```

<a id="sym-1831668"></a>

## tbb::detail::d2::concurrent_queue::copy_construct_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 255 · function

```
void tbb::detail::d2::concurrent_queue::copy_construct_item(T * location,const void * src)
```

AST · строки 255–259

```
257 Операция — new (location) value_type(*static_cast<const value_type*>(src))
```

<a id="sym-1831669"></a>

## tbb::detail::d2::concurrent_queue::move_construct_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 261 · function

```
void tbb::detail::d2::concurrent_queue::move_construct_item(T * location,const void * src)
```

AST · строки 261–264

```
263 Операция — new (location) value_type(std::move(*static_cast<value_type*>(const_cast<void*>(src))))
```

<a id="sym-1831670"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 269 · function

```
void tbb::detail::d2::swap(concurrent_queue & lhs,concurrent_queue & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 269–271

```
270 Вызывает lhs.swap(rhs)
```

<a id="sym-1831671"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 273 · function

```
bool tbb::detail::d2::operator ==(const concurrent_queue & lhs,const concurrent_queue & rhs)
```

AST · строки 273–275

```
274 Возвращает lhs.unsafe_size() == rhs.unsafe_size() && std::equal(lhs.unsafe_begin(), lhs.unsafe_end(), rhs.unsafe_begin())
```

<a id="sym-1831672"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 278 · function

```
bool tbb::detail::d2::operator !=(const concurrent_queue & lhs,const concurrent_queue & rhs)
```

AST · строки 278–280

```
279 Возвращает !(lhs == rhs)
```

<a id="sym-1831673"></a>

## tbb::detail::d2::concurrent_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 289 · prototype

```
tbb::detail::d2::concurrent_queue(It,It,Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831674"></a>

## tbb::detail::r1::allocate_bounded_queue_rep

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 305 · prototype

```
TBB_EXPORT std::uint8_t * __TBB_EXPORTED_FUNC tbb::detail::r1::allocate_bounded_queue_rep(std::size_t queue_rep_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831675"></a>

## tbb::detail::r1::deallocate_bounded_queue_rep

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 306 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::deallocate_bounded_queue_rep(std::uint8_t * mem,std::size_t queue_rep_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831676"></a>

## tbb::detail::r1::abort_bounded_queue_monitors

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 307 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::abort_bounded_queue_monitors(concurrent_monitor * monitors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831677"></a>

## tbb::detail::r1::notify_bounded_queue_monitor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 308 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::notify_bounded_queue_monitor(concurrent_monitor * monitors,std::size_t monitor_tag,std::size_t ticket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831678"></a>

## tbb::detail::r1::wait_bounded_queue_monitor

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 310 · prototype

```
TBB_EXPORT void __TBB_EXPORTED_FUNC tbb::detail::r1::wait_bounded_queue_monitor(concurrent_monitor * monitors,std::size_t monitor_tag,std::ptrdiff_t target,d1::delegate_base & predicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831679"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_wait

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 327 · function

```
void tbb::detail::d2::concurrent_bounded_queue::internal_wait(r1::concurrent_monitor * monitors,std::size_t monitor_tag,std::ptrdiff_t target,FuncType pred)
```

AST · строки 327–330

```
328 Объявляет — d1::delegated_function<FuncType> func(pred);
329 Вызывает r1::wait_bounded_queue_monitor(monitors, monitor_tag, target, func)
```

<a id="sym-1831680"></a>

## tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 345 · function

```
tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue()
```

AST · строки 345–345

```
345 Инициализирует — : concurrent_bounded_queue(allocator_type())
345 Пустое тело функции.
```

<a id="sym-1831681"></a>

## tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 347 · function

```
tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue(const allocator_type & a)
```

AST · строки 347–360

```
347 Инициализирует — : my_allocator(a), my_capacity(0), my_abort_counter(0), my_queue_representation(nullptr)
350 Записывает в my_queue_representation значение reinterpret_cast<queue_representation_type*>( r1::allocate_bounded_queue_rep(sizeof(queue_representation_type)))
352 Записывает в my_monitors значение reinterpret_cast<r1::concurrent_monitor*>(my_queue_representation + 1)
353 Вызывает queue_allocator_traits::construct(my_allocator, my_queue_representation)
354 Записывает в my_capacity значение std::size_t(-1) / (queue_representation_type::item_size > 1 ? queue_representation_type::item_size : 2)
356 Вызывает __TBB_ASSERT(is_aligned(my_queue_representation, max_nfs_size), "alignment error" )
357 Вызывает __TBB_ASSERT(is_aligned(&my_queue_representation->head_counter, max_nfs_size), "alignment error" )
358 Вызывает __TBB_ASSERT(is_aligned(&my_queue_representation->tail_counter, max_nfs_size), "alignment error" )
359 Вызывает __TBB_ASSERT(is_aligned(&my_queue_representation->array, max_nfs_size), "alignment error" )
```

<a id="sym-1831682"></a>

## tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 363 · function

```
tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue(InputIterator begin,InputIterator end,const allocator_type & a=allocator_type ())
```

AST · строки 363–368

```
363 Инициализирует — : concurrent_bounded_queue(a)
366 Цикл — for (; begin != end; ++begin)
367   Вызывает push(*begin)
```

<a id="sym-1831683"></a>

## tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 370 · function

```
tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue(std::initializer_list<value_type> init,const allocator_type & alloc=allocator_type ())
```

AST · строки 370–372

```
370 Инициализирует — : concurrent_bounded_queue(init.begin(), init.end(), alloc)
372 Пустое тело функции.
```

<a id="sym-1831684"></a>

## tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 374 · function

```
tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue(const concurrent_bounded_queue & src,const allocator_type & a)
```

AST · строки 374–379

```
374 Инициализирует — : concurrent_bounded_queue(a)
377 Записывает в my_capacity значение src.my_capacity
378 Вызывает my_queue_representation->assign(*src.my_queue_representation, my_allocator, copy_construct_item)
```

<a id="sym-1831685"></a>

## tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 381 · function

```
tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue(const concurrent_bounded_queue & src)
```

AST · строки 381–386

```
381 Инициализирует — : concurrent_bounded_queue(queue_allocator_traits::select_on_container_copy_construction(src.get_allocator()))
384 Записывает в my_capacity значение src.my_capacity
385 Вызывает my_queue_representation->assign(*src.my_queue_representation, my_allocator, copy_construct_item)
```

<a id="sym-1831686"></a>

## tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 389 · function

```
tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue(concurrent_bounded_queue && src)
```

AST · строки 389–393

```
389 Инициализирует — : concurrent_bounded_queue(std::move(src.my_allocator))
392 Вызывает internal_swap(src)
```

<a id="sym-1831687"></a>

## tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 395 · function

```
tbb::detail::d2::concurrent_bounded_queue::concurrent_bounded_queue(concurrent_bounded_queue && src,const allocator_type & a)
```

AST · строки 395–407

```
395 Инициализирует — : concurrent_bounded_queue(a)
400 Если (my_allocator == src.my_allocator)
401   Вызывает internal_swap(src)
402 Иначе
404   Вызывает my_queue_representation->assign(*src.my_queue_representation, my_allocator, move_construct_item)
405   Вызывает src.clear()
```

<a id="sym-1831688"></a>

## tbb::detail::d2::concurrent_bounded_queue::~concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 410 · function

```
tbb::detail::d2::concurrent_bounded_queue::~concurrent_bounded_queue()
```

AST · строки 410–416

```
411 Вызывает clear()
412 Вызывает my_queue_representation->clear(my_allocator)
413 Вызывает queue_allocator_traits::destroy(my_allocator, my_queue_representation)
414 Вызывает r1::deallocate_bounded_queue_rep(reinterpret_cast<std::uint8_t*>(my_queue_representation), sizeof(queue_representation_type))
```

<a id="sym-1831689"></a>

## tbb::detail::d2::concurrent_bounded_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 418 · function

```
concurrent_bounded_queue & tbb::detail::d2::concurrent_bounded_queue::operator =(const concurrent_bounded_queue & other)
```

Границы Ctags · строки 418–427

```
420 Если (my_queue_representation != other.my_queue_representation)
421   Вызывает clear()
422   Записывает в my_allocator значение other.my_allocator
423   Записывает в my_capacity значение other.my_capacity
424   Вызывает my_queue_representation->assign(*other.my_queue_representation, my_allocator, copy_construct_item)
426 Возвращает *this
```

<a id="sym-1831690"></a>

## tbb::detail::d2::concurrent_bounded_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 429 · function

```
concurrent_bounded_queue & tbb::detail::d2::concurrent_bounded_queue::operator =(concurrent_bounded_queue && other)
```

Границы Ctags · строки 429–443

```
431 Если (my_queue_representation != other.my_queue_representation)
432   Вызывает clear()
433   Если (my_allocator == other.my_allocator)
434     Вызывает internal_swap(other)
435   Иначе
436     Вызывает my_queue_representation->assign(*other.my_queue_representation, other.my_allocator, move_construct_item)
437     Вызывает other.clear()
438     Записывает в my_allocator значение std::move(other.my_allocator)
439     Записывает в my_capacity значение other.my_capacity
442 Возвращает *this
```

<a id="sym-1831691"></a>

## tbb::detail::d2::concurrent_bounded_queue::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 445 · function

```
concurrent_bounded_queue & tbb::detail::d2::concurrent_bounded_queue::operator =(std::initializer_list<value_type> init)
```

Границы Ctags · строки 445–448

```
446 Вызывает assign(init)
447 Возвращает *this
```

<a id="sym-1831692"></a>

## tbb::detail::d2::concurrent_bounded_queue::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 451 · function

```
void tbb::detail::d2::concurrent_bounded_queue::assign(InputIterator first,InputIterator last)
```

AST · строки 451–455

```
452 Объявляет — concurrent_bounded_queue src(first, last);
453 Вызывает clear()
454 Вызывает my_queue_representation->assign(*src.my_queue_representation, my_allocator, move_construct_item)
```

<a id="sym-1831693"></a>

## tbb::detail::d2::concurrent_bounded_queue::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 457 · function

```
void tbb::detail::d2::concurrent_bounded_queue::assign(std::initializer_list<value_type> init)
```

AST · строки 457–459

```
458 Вызывает assign(init.begin(), init.end())
```

<a id="sym-1831694"></a>

## tbb::detail::d2::concurrent_bounded_queue::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 461 · function

```
void tbb::detail::d2::concurrent_bounded_queue::swap(concurrent_bounded_queue & other)
```

AST · строки 461–465

```
463 Вызывает __TBB_ASSERT(my_allocator == other.my_allocator, "unequal allocators")
464 Вызывает internal_swap(other)
```

<a id="sym-1831695"></a>

## tbb::detail::d2::concurrent_bounded_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 468 · function

```
void tbb::detail::d2::concurrent_bounded_queue::push(const T & value)
```

Передаёт управление internal_push с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 468–470

```
469 Вызывает internal_push(value)
```

<a id="sym-1831696"></a>

## tbb::detail::d2::concurrent_bounded_queue::push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 472 · function

```
void tbb::detail::d2::concurrent_bounded_queue::push(T && value)
```

AST · строки 472–474

```
473 Вызывает internal_push(std::move(value))
```

<a id="sym-1831697"></a>

## tbb::detail::d2::concurrent_bounded_queue::try_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 479 · function

```
bool tbb::detail::d2::concurrent_bounded_queue::try_push(const T & value)
```

Возвращает результат internal_push_if_not_full с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–481

```
480 Возвращает internal_push_if_not_full(value)
```

<a id="sym-1831698"></a>

## tbb::detail::d2::concurrent_bounded_queue::try_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 483 · function

```
bool tbb::detail::d2::concurrent_bounded_queue::try_push(T && value)
```

AST · строки 483–485

```
484 Возвращает internal_push_if_not_full(std::move(value))
```

<a id="sym-1831699"></a>

## tbb::detail::d2::concurrent_bounded_queue::emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 488 · function

```
void tbb::detail::d2::concurrent_bounded_queue::emplace(Args &&...args)
```

AST · строки 488–490

```
489 Вызывает internal_push(std::forward<Args>(args)...)
```

<a id="sym-1831700"></a>

## tbb::detail::d2::concurrent_bounded_queue::try_emplace

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 493 · function

```
bool tbb::detail::d2::concurrent_bounded_queue::try_emplace(Args &&...args)
```

AST · строки 493–495

```
494 Возвращает internal_push_if_not_full(std::forward<Args>(args)...)
```

<a id="sym-1831701"></a>

## tbb::detail::d2::concurrent_bounded_queue::pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 498 · function

```
void tbb::detail::d2::concurrent_bounded_queue::pop(T & result)
```

Передаёт управление internal_pop с аргументами &result. Сам вызов записан как отдельная инструкция.

AST · строки 498–500

```
499 Вызывает internal_pop(&result)
```

<a id="sym-1831702"></a>

## tbb::detail::d2::concurrent_bounded_queue::try_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 504 · function

```
bool tbb::detail::d2::concurrent_bounded_queue::try_pop(T & result)
```

Возвращает результат internal_pop_if_present с аргументами &result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–506

```
505 Возвращает internal_pop_if_present(&result)
```

<a id="sym-1831703"></a>

## tbb::detail::d2::concurrent_bounded_queue::abort

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 508 · function

```
void tbb::detail::d2::concurrent_bounded_queue::abort()
```

Передаёт управление internal_abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 508–510

```
509 Вызывает internal_abort()
```

<a id="sym-1831704"></a>

## tbb::detail::d2::concurrent_bounded_queue::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 513 · function

```
std::ptrdiff_t tbb::detail::d2::concurrent_bounded_queue::size() const
```

Возвращает результат my_queue_representation->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–515

```
514 Возвращает my_queue_representation->size()
```

<a id="sym-1831705"></a>

## tbb::detail::d2::concurrent_bounded_queue::set_capacity

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 517 · function

```
void tbb::detail::d2::concurrent_bounded_queue::set_capacity(size_type new_capacity)
```

AST · строки 517–520

```
518 Объявляет — std::ptrdiff_t c = new_capacity < 0 ? infinite_capacity : new_capacity;
519 Записывает в my_capacity значение c
```

<a id="sym-1831706"></a>

## tbb::detail::d2::concurrent_bounded_queue::capacity

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 522 · function

```
size_type tbb::detail::d2::concurrent_bounded_queue::capacity() const
```

AST · строки 522–524

```
523 Возвращает my_capacity
```

<a id="sym-1831707"></a>

## tbb::detail::d2::concurrent_bounded_queue::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 527 · function

```
__TBB_nodiscard bool tbb::detail::d2::concurrent_bounded_queue::empty() const
```

Возвращает результат my_queue_representation->empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–529

```
528 Возвращает my_queue_representation->empty()
```

<a id="sym-1831708"></a>

## tbb::detail::d2::concurrent_bounded_queue::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 532 · function

```
void tbb::detail::d2::concurrent_bounded_queue::clear()
```

Передаёт управление my_queue_representation->clear с аргументами my_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 532–534

```
533 Вызывает my_queue_representation->clear(my_allocator)
```

<a id="sym-1831709"></a>

## tbb::detail::d2::concurrent_bounded_queue::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 537 · function

```
allocator_type tbb::detail::d2::concurrent_bounded_queue::get_allocator() const
```

AST · строки 537–537

```
537 Возвращает my_allocator
```

<a id="sym-1831710"></a>

## tbb::detail::d2::concurrent_bounded_queue::unsafe_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 543 · function

```
iterator tbb::detail::d2::concurrent_bounded_queue::unsafe_begin()
```

AST · строки 543–543

```
543 Возвращает concurrent_queue_iterator_provider::get<iterator>(*this)
```

<a id="sym-1831711"></a>

## tbb::detail::d2::concurrent_bounded_queue::unsafe_end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 544 · function

```
iterator tbb::detail::d2::concurrent_bounded_queue::unsafe_end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–544

```
544 Возвращает iterator()
```

<a id="sym-1831712"></a>

## tbb::detail::d2::concurrent_bounded_queue::unsafe_begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 545 · function

```
const_iterator tbb::detail::d2::concurrent_bounded_queue::unsafe_begin() const
```

AST · строки 545–545

```
545 Возвращает concurrent_queue_iterator_provider::get<const_iterator>(*this)
```

<a id="sym-1831713"></a>

## tbb::detail::d2::concurrent_bounded_queue::unsafe_end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 546 · function

```
const_iterator tbb::detail::d2::concurrent_bounded_queue::unsafe_end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–546

```
546 Возвращает const_iterator()
```

<a id="sym-1831714"></a>

## tbb::detail::d2::concurrent_bounded_queue::unsafe_cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 547 · function

```
const_iterator tbb::detail::d2::concurrent_bounded_queue::unsafe_cbegin() const
```

AST · строки 547–547

```
547 Возвращает concurrent_queue_iterator_provider::get<const_iterator>(*this)
```

<a id="sym-1831715"></a>

## tbb::detail::d2::concurrent_bounded_queue::unsafe_cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 548 · function

```
const_iterator tbb::detail::d2::concurrent_bounded_queue::unsafe_cend() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает const_iterator()
```

<a id="sym-1831716"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 551 · function

```
void tbb::detail::d2::concurrent_bounded_queue::internal_swap(concurrent_bounded_queue & src)
```

AST · строки 551–556

```
552 Объявляет — using std::swap;
553 Вызывает swap(my_queue_representation, src.my_queue_representation)
554 Вызывает swap(my_capacity, src.my_capacity)
555 Вызывает swap(my_monitors, src.my_monitors)
```

<a id="sym-1831717"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_push

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 561 · function

```
void tbb::detail::d2::concurrent_bounded_queue::internal_push(Args &&...args)
```

AST · строки 561–585

```
562 Объявляет — unsigned old_abort_counter = my_abort_counter.load(std::memory_order_relaxed);
563 Объявляет — ticket_type ticket = my_queue_representation->tail_counter++;
564 Объявляет — std::ptrdiff_t target = ticket - my_capacity;
566 Если (static_cast<std::ptrdiff_t>(my_queue_representation->head_counter.load(std::memory_order_relaxed)) <= target)
567   Объявляет — auto pred = [&] { if (my_abort_counter.load(std::memory_order_relaxed) != old_abort_counter) { throw_exception(exception_id::user_abort); } return static_cast<std::ptrdiff_t>(my_queue_representation->head_counter.load(std::memory_order_relaxed)) <= target; };
575   Вызывает try_call( [&] { internal_wait(my_monitors, cbq_slots_avail_tag, target, pred); }).on_exception( [&] { my_queue_representation->choose(ticket).abort_push(ticket, *my_queue_representation, my_allocator); })
582 Вызывает __TBB_ASSERT((static_cast<std::ptrdiff_t>(my_queue_representation->head_counter.load(std::memory_order_relaxed)) > target), nullptr)
583 Вызывает my_queue_representation->choose(ticket).push(ticket, *my_queue_representation, my_allocator, std::forward<Args>(args)...)
584 Вызывает r1::notify_bounded_queue_monitor(my_monitors, cbq_items_avail_tag, ticket)
```

<a id="sym-1831718"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_push::__anonf8d8678a0102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 567 · function

```
tbb::detail::d2::concurrent_bounded_queue::internal_push::__anonf8d8678a0102
```

Лямбда AST · строки 567–573

```
567 Захват лямбды — [&]
568 Если (my_abort_counter.load(std::memory_order_relaxed) != old_abort_counter)
569   Вызывает throw_exception(exception_id::user_abort)
572 Возвращает static_cast<std::ptrdiff_t>(my_queue_representation->head_counter.load(std::memory_order_relaxed)) <= target
```

<a id="sym-1831719"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_push::__anonf8d8678a0202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 575 · function

```
tbb::detail::d2::concurrent_bounded_queue::internal_push::__anonf8d8678a0202
```

Лямбда AST · строки 575–577

```
575 Захват лямбды — [&]
576 Вызывает internal_wait(my_monitors, cbq_slots_avail_tag, target, pred)
```

<a id="sym-1831720"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_push::__anonf8d8678a0302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 577 · function

```
tbb::detail::d2::concurrent_bounded_queue::internal_push::__anonf8d8678a0302
```

Лямбда AST · строки 577–579

```
577 Захват лямбды — [&]
578 Вызывает my_queue_representation->choose(ticket).abort_push(ticket, *my_queue_representation, my_allocator)
```

<a id="sym-1831721"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_push_if_not_full

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 588 · function

```
bool tbb::detail::d2::concurrent_bounded_queue::internal_push_if_not_full(Args &&...args)
```

AST · строки 588–602

```
589 Объявляет — ticket_type ticket = my_queue_representation->tail_counter.load(std::memory_order_relaxed);
590 Тело цикла — do
591   Если (static_cast<std::ptrdiff_t>(ticket - my_queue_representation->head_counter.load(std::memory_order_relaxed)) >= my_capacity)
593     Возвращает false
590 Условие продолжения — (!my_queue_representation->tail_counter.compare_exchange_strong(ticket, ticket + 1))
599 Вызывает my_queue_representation->choose(ticket).push(ticket, *my_queue_representation, my_allocator, std::forward<Args>(args)...)
600 Вызывает r1::notify_bounded_queue_monitor(my_monitors, cbq_items_avail_tag, ticket)
601 Возвращает true
```

<a id="sym-1831722"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_pop

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 604 · function

```
void tbb::detail::d2::concurrent_bounded_queue::internal_pop(void * dst)
```

AST · строки 604–630

```
605 Объявляет — std::ptrdiff_t target;
607 Объявляет — unsigned old_abort_counter = my_abort_counter.load(std::memory_order_relaxed);
609 Тело цикла — do
610   Записывает в target значение my_queue_representation->head_counter++
611   Если (static_cast<std::ptrdiff_t>(my_queue_representation->tail_counter.load(std::memory_order_relaxed)) <= target)
612     Объявляет — auto pred = [&] { if (my_abort_counter.load(std::memory_order_relaxed) != old_abort_counter) { throw_exception(exception_id::user_abort); } return static_cast<std::ptrdiff_t>(my_queue_representation->tail_counter.load(std::memory_order_relaxed)) <= target; };
620     Вызывает try_call( [&] { internal_wait(my_monitors, cbq_items_avail_tag, target, pred); }).on_exception( [&] { my_queue_representation->head_counter--; })
626   Вызывает __TBB_ASSERT(static_cast<std::ptrdiff_t>(my_queue_representation->tail_counter.load(std::memory_order_relaxed)) > target, nullptr)
609 Условие продолжения — (!my_queue_representation->choose(target).pop(dst, target, *my_queue_representation, my_allocator))
629 Вызывает r1::notify_bounded_queue_monitor(my_monitors, cbq_slots_avail_tag, target)
```

<a id="sym-1831723"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_pop::__anonf8d8678a0402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 612 · function

```
tbb::detail::d2::concurrent_bounded_queue::internal_pop::__anonf8d8678a0402
```

Лямбда AST · строки 612–618

```
612 Захват лямбды — [&]
613 Если (my_abort_counter.load(std::memory_order_relaxed) != old_abort_counter)
614   Вызывает throw_exception(exception_id::user_abort)
617 Возвращает static_cast<std::ptrdiff_t>(my_queue_representation->tail_counter.load(std::memory_order_relaxed)) <= target
```

<a id="sym-1831724"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_pop::__anonf8d8678a0502

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 620 · function

```
tbb::detail::d2::concurrent_bounded_queue::internal_pop::__anonf8d8678a0502
```

Лямбда AST · строки 620–622

```
620 Захват лямбды — [&]
621 Вызывает internal_wait(my_monitors, cbq_items_avail_tag, target, pred)
```

<a id="sym-1831725"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_pop::__anonf8d8678a0602

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 622 · function

```
tbb::detail::d2::concurrent_bounded_queue::internal_pop::__anonf8d8678a0602
```

Лямбда AST · строки 622–624

```
622 Захват лямбды — [&]
623 Операция — my_queue_representation->head_counter--
```

<a id="sym-1831726"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_pop_if_present

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 632 · function

```
bool tbb::detail::d2::concurrent_bounded_queue::internal_pop_if_present(void * dst)
```

AST · строки 632–641

```
633 Объявляет — bool present{};
634 Объявляет — ticket_type ticket{};
635 Записывает в std::tie(present, ticket) значение internal_try_pop_impl(dst, *my_queue_representation, my_allocator)
637 Если (present)
638   Вызывает r1::notify_bounded_queue_monitor(my_monitors, cbq_slots_avail_tag, ticket)
640 Возвращает present
```

<a id="sym-1831727"></a>

## tbb::detail::d2::concurrent_bounded_queue::internal_abort

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 643 · function

```
void tbb::detail::d2::concurrent_bounded_queue::internal_abort()
```

AST · строки 643–646

```
644 Операция — ++my_abort_counter
645 Вызывает r1::abort_bounded_queue_monitors(my_monitors)
```

<a id="sym-1831728"></a>

## tbb::detail::d2::concurrent_bounded_queue::copy_construct_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 648 · function

```
void tbb::detail::d2::concurrent_bounded_queue::copy_construct_item(T * location,const void * src)
```

AST · строки 648–651

```
650 Операция — new (location) value_type(*static_cast<const value_type*>(src))
```

<a id="sym-1831729"></a>

## tbb::detail::d2::concurrent_bounded_queue::move_construct_item

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 653 · function

```
void tbb::detail::d2::concurrent_bounded_queue::move_construct_item(T * location,const void * src)
```

AST · строки 653–656

```
655 Операция — new (location) value_type(std::move(*static_cast<value_type*>(const_cast<void*>(src))))
```

<a id="sym-1831730"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 668 · function

```
void tbb::detail::d2::swap(concurrent_bounded_queue & lhs,concurrent_bounded_queue & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 668–670

```
669 Вызывает lhs.swap(rhs)
```

<a id="sym-1831731"></a>

## tbb::detail::d2::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 672 · function

```
bool tbb::detail::d2::operator ==(const concurrent_bounded_queue & lhs,const concurrent_bounded_queue & rhs)
```

AST · строки 672–674

```
673 Возвращает lhs.size() == rhs.size() && std::equal(lhs.unsafe_begin(), lhs.unsafe_end(), rhs.unsafe_begin())
```

<a id="sym-1831732"></a>

## tbb::detail::d2::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 677 · function

```
bool tbb::detail::d2::operator !=(const concurrent_bounded_queue & lhs,const concurrent_bounded_queue & rhs)
```

AST · строки 677–679

```
678 Возвращает !(lhs == rhs)
```

<a id="sym-1831733"></a>

## tbb::detail::d2::concurrent_bounded_queue

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_queue.h, строка 686 · prototype

```
tbb::detail::d2::concurrent_bounded_queue(It,It,Alloc=Alloc ())
```

Комментарий исходника

```
Deduction guide for the constructor from two iterators
```

<a id="sym-1831734"></a>

## tbb::detail::d2::set_traits::get_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 44 · function

```
const key_type & tbb::detail::d2::set_traits::get_key(const_reference val)
```

Границы Ctags · строки 44–46

```
45 Возвращает val
```

<a id="sym-1831735"></a>

## tbb::detail::d2::set_traits::value_comp

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 48 · function

```
value_compare tbb::detail::d2::set_traits::value_comp(compare_type comp)
```

AST · строки 48–48

```
48 Возвращает comp
```

<a id="sym-1831736"></a>

## tbb::detail::d2::concurrent_set::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 80 · prototype

```
tbb::detail::d2::concurrent_set::concurrent_set()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831737"></a>

## tbb::detail::d2::concurrent_set::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 81 · prototype

```
tbb::detail::d2::concurrent_set::concurrent_set(const concurrent_set &)
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831738"></a>

## tbb::detail::d2::concurrent_set::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 82 · function

```
tbb::detail::d2::concurrent_set::concurrent_set(const concurrent_set & other,const allocator_type & alloc)
```

AST · строки 82–82

```
82 Инициализирует — : base_type(other, alloc)
82 Пустое тело функции.
```

<a id="sym-1831739"></a>

## tbb::detail::d2::concurrent_set::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 83 · prototype

```
tbb::detail::d2::concurrent_set::concurrent_set(concurrent_set &&)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831740"></a>

## tbb::detail::d2::concurrent_set::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 84 · function

```
tbb::detail::d2::concurrent_set::concurrent_set(concurrent_set && other,const allocator_type & alloc)
```

AST · строки 84–84

```
84 Инициализирует — : base_type(std::move(other), alloc)
84 Пустое тело функции.
```

<a id="sym-1831741"></a>

## tbb::detail::d2::concurrent_set::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 86 · prototype

```
concurrent_set & tbb::detail::d2::concurrent_set::operator =(const concurrent_set &)
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831742"></a>

## tbb::detail::d2::concurrent_set::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 87 · prototype

```
concurrent_set & tbb::detail::d2::concurrent_set::operator =(concurrent_set &&)
```

Явное объявление · строки 87–87

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831743"></a>

## tbb::detail::d2::concurrent_set::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 89 · function

```
concurrent_set & tbb::detail::d2::concurrent_set::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 89–92

```
90 Вызывает base_type::operator= (il)
91 Возвращает *this
```

<a id="sym-1831744"></a>

## tbb::detail::d2::concurrent_set::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 95 · function

```
void tbb::detail::d2::concurrent_set::merge(concurrent_set<key_type,OtherCompare,Allocator> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 95–97

```
96 Вызывает this->internal_merge(source)
```

<a id="sym-1831745"></a>

## tbb::detail::d2::concurrent_set::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 100 · function

```
void tbb::detail::d2::concurrent_set::merge(concurrent_set<key_type,OtherCompare,Allocator> && source)
```

AST · строки 100–102

```
101 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831746"></a>

## tbb::detail::d2::concurrent_set::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 105 · function

```
void tbb::detail::d2::concurrent_set::merge(concurrent_multiset<key_type,OtherCompare,Allocator> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 105–107

```
106 Вызывает this->internal_merge(source)
```

<a id="sym-1831747"></a>

## tbb::detail::d2::concurrent_set::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 110 · function

```
void tbb::detail::d2::concurrent_set::merge(concurrent_multiset<key_type,OtherCompare,Allocator> && source)
```

AST · строки 110–112

```
111 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831748"></a>

## tbb::detail::d2::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 123 · prototype

```
tbb::detail::d2::concurrent_set(It,It,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831749"></a>

## tbb::detail::d2::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 131 · prototype

```
tbb::detail::d2::concurrent_set(std::initializer_list<Key>,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831750"></a>

## tbb::detail::d2::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 137 · prototype

```
tbb::detail::d2::concurrent_set(It,It,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831751"></a>

## tbb::detail::d2::concurrent_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 143 · prototype

```
tbb::detail::d2::concurrent_set(std::initializer_list<Key>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831752"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 149 · function

```
void tbb::detail::d2::swap(concurrent_set<Key,Compare,Allocator> & lhs,concurrent_set<Key,Compare,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 149–153

```
152 Вызывает lhs.swap(rhs)
```

<a id="sym-1831753"></a>

## tbb::detail::d2::concurrent_multiset::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 181 · prototype

```
tbb::detail::d2::concurrent_multiset::concurrent_multiset()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831754"></a>

## tbb::detail::d2::concurrent_multiset::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 182 · prototype

```
tbb::detail::d2::concurrent_multiset::concurrent_multiset(const concurrent_multiset &)
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831755"></a>

## tbb::detail::d2::concurrent_multiset::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 183 · function

```
tbb::detail::d2::concurrent_multiset::concurrent_multiset(const concurrent_multiset & other,const allocator_type & alloc)
```

AST · строки 183–183

```
183 Инициализирует — : base_type(other, alloc)
183 Пустое тело функции.
```

<a id="sym-1831756"></a>

## tbb::detail::d2::concurrent_multiset::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 184 · prototype

```
tbb::detail::d2::concurrent_multiset::concurrent_multiset(concurrent_multiset &&)
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831757"></a>

## tbb::detail::d2::concurrent_multiset::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 185 · function

```
tbb::detail::d2::concurrent_multiset::concurrent_multiset(concurrent_multiset && other,const allocator_type & alloc)
```

AST · строки 185–185

```
185 Инициализирует — : base_type(std::move(other), alloc)
185 Пустое тело функции.
```

<a id="sym-1831758"></a>

## tbb::detail::d2::concurrent_multiset::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 187 · prototype

```
concurrent_multiset & tbb::detail::d2::concurrent_multiset::operator =(const concurrent_multiset &)
```

Явное объявление · строки 187–187

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831759"></a>

## tbb::detail::d2::concurrent_multiset::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 188 · prototype

```
concurrent_multiset & tbb::detail::d2::concurrent_multiset::operator =(concurrent_multiset &&)
```

Явное объявление · строки 188–188

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831760"></a>

## tbb::detail::d2::concurrent_multiset::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 190 · function

```
concurrent_multiset & tbb::detail::d2::concurrent_multiset::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 190–193

```
191 Вызывает base_type::operator= (il)
192 Возвращает *this
```

<a id="sym-1831761"></a>

## tbb::detail::d2::concurrent_multiset::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 196 · function

```
void tbb::detail::d2::concurrent_multiset::merge(concurrent_set<key_type,OtherCompare,Allocator> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 196–198

```
197 Вызывает this->internal_merge(source)
```

<a id="sym-1831762"></a>

## tbb::detail::d2::concurrent_multiset::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 201 · function

```
void tbb::detail::d2::concurrent_multiset::merge(concurrent_set<key_type,OtherCompare,Allocator> && source)
```

AST · строки 201–203

```
202 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831763"></a>

## tbb::detail::d2::concurrent_multiset::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 206 · function

```
void tbb::detail::d2::concurrent_multiset::merge(concurrent_multiset<key_type,OtherCompare,Allocator> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 206–208

```
207 Вызывает this->internal_merge(source)
```

<a id="sym-1831764"></a>

## tbb::detail::d2::concurrent_multiset::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 211 · function

```
void tbb::detail::d2::concurrent_multiset::merge(concurrent_multiset<key_type,OtherCompare,Allocator> && source)
```

AST · строки 211–213

```
212 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831765"></a>

## tbb::detail::d2::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 224 · prototype

```
tbb::detail::d2::concurrent_multiset(It,It,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831766"></a>

## tbb::detail::d2::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 232 · prototype

```
tbb::detail::d2::concurrent_multiset(std::initializer_list<Key>,Comp=Comp (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831767"></a>

## tbb::detail::d2::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 238 · prototype

```
tbb::detail::d2::concurrent_multiset(It,It,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831768"></a>

## tbb::detail::d2::concurrent_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 243 · prototype

```
tbb::detail::d2::concurrent_multiset(std::initializer_list<Key>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831769"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_set.h, строка 249 · function

```
void tbb::detail::d2::swap(concurrent_multiset<Key,Compare,Allocator> & lhs,concurrent_multiset<Key,Compare,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 249–253

```
252 Вызывает lhs.swap(rhs)
```

<a id="sym-1831770"></a>

## tbb::detail::d2::concurrent_unordered_map_traits::get_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 37 · function

```
const key_type & tbb::detail::d2::concurrent_unordered_map_traits::get_key(const value_type & value)
```

Границы Ctags · строки 37–39

```
38 Возвращает value.first
```

<a id="sym-1831771"></a>

## tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 75 · prototype

```
tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831772"></a>

## tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 76 · prototype

```
tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map(const concurrent_unordered_map &)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831773"></a>

## tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 77 · function

```
tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map(const concurrent_unordered_map & other,const allocator_type & alloc)
```

AST · строки 77–77

```
77 Инициализирует — : base_type(other, alloc)
77 Пустое тело функции.
```

<a id="sym-1831774"></a>

## tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 78 · prototype

```
tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map(concurrent_unordered_map &&)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831775"></a>

## tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 79 · function

```
tbb::detail::d2::concurrent_unordered_map::concurrent_unordered_map(concurrent_unordered_map && other,const allocator_type & alloc)
```

AST · строки 79–79

```
79 Инициализирует — : base_type(std::move(other), alloc)
79 Пустое тело функции.
```

<a id="sym-1831776"></a>

## tbb::detail::d2::concurrent_unordered_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 81 · prototype

```
concurrent_unordered_map & tbb::detail::d2::concurrent_unordered_map::operator =(const concurrent_unordered_map &)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831777"></a>

## tbb::detail::d2::concurrent_unordered_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 82 · prototype

```
concurrent_unordered_map & tbb::detail::d2::concurrent_unordered_map::operator =(concurrent_unordered_map &&)
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831778"></a>

## tbb::detail::d2::concurrent_unordered_map::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 84 · function

```
concurrent_unordered_map & tbb::detail::d2::concurrent_unordered_map::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 84–87

```
85 Вызывает base_type::operator= (il)
86 Возвращает *this
```

<a id="sym-1831779"></a>

## tbb::detail::d2::concurrent_unordered_map::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 90 · function

```
mapped_type & tbb::detail::d2::concurrent_unordered_map::operator [](const key_type & key)
```

Границы Ctags · строки 90–97

```
91 Объявляет — iterator where = this->find(key);
93 Если (where == this->end())
94   Записывает в where значение this->emplace(std::piecewise_construct, std::forward_as_tuple(key), std::tuple<>()).first
96 Возвращает where->second
```

<a id="sym-1831780"></a>

## tbb::detail::d2::concurrent_unordered_map::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 99 · function

```
mapped_type & tbb::detail::d2::concurrent_unordered_map::operator [](key_type && key)
```

Границы Ctags · строки 99–106

```
100 Объявляет — iterator where = this->find(key);
102 Если (where == this->end())
103   Записывает в where значение this->emplace(std::piecewise_construct, std::forward_as_tuple(std::move(key)), std::tuple<>()).first
105 Возвращает where->second
```

<a id="sym-1831781"></a>

## tbb::detail::d2::concurrent_unordered_map::at

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 108 · function

```
mapped_type & tbb::detail::d2::concurrent_unordered_map::at(const key_type & key)
```

Границы Ctags · строки 108–115

```
109 Объявляет — iterator where = this->find(key);
111 Если (where == this->end())
112   Вызывает throw_exception(exception_id::invalid_key)
114 Возвращает where->second
```

<a id="sym-1831782"></a>

## tbb::detail::d2::concurrent_unordered_map::at

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 117 · function

```
const mapped_type & tbb::detail::d2::concurrent_unordered_map::at(const key_type & key) const
```

Границы Ctags · строки 117–124

```
118 Объявляет — const_iterator where = this->find(key);
120 Если (where == this->end())
121   Вызывает throw_exception(exception_id::out_of_range)
123 Возвращает where->second
```

<a id="sym-1831783"></a>

## tbb::detail::d2::concurrent_unordered_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 130 · function

```
std::enable_if<std::is_constructible<value_type,P &&>::value,std::pair<iterator,bool>>::type tbb::detail::d2::concurrent_unordered_map::insert(P && value)
```

Границы Ctags · строки 130–132

```
131 Возвращает this->emplace(std::forward<P>(value))
```

<a id="sym-1831784"></a>

## tbb::detail::d2::concurrent_unordered_map::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 136 · function

```
std::enable_if<std::is_constructible<value_type,P &&>::value,iterator>::type tbb::detail::d2::concurrent_unordered_map::insert(const_iterator hint,P && value)
```

Границы Ctags · строки 136–138

```
137 Возвращает this->emplace_hint(hint, std::forward<P>(value))
```

<a id="sym-1831785"></a>

## tbb::detail::d2::concurrent_unordered_map::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 141 · function

```
void tbb::detail::d2::concurrent_unordered_map::merge(concurrent_unordered_map<key_type,mapped_type,OtherHash,OtherKeyEqual,allocator_type> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 141–143

```
142 Вызывает this->internal_merge(source)
```

<a id="sym-1831786"></a>

## tbb::detail::d2::concurrent_unordered_map::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 146 · function

```
void tbb::detail::d2::concurrent_unordered_map::merge(concurrent_unordered_map<key_type,mapped_type,OtherHash,OtherKeyEqual,allocator_type> && source)
```

AST · строки 146–148

```
147 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831787"></a>

## tbb::detail::d2::concurrent_unordered_map::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 151 · function

```
void tbb::detail::d2::concurrent_unordered_map::merge(concurrent_unordered_multimap<key_type,mapped_type,OtherHash,OtherKeyEqual,allocator_type> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 151–153

```
152 Вызывает this->internal_merge(source)
```

<a id="sym-1831788"></a>

## tbb::detail::d2::concurrent_unordered_map::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 156 · function

```
void tbb::detail::d2::concurrent_unordered_map::merge(concurrent_unordered_multimap<key_type,mapped_type,OtherHash,OtherKeyEqual,allocator_type> && source)
```

AST · строки 156–158

```
157 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831789"></a>

## tbb::detail::d2::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 171 · prototype

```
tbb::detail::d2::concurrent_unordered_map(It,It,std::size_t={},Hash=Hash (),KeyEq=KeyEq (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831790"></a>

## tbb::detail::d2::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 183 · prototype

```
tbb::detail::d2::concurrent_unordered_map(std::initializer_list<std::pair<Key,T>>,std::size_t={},Hash=Hash (),KeyEq=KeyEq (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831791"></a>

## tbb::detail::d2::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 190 · prototype

```
tbb::detail::d2::concurrent_unordered_map(It,It,std::size_t,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831792"></a>

## tbb::detail::d2::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 202 · prototype

```
tbb::detail::d2::concurrent_unordered_map(It,It,std::size_t,Hash,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831793"></a>

## tbb::detail::d2::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 208 · prototype

```
tbb::detail::d2::concurrent_unordered_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831794"></a>

## tbb::detail::d2::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 214 · prototype

```
tbb::detail::d2::concurrent_unordered_map(std::initializer_list<std::pair<Key,T>>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831795"></a>

## tbb::detail::d2::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 222 · prototype

```
tbb::detail::d2::concurrent_unordered_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Hash,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831796"></a>

## tbb::detail::d2::concurrent_unordered_map

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 232 · prototype

```
tbb::detail::d2::concurrent_unordered_map(concurrent_unordered_map<Key,T,Hash,KeyEq,Alloc>,Alloc)
```

Комментарий исходника

```
An explicit deduction guide is required for copy/move constructor with allocator for APPLE LLVM 10.0.0
due to an issue with generating an implicit deduction guide for these constructors under several strange surcumstances.
Currently the issue takes place because the last template parameter for Traits is boolean, it should not affect the deduction guides
The issue reproduces only on this version of the compiler
```

<a id="sym-1831797"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 239 · function

```
void tbb::detail::d2::swap(concurrent_unordered_map<Key,T,Hash,KeyEqual,Allocator> & lhs,concurrent_unordered_map<Key,T,Hash,KeyEqual,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает lhs.swap(rhs)
```

<a id="sym-1831798"></a>

## tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 275 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap()
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831799"></a>

## tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 276 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap(const concurrent_unordered_multimap &)
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831800"></a>

## tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 277 · function

```
tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap(const concurrent_unordered_multimap & other,const allocator_type & alloc)
```

AST · строки 277–277

```
277 Инициализирует — : base_type(other, alloc)
277 Пустое тело функции.
```

<a id="sym-1831801"></a>

## tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 278 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap(concurrent_unordered_multimap &&)
```

Явное объявление · строки 278–278

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831802"></a>

## tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 279 · function

```
tbb::detail::d2::concurrent_unordered_multimap::concurrent_unordered_multimap(concurrent_unordered_multimap && other,const allocator_type & alloc)
```

AST · строки 279–279

```
279 Инициализирует — : base_type(std::move(other), alloc)
279 Пустое тело функции.
```

<a id="sym-1831803"></a>

## tbb::detail::d2::concurrent_unordered_multimap::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 281 · prototype

```
concurrent_unordered_multimap & tbb::detail::d2::concurrent_unordered_multimap::operator =(const concurrent_unordered_multimap &)
```

Явное объявление · строки 281–281

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831804"></a>

## tbb::detail::d2::concurrent_unordered_multimap::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 282 · prototype

```
concurrent_unordered_multimap & tbb::detail::d2::concurrent_unordered_multimap::operator =(concurrent_unordered_multimap &&)
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831805"></a>

## tbb::detail::d2::concurrent_unordered_multimap::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 284 · function

```
concurrent_unordered_multimap & tbb::detail::d2::concurrent_unordered_multimap::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 284–287

```
285 Вызывает base_type::operator= (il)
286 Возвращает *this
```

<a id="sym-1831806"></a>

## tbb::detail::d2::concurrent_unordered_multimap::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 291 · function

```
std::enable_if<std::is_constructible<value_type,P &&>::value,std::pair<iterator,bool>>::type tbb::detail::d2::concurrent_unordered_multimap::insert(P && value)
```

Границы Ctags · строки 291–293

```
292 Возвращает this->emplace(std::forward<P>(value))
```

<a id="sym-1831807"></a>

## tbb::detail::d2::concurrent_unordered_multimap::insert

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 297 · function

```
std::enable_if<std::is_constructible<value_type,P &&>::value,iterator>::type tbb::detail::d2::concurrent_unordered_multimap::insert(const_iterator hint,P && value)
```

Границы Ctags · строки 297–299

```
298 Возвращает this->emplace_hint(hint, std::forward<P&&>(value))
```

<a id="sym-1831808"></a>

## tbb::detail::d2::concurrent_unordered_multimap::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 302 · function

```
void tbb::detail::d2::concurrent_unordered_multimap::merge(concurrent_unordered_map<key_type,mapped_type,OtherHash,OtherKeyEqual,allocator_type> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 302–304

```
303 Вызывает this->internal_merge(source)
```

<a id="sym-1831809"></a>

## tbb::detail::d2::concurrent_unordered_multimap::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 307 · function

```
void tbb::detail::d2::concurrent_unordered_multimap::merge(concurrent_unordered_map<key_type,mapped_type,OtherHash,OtherKeyEqual,allocator_type> && source)
```

AST · строки 307–309

```
308 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831810"></a>

## tbb::detail::d2::concurrent_unordered_multimap::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 312 · function

```
void tbb::detail::d2::concurrent_unordered_multimap::merge(concurrent_unordered_multimap<key_type,mapped_type,OtherHash,OtherKeyEqual,allocator_type> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 312–314

```
313 Вызывает this->internal_merge(source)
```

<a id="sym-1831811"></a>

## tbb::detail::d2::concurrent_unordered_multimap::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 317 · function

```
void tbb::detail::d2::concurrent_unordered_multimap::merge(concurrent_unordered_multimap<key_type,mapped_type,OtherHash,OtherKeyEqual,allocator_type> && source)
```

AST · строки 317–319

```
318 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831812"></a>

## tbb::detail::d2::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 333 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap(It,It,std::size_t={},Hash=Hash (),KeyEq=KeyEq (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831813"></a>

## tbb::detail::d2::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 344 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap(std::initializer_list<std::pair<Key,T>>,std::size_t={},Hash=Hash (),KeyEq=KeyEq (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831814"></a>

## tbb::detail::d2::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 351 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap(It,It,std::size_t,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831815"></a>

## tbb::detail::d2::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 361 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap(It,It,std::size_t,Hash,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831816"></a>

## tbb::detail::d2::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 367 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap(std::initializer_list<std::pair<Key,T>>,std::size_t,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831817"></a>

## tbb::detail::d2::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 373 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap(std::initializer_list<std::pair<Key,T>>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831818"></a>

## tbb::detail::d2::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 381 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap(std::initializer_list<std::pair<Key,T>>,std::size_t,Hash,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831819"></a>

## tbb::detail::d2::concurrent_unordered_multimap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 391 · prototype

```
tbb::detail::d2::concurrent_unordered_multimap(concurrent_unordered_multimap<Key,T,Hash,KeyEq,Alloc>,Alloc)
```

Комментарий исходника

```
An explicit deduction guide is required for copy/move constructor with allocator for APPLE LLVM 10.0.0
due to an issue with generating an implicit deduction guide for these constructors under several strange surcumstances.
Currently the issue takes place because the last template parameter for Traits is boolean, it should not affect the deduction guides
The issue reproduces only on this version of the compiler
```

<a id="sym-1831820"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_map.h, строка 397 · function

```
void tbb::detail::d2::swap(concurrent_unordered_multimap<Key,T,Hash,KeyEqual,Allocator> & lhs,concurrent_unordered_multimap<Key,T,Hash,KeyEqual,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает lhs.swap(rhs)
```

<a id="sym-1831821"></a>

## tbb::detail::d2::concurrent_unordered_set_traits::get_key

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 36 · function

```
const key_type & tbb::detail::d2::concurrent_unordered_set_traits::get_key(const value_type & value)
```

Границы Ctags · строки 36–38

```
37 Возвращает value
```

<a id="sym-1831822"></a>

## tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 73 · prototype

```
tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831823"></a>

## tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 74 · prototype

```
tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set(const concurrent_unordered_set &)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831824"></a>

## tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 75 · function

```
tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set(const concurrent_unordered_set & other,const allocator_type & alloc)
```

AST · строки 75–75

```
75 Инициализирует — : base_type(other, alloc)
75 Пустое тело функции.
```

<a id="sym-1831825"></a>

## tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 76 · prototype

```
tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set(concurrent_unordered_set &&)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831826"></a>

## tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 77 · function

```
tbb::detail::d2::concurrent_unordered_set::concurrent_unordered_set(concurrent_unordered_set && other,const allocator_type & alloc)
```

AST · строки 77–77

```
77 Инициализирует — : base_type(std::move(other), alloc)
77 Пустое тело функции.
```

<a id="sym-1831827"></a>

## tbb::detail::d2::concurrent_unordered_set::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 79 · prototype

```
concurrent_unordered_set & tbb::detail::d2::concurrent_unordered_set::operator =(const concurrent_unordered_set &)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831828"></a>

## tbb::detail::d2::concurrent_unordered_set::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 80 · prototype

```
concurrent_unordered_set & tbb::detail::d2::concurrent_unordered_set::operator =(concurrent_unordered_set &&)
```

Явное объявление · строки 80–80

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831829"></a>

## tbb::detail::d2::concurrent_unordered_set::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 82 · function

```
concurrent_unordered_set & tbb::detail::d2::concurrent_unordered_set::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 82–85

```
83 Вызывает base_type::operator= (il)
84 Возвращает *this
```

<a id="sym-1831830"></a>

## tbb::detail::d2::concurrent_unordered_set::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 88 · function

```
void tbb::detail::d2::concurrent_unordered_set::merge(concurrent_unordered_set<key_type,OtherHash,OtherKeyEqual,allocator_type> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 88–90

```
89 Вызывает this->internal_merge(source)
```

<a id="sym-1831831"></a>

## tbb::detail::d2::concurrent_unordered_set::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 93 · function

```
void tbb::detail::d2::concurrent_unordered_set::merge(concurrent_unordered_set<key_type,OtherHash,OtherKeyEqual,allocator_type> && source)
```

AST · строки 93–95

```
94 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831832"></a>

## tbb::detail::d2::concurrent_unordered_set::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 98 · function

```
void tbb::detail::d2::concurrent_unordered_set::merge(concurrent_unordered_multiset<key_type,OtherHash,OtherKeyEqual,allocator_type> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
99 Вызывает this->internal_merge(source)
```

<a id="sym-1831833"></a>

## tbb::detail::d2::concurrent_unordered_set::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 103 · function

```
void tbb::detail::d2::concurrent_unordered_set::merge(concurrent_unordered_multiset<key_type,OtherHash,OtherKeyEqual,allocator_type> && source)
```

AST · строки 103–105

```
104 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831834"></a>

## tbb::detail::d2::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 119 · prototype

```
tbb::detail::d2::concurrent_unordered_set(It,It,std::size_t={},Hash=Hash (),KeyEq=KeyEq (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831835"></a>

## tbb::detail::d2::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 130 · prototype

```
tbb::detail::d2::concurrent_unordered_set(std::initializer_list<T>,std::size_t={},Hash=Hash (),KeyEq=KeyEq (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831836"></a>

## tbb::detail::d2::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 137 · prototype

```
tbb::detail::d2::concurrent_unordered_set(It,It,std::size_t,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831837"></a>

## tbb::detail::d2::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 146 · prototype

```
tbb::detail::d2::concurrent_unordered_set(It,It,std::size_t,Hash,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831838"></a>

## tbb::detail::d2::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 151 · prototype

```
tbb::detail::d2::concurrent_unordered_set(std::initializer_list<T>,std::size_t,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831839"></a>

## tbb::detail::d2::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 156 · prototype

```
tbb::detail::d2::concurrent_unordered_set(std::initializer_list<T>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831840"></a>

## tbb::detail::d2::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 163 · prototype

```
tbb::detail::d2::concurrent_unordered_set(std::initializer_list<T>,std::size_t,Hash,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831841"></a>

## tbb::detail::d2::concurrent_unordered_set

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 172 · prototype

```
tbb::detail::d2::concurrent_unordered_set(concurrent_unordered_set<T,Hash,KeyEq,Alloc>,Alloc)
```

Комментарий исходника

```
An explicit deduction guide is required for copy/move constructor with allocator for APPLE LLVM 10.0.0
due to an issue with generating an implicit deduction guide for these constructors under several strange surcumstances.
Currently the issue takes place because the last template parameter for Traits is boolean, it should not affect the deduction guides
The issue reproduces only on this version of the compiler
```

<a id="sym-1831842"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 178 · function

```
void tbb::detail::d2::swap(concurrent_unordered_set<Key,Hash,KeyEqual,Allocator> & lhs,concurrent_unordered_set<Key,Hash,KeyEqual,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает lhs.swap(rhs)
```

<a id="sym-1831843"></a>

## tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 212 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831844"></a>

## tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 213 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset(const concurrent_unordered_multiset &)
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831845"></a>

## tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 214 · function

```
tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset(const concurrent_unordered_multiset & other,const allocator_type & alloc)
```

AST · строки 214–214

```
214 Инициализирует — : base_type(other, alloc)
214 Пустое тело функции.
```

<a id="sym-1831846"></a>

## tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 215 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset(concurrent_unordered_multiset &&)
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1831847"></a>

## tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 216 · function

```
tbb::detail::d2::concurrent_unordered_multiset::concurrent_unordered_multiset(concurrent_unordered_multiset && other,const allocator_type & alloc)
```

AST · строки 216–216

```
216 Инициализирует — : base_type(std::move(other), alloc)
216 Пустое тело функции.
```

<a id="sym-1831848"></a>

## tbb::detail::d2::concurrent_unordered_multiset::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 218 · prototype

```
concurrent_unordered_multiset & tbb::detail::d2::concurrent_unordered_multiset::operator =(const concurrent_unordered_multiset &)
```

Явное объявление · строки 218–218

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831849"></a>

## tbb::detail::d2::concurrent_unordered_multiset::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 219 · prototype

```
concurrent_unordered_multiset & tbb::detail::d2::concurrent_unordered_multiset::operator =(concurrent_unordered_multiset &&)
```

Явное объявление · строки 219–219

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1831850"></a>

## tbb::detail::d2::concurrent_unordered_multiset::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 221 · function

```
concurrent_unordered_multiset & tbb::detail::d2::concurrent_unordered_multiset::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 221–224

```
222 Вызывает base_type::operator= (il)
223 Возвращает *this
```

<a id="sym-1831851"></a>

## tbb::detail::d2::concurrent_unordered_multiset::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 227 · function

```
void tbb::detail::d2::concurrent_unordered_multiset::merge(concurrent_unordered_set<key_type,OtherHash,OtherKeyEqual,allocator_type> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 227–229

```
228 Вызывает this->internal_merge(source)
```

<a id="sym-1831852"></a>

## tbb::detail::d2::concurrent_unordered_multiset::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 232 · function

```
void tbb::detail::d2::concurrent_unordered_multiset::merge(concurrent_unordered_set<key_type,OtherHash,OtherKeyEqual,allocator_type> && source)
```

AST · строки 232–234

```
233 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831853"></a>

## tbb::detail::d2::concurrent_unordered_multiset::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 237 · function

```
void tbb::detail::d2::concurrent_unordered_multiset::merge(concurrent_unordered_multiset<key_type,OtherHash,OtherKeyEqual,allocator_type> & source)
```

Передаёт управление this->internal_merge с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 237–239

```
238 Вызывает this->internal_merge(source)
```

<a id="sym-1831854"></a>

## tbb::detail::d2::concurrent_unordered_multiset::merge

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 242 · function

```
void tbb::detail::d2::concurrent_unordered_multiset::merge(concurrent_unordered_multiset<key_type,OtherHash,OtherKeyEqual,allocator_type> && source)
```

AST · строки 242–244

```
243 Вызывает this->internal_merge(std::move(source))
```

<a id="sym-1831855"></a>

## tbb::detail::d2::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 257 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset(It,It,std::size_t={},Hash=Hash (),KeyEq=KeyEq (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831856"></a>

## tbb::detail::d2::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 268 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset(std::initializer_list<T>,std::size_t={},Hash=Hash (),KeyEq=KeyEq (),Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831857"></a>

## tbb::detail::d2::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 275 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset(It,It,std::size_t,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831858"></a>

## tbb::detail::d2::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 284 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset(It,It,std::size_t,Hash,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831859"></a>

## tbb::detail::d2::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 289 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset(std::initializer_list<T>,std::size_t,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831860"></a>

## tbb::detail::d2::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 294 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset(std::initializer_list<T>,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831861"></a>

## tbb::detail::d2::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 301 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset(std::initializer_list<T>,std::size_t,Hash,Alloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1831862"></a>

## tbb::detail::d2::concurrent_unordered_multiset

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 310 · prototype

```
tbb::detail::d2::concurrent_unordered_multiset(concurrent_unordered_multiset<T,Hash,KeyEq,Alloc>,Alloc)
```

Комментарий исходника

```
An explicit deduction guide is required for copy/move constructor with allocator for APPLE LLVM 10.0.0
due to an issue with generating an implicit deduction guide for these constructors under several strange surcumstances.
Currently the issue takes place because the last template parameter for Traits is boolean, it should not affect the deduction guides
The issue reproduces only on this version of the compiler
```

<a id="sym-1831863"></a>

## tbb::detail::d2::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_unordered_set.h, строка 316 · function

```
void tbb::detail::d2::swap(concurrent_unordered_multiset<Key,Hash,KeyEqual,Allocator> & lhs,concurrent_unordered_multiset<Key,Hash,KeyEqual,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает lhs.swap(rhs)
```

<a id="sym-1831864"></a>

## tbb::detail::d1::vector_iterator::vector_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 71 · function

```
tbb::detail::d1::vector_iterator::vector_iterator(const vector_type & vector,size_type index,value_type * item=nullptr)
```

AST · строки 71–73

```
72 Инициализирует — : my_vector(const_cast<vector_type*>(&vector)), my_index(index), my_item(item)
73 Пустое тело функции.
```

<a id="sym-1831865"></a>

## tbb::detail::d1::vector_iterator::vector_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 76 · function

```
tbb::detail::d1::vector_iterator::vector_iterator()
```

AST · строки 76–77

```
76 Инициализирует — : my_vector(nullptr), my_index(~size_type(0)), my_item(nullptr)
77 Пустое тело функции.
```

<a id="sym-1831866"></a>

## tbb::detail::d1::vector_iterator::vector_iterator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 79 · function

```
tbb::detail::d1::vector_iterator::vector_iterator(const vector_iterator<vector_type,typename vector_type::value_type> & other)
```

AST · строки 79–81

```
80 Инициализирует — : my_vector(other.my_vector), my_index(other.my_index), my_item(other.my_item)
81 Пустое тело функции.
```

<a id="sym-1831867"></a>

## tbb::detail::d1::vector_iterator::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 83 · function

```
vector_iterator & tbb::detail::d1::vector_iterator::operator =(const vector_iterator<vector_type,typename vector_type::value_type> & other)
```

Границы Ctags · строки 83–88

```
84 Записывает в my_vector значение other.my_vector
85 Записывает в my_index значение other.my_index
86 Записывает в my_item значение other.my_item
87 Возвращает *this
```

<a id="sym-1831868"></a>

## tbb::detail::d1::vector_iterator::operator +

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 90 · function

```
vector_iterator tbb::detail::d1::vector_iterator::operator +(difference_type offset) const
```

Возвращает результат vector_iterator с аргументами *my_vector, my_index + offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает vector_iterator(*my_vector, my_index + offset)
```

<a id="sym-1831869"></a>

## tbb::detail::d1::vector_iterator::operator +=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 94 · function

```
vector_iterator & tbb::detail::d1::vector_iterator::operator +=(difference_type offset)
```

Границы Ctags · строки 94–98

```
95 Обновляет my_index операцией += с offset
96 Записывает в my_item значение nullptr
97 Возвращает *this
```

<a id="sym-1831870"></a>

## tbb::detail::d1::vector_iterator::operator -

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 100 · function

```
vector_iterator tbb::detail::d1::vector_iterator::operator -(difference_type offset) const
```

Возвращает результат vector_iterator с аргументами *my_vector, my_index - offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–102

```
101 Возвращает vector_iterator(*my_vector, my_index - offset)
```

<a id="sym-1831871"></a>

## tbb::detail::d1::vector_iterator::operator -=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 104 · function

```
vector_iterator & tbb::detail::d1::vector_iterator::operator -=(difference_type offset)
```

Границы Ctags · строки 104–108

```
105 Обновляет my_index операцией -= с offset
106 Записывает в my_item значение nullptr
107 Возвращает *this
```

<a id="sym-1831872"></a>

## tbb::detail::d1::vector_iterator::operator *

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 110 · function

```
reference tbb::detail::d1::vector_iterator::operator *() const
```

AST · строки 110–118

```
111 Объявляет — value_type *item = my_item;
112 Если (item == nullptr)
113   Записывает в item значение &my_vector->internal_subscript(my_index)
114 Иначе
115   Вызывает __TBB_ASSERT(item == &my_vector->internal_subscript(my_index), "corrupt cache")
117 Возвращает *item
```

<a id="sym-1831873"></a>

## tbb::detail::d1::vector_iterator::operator ->

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 120 · function

```
pointer tbb::detail::d1::vector_iterator::operator ->() const
```

AST с фрагментами · строки 120–120

```
120 Возвращает &(operator*())
```

<a id="sym-1831874"></a>

## tbb::detail::d1::vector_iterator::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 122 · function

```
reference tbb::detail::d1::vector_iterator::operator [](difference_type k) const
```

Возвращает результат my_vector->internal_subscript с аргументами my_index + k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–124

```
123 Возвращает my_vector->internal_subscript(my_index + k)
```

<a id="sym-1831875"></a>

## tbb::detail::d1::vector_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 126 · function

```
vector_iterator & tbb::detail::d1::vector_iterator::operator ++()
```

Границы Ctags · строки 126–138

```
127 Операция — ++my_index
128 Если (my_item != nullptr)
129   Если (vector_type::is_first_element_in_segment(my_index))
132     Записывает в my_item значение nullptr
133   Иначе
134     Операция — ++my_item
137 Возвращает *this
```

<a id="sym-1831876"></a>

## tbb::detail::d1::vector_iterator::operator ++

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 140 · function

```
vector_iterator tbb::detail::d1::vector_iterator::operator ++(int)
```

AST · строки 140–144

```
141 Объявляет — vector_iterator result = *this;
142 Операция — ++(*this)
143 Возвращает result
```

<a id="sym-1831877"></a>

## tbb::detail::d1::vector_iterator::operator --

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 146 · function

```
vector_iterator & tbb::detail::d1::vector_iterator::operator --()
```

Границы Ctags · строки 146–159

```
147 Вызывает __TBB_ASSERT(my_index > 0, "operator--() applied to iterator already at beginning of concurrent_vector")
148 Операция — --my_index
149 Если (my_item != nullptr)
150   Если (vector_type::is_first_element_in_segment(my_index))
153     Записывает в my_item значение nullptr
154   Иначе
155     Операция — --my_item
158 Возвращает *this
```

<a id="sym-1831878"></a>

## tbb::detail::d1::vector_iterator::operator --

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 161 · function

```
vector_iterator tbb::detail::d1::vector_iterator::operator --(int)
```

AST · строки 161–165

```
162 Объявляет — vector_iterator result = *this;
163 Операция — --(*this)
164 Возвращает result
```

<a id="sym-1831879"></a>

## tbb::detail::d1::operator +

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 180 · function

```
vector_iterator<Vector,T> tbb::detail::d1::operator +(typename vector_iterator<Vector,T>::difference_type offset,const vector_iterator<Vector,T> & v)
```

AST · строки 180–184

```
183 Возвращает vector_iterator<Vector, T>(*v.my_vector, v.my_index + offset)
```

<a id="sym-1831880"></a>

## tbb::detail::d1::operator -

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 187 · function

```
vector_iterator<Vector,T>::difference_type tbb::detail::d1::operator -(const vector_iterator<Vector,T> & i,const vector_iterator<Vector,U> & j)
```

AST · строки 187–192

```
190 Операция — using difference_type = typename vector_iterator<Vector, T>::difference_type;
191 Возвращает static_cast<difference_type>(i.my_index) - static_cast<difference_type>(j.my_index)
```

<a id="sym-1831881"></a>

## tbb::detail::d1::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 195 · function

```
bool tbb::detail::d1::operator ==(const vector_iterator<Vector,T> & i,const vector_iterator<Vector,U> & j)
```

AST · строки 195–197

```
196 Возвращает i.my_vector == j.my_vector && i.my_index == j.my_index
```

<a id="sym-1831882"></a>

## tbb::detail::d1::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 200 · function

```
bool tbb::detail::d1::operator !=(const vector_iterator<Vector,T> & i,const vector_iterator<Vector,U> & j)
```

AST · строки 200–202

```
201 Возвращает !(i == j)
```

<a id="sym-1831883"></a>

## tbb::detail::d1::operator <

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 205 · function

```
bool tbb::detail::d1::operator <(const vector_iterator<Vector,T> & i,const vector_iterator<Vector,U> & j)
```

Результат определяет оператор < для левого операнда i.my_index и правого операнда j.my_index.

AST · строки 205–207

```
206 Возвращает i.my_index < j.my_index
```

<a id="sym-1831884"></a>

## tbb::detail::d1::operator >

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 210 · function

```
bool tbb::detail::d1::operator >(const vector_iterator<Vector,T> & i,const vector_iterator<Vector,U> & j)
```

Результат определяет оператор < для левого операнда j и правого операнда i.

AST · строки 210–212

```
211 Возвращает j < i
```

<a id="sym-1831885"></a>

## tbb::detail::d1::operator >=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 215 · function

```
bool tbb::detail::d1::operator >=(const vector_iterator<Vector,T> & i,const vector_iterator<Vector,U> & j)
```

AST · строки 215–217

```
216 Возвращает !(i < j)
```

<a id="sym-1831886"></a>

## tbb::detail::d1::operator <=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 220 · function

```
bool tbb::detail::d1::operator <=(const vector_iterator<Vector,T> & i,const vector_iterator<Vector,U> & j)
```

AST · строки 220–222

```
221 Возвращает !(j < i)
```

<a id="sym-1831887"></a>

## tbb::detail::d1::concurrent_vector::generic_range_type::generic_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 248 · function

```
tbb::detail::d1::concurrent_vector::generic_range_type::generic_range_type(const generic_range_type<U> & r)
```

AST · строки 248–248

```
248 Инициализирует — : blocked_range<Iterator>(r.begin(), r.end(), r.grainsize())
248 Пустое тело функции.
```

<a id="sym-1831888"></a>

## tbb::detail::d1::concurrent_vector::generic_range_type::generic_range_type

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 249 · function

```
tbb::detail::d1::concurrent_vector::generic_range_type::generic_range_type(generic_range_type & r,split)
```

AST · строки 249–249

```
249 Инициализирует — : blocked_range<Iterator>(r, split())
249 Пустое тело функции.
```

<a id="sym-1831889"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 281 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector()
```

AST · строки 281–281

```
281 Инициализирует — : concurrent_vector(allocator_type())
281 Пустое тело функции.
```

<a id="sym-1831890"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 283 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(const allocator_type & alloc)
```

AST · строки 283–285

```
284 Инициализирует — : base_type(alloc)
285 Пустое тело функции.
```

<a id="sym-1831891"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 287 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(size_type count,const value_type & value,const allocator_type & alloc=allocator_type ())
```

AST · строки 287–296

```
289 Инициализирует — : concurrent_vector(alloc)
291 Вызывает try_call( [&] { grow_by(count, value); } ).on_exception( [&] { base_type::clear(); })
```

<a id="sym-1831892"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 291 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580102
```

Лямбда AST · строки 291–293

```
291 Захват лямбды — [&]
292 Вызывает grow_by(count, value)
```

<a id="sym-1831893"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 293 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580202
```

Лямбда AST · строки 293–295

```
293 Захват лямбды — [&]
294 Вызывает base_type::clear()
```

<a id="sym-1831894"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 298 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(size_type count,const allocator_type & alloc=allocator_type ())
```

AST · строки 298–306

```
299 Инициализирует — : concurrent_vector(alloc)
301 Вызывает try_call( [&] { grow_by(count); } ).on_exception( [&] { base_type::clear(); })
```

<a id="sym-1831895"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 301 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580302
```

Лямбда AST · строки 301–303

```
301 Захват лямбды — [&]
302 Вызывает grow_by(count)
```

<a id="sym-1831896"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 303 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580402
```

Лямбда AST · строки 303–305

```
303 Захват лямбды — [&]
304 Вызывает base_type::clear()
```

<a id="sym-1831897"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 309 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(InputIterator first,InputIterator last,const allocator_type & alloc=allocator_type ())
```

AST · строки 309–317

```
310 Инициализирует — : concurrent_vector(alloc)
312 Вызывает try_call( [&] { grow_by(first, last); } ).on_exception( [&] { base_type::clear(); })
```

<a id="sym-1831898"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580502

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 312 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580502
```

Лямбда AST · строки 312–314

```
312 Захват лямбды — [&]
313 Вызывает grow_by(first, last)
```

<a id="sym-1831899"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580602

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 314 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580602
```

Лямбда AST · строки 314–316

```
314 Захват лямбды — [&]
315 Вызывает base_type::clear()
```

<a id="sym-1831900"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 319 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(const concurrent_vector & other)
```

AST · строки 319–327

```
320 Инициализирует — : base_type(segment_table_allocator_traits::select_on_container_copy_construction(other.get_allocator()))
322 Вызывает try_call( [&] { grow_by(other.begin(), other.end()); } ).on_exception( [&] { base_type::clear(); })
```

<a id="sym-1831901"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580702

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 322 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580702
```

Лямбда AST · строки 322–324

```
322 Захват лямбды — [&]
323 Вызывает grow_by(other.begin(), other.end())
```

<a id="sym-1831902"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580802

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 324 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector::__anondcd4e1580802
```

Лямбда AST · строки 324–326

```
324 Захват лямбды — [&]
325 Вызывает base_type::clear()
```

<a id="sym-1831903"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 329 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(const concurrent_vector & other,const allocator_type & alloc)
```

AST · строки 329–330

```
330 Инициализирует — : base_type(other, alloc)
330 Пустое тело функции.
```

<a id="sym-1831904"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 332 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(concurrent_vector && other)
```

AST · строки 332–334

```
333 Инициализирует — : base_type(std::move(other))
334 Пустое тело функции.
```

<a id="sym-1831905"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 336 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(concurrent_vector && other,const allocator_type & alloc)
```

AST · строки 336–338

```
337 Инициализирует — : base_type(std::move(other), alloc)
338 Пустое тело функции.
```

<a id="sym-1831906"></a>

## tbb::detail::d1::concurrent_vector::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 340 · function

```
tbb::detail::d1::concurrent_vector::concurrent_vector(std::initializer_list<value_type> init,const allocator_type & alloc=allocator_type ())
```

AST · строки 340–343

```
342 Инициализирует — : concurrent_vector(init.begin(), init.end(), alloc)
343 Пустое тело функции.
```

<a id="sym-1831907"></a>

## tbb::detail::d1::concurrent_vector::~concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 345 · function

```
tbb::detail::d1::concurrent_vector::~concurrent_vector()
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-1831908"></a>

## tbb::detail::d1::concurrent_vector::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 348 · function

```
concurrent_vector & tbb::detail::d1::concurrent_vector::operator =(const concurrent_vector & other)
```

Границы Ctags · строки 348–351

```
349 Вызывает base_type::operator=(other)
350 Возвращает *this
```

<a id="sym-1831909"></a>

## tbb::detail::d1::concurrent_vector::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 353 · function

```
concurrent_vector & tbb::detail::d1::concurrent_vector::operator =(concurrent_vector && other)
```

Границы Ctags · строки 353–356

```
354 Вызывает base_type::operator=(std::move(other))
355 Возвращает *this
```

<a id="sym-1831910"></a>

## tbb::detail::d1::concurrent_vector::operator =

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 358 · function

```
concurrent_vector & tbb::detail::d1::concurrent_vector::operator =(std::initializer_list<value_type> init)
```

Границы Ctags · строки 358–361

```
359 Вызывает assign(init)
360 Возвращает *this
```

<a id="sym-1831911"></a>

## tbb::detail::d1::concurrent_vector::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 363 · function

```
void tbb::detail::d1::concurrent_vector::assign(size_type count,const value_type & value)
```

AST · строки 363–366

```
364 Вызывает destroy_elements()
365 Вызывает grow_by(count, value)
```

<a id="sym-1831912"></a>

## tbb::detail::d1::concurrent_vector::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 370 · function

```
std::enable_if<is_input_iterator<InputIterator>::value,void>::type tbb::detail::d1::concurrent_vector::assign(InputIterator first,InputIterator last)
```

AST · строки 370–373

```
371 Вызывает destroy_elements()
372 Вызывает grow_by(first, last)
```

<a id="sym-1831913"></a>

## tbb::detail::d1::concurrent_vector::assign

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 375 · function

```
void tbb::detail::d1::concurrent_vector::assign(std::initializer_list<value_type> init)
```

AST · строки 375–378

```
376 Вызывает destroy_elements()
377 Вызывает assign(init.begin(), init.end())
```

<a id="sym-1831914"></a>

## tbb::detail::d1::concurrent_vector::grow_by

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 381 · function

```
iterator tbb::detail::d1::concurrent_vector::grow_by(size_type delta)
```

Возвращает результат internal_grow_by_delta с аргументами delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–383

```
382 Возвращает internal_grow_by_delta(delta)
```

<a id="sym-1831915"></a>

## tbb::detail::d1::concurrent_vector::grow_by

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 385 · function

```
iterator tbb::detail::d1::concurrent_vector::grow_by(size_type delta,const value_type & value)
```

Возвращает результат internal_grow_by_delta с аргументами delta, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–387

```
386 Возвращает internal_grow_by_delta(delta, value)
```

<a id="sym-1831916"></a>

## tbb::detail::d1::concurrent_vector::grow_by

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 391 · function

```
std::enable_if<is_input_iterator<ForwardIterator>::value,iterator>::type tbb::detail::d1::concurrent_vector::grow_by(ForwardIterator first,ForwardIterator last)
```

AST · строки 391–394

```
392 Объявляет — auto delta = std::distance(first, last);
393 Возвращает internal_grow_by_delta(delta, first, last)
```

<a id="sym-1831917"></a>

## tbb::detail::d1::concurrent_vector::grow_by

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 396 · function

```
iterator tbb::detail::d1::concurrent_vector::grow_by(std::initializer_list<value_type> init)
```

AST · строки 396–398

```
397 Возвращает grow_by(init.begin(), init.end())
```

<a id="sym-1831918"></a>

## tbb::detail::d1::concurrent_vector::grow_to_at_least

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 400 · function

```
iterator tbb::detail::d1::concurrent_vector::grow_to_at_least(size_type n)
```

Возвращает результат internal_grow_to_at_least с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–402

```
401 Возвращает internal_grow_to_at_least(n)
```

<a id="sym-1831919"></a>

## tbb::detail::d1::concurrent_vector::grow_to_at_least

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 403 · function

```
iterator tbb::detail::d1::concurrent_vector::grow_to_at_least(size_type n,const value_type & value)
```

Возвращает результат internal_grow_to_at_least с аргументами n, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–405

```
404 Возвращает internal_grow_to_at_least(n, value)
```

<a id="sym-1831920"></a>

## tbb::detail::d1::concurrent_vector::push_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 407 · function

```
iterator tbb::detail::d1::concurrent_vector::push_back(const value_type & item)
```

Возвращает результат internal_emplace_back с аргументами item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–409

```
408 Возвращает internal_emplace_back(item)
```

<a id="sym-1831921"></a>

## tbb::detail::d1::concurrent_vector::push_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 411 · function

```
iterator tbb::detail::d1::concurrent_vector::push_back(value_type && item)
```

AST · строки 411–413

```
412 Возвращает internal_emplace_back(std::move(item))
```

<a id="sym-1831922"></a>

## tbb::detail::d1::concurrent_vector::emplace_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 416 · function

```
iterator tbb::detail::d1::concurrent_vector::emplace_back(Args &&...args)
```

AST · строки 416–418

```
417 Возвращает internal_emplace_back(std::forward<Args>(args)...)
```

<a id="sym-1831923"></a>

## tbb::detail::d1::concurrent_vector::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 421 · function

```
reference tbb::detail::d1::concurrent_vector::operator [](size_type index)
```

Возвращает результат internal_subscript с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–423

```
422 Возвращает internal_subscript(index)
```

<a id="sym-1831924"></a>

## tbb::detail::d1::concurrent_vector::operator []

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 424 · function

```
const_reference tbb::detail::d1::concurrent_vector::operator [](size_type index) const
```

Возвращает результат internal_subscript с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–426

```
425 Возвращает internal_subscript(index)
```

<a id="sym-1831925"></a>

## tbb::detail::d1::concurrent_vector::at

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 428 · function

```
reference tbb::detail::d1::concurrent_vector::at(size_type index)
```

Возвращает результат internal_subscript_with_exceptions с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–430

```
429 Возвращает internal_subscript_with_exceptions(index)
```

<a id="sym-1831926"></a>

## tbb::detail::d1::concurrent_vector::at

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 431 · function

```
const_reference tbb::detail::d1::concurrent_vector::at(size_type index) const
```

Возвращает результат internal_subscript_with_exceptions с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–433

```
432 Возвращает internal_subscript_with_exceptions(index)
```

<a id="sym-1831927"></a>

## tbb::detail::d1::concurrent_vector::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 436 · function

```
range_type tbb::detail::d1::concurrent_vector::range(size_t grainsize=1)
```

AST · строки 436–438

```
437 Возвращает range_type(begin(), end(), grainsize)
```

<a id="sym-1831928"></a>

## tbb::detail::d1::concurrent_vector::range

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 441 · function

```
const_range_type tbb::detail::d1::concurrent_vector::range(size_t grainsize=1) const
```

AST · строки 441–443

```
442 Возвращает const_range_type(begin(), end(), grainsize)
```

<a id="sym-1831929"></a>

## tbb::detail::d1::concurrent_vector::front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 445 · function

```
reference tbb::detail::d1::concurrent_vector::front()
```

Возвращает результат internal_subscript с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–447

```
446 Возвращает internal_subscript(0)
```

<a id="sym-1831930"></a>

## tbb::detail::d1::concurrent_vector::front

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 449 · function

```
const_reference tbb::detail::d1::concurrent_vector::front() const
```

Возвращает результат internal_subscript с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–451

```
450 Возвращает internal_subscript(0)
```

<a id="sym-1831931"></a>

## tbb::detail::d1::concurrent_vector::back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 453 · function

```
reference tbb::detail::d1::concurrent_vector::back()
```

AST · строки 453–455

```
454 Возвращает internal_subscript(size() - 1)
```

<a id="sym-1831932"></a>

## tbb::detail::d1::concurrent_vector::back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 457 · function

```
const_reference tbb::detail::d1::concurrent_vector::back() const
```

AST · строки 457–459

```
458 Возвращает internal_subscript(size() - 1)
```

<a id="sym-1831933"></a>

## tbb::detail::d1::concurrent_vector::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 462 · function

```
iterator tbb::detail::d1::concurrent_vector::begin()
```

Возвращает результат iterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает iterator(*this, 0)
```

<a id="sym-1831934"></a>

## tbb::detail::d1::concurrent_vector::begin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 463 · function

```
const_iterator tbb::detail::d1::concurrent_vector::begin() const
```

Возвращает результат const_iterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–463

```
463 Возвращает const_iterator(*this, 0)
```

<a id="sym-1831935"></a>

## tbb::detail::d1::concurrent_vector::cbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 464 · function

```
const_iterator tbb::detail::d1::concurrent_vector::cbegin() const
```

Возвращает результат const_iterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает const_iterator(*this, 0)
```

<a id="sym-1831936"></a>

## tbb::detail::d1::concurrent_vector::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 466 · function

```
iterator tbb::detail::d1::concurrent_vector::end()
```

AST · строки 466–466

```
466 Возвращает iterator(*this, size())
```

<a id="sym-1831937"></a>

## tbb::detail::d1::concurrent_vector::end

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 467 · function

```
const_iterator tbb::detail::d1::concurrent_vector::end() const
```

AST · строки 467–467

```
467 Возвращает const_iterator(*this, size())
```

<a id="sym-1831938"></a>

## tbb::detail::d1::concurrent_vector::cend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 468 · function

```
const_iterator tbb::detail::d1::concurrent_vector::cend() const
```

AST · строки 468–468

```
468 Возвращает const_iterator(*this, size())
```

<a id="sym-1831939"></a>

## tbb::detail::d1::concurrent_vector::rbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 470 · function

```
reverse_iterator tbb::detail::d1::concurrent_vector::rbegin()
```

AST · строки 470–470

```
470 Возвращает reverse_iterator(end())
```

<a id="sym-1831940"></a>

## tbb::detail::d1::concurrent_vector::rbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 471 · function

```
const_reverse_iterator tbb::detail::d1::concurrent_vector::rbegin() const
```

AST · строки 471–471

```
471 Возвращает const_reverse_iterator(end())
```

<a id="sym-1831941"></a>

## tbb::detail::d1::concurrent_vector::crbegin

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 472 · function

```
const_reverse_iterator tbb::detail::d1::concurrent_vector::crbegin() const
```

AST · строки 472–472

```
472 Возвращает const_reverse_iterator(cend())
```

<a id="sym-1831942"></a>

## tbb::detail::d1::concurrent_vector::rend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 474 · function

```
reverse_iterator tbb::detail::d1::concurrent_vector::rend()
```

AST · строки 474–474

```
474 Возвращает reverse_iterator(begin())
```

<a id="sym-1831943"></a>

## tbb::detail::d1::concurrent_vector::rend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 475 · function

```
const_reverse_iterator tbb::detail::d1::concurrent_vector::rend() const
```

AST · строки 475–475

```
475 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1831944"></a>

## tbb::detail::d1::concurrent_vector::crend

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 476 · function

```
const_reverse_iterator tbb::detail::d1::concurrent_vector::crend() const
```

AST · строки 476–476

```
476 Возвращает const_reverse_iterator(cbegin())
```

<a id="sym-1831945"></a>

## tbb::detail::d1::concurrent_vector::get_allocator

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 478 · function

```
allocator_type tbb::detail::d1::concurrent_vector::get_allocator() const
```

Возвращает результат base_type::get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–480

```
479 Возвращает base_type::get_allocator()
```

<a id="sym-1831946"></a>

## tbb::detail::d1::concurrent_vector::empty

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 483 · function

```
bool tbb::detail::d1::concurrent_vector::empty() const
```

AST · строки 483–485

```
484 Возвращает 0 == size()
```

<a id="sym-1831947"></a>

## tbb::detail::d1::concurrent_vector::size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 487 · function

```
size_type tbb::detail::d1::concurrent_vector::size() const
```

AST · строки 487–489

```
488 Возвращает std::min(this->my_size.load(std::memory_order_acquire), capacity())
```

<a id="sym-1831948"></a>

## tbb::detail::d1::concurrent_vector::max_size

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 491 · function

```
size_type tbb::detail::d1::concurrent_vector::max_size() const
```

AST · строки 491–493

```
492 Возвращает allocator_traits_type::max_size(base_type::get_allocator())
```

<a id="sym-1831949"></a>

## tbb::detail::d1::concurrent_vector::capacity

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 495 · function

```
size_type tbb::detail::d1::concurrent_vector::capacity() const
```

Возвращает результат base_type::capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–497

```
496 Возвращает base_type::capacity()
```

<a id="sym-1831950"></a>

## tbb::detail::d1::concurrent_vector::reserve

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 499 · function

```
void tbb::detail::d1::concurrent_vector::reserve(size_type n)
```

AST · строки 499–508

```
500 Если (n == 0)
500   Завершает вызов без значения
502 Если (n > max_size())
503   Вызывает tbb::detail::throw_exception(exception_id::reservation_length_error)
506 Вызывает this->assign_first_block_if_necessary(this->segment_index_of(n - 1) + 1)
507 Вызывает base_type::reserve(n)
```

<a id="sym-1831951"></a>

## tbb::detail::d1::concurrent_vector::resize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 510 · function

```
void tbb::detail::d1::concurrent_vector::resize(size_type n)
```

Передаёт управление internal_resize с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 510–512

```
511 Вызывает internal_resize(n)
```

<a id="sym-1831952"></a>

## tbb::detail::d1::concurrent_vector::resize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 514 · function

```
void tbb::detail::d1::concurrent_vector::resize(size_type n,const value_type & val)
```

Передаёт управление internal_resize с аргументами n, val. Сам вызов записан как отдельная инструкция.

AST · строки 514–516

```
515 Вызывает internal_resize(n, val)
```

<a id="sym-1831953"></a>

## tbb::detail::d1::concurrent_vector::shrink_to_fit

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 518 · function

```
void tbb::detail::d1::concurrent_vector::shrink_to_fit()
```

Передаёт управление internal_compact без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 518–520

```
519 Вызывает internal_compact()
```

<a id="sym-1831954"></a>

## tbb::detail::d1::concurrent_vector::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 522 · function

```
void tbb::detail::d1::concurrent_vector::swap(concurrent_vector & other)
```

Передаёт управление base_type::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 522–524

```
523 Вызывает base_type::swap(other)
```

<a id="sym-1831955"></a>

## tbb::detail::d1::concurrent_vector::clear

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 526 · function

```
void tbb::detail::d1::concurrent_vector::clear()
```

Передаёт управление destroy_elements без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 526–528

```
527 Вызывает destroy_elements()
```

<a id="sym-1831956"></a>

## tbb::detail::d1::concurrent_vector::allocate_long_table

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 540 · function

```
segment_table_type tbb::detail::d1::concurrent_vector::allocate_long_table(const typename base_type::atomic_segment * embedded_table,size_type start_index)
```

AST · строки 540–566

```
541 Вызывает __TBB_ASSERT(start_index <= this->embedded_table_size, "Start index out of embedded table")
545 Цикл — for (segment_index_type i = 0; this->segment_base(i) < start_index; ++i)
546   Вызывает spin_wait_while_eq(embedded_table[i], segment_type(nullptr))
550 Если (this->get_table() != embedded_table)
551   Возвращает nullptr
555 Объявляет — segment_table_type new_segment_table = segment_table_allocator_traits::allocate(base_type::get_allocator(), this->pointers_per_long_table);
557 Цикл — for (size_type segment_index = 0; segment_index < this->pointers_per_embedded_table; ++segment_index)
558   Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), &new_segment_table[segment_index], embedded_table[segment_index].load(std::memory_order_relaxed))
561 Цикл — for (size_type segment_index = this->pointers_per_embedded_table; segment_index < this->pointers_per_long_table; ++segment_index)
562   Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), &new_segment_table[segment_index], nullptr)
565 Возвращает new_segment_table
```

<a id="sym-1831957"></a>

## tbb::detail::d1::concurrent_vector::create_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 569 · function

```
segment_type tbb::detail::d1::concurrent_vector::create_segment(segment_table_type table,segment_index_type seg_index,size_type index)
```

AST · строки 569–629

```
570 Объявляет — size_type first_block = this->my_first_block.load(std::memory_order_relaxed);
572 Если (seg_index < first_block)
574   Если (table[0].load(std::memory_order_acquire) != nullptr)
575     Вызывает spin_wait_while_eq(table[seg_index], segment_type(nullptr))
576     Возвращает nullptr
579   Объявляет — segment_element_allocator_type segment_allocator(base_type::get_allocator());
580   Объявляет — segment_type new_segment = nullptr;
581   Объявляет — size_type first_block_size = this->segment_size(first_block);
582   Вызывает try_call( [&] { new_segment = segment_element_allocator_traits::allocate(segment_allocator, first_block_size); } ).on_exception( [&] { segment_type disabled_segment = nullptr; if (table[0].compare_exchange_strong(disabled_segment, this->segment_allocation_failure_tag)) { size_type end_segment = table == this->my_embedded_table ? this->pointers_per_embedded_table : first_block; for (size_type i = 1; i < end_segment; ++i) { table[i].store(this->segment_allocation_failure_tag, std::memory_order_release); } } })
594   Объявляет — segment_type disabled_segment = nullptr;
595   Если (table[0].compare_exchange_strong(disabled_segment, new_segment))
596     Вызывает this->extend_table_if_necessary(table, /*start_index*/0, /*end_index*/first_block_size)
597     Цикл — for (size_type i = 1; i < first_block; ++i)
598       Вызывает table[i].store(new_segment, std::memory_order_release)
602     Цикл — for (size_type i = 1; i < first_block && i < this->pointers_per_embedded_table; ++i)
603       Вызывает this->my_embedded_table[i].store(new_segment, std::memory_order_release)
605   Иначе
605     Если (new_segment != this->segment_allocation_failure_tag)
607       Вызывает segment_element_allocator_traits::deallocate(segment_allocator, new_segment, first_block_size)
609       Вызывает spin_wait_while_eq(table[seg_index], segment_type(nullptr))
611 Иначе
612   Объявляет — size_type offset = this->segment_base(seg_index);
613   Если (index == offset)
614     Вызывает __TBB_ASSERT(table[seg_index].load(std::memory_order_relaxed) == nullptr, "Only this thread can enable this segment")
615     Объявляет — segment_element_allocator_type segment_allocator(base_type::get_allocator());
616     Объявляет — segment_type new_segment = this->segment_allocation_failure_tag;
617     Вызывает try_call( [&] { new_segment = segment_element_allocator_traits::allocate(segment_allocator,this->segment_size(seg_index)); // Shift base address to simplify access by index new_segment -= this->segment_base(seg_index); } ).on_completion( [&] { table[seg_index].store(new_segment, std::memory_order_release); })
624   Иначе
625     Вызывает spin_wait_while_eq(table[seg_index], segment_type(nullptr))
628 Возвращает nullptr
```

<a id="sym-1831958"></a>

## tbb::detail::d1::concurrent_vector::create_segment::__anondcd4e1580902

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 582 · function

```
tbb::detail::d1::concurrent_vector::create_segment::__anondcd4e1580902
```

Лямбда AST · строки 582–584

```
582 Захват лямбды — [&]
583 Записывает в new_segment значение segment_element_allocator_traits::allocate(segment_allocator, first_block_size)
```

<a id="sym-1831959"></a>

## tbb::detail::d1::concurrent_vector::create_segment::__anondcd4e1580a02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 584 · function

```
tbb::detail::d1::concurrent_vector::create_segment::__anondcd4e1580a02
```

Лямбда AST · строки 584–592

```
584 Захват лямбды — [&]
585 Объявляет — segment_type disabled_segment = nullptr;
586 Если (table[0].compare_exchange_strong(disabled_segment, this->segment_allocation_failure_tag))
587   Объявляет — size_type end_segment = table == this->my_embedded_table ? this->pointers_per_embedded_table : first_block;
588   Цикл — for (size_type i = 1; i < end_segment; ++i)
589     Вызывает table[i].store(this->segment_allocation_failure_tag, std::memory_order_release)
```

<a id="sym-1831960"></a>

## tbb::detail::d1::concurrent_vector::create_segment::__anondcd4e1580b02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 617 · function

```
tbb::detail::d1::concurrent_vector::create_segment::__anondcd4e1580b02
```

Лямбда AST · строки 617–621

```
617 Захват лямбды — [&]
618 Записывает в new_segment значение segment_element_allocator_traits::allocate(segment_allocator,this->segment_size(seg_index))
620 Обновляет new_segment операцией -= с this->segment_base(seg_index)
```

<a id="sym-1831961"></a>

## tbb::detail::d1::concurrent_vector::create_segment::__anondcd4e1580c02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 621 · function

```
tbb::detail::d1::concurrent_vector::create_segment::__anondcd4e1580c02
```

Лямбда AST · строки 621–623

```
621 Захват лямбды — [&]
622 Вызывает table[seg_index].store(new_segment, std::memory_order_release)
```

<a id="sym-1831962"></a>

## tbb::detail::d1::concurrent_vector::number_of_elements_in_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 632 · function

```
size_type tbb::detail::d1::concurrent_vector::number_of_elements_in_segment(segment_index_type seg_index)
```

AST · строки 632–645

```
633 Объявляет — size_type curr_vector_size = this->my_size.load(std::memory_order_relaxed);
634 Объявляет — size_type curr_segment_base = this->segment_base(seg_index);
636 Если (seg_index == 0)
637   Возвращает std::min(curr_vector_size, this->segment_size(seg_index))
638 Иначе
640   Если (curr_vector_size < curr_segment_base)
641     Возвращает 0
643   Возвращает curr_segment_base * 2 > curr_vector_size ? curr_vector_size - curr_segment_base : curr_segment_base
```

<a id="sym-1831963"></a>

## tbb::detail::d1::concurrent_vector::nullify_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 647 · function

```
segment_type tbb::detail::d1::concurrent_vector::nullify_segment(segment_table_type table,size_type segment_index)
```

AST · строки 647–660

```
648 Объявляет — segment_type target_segment = table[segment_index].load(std::memory_order_relaxed);
649 Если (segment_index >= this->my_first_block)
650   Вызывает table[segment_index].store(nullptr, std::memory_order_relaxed)
651 Иначе
652   Если (segment_index == 0)
653     Цикл — for (size_type i = 0; i < this->my_first_block; ++i)
654       Вызывает table[i].store(nullptr, std::memory_order_relaxed)
659 Возвращает target_segment
```

<a id="sym-1831964"></a>

## tbb::detail::d1::concurrent_vector::deallocate_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 662 · function

```
void tbb::detail::d1::concurrent_vector::deallocate_segment(segment_type address,segment_index_type seg_index)
```

AST · строки 662–672

```
663 Объявляет — segment_element_allocator_type segment_allocator(base_type::get_allocator());
664 Объявляет — size_type first_block = this->my_first_block.load(std::memory_order_relaxed);
665 Если (seg_index >= first_block)
666   Вызывает segment_element_allocator_traits::deallocate(segment_allocator, address, this->segment_size(seg_index))
668 Иначе
668   Если (seg_index == 0)
669     Объявляет — size_type elements_to_deallocate = first_block > 0 ? this->segment_size(first_block) : this->segment_size(0);
670     Вызывает segment_element_allocator_traits::deallocate(segment_allocator, address, elements_to_deallocate)
```

<a id="sym-1831965"></a>

## tbb::detail::d1::concurrent_vector::destroy_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 675 · function

```
void tbb::detail::d1::concurrent_vector::destroy_segment(segment_type address,segment_index_type seg_index)
```

AST · строки 675–684

```
676 Объявляет — size_type elements_to_destroy = number_of_elements_in_segment(seg_index);
677 Объявляет — segment_element_allocator_type segment_allocator(base_type::get_allocator());
679 Цикл — for (size_type i = 0; i < elements_to_destroy; ++i)
680   Вызывает segment_element_allocator_traits::destroy(segment_allocator, address + i)
683 Вызывает deallocate_segment(address, seg_index)
```

<a id="sym-1831966"></a>

## tbb::detail::d1::concurrent_vector::copy_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 687 · function

```
void tbb::detail::d1::concurrent_vector::copy_segment(segment_index_type seg_index,segment_type from,segment_type to)
```

AST · строки 687–707

```
688 Объявляет — size_type i = 0;
689 Вызывает try_call( [&] { for (; i != number_of_elements_in_segment(seg_index); ++i) { segment_table_allocator_traits::construct(base_type::get_allocator(), to + i, from[i]); } } ).on_exception( [&] { // Zero-initialize items left not constructed after the exception zero_unconstructed_elements(this->get_segment(seg_index) + i, this->segment_size(seg_index) - i); segment_index_type last_segment = this->segment_index_of(this->my_size.load(std::memory_order_relaxed)); auto table = this->get_table(); for (segment_index_type j = seg_index + 1; j != last_segment; ++j) { auto curr_segment = table[j].load(std::memory_order_relaxed); if (curr_segment) { zero_unconstructed_elements(curr_segment + this->segment_base(j), this->segment_size(j)); } } this->my_size.store(this->segment_size(seg_index) + i, std::memory_order_relaxed); })
```

<a id="sym-1831967"></a>

## tbb::detail::d1::concurrent_vector::copy_segment::__anondcd4e1580d02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 689 · function

```
tbb::detail::d1::concurrent_vector::copy_segment::__anondcd4e1580d02
```

Лямбда AST · строки 689–693

```
689 Захват лямбды — [&]
690 Цикл — for (; i != number_of_elements_in_segment(seg_index); ++i)
691   Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), to + i, from[i])
```

<a id="sym-1831968"></a>

## tbb::detail::d1::concurrent_vector::copy_segment::__anondcd4e1580e02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 693 · function

```
tbb::detail::d1::concurrent_vector::copy_segment::__anondcd4e1580e02
```

Лямбда AST · строки 693–706

```
693 Захват лямбды — [&]
695 Вызывает zero_unconstructed_elements(this->get_segment(seg_index) + i, this->segment_size(seg_index) - i)
697 Объявляет — segment_index_type last_segment = this->segment_index_of(this->my_size.load(std::memory_order_relaxed));
698 Объявляет — auto table = this->get_table();
699 Цикл — for (segment_index_type j = seg_index + 1; j != last_segment; ++j)
700   Объявляет — auto curr_segment = table[j].load(std::memory_order_relaxed);
701   Если (curr_segment)
702     Вызывает zero_unconstructed_elements(curr_segment + this->segment_base(j), this->segment_size(j))
705 Вызывает this->my_size.store(this->segment_size(seg_index) + i, std::memory_order_relaxed)
```

<a id="sym-1831969"></a>

## tbb::detail::d1::concurrent_vector::move_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 710 · function

```
void tbb::detail::d1::concurrent_vector::move_segment(segment_index_type seg_index,segment_type from,segment_type to)
```

AST · строки 710–730

```
711 Объявляет — size_type i = 0;
712 Вызывает try_call( [&] { for (; i != number_of_elements_in_segment(seg_index); ++i) { segment_table_allocator_traits::construct(base_type::get_allocator(), to + i, std::move(from[i])); } } ).on_exception( [&] { // Zero-initialize items left not constructed after the exception zero_unconstructed_elements(this->get_segment(seg_index) + i, this->segment_size(seg_index) - i); segment_index_type last_segment = this->segment_index_of(this->my_size.load(std::memory_order_relaxed)); auto table = this->get_table(); for (segment_index_type j = seg_index + 1; j != last_segment; ++j) { auto curr_segment = table[j].load(std::memory_order_relaxed); if (curr_segment) { zero_unconstructed_elements(curr_segment + this->segment_base(j), this->segment_size(j)); } } this->my_size.store(this->segment_size(seg_index) + i, std::memory_order_relaxed); })
```

<a id="sym-1831970"></a>

## tbb::detail::d1::concurrent_vector::move_segment::__anondcd4e1580f02

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 712 · function

```
tbb::detail::d1::concurrent_vector::move_segment::__anondcd4e1580f02
```

Лямбда AST · строки 712–716

```
712 Захват лямбды — [&]
713 Цикл — for (; i != number_of_elements_in_segment(seg_index); ++i)
714   Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), to + i, std::move(from[i]))
```

<a id="sym-1831971"></a>

## tbb::detail::d1::concurrent_vector::move_segment::__anondcd4e1581002

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 716 · function

```
tbb::detail::d1::concurrent_vector::move_segment::__anondcd4e1581002
```

Лямбда AST · строки 716–729

```
716 Захват лямбды — [&]
718 Вызывает zero_unconstructed_elements(this->get_segment(seg_index) + i, this->segment_size(seg_index) - i)
720 Объявляет — segment_index_type last_segment = this->segment_index_of(this->my_size.load(std::memory_order_relaxed));
721 Объявляет — auto table = this->get_table();
722 Цикл — for (segment_index_type j = seg_index + 1; j != last_segment; ++j)
723   Объявляет — auto curr_segment = table[j].load(std::memory_order_relaxed);
724   Если (curr_segment)
725     Вызывает zero_unconstructed_elements(curr_segment + this->segment_base(j), this->segment_size(j))
728 Вызывает this->my_size.store(this->segment_size(seg_index) + i, std::memory_order_relaxed)
```

<a id="sym-1831972"></a>

## tbb::detail::d1::concurrent_vector::is_first_element_in_segment

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 732 · function

```
bool tbb::detail::d1::concurrent_vector::is_first_element_in_segment(size_type index)
```

Возвращает результат is_power_of_two_at_least с аргументами index, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает is_power_of_two_at_least(index, 2)
```

<a id="sym-1831973"></a>

## tbb::detail::d1::concurrent_vector::internal_subscript

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 737 · function

```
const_reference tbb::detail::d1::concurrent_vector::internal_subscript(size_type index) const
```

AST · строки 737–739

```
738 Возвращает const_cast<self_type*>(this)->internal_subscript(index)
```

<a id="sym-1831974"></a>

## tbb::detail::d1::concurrent_vector::internal_subscript

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 741 · function

```
reference tbb::detail::d1::concurrent_vector::internal_subscript(size_type index)
```

AST · строки 741–744

```
742 Вызывает __TBB_ASSERT(index < this->my_size.load(std::memory_order_relaxed), "Invalid subscript index")
743 Возвращает base_type::template internal_subscript</*allow_out_of_range_access=*/false>(index)
```

<a id="sym-1831975"></a>

## tbb::detail::d1::concurrent_vector::internal_subscript_with_exceptions

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 746 · function

```
const_reference tbb::detail::d1::concurrent_vector::internal_subscript_with_exceptions(size_type index) const
```

AST · строки 746–748

```
747 Возвращает const_cast<self_type*>(this)->internal_subscript_with_exceptions(index)
```

<a id="sym-1831976"></a>

## tbb::detail::d1::concurrent_vector::internal_subscript_with_exceptions

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 750 · function

```
reference tbb::detail::d1::concurrent_vector::internal_subscript_with_exceptions(size_type index)
```

AST · строки 750–767

```
751 Если (index >= this->my_size.load(std::memory_order_acquire))
752   Вызывает tbb::detail::throw_exception(exception_id::out_of_range)
755 Объявляет — segment_table_type table = this->my_segment_table.load(std::memory_order_acquire);
757 Объявляет — size_type seg_index = this->segment_index_of(index);
758 Если (base_type::number_of_segments(table) < seg_index)
759   Вызывает tbb::detail::throw_exception(exception_id::out_of_range)
762 Если (table[seg_index] <= this->segment_allocation_failure_tag)
763   Вызывает tbb::detail::throw_exception(exception_id::out_of_range)
766 Возвращает base_type::template internal_subscript</*allow_out_of_range_access=*/false>(index)
```

<a id="sym-1831977"></a>

## tbb::detail::d1::concurrent_vector::zero_unconstructed_elements

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 769 · function

```
void tbb::detail::d1::concurrent_vector::zero_unconstructed_elements(pointer start,size_type count)
```

AST · строки 769–771

```
770 Вызывает std::memset(static_cast<void *>(start), 0, count * sizeof(value_type))
```

<a id="sym-1831978"></a>

## tbb::detail::d1::concurrent_vector::internal_emplace_back

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 774 · function

```
iterator tbb::detail::d1::concurrent_vector::internal_emplace_back(Args &&...args)
```

AST · строки 774–788

```
775 Объявляет — size_type old_size = this->my_size++;
776 Вызывает this->assign_first_block_if_necessary(default_first_block_size)
777 Объявляет — auto element_address = &base_type::template internal_subscript</*allow_out_of_range_access=*/true>(old_size);
781 Объявляет — auto value_guard = make_raii_guard([&] { zero_unconstructed_elements(element_address, /*count =*/1); });
785 Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), element_address, std::forward<Args>(args)...)
786 Вызывает value_guard.dismiss()
787 Возвращает iterator(*this, old_size, element_address)
```

<a id="sym-1831979"></a>

## tbb::detail::d1::concurrent_vector::internal_emplace_back::__anondcd4e1581102

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 781 · function

```
tbb::detail::d1::concurrent_vector::internal_emplace_back::__anondcd4e1581102
```

Лямбда AST · строки 781–783

```
781 Захват лямбды — [&]
782 Вызывает zero_unconstructed_elements(element_address, /*count =*/1)
```

<a id="sym-1831980"></a>

## tbb::detail::d1::concurrent_vector::internal_loop_construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 791 · function

```
void tbb::detail::d1::concurrent_vector::internal_loop_construct(segment_table_type table,size_type start_idx,size_type end_idx,const Args &...args)
```

AST · строки 791–808

```
792 Операция — static_assert(sizeof...(Args) < 2, "Too many parameters");
793 Цикл — for (size_type idx = start_idx; idx < end_idx; ++idx)
794   Объявляет — auto element_address = &base_type::template internal_subscript</*allow_out_of_range_access=*/true>(idx);
797   Объявляет — auto value_guard = make_raii_guard( [&] { segment_index_type last_allocated_segment = this->find_last_allocated_segment(table); size_type segment_size = this->segment_size(last_allocated_segment); end_idx = end_idx < segment_size ? end_idx : segment_size; for (size_type i = idx; i < end_idx; ++i) { zero_unconstructed_elements(&this->internal_subscript(i), /*count =*/1); } });
805   Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), element_address, args...)
806   Вызывает value_guard.dismiss()
```

<a id="sym-1831981"></a>

## tbb::detail::d1::concurrent_vector::internal_loop_construct::__anondcd4e1581202

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 797 · function

```
tbb::detail::d1::concurrent_vector::internal_loop_construct::__anondcd4e1581202
```

Лямбда AST · строки 797–804

```
797 Захват лямбды — [&]
798 Объявляет — segment_index_type last_allocated_segment = this->find_last_allocated_segment(table);
799 Объявляет — size_type segment_size = this->segment_size(last_allocated_segment);
800 Записывает в end_idx значение end_idx < segment_size ? end_idx : segment_size
801 Цикл — for (size_type i = idx; i < end_idx; ++i)
802   Вызывает zero_unconstructed_elements(&this->internal_subscript(i), /*count =*/1)
```

<a id="sym-1831982"></a>

## tbb::detail::d1::concurrent_vector::internal_loop_construct

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 811 · function

```
void tbb::detail::d1::concurrent_vector::internal_loop_construct(segment_table_type table,size_type start_idx,size_type end_idx,ForwardIterator first,ForwardIterator)
```

AST · строки 811–825

```
812 Цикл — for (size_type idx = start_idx; idx < end_idx; ++idx)
813   Объявляет — auto element_address = &base_type::template internal_subscript</*allow_out_of_range_access=*/true>(idx);
814   Вызывает try_call( [&] { segment_table_allocator_traits::construct(base_type::get_allocator(), element_address, *first++); } ).on_exception( [&] { segment_index_type last_allocated_segment = this->find_last_allocated_segment(table); size_type segment_size = this->segment_size(last_allocated_segment); end_idx = end_idx < segment_size ? end_idx : segment_size; for (size_type i = idx; i < end_idx; ++i) { zero_unconstructed_elements(&this->internal_subscript(i), /*count =*/1); } })
```

<a id="sym-1831983"></a>

## tbb::detail::d1::concurrent_vector::internal_loop_construct::__anondcd4e1581302

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 814 · function

```
tbb::detail::d1::concurrent_vector::internal_loop_construct::__anondcd4e1581302
```

Лямбда AST · строки 814–816

```
814 Захват лямбды — [&]
815 Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), element_address, *first++)
```

<a id="sym-1831984"></a>

## tbb::detail::d1::concurrent_vector::internal_loop_construct::__anondcd4e1581402

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 816 · function

```
tbb::detail::d1::concurrent_vector::internal_loop_construct::__anondcd4e1581402
```

Лямбда AST · строки 816–823

```
816 Захват лямбды — [&]
817 Объявляет — segment_index_type last_allocated_segment = this->find_last_allocated_segment(table);
818 Объявляет — size_type segment_size = this->segment_size(last_allocated_segment);
819 Записывает в end_idx значение end_idx < segment_size ? end_idx : segment_size
820 Цикл — for (size_type i = idx; i < end_idx; ++i)
821   Вызывает zero_unconstructed_elements(&this->internal_subscript(i), /*count =*/1)
```

<a id="sym-1831985"></a>

## tbb::detail::d1::concurrent_vector::internal_grow

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 828 · function

```
iterator tbb::detail::d1::concurrent_vector::internal_grow(size_type start_idx,size_type end_idx,const Args &...args)
```

AST · строки 828–849

```
829 Объявляет — size_type seg_index = this->segment_index_of(end_idx - 1);
830 Вызывает this->assign_first_block_if_necessary(seg_index + 1)
831 Объявляет — segment_table_type table = this->get_table();
832 Вызывает this->extend_table_if_necessary(table, start_idx, end_idx)
834 Если (seg_index > this->my_first_block.load(std::memory_order_relaxed))
837   Если (table[seg_index].load(std::memory_order_relaxed) == nullptr)
838     Объявляет — size_type first_element = this->segment_base(seg_index);
839     Если (first_element >= start_idx && first_element < end_idx)
840       Объявляет — segment_type segment = table[seg_index].load(std::memory_order_relaxed);
841       Вызывает base_type::enable_segment(segment, table, seg_index, first_element)
846 Вызывает internal_loop_construct(table, start_idx, end_idx, args...)
848 Возвращает iterator(*this, start_idx, &base_type::template internal_subscript</*allow_out_of_range_access=*/false>(start_idx))
```

<a id="sym-1831986"></a>

## tbb::detail::d1::concurrent_vector::internal_grow_by_delta

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 853 · function

```
iterator tbb::detail::d1::concurrent_vector::internal_grow_by_delta(size_type delta,const Args &...args)
```

AST · строки 853–861

```
854 Если (delta == size_type(0))
855   Возвращает end()
857 Объявляет — size_type start_idx = this->my_size.fetch_add(delta);
858 Объявляет — size_type end_idx = start_idx + delta;
860 Возвращает internal_grow(start_idx, end_idx, args...)
```

<a id="sym-1831987"></a>

## tbb::detail::d1::concurrent_vector::internal_grow_to_at_least

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 864 · function

```
iterator tbb::detail::d1::concurrent_vector::internal_grow_to_at_least(size_type new_size,const Args &...args)
```

AST · строки 864–898

```
865 Объявляет — size_type old_size = this->my_size.load(std::memory_order_relaxed);
866 Если (new_size == size_type(0))
866   Возвращает iterator(*this, 0)
867 Цикл с условием — while (old_size < new_size && !this->my_size.compare_exchange_weak(old_size, new_size))
870 Объявляет — int delta = static_cast<int>(new_size) - static_cast<int>(old_size);
871 Если (delta > 0)
872   Возвращает internal_grow(old_size, new_size, args...)
875 Объявляет — size_type end_segment = this->segment_index_of(new_size - 1);
878 Если (end_segment >= this->pointers_per_embedded_table && this->get_table() == this->my_embedded_table)
881   Вызывает spin_wait_while_eq(this->my_segment_table, this->my_embedded_table)
884 Цикл — for (segment_index_type seg_idx = 0; seg_idx <= end_segment; ++seg_idx)
885   Если (this->get_table()[seg_idx].load(std::memory_order_relaxed) == nullptr)
886     Объявляет — atomic_backoff backoff(true);
887     Цикл с условием — while (this->get_table()[seg_idx].load(std::memory_order_relaxed) == nullptr)
888       Вызывает backoff.pause()
893 Ветка препроцессора — #if TBB_USE_DEBUG
894   Объявляет — size_type cap = capacity();
895   Вызывает __TBB_ASSERT( cap >= new_size, nullptr)
897 Возвращает iterator(*this, size())
```

<a id="sym-1831988"></a>

## tbb::detail::d1::concurrent_vector::internal_resize

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 901 · function

```
void tbb::detail::d1::concurrent_vector::internal_resize(size_type n,const Args &...args)
```

AST · строки 901–931

```
902 Если (n == 0)
903   Вызывает clear()
904   Завершает вызов без значения
907 Объявляет — size_type old_size = this->my_size.load(std::memory_order_acquire);
908 Если (n > old_size)
909   Вызывает reserve(n)
910   Вызывает grow_to_at_least(n, args...)
911 Иначе
912   Если (old_size == n)
913     Завершает вызов без значения
915   Объявляет — size_type last_segment = this->segment_index_of(old_size - 1);
917   Цикл — for (size_type seg_idx = this->segment_index_of(n - 1) + 1; seg_idx <= last_segment; ++seg_idx)
918     Вызывает this->delete_segment(seg_idx)
923   Объявляет — size_type n_segment = this->segment_index_of(n - 1);
924   Объявляет — size_type last_index_to_destroy = std::min(this->segment_base(n_segment) + this->segment_size(n_segment), old_size);
926   Цикл — for (size_type idx = n; idx < last_index_to_destroy; ++idx)
927     Вызывает segment_table_allocator_traits::destroy(base_type::get_allocator(), &base_type::template internal_subscript</*allow_out_of_range_access=*/false>(idx))
929   Вызывает this->my_size.store(n, std::memory_order_release)
```

<a id="sym-1831989"></a>

## tbb::detail::d1::concurrent_vector::destroy_elements

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 933 · function

```
void tbb::detail::d1::concurrent_vector::destroy_elements()
```

AST · строки 933–939

```
934 Объявляет — allocator_type alloc(base_type::get_allocator());
935 Цикл — for (size_type i = 0; i < this->my_size.load(std::memory_order_relaxed); ++i)
936   Вызывает allocator_traits_type::destroy(alloc, &base_type::template internal_subscript</*allow_out_of_range_access=*/false>(i))
938 Вызывает this->my_size.store(0, std::memory_order_relaxed)
```

<a id="sym-1831990"></a>

## tbb::detail::d1::concurrent_vector::incompact_predicate

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 941 · function

```
bool tbb::detail::d1::concurrent_vector::incompact_predicate(size_type size)
```

AST · строки 941–945

```
943 Объявляет — const size_type page_size = 4096;
944 Возвращает size < page_size || ((size - 1) % page_size < page_size / 2 && size < page_size * 128)
```

<a id="sym-1831991"></a>

## tbb::detail::d1::concurrent_vector::internal_compact

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 947 · function

```
void tbb::detail::d1::concurrent_vector::internal_compact()
```

AST с фрагментами · строки 947–1036

```
948 Объявляет — const size_type curr_size = this->my_size.load(std::memory_order_relaxed);
949 Объявляет — segment_table_type table = this->get_table();
950 Объявляет — const segment_index_type k_end = this->find_last_allocated_segment(table);
951 Объявляет — const segment_index_type k_stop = curr_size ? this->segment_index_of(curr_size - 1) + 1 : 0;
952 Объявляет — const segment_index_type first_block = this->my_first_block;
954 Объявляет — segment_index_type k = first_block;
955 Если (k_stop < first_block)
956   Записывает в k значение k_stop
958 Иначе
959   Цикл с условием — while (k < k_stop && incompact_predicate(this->segment_size(k) * sizeof(value_type)))
959     Операция — k++
962 Если (k_stop == k_end && k == first_block)
963   Завершает вызов без значения
967 Если (k != first_block && k)
968   Объявляет — size_type max_block = std::max(first_block, k);
970   Объявляет — auto buffer_table = segment_table_allocator_traits::allocate(base_type::get_allocator(), max_block);
972   Цикл — for (size_type seg_idx = 0; seg_idx < max_block; ++seg_idx)
973     Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), &buffer_table[seg_idx], table[seg_idx].load(std::memory_order_relaxed))
975     Вызывает table[seg_idx].store(nullptr, std::memory_order_relaxed)
978   Вызывает this->my_first_block.store(k, std::memory_order_relaxed)
979   Объявляет — size_type index = 0;
980   Вызывает try_call( [&] { for (; index < std::min(this->segment_size(max_block), curr_size); ++index) { auto element_address = &static_cast<base_type*>(this)->operator[](index); segment_index_type seg_idx = this->segment_index_of(index); segment_table_allocator_traits::construct(base_type::get_allocator(), element_address, std::move_if_noexcept(buffer_table[seg_idx].load(std::memory_order_relaxed)[index])); } } ).on_exception( [&] { segment_element_allocator_type allocator(base_type::get_allocator()); for (size_type i = 0; i < index; ++i) { auto element_adress = &this->operator[](i); segment_element_allocator_traits::destroy(allocator, element_adress); } segment_element_allocator_traits::deallocate(allocator, table[0].load(std::memory_order_relaxed), this->segment_size(max_block)); for (size_type seg_idx = 0; seg_idx < max_block; ++seg_idx) { table[seg_idx].store(buffer_table[seg_idx].load(std::memory_order_relaxed), std::memory_order_relaxed); buffer_table[seg_idx].store(nullptr, std::memory_order_relaxed); } segment_table_allocator_traits::deallocate(base_type::get_allocator(), buffer_table, max_block); this->my_first_block.store(first_block, std::memory_order_relaxed); })
1010   Вызывает this->my_first_block.store(first_block, std::memory_order_relaxed)
1011   Цикл — for (size_type seg_idx = max_block; seg_idx > 0 ; --seg_idx)
1012     Объявляет — auto curr_segment = buffer_table[seg_idx - 1].load(std::memory_order_relaxed);
1013     Если (curr_segment != nullptr)
1014       Вызывает destroy_segment(buffer_table[seg_idx - 1].load(std::memory_order_relaxed) + this->segment_base(seg_idx - 1), seg_idx - 1)
1019   Вызывает this->my_first_block.store(k, std::memory_order_relaxed)
1021   Цикл — for (size_type seg_idx = 0; seg_idx < max_block; ++seg_idx)
1022     Вызывает segment_table_allocator_traits::destroy(base_type::get_allocator(), &buffer_table[seg_idx])
1025   Вызывает segment_table_allocator_traits::deallocate(base_type::get_allocator(), buffer_table, max_block)
1028 Если (k_stop < k_end)
1029   Цикл — for (size_type seg_idx = k_end; seg_idx != k_stop; --seg_idx)
1030     Если (table[seg_idx - 1].load(std::memory_order_relaxed) != nullptr)
1031       Вызывает this->delete_segment(seg_idx - 1)
1034   Если (!k)
1034     Вызывает this->my_first_block.store(0, std::memory_order_relaxed)
```

<a id="sym-1831992"></a>

## tbb::detail::d1::concurrent_vector::internal_compact::__anondcd4e1581502

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 980 · function

```
tbb::detail::d1::concurrent_vector::internal_compact::__anondcd4e1581502
```

Лямбда AST с фрагментами · строки 980–987

```
980 Захват лямбды — [&]
981 Цикл — for (; index < std::min(this->segment_size(max_block), curr_size); ++index)
982   Объявляет — auto element_address = &static_cast<base_type*>(this)->operator[](index);
983   Объявляет — segment_index_type seg_idx = this->segment_index_of(index);
984   Вызывает segment_table_allocator_traits::construct(base_type::get_allocator(), element_address, std::move_if_noexcept(buffer_table[seg_idx].load(std::memory_order_relaxed)[index]))
```

<a id="sym-1831993"></a>

## tbb::detail::d1::concurrent_vector::internal_compact::__anondcd4e1581602

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 987 · function

```
tbb::detail::d1::concurrent_vector::internal_compact::__anondcd4e1581602
```

Лямбда AST с фрагментами · строки 987–1004

```
987 Захват лямбды — [&]
988 Объявляет — segment_element_allocator_type allocator(base_type::get_allocator());
989 Цикл — for (size_type i = 0; i < index; ++i)
990   Объявляет — auto element_adress = &this->operator[](i);
991   Вызывает segment_element_allocator_traits::destroy(allocator, element_adress)
993 Вызывает segment_element_allocator_traits::deallocate(allocator, table[0].load(std::memory_order_relaxed), this->segment_size(max_block))
996 Цикл — for (size_type seg_idx = 0; seg_idx < max_block; ++seg_idx)
997   Вызывает table[seg_idx].store(buffer_table[seg_idx].load(std::memory_order_relaxed), std::memory_order_relaxed)
999   Вызывает buffer_table[seg_idx].store(nullptr, std::memory_order_relaxed)
1001 Вызывает segment_table_allocator_traits::deallocate(base_type::get_allocator(), buffer_table, max_block)
1003 Вызывает this->my_first_block.store(first_block, std::memory_order_relaxed)
```

<a id="sym-1831994"></a>

## tbb::detail::d1::concurrent_vector

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1051 · prototype

```
tbb::detail::d1::concurrent_vector(It,It,Alloc=Alloc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1831995"></a>

## tbb::detail::d1::swap

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1056 · function

```
void tbb::detail::d1::swap(concurrent_vector<T,Allocator> & lhs,concurrent_vector<T,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1056–1060

```
1059 Вызывает lhs.swap(rhs)
```

<a id="sym-1831996"></a>

## tbb::detail::d1::operator ==

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1063 · function

```
bool tbb::detail::d1::operator ==(const concurrent_vector<T,Allocator> & lhs,const concurrent_vector<T,Allocator> & rhs)
```

AST · строки 1063–1067

```
1066 Возвращает lhs.size() == rhs.size() && std::equal(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-1831997"></a>

## tbb::detail::d1::operator !=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1071 · function

```
bool tbb::detail::d1::operator !=(const concurrent_vector<T,Allocator> & lhs,const concurrent_vector<T,Allocator> & rhs)
```

AST · строки 1071–1075

```
1074 Возвращает !(lhs == rhs)
```

<a id="sym-1831998"></a>

## tbb::detail::d1::operator <=>

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1081 · function

```
tbb::detail::synthesized_three_way_result<typename concurrent_vector<T,Allocator>::value_type> tbb::detail::d1::operator <=>(const concurrent_vector<T,Allocator> & lhs,const concurrent_vector<T,Allocator> & rhs)
```

AST · строки 1081–1087

```
1084 Возвращает std::lexicographical_compare_three_way(lhs.begin(), lhs.end(), rhs.begin(), rhs.end(), tbb::detail::synthesized_three_way_comparator{})
```

<a id="sym-1831999"></a>

## tbb::detail::d1::operator <

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1092 · function

```
bool tbb::detail::d1::operator <(const concurrent_vector<T,Allocator> & lhs,const concurrent_vector<T,Allocator> & rhs)
```

AST · строки 1092–1096

```
1095 Возвращает std::lexicographical_compare(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
```

<a id="sym-1832000"></a>

## tbb::detail::d1::operator <=

Source/ThirdParty/Intel/TBB/Deploy/oneTBB-2022.3.0/include/oneapi/tbb/concurrent_vector.h, строка 1099 · function

```
bool tbb::detail::d1::operator <=(const concurrent_vector<T,Allocator> & lhs,const concurrent_vector<T,Allocator> & rhs)
```

AST · строки 1099–1103

```
1102 Возвращает !(rhs < lhs)
```

