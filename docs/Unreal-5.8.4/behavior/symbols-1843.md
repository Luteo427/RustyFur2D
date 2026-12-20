# Записи 1842001–1843000

[По модулям](README.md) · [Предыдущий том](symbols-1842.md) · [Следующий том](symbols-1844.md)

<a id="sym-1842001"></a>

## MTL::HeapDescriptor::setHazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 180 · function

```
_MTL_INLINE void MTL::HeapDescriptor::setHazardTrackingMode(MTL::HazardTrackingMode hazardTrackingMode)
```

Границы Ctags · строки 180–183

```
182 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setHazardTrackingMode_), hazardTrackingMode)
```

<a id="sym-1842002"></a>

## MTL::HeapDescriptor::resourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 186 · function

```
_MTL_INLINE MTL::ResourceOptions MTL::HeapDescriptor::resourceOptions() const
```

Границы Ctags · строки 186–189

```
188 Возвращает Object::sendMessage<MTL::ResourceOptions>(this, _MTL_PRIVATE_SEL(resourceOptions))
```

<a id="sym-1842003"></a>

## MTL::HeapDescriptor::setResourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 191 · function

```
_MTL_INLINE void MTL::HeapDescriptor::setResourceOptions(MTL::ResourceOptions resourceOptions)
```

Границы Ctags · строки 191–194

```
193 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setResourceOptions_), resourceOptions)
```

<a id="sym-1842004"></a>

## MTL::HeapDescriptor::type

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 197 · function

```
_MTL_INLINE MTL::HeapType MTL::HeapDescriptor::type() const
```

Границы Ctags · строки 197–200

```
199 Возвращает Object::sendMessage<MTL::HeapType>(this, _MTL_PRIVATE_SEL(type))
```

<a id="sym-1842005"></a>

## MTL::HeapDescriptor::setType

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 202 · function

```
_MTL_INLINE void MTL::HeapDescriptor::setType(MTL::HeapType type)
```

Границы Ctags · строки 202–205

```
204 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setType_), type)
```

<a id="sym-1842006"></a>

## MTL::Heap::label

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 208 · function

```
_MTL_INLINE NS::String * MTL::Heap::label() const
```

Границы Ctags · строки 208–211

```
210 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1842007"></a>

## MTL::Heap::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 213 · function

```
_MTL_INLINE void MTL::Heap::setLabel(const NS::String * label)
```

Границы Ctags · строки 213–216

```
215 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1842008"></a>

## MTL::Heap::device

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 219 · function

```
_MTL_INLINE MTL::Device * MTL::Heap::device() const
```

Границы Ctags · строки 219–222

```
221 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1842009"></a>

## MTL::Heap::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 225 · function

```
_MTL_INLINE MTL::StorageMode MTL::Heap::storageMode() const
```

Границы Ctags · строки 225–228

```
227 Возвращает Object::sendMessage<MTL::StorageMode>(this, _MTL_PRIVATE_SEL(storageMode))
```

<a id="sym-1842010"></a>

## MTL::Heap::cpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 231 · function

```
_MTL_INLINE MTL::CPUCacheMode MTL::Heap::cpuCacheMode() const
```

Границы Ctags · строки 231–234

```
233 Возвращает Object::sendMessage<MTL::CPUCacheMode>(this, _MTL_PRIVATE_SEL(cpuCacheMode))
```

<a id="sym-1842011"></a>

## MTL::Heap::hazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 237 · function

```
_MTL_INLINE MTL::HazardTrackingMode MTL::Heap::hazardTrackingMode() const
```

Границы Ctags · строки 237–240

```
239 Возвращает Object::sendMessage<MTL::HazardTrackingMode>(this, _MTL_PRIVATE_SEL(hazardTrackingMode))
```

<a id="sym-1842012"></a>

## MTL::Heap::resourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 243 · function

```
_MTL_INLINE MTL::ResourceOptions MTL::Heap::resourceOptions() const
```

Границы Ctags · строки 243–246

```
245 Возвращает Object::sendMessage<MTL::ResourceOptions>(this, _MTL_PRIVATE_SEL(resourceOptions))
```

<a id="sym-1842013"></a>

## MTL::Heap::size

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 249 · function

```
_MTL_INLINE NS::UInteger MTL::Heap::size() const
```

Границы Ctags · строки 249–252

```
251 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(size))
```

<a id="sym-1842014"></a>

## MTL::Heap::usedSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 255 · function

```
_MTL_INLINE NS::UInteger MTL::Heap::usedSize() const
```

Границы Ctags · строки 255–258

```
257 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(usedSize))
```

<a id="sym-1842015"></a>

## MTL::Heap::currentAllocatedSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 261 · function

```
_MTL_INLINE NS::UInteger MTL::Heap::currentAllocatedSize() const
```

Границы Ctags · строки 261–264

```
263 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(currentAllocatedSize))
```

<a id="sym-1842016"></a>

## MTL::Heap::maxAvailableSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 267 · function

```
_MTL_INLINE NS::UInteger MTL::Heap::maxAvailableSize(NS::UInteger alignment)
```

Границы Ctags · строки 267–270

```
269 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxAvailableSizeWithAlignment_), alignment)
```

<a id="sym-1842017"></a>

## MTL::Heap::newBuffer

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 273 · function

```
_MTL_INLINE MTL::Buffer * MTL::Heap::newBuffer(NS::UInteger length,MTL::ResourceOptions options)
```

Границы Ctags · строки 273–276

```
275 Возвращает Object::sendMessage<MTL::Buffer*>(this, _MTL_PRIVATE_SEL(newBufferWithLength_options_), length, options)
```

<a id="sym-1842018"></a>

## MTL::Heap::newTexture

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 279 · function

```
_MTL_INLINE MTL::Texture * MTL::Heap::newTexture(const MTL::TextureDescriptor * descriptor)
```

Границы Ctags · строки 279–282

```
281 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newTextureWithDescriptor_), descriptor)
```

<a id="sym-1842019"></a>

## MTL::Heap::setPurgeableState

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 285 · function

```
_MTL_INLINE MTL::PurgeableState MTL::Heap::setPurgeableState(MTL::PurgeableState state)
```

Границы Ctags · строки 285–288

```
287 Возвращает Object::sendMessage<MTL::PurgeableState>(this, _MTL_PRIVATE_SEL(setPurgeableState_), state)
```

<a id="sym-1842020"></a>

## MTL::Heap::type

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 291 · function

```
_MTL_INLINE MTL::HeapType MTL::Heap::type() const
```

Границы Ctags · строки 291–294

```
293 Возвращает Object::sendMessage<MTL::HeapType>(this, _MTL_PRIVATE_SEL(type))
```

<a id="sym-1842021"></a>

## MTL::Heap::newBuffer

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 297 · function

```
_MTL_INLINE MTL::Buffer * MTL::Heap::newBuffer(NS::UInteger length,MTL::ResourceOptions options,NS::UInteger offset)
```

Границы Ctags · строки 297–300

```
299 Возвращает Object::sendMessage<MTL::Buffer*>(this, _MTL_PRIVATE_SEL(newBufferWithLength_options_offset_), length, options, offset)
```

<a id="sym-1842022"></a>

## MTL::Heap::newTexture

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 303 · function

```
_MTL_INLINE MTL::Texture * MTL::Heap::newTexture(const MTL::TextureDescriptor * descriptor,NS::UInteger offset)
```

Границы Ctags · строки 303–306

```
305 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newTextureWithDescriptor_offset_), descriptor, offset)
```

<a id="sym-1842023"></a>

## MTL::Heap::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 309 · function

```
_MTL_INLINE MTL::AccelerationStructure * MTL::Heap::newAccelerationStructure(NS::UInteger size)
```

Границы Ctags · строки 309–312

```
311 Возвращает Object::sendMessage<MTL::AccelerationStructure*>(this, _MTL_PRIVATE_SEL(newAccelerationStructureWithSize_), size)
```

<a id="sym-1842024"></a>

## MTL::Heap::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 315 · function

```
_MTL_INLINE MTL::AccelerationStructure * MTL::Heap::newAccelerationStructure(const MTL::AccelerationStructureDescriptor * descriptor)
```

Границы Ctags · строки 315–318

```
317 Возвращает Object::sendMessage<MTL::AccelerationStructure*>(this, _MTL_PRIVATE_SEL(newAccelerationStructureWithDescriptor_), descriptor)
```

<a id="sym-1842025"></a>

## MTL::Heap::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 321 · function

```
_MTL_INLINE MTL::AccelerationStructure * MTL::Heap::newAccelerationStructure(NS::UInteger size,NS::UInteger offset)
```

Границы Ctags · строки 321–324

```
323 Возвращает Object::sendMessage<MTL::AccelerationStructure*>(this, _MTL_PRIVATE_SEL(newAccelerationStructureWithSize_offset_), size, offset)
```

<a id="sym-1842026"></a>

## MTL::Heap::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 327 · function

```
_MTL_INLINE MTL::AccelerationStructure * MTL::Heap::newAccelerationStructure(const MTL::AccelerationStructureDescriptor * descriptor,NS::UInteger offset)
```

Границы Ctags · строки 327–330

```
329 Возвращает Object::sendMessage<MTL::AccelerationStructure*>(this, _MTL_PRIVATE_SEL(newAccelerationStructureWithDescriptor_offset_), descriptor, offset)
```

<a id="sym-1842027"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 34 · function

```
MTL::_MTL_ENUM(NS::Integer,IOStatus)
```

AST с фрагментами · строки 34–39

```
35 Операция — IOStatusPending = 0, IOStatusCancelled = 1, IOStatusError = 2, IOStatusComplete = 3
```

<a id="sym-1842028"></a>

## MTL::IOCommandBuffer::addCompletedHandler

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 48 · prototype

```
void MTL::IOCommandBuffer::addCompletedHandler(const MTL::IOCommandBufferHandlerFunction & function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842029"></a>

## MTL::IOCommandBuffer::addCompletedHandler

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 50 · prototype

```
void MTL::IOCommandBuffer::addCompletedHandler(const MTL::IOCommandBufferHandler block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842030"></a>

## MTL::IOCommandBuffer::loadBytes

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 52 · prototype

```
void MTL::IOCommandBuffer::loadBytes(const void * pointer,NS::UInteger size,const class IOFileHandle * sourceHandle,NS::UInteger sourceHandleOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842031"></a>

## MTL::IOCommandBuffer::loadBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 54 · prototype

```
void MTL::IOCommandBuffer::loadBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger size,const class IOFileHandle * sourceHandle,NS::UInteger sourceHandleOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842032"></a>

## MTL::IOCommandBuffer::loadTexture

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 56 · prototype

```
void MTL::IOCommandBuffer::loadTexture(const class Texture * texture,NS::UInteger slice,NS::UInteger level,MTL::Size size,NS::UInteger sourceBytesPerRow,NS::UInteger sourceBytesPerImage,MTL::Origin destinationOrigin,const class IOFileHandle * sourceHandle,NS::UInteger sourceHandleOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842033"></a>

## MTL::IOCommandBuffer::copyStatusToBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 58 · prototype

```
void MTL::IOCommandBuffer::copyStatusToBuffer(const class Buffer * buffer,NS::UInteger offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842034"></a>

## MTL::IOCommandBuffer::commit

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 60 · prototype

```
void MTL::IOCommandBuffer::commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842035"></a>

## MTL::IOCommandBuffer::waitUntilCompleted

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 62 · prototype

```
void MTL::IOCommandBuffer::waitUntilCompleted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842036"></a>

## MTL::IOCommandBuffer::tryCancel

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 64 · prototype

```
void MTL::IOCommandBuffer::tryCancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842037"></a>

## MTL::IOCommandBuffer::addBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 66 · prototype

```
void MTL::IOCommandBuffer::addBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842038"></a>

## MTL::IOCommandBuffer::pushDebugGroup

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 68 · prototype

```
void MTL::IOCommandBuffer::pushDebugGroup(const NS::String * string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842039"></a>

## MTL::IOCommandBuffer::popDebugGroup

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 70 · prototype

```
void MTL::IOCommandBuffer::popDebugGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842040"></a>

## MTL::IOCommandBuffer::enqueue

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 72 · prototype

```
void MTL::IOCommandBuffer::enqueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842041"></a>

## MTL::IOCommandBuffer::wait

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 74 · prototype

```
void MTL::IOCommandBuffer::wait(const class SharedEvent * event,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842042"></a>

## MTL::IOCommandBuffer::signalEvent

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 76 · prototype

```
void MTL::IOCommandBuffer::signalEvent(const class SharedEvent * event,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842043"></a>

## MTL::IOCommandBuffer::label

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 78 · prototype

```
NS::String * MTL::IOCommandBuffer::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842044"></a>

## MTL::IOCommandBuffer::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 79 · prototype

```
void MTL::IOCommandBuffer::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842045"></a>

## MTL::IOCommandBuffer::status

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 81 · prototype

```
MTL::IOStatus MTL::IOCommandBuffer::status() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842046"></a>

## MTL::IOCommandBuffer::error

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 83 · prototype

```
NS::Error * MTL::IOCommandBuffer::error() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842047"></a>

## MTL::IOCommandBuffer::addCompletedHandler

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 88 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::addCompletedHandler(const MTL::IOCommandBufferHandlerFunction & function)
```

Границы Ctags с фрагментами · строки 88–93

```
90 Объявляет — __block IOCommandBufferHandlerFunction blockFunction = function;
92 Операция — addCompletedHandler(^(IOCommandBuffer* pCommandBuffer)
92 Вызывает blockFunction(pCommandBuffer)
92 Фрагмент с неоднозначным синтаксисом — )
92 Операция — ;
```

<a id="sym-1842048"></a>

## MTL::IOCommandBuffer::addCompletedHandler

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 96 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::addCompletedHandler(const MTL::IOCommandBufferHandler block)
```

Границы Ctags · строки 96–99

```
98 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(addCompletedHandler_), block)
```

<a id="sym-1842049"></a>

## MTL::IOCommandBuffer::loadBytes

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 102 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::loadBytes(const void * pointer,NS::UInteger size,const MTL::IOFileHandle * sourceHandle,NS::UInteger sourceHandleOffset)
```

Границы Ctags · строки 102–105

```
104 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(loadBytes_size_sourceHandle_sourceHandleOffset_), pointer, size, sourceHandle, sourceHandleOffset)
```

<a id="sym-1842050"></a>

## MTL::IOCommandBuffer::loadBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 108 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::loadBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger size,const MTL::IOFileHandle * sourceHandle,NS::UInteger sourceHandleOffset)
```

Границы Ctags · строки 108–111

```
110 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(loadBuffer_offset_size_sourceHandle_sourceHandleOffset_), buffer, offset, size, sourceHandle, sourceHandleOffset)
```

<a id="sym-1842051"></a>

## MTL::IOCommandBuffer::loadTexture

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 114 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::loadTexture(const MTL::Texture * texture,NS::UInteger slice,NS::UInteger level,MTL::Size size,NS::UInteger sourceBytesPerRow,NS::UInteger sourceBytesPerImage,MTL::Origin destinationOrigin,const MTL::IOFileHandle * sourceHandle,NS::UInteger sourceHandleOffset)
```

Границы Ctags · строки 114–117

```
116 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(loadTexture_slice_level_size_sourceBytesPerRow_sourceBytesPerImage_destinationOrigin_sourceHandle_sourceHandleOffset_), texture, slice, level, size, sourceBytesPerRow, sourceBytesPerImage, destinationOrigin, sourceHandle, sourceHandleOffset)
```

<a id="sym-1842052"></a>

## MTL::IOCommandBuffer::copyStatusToBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 120 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::copyStatusToBuffer(const MTL::Buffer * buffer,NS::UInteger offset)
```

Границы Ctags · строки 120–123

```
122 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(copyStatusToBuffer_offset_), buffer, offset)
```

<a id="sym-1842053"></a>

## MTL::IOCommandBuffer::commit

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 126 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::commit()
```

Границы Ctags · строки 126–129

```
128 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(commit))
```

<a id="sym-1842054"></a>

## MTL::IOCommandBuffer::waitUntilCompleted

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 132 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::waitUntilCompleted()
```

Границы Ctags · строки 132–135

```
134 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(waitUntilCompleted))
```

<a id="sym-1842055"></a>

## MTL::IOCommandBuffer::tryCancel

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 138 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::tryCancel()
```

Границы Ctags · строки 138–141

```
140 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(tryCancel))
```

<a id="sym-1842056"></a>

## MTL::IOCommandBuffer::addBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 144 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::addBarrier()
```

Границы Ctags · строки 144–147

```
146 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(addBarrier))
```

<a id="sym-1842057"></a>

## MTL::IOCommandBuffer::pushDebugGroup

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 150 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::pushDebugGroup(const NS::String * string)
```

Границы Ctags · строки 150–153

```
152 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(pushDebugGroup_), string)
```

<a id="sym-1842058"></a>

## MTL::IOCommandBuffer::popDebugGroup

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 156 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::popDebugGroup()
```

Границы Ctags · строки 156–159

```
158 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(popDebugGroup))
```

<a id="sym-1842059"></a>

## MTL::IOCommandBuffer::enqueue

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 162 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::enqueue()
```

Границы Ctags · строки 162–165

```
164 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(enqueue))
```

<a id="sym-1842060"></a>

## MTL::IOCommandBuffer::wait

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 168 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::wait(const MTL::SharedEvent * event,uint64_t value)
```

Границы Ctags · строки 168–171

```
170 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(waitForEvent_value_), event, value)
```

<a id="sym-1842061"></a>

## MTL::IOCommandBuffer::signalEvent

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 174 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::signalEvent(const MTL::SharedEvent * event,uint64_t value)
```

Границы Ctags · строки 174–177

```
176 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(signalEvent_value_), event, value)
```

<a id="sym-1842062"></a>

## MTL::IOCommandBuffer::label

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 180 · function

```
_MTL_INLINE NS::String * MTL::IOCommandBuffer::label() const
```

Границы Ctags · строки 180–183

```
182 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1842063"></a>

## MTL::IOCommandBuffer::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 185 · function

```
_MTL_INLINE void MTL::IOCommandBuffer::setLabel(const NS::String * label)
```

Границы Ctags · строки 185–188

```
187 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1842064"></a>

## MTL::IOCommandBuffer::status

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 191 · function

```
_MTL_INLINE MTL::IOStatus MTL::IOCommandBuffer::status() const
```

Границы Ctags · строки 191–194

```
193 Возвращает Object::sendMessage<MTL::IOStatus>(this, _MTL_PRIVATE_SEL(status))
```

<a id="sym-1842065"></a>

## MTL::IOCommandBuffer::error

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandBuffer.hpp, строка 197 · function

```
_MTL_INLINE NS::Error * MTL::IOCommandBuffer::error() const
```

Границы Ctags · строки 197–200

```
199 Возвращает Object::sendMessage<NS::Error*>(this, _MTL_PRIVATE_SEL(error))
```

<a id="sym-1842066"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 33 · function

```
MTL::_MTL_ENUM(NS::Integer,IOPriority)
```

AST с фрагментами · строки 33–37

```
34 Операция — IOPriorityHigh = 0, IOPriorityNormal = 1, IOPriorityLow = 2
```

<a id="sym-1842067"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 39 · function

```
MTL::_MTL_ENUM(NS::Integer,IOCommandQueueType)
```

AST с фрагментами · строки 39–42

```
40 Фрагмент с неоднозначным синтаксисом — IOCommandQueueTypeConcurrent = 0, IOCommandQueueTypeSerial = 1,
```

<a id="sym-1842068"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 44 · prototype

```
MTL::_MTL_CONST(NS::ErrorDomain,IOErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1842069"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 46 · function

```
MTL::_MTL_ENUM(NS::Integer,IOError)
```

AST с фрагментами · строки 46–49

```
47 Фрагмент с неоднозначным синтаксисом — IOErrorURLInvalid = 1, IOErrorInternal = 2,
```

<a id="sym-1842070"></a>

## MTL::IOCommandQueue::enqueueBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 54 · prototype

```
void MTL::IOCommandQueue::enqueueBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842071"></a>

## MTL::IOCommandQueue::commandBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 56 · prototype

```
class:IOCommandBuffer * MTL::IOCommandQueue::commandBuffer()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842093)

<a id="sym-1842072"></a>

## MTL::IOCommandQueue::commandBufferWithUnretainedReferences

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 58 · prototype

```
class:IOCommandBuffer * MTL::IOCommandQueue::commandBufferWithUnretainedReferences()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842094)

<a id="sym-1842073"></a>

## MTL::IOCommandQueue::label

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 60 · prototype

```
NS::String * MTL::IOCommandQueue::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842074"></a>

## MTL::IOCommandQueue::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 61 · prototype

```
void MTL::IOCommandQueue::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842075"></a>

## MTL::IOScratchBuffer::buffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 67 · prototype

```
class:Buffer * MTL::IOScratchBuffer::buffer() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842097)

<a id="sym-1842076"></a>

## MTL::IOScratchBufferAllocator::newScratchBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 73 · prototype

```
class:IOScratchBuffer * MTL::IOScratchBufferAllocator::newScratchBuffer(NS::UInteger minimumSize)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842098)

<a id="sym-1842077"></a>

## MTL::IOCommandQueueDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 79 · prototype

```
class:IOCommandQueueDescriptor * MTL::IOCommandQueueDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842099)

<a id="sym-1842078"></a>

## MTL::IOCommandQueueDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 81 · prototype

```
class:IOCommandQueueDescriptor * MTL::IOCommandQueueDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842100)

<a id="sym-1842079"></a>

## MTL::IOCommandQueueDescriptor::maxCommandBufferCount

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 83 · prototype

```
NS::UInteger MTL::IOCommandQueueDescriptor::maxCommandBufferCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842080"></a>

## MTL::IOCommandQueueDescriptor::setMaxCommandBufferCount

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 84 · prototype

```
void MTL::IOCommandQueueDescriptor::setMaxCommandBufferCount(NS::UInteger maxCommandBufferCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842081"></a>

## MTL::IOCommandQueueDescriptor::priority

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 86 · prototype

```
MTL::IOPriority MTL::IOCommandQueueDescriptor::priority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842082"></a>

## MTL::IOCommandQueueDescriptor::setPriority

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 87 · prototype

```
void MTL::IOCommandQueueDescriptor::setPriority(MTL::IOPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842083"></a>

## MTL::IOCommandQueueDescriptor::type

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 89 · prototype

```
MTL::IOCommandQueueType MTL::IOCommandQueueDescriptor::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842084"></a>

## MTL::IOCommandQueueDescriptor::setType

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 90 · prototype

```
void MTL::IOCommandQueueDescriptor::setType(MTL::IOCommandQueueType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842085"></a>

## MTL::IOCommandQueueDescriptor::maxCommandsInFlight

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 92 · prototype

```
NS::UInteger MTL::IOCommandQueueDescriptor::maxCommandsInFlight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842086"></a>

## MTL::IOCommandQueueDescriptor::setMaxCommandsInFlight

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 93 · prototype

```
void MTL::IOCommandQueueDescriptor::setMaxCommandsInFlight(NS::UInteger maxCommandsInFlight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842087"></a>

## MTL::IOCommandQueueDescriptor::scratchBufferAllocator

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 95 · prototype

```
class:IOScratchBufferAllocator * MTL::IOCommandQueueDescriptor::scratchBufferAllocator() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842109)

<a id="sym-1842088"></a>

## MTL::IOCommandQueueDescriptor::setScratchBufferAllocator

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 96 · prototype

```
void MTL::IOCommandQueueDescriptor::setScratchBufferAllocator(const class IOScratchBufferAllocator * scratchBufferAllocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842089"></a>

## MTL::IOFileHandle::label

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 102 · prototype

```
NS::String * MTL::IOFileHandle::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842090"></a>

## MTL::IOFileHandle::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 103 · prototype

```
void MTL::IOFileHandle::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842091"></a>

## _MTL_PRIVATE_DEF_WEAK_CONST

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 108 · prototype

```
_MTL_PRIVATE_DEF_WEAK_CONST(NS::ErrorDomain,IOErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2075)

<a id="sym-1842092"></a>

## MTL::IOCommandQueue::enqueueBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 111 · function

```
_MTL_INLINE void MTL::IOCommandQueue::enqueueBarrier()
```

Границы Ctags · строки 111–114

```
113 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(enqueueBarrier))
```

<a id="sym-1842093"></a>

## MTL::IOCommandQueue::commandBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 117 · function

```
_MTL_INLINE MTL::IOCommandBuffer * MTL::IOCommandQueue::commandBuffer()
```

Границы Ctags · строки 117–120

```
119 Возвращает Object::sendMessage<MTL::IOCommandBuffer*>(this, _MTL_PRIVATE_SEL(commandBuffer))
```

<a id="sym-1842094"></a>

## MTL::IOCommandQueue::commandBufferWithUnretainedReferences

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 123 · function

```
_MTL_INLINE MTL::IOCommandBuffer * MTL::IOCommandQueue::commandBufferWithUnretainedReferences()
```

Границы Ctags · строки 123–126

```
125 Возвращает Object::sendMessage<MTL::IOCommandBuffer*>(this, _MTL_PRIVATE_SEL(commandBufferWithUnretainedReferences))
```

<a id="sym-1842095"></a>

## MTL::IOCommandQueue::label

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 129 · function

```
_MTL_INLINE NS::String * MTL::IOCommandQueue::label() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1842096"></a>

## MTL::IOCommandQueue::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 134 · function

```
_MTL_INLINE void MTL::IOCommandQueue::setLabel(const NS::String * label)
```

Границы Ctags · строки 134–137

```
136 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1842097"></a>

## MTL::IOScratchBuffer::buffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 140 · function

```
_MTL_INLINE MTL::Buffer * MTL::IOScratchBuffer::buffer() const
```

Границы Ctags · строки 140–143

```
142 Возвращает Object::sendMessage<MTL::Buffer*>(this, _MTL_PRIVATE_SEL(buffer))
```

<a id="sym-1842098"></a>

## MTL::IOScratchBufferAllocator::newScratchBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 146 · function

```
_MTL_INLINE MTL::IOScratchBuffer * MTL::IOScratchBufferAllocator::newScratchBuffer(NS::UInteger minimumSize)
```

Границы Ctags · строки 146–149

```
148 Возвращает Object::sendMessage<MTL::IOScratchBuffer*>(this, _MTL_PRIVATE_SEL(newScratchBufferWithMinimumSize_), minimumSize)
```

<a id="sym-1842099"></a>

## MTL::IOCommandQueueDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 152 · function

```
_MTL_INLINE MTL::IOCommandQueueDescriptor * MTL::IOCommandQueueDescriptor::alloc()
```

Границы Ctags · строки 152–155

```
154 Возвращает NS::Object::alloc<MTL::IOCommandQueueDescriptor>(_MTL_PRIVATE_CLS(MTLIOCommandQueueDescriptor))
```

<a id="sym-1842100"></a>

## MTL::IOCommandQueueDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 158 · function

```
_MTL_INLINE MTL::IOCommandQueueDescriptor * MTL::IOCommandQueueDescriptor::init()
```

Границы Ctags · строки 158–161

```
160 Возвращает NS::Object::init<MTL::IOCommandQueueDescriptor>()
```

<a id="sym-1842101"></a>

## MTL::IOCommandQueueDescriptor::maxCommandBufferCount

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 164 · function

```
_MTL_INLINE NS::UInteger MTL::IOCommandQueueDescriptor::maxCommandBufferCount() const
```

Границы Ctags · строки 164–167

```
166 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxCommandBufferCount))
```

<a id="sym-1842102"></a>

## MTL::IOCommandQueueDescriptor::setMaxCommandBufferCount

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 169 · function

```
_MTL_INLINE void MTL::IOCommandQueueDescriptor::setMaxCommandBufferCount(NS::UInteger maxCommandBufferCount)
```

Границы Ctags · строки 169–172

```
171 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxCommandBufferCount_), maxCommandBufferCount)
```

<a id="sym-1842103"></a>

## MTL::IOCommandQueueDescriptor::priority

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 175 · function

```
_MTL_INLINE MTL::IOPriority MTL::IOCommandQueueDescriptor::priority() const
```

Границы Ctags · строки 175–178

```
177 Возвращает Object::sendMessage<MTL::IOPriority>(this, _MTL_PRIVATE_SEL(priority))
```

<a id="sym-1842104"></a>

## MTL::IOCommandQueueDescriptor::setPriority

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 180 · function

```
_MTL_INLINE void MTL::IOCommandQueueDescriptor::setPriority(MTL::IOPriority priority)
```

Границы Ctags · строки 180–183

```
182 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPriority_), priority)
```

<a id="sym-1842105"></a>

## MTL::IOCommandQueueDescriptor::type

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 186 · function

```
_MTL_INLINE MTL::IOCommandQueueType MTL::IOCommandQueueDescriptor::type() const
```

Границы Ctags · строки 186–189

```
188 Возвращает Object::sendMessage<MTL::IOCommandQueueType>(this, _MTL_PRIVATE_SEL(type))
```

<a id="sym-1842106"></a>

## MTL::IOCommandQueueDescriptor::setType

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 191 · function

```
_MTL_INLINE void MTL::IOCommandQueueDescriptor::setType(MTL::IOCommandQueueType type)
```

Границы Ctags · строки 191–194

```
193 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setType_), type)
```

<a id="sym-1842107"></a>

## MTL::IOCommandQueueDescriptor::maxCommandsInFlight

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 197 · function

```
_MTL_INLINE NS::UInteger MTL::IOCommandQueueDescriptor::maxCommandsInFlight() const
```

Границы Ctags · строки 197–200

```
199 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxCommandsInFlight))
```

<a id="sym-1842108"></a>

## MTL::IOCommandQueueDescriptor::setMaxCommandsInFlight

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 202 · function

```
_MTL_INLINE void MTL::IOCommandQueueDescriptor::setMaxCommandsInFlight(NS::UInteger maxCommandsInFlight)
```

Границы Ctags · строки 202–205

```
204 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxCommandsInFlight_), maxCommandsInFlight)
```

<a id="sym-1842109"></a>

## MTL::IOCommandQueueDescriptor::scratchBufferAllocator

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 208 · function

```
_MTL_INLINE MTL::IOScratchBufferAllocator * MTL::IOCommandQueueDescriptor::scratchBufferAllocator() const
```

Границы Ctags · строки 208–211

```
210 Возвращает Object::sendMessage<MTL::IOScratchBufferAllocator*>(this, _MTL_PRIVATE_SEL(scratchBufferAllocator))
```

<a id="sym-1842110"></a>

## MTL::IOCommandQueueDescriptor::setScratchBufferAllocator

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 213 · function

```
_MTL_INLINE void MTL::IOCommandQueueDescriptor::setScratchBufferAllocator(const MTL::IOScratchBufferAllocator * scratchBufferAllocator)
```

Границы Ctags · строки 213–216

```
215 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setScratchBufferAllocator_), scratchBufferAllocator)
```

<a id="sym-1842111"></a>

## MTL::IOFileHandle::label

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 219 · function

```
_MTL_INLINE NS::String * MTL::IOFileHandle::label() const
```

Границы Ctags · строки 219–222

```
221 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1842112"></a>

## MTL::IOFileHandle::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLIOCommandQueue.hpp, строка 224 · function

```
_MTL_INLINE void MTL::IOFileHandle::setLabel(const NS::String * label)
```

Границы Ctags · строки 224–227

```
226 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1842113"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 34 · function

```
MTL::_MTL_ENUM(NS::Integer,IOCompressionStatus)
```

AST с фрагментами · строки 34–37

```
35 Фрагмент с неоднозначным синтаксисом — IOCompressionStatusComplete = 0, IOCompressionStatusError = 1,
```

<a id="sym-1842114"></a>

## MTL::IOCompressionContextDefaultChunkSize

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 39 · prototype

```
size_t MTL::IOCompressionContextDefaultChunkSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842115"></a>

## MTL::IOCreateCompressionContext

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 41 · prototype

```
IOCompresionContext MTL::IOCreateCompressionContext(const char * path,IOCompressionMethod type,size_t chunkSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842116"></a>

## MTL::IOCompressionContextAppendData

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 43 · prototype

```
void MTL::IOCompressionContextAppendData(IOCompresionContext context,const void * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842117"></a>

## MTL::IOFlushAndDestroyCompressionContext

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 45 · prototype

```
IOCompressionStatus MTL::IOFlushAndDestroyCompressionContext(IOCompresionContext context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842118"></a>

## MTL::Private::MTL_DEF_FUNC

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 53 · prototype

```
MTL::Private::MTL_DEF_FUNC(MTLIOCompressionContextDefaultChunkSize,size_t (*)(void))
```

[Одноимённые определения макроса](macros.md#macro-1569)

<a id="sym-1842119"></a>

## MTL::Private::MTL_DEF_FUNC

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 55 · prototype

```
MTL::Private::MTL_DEF_FUNC(MTLIOCreateCompressionContext,void * (*)(const char *,MTL::IOCompressionMethod,size_t))
```

[Одноимённые определения макроса](macros.md#macro-1569)

<a id="sym-1842120"></a>

## MTL::Private::MTL_DEF_FUNC

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 57 · prototype

```
MTL::Private::MTL_DEF_FUNC(MTLIOCompressionContextAppendData,void (*)(void *,const void *,size_t))
```

[Одноимённые определения макроса](macros.md#macro-1569)

<a id="sym-1842121"></a>

## MTL::Private::MTL_DEF_FUNC

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 59 · prototype

```
MTL::Private::MTL_DEF_FUNC(MTLIOFlushAndDestroyCompressionContext,MTL::IOCompressionStatus (*)(void *))
```

[Одноимённые определения макроса](macros.md#macro-1569)

<a id="sym-1842122"></a>

## MTL::IOCompressionContextDefaultChunkSize

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 63 · function

```
_NS_EXPORT size_t MTL::IOCompressionContextDefaultChunkSize()
```

Возвращает результат MTL::Private::MTLIOCompressionContextDefaultChunkSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MTL::Private::MTLIOCompressionContextDefaultChunkSize()
```

<a id="sym-1842123"></a>

## MTL::IOCreateCompressionContext

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 68 · function

```
_NS_EXPORT void * MTL::IOCreateCompressionContext(const char * path,IOCompressionMethod type,size_t chunkSize)
```

AST · строки 68–75

```
70 Если ( MTL::Private::MTLIOCreateCompressionContext )
72   Возвращает MTL::Private::MTLIOCreateCompressionContext( path, type, chunkSize )
74 Возвращает nullptr
```

<a id="sym-1842124"></a>

## MTL::IOCompressionContextAppendData

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 77 · function

```
_NS_EXPORT void MTL::IOCompressionContextAppendData(void * context,const void * data,size_t size)
```

AST · строки 77–83

```
79 Если ( MTL::Private::MTLIOCompressionContextAppendData )
81   Вызывает MTL::Private::MTLIOCompressionContextAppendData( context, data, size )
```

<a id="sym-1842125"></a>

## MTL::IOFlushAndDestroyCompressionContext

Source/ThirdParty/MetalCPP/Metal/MTLIOCompressor.hpp, строка 85 · function

```
_NS_EXPORT MTL::IOCompressionStatus MTL::IOFlushAndDestroyCompressionContext(void * context)
```

Границы Ctags · строки 85–92

```
87 Если ( MTL::Private::MTLIOFlushAndDestroyCompressionContext )
89   Возвращает MTL::Private::MTLIOFlushAndDestroyCompressionContext( context )
91 Возвращает MTL::IOCompressionStatusError
```

<a id="sym-1842126"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 35 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,IndirectCommandType)
```

AST с фрагментами · строки 35–44

```
36 Операция — IndirectCommandTypeDraw = 1, IndirectCommandTypeDrawIndexed = 2, IndirectCommandTypeDrawPatches = 4, IndirectCommandTypeDrawIndexedPatches = 8, IndirectCommandTypeConcurrentDispatch = 32, IndirectCommandTypeConcurrentDispatchThreads = 64, IndirectCommandTypeDrawMeshThreadgroups = 128, IndirectCommandTypeDrawMeshThreads = 256
```

<a id="sym-1842127"></a>

## MTL::IndirectCommandBufferDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 55 · prototype

```
class:IndirectCommandBufferDescriptor * MTL::IndirectCommandBufferDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842158)

<a id="sym-1842128"></a>

## MTL::IndirectCommandBufferDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 57 · prototype

```
class:IndirectCommandBufferDescriptor * MTL::IndirectCommandBufferDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842159)

<a id="sym-1842129"></a>

## MTL::IndirectCommandBufferDescriptor::commandTypes

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 59 · prototype

```
MTL::IndirectCommandType MTL::IndirectCommandBufferDescriptor::commandTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842130"></a>

## MTL::IndirectCommandBufferDescriptor::setCommandTypes

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 60 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setCommandTypes(MTL::IndirectCommandType commandTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842131"></a>

## MTL::IndirectCommandBufferDescriptor::inheritPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 62 · prototype

```
bool MTL::IndirectCommandBufferDescriptor::inheritPipelineState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842132"></a>

## MTL::IndirectCommandBufferDescriptor::setInheritPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 63 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setInheritPipelineState(bool inheritPipelineState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842133"></a>

## MTL::IndirectCommandBufferDescriptor::inheritBuffers

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 65 · prototype

```
bool MTL::IndirectCommandBufferDescriptor::inheritBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842134"></a>

## MTL::IndirectCommandBufferDescriptor::setInheritBuffers

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 66 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setInheritBuffers(bool inheritBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842135"></a>

## MTL::IndirectCommandBufferDescriptor::maxVertexBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 68 · prototype

```
NS::UInteger MTL::IndirectCommandBufferDescriptor::maxVertexBufferBindCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842136"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxVertexBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 69 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setMaxVertexBufferBindCount(NS::UInteger maxVertexBufferBindCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842137"></a>

## MTL::IndirectCommandBufferDescriptor::maxFragmentBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 71 · prototype

```
NS::UInteger MTL::IndirectCommandBufferDescriptor::maxFragmentBufferBindCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842138"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxFragmentBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 72 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setMaxFragmentBufferBindCount(NS::UInteger maxFragmentBufferBindCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842139"></a>

## MTL::IndirectCommandBufferDescriptor::maxKernelBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 74 · prototype

```
NS::UInteger MTL::IndirectCommandBufferDescriptor::maxKernelBufferBindCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842140"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxKernelBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 75 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setMaxKernelBufferBindCount(NS::UInteger maxKernelBufferBindCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842141"></a>

## MTL::IndirectCommandBufferDescriptor::maxKernelThreadgroupMemoryBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 77 · prototype

```
NS::UInteger MTL::IndirectCommandBufferDescriptor::maxKernelThreadgroupMemoryBindCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842142"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxKernelThreadgroupMemoryBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 78 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setMaxKernelThreadgroupMemoryBindCount(NS::UInteger maxKernelThreadgroupMemoryBindCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842143"></a>

## MTL::IndirectCommandBufferDescriptor::maxObjectBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 80 · prototype

```
NS::UInteger MTL::IndirectCommandBufferDescriptor::maxObjectBufferBindCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842144"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxObjectBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 81 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setMaxObjectBufferBindCount(NS::UInteger maxObjectBufferBindCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842145"></a>

## MTL::IndirectCommandBufferDescriptor::maxMeshBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 83 · prototype

```
NS::UInteger MTL::IndirectCommandBufferDescriptor::maxMeshBufferBindCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842146"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxMeshBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 84 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setMaxMeshBufferBindCount(NS::UInteger maxMeshBufferBindCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842147"></a>

## MTL::IndirectCommandBufferDescriptor::maxObjectThreadgroupMemoryBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 86 · prototype

```
NS::UInteger MTL::IndirectCommandBufferDescriptor::maxObjectThreadgroupMemoryBindCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842148"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxObjectThreadgroupMemoryBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 87 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setMaxObjectThreadgroupMemoryBindCount(NS::UInteger maxObjectThreadgroupMemoryBindCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842149"></a>

## MTL::IndirectCommandBufferDescriptor::supportRayTracing

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 89 · prototype

```
bool MTL::IndirectCommandBufferDescriptor::supportRayTracing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842150"></a>

## MTL::IndirectCommandBufferDescriptor::setSupportRayTracing

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 90 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setSupportRayTracing(bool supportRayTracing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842151"></a>

## MTL::IndirectCommandBufferDescriptor::supportDynamicAttributeStride

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 92 · prototype

```
bool MTL::IndirectCommandBufferDescriptor::supportDynamicAttributeStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842152"></a>

## MTL::IndirectCommandBufferDescriptor::setSupportDynamicAttributeStride

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 93 · prototype

```
void MTL::IndirectCommandBufferDescriptor::setSupportDynamicAttributeStride(bool supportDynamicAttributeStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842153"></a>

## MTL::IndirectCommandBuffer::size

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 99 · prototype

```
NS::UInteger MTL::IndirectCommandBuffer::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842154"></a>

## MTL::IndirectCommandBuffer::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 101 · prototype

```
MTL::ResourceID MTL::IndirectCommandBuffer::gpuResourceID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842155"></a>

## MTL::IndirectCommandBuffer::reset

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 103 · prototype

```
void MTL::IndirectCommandBuffer::reset(NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842156"></a>

## MTL::IndirectCommandBuffer::indirectRenderCommand

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 105 · prototype

```
class:IndirectRenderCommand * MTL::IndirectCommandBuffer::indirectRenderCommand(NS::UInteger commandIndex)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842187)

<a id="sym-1842157"></a>

## MTL::IndirectCommandBuffer::indirectComputeCommand

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 107 · prototype

```
class:IndirectComputeCommand * MTL::IndirectCommandBuffer::indirectComputeCommand(NS::UInteger commandIndex)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842188)

<a id="sym-1842158"></a>

## MTL::IndirectCommandBufferDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 113 · function

```
_MTL_INLINE MTL::IndirectCommandBufferDescriptor * MTL::IndirectCommandBufferDescriptor::alloc()
```

Границы Ctags · строки 113–116

```
115 Возвращает NS::Object::alloc<MTL::IndirectCommandBufferDescriptor>(_MTL_PRIVATE_CLS(MTLIndirectCommandBufferDescriptor))
```

<a id="sym-1842159"></a>

## MTL::IndirectCommandBufferDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 119 · function

```
_MTL_INLINE MTL::IndirectCommandBufferDescriptor * MTL::IndirectCommandBufferDescriptor::init()
```

Границы Ctags · строки 119–122

```
121 Возвращает NS::Object::init<MTL::IndirectCommandBufferDescriptor>()
```

<a id="sym-1842160"></a>

## MTL::IndirectCommandBufferDescriptor::commandTypes

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 125 · function

```
_MTL_INLINE MTL::IndirectCommandType MTL::IndirectCommandBufferDescriptor::commandTypes() const
```

Границы Ctags · строки 125–128

```
127 Возвращает Object::sendMessage<MTL::IndirectCommandType>(this, _MTL_PRIVATE_SEL(commandTypes))
```

<a id="sym-1842161"></a>

## MTL::IndirectCommandBufferDescriptor::setCommandTypes

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 130 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setCommandTypes(MTL::IndirectCommandType commandTypes)
```

Границы Ctags · строки 130–133

```
132 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setCommandTypes_), commandTypes)
```

<a id="sym-1842162"></a>

## MTL::IndirectCommandBufferDescriptor::inheritPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 136 · function

```
_MTL_INLINE bool MTL::IndirectCommandBufferDescriptor::inheritPipelineState() const
```

Границы Ctags · строки 136–139

```
138 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(inheritPipelineState))
```

<a id="sym-1842163"></a>

## MTL::IndirectCommandBufferDescriptor::setInheritPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 141 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setInheritPipelineState(bool inheritPipelineState)
```

Границы Ctags · строки 141–144

```
143 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setInheritPipelineState_), inheritPipelineState)
```

<a id="sym-1842164"></a>

## MTL::IndirectCommandBufferDescriptor::inheritBuffers

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 147 · function

```
_MTL_INLINE bool MTL::IndirectCommandBufferDescriptor::inheritBuffers() const
```

Границы Ctags · строки 147–150

```
149 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(inheritBuffers))
```

<a id="sym-1842165"></a>

## MTL::IndirectCommandBufferDescriptor::setInheritBuffers

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 152 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setInheritBuffers(bool inheritBuffers)
```

Границы Ctags · строки 152–155

```
154 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setInheritBuffers_), inheritBuffers)
```

<a id="sym-1842166"></a>

## MTL::IndirectCommandBufferDescriptor::maxVertexBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 158 · function

```
_MTL_INLINE NS::UInteger MTL::IndirectCommandBufferDescriptor::maxVertexBufferBindCount() const
```

Границы Ctags · строки 158–161

```
160 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxVertexBufferBindCount))
```

<a id="sym-1842167"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxVertexBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 163 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setMaxVertexBufferBindCount(NS::UInteger maxVertexBufferBindCount)
```

Границы Ctags · строки 163–166

```
165 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxVertexBufferBindCount_), maxVertexBufferBindCount)
```

<a id="sym-1842168"></a>

## MTL::IndirectCommandBufferDescriptor::maxFragmentBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 169 · function

```
_MTL_INLINE NS::UInteger MTL::IndirectCommandBufferDescriptor::maxFragmentBufferBindCount() const
```

Границы Ctags · строки 169–172

```
171 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxFragmentBufferBindCount))
```

<a id="sym-1842169"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxFragmentBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 174 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setMaxFragmentBufferBindCount(NS::UInteger maxFragmentBufferBindCount)
```

Границы Ctags · строки 174–177

```
176 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxFragmentBufferBindCount_), maxFragmentBufferBindCount)
```

<a id="sym-1842170"></a>

## MTL::IndirectCommandBufferDescriptor::maxKernelBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 180 · function

```
_MTL_INLINE NS::UInteger MTL::IndirectCommandBufferDescriptor::maxKernelBufferBindCount() const
```

Границы Ctags · строки 180–183

```
182 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxKernelBufferBindCount))
```

<a id="sym-1842171"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxKernelBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 185 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setMaxKernelBufferBindCount(NS::UInteger maxKernelBufferBindCount)
```

Границы Ctags · строки 185–188

```
187 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxKernelBufferBindCount_), maxKernelBufferBindCount)
```

<a id="sym-1842172"></a>

## MTL::IndirectCommandBufferDescriptor::maxKernelThreadgroupMemoryBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 191 · function

```
_MTL_INLINE NS::UInteger MTL::IndirectCommandBufferDescriptor::maxKernelThreadgroupMemoryBindCount() const
```

Границы Ctags · строки 191–194

```
193 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxKernelThreadgroupMemoryBindCount))
```

<a id="sym-1842173"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxKernelThreadgroupMemoryBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 196 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setMaxKernelThreadgroupMemoryBindCount(NS::UInteger maxKernelThreadgroupMemoryBindCount)
```

Границы Ctags · строки 196–199

```
198 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxKernelThreadgroupMemoryBindCount_), maxKernelThreadgroupMemoryBindCount)
```

<a id="sym-1842174"></a>

## MTL::IndirectCommandBufferDescriptor::maxObjectBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 202 · function

```
_MTL_INLINE NS::UInteger MTL::IndirectCommandBufferDescriptor::maxObjectBufferBindCount() const
```

Границы Ctags · строки 202–205

```
204 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxObjectBufferBindCount))
```

<a id="sym-1842175"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxObjectBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 207 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setMaxObjectBufferBindCount(NS::UInteger maxObjectBufferBindCount)
```

Границы Ctags · строки 207–210

```
209 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxObjectBufferBindCount_), maxObjectBufferBindCount)
```

<a id="sym-1842176"></a>

## MTL::IndirectCommandBufferDescriptor::maxMeshBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 213 · function

```
_MTL_INLINE NS::UInteger MTL::IndirectCommandBufferDescriptor::maxMeshBufferBindCount() const
```

Границы Ctags · строки 213–216

```
215 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxMeshBufferBindCount))
```

<a id="sym-1842177"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxMeshBufferBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 218 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setMaxMeshBufferBindCount(NS::UInteger maxMeshBufferBindCount)
```

Границы Ctags · строки 218–221

```
220 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxMeshBufferBindCount_), maxMeshBufferBindCount)
```

<a id="sym-1842178"></a>

## MTL::IndirectCommandBufferDescriptor::maxObjectThreadgroupMemoryBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 224 · function

```
_MTL_INLINE NS::UInteger MTL::IndirectCommandBufferDescriptor::maxObjectThreadgroupMemoryBindCount() const
```

Границы Ctags · строки 224–227

```
226 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxObjectThreadgroupMemoryBindCount))
```

<a id="sym-1842179"></a>

## MTL::IndirectCommandBufferDescriptor::setMaxObjectThreadgroupMemoryBindCount

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 229 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setMaxObjectThreadgroupMemoryBindCount(NS::UInteger maxObjectThreadgroupMemoryBindCount)
```

Границы Ctags · строки 229–232

```
231 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxObjectThreadgroupMemoryBindCount_), maxObjectThreadgroupMemoryBindCount)
```

<a id="sym-1842180"></a>

## MTL::IndirectCommandBufferDescriptor::supportRayTracing

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 235 · function

```
_MTL_INLINE bool MTL::IndirectCommandBufferDescriptor::supportRayTracing() const
```

Границы Ctags · строки 235–238

```
237 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportRayTracing))
```

<a id="sym-1842181"></a>

## MTL::IndirectCommandBufferDescriptor::setSupportRayTracing

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 240 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setSupportRayTracing(bool supportRayTracing)
```

Границы Ctags · строки 240–243

```
242 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportRayTracing_), supportRayTracing)
```

<a id="sym-1842182"></a>

## MTL::IndirectCommandBufferDescriptor::supportDynamicAttributeStride

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 246 · function

```
_MTL_INLINE bool MTL::IndirectCommandBufferDescriptor::supportDynamicAttributeStride() const
```

Границы Ctags · строки 246–249

```
248 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportDynamicAttributeStride))
```

<a id="sym-1842183"></a>

## MTL::IndirectCommandBufferDescriptor::setSupportDynamicAttributeStride

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 251 · function

```
_MTL_INLINE void MTL::IndirectCommandBufferDescriptor::setSupportDynamicAttributeStride(bool supportDynamicAttributeStride)
```

Границы Ctags · строки 251–254

```
253 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportDynamicAttributeStride_), supportDynamicAttributeStride)
```

<a id="sym-1842184"></a>

## MTL::IndirectCommandBuffer::size

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 257 · function

```
_MTL_INLINE NS::UInteger MTL::IndirectCommandBuffer::size() const
```

Границы Ctags · строки 257–260

```
259 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(size))
```

<a id="sym-1842185"></a>

## MTL::IndirectCommandBuffer::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 263 · function

```
_MTL_INLINE MTL::ResourceID MTL::IndirectCommandBuffer::gpuResourceID() const
```

Границы Ctags · строки 263–266

```
265 Возвращает Object::sendMessage<MTL::ResourceID>(this, _MTL_PRIVATE_SEL(gpuResourceID))
```

<a id="sym-1842186"></a>

## MTL::IndirectCommandBuffer::reset

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 269 · function

```
_MTL_INLINE void MTL::IndirectCommandBuffer::reset(NS::Range range)
```

Границы Ctags · строки 269–272

```
271 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(resetWithRange_), range)
```

<a id="sym-1842187"></a>

## MTL::IndirectCommandBuffer::indirectRenderCommand

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 275 · function

```
_MTL_INLINE MTL::IndirectRenderCommand * MTL::IndirectCommandBuffer::indirectRenderCommand(NS::UInteger commandIndex)
```

Границы Ctags · строки 275–278

```
277 Возвращает Object::sendMessage<MTL::IndirectRenderCommand*>(this, _MTL_PRIVATE_SEL(indirectRenderCommandAtIndex_), commandIndex)
```

<a id="sym-1842188"></a>

## MTL::IndirectCommandBuffer::indirectComputeCommand

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandBuffer.hpp, строка 281 · function

```
_MTL_INLINE MTL::IndirectComputeCommand * MTL::IndirectCommandBuffer::indirectComputeCommand(NS::UInteger commandIndex)
```

Границы Ctags · строки 281–284

```
283 Возвращает Object::sendMessage<MTL::IndirectComputeCommand*>(this, _MTL_PRIVATE_SEL(indirectComputeCommandAtIndex_), commandIndex)
```

<a id="sym-1842189"></a>

## MTL::IndirectRenderCommand::setRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 38 · prototype

```
void MTL::IndirectRenderCommand::setRenderPipelineState(const class RenderPipelineState * pipelineState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842190"></a>

## MTL::IndirectRenderCommand::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 40 · prototype

```
void MTL::IndirectRenderCommand::setVertexBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842191"></a>

## MTL::IndirectRenderCommand::setFragmentBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 42 · prototype

```
void MTL::IndirectRenderCommand::setFragmentBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842192"></a>

## MTL::IndirectRenderCommand::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 44 · prototype

```
void MTL::IndirectRenderCommand::setVertexBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger stride,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842193"></a>

## MTL::IndirectRenderCommand::drawPatches

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 46 · prototype

```
void MTL::IndirectRenderCommand::drawPatches(NS::UInteger numberOfPatchControlPoints,NS::UInteger patchStart,NS::UInteger patchCount,const class Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,NS::UInteger instanceCount,NS::UInteger baseInstance,const class Buffer * buffer,NS::UInteger offset,NS::UInteger instanceStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842194"></a>

## MTL::IndirectRenderCommand::drawIndexedPatches

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 48 · prototype

```
void MTL::IndirectRenderCommand::drawIndexedPatches(NS::UInteger numberOfPatchControlPoints,NS::UInteger patchStart,NS::UInteger patchCount,const class Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,const class Buffer * controlPointIndexBuffer,NS::UInteger controlPointIndexBufferOffset,NS::UInteger instanceCount,NS::UInteger baseInstance,const class Buffer * buffer,NS::UInteger offset,NS::UInteger instanceStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842195"></a>

## MTL::IndirectRenderCommand::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 50 · prototype

```
void MTL::IndirectRenderCommand::drawPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger vertexStart,NS::UInteger vertexCount,NS::UInteger instanceCount,NS::UInteger baseInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842196"></a>

## MTL::IndirectRenderCommand::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 52 · prototype

```
void MTL::IndirectRenderCommand::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger indexCount,MTL::IndexType indexType,const class Buffer * indexBuffer,NS::UInteger indexBufferOffset,NS::UInteger instanceCount,NS::Integer baseVertex,NS::UInteger baseInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842197"></a>

## MTL::IndirectRenderCommand::setObjectThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 54 · prototype

```
void MTL::IndirectRenderCommand::setObjectThreadgroupMemoryLength(NS::UInteger length,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842198"></a>

## MTL::IndirectRenderCommand::setObjectBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 56 · prototype

```
void MTL::IndirectRenderCommand::setObjectBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842199"></a>

## MTL::IndirectRenderCommand::setMeshBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 58 · prototype

```
void MTL::IndirectRenderCommand::setMeshBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842200"></a>

## MTL::IndirectRenderCommand::drawMeshThreadgroups

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 60 · prototype

```
void MTL::IndirectRenderCommand::drawMeshThreadgroups(MTL::Size threadgroupsPerGrid,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842201"></a>

## MTL::IndirectRenderCommand::drawMeshThreads

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 62 · prototype

```
void MTL::IndirectRenderCommand::drawMeshThreads(MTL::Size threadsPerGrid,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842202"></a>

## MTL::IndirectRenderCommand::setBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 64 · prototype

```
void MTL::IndirectRenderCommand::setBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842203"></a>

## MTL::IndirectRenderCommand::clearBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 66 · prototype

```
void MTL::IndirectRenderCommand::clearBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842204"></a>

## MTL::IndirectRenderCommand::reset

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 68 · prototype

```
void MTL::IndirectRenderCommand::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842205"></a>

## MTL::IndirectComputeCommand::setComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 74 · prototype

```
void MTL::IndirectComputeCommand::setComputePipelineState(const class ComputePipelineState * pipelineState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842206"></a>

## MTL::IndirectComputeCommand::setKernelBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 76 · prototype

```
void MTL::IndirectComputeCommand::setKernelBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842207"></a>

## MTL::IndirectComputeCommand::setKernelBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 78 · prototype

```
void MTL::IndirectComputeCommand::setKernelBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger stride,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842208"></a>

## MTL::IndirectComputeCommand::concurrentDispatchThreadgroups

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 80 · prototype

```
void MTL::IndirectComputeCommand::concurrentDispatchThreadgroups(MTL::Size threadgroupsPerGrid,MTL::Size threadsPerThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842209"></a>

## MTL::IndirectComputeCommand::concurrentDispatchThreads

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 82 · prototype

```
void MTL::IndirectComputeCommand::concurrentDispatchThreads(MTL::Size threadsPerGrid,MTL::Size threadsPerThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842210"></a>

## MTL::IndirectComputeCommand::setBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 84 · prototype

```
void MTL::IndirectComputeCommand::setBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842211"></a>

## MTL::IndirectComputeCommand::clearBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 86 · prototype

```
void MTL::IndirectComputeCommand::clearBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842212"></a>

## MTL::IndirectComputeCommand::setImageblockWidth

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 88 · prototype

```
void MTL::IndirectComputeCommand::setImageblockWidth(NS::UInteger width,NS::UInteger height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842213"></a>

## MTL::IndirectComputeCommand::reset

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 90 · prototype

```
void MTL::IndirectComputeCommand::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842214"></a>

## MTL::IndirectComputeCommand::setThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 92 · prototype

```
void MTL::IndirectComputeCommand::setThreadgroupMemoryLength(NS::UInteger length,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842215"></a>

## MTL::IndirectComputeCommand::setStageInRegion

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 94 · prototype

```
void MTL::IndirectComputeCommand::setStageInRegion(MTL::Region region)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842216"></a>

## MTL::IndirectRenderCommand::setRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 100 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::setRenderPipelineState(const MTL::RenderPipelineState * pipelineState)
```

Границы Ctags · строки 100–103

```
102 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRenderPipelineState_), pipelineState)
```

<a id="sym-1842217"></a>

## MTL::IndirectRenderCommand::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 106 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::setVertexBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 106–109

```
108 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842218"></a>

## MTL::IndirectRenderCommand::setFragmentBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 112 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::setFragmentBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 112–115

```
114 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842219"></a>

## MTL::IndirectRenderCommand::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 118 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::setVertexBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger stride,NS::UInteger index)
```

Границы Ctags · строки 118–121

```
120 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBuffer_offset_attributeStride_atIndex_), buffer, offset, stride, index)
```

<a id="sym-1842220"></a>

## MTL::IndirectRenderCommand::drawPatches

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 124 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::drawPatches(NS::UInteger numberOfPatchControlPoints,NS::UInteger patchStart,NS::UInteger patchCount,const MTL::Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,NS::UInteger instanceCount,NS::UInteger baseInstance,const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger instanceStride)
```

Границы Ctags · строки 124–127

```
126 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawPatches_patchStart_patchCount_patchIndexBuffer_patchIndexBufferOffset_instanceCount_baseInstance_tessellationFactorBuffer_tessellationFactorBufferOffset_tessellationFactorBufferInstanceStride_), numberOfPatchControlPoints, patchStart, patchCount, patchIndexBuffer, patchIndexBufferOffset, instanceCount, baseInstance, buffer, offset, instanceStride)
```

<a id="sym-1842221"></a>

## MTL::IndirectRenderCommand::drawIndexedPatches

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 130 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::drawIndexedPatches(NS::UInteger numberOfPatchControlPoints,NS::UInteger patchStart,NS::UInteger patchCount,const MTL::Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,const MTL::Buffer * controlPointIndexBuffer,NS::UInteger controlPointIndexBufferOffset,NS::UInteger instanceCount,NS::UInteger baseInstance,const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger instanceStride)
```

Границы Ctags · строки 130–133

```
132 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawIndexedPatches_patchStart_patchCount_patchIndexBuffer_patchIndexBufferOffset_controlPointIndexBuffer_controlPointIndexBufferOffset_instanceCount_baseInstance_tessellationFactorBuffer_tessellationFactorBufferOffset_tessellationFactorBufferInstanceStride_), numberOfPatchControlPoints, patchStart, patchCount, patchIndexBuffer, patchIndexBufferOffset, controlPointIndexBuffer, controlPointIndexBufferOffset, instanceCount, baseInstance, buffer, offset, instanceStride)
```

<a id="sym-1842222"></a>

## MTL::IndirectRenderCommand::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 136 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::drawPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger vertexStart,NS::UInteger vertexCount,NS::UInteger instanceCount,NS::UInteger baseInstance)
```

Границы Ctags · строки 136–139

```
138 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance_), primitiveType, vertexStart, vertexCount, instanceCount, baseInstance)
```

<a id="sym-1842223"></a>

## MTL::IndirectRenderCommand::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 142 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger indexCount,MTL::IndexType indexType,const MTL::Buffer * indexBuffer,NS::UInteger indexBufferOffset,NS::UInteger instanceCount,NS::Integer baseVertex,NS::UInteger baseInstance)
```

Границы Ctags · строки 142–145

```
144 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance_), primitiveType, indexCount, indexType, indexBuffer, indexBufferOffset, instanceCount, baseVertex, baseInstance)
```

<a id="sym-1842224"></a>

## MTL::IndirectRenderCommand::setObjectThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 148 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::setObjectThreadgroupMemoryLength(NS::UInteger length,NS::UInteger index)
```

Границы Ctags · строки 148–151

```
150 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectThreadgroupMemoryLength_atIndex_), length, index)
```

<a id="sym-1842225"></a>

## MTL::IndirectRenderCommand::setObjectBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 154 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::setObjectBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 154–157

```
156 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842226"></a>

## MTL::IndirectRenderCommand::setMeshBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 160 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::setMeshBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 160–163

```
162 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842227"></a>

## MTL::IndirectRenderCommand::drawMeshThreadgroups

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 166 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::drawMeshThreadgroups(MTL::Size threadgroupsPerGrid,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Границы Ctags · строки 166–169

```
168 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawMeshThreadgroups_threadsPerObjectThreadgroup_threadsPerMeshThreadgroup_), threadgroupsPerGrid, threadsPerObjectThreadgroup, threadsPerMeshThreadgroup)
```

<a id="sym-1842228"></a>

## MTL::IndirectRenderCommand::drawMeshThreads

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 172 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::drawMeshThreads(MTL::Size threadsPerGrid,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Границы Ctags · строки 172–175

```
174 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawMeshThreads_threadsPerObjectThreadgroup_threadsPerMeshThreadgroup_), threadsPerGrid, threadsPerObjectThreadgroup, threadsPerMeshThreadgroup)
```

<a id="sym-1842229"></a>

## MTL::IndirectRenderCommand::setBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 178 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::setBarrier()
```

Границы Ctags · строки 178–181

```
180 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBarrier))
```

<a id="sym-1842230"></a>

## MTL::IndirectRenderCommand::clearBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 184 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::clearBarrier()
```

Границы Ctags · строки 184–187

```
186 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(clearBarrier))
```

<a id="sym-1842231"></a>

## MTL::IndirectRenderCommand::reset

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 190 · function

```
_MTL_INLINE void MTL::IndirectRenderCommand::reset()
```

Границы Ctags · строки 190–193

```
192 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(reset))
```

<a id="sym-1842232"></a>

## MTL::IndirectComputeCommand::setComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 196 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::setComputePipelineState(const MTL::ComputePipelineState * pipelineState)
```

Границы Ctags · строки 196–199

```
198 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setComputePipelineState_), pipelineState)
```

<a id="sym-1842233"></a>

## MTL::IndirectComputeCommand::setKernelBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 202 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::setKernelBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 202–205

```
204 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setKernelBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842234"></a>

## MTL::IndirectComputeCommand::setKernelBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 208 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::setKernelBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger stride,NS::UInteger index)
```

Границы Ctags · строки 208–211

```
210 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setKernelBuffer_offset_attributeStride_atIndex_), buffer, offset, stride, index)
```

<a id="sym-1842235"></a>

## MTL::IndirectComputeCommand::concurrentDispatchThreadgroups

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 214 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::concurrentDispatchThreadgroups(MTL::Size threadgroupsPerGrid,MTL::Size threadsPerThreadgroup)
```

Границы Ctags · строки 214–217

```
216 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(concurrentDispatchThreadgroups_threadsPerThreadgroup_), threadgroupsPerGrid, threadsPerThreadgroup)
```

<a id="sym-1842236"></a>

## MTL::IndirectComputeCommand::concurrentDispatchThreads

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 220 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::concurrentDispatchThreads(MTL::Size threadsPerGrid,MTL::Size threadsPerThreadgroup)
```

Границы Ctags · строки 220–223

```
222 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(concurrentDispatchThreads_threadsPerThreadgroup_), threadsPerGrid, threadsPerThreadgroup)
```

<a id="sym-1842237"></a>

## MTL::IndirectComputeCommand::setBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 226 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::setBarrier()
```

Границы Ctags · строки 226–229

```
228 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBarrier))
```

<a id="sym-1842238"></a>

## MTL::IndirectComputeCommand::clearBarrier

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 232 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::clearBarrier()
```

Границы Ctags · строки 232–235

```
234 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(clearBarrier))
```

<a id="sym-1842239"></a>

## MTL::IndirectComputeCommand::setImageblockWidth

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 238 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::setImageblockWidth(NS::UInteger width,NS::UInteger height)
```

Границы Ctags · строки 238–241

```
240 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setImageblockWidth_height_), width, height)
```

<a id="sym-1842240"></a>

## MTL::IndirectComputeCommand::reset

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 244 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::reset()
```

Границы Ctags · строки 244–247

```
246 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(reset))
```

<a id="sym-1842241"></a>

## MTL::IndirectComputeCommand::setThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 250 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::setThreadgroupMemoryLength(NS::UInteger length,NS::UInteger index)
```

Границы Ctags · строки 250–253

```
252 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setThreadgroupMemoryLength_atIndex_), length, index)
```

<a id="sym-1842242"></a>

## MTL::IndirectComputeCommand::setStageInRegion

Source/ThirdParty/MetalCPP/Metal/MTLIndirectCommandEncoder.hpp, строка 256 · function

```
_MTL_INLINE void MTL::IndirectComputeCommand::setStageInRegion(MTL::Region region)
```

Границы Ctags · строки 256–259

```
258 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStageInRegion_), region)
```

<a id="sym-1842243"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 35 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,IntersectionFunctionSignature)
```

AST с фрагментами · строки 35–45

```
36 Операция — IntersectionFunctionSignatureNone = 0, IntersectionFunctionSignatureInstancing = 1, IntersectionFunctionSignatureTriangleData = 2, IntersectionFunctionSignatureWorldSpaceData = 4, IntersectionFunctionSignatureInstanceMotion = 8, IntersectionFunctionSignaturePrimitiveMotion = 16, IntersectionFunctionSignatureExtendedLimits = 32, IntersectionFunctionSignatureMaxLevels = 64, IntersectionFunctionSignatureCurveData = 128
```

<a id="sym-1842244"></a>

## MTL::IntersectionFunctionTableDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 50 · prototype

```
class:IntersectionFunctionTableDescriptor * MTL::IntersectionFunctionTableDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842260)

<a id="sym-1842245"></a>

## MTL::IntersectionFunctionTableDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 52 · prototype

```
class:IntersectionFunctionTableDescriptor * MTL::IntersectionFunctionTableDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842261)

<a id="sym-1842246"></a>

## MTL::IntersectionFunctionTableDescriptor::intersectionFunctionTableDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 54 · prototype

```
class:IntersectionFunctionTableDescriptor * MTL::IntersectionFunctionTableDescriptor::intersectionFunctionTableDescriptor()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842262)

<a id="sym-1842247"></a>

## MTL::IntersectionFunctionTableDescriptor::functionCount

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 56 · prototype

```
NS::UInteger MTL::IntersectionFunctionTableDescriptor::functionCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842248"></a>

## MTL::IntersectionFunctionTableDescriptor::setFunctionCount

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 57 · prototype

```
void MTL::IntersectionFunctionTableDescriptor::setFunctionCount(NS::UInteger functionCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842249"></a>

## MTL::IntersectionFunctionTable::setBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 63 · prototype

```
void MTL::IntersectionFunctionTable::setBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842250"></a>

## MTL::IntersectionFunctionTable::setBuffers

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 65 · prototype

```
void MTL::IntersectionFunctionTable::setBuffers(const class Buffer * const buffers[],const NS::UInteger offsets[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842251"></a>

## MTL::IntersectionFunctionTable::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 67 · prototype

```
MTL::ResourceID MTL::IntersectionFunctionTable::gpuResourceID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842252"></a>

## MTL::IntersectionFunctionTable::setFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 69 · prototype

```
void MTL::IntersectionFunctionTable::setFunction(const class FunctionHandle * function,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842253"></a>

## MTL::IntersectionFunctionTable::setFunctions

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 71 · prototype

```
void MTL::IntersectionFunctionTable::setFunctions(const class FunctionHandle * const functions[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842254"></a>

## MTL::IntersectionFunctionTable::setOpaqueTriangleIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 73 · prototype

```
void MTL::IntersectionFunctionTable::setOpaqueTriangleIntersectionFunction(MTL::IntersectionFunctionSignature signature,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842255"></a>

## MTL::IntersectionFunctionTable::setOpaqueTriangleIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 75 · prototype

```
void MTL::IntersectionFunctionTable::setOpaqueTriangleIntersectionFunction(MTL::IntersectionFunctionSignature signature,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842256"></a>

## MTL::IntersectionFunctionTable::setOpaqueCurveIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 77 · prototype

```
void MTL::IntersectionFunctionTable::setOpaqueCurveIntersectionFunction(MTL::IntersectionFunctionSignature signature,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842257"></a>

## MTL::IntersectionFunctionTable::setOpaqueCurveIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 79 · prototype

```
void MTL::IntersectionFunctionTable::setOpaqueCurveIntersectionFunction(MTL::IntersectionFunctionSignature signature,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842258"></a>

## MTL::IntersectionFunctionTable::setVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 81 · prototype

```
void MTL::IntersectionFunctionTable::setVisibleFunctionTable(const class VisibleFunctionTable * functionTable,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842259"></a>

## MTL::IntersectionFunctionTable::setVisibleFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 83 · prototype

```
void MTL::IntersectionFunctionTable::setVisibleFunctionTables(const class VisibleFunctionTable * const functionTables[],NS::Range bufferRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842260"></a>

## MTL::IntersectionFunctionTableDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 89 · function

```
_MTL_INLINE MTL::IntersectionFunctionTableDescriptor * MTL::IntersectionFunctionTableDescriptor::alloc()
```

Границы Ctags · строки 89–92

```
91 Возвращает NS::Object::alloc<MTL::IntersectionFunctionTableDescriptor>(_MTL_PRIVATE_CLS(MTLIntersectionFunctionTableDescriptor))
```

<a id="sym-1842261"></a>

## MTL::IntersectionFunctionTableDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 95 · function

```
_MTL_INLINE MTL::IntersectionFunctionTableDescriptor * MTL::IntersectionFunctionTableDescriptor::init()
```

Границы Ctags · строки 95–98

```
97 Возвращает NS::Object::init<MTL::IntersectionFunctionTableDescriptor>()
```

<a id="sym-1842262"></a>

## MTL::IntersectionFunctionTableDescriptor::intersectionFunctionTableDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 101 · function

```
_MTL_INLINE MTL::IntersectionFunctionTableDescriptor * MTL::IntersectionFunctionTableDescriptor::intersectionFunctionTableDescriptor()
```

Границы Ctags · строки 101–104

```
103 Возвращает Object::sendMessage<MTL::IntersectionFunctionTableDescriptor*>(_MTL_PRIVATE_CLS(MTLIntersectionFunctionTableDescriptor), _MTL_PRIVATE_SEL(intersectionFunctionTableDescriptor))
```

<a id="sym-1842263"></a>

## MTL::IntersectionFunctionTableDescriptor::functionCount

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 107 · function

```
_MTL_INLINE NS::UInteger MTL::IntersectionFunctionTableDescriptor::functionCount() const
```

Границы Ctags · строки 107–110

```
109 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(functionCount))
```

<a id="sym-1842264"></a>

## MTL::IntersectionFunctionTableDescriptor::setFunctionCount

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 112 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTableDescriptor::setFunctionCount(NS::UInteger functionCount)
```

Границы Ctags · строки 112–115

```
114 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFunctionCount_), functionCount)
```

<a id="sym-1842265"></a>

## MTL::IntersectionFunctionTable::setBuffer

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 118 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 118–121

```
120 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842266"></a>

## MTL::IntersectionFunctionTable::setBuffers

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 124 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setBuffers(const MTL::Buffer * const buffers[],const NS::UInteger offsets[],NS::Range range)
```

Границы Ctags · строки 124–127

```
126 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBuffers_offsets_withRange_), buffers, offsets, range)
```

<a id="sym-1842267"></a>

## MTL::IntersectionFunctionTable::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 130 · function

```
_MTL_INLINE MTL::ResourceID MTL::IntersectionFunctionTable::gpuResourceID() const
```

Границы Ctags · строки 130–133

```
132 Возвращает Object::sendMessage<MTL::ResourceID>(this, _MTL_PRIVATE_SEL(gpuResourceID))
```

<a id="sym-1842268"></a>

## MTL::IntersectionFunctionTable::setFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 136 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setFunction(const MTL::FunctionHandle * function,NS::UInteger index)
```

Границы Ctags · строки 136–139

```
138 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFunction_atIndex_), function, index)
```

<a id="sym-1842269"></a>

## MTL::IntersectionFunctionTable::setFunctions

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 142 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setFunctions(const MTL::FunctionHandle * const functions[],NS::Range range)
```

Границы Ctags · строки 142–145

```
144 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFunctions_withRange_), functions, range)
```

<a id="sym-1842270"></a>

## MTL::IntersectionFunctionTable::setOpaqueTriangleIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 148 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setOpaqueTriangleIntersectionFunction(MTL::IntersectionFunctionSignature signature,NS::UInteger index)
```

Границы Ctags · строки 148–151

```
150 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOpaqueTriangleIntersectionFunctionWithSignature_atIndex_), signature, index)
```

<a id="sym-1842271"></a>

## MTL::IntersectionFunctionTable::setOpaqueTriangleIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 154 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setOpaqueTriangleIntersectionFunction(MTL::IntersectionFunctionSignature signature,NS::Range range)
```

Границы Ctags · строки 154–157

```
156 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOpaqueTriangleIntersectionFunctionWithSignature_withRange_), signature, range)
```

<a id="sym-1842272"></a>

## MTL::IntersectionFunctionTable::setOpaqueCurveIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 160 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setOpaqueCurveIntersectionFunction(MTL::IntersectionFunctionSignature signature,NS::UInteger index)
```

Границы Ctags · строки 160–163

```
162 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOpaqueCurveIntersectionFunctionWithSignature_atIndex_), signature, index)
```

<a id="sym-1842273"></a>

## MTL::IntersectionFunctionTable::setOpaqueCurveIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 166 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setOpaqueCurveIntersectionFunction(MTL::IntersectionFunctionSignature signature,NS::Range range)
```

Границы Ctags · строки 166–169

```
168 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOpaqueCurveIntersectionFunctionWithSignature_withRange_), signature, range)
```

<a id="sym-1842274"></a>

## MTL::IntersectionFunctionTable::setVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 172 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setVisibleFunctionTable(const MTL::VisibleFunctionTable * functionTable,NS::UInteger bufferIndex)
```

Границы Ctags · строки 172–175

```
174 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVisibleFunctionTable_atBufferIndex_), functionTable, bufferIndex)
```

<a id="sym-1842275"></a>

## MTL::IntersectionFunctionTable::setVisibleFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLIntersectionFunctionTable.hpp, строка 178 · function

```
_MTL_INLINE void MTL::IntersectionFunctionTable::setVisibleFunctionTables(const MTL::VisibleFunctionTable * const functionTables[],NS::Range bufferRange)
```

Границы Ctags · строки 178–181

```
180 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVisibleFunctionTables_withBufferRange_), functionTables, bufferRange)
```

<a id="sym-1842276"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 36 · function

```
MTL::_MTL_ENUM(NS::UInteger,PatchType)
```

AST с фрагментами · строки 36–40

```
37 Операция — PatchTypeNone = 0, PatchTypeTriangle = 1, PatchTypeQuad = 2
```

<a id="sym-1842277"></a>

## MTL::VertexAttribute::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 45 · prototype

```
class:VertexAttribute * MTL::VertexAttribute::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842363)

<a id="sym-1842278"></a>

## MTL::VertexAttribute::init

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 47 · prototype

```
class:VertexAttribute * MTL::VertexAttribute::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842364)

<a id="sym-1842279"></a>

## MTL::VertexAttribute::name

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 49 · prototype

```
NS::String * MTL::VertexAttribute::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842280"></a>

## MTL::VertexAttribute::attributeIndex

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 51 · prototype

```
NS::UInteger MTL::VertexAttribute::attributeIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842281"></a>

## MTL::VertexAttribute::attributeType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 53 · prototype

```
MTL::DataType MTL::VertexAttribute::attributeType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842282"></a>

## MTL::VertexAttribute::active

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 55 · prototype

```
bool MTL::VertexAttribute::active() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842283"></a>

## MTL::VertexAttribute::patchData

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 57 · prototype

```
bool MTL::VertexAttribute::patchData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842284"></a>

## MTL::VertexAttribute::patchControlPointData

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 59 · prototype

```
bool MTL::VertexAttribute::patchControlPointData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842285"></a>

## MTL::Attribute::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 65 · prototype

```
class:Attribute * MTL::Attribute::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842371)

<a id="sym-1842286"></a>

## MTL::Attribute::init

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 67 · prototype

```
class:Attribute * MTL::Attribute::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842372)

<a id="sym-1842287"></a>

## MTL::Attribute::name

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 69 · prototype

```
NS::String * MTL::Attribute::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842288"></a>

## MTL::Attribute::attributeIndex

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 71 · prototype

```
NS::UInteger MTL::Attribute::attributeIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842289"></a>

## MTL::Attribute::attributeType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 73 · prototype

```
MTL::DataType MTL::Attribute::attributeType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842290"></a>

## MTL::Attribute::active

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 75 · prototype

```
bool MTL::Attribute::active() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842291"></a>

## MTL::Attribute::patchData

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 77 · prototype

```
bool MTL::Attribute::patchData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842292"></a>

## MTL::Attribute::patchControlPointData

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 79 · prototype

```
bool MTL::Attribute::patchControlPointData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842293"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 82 · function

```
MTL::_MTL_ENUM(NS::UInteger,FunctionType)
```

AST с фрагментами · строки 82–90

```
83 Операция — FunctionTypeVertex = 1, FunctionTypeFragment = 2, FunctionTypeKernel = 3, FunctionTypeVisible = 5, FunctionTypeIntersection = 6, FunctionTypeMesh = 7, FunctionTypeObject = 8
```

<a id="sym-1842294"></a>

## MTL::FunctionConstant::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 95 · prototype

```
class:FunctionConstant * MTL::FunctionConstant::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842379)

<a id="sym-1842295"></a>

## MTL::FunctionConstant::init

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 97 · prototype

```
class:FunctionConstant * MTL::FunctionConstant::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842380)

<a id="sym-1842296"></a>

## MTL::FunctionConstant::name

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 99 · prototype

```
NS::String * MTL::FunctionConstant::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842297"></a>

## MTL::FunctionConstant::type

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 101 · prototype

```
MTL::DataType MTL::FunctionConstant::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842298"></a>

## MTL::FunctionConstant::index

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 103 · prototype

```
NS::UInteger MTL::FunctionConstant::index() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842299"></a>

## MTL::FunctionConstant::required

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 105 · prototype

```
bool MTL::FunctionConstant::required() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842300"></a>

## MTL::Function::label

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 113 · prototype

```
NS::String * MTL::Function::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842301"></a>

## MTL::Function::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 114 · prototype

```
void MTL::Function::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842302"></a>

## MTL::Function::device

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 116 · prototype

```
class:Device * MTL::Function::device() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842387)

<a id="sym-1842303"></a>

## MTL::Function::functionType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 118 · prototype

```
MTL::FunctionType MTL::Function::functionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842304"></a>

## MTL::Function::patchType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 120 · prototype

```
MTL::PatchType MTL::Function::patchType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842305"></a>

## MTL::Function::patchControlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 122 · prototype

```
NS::Integer MTL::Function::patchControlPointCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842306"></a>

## MTL::Function::vertexAttributes

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 124 · prototype

```
NS::Array * MTL::Function::vertexAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842307"></a>

## MTL::Function::stageInputAttributes

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 126 · prototype

```
NS::Array * MTL::Function::stageInputAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842308"></a>

## MTL::Function::name

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 128 · prototype

```
NS::String * MTL::Function::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842309"></a>

## MTL::Function::functionConstantsDictionary

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 130 · prototype

```
NS::Dictionary * MTL::Function::functionConstantsDictionary() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842310"></a>

## MTL::Function::newArgumentEncoder

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 132 · prototype

```
class:ArgumentEncoder * MTL::Function::newArgumentEncoder(NS::UInteger bufferIndex)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842395)

<a id="sym-1842311"></a>

## MTL::Function::newArgumentEncoder

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 134 · prototype

```
class:ArgumentEncoder * MTL::Function::newArgumentEncoder(NS::UInteger bufferIndex,const MTL::AutoreleasedArgument * reflection)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842396)

<a id="sym-1842312"></a>

## MTL::Function::options

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 136 · prototype

```
MTL::FunctionOptions MTL::Function::options() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842313"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 139 · function

```
MTL::_MTL_ENUM(NS::UInteger,LanguageVersion)
```

AST с фрагментами · строки 139–151

```
140 Операция — LanguageVersion1_0 = 65536, LanguageVersion1_1 = 65537, LanguageVersion1_2 = 65538, LanguageVersion2_0 = 131072, LanguageVersion2_1 = 131073, LanguageVersion2_2 = 131074, LanguageVersion2_3 = 131075, LanguageVersion2_4 = 131076, LanguageVersion3_0 = 196608, LanguageVersion3_1 = 196609, LanguageVersion3_2 = 196610
```

<a id="sym-1842314"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 153 · function

```
MTL::_MTL_ENUM(NS::Integer,LibraryType)
```

AST с фрагментами · строки 153–156

```
154 Фрагмент с неоднозначным синтаксисом — LibraryTypeExecutable = 0, LibraryTypeDynamic = 1,
```

<a id="sym-1842315"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 158 · function

```
MTL::_MTL_ENUM(NS::Integer,LibraryOptimizationLevel)
```

AST с фрагментами · строки 158–161

```
159 Фрагмент с неоднозначным синтаксисом — LibraryOptimizationLevelDefault = 0, LibraryOptimizationLevelSize = 1,
```

<a id="sym-1842316"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 163 · function

```
MTL::_MTL_ENUM(NS::Integer,CompileSymbolVisibility)
```

AST с фрагментами · строки 163–166

```
164 Фрагмент с неоднозначным синтаксисом — CompileSymbolVisibilityDefault = 0, CompileSymbolVisibilityHidden = 1,
```

<a id="sym-1842317"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 168 · function

```
MTL::_MTL_ENUM(NS::Integer,MathMode)
```

AST с фрагментами · строки 168–172

```
169 Операция — MathModeSafe = 0, MathModeRelaxed = 1, MathModeFast = 2
```

<a id="sym-1842318"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 174 · function

```
MTL::_MTL_ENUM(NS::Integer,MathFloatingPointFunctions)
```

AST с фрагментами · строки 174–177

```
175 Фрагмент с неоднозначным синтаксисом — MathFloatingPointFunctionsFast = 0, MathFloatingPointFunctionsPrecise = 1,
```

<a id="sym-1842319"></a>

## MTL::CompileOptions::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 182 · prototype

```
class:CompileOptions * MTL::CompileOptions::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842398)

<a id="sym-1842320"></a>

## MTL::CompileOptions::init

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 184 · prototype

```
class:CompileOptions * MTL::CompileOptions::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842399)

<a id="sym-1842321"></a>

## MTL::CompileOptions::preprocessorMacros

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 186 · prototype

```
NS::Dictionary * MTL::CompileOptions::preprocessorMacros() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842322"></a>

## MTL::CompileOptions::setPreprocessorMacros

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 187 · prototype

```
void MTL::CompileOptions::setPreprocessorMacros(const NS::Dictionary * preprocessorMacros)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842323"></a>

## MTL::CompileOptions::fastMathEnabled

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 189 · prototype

```
bool MTL::CompileOptions::fastMathEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842324"></a>

## MTL::CompileOptions::setFastMathEnabled

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 190 · prototype

```
void MTL::CompileOptions::setFastMathEnabled(bool fastMathEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842325"></a>

## MTL::CompileOptions::mathMode

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 192 · prototype

```
MTL::MathMode MTL::CompileOptions::mathMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842326"></a>

## MTL::CompileOptions::setMathMode

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 193 · prototype

```
void MTL::CompileOptions::setMathMode(MTL::MathMode mathMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842327"></a>

## MTL::CompileOptions::mathFloatingPointFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 195 · prototype

```
MTL::MathFloatingPointFunctions MTL::CompileOptions::mathFloatingPointFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842328"></a>

## MTL::CompileOptions::setMathFloatingPointFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 196 · prototype

```
void MTL::CompileOptions::setMathFloatingPointFunctions(MTL::MathFloatingPointFunctions mathFloatingPointFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842329"></a>

## MTL::CompileOptions::languageVersion

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 198 · prototype

```
MTL::LanguageVersion MTL::CompileOptions::languageVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842330"></a>

## MTL::CompileOptions::setLanguageVersion

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 199 · prototype

```
void MTL::CompileOptions::setLanguageVersion(MTL::LanguageVersion languageVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842331"></a>

## MTL::CompileOptions::libraryType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 201 · prototype

```
MTL::LibraryType MTL::CompileOptions::libraryType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842332"></a>

## MTL::CompileOptions::setLibraryType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 202 · prototype

```
void MTL::CompileOptions::setLibraryType(MTL::LibraryType libraryType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842333"></a>

## MTL::CompileOptions::installName

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 204 · prototype

```
NS::String * MTL::CompileOptions::installName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842334"></a>

## MTL::CompileOptions::setInstallName

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 205 · prototype

```
void MTL::CompileOptions::setInstallName(const NS::String * installName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842335"></a>

## MTL::CompileOptions::libraries

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 207 · prototype

```
NS::Array * MTL::CompileOptions::libraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842336"></a>

## MTL::CompileOptions::setLibraries

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 208 · prototype

```
void MTL::CompileOptions::setLibraries(const NS::Array * libraries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842337"></a>

## MTL::CompileOptions::preserveInvariance

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 210 · prototype

```
bool MTL::CompileOptions::preserveInvariance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842338"></a>

## MTL::CompileOptions::setPreserveInvariance

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 211 · prototype

```
void MTL::CompileOptions::setPreserveInvariance(bool preserveInvariance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842339"></a>

## MTL::CompileOptions::optimizationLevel

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 213 · prototype

```
MTL::LibraryOptimizationLevel MTL::CompileOptions::optimizationLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842340"></a>

## MTL::CompileOptions::setOptimizationLevel

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 214 · prototype

```
void MTL::CompileOptions::setOptimizationLevel(MTL::LibraryOptimizationLevel optimizationLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842341"></a>

## MTL::CompileOptions::compileSymbolVisibility

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 216 · prototype

```
MTL::CompileSymbolVisibility MTL::CompileOptions::compileSymbolVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842342"></a>

## MTL::CompileOptions::setCompileSymbolVisibility

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 217 · prototype

```
void MTL::CompileOptions::setCompileSymbolVisibility(MTL::CompileSymbolVisibility compileSymbolVisibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842343"></a>

## MTL::CompileOptions::allowReferencingUndefinedSymbols

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 219 · prototype

```
bool MTL::CompileOptions::allowReferencingUndefinedSymbols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842344"></a>

## MTL::CompileOptions::setAllowReferencingUndefinedSymbols

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 220 · prototype

```
void MTL::CompileOptions::setAllowReferencingUndefinedSymbols(bool allowReferencingUndefinedSymbols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842345"></a>

## MTL::CompileOptions::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 222 · prototype

```
NS::UInteger MTL::CompileOptions::maxTotalThreadsPerThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842346"></a>

## MTL::CompileOptions::setMaxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 223 · prototype

```
void MTL::CompileOptions::setMaxTotalThreadsPerThreadgroup(NS::UInteger maxTotalThreadsPerThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842347"></a>

## MTL::CompileOptions::enableLogging

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 225 · prototype

```
bool MTL::CompileOptions::enableLogging() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842348"></a>

## MTL::CompileOptions::setEnableLogging

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 226 · prototype

```
void MTL::CompileOptions::setEnableLogging(bool enableLogging)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842349"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 229 · function

```
MTL::_MTL_ENUM(NS::UInteger,LibraryError)
```

AST с фрагментами · строки 229–236

```
230 Операция — LibraryErrorUnsupported = 1, LibraryErrorInternal = 2, LibraryErrorCompileFailure = 3, LibraryErrorCompileWarning = 4, LibraryErrorFunctionNotFound = 5, LibraryErrorFileNotFound = 6
```

<a id="sym-1842350"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 241 · prototype

```
void MTL::Library::newFunction(const NS::String * pFunctionName,const class FunctionConstantValues * pConstantValues,const std::function<void (Function * pFunction,NS::Error * pError)> & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842351"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 243 · prototype

```
void MTL::Library::newFunction(const class FunctionDescriptor * pDescriptor,const std::function<void (Function * pFunction,NS::Error * pError)> & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842352"></a>

## MTL::Library::newIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 245 · prototype

```
void MTL::Library::newIntersectionFunction(const class IntersectionFunctionDescriptor * pDescriptor,const std::function<void (Function * pFunction,NS::Error * pError)> & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842353"></a>

## MTL::Library::label

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 247 · prototype

```
NS::String * MTL::Library::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842354"></a>

## MTL::Library::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 248 · prototype

```
void MTL::Library::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842355"></a>

## MTL::Library::device

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 250 · prototype

```
class:Device * MTL::Library::device() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842433)

<a id="sym-1842356"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 252 · prototype

```
class:Function * MTL::Library::newFunction(const NS::String * functionName)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842434)

<a id="sym-1842357"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 254 · prototype

```
class:Function * MTL::Library::newFunction(const NS::String * name,const class FunctionConstantValues * constantValues,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842358"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 260 · prototype

```
class:Function * MTL::Library::newFunction(const class FunctionDescriptor * descriptor,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842359"></a>

## MTL::Library::newIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 264 · prototype

```
class:Function * MTL::Library::newIntersectionFunction(const class IntersectionFunctionDescriptor * descriptor,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842360"></a>

## MTL::Library::functionNames

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 266 · prototype

```
NS::Array * MTL::Library::functionNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842361"></a>

## MTL::Library::type

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 268 · prototype

```
MTL::LibraryType MTL::Library::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842362"></a>

## MTL::Library::installName

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 270 · prototype

```
NS::String * MTL::Library::installName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842363"></a>

## MTL::VertexAttribute::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 276 · function

```
_MTL_INLINE MTL::VertexAttribute * MTL::VertexAttribute::alloc()
```

Границы Ctags · строки 276–279

```
278 Возвращает NS::Object::alloc<MTL::VertexAttribute>(_MTL_PRIVATE_CLS(MTLVertexAttribute))
```

<a id="sym-1842364"></a>

## MTL::VertexAttribute::init

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 282 · function

```
_MTL_INLINE MTL::VertexAttribute * MTL::VertexAttribute::init()
```

Границы Ctags · строки 282–285

```
284 Возвращает NS::Object::init<MTL::VertexAttribute>()
```

<a id="sym-1842365"></a>

## MTL::VertexAttribute::name

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 288 · function

```
_MTL_INLINE NS::String * MTL::VertexAttribute::name() const
```

Границы Ctags · строки 288–291

```
290 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1842366"></a>

## MTL::VertexAttribute::attributeIndex

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 294 · function

```
_MTL_INLINE NS::UInteger MTL::VertexAttribute::attributeIndex() const
```

Границы Ctags · строки 294–297

```
296 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(attributeIndex))
```

<a id="sym-1842367"></a>

## MTL::VertexAttribute::attributeType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 300 · function

```
_MTL_INLINE MTL::DataType MTL::VertexAttribute::attributeType() const
```

Границы Ctags · строки 300–303

```
302 Возвращает Object::sendMessage<MTL::DataType>(this, _MTL_PRIVATE_SEL(attributeType))
```

<a id="sym-1842368"></a>

## MTL::VertexAttribute::active

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 306 · function

```
_MTL_INLINE bool MTL::VertexAttribute::active() const
```

Границы Ctags · строки 306–309

```
308 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isActive))
```

<a id="sym-1842369"></a>

## MTL::VertexAttribute::patchData

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 312 · function

```
_MTL_INLINE bool MTL::VertexAttribute::patchData() const
```

Границы Ctags · строки 312–315

```
314 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isPatchData))
```

<a id="sym-1842370"></a>

## MTL::VertexAttribute::patchControlPointData

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 318 · function

```
_MTL_INLINE bool MTL::VertexAttribute::patchControlPointData() const
```

Границы Ctags · строки 318–321

```
320 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isPatchControlPointData))
```

<a id="sym-1842371"></a>

## MTL::Attribute::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 324 · function

```
_MTL_INLINE MTL::Attribute * MTL::Attribute::alloc()
```

Границы Ctags · строки 324–327

```
326 Возвращает NS::Object::alloc<MTL::Attribute>(_MTL_PRIVATE_CLS(MTLAttribute))
```

<a id="sym-1842372"></a>

## MTL::Attribute::init

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 330 · function

```
_MTL_INLINE MTL::Attribute * MTL::Attribute::init()
```

Границы Ctags · строки 330–333

```
332 Возвращает NS::Object::init<MTL::Attribute>()
```

<a id="sym-1842373"></a>

## MTL::Attribute::name

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 336 · function

```
_MTL_INLINE NS::String * MTL::Attribute::name() const
```

Границы Ctags · строки 336–339

```
338 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1842374"></a>

## MTL::Attribute::attributeIndex

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 342 · function

```
_MTL_INLINE NS::UInteger MTL::Attribute::attributeIndex() const
```

Границы Ctags · строки 342–345

```
344 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(attributeIndex))
```

<a id="sym-1842375"></a>

## MTL::Attribute::attributeType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 348 · function

```
_MTL_INLINE MTL::DataType MTL::Attribute::attributeType() const
```

Границы Ctags · строки 348–351

```
350 Возвращает Object::sendMessage<MTL::DataType>(this, _MTL_PRIVATE_SEL(attributeType))
```

<a id="sym-1842376"></a>

## MTL::Attribute::active

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 354 · function

```
_MTL_INLINE bool MTL::Attribute::active() const
```

Границы Ctags · строки 354–357

```
356 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isActive))
```

<a id="sym-1842377"></a>

## MTL::Attribute::patchData

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 360 · function

```
_MTL_INLINE bool MTL::Attribute::patchData() const
```

Границы Ctags · строки 360–363

```
362 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isPatchData))
```

<a id="sym-1842378"></a>

## MTL::Attribute::patchControlPointData

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 366 · function

```
_MTL_INLINE bool MTL::Attribute::patchControlPointData() const
```

Границы Ctags · строки 366–369

```
368 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isPatchControlPointData))
```

<a id="sym-1842379"></a>

## MTL::FunctionConstant::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 372 · function

```
_MTL_INLINE MTL::FunctionConstant * MTL::FunctionConstant::alloc()
```

Границы Ctags · строки 372–375

```
374 Возвращает NS::Object::alloc<MTL::FunctionConstant>(_MTL_PRIVATE_CLS(MTLFunctionConstant))
```

<a id="sym-1842380"></a>

## MTL::FunctionConstant::init

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 378 · function

```
_MTL_INLINE MTL::FunctionConstant * MTL::FunctionConstant::init()
```

Границы Ctags · строки 378–381

```
380 Возвращает NS::Object::init<MTL::FunctionConstant>()
```

<a id="sym-1842381"></a>

## MTL::FunctionConstant::name

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 384 · function

```
_MTL_INLINE NS::String * MTL::FunctionConstant::name() const
```

Границы Ctags · строки 384–387

```
386 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1842382"></a>

## MTL::FunctionConstant::type

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 390 · function

```
_MTL_INLINE MTL::DataType MTL::FunctionConstant::type() const
```

Границы Ctags · строки 390–393

```
392 Возвращает Object::sendMessage<MTL::DataType>(this, _MTL_PRIVATE_SEL(type))
```

<a id="sym-1842383"></a>

## MTL::FunctionConstant::index

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 396 · function

```
_MTL_INLINE NS::UInteger MTL::FunctionConstant::index() const
```

Границы Ctags · строки 396–399

```
398 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(index))
```

<a id="sym-1842384"></a>

## MTL::FunctionConstant::required

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 402 · function

```
_MTL_INLINE bool MTL::FunctionConstant::required() const
```

Границы Ctags · строки 402–405

```
404 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(required))
```

<a id="sym-1842385"></a>

## MTL::Function::label

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 408 · function

```
_MTL_INLINE NS::String * MTL::Function::label() const
```

Границы Ctags · строки 408–411

```
410 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1842386"></a>

## MTL::Function::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 413 · function

```
_MTL_INLINE void MTL::Function::setLabel(const NS::String * label)
```

Границы Ctags · строки 413–416

```
415 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1842387"></a>

## MTL::Function::device

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 419 · function

```
_MTL_INLINE MTL::Device * MTL::Function::device() const
```

Границы Ctags · строки 419–422

```
421 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1842388"></a>

## MTL::Function::functionType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 425 · function

```
_MTL_INLINE MTL::FunctionType MTL::Function::functionType() const
```

Границы Ctags · строки 425–428

```
427 Возвращает Object::sendMessage<MTL::FunctionType>(this, _MTL_PRIVATE_SEL(functionType))
```

<a id="sym-1842389"></a>

## MTL::Function::patchType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 431 · function

```
_MTL_INLINE MTL::PatchType MTL::Function::patchType() const
```

Границы Ctags · строки 431–434

```
433 Возвращает Object::sendMessage<MTL::PatchType>(this, _MTL_PRIVATE_SEL(patchType))
```

<a id="sym-1842390"></a>

## MTL::Function::patchControlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 437 · function

```
_MTL_INLINE NS::Integer MTL::Function::patchControlPointCount() const
```

Границы Ctags · строки 437–440

```
439 Возвращает Object::sendMessage<NS::Integer>(this, _MTL_PRIVATE_SEL(patchControlPointCount))
```

<a id="sym-1842391"></a>

## MTL::Function::vertexAttributes

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 443 · function

```
_MTL_INLINE NS::Array * MTL::Function::vertexAttributes() const
```

Границы Ctags · строки 443–446

```
445 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(vertexAttributes))
```

<a id="sym-1842392"></a>

## MTL::Function::stageInputAttributes

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 449 · function

```
_MTL_INLINE NS::Array * MTL::Function::stageInputAttributes() const
```

Границы Ctags · строки 449–452

```
451 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(stageInputAttributes))
```

<a id="sym-1842393"></a>

## MTL::Function::name

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 455 · function

```
_MTL_INLINE NS::String * MTL::Function::name() const
```

Границы Ctags · строки 455–458

```
457 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1842394"></a>

## MTL::Function::functionConstantsDictionary

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 461 · function

```
_MTL_INLINE NS::Dictionary * MTL::Function::functionConstantsDictionary() const
```

Границы Ctags · строки 461–464

```
463 Возвращает Object::sendMessage<NS::Dictionary*>(this, _MTL_PRIVATE_SEL(functionConstantsDictionary))
```

<a id="sym-1842395"></a>

## MTL::Function::newArgumentEncoder

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 467 · function

```
_MTL_INLINE MTL::ArgumentEncoder * MTL::Function::newArgumentEncoder(NS::UInteger bufferIndex)
```

Границы Ctags · строки 467–470

```
469 Возвращает Object::sendMessage<MTL::ArgumentEncoder*>(this, _MTL_PRIVATE_SEL(newArgumentEncoderWithBufferIndex_), bufferIndex)
```

<a id="sym-1842396"></a>

## MTL::Function::newArgumentEncoder

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 473 · function

```
_MTL_INLINE MTL::ArgumentEncoder * MTL::Function::newArgumentEncoder(NS::UInteger bufferIndex,const MTL::AutoreleasedArgument * reflection)
```

Границы Ctags · строки 473–476

```
475 Возвращает Object::sendMessage<MTL::ArgumentEncoder*>(this, _MTL_PRIVATE_SEL(newArgumentEncoderWithBufferIndex_reflection_), bufferIndex, reflection)
```

<a id="sym-1842397"></a>

## MTL::Function::options

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 479 · function

```
_MTL_INLINE MTL::FunctionOptions MTL::Function::options() const
```

Границы Ctags · строки 479–482

```
481 Возвращает Object::sendMessage<MTL::FunctionOptions>(this, _MTL_PRIVATE_SEL(options))
```

<a id="sym-1842398"></a>

## MTL::CompileOptions::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 485 · function

```
_MTL_INLINE MTL::CompileOptions * MTL::CompileOptions::alloc()
```

Границы Ctags · строки 485–488

```
487 Возвращает NS::Object::alloc<MTL::CompileOptions>(_MTL_PRIVATE_CLS(MTLCompileOptions))
```

<a id="sym-1842399"></a>

## MTL::CompileOptions::init

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 491 · function

```
_MTL_INLINE MTL::CompileOptions * MTL::CompileOptions::init()
```

Границы Ctags · строки 491–494

```
493 Возвращает NS::Object::init<MTL::CompileOptions>()
```

<a id="sym-1842400"></a>

## MTL::CompileOptions::preprocessorMacros

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 497 · function

```
_MTL_INLINE NS::Dictionary * MTL::CompileOptions::preprocessorMacros() const
```

Границы Ctags · строки 497–500

```
499 Возвращает Object::sendMessage<NS::Dictionary*>(this, _MTL_PRIVATE_SEL(preprocessorMacros))
```

<a id="sym-1842401"></a>

## MTL::CompileOptions::setPreprocessorMacros

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 502 · function

```
_MTL_INLINE void MTL::CompileOptions::setPreprocessorMacros(const NS::Dictionary * preprocessorMacros)
```

Границы Ctags · строки 502–505

```
504 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPreprocessorMacros_), preprocessorMacros)
```

<a id="sym-1842402"></a>

## MTL::CompileOptions::fastMathEnabled

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 508 · function

```
_MTL_INLINE bool MTL::CompileOptions::fastMathEnabled() const
```

Границы Ctags · строки 508–511

```
510 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(fastMathEnabled))
```

<a id="sym-1842403"></a>

## MTL::CompileOptions::setFastMathEnabled

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 513 · function

```
_MTL_INLINE void MTL::CompileOptions::setFastMathEnabled(bool fastMathEnabled)
```

Границы Ctags · строки 513–516

```
515 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFastMathEnabled_), fastMathEnabled)
```

<a id="sym-1842404"></a>

## MTL::CompileOptions::mathMode

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 519 · function

```
_MTL_INLINE MTL::MathMode MTL::CompileOptions::mathMode() const
```

Границы Ctags · строки 519–522

```
521 Возвращает Object::sendMessage<MTL::MathMode>(this, _MTL_PRIVATE_SEL(mathMode))
```

<a id="sym-1842405"></a>

## MTL::CompileOptions::setMathMode

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 524 · function

```
_MTL_INLINE void MTL::CompileOptions::setMathMode(MTL::MathMode mathMode)
```

Границы Ctags · строки 524–527

```
526 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMathMode_), mathMode)
```

<a id="sym-1842406"></a>

## MTL::CompileOptions::mathFloatingPointFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 530 · function

```
_MTL_INLINE MTL::MathFloatingPointFunctions MTL::CompileOptions::mathFloatingPointFunctions() const
```

Границы Ctags · строки 530–533

```
532 Возвращает Object::sendMessage<MTL::MathFloatingPointFunctions>(this, _MTL_PRIVATE_SEL(mathFloatingPointFunctions))
```

<a id="sym-1842407"></a>

## MTL::CompileOptions::setMathFloatingPointFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 535 · function

```
_MTL_INLINE void MTL::CompileOptions::setMathFloatingPointFunctions(MTL::MathFloatingPointFunctions mathFloatingPointFunctions)
```

Границы Ctags · строки 535–538

```
537 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMathFloatingPointFunctions_), mathFloatingPointFunctions)
```

<a id="sym-1842408"></a>

## MTL::CompileOptions::languageVersion

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 541 · function

```
_MTL_INLINE MTL::LanguageVersion MTL::CompileOptions::languageVersion() const
```

Границы Ctags · строки 541–544

```
543 Возвращает Object::sendMessage<MTL::LanguageVersion>(this, _MTL_PRIVATE_SEL(languageVersion))
```

<a id="sym-1842409"></a>

## MTL::CompileOptions::setLanguageVersion

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 546 · function

```
_MTL_INLINE void MTL::CompileOptions::setLanguageVersion(MTL::LanguageVersion languageVersion)
```

Границы Ctags · строки 546–549

```
548 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLanguageVersion_), languageVersion)
```

<a id="sym-1842410"></a>

## MTL::CompileOptions::libraryType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 552 · function

```
_MTL_INLINE MTL::LibraryType MTL::CompileOptions::libraryType() const
```

Границы Ctags · строки 552–555

```
554 Возвращает Object::sendMessage<MTL::LibraryType>(this, _MTL_PRIVATE_SEL(libraryType))
```

<a id="sym-1842411"></a>

## MTL::CompileOptions::setLibraryType

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 557 · function

```
_MTL_INLINE void MTL::CompileOptions::setLibraryType(MTL::LibraryType libraryType)
```

Границы Ctags · строки 557–560

```
559 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLibraryType_), libraryType)
```

<a id="sym-1842412"></a>

## MTL::CompileOptions::installName

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 563 · function

```
_MTL_INLINE NS::String * MTL::CompileOptions::installName() const
```

Границы Ctags · строки 563–566

```
565 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(installName))
```

<a id="sym-1842413"></a>

## MTL::CompileOptions::setInstallName

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 568 · function

```
_MTL_INLINE void MTL::CompileOptions::setInstallName(const NS::String * installName)
```

Границы Ctags · строки 568–571

```
570 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setInstallName_), installName)
```

<a id="sym-1842414"></a>

## MTL::CompileOptions::libraries

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 574 · function

```
_MTL_INLINE NS::Array * MTL::CompileOptions::libraries() const
```

Границы Ctags · строки 574–577

```
576 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(libraries))
```

<a id="sym-1842415"></a>

## MTL::CompileOptions::setLibraries

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 579 · function

```
_MTL_INLINE void MTL::CompileOptions::setLibraries(const NS::Array * libraries)
```

Границы Ctags · строки 579–582

```
581 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLibraries_), libraries)
```

<a id="sym-1842416"></a>

## MTL::CompileOptions::preserveInvariance

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 585 · function

```
_MTL_INLINE bool MTL::CompileOptions::preserveInvariance() const
```

Границы Ctags · строки 585–588

```
587 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(preserveInvariance))
```

<a id="sym-1842417"></a>

## MTL::CompileOptions::setPreserveInvariance

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 590 · function

```
_MTL_INLINE void MTL::CompileOptions::setPreserveInvariance(bool preserveInvariance)
```

Границы Ctags · строки 590–593

```
592 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPreserveInvariance_), preserveInvariance)
```

<a id="sym-1842418"></a>

## MTL::CompileOptions::optimizationLevel

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 596 · function

```
_MTL_INLINE MTL::LibraryOptimizationLevel MTL::CompileOptions::optimizationLevel() const
```

Границы Ctags · строки 596–599

```
598 Возвращает Object::sendMessage<MTL::LibraryOptimizationLevel>(this, _MTL_PRIVATE_SEL(optimizationLevel))
```

<a id="sym-1842419"></a>

## MTL::CompileOptions::setOptimizationLevel

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 601 · function

```
_MTL_INLINE void MTL::CompileOptions::setOptimizationLevel(MTL::LibraryOptimizationLevel optimizationLevel)
```

Границы Ctags · строки 601–604

```
603 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOptimizationLevel_), optimizationLevel)
```

<a id="sym-1842420"></a>

## MTL::CompileOptions::compileSymbolVisibility

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 607 · function

```
_MTL_INLINE MTL::CompileSymbolVisibility MTL::CompileOptions::compileSymbolVisibility() const
```

Границы Ctags · строки 607–610

```
609 Возвращает Object::sendMessage<MTL::CompileSymbolVisibility>(this, _MTL_PRIVATE_SEL(compileSymbolVisibility))
```

<a id="sym-1842421"></a>

## MTL::CompileOptions::setCompileSymbolVisibility

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 612 · function

```
_MTL_INLINE void MTL::CompileOptions::setCompileSymbolVisibility(MTL::CompileSymbolVisibility compileSymbolVisibility)
```

Границы Ctags · строки 612–615

```
614 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setCompileSymbolVisibility_), compileSymbolVisibility)
```

<a id="sym-1842422"></a>

## MTL::CompileOptions::allowReferencingUndefinedSymbols

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 618 · function

```
_MTL_INLINE bool MTL::CompileOptions::allowReferencingUndefinedSymbols() const
```

Границы Ctags · строки 618–621

```
620 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(allowReferencingUndefinedSymbols))
```

<a id="sym-1842423"></a>

## MTL::CompileOptions::setAllowReferencingUndefinedSymbols

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 623 · function

```
_MTL_INLINE void MTL::CompileOptions::setAllowReferencingUndefinedSymbols(bool allowReferencingUndefinedSymbols)
```

Границы Ctags · строки 623–626

```
625 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAllowReferencingUndefinedSymbols_), allowReferencingUndefinedSymbols)
```

<a id="sym-1842424"></a>

## MTL::CompileOptions::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 629 · function

```
_MTL_INLINE NS::UInteger MTL::CompileOptions::maxTotalThreadsPerThreadgroup() const
```

Границы Ctags · строки 629–632

```
631 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerThreadgroup))
```

<a id="sym-1842425"></a>

## MTL::CompileOptions::setMaxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 634 · function

```
_MTL_INLINE void MTL::CompileOptions::setMaxTotalThreadsPerThreadgroup(NS::UInteger maxTotalThreadsPerThreadgroup)
```

Границы Ctags · строки 634–637

```
636 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxTotalThreadsPerThreadgroup_), maxTotalThreadsPerThreadgroup)
```

<a id="sym-1842426"></a>

## MTL::CompileOptions::enableLogging

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 640 · function

```
_MTL_INLINE bool MTL::CompileOptions::enableLogging() const
```

Границы Ctags · строки 640–643

```
642 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(enableLogging))
```

<a id="sym-1842427"></a>

## MTL::CompileOptions::setEnableLogging

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 645 · function

```
_MTL_INLINE void MTL::CompileOptions::setEnableLogging(bool enableLogging)
```

Границы Ctags · строки 645–648

```
647 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setEnableLogging_), enableLogging)
```

<a id="sym-1842428"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 650 · function

```
_MTL_INLINE void MTL::Library::newFunction(const NS::String * pFunctionName,const FunctionConstantValues * pConstantValues,const std::function<void (Function * pFunction,NS::Error * pError)> & completionHandler)
```

Границы Ctags с фрагментами · строки 650–655

```
652 Объявляет — __block std::function<void(Function * pFunction, NS::Error * pError)> blockCompletionHandler = completionHandler;
654 Вызывает newFunction(pFunctionName, pConstantValues, ^(Function* pFunction, NS::Error* pError) { blockCompletionHandler(pFunction, pError); })
```

<a id="sym-1842429"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 657 · function

```
_MTL_INLINE void MTL::Library::newFunction(const FunctionDescriptor * pDescriptor,const std::function<void (Function * pFunction,NS::Error * pError)> & completionHandler)
```

Границы Ctags с фрагментами · строки 657–662

```
659 Объявляет — __block std::function<void(Function * pFunction, NS::Error * pError)> blockCompletionHandler = completionHandler;
661 Вызывает newFunction(pDescriptor, ^(Function* pFunction, NS::Error* pError) { blockCompletionHandler(pFunction, pError); })
```

<a id="sym-1842430"></a>

## MTL::Library::newIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 664 · function

```
_MTL_INLINE void MTL::Library::newIntersectionFunction(const IntersectionFunctionDescriptor * pDescriptor,const std::function<void (Function * pFunction,NS::Error * pError)> & completionHandler)
```

Границы Ctags с фрагментами · строки 664–669

```
666 Объявляет — __block std::function<void(Function * pFunction, NS::Error * pError)> blockCompletionHandler = completionHandler;
668 Вызывает newIntersectionFunction(pDescriptor, ^(Function* pFunction, NS::Error* pError) { blockCompletionHandler(pFunction, pError); })
```

<a id="sym-1842431"></a>

## MTL::Library::label

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 672 · function

```
_MTL_INLINE NS::String * MTL::Library::label() const
```

Границы Ctags · строки 672–675

```
674 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1842432"></a>

## MTL::Library::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 677 · function

```
_MTL_INLINE void MTL::Library::setLabel(const NS::String * label)
```

Границы Ctags · строки 677–680

```
679 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1842433"></a>

## MTL::Library::device

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 683 · function

```
_MTL_INLINE MTL::Device * MTL::Library::device() const
```

Границы Ctags · строки 683–686

```
685 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1842434"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 689 · function

```
_MTL_INLINE MTL::Function * MTL::Library::newFunction(const NS::String * functionName)
```

Границы Ctags · строки 689–692

```
691 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(newFunctionWithName_), functionName)
```

<a id="sym-1842435"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 695 · function

```
_MTL_INLINE MTL::Function * MTL::Library::newFunction(const NS::String * name,const MTL::FunctionConstantValues * constantValues,NS::Error ** error)
```

Границы Ctags · строки 695–698

```
697 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(newFunctionWithName_constantValues_error_), name, constantValues, error)
```

<a id="sym-1842436"></a>

## _MTL_PRIVATE_SEL

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 703 · prototype

```
Object::sendMessage<void> (this,,name,constantValues,completionHandler) _MTL_PRIVATE_SEL(newFunctionWithName_constantValues_completionHandler_)
```

[Одноимённые определения макроса](macros.md#macro-2076)

<a id="sym-1842437"></a>

## _MTL_PRIVATE_SEL

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 709 · prototype

```
Object::sendMessage<void> (this,,descriptor,completionHandler) _MTL_PRIVATE_SEL(newFunctionWithDescriptor_completionHandler_)
```

[Одноимённые определения макроса](macros.md#macro-2076)

<a id="sym-1842438"></a>

## MTL::Library::newFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 713 · function

```
_MTL_INLINE MTL::Function * MTL::Library::newFunction(const MTL::FunctionDescriptor * descriptor,NS::Error ** error)
```

Границы Ctags · строки 713–716

```
715 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(newFunctionWithDescriptor_error_), descriptor, error)
```

<a id="sym-1842439"></a>

## _MTL_PRIVATE_SEL

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 721 · prototype

```
Object::sendMessage<void> (this,,descriptor,completionHandler) _MTL_PRIVATE_SEL(newIntersectionFunctionWithDescriptor_completionHandler_)
```

[Одноимённые определения макроса](macros.md#macro-2076)

<a id="sym-1842440"></a>

## MTL::Library::newIntersectionFunction

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 725 · function

```
_MTL_INLINE MTL::Function * MTL::Library::newIntersectionFunction(const MTL::IntersectionFunctionDescriptor * descriptor,NS::Error ** error)
```

Границы Ctags · строки 725–728

```
727 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(newIntersectionFunctionWithDescriptor_error_), descriptor, error)
```

<a id="sym-1842441"></a>

## MTL::Library::functionNames

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 731 · function

```
_MTL_INLINE NS::Array * MTL::Library::functionNames() const
```

Границы Ctags · строки 731–734

```
733 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(functionNames))
```

<a id="sym-1842442"></a>

## MTL::Library::type

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 737 · function

```
_MTL_INLINE MTL::LibraryType MTL::Library::type() const
```

Границы Ctags · строки 737–740

```
739 Возвращает Object::sendMessage<MTL::LibraryType>(this, _MTL_PRIVATE_SEL(type))
```

<a id="sym-1842443"></a>

## MTL::Library::installName

Source/ThirdParty/MetalCPP/Metal/MTLLibrary.hpp, строка 743 · function

```
_MTL_INLINE NS::String * MTL::Library::installName() const
```

Границы Ctags · строки 743–746

```
745 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(installName))
```

<a id="sym-1842444"></a>

## MTL::LinkedFunctions::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 34 · prototype

```
class:LinkedFunctions * MTL::LinkedFunctions::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842455)

<a id="sym-1842445"></a>

## MTL::LinkedFunctions::init

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 36 · prototype

```
class:LinkedFunctions * MTL::LinkedFunctions::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842456)

<a id="sym-1842446"></a>

## MTL::LinkedFunctions::linkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 38 · prototype

```
class:LinkedFunctions * MTL::LinkedFunctions::linkedFunctions()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842457)

<a id="sym-1842447"></a>

## MTL::LinkedFunctions::functions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 40 · prototype

```
NS::Array * MTL::LinkedFunctions::functions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842448"></a>

## MTL::LinkedFunctions::setFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 41 · prototype

```
void MTL::LinkedFunctions::setFunctions(const NS::Array * functions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842449"></a>

## MTL::LinkedFunctions::binaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 43 · prototype

```
NS::Array * MTL::LinkedFunctions::binaryFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842450"></a>

## MTL::LinkedFunctions::setBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 44 · prototype

```
void MTL::LinkedFunctions::setBinaryFunctions(const NS::Array * binaryFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842451"></a>

## MTL::LinkedFunctions::groups

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 46 · prototype

```
NS::Dictionary * MTL::LinkedFunctions::groups() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842452"></a>

## MTL::LinkedFunctions::setGroups

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 47 · prototype

```
void MTL::LinkedFunctions::setGroups(const NS::Dictionary * groups)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842453"></a>

## MTL::LinkedFunctions::privateFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 49 · prototype

```
NS::Array * MTL::LinkedFunctions::privateFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842454"></a>

## MTL::LinkedFunctions::setPrivateFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 50 · prototype

```
void MTL::LinkedFunctions::setPrivateFunctions(const NS::Array * privateFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842455"></a>

## MTL::LinkedFunctions::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 56 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::LinkedFunctions::alloc()
```

Границы Ctags · строки 56–59

```
58 Возвращает NS::Object::alloc<MTL::LinkedFunctions>(_MTL_PRIVATE_CLS(MTLLinkedFunctions))
```

<a id="sym-1842456"></a>

## MTL::LinkedFunctions::init

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 62 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::LinkedFunctions::init()
```

Границы Ctags · строки 62–65

```
64 Возвращает NS::Object::init<MTL::LinkedFunctions>()
```

<a id="sym-1842457"></a>

## MTL::LinkedFunctions::linkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 68 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::LinkedFunctions::linkedFunctions()
```

Границы Ctags · строки 68–71

```
70 Возвращает Object::sendMessage<MTL::LinkedFunctions*>(_MTL_PRIVATE_CLS(MTLLinkedFunctions), _MTL_PRIVATE_SEL(linkedFunctions))
```

<a id="sym-1842458"></a>

## MTL::LinkedFunctions::functions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 74 · function

```
_MTL_INLINE NS::Array * MTL::LinkedFunctions::functions() const
```

Границы Ctags · строки 74–77

```
76 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(functions))
```

<a id="sym-1842459"></a>

## MTL::LinkedFunctions::setFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 79 · function

```
_MTL_INLINE void MTL::LinkedFunctions::setFunctions(const NS::Array * functions)
```

Границы Ctags · строки 79–82

```
81 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFunctions_), functions)
```

<a id="sym-1842460"></a>

## MTL::LinkedFunctions::binaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 85 · function

```
_MTL_INLINE NS::Array * MTL::LinkedFunctions::binaryFunctions() const
```

Границы Ctags · строки 85–88

```
87 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(binaryFunctions))
```

<a id="sym-1842461"></a>

## MTL::LinkedFunctions::setBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 90 · function

```
_MTL_INLINE void MTL::LinkedFunctions::setBinaryFunctions(const NS::Array * binaryFunctions)
```

Границы Ctags · строки 90–93

```
92 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBinaryFunctions_), binaryFunctions)
```

<a id="sym-1842462"></a>

## MTL::LinkedFunctions::groups

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 96 · function

```
_MTL_INLINE NS::Dictionary * MTL::LinkedFunctions::groups() const
```

Границы Ctags · строки 96–99

```
98 Возвращает Object::sendMessage<NS::Dictionary*>(this, _MTL_PRIVATE_SEL(groups))
```

<a id="sym-1842463"></a>

## MTL::LinkedFunctions::setGroups

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 101 · function

```
_MTL_INLINE void MTL::LinkedFunctions::setGroups(const NS::Dictionary * groups)
```

Границы Ctags · строки 101–104

```
103 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setGroups_), groups)
```

<a id="sym-1842464"></a>

## MTL::LinkedFunctions::privateFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 107 · function

```
_MTL_INLINE NS::Array * MTL::LinkedFunctions::privateFunctions() const
```

Границы Ctags · строки 107–110

```
109 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(privateFunctions))
```

<a id="sym-1842465"></a>

## MTL::LinkedFunctions::setPrivateFunctions

Source/ThirdParty/MetalCPP/Metal/MTLLinkedFunctions.hpp, строка 112 · function

```
_MTL_INLINE void MTL::LinkedFunctions::setPrivateFunctions(const NS::Array * privateFunctions)
```

Границы Ctags · строки 112–115

```
114 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPrivateFunctions_), privateFunctions)
```

<a id="sym-1842466"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 33 · function

```
MTL::_MTL_ENUM(NS::Integer,LogLevel)
```

AST с фрагментами · строки 33–40

```
34 Операция — LogLevelUndefined = 0, LogLevelDebug = 1, LogLevelInfo = 2, LogLevelNotice = 3, LogLevelError = 4, LogLevelFault = 5
```

<a id="sym-1842467"></a>

## MTL::LogState::addLogHandler

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 48 · prototype

```
void MTL::LogState::addLogHandler(const LogHandlerFunction & handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842468"></a>

## MTL::LogStateDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 54 · prototype

```
class:LogStateDescriptor * MTL::LogStateDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842479)

<a id="sym-1842469"></a>

## MTL::LogStateDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 56 · prototype

```
class:LogStateDescriptor * MTL::LogStateDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842480)

<a id="sym-1842470"></a>

## MTL::LogStateDescriptor::level

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 58 · prototype

```
MTL::LogLevel MTL::LogStateDescriptor::level() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842471"></a>

## MTL::LogStateDescriptor::setLevel

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 59 · prototype

```
void MTL::LogStateDescriptor::setLevel(MTL::LogLevel level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842472"></a>

## MTL::LogStateDescriptor::bufferSize

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 61 · prototype

```
NS::Integer MTL::LogStateDescriptor::bufferSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842473"></a>

## MTL::LogStateDescriptor::setBufferSize

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 62 · prototype

```
void MTL::LogStateDescriptor::setBufferSize(NS::Integer bufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842474"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 65 · prototype

```
MTL::_MTL_CONST(NS::ErrorDomain,LogStateErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1842475"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 67 · function

```
MTL::_MTL_ENUM(NS::UInteger,LogStateError)
```

AST с фрагментами · строки 67–70

```
68 Фрагмент с неоднозначным синтаксисом — LogStateErrorInvalidSize = 1, LogStateErrorInvalid = 2,
```

<a id="sym-1842476"></a>

## _MTL_PRIVATE_DEF_WEAK_CONST

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 74 · prototype

```
_MTL_PRIVATE_DEF_WEAK_CONST(NS::ErrorDomain,LogStateErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2075)

<a id="sym-1842477"></a>

## _MTL_PRIVATE_SEL

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 79 · prototype

```
Object::sendMessage<void> (this,,block) _MTL_PRIVATE_SEL(addLogHandler_)
```

[Одноимённые определения макроса](macros.md#macro-2076)

<a id="sym-1842478"></a>

## MTL::LogState::addLogHandler

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 82 · function

```
_MTL_INLINE void MTL::LogState::addLogHandler(const MTL::LogHandlerFunction & handler)
```

Границы Ctags с фрагментами · строки 82–89

```
84 Объявляет — __block LogHandlerFunction function = handler;
86 Операция — addLogHandler(^void(NS::String* subsystem, NS::String* category, MTL::LogLevel logLevel, NS::String* message)
87 Вызывает function(subsystem, category, logLevel, message)
88 Фрагмент с неоднозначным синтаксисом — )
88 Операция — ;
```

<a id="sym-1842479"></a>

## MTL::LogStateDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 92 · function

```
_MTL_INLINE MTL::LogStateDescriptor * MTL::LogStateDescriptor::alloc()
```

Границы Ctags · строки 92–95

```
94 Возвращает NS::Object::alloc<MTL::LogStateDescriptor>(_MTL_PRIVATE_CLS(MTLLogStateDescriptor))
```

<a id="sym-1842480"></a>

## MTL::LogStateDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 98 · function

```
_MTL_INLINE MTL::LogStateDescriptor * MTL::LogStateDescriptor::init()
```

Границы Ctags · строки 98–101

```
100 Возвращает NS::Object::init<MTL::LogStateDescriptor>()
```

<a id="sym-1842481"></a>

## MTL::LogStateDescriptor::level

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 104 · function

```
_MTL_INLINE MTL::LogLevel MTL::LogStateDescriptor::level() const
```

Границы Ctags · строки 104–107

```
106 Возвращает Object::sendMessage<MTL::LogLevel>(this, _MTL_PRIVATE_SEL(level))
```

<a id="sym-1842482"></a>

## MTL::LogStateDescriptor::setLevel

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 109 · function

```
_MTL_INLINE void MTL::LogStateDescriptor::setLevel(MTL::LogLevel level)
```

Границы Ctags · строки 109–112

```
111 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLevel_), level)
```

<a id="sym-1842483"></a>

## MTL::LogStateDescriptor::bufferSize

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 115 · function

```
_MTL_INLINE NS::Integer MTL::LogStateDescriptor::bufferSize() const
```

Границы Ctags · строки 115–118

```
117 Возвращает Object::sendMessage<NS::Integer>(this, _MTL_PRIVATE_SEL(bufferSize))
```

<a id="sym-1842484"></a>

## MTL::LogStateDescriptor::setBufferSize

Source/ThirdParty/MetalCPP/Metal/MTLLogState.hpp, строка 120 · function

```
_MTL_INLINE void MTL::LogStateDescriptor::setBufferSize(NS::Integer bufferSize)
```

Границы Ctags · строки 120–123

```
122 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBufferSize_), bufferSize)
```

<a id="sym-1842485"></a>

## MTL::ParallelRenderCommandEncoder::renderCommandEncoder

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 37 · prototype

```
class:RenderCommandEncoder * MTL::ParallelRenderCommandEncoder::renderCommandEncoder()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842492)

<a id="sym-1842486"></a>

## MTL::ParallelRenderCommandEncoder::setColorStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 39 · prototype

```
void MTL::ParallelRenderCommandEncoder::setColorStoreAction(MTL::StoreAction storeAction,NS::UInteger colorAttachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842487"></a>

## MTL::ParallelRenderCommandEncoder::setDepthStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 41 · prototype

```
void MTL::ParallelRenderCommandEncoder::setDepthStoreAction(MTL::StoreAction storeAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842488"></a>

## MTL::ParallelRenderCommandEncoder::setStencilStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 43 · prototype

```
void MTL::ParallelRenderCommandEncoder::setStencilStoreAction(MTL::StoreAction storeAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842489"></a>

## MTL::ParallelRenderCommandEncoder::setColorStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 45 · prototype

```
void MTL::ParallelRenderCommandEncoder::setColorStoreActionOptions(MTL::StoreActionOptions storeActionOptions,NS::UInteger colorAttachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842490"></a>

## MTL::ParallelRenderCommandEncoder::setDepthStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 47 · prototype

```
void MTL::ParallelRenderCommandEncoder::setDepthStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842491"></a>

## MTL::ParallelRenderCommandEncoder::setStencilStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 49 · prototype

```
void MTL::ParallelRenderCommandEncoder::setStencilStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842492"></a>

## MTL::ParallelRenderCommandEncoder::renderCommandEncoder

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 55 · function

```
_MTL_INLINE MTL::RenderCommandEncoder * MTL::ParallelRenderCommandEncoder::renderCommandEncoder()
```

Границы Ctags · строки 55–58

```
57 Возвращает Object::sendMessage<MTL::RenderCommandEncoder*>(this, _MTL_PRIVATE_SEL(renderCommandEncoder))
```

<a id="sym-1842493"></a>

## MTL::ParallelRenderCommandEncoder::setColorStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 61 · function

```
_MTL_INLINE void MTL::ParallelRenderCommandEncoder::setColorStoreAction(MTL::StoreAction storeAction,NS::UInteger colorAttachmentIndex)
```

Границы Ctags · строки 61–64

```
63 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setColorStoreAction_atIndex_), storeAction, colorAttachmentIndex)
```

<a id="sym-1842494"></a>

## MTL::ParallelRenderCommandEncoder::setDepthStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 67 · function

```
_MTL_INLINE void MTL::ParallelRenderCommandEncoder::setDepthStoreAction(MTL::StoreAction storeAction)
```

Границы Ctags · строки 67–70

```
69 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthStoreAction_), storeAction)
```

<a id="sym-1842495"></a>

## MTL::ParallelRenderCommandEncoder::setStencilStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 73 · function

```
_MTL_INLINE void MTL::ParallelRenderCommandEncoder::setStencilStoreAction(MTL::StoreAction storeAction)
```

Границы Ctags · строки 73–76

```
75 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilStoreAction_), storeAction)
```

<a id="sym-1842496"></a>

## MTL::ParallelRenderCommandEncoder::setColorStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 79 · function

```
_MTL_INLINE void MTL::ParallelRenderCommandEncoder::setColorStoreActionOptions(MTL::StoreActionOptions storeActionOptions,NS::UInteger colorAttachmentIndex)
```

Границы Ctags · строки 79–82

```
81 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setColorStoreActionOptions_atIndex_), storeActionOptions, colorAttachmentIndex)
```

<a id="sym-1842497"></a>

## MTL::ParallelRenderCommandEncoder::setDepthStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 85 · function

```
_MTL_INLINE void MTL::ParallelRenderCommandEncoder::setDepthStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Границы Ctags · строки 85–88

```
87 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthStoreActionOptions_), storeActionOptions)
```

<a id="sym-1842498"></a>

## MTL::ParallelRenderCommandEncoder::setStencilStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLParallelRenderCommandEncoder.hpp, строка 91 · function

```
_MTL_INLINE void MTL::ParallelRenderCommandEncoder::setStencilStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Границы Ctags · строки 91–94

```
93 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilStoreActionOptions_), storeActionOptions)
```

<a id="sym-1842499"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 33 · function

```
MTL::_MTL_ENUM(NS::UInteger,Mutability)
```

AST с фрагментами · строки 33–37

```
34 Операция — MutabilityDefault = 0, MutabilityMutable = 1, MutabilityImmutable = 2
```

<a id="sym-1842500"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 39 · function

```
MTL::_MTL_ENUM(NS::Integer,ShaderValidation)
```

AST с фрагментами · строки 39–43

```
40 Операция — ShaderValidationDefault = 0, ShaderValidationEnabled = 1, ShaderValidationDisabled = 2
```

<a id="sym-1842501"></a>

## MTL::PipelineBufferDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 48 · prototype

```
class:PipelineBufferDescriptor * MTL::PipelineBufferDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842509)

<a id="sym-1842502"></a>

## MTL::PipelineBufferDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 50 · prototype

```
class:PipelineBufferDescriptor * MTL::PipelineBufferDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842510)

<a id="sym-1842503"></a>

## MTL::PipelineBufferDescriptor::mutability

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 52 · prototype

```
MTL::Mutability MTL::PipelineBufferDescriptor::mutability() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842504"></a>

## MTL::PipelineBufferDescriptor::setMutability

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 53 · prototype

```
void MTL::PipelineBufferDescriptor::setMutability(MTL::Mutability mutability)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842505"></a>

## MTL::PipelineBufferDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 59 · prototype

```
class:PipelineBufferDescriptorArray * MTL::PipelineBufferDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842513)

<a id="sym-1842506"></a>

## MTL::PipelineBufferDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 61 · prototype

```
class:PipelineBufferDescriptorArray * MTL::PipelineBufferDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842514)

<a id="sym-1842507"></a>

## MTL::PipelineBufferDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 63 · prototype

```
class:PipelineBufferDescriptor * MTL::PipelineBufferDescriptorArray::object(NS::UInteger bufferIndex)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842515)

<a id="sym-1842508"></a>

## MTL::PipelineBufferDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 65 · prototype

```
void MTL::PipelineBufferDescriptorArray::setObject(const class PipelineBufferDescriptor * buffer,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842509"></a>

## MTL::PipelineBufferDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 71 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptor * MTL::PipelineBufferDescriptor::alloc()
```

Границы Ctags · строки 71–74

```
73 Возвращает NS::Object::alloc<MTL::PipelineBufferDescriptor>(_MTL_PRIVATE_CLS(MTLPipelineBufferDescriptor))
```

<a id="sym-1842510"></a>

## MTL::PipelineBufferDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 77 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptor * MTL::PipelineBufferDescriptor::init()
```

Границы Ctags · строки 77–80

```
79 Возвращает NS::Object::init<MTL::PipelineBufferDescriptor>()
```

<a id="sym-1842511"></a>

## MTL::PipelineBufferDescriptor::mutability

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 83 · function

```
_MTL_INLINE MTL::Mutability MTL::PipelineBufferDescriptor::mutability() const
```

Границы Ctags · строки 83–86

```
85 Возвращает Object::sendMessage<MTL::Mutability>(this, _MTL_PRIVATE_SEL(mutability))
```

<a id="sym-1842512"></a>

## MTL::PipelineBufferDescriptor::setMutability

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 88 · function

```
_MTL_INLINE void MTL::PipelineBufferDescriptor::setMutability(MTL::Mutability mutability)
```

Границы Ctags · строки 88–91

```
90 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMutability_), mutability)
```

<a id="sym-1842513"></a>

## MTL::PipelineBufferDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 94 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::PipelineBufferDescriptorArray::alloc()
```

Границы Ctags · строки 94–97

```
96 Возвращает NS::Object::alloc<MTL::PipelineBufferDescriptorArray>(_MTL_PRIVATE_CLS(MTLPipelineBufferDescriptorArray))
```

<a id="sym-1842514"></a>

## MTL::PipelineBufferDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 100 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::PipelineBufferDescriptorArray::init()
```

Границы Ctags · строки 100–103

```
102 Возвращает NS::Object::init<MTL::PipelineBufferDescriptorArray>()
```

<a id="sym-1842515"></a>

## MTL::PipelineBufferDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 106 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptor * MTL::PipelineBufferDescriptorArray::object(NS::UInteger bufferIndex)
```

Границы Ctags · строки 106–109

```
108 Возвращает Object::sendMessage<MTL::PipelineBufferDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), bufferIndex)
```

<a id="sym-1842516"></a>

## MTL::PipelineBufferDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLPipeline.hpp, строка 112 · function

```
_MTL_INLINE void MTL::PipelineBufferDescriptorArray::setObject(const MTL::PipelineBufferDescriptor * buffer,NS::UInteger bufferIndex)
```

Границы Ctags · строки 112–115

```
114 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), buffer, bufferIndex)
```

<a id="sym-1842517"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLPixelFormat.hpp, строка 31 · function

```
MTL::_MTL_ENUM(NS::UInteger,PixelFormat)
```

AST с фрагментами · строки 31–171

```
32 Операция — PixelFormatInvalid = 0, PixelFormatA8Unorm = 1, PixelFormatR8Unorm = 10, PixelFormatR8Unorm_sRGB = 11, PixelFormatR8Snorm = 12, PixelFormatR8Uint = 13, PixelFormatR8Sint = 14, PixelFormatR16Unorm = 20, PixelFormatR16Snorm = 22, PixelFormatR16Uint = 23, PixelFormatR16Sint = 24, PixelFormatR16Float = 25, PixelFormatRG8Unorm = 30, PixelFormatRG8Unorm_sRGB = 31, PixelFormatRG8Snorm = 32, PixelFormatRG8Uint = 33, PixelFormatRG8Sint = 34, PixelFormatB5G6R5Unorm = 40, PixelFormatA1BGR5Unorm = 41, PixelFormatABGR4Unorm = 42, PixelFormatBGR5A1Unorm = 43, PixelFormatR32Uint = 53, PixelFormatR32Sint = 54, PixelFormatR32Float = 55, PixelFormatRG16Unorm = 60, PixelFormatRG16Snorm = 62, PixelFormatRG16Uint = 63, PixelFormatRG16Sint = 64, PixelFormatRG16Float = 65, PixelFormatRGBA8Unorm = 70, PixelFormatRGBA8Unorm_sRGB = 71, PixelFormatRGBA8Snorm = 72, PixelFormatRGBA8Uint = 73, PixelFormatRGBA8Sint = 74, PixelFormatBGRA8Unorm = 80, PixelFormatBGRA8Unorm_sRGB = 81, PixelFormatRGB10A2Unorm = 90, PixelFormatRGB10A2Uint = 91, PixelFormatRG11B10Float = 92, PixelFormatRGB9E5Float = 93, PixelFormatBGR10A2Unorm = 94, PixelFormatBGR10_XR = 554, PixelFormatBGR10_XR_sRGB = 555, PixelFormatRG32Uint = 103, PixelFormatRG32Sint = 104, PixelFormatRG32Float = 105, PixelFormatRGBA16Unorm = 110, PixelFormatRGBA16Snorm = 112, PixelFormatRGBA16Uint = 113, PixelFormatRGBA16Sint = 114, PixelFormatRGBA16Float = 115, PixelFormatBGRA10_XR = 552, PixelFormatBGRA10_XR_sRGB = 553, PixelFormatRGBA32Uint = 123, PixelFormatRGBA32Sint = 124, PixelFormatRGBA32Float = 125, PixelFormatBC1_RGBA = 130, PixelFormatBC1_RGBA_sRGB = 131, PixelFormatBC2_RGBA = 132, PixelFormatBC2_RGBA_sRGB = 133, PixelFormatBC3_RGBA = 134, PixelFormatBC3_RGBA_sRGB = 135, PixelFormatBC4_RUnorm = 140, PixelFormatBC4_RSnorm = 141, PixelFormatBC5_RGUnorm = 142, PixelFormatBC5_RGSnorm = 143, PixelFormatBC6H_RGBFloat = 150, PixelFormatBC6H_RGBUfloat = 151, PixelFormatBC7_RGBAUnorm = 152, PixelFormatBC7_RGBAUnorm_sRGB = 153, PixelFormatPVRTC_RGB_2BPP = 160, PixelFormatPVRTC_RGB_2BPP_sRGB = 161, PixelFormatPVRTC_RGB_4BPP = 162, PixelFormatPVRTC_RGB_4BPP_sRGB = 163, PixelFormatPVRTC_RGBA_2BPP = 164, PixelFormatPVRTC_RGBA_2BPP_sRGB = 165, PixelFormatPVRTC_RGBA_4BPP = 166, PixelFormatPVRTC_RGBA_4BPP_sRGB = 167, PixelFormatEAC_R11Unorm = 170, PixelFormatEAC_R11Snorm = 172, PixelFormatEAC_RG11Unorm = 174, PixelFormatEAC_RG11Snorm = 176, PixelFormatEAC_RGBA8 = 178, PixelFormatEAC_RGBA8_sRGB = 179, PixelFormatETC2_RGB8 = 180, PixelFormatETC2_RGB8_sRGB = 181, PixelFormatETC2_RGB8A1 = 182, PixelFormatETC2_RGB8A1_sRGB = 183, PixelFormatASTC_4x4_sRGB = 186, PixelFormatASTC_5x4_sRGB = 187, PixelFormatASTC_5x5_sRGB = 188, PixelFormatASTC_6x5_sRGB = 189, PixelFormatASTC_6x6_sRGB = 190, PixelFormatASTC_8x5_sRGB = 192, PixelFormatASTC_8x6_sRGB = 193, PixelFormatASTC_8x8_sRGB = 194, PixelFormatASTC_10x5_sRGB = 195, PixelFormatASTC_10x6_sRGB = 196, PixelFormatASTC_10x8_sRGB = 197, PixelFormatASTC_10x10_sRGB = 198, PixelFormatASTC_12x10_sRGB = 199, PixelFormatASTC_12x12_sRGB = 200, PixelFormatASTC_4x4_LDR = 204, PixelFormatASTC_5x4_LDR = 205, PixelFormatASTC_5x5_LDR = 206, PixelFormatASTC_6x5_LDR = 207, PixelFormatASTC_6x6_LDR = 208, PixelFormatASTC_8x5_LDR = 210, PixelFormatASTC_8x6_LDR = 211, PixelFormatASTC_8x8_LDR = 212, PixelFormatASTC_10x5_LDR = 213, PixelFormatASTC_10x6_LDR = 214, PixelFormatASTC_10x8_LDR = 215, PixelFormatASTC_10x10_LDR = 216, PixelFormatASTC_12x10_LDR = 217, PixelFormatASTC_12x12_LDR = 218, PixelFormatASTC_4x4_HDR = 222, PixelFormatASTC_5x4_HDR = 223, PixelFormatASTC_5x5_HDR = 224, PixelFormatASTC_6x5_HDR = 225, PixelFormatASTC_6x6_HDR = 226, PixelFormatASTC_8x5_HDR = 228, PixelFormatASTC_8x6_HDR = 229, PixelFormatASTC_8x8_HDR = 230, PixelFormatASTC_10x5_HDR = 231, PixelFormatASTC_10x6_HDR = 232, PixelFormatASTC_10x8_HDR = 233, PixelFormatASTC_10x10_HDR = 234, PixelFormatASTC_12x10_HDR = 235, PixelFormatASTC_12x12_HDR = 236, PixelFormatGBGR422 = 240, PixelFormatBGRG422 = 241, PixelFormatDepth16Unorm = 250, PixelFormatDepth32Float = 252, PixelFormatStencil8 = 253, PixelFormatDepth24Unorm_Stencil8 = 255, PixelFormatDepth32Float_Stencil8 = 260, PixelFormatX32_Stencil8 = 261, PixelFormatX24_Stencil8 = 262
```

<a id="sym-1842518"></a>

## MTL::Private::LoadSymbol

Source/ThirdParty/MetalCPP/Metal/MTLPrivate.hpp, строка 66 · function

```
_Type const MTL::Private::LoadSymbol(const char * pSymbol)
```

AST · строки 66–71

```
68 Объявляет — const _Type* pAddress = static_cast<_Type*>(dlsym(RTLD_DEFAULT, pSymbol));
70 Возвращает pAddress ? *pAddress : nullptr
```

<a id="sym-1842519"></a>

## MTL::RasterizationRateSampleArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 37 · prototype

```
class:RasterizationRateSampleArray * MTL::RasterizationRateSampleArray::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842561)

<a id="sym-1842520"></a>

## MTL::RasterizationRateSampleArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 39 · prototype

```
class:RasterizationRateSampleArray * MTL::RasterizationRateSampleArray::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842562)

<a id="sym-1842521"></a>

## MTL::RasterizationRateSampleArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 41 · prototype

```
NS::Number * MTL::RasterizationRateSampleArray::object(NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842522"></a>

## MTL::RasterizationRateSampleArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 43 · prototype

```
void MTL::RasterizationRateSampleArray::setObject(const NS::Number * value,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842523"></a>

## MTL::RasterizationRateLayerDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 49 · prototype

```
class:RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842565)

<a id="sym-1842524"></a>

## MTL::RasterizationRateLayerDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 51 · prototype

```
MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerDescriptor::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842525"></a>

## MTL::RasterizationRateLayerDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 53 · prototype

```
MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerDescriptor::init(MTL::Size sampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842526"></a>

## MTL::RasterizationRateLayerDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 55 · prototype

```
MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerDescriptor::init(MTL::Size sampleCount,const float * horizontal,const float * vertical)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842527"></a>

## MTL::RasterizationRateLayerDescriptor::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 57 · prototype

```
MTL::Size MTL::RasterizationRateLayerDescriptor::sampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842528"></a>

## MTL::RasterizationRateLayerDescriptor::maxSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 59 · prototype

```
MTL::Size MTL::RasterizationRateLayerDescriptor::maxSampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842529"></a>

## MTL::RasterizationRateLayerDescriptor::horizontalSampleStorage

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 61 · prototype

```
float * MTL::RasterizationRateLayerDescriptor::horizontalSampleStorage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842530"></a>

## MTL::RasterizationRateLayerDescriptor::verticalSampleStorage

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 63 · prototype

```
float * MTL::RasterizationRateLayerDescriptor::verticalSampleStorage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842531"></a>

## MTL::RasterizationRateLayerDescriptor::horizontal

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 65 · prototype

```
class:RasterizationRateSampleArray * MTL::RasterizationRateLayerDescriptor::horizontal() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842573)

<a id="sym-1842532"></a>

## MTL::RasterizationRateLayerDescriptor::vertical

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 67 · prototype

```
class:RasterizationRateSampleArray * MTL::RasterizationRateLayerDescriptor::vertical() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842574)

<a id="sym-1842533"></a>

## MTL::RasterizationRateLayerDescriptor::setSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 69 · prototype

```
void MTL::RasterizationRateLayerDescriptor::setSampleCount(MTL::Size sampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842534"></a>

## MTL::RasterizationRateLayerArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 75 · prototype

```
class:RasterizationRateLayerArray * MTL::RasterizationRateLayerArray::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842576)

<a id="sym-1842535"></a>

## MTL::RasterizationRateLayerArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 77 · prototype

```
class:RasterizationRateLayerArray * MTL::RasterizationRateLayerArray::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842577)

<a id="sym-1842536"></a>

## MTL::RasterizationRateLayerArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 79 · prototype

```
class:RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerArray::object(NS::UInteger layerIndex)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842578)

<a id="sym-1842537"></a>

## MTL::RasterizationRateLayerArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 81 · prototype

```
void MTL::RasterizationRateLayerArray::setObject(const class RasterizationRateLayerDescriptor * layer,NS::UInteger layerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842538"></a>

## MTL::RasterizationRateMapDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 87 · prototype

```
class:RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842580)

<a id="sym-1842539"></a>

## MTL::RasterizationRateMapDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 89 · prototype

```
class:RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842581)

<a id="sym-1842540"></a>

## MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 91 · prototype

```
class:RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor(MTL::Size screenSize)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842582)

<a id="sym-1842541"></a>

## MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 93 · prototype

```
class:RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor(MTL::Size screenSize,const class RasterizationRateLayerDescriptor * layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842542"></a>

## MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 95 · prototype

```
class:RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor(MTL::Size screenSize,NS::UInteger layerCount,const class RasterizationRateLayerDescriptor * const * layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842543"></a>

## MTL::RasterizationRateMapDescriptor::layer

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 97 · prototype

```
class:RasterizationRateLayerDescriptor * MTL::RasterizationRateMapDescriptor::layer(NS::UInteger layerIndex)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842585)

<a id="sym-1842544"></a>

## MTL::RasterizationRateMapDescriptor::setLayer

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 99 · prototype

```
void MTL::RasterizationRateMapDescriptor::setLayer(const class RasterizationRateLayerDescriptor * layer,NS::UInteger layerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842545"></a>

## MTL::RasterizationRateMapDescriptor::layers

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 101 · prototype

```
class:RasterizationRateLayerArray * MTL::RasterizationRateMapDescriptor::layers() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842587)

<a id="sym-1842546"></a>

## MTL::RasterizationRateMapDescriptor::screenSize

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 103 · prototype

```
MTL::Size MTL::RasterizationRateMapDescriptor::screenSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842547"></a>

## MTL::RasterizationRateMapDescriptor::setScreenSize

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 104 · prototype

```
void MTL::RasterizationRateMapDescriptor::setScreenSize(MTL::Size screenSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842548"></a>

## MTL::RasterizationRateMapDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 106 · prototype

```
NS::String * MTL::RasterizationRateMapDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842549"></a>

## MTL::RasterizationRateMapDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 107 · prototype

```
void MTL::RasterizationRateMapDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842550"></a>

## MTL::RasterizationRateMapDescriptor::layerCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 109 · prototype

```
NS::UInteger MTL::RasterizationRateMapDescriptor::layerCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842551"></a>

## MTL::RasterizationRateMap::device

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 115 · prototype

```
class:Device * MTL::RasterizationRateMap::device() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842593)

<a id="sym-1842552"></a>

## MTL::RasterizationRateMap::label

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 117 · prototype

```
NS::String * MTL::RasterizationRateMap::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842553"></a>

## MTL::RasterizationRateMap::screenSize

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 119 · prototype

```
MTL::Size MTL::RasterizationRateMap::screenSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842554"></a>

## MTL::RasterizationRateMap::physicalGranularity

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 121 · prototype

```
MTL::Size MTL::RasterizationRateMap::physicalGranularity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842555"></a>

## MTL::RasterizationRateMap::layerCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 123 · prototype

```
NS::UInteger MTL::RasterizationRateMap::layerCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842556"></a>

## MTL::RasterizationRateMap::parameterBufferSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 125 · prototype

```
MTL::SizeAndAlign MTL::RasterizationRateMap::parameterBufferSizeAndAlign() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842557"></a>

## MTL::RasterizationRateMap::copyParameterDataToBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 127 · prototype

```
void MTL::RasterizationRateMap::copyParameterDataToBuffer(const class Buffer * buffer,NS::UInteger offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842558"></a>

## MTL::RasterizationRateMap::physicalSize

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 129 · prototype

```
MTL::Size MTL::RasterizationRateMap::physicalSize(NS::UInteger layerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842559"></a>

## MTL::RasterizationRateMap::mapScreenToPhysicalCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 131 · prototype

```
MTL::Coordinate2D MTL::RasterizationRateMap::mapScreenToPhysicalCoordinates(MTL::Coordinate2D screenCoordinates,NS::UInteger layerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842560"></a>

## MTL::RasterizationRateMap::mapPhysicalToScreenCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 133 · prototype

```
MTL::Coordinate2D MTL::RasterizationRateMap::mapPhysicalToScreenCoordinates(MTL::Coordinate2D physicalCoordinates,NS::UInteger layerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842561"></a>

## MTL::RasterizationRateSampleArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 139 · function

```
_MTL_INLINE MTL::RasterizationRateSampleArray * MTL::RasterizationRateSampleArray::alloc()
```

Границы Ctags · строки 139–142

```
141 Возвращает NS::Object::alloc<MTL::RasterizationRateSampleArray>(_MTL_PRIVATE_CLS(MTLRasterizationRateSampleArray))
```

<a id="sym-1842562"></a>

## MTL::RasterizationRateSampleArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 145 · function

```
_MTL_INLINE MTL::RasterizationRateSampleArray * MTL::RasterizationRateSampleArray::init()
```

Границы Ctags · строки 145–148

```
147 Возвращает NS::Object::init<MTL::RasterizationRateSampleArray>()
```

<a id="sym-1842563"></a>

## MTL::RasterizationRateSampleArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 151 · function

```
_MTL_INLINE NS::Number * MTL::RasterizationRateSampleArray::object(NS::UInteger index)
```

Границы Ctags · строки 151–154

```
153 Возвращает Object::sendMessage<NS::Number*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), index)
```

<a id="sym-1842564"></a>

## MTL::RasterizationRateSampleArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 157 · function

```
_MTL_INLINE void MTL::RasterizationRateSampleArray::setObject(const NS::Number * value,NS::UInteger index)
```

Границы Ctags · строки 157–160

```
159 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), value, index)
```

<a id="sym-1842565"></a>

## MTL::RasterizationRateLayerDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 163 · function

```
_MTL_INLINE MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerDescriptor::alloc()
```

Границы Ctags · строки 163–166

```
165 Возвращает NS::Object::alloc<MTL::RasterizationRateLayerDescriptor>(_MTL_PRIVATE_CLS(MTLRasterizationRateLayerDescriptor))
```

<a id="sym-1842566"></a>

## MTL::RasterizationRateLayerDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 169 · function

```
_MTL_INLINE MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerDescriptor::init()
```

Границы Ctags · строки 169–172

```
171 Возвращает NS::Object::init<MTL::RasterizationRateLayerDescriptor>()
```

<a id="sym-1842567"></a>

## MTL::RasterizationRateLayerDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 175 · function

```
_MTL_INLINE MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerDescriptor::init(MTL::Size sampleCount)
```

Границы Ctags · строки 175–178

```
177 Возвращает Object::sendMessage<MTL::RasterizationRateLayerDescriptor*>(this, _MTL_PRIVATE_SEL(initWithSampleCount_), sampleCount)
```

<a id="sym-1842568"></a>

## MTL::RasterizationRateLayerDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 181 · function

```
_MTL_INLINE MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerDescriptor::init(MTL::Size sampleCount,const float * horizontal,const float * vertical)
```

Границы Ctags · строки 181–184

```
183 Возвращает Object::sendMessage<MTL::RasterizationRateLayerDescriptor*>(this, _MTL_PRIVATE_SEL(initWithSampleCount_horizontal_vertical_), sampleCount, horizontal, vertical)
```

<a id="sym-1842569"></a>

## MTL::RasterizationRateLayerDescriptor::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 187 · function

```
_MTL_INLINE MTL::Size MTL::RasterizationRateLayerDescriptor::sampleCount() const
```

Границы Ctags · строки 187–190

```
189 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(sampleCount))
```

<a id="sym-1842570"></a>

## MTL::RasterizationRateLayerDescriptor::maxSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 193 · function

```
_MTL_INLINE MTL::Size MTL::RasterizationRateLayerDescriptor::maxSampleCount() const
```

Границы Ctags · строки 193–196

```
195 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(maxSampleCount))
```

<a id="sym-1842571"></a>

## MTL::RasterizationRateLayerDescriptor::horizontalSampleStorage

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 199 · function

```
_MTL_INLINE float * MTL::RasterizationRateLayerDescriptor::horizontalSampleStorage() const
```

Границы Ctags · строки 199–202

```
201 Возвращает Object::sendMessage<float*>(this, _MTL_PRIVATE_SEL(horizontalSampleStorage))
```

<a id="sym-1842572"></a>

## MTL::RasterizationRateLayerDescriptor::verticalSampleStorage

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 205 · function

```
_MTL_INLINE float * MTL::RasterizationRateLayerDescriptor::verticalSampleStorage() const
```

Границы Ctags · строки 205–208

```
207 Возвращает Object::sendMessage<float*>(this, _MTL_PRIVATE_SEL(verticalSampleStorage))
```

<a id="sym-1842573"></a>

## MTL::RasterizationRateLayerDescriptor::horizontal

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 211 · function

```
_MTL_INLINE MTL::RasterizationRateSampleArray * MTL::RasterizationRateLayerDescriptor::horizontal() const
```

Границы Ctags · строки 211–214

```
213 Возвращает Object::sendMessage<MTL::RasterizationRateSampleArray*>(this, _MTL_PRIVATE_SEL(horizontal))
```

<a id="sym-1842574"></a>

## MTL::RasterizationRateLayerDescriptor::vertical

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 217 · function

```
_MTL_INLINE MTL::RasterizationRateSampleArray * MTL::RasterizationRateLayerDescriptor::vertical() const
```

Границы Ctags · строки 217–220

```
219 Возвращает Object::sendMessage<MTL::RasterizationRateSampleArray*>(this, _MTL_PRIVATE_SEL(vertical))
```

<a id="sym-1842575"></a>

## MTL::RasterizationRateLayerDescriptor::setSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 223 · function

```
_MTL_INLINE void MTL::RasterizationRateLayerDescriptor::setSampleCount(MTL::Size sampleCount)
```

Границы Ctags · строки 223–226

```
225 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSampleCount_), sampleCount)
```

<a id="sym-1842576"></a>

## MTL::RasterizationRateLayerArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 229 · function

```
_MTL_INLINE MTL::RasterizationRateLayerArray * MTL::RasterizationRateLayerArray::alloc()
```

Границы Ctags · строки 229–232

```
231 Возвращает NS::Object::alloc<MTL::RasterizationRateLayerArray>(_MTL_PRIVATE_CLS(MTLRasterizationRateLayerArray))
```

<a id="sym-1842577"></a>

## MTL::RasterizationRateLayerArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 235 · function

```
_MTL_INLINE MTL::RasterizationRateLayerArray * MTL::RasterizationRateLayerArray::init()
```

Границы Ctags · строки 235–238

```
237 Возвращает NS::Object::init<MTL::RasterizationRateLayerArray>()
```

<a id="sym-1842578"></a>

## MTL::RasterizationRateLayerArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 241 · function

```
_MTL_INLINE MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateLayerArray::object(NS::UInteger layerIndex)
```

Границы Ctags · строки 241–244

```
243 Возвращает Object::sendMessage<MTL::RasterizationRateLayerDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), layerIndex)
```

<a id="sym-1842579"></a>

## MTL::RasterizationRateLayerArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 247 · function

```
_MTL_INLINE void MTL::RasterizationRateLayerArray::setObject(const MTL::RasterizationRateLayerDescriptor * layer,NS::UInteger layerIndex)
```

Границы Ctags · строки 247–250

```
249 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), layer, layerIndex)
```

<a id="sym-1842580"></a>

## MTL::RasterizationRateMapDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 253 · function

```
_MTL_INLINE MTL::RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::alloc()
```

Границы Ctags · строки 253–256

```
255 Возвращает NS::Object::alloc<MTL::RasterizationRateMapDescriptor>(_MTL_PRIVATE_CLS(MTLRasterizationRateMapDescriptor))
```

<a id="sym-1842581"></a>

## MTL::RasterizationRateMapDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 259 · function

```
_MTL_INLINE MTL::RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::init()
```

Границы Ctags · строки 259–262

```
261 Возвращает NS::Object::init<MTL::RasterizationRateMapDescriptor>()
```

<a id="sym-1842582"></a>

## MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 265 · function

```
_MTL_INLINE MTL::RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor(MTL::Size screenSize)
```

Границы Ctags · строки 265–268

```
267 Возвращает Object::sendMessage<MTL::RasterizationRateMapDescriptor*>(_MTL_PRIVATE_CLS(MTLRasterizationRateMapDescriptor), _MTL_PRIVATE_SEL(rasterizationRateMapDescriptorWithScreenSize_), screenSize)
```

<a id="sym-1842583"></a>

## MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 271 · function

```
_MTL_INLINE MTL::RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor(MTL::Size screenSize,const MTL::RasterizationRateLayerDescriptor * layer)
```

Границы Ctags · строки 271–274

```
273 Возвращает Object::sendMessage<MTL::RasterizationRateMapDescriptor*>(_MTL_PRIVATE_CLS(MTLRasterizationRateMapDescriptor), _MTL_PRIVATE_SEL(rasterizationRateMapDescriptorWithScreenSize_layer_), screenSize, layer)
```

<a id="sym-1842584"></a>

## MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 277 · function

```
_MTL_INLINE MTL::RasterizationRateMapDescriptor * MTL::RasterizationRateMapDescriptor::rasterizationRateMapDescriptor(MTL::Size screenSize,NS::UInteger layerCount,const MTL::RasterizationRateLayerDescriptor * const * layers)
```

Границы Ctags · строки 277–280

```
279 Возвращает Object::sendMessage<MTL::RasterizationRateMapDescriptor*>(_MTL_PRIVATE_CLS(MTLRasterizationRateMapDescriptor), _MTL_PRIVATE_SEL(rasterizationRateMapDescriptorWithScreenSize_layerCount_layers_), screenSize, layerCount, layers)
```

<a id="sym-1842585"></a>

## MTL::RasterizationRateMapDescriptor::layer

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 283 · function

```
_MTL_INLINE MTL::RasterizationRateLayerDescriptor * MTL::RasterizationRateMapDescriptor::layer(NS::UInteger layerIndex)
```

Границы Ctags · строки 283–286

```
285 Возвращает Object::sendMessage<MTL::RasterizationRateLayerDescriptor*>(this, _MTL_PRIVATE_SEL(layerAtIndex_), layerIndex)
```

<a id="sym-1842586"></a>

## MTL::RasterizationRateMapDescriptor::setLayer

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 289 · function

```
_MTL_INLINE void MTL::RasterizationRateMapDescriptor::setLayer(const MTL::RasterizationRateLayerDescriptor * layer,NS::UInteger layerIndex)
```

Границы Ctags · строки 289–292

```
291 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLayer_atIndex_), layer, layerIndex)
```

<a id="sym-1842587"></a>

## MTL::RasterizationRateMapDescriptor::layers

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 295 · function

```
_MTL_INLINE MTL::RasterizationRateLayerArray * MTL::RasterizationRateMapDescriptor::layers() const
```

Границы Ctags · строки 295–298

```
297 Возвращает Object::sendMessage<MTL::RasterizationRateLayerArray*>(this, _MTL_PRIVATE_SEL(layers))
```

<a id="sym-1842588"></a>

## MTL::RasterizationRateMapDescriptor::screenSize

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 301 · function

```
_MTL_INLINE MTL::Size MTL::RasterizationRateMapDescriptor::screenSize() const
```

Границы Ctags · строки 301–304

```
303 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(screenSize))
```

<a id="sym-1842589"></a>

## MTL::RasterizationRateMapDescriptor::setScreenSize

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 306 · function

```
_MTL_INLINE void MTL::RasterizationRateMapDescriptor::setScreenSize(MTL::Size screenSize)
```

Границы Ctags · строки 306–309

```
308 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setScreenSize_), screenSize)
```

<a id="sym-1842590"></a>

## MTL::RasterizationRateMapDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 312 · function

```
_MTL_INLINE NS::String * MTL::RasterizationRateMapDescriptor::label() const
```

Границы Ctags · строки 312–315

```
314 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1842591"></a>

## MTL::RasterizationRateMapDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 317 · function

```
_MTL_INLINE void MTL::RasterizationRateMapDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 317–320

```
319 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1842592"></a>

## MTL::RasterizationRateMapDescriptor::layerCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 323 · function

```
_MTL_INLINE NS::UInteger MTL::RasterizationRateMapDescriptor::layerCount() const
```

Границы Ctags · строки 323–326

```
325 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(layerCount))
```

<a id="sym-1842593"></a>

## MTL::RasterizationRateMap::device

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 329 · function

```
_MTL_INLINE MTL::Device * MTL::RasterizationRateMap::device() const
```

Границы Ctags · строки 329–332

```
331 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1842594"></a>

## MTL::RasterizationRateMap::label

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 335 · function

```
_MTL_INLINE NS::String * MTL::RasterizationRateMap::label() const
```

Границы Ctags · строки 335–338

```
337 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1842595"></a>

## MTL::RasterizationRateMap::screenSize

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 341 · function

```
_MTL_INLINE MTL::Size MTL::RasterizationRateMap::screenSize() const
```

Границы Ctags · строки 341–344

```
343 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(screenSize))
```

<a id="sym-1842596"></a>

## MTL::RasterizationRateMap::physicalGranularity

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 347 · function

```
_MTL_INLINE MTL::Size MTL::RasterizationRateMap::physicalGranularity() const
```

Границы Ctags · строки 347–350

```
349 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(physicalGranularity))
```

<a id="sym-1842597"></a>

## MTL::RasterizationRateMap::layerCount

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 353 · function

```
_MTL_INLINE NS::UInteger MTL::RasterizationRateMap::layerCount() const
```

Границы Ctags · строки 353–356

```
355 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(layerCount))
```

<a id="sym-1842598"></a>

## MTL::RasterizationRateMap::parameterBufferSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 359 · function

```
_MTL_INLINE MTL::SizeAndAlign MTL::RasterizationRateMap::parameterBufferSizeAndAlign() const
```

Границы Ctags · строки 359–362

```
361 Возвращает Object::sendMessage<MTL::SizeAndAlign>(this, _MTL_PRIVATE_SEL(parameterBufferSizeAndAlign))
```

<a id="sym-1842599"></a>

## MTL::RasterizationRateMap::copyParameterDataToBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 365 · function

```
_MTL_INLINE void MTL::RasterizationRateMap::copyParameterDataToBuffer(const MTL::Buffer * buffer,NS::UInteger offset)
```

Границы Ctags · строки 365–368

```
367 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(copyParameterDataToBuffer_offset_), buffer, offset)
```

<a id="sym-1842600"></a>

## MTL::RasterizationRateMap::physicalSize

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 371 · function

```
_MTL_INLINE MTL::Size MTL::RasterizationRateMap::physicalSize(NS::UInteger layerIndex)
```

Границы Ctags · строки 371–374

```
373 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(physicalSizeForLayer_), layerIndex)
```

<a id="sym-1842601"></a>

## MTL::RasterizationRateMap::mapScreenToPhysicalCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 377 · function

```
_MTL_INLINE MTL::Coordinate2D MTL::RasterizationRateMap::mapScreenToPhysicalCoordinates(MTL::Coordinate2D screenCoordinates,NS::UInteger layerIndex)
```

Границы Ctags · строки 377–380

```
379 Возвращает Object::sendMessage<MTL::Coordinate2D>(this, _MTL_PRIVATE_SEL(mapScreenToPhysicalCoordinates_forLayer_), screenCoordinates, layerIndex)
```

<a id="sym-1842602"></a>

## MTL::RasterizationRateMap::mapPhysicalToScreenCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLRasterizationRate.hpp, строка 383 · function

```
_MTL_INLINE MTL::Coordinate2D MTL::RasterizationRateMap::mapPhysicalToScreenCoordinates(MTL::Coordinate2D physicalCoordinates,NS::UInteger layerIndex)
```

Границы Ctags · строки 383–386

```
385 Возвращает Object::sendMessage<MTL::Coordinate2D>(this, _MTL_PRIVATE_SEL(mapPhysicalToScreenCoordinates_forLayer_), physicalCoordinates, layerIndex)
```

<a id="sym-1842603"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 37 · function

```
MTL::_MTL_ENUM(NS::UInteger,PrimitiveType)
```

AST с фрагментами · строки 37–43

```
38 Операция — PrimitiveTypePoint = 0, PrimitiveTypeLine = 1, PrimitiveTypeLineStrip = 2, PrimitiveTypeTriangle = 3, PrimitiveTypeTriangleStrip = 4
```

<a id="sym-1842604"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 45 · function

```
MTL::_MTL_ENUM(NS::UInteger,VisibilityResultMode)
```

AST с фрагментами · строки 45–49

```
46 Операция — VisibilityResultModeDisabled = 0, VisibilityResultModeBoolean = 1, VisibilityResultModeCounting = 2
```

<a id="sym-1842605"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 69 · function

```
MTL::_MTL_ENUM(NS::UInteger,CullMode)
```

AST с фрагментами · строки 69–73

```
70 Операция — CullModeNone = 0, CullModeFront = 1, CullModeBack = 2
```

<a id="sym-1842606"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 75 · function

```
MTL::_MTL_ENUM(NS::UInteger,Winding)
```

AST с фрагментами · строки 75–78

```
76 Фрагмент с неоднозначным синтаксисом — WindingClockwise = 0, WindingCounterClockwise = 1,
```

<a id="sym-1842607"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 80 · function

```
MTL::_MTL_ENUM(NS::UInteger,DepthClipMode)
```

AST с фрагментами · строки 80–83

```
81 Фрагмент с неоднозначным синтаксисом — DepthClipModeClip = 0, DepthClipModeClamp = 1,
```

<a id="sym-1842608"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 85 · function

```
MTL::_MTL_ENUM(NS::UInteger,TriangleFillMode)
```

AST с фрагментами · строки 85–88

```
86 Фрагмент с неоднозначным синтаксисом — TriangleFillModeFill = 0, TriangleFillModeLines = 1,
```

<a id="sym-1842609"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 133 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,RenderStages)
```

AST с фрагментами · строки 133–139

```
134 Операция — RenderStageVertex = 1, RenderStageFragment = 2, RenderStageTile = 4, RenderStageObject = 8, RenderStageMesh = 16
```

<a id="sym-1842610"></a>

## MTL::RenderCommandEncoder::setRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 144 · prototype

```
void MTL::RenderCommandEncoder::setRenderPipelineState(const class RenderPipelineState * pipelineState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842611"></a>

## MTL::RenderCommandEncoder::setVertexBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 146 · prototype

```
void MTL::RenderCommandEncoder::setVertexBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842612"></a>

## MTL::RenderCommandEncoder::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 148 · prototype

```
void MTL::RenderCommandEncoder::setVertexBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842613"></a>

## MTL::RenderCommandEncoder::setVertexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 150 · prototype

```
void MTL::RenderCommandEncoder::setVertexBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842614"></a>

## MTL::RenderCommandEncoder::setVertexBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 152 · prototype

```
void MTL::RenderCommandEncoder::setVertexBuffers(const class Buffer * const buffers[],const NS::UInteger offsets[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842615"></a>

## MTL::RenderCommandEncoder::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 154 · prototype

```
void MTL::RenderCommandEncoder::setVertexBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger stride,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842616"></a>

## MTL::RenderCommandEncoder::setVertexBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 156 · prototype

```
void MTL::RenderCommandEncoder::setVertexBuffers(const class Buffer * const buffers[],const NS::UInteger * offsets,const NS::UInteger * strides,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842617"></a>

## MTL::RenderCommandEncoder::setVertexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 158 · prototype

```
void MTL::RenderCommandEncoder::setVertexBufferOffset(NS::UInteger offset,NS::UInteger stride,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842618"></a>

## MTL::RenderCommandEncoder::setVertexBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 160 · prototype

```
void MTL::RenderCommandEncoder::setVertexBytes(const void * bytes,NS::UInteger length,NS::UInteger stride,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842619"></a>

## MTL::RenderCommandEncoder::setVertexTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 162 · prototype

```
void MTL::RenderCommandEncoder::setVertexTexture(const class Texture * texture,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842620"></a>

## MTL::RenderCommandEncoder::setVertexTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 164 · prototype

```
void MTL::RenderCommandEncoder::setVertexTextures(const class Texture * const textures[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842621"></a>

## MTL::RenderCommandEncoder::setVertexSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 166 · prototype

```
void MTL::RenderCommandEncoder::setVertexSamplerState(const class SamplerState * sampler,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842622"></a>

## MTL::RenderCommandEncoder::setVertexSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 168 · prototype

```
void MTL::RenderCommandEncoder::setVertexSamplerStates(const class SamplerState * const samplers[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842623"></a>

## MTL::RenderCommandEncoder::setVertexSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 170 · prototype

```
void MTL::RenderCommandEncoder::setVertexSamplerState(const class SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842624"></a>

## MTL::RenderCommandEncoder::setVertexSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 172 · prototype

```
void MTL::RenderCommandEncoder::setVertexSamplerStates(const class SamplerState * const samplers[],const float lodMinClamps[],const float lodMaxClamps[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842625"></a>

## MTL::RenderCommandEncoder::setVertexVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 174 · prototype

```
void MTL::RenderCommandEncoder::setVertexVisibleFunctionTable(const class VisibleFunctionTable * functionTable,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842626"></a>

## MTL::RenderCommandEncoder::setVertexVisibleFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 176 · prototype

```
void MTL::RenderCommandEncoder::setVertexVisibleFunctionTables(const class VisibleFunctionTable * const functionTables[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842627"></a>

## MTL::RenderCommandEncoder::setVertexIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 178 · prototype

```
void MTL::RenderCommandEncoder::setVertexIntersectionFunctionTable(const class IntersectionFunctionTable * intersectionFunctionTable,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842628"></a>

## MTL::RenderCommandEncoder::setVertexIntersectionFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 180 · prototype

```
void MTL::RenderCommandEncoder::setVertexIntersectionFunctionTables(const class IntersectionFunctionTable * const intersectionFunctionTables[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842629"></a>

## MTL::RenderCommandEncoder::setVertexAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 182 · prototype

```
void MTL::RenderCommandEncoder::setVertexAccelerationStructure(const class AccelerationStructure * accelerationStructure,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842630"></a>

## MTL::RenderCommandEncoder::setViewport

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 184 · prototype

```
void MTL::RenderCommandEncoder::setViewport(MTL::Viewport viewport)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842631"></a>

## MTL::RenderCommandEncoder::setViewports

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 186 · prototype

```
void MTL::RenderCommandEncoder::setViewports(const MTL::Viewport * viewports,NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842632"></a>

## MTL::RenderCommandEncoder::setFrontFacingWinding

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 188 · prototype

```
void MTL::RenderCommandEncoder::setFrontFacingWinding(MTL::Winding frontFacingWinding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842633"></a>

## MTL::RenderCommandEncoder::setVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 190 · prototype

```
void MTL::RenderCommandEncoder::setVertexAmplificationCount(NS::UInteger count,const MTL::VertexAmplificationViewMapping * viewMappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842634"></a>

## MTL::RenderCommandEncoder::setCullMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 192 · prototype

```
void MTL::RenderCommandEncoder::setCullMode(MTL::CullMode cullMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842635"></a>

## MTL::RenderCommandEncoder::setDepthClipMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 194 · prototype

```
void MTL::RenderCommandEncoder::setDepthClipMode(MTL::DepthClipMode depthClipMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842636"></a>

## MTL::RenderCommandEncoder::setDepthBias

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 196 · prototype

```
void MTL::RenderCommandEncoder::setDepthBias(float depthBias,float slopeScale,float clamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842637"></a>

## MTL::RenderCommandEncoder::setScissorRect

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 198 · prototype

```
void MTL::RenderCommandEncoder::setScissorRect(MTL::ScissorRect rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842638"></a>

## MTL::RenderCommandEncoder::setScissorRects

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 200 · prototype

```
void MTL::RenderCommandEncoder::setScissorRects(const MTL::ScissorRect * scissorRects,NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842639"></a>

## MTL::RenderCommandEncoder::setTriangleFillMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 202 · prototype

```
void MTL::RenderCommandEncoder::setTriangleFillMode(MTL::TriangleFillMode fillMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842640"></a>

## MTL::RenderCommandEncoder::setFragmentBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 204 · prototype

```
void MTL::RenderCommandEncoder::setFragmentBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842641"></a>

## MTL::RenderCommandEncoder::setFragmentBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 206 · prototype

```
void MTL::RenderCommandEncoder::setFragmentBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842642"></a>

## MTL::RenderCommandEncoder::setFragmentBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 208 · prototype

```
void MTL::RenderCommandEncoder::setFragmentBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842643"></a>

## MTL::RenderCommandEncoder::setFragmentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 210 · prototype

```
void MTL::RenderCommandEncoder::setFragmentBuffers(const class Buffer * const buffers[],const NS::UInteger offsets[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842644"></a>

## MTL::RenderCommandEncoder::setFragmentTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 212 · prototype

```
void MTL::RenderCommandEncoder::setFragmentTexture(const class Texture * texture,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842645"></a>

## MTL::RenderCommandEncoder::setFragmentTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 214 · prototype

```
void MTL::RenderCommandEncoder::setFragmentTextures(const class Texture * const textures[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842646"></a>

## MTL::RenderCommandEncoder::setFragmentSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 216 · prototype

```
void MTL::RenderCommandEncoder::setFragmentSamplerState(const class SamplerState * sampler,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842647"></a>

## MTL::RenderCommandEncoder::setFragmentSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 218 · prototype

```
void MTL::RenderCommandEncoder::setFragmentSamplerStates(const class SamplerState * const samplers[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842648"></a>

## MTL::RenderCommandEncoder::setFragmentSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 220 · prototype

```
void MTL::RenderCommandEncoder::setFragmentSamplerState(const class SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842649"></a>

## MTL::RenderCommandEncoder::setFragmentSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 222 · prototype

```
void MTL::RenderCommandEncoder::setFragmentSamplerStates(const class SamplerState * const samplers[],const float lodMinClamps[],const float lodMaxClamps[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842650"></a>

## MTL::RenderCommandEncoder::setFragmentVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 224 · prototype

```
void MTL::RenderCommandEncoder::setFragmentVisibleFunctionTable(const class VisibleFunctionTable * functionTable,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842651"></a>

## MTL::RenderCommandEncoder::setFragmentVisibleFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 226 · prototype

```
void MTL::RenderCommandEncoder::setFragmentVisibleFunctionTables(const class VisibleFunctionTable * const functionTables[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842652"></a>

## MTL::RenderCommandEncoder::setFragmentIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 228 · prototype

```
void MTL::RenderCommandEncoder::setFragmentIntersectionFunctionTable(const class IntersectionFunctionTable * intersectionFunctionTable,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842653"></a>

## MTL::RenderCommandEncoder::setFragmentIntersectionFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 230 · prototype

```
void MTL::RenderCommandEncoder::setFragmentIntersectionFunctionTables(const class IntersectionFunctionTable * const intersectionFunctionTables[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842654"></a>

## MTL::RenderCommandEncoder::setFragmentAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 232 · prototype

```
void MTL::RenderCommandEncoder::setFragmentAccelerationStructure(const class AccelerationStructure * accelerationStructure,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842655"></a>

## MTL::RenderCommandEncoder::setBlendColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 234 · prototype

```
void MTL::RenderCommandEncoder::setBlendColor(float red,float green,float blue,float alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842656"></a>

## MTL::RenderCommandEncoder::setDepthStencilState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 236 · prototype

```
void MTL::RenderCommandEncoder::setDepthStencilState(const class DepthStencilState * depthStencilState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842657"></a>

## MTL::RenderCommandEncoder::setStencilReferenceValue

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 238 · prototype

```
void MTL::RenderCommandEncoder::setStencilReferenceValue(uint32_t referenceValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842658"></a>

## MTL::RenderCommandEncoder::setStencilReferenceValues

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 240 · prototype

```
void MTL::RenderCommandEncoder::setStencilReferenceValues(uint32_t frontReferenceValue,uint32_t backReferenceValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842659"></a>

## MTL::RenderCommandEncoder::setVisibilityResultMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 242 · prototype

```
void MTL::RenderCommandEncoder::setVisibilityResultMode(MTL::VisibilityResultMode mode,NS::UInteger offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842660"></a>

## MTL::RenderCommandEncoder::setColorStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 244 · prototype

```
void MTL::RenderCommandEncoder::setColorStoreAction(MTL::StoreAction storeAction,NS::UInteger colorAttachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842661"></a>

## MTL::RenderCommandEncoder::setDepthStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 246 · prototype

```
void MTL::RenderCommandEncoder::setDepthStoreAction(MTL::StoreAction storeAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842662"></a>

## MTL::RenderCommandEncoder::setStencilStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 248 · prototype

```
void MTL::RenderCommandEncoder::setStencilStoreAction(MTL::StoreAction storeAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842663"></a>

## MTL::RenderCommandEncoder::setColorStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 250 · prototype

```
void MTL::RenderCommandEncoder::setColorStoreActionOptions(MTL::StoreActionOptions storeActionOptions,NS::UInteger colorAttachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842664"></a>

## MTL::RenderCommandEncoder::setDepthStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 252 · prototype

```
void MTL::RenderCommandEncoder::setDepthStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842665"></a>

## MTL::RenderCommandEncoder::setStencilStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 254 · prototype

```
void MTL::RenderCommandEncoder::setStencilStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842666"></a>

## MTL::RenderCommandEncoder::setObjectBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 256 · prototype

```
void MTL::RenderCommandEncoder::setObjectBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842667"></a>

## MTL::RenderCommandEncoder::setObjectBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 258 · prototype

```
void MTL::RenderCommandEncoder::setObjectBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842668"></a>

## MTL::RenderCommandEncoder::setObjectBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 260 · prototype

```
void MTL::RenderCommandEncoder::setObjectBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842669"></a>

## MTL::RenderCommandEncoder::setObjectBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 262 · prototype

```
void MTL::RenderCommandEncoder::setObjectBuffers(const class Buffer * const buffers[],const NS::UInteger * offsets,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842670"></a>

## MTL::RenderCommandEncoder::setObjectTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 264 · prototype

```
void MTL::RenderCommandEncoder::setObjectTexture(const class Texture * texture,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842671"></a>

## MTL::RenderCommandEncoder::setObjectTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 266 · prototype

```
void MTL::RenderCommandEncoder::setObjectTextures(const class Texture * const textures[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842672"></a>

## MTL::RenderCommandEncoder::setObjectSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 268 · prototype

```
void MTL::RenderCommandEncoder::setObjectSamplerState(const class SamplerState * sampler,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842673"></a>

## MTL::RenderCommandEncoder::setObjectSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 270 · prototype

```
void MTL::RenderCommandEncoder::setObjectSamplerStates(const class SamplerState * const samplers[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842674"></a>

## MTL::RenderCommandEncoder::setObjectSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 272 · prototype

```
void MTL::RenderCommandEncoder::setObjectSamplerState(const class SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842675"></a>

## MTL::RenderCommandEncoder::setObjectSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 274 · prototype

```
void MTL::RenderCommandEncoder::setObjectSamplerStates(const class SamplerState * const samplers[],const float * lodMinClamps,const float * lodMaxClamps,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842676"></a>

## MTL::RenderCommandEncoder::setObjectThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 276 · prototype

```
void MTL::RenderCommandEncoder::setObjectThreadgroupMemoryLength(NS::UInteger length,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842677"></a>

## MTL::RenderCommandEncoder::setMeshBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 278 · prototype

```
void MTL::RenderCommandEncoder::setMeshBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842678"></a>

## MTL::RenderCommandEncoder::setMeshBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 280 · prototype

```
void MTL::RenderCommandEncoder::setMeshBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842679"></a>

## MTL::RenderCommandEncoder::setMeshBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 282 · prototype

```
void MTL::RenderCommandEncoder::setMeshBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842680"></a>

## MTL::RenderCommandEncoder::setMeshBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 284 · prototype

```
void MTL::RenderCommandEncoder::setMeshBuffers(const class Buffer * const buffers[],const NS::UInteger * offsets,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842681"></a>

## MTL::RenderCommandEncoder::setMeshTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 286 · prototype

```
void MTL::RenderCommandEncoder::setMeshTexture(const class Texture * texture,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842682"></a>

## MTL::RenderCommandEncoder::setMeshTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 288 · prototype

```
void MTL::RenderCommandEncoder::setMeshTextures(const class Texture * const textures[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842683"></a>

## MTL::RenderCommandEncoder::setMeshSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 290 · prototype

```
void MTL::RenderCommandEncoder::setMeshSamplerState(const class SamplerState * sampler,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842684"></a>

## MTL::RenderCommandEncoder::setMeshSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 292 · prototype

```
void MTL::RenderCommandEncoder::setMeshSamplerStates(const class SamplerState * const samplers[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842685"></a>

## MTL::RenderCommandEncoder::setMeshSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 294 · prototype

```
void MTL::RenderCommandEncoder::setMeshSamplerState(const class SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842686"></a>

## MTL::RenderCommandEncoder::setMeshSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 296 · prototype

```
void MTL::RenderCommandEncoder::setMeshSamplerStates(const class SamplerState * const samplers[],const float * lodMinClamps,const float * lodMaxClamps,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842687"></a>

## MTL::RenderCommandEncoder::drawMeshThreadgroups

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 298 · prototype

```
void MTL::RenderCommandEncoder::drawMeshThreadgroups(MTL::Size threadgroupsPerGrid,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842688"></a>

## MTL::RenderCommandEncoder::drawMeshThreads

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 300 · prototype

```
void MTL::RenderCommandEncoder::drawMeshThreads(MTL::Size threadsPerGrid,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842689"></a>

## MTL::RenderCommandEncoder::drawMeshThreadgroups

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 302 · prototype

```
void MTL::RenderCommandEncoder::drawMeshThreadgroups(const class Buffer * indirectBuffer,NS::UInteger indirectBufferOffset,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842690"></a>

## MTL::RenderCommandEncoder::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 304 · prototype

```
void MTL::RenderCommandEncoder::drawPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger vertexStart,NS::UInteger vertexCount,NS::UInteger instanceCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842691"></a>

## MTL::RenderCommandEncoder::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 306 · prototype

```
void MTL::RenderCommandEncoder::drawPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger vertexStart,NS::UInteger vertexCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842692"></a>

## MTL::RenderCommandEncoder::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 308 · prototype

```
void MTL::RenderCommandEncoder::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger indexCount,MTL::IndexType indexType,const class Buffer * indexBuffer,NS::UInteger indexBufferOffset,NS::UInteger instanceCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842693"></a>

## MTL::RenderCommandEncoder::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 310 · prototype

```
void MTL::RenderCommandEncoder::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger indexCount,MTL::IndexType indexType,const class Buffer * indexBuffer,NS::UInteger indexBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842694"></a>

## MTL::RenderCommandEncoder::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 312 · prototype

```
void MTL::RenderCommandEncoder::drawPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger vertexStart,NS::UInteger vertexCount,NS::UInteger instanceCount,NS::UInteger baseInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842695"></a>

## MTL::RenderCommandEncoder::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 314 · prototype

```
void MTL::RenderCommandEncoder::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger indexCount,MTL::IndexType indexType,const class Buffer * indexBuffer,NS::UInteger indexBufferOffset,NS::UInteger instanceCount,NS::Integer baseVertex,NS::UInteger baseInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842696"></a>

## MTL::RenderCommandEncoder::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 316 · prototype

```
void MTL::RenderCommandEncoder::drawPrimitives(MTL::PrimitiveType primitiveType,const class Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842697"></a>

## MTL::RenderCommandEncoder::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 318 · prototype

```
void MTL::RenderCommandEncoder::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,MTL::IndexType indexType,const class Buffer * indexBuffer,NS::UInteger indexBufferOffset,const class Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842698"></a>

## MTL::RenderCommandEncoder::textureBarrier

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 320 · prototype

```
void MTL::RenderCommandEncoder::textureBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1842699"></a>

## MTL::RenderCommandEncoder::updateFence

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 322 · prototype

```
void MTL::RenderCommandEncoder::updateFence(const class Fence * fence,MTL::RenderStages stages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842700"></a>

## MTL::RenderCommandEncoder::waitForFence

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 324 · prototype

```
void MTL::RenderCommandEncoder::waitForFence(const class Fence * fence,MTL::RenderStages stages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842701"></a>

## MTL::RenderCommandEncoder::setTessellationFactorBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 326 · prototype

```
void MTL::RenderCommandEncoder::setTessellationFactorBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger instanceStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842702"></a>

## MTL::RenderCommandEncoder::setTessellationFactorScale

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 328 · prototype

```
void MTL::RenderCommandEncoder::setTessellationFactorScale(float scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842703"></a>

## MTL::RenderCommandEncoder::drawPatches

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 330 · prototype

```
void MTL::RenderCommandEncoder::drawPatches(NS::UInteger numberOfPatchControlPoints,NS::UInteger patchStart,NS::UInteger patchCount,const class Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,NS::UInteger instanceCount,NS::UInteger baseInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842704"></a>

## MTL::RenderCommandEncoder::drawPatches

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 332 · prototype

```
void MTL::RenderCommandEncoder::drawPatches(NS::UInteger numberOfPatchControlPoints,const class Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,const class Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842705"></a>

## MTL::RenderCommandEncoder::drawIndexedPatches

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 334 · prototype

```
void MTL::RenderCommandEncoder::drawIndexedPatches(NS::UInteger numberOfPatchControlPoints,NS::UInteger patchStart,NS::UInteger patchCount,const class Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,const class Buffer * controlPointIndexBuffer,NS::UInteger controlPointIndexBufferOffset,NS::UInteger instanceCount,NS::UInteger baseInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842706"></a>

## MTL::RenderCommandEncoder::drawIndexedPatches

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 336 · prototype

```
void MTL::RenderCommandEncoder::drawIndexedPatches(NS::UInteger numberOfPatchControlPoints,const class Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,const class Buffer * controlPointIndexBuffer,NS::UInteger controlPointIndexBufferOffset,const class Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842707"></a>

## MTL::RenderCommandEncoder::tileWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 338 · prototype

```
NS::UInteger MTL::RenderCommandEncoder::tileWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842708"></a>

## MTL::RenderCommandEncoder::tileHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 340 · prototype

```
NS::UInteger MTL::RenderCommandEncoder::tileHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842709"></a>

## MTL::RenderCommandEncoder::setTileBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 342 · prototype

```
void MTL::RenderCommandEncoder::setTileBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842710"></a>

## MTL::RenderCommandEncoder::setTileBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 344 · prototype

```
void MTL::RenderCommandEncoder::setTileBuffer(const class Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842711"></a>

## MTL::RenderCommandEncoder::setTileBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 346 · prototype

```
void MTL::RenderCommandEncoder::setTileBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842712"></a>

## MTL::RenderCommandEncoder::setTileBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 348 · prototype

```
void MTL::RenderCommandEncoder::setTileBuffers(const class Buffer * const buffers[],const NS::UInteger * offsets,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842713"></a>

## MTL::RenderCommandEncoder::setTileTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 350 · prototype

```
void MTL::RenderCommandEncoder::setTileTexture(const class Texture * texture,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842714"></a>

## MTL::RenderCommandEncoder::setTileTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 352 · prototype

```
void MTL::RenderCommandEncoder::setTileTextures(const class Texture * const textures[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842715"></a>

## MTL::RenderCommandEncoder::setTileSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 354 · prototype

```
void MTL::RenderCommandEncoder::setTileSamplerState(const class SamplerState * sampler,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842716"></a>

## MTL::RenderCommandEncoder::setTileSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 356 · prototype

```
void MTL::RenderCommandEncoder::setTileSamplerStates(const class SamplerState * const samplers[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842717"></a>

## MTL::RenderCommandEncoder::setTileSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 358 · prototype

```
void MTL::RenderCommandEncoder::setTileSamplerState(const class SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842718"></a>

## MTL::RenderCommandEncoder::setTileSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 360 · prototype

```
void MTL::RenderCommandEncoder::setTileSamplerStates(const class SamplerState * const samplers[],const float lodMinClamps[],const float lodMaxClamps[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842719"></a>

## MTL::RenderCommandEncoder::setTileVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 362 · prototype

```
void MTL::RenderCommandEncoder::setTileVisibleFunctionTable(const class VisibleFunctionTable * functionTable,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842720"></a>

## MTL::RenderCommandEncoder::setTileVisibleFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 364 · prototype

```
void MTL::RenderCommandEncoder::setTileVisibleFunctionTables(const class VisibleFunctionTable * const functionTables[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842721"></a>

## MTL::RenderCommandEncoder::setTileIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 366 · prototype

```
void MTL::RenderCommandEncoder::setTileIntersectionFunctionTable(const class IntersectionFunctionTable * intersectionFunctionTable,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842722"></a>

## MTL::RenderCommandEncoder::setTileIntersectionFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 368 · prototype

```
void MTL::RenderCommandEncoder::setTileIntersectionFunctionTables(const class IntersectionFunctionTable * const intersectionFunctionTables[],NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842723"></a>

## MTL::RenderCommandEncoder::setTileAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 370 · prototype

```
void MTL::RenderCommandEncoder::setTileAccelerationStructure(const class AccelerationStructure * accelerationStructure,NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842724"></a>

## MTL::RenderCommandEncoder::dispatchThreadsPerTile

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 372 · prototype

```
void MTL::RenderCommandEncoder::dispatchThreadsPerTile(MTL::Size threadsPerTile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842725"></a>

## MTL::RenderCommandEncoder::setThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 374 · prototype

```
void MTL::RenderCommandEncoder::setThreadgroupMemoryLength(NS::UInteger length,NS::UInteger offset,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842726"></a>

## MTL::RenderCommandEncoder::useResource

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 376 · prototype

```
void MTL::RenderCommandEncoder::useResource(const class Resource * resource,MTL::ResourceUsage usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842727"></a>

## MTL::RenderCommandEncoder::useResources

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 378 · prototype

```
void MTL::RenderCommandEncoder::useResources(const class Resource * const resources[],NS::UInteger count,MTL::ResourceUsage usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842728"></a>

## MTL::RenderCommandEncoder::useResource

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 380 · prototype

```
void MTL::RenderCommandEncoder::useResource(const class Resource * resource,MTL::ResourceUsage usage,MTL::RenderStages stages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842729"></a>

## MTL::RenderCommandEncoder::useResources

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 382 · prototype

```
void MTL::RenderCommandEncoder::useResources(const class Resource * const resources[],NS::UInteger count,MTL::ResourceUsage usage,MTL::RenderStages stages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842730"></a>

## MTL::RenderCommandEncoder::useHeap

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 384 · prototype

```
void MTL::RenderCommandEncoder::useHeap(const class Heap * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842731"></a>

## MTL::RenderCommandEncoder::useHeaps

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 386 · prototype

```
void MTL::RenderCommandEncoder::useHeaps(const class Heap * const heaps[],NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842732"></a>

## MTL::RenderCommandEncoder::useHeap

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 388 · prototype

```
void MTL::RenderCommandEncoder::useHeap(const class Heap * heap,MTL::RenderStages stages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842733"></a>

## MTL::RenderCommandEncoder::useHeaps

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 390 · prototype

```
void MTL::RenderCommandEncoder::useHeaps(const class Heap * const heaps[],NS::UInteger count,MTL::RenderStages stages)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842734"></a>

## MTL::RenderCommandEncoder::executeCommandsInBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 392 · prototype

```
void MTL::RenderCommandEncoder::executeCommandsInBuffer(const class IndirectCommandBuffer * indirectCommandBuffer,NS::Range executionRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842735"></a>

## MTL::RenderCommandEncoder::executeCommandsInBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 394 · prototype

```
void MTL::RenderCommandEncoder::executeCommandsInBuffer(const class IndirectCommandBuffer * indirectCommandbuffer,const class Buffer * indirectRangeBuffer,NS::UInteger indirectBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842736"></a>

## MTL::RenderCommandEncoder::memoryBarrier

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 396 · prototype

```
void MTL::RenderCommandEncoder::memoryBarrier(MTL::BarrierScope scope,MTL::RenderStages after,MTL::RenderStages before)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842737"></a>

## MTL::RenderCommandEncoder::memoryBarrier

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 398 · prototype

```
void MTL::RenderCommandEncoder::memoryBarrier(const class Resource * const resources[],NS::UInteger count,MTL::RenderStages after,MTL::RenderStages before)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842738"></a>

## MTL::RenderCommandEncoder::sampleCountersInBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 400 · prototype

```
void MTL::RenderCommandEncoder::sampleCountersInBuffer(const class CounterSampleBuffer * sampleBuffer,NS::UInteger sampleIndex,bool barrier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842739"></a>

## MTL::RenderCommandEncoder::setRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 406 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setRenderPipelineState(const MTL::RenderPipelineState * pipelineState)
```

Границы Ctags · строки 406–409

```
408 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRenderPipelineState_), pipelineState)
```

<a id="sym-1842740"></a>

## MTL::RenderCommandEncoder::setVertexBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 412 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Границы Ctags · строки 412–415

```
414 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBytes_length_atIndex_), bytes, length, index)
```

<a id="sym-1842741"></a>

## MTL::RenderCommandEncoder::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 418 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 418–421

```
420 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842742"></a>

## MTL::RenderCommandEncoder::setVertexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 424 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 424–427

```
426 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBufferOffset_atIndex_), offset, index)
```

<a id="sym-1842743"></a>

## MTL::RenderCommandEncoder::setVertexBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 430 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexBuffers(const MTL::Buffer * const buffers[],const NS::UInteger offsets[],NS::Range range)
```

Границы Ctags · строки 430–433

```
432 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBuffers_offsets_withRange_), buffers, offsets, range)
```

<a id="sym-1842744"></a>

## MTL::RenderCommandEncoder::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 436 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger stride,NS::UInteger index)
```

Границы Ctags · строки 436–439

```
438 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBuffer_offset_attributeStride_atIndex_), buffer, offset, stride, index)
```

<a id="sym-1842745"></a>

## MTL::RenderCommandEncoder::setVertexBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 442 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexBuffers(const MTL::Buffer * const buffers[],const NS::UInteger * offsets,const NS::UInteger * strides,NS::Range range)
```

Границы Ctags · строки 442–445

```
444 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBuffers_offsets_attributeStrides_withRange_), buffers, offsets, strides, range)
```

<a id="sym-1842746"></a>

## MTL::RenderCommandEncoder::setVertexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 448 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexBufferOffset(NS::UInteger offset,NS::UInteger stride,NS::UInteger index)
```

Границы Ctags · строки 448–451

```
450 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBufferOffset_attributeStride_atIndex_), offset, stride, index)
```

<a id="sym-1842747"></a>

## MTL::RenderCommandEncoder::setVertexBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 454 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexBytes(const void * bytes,NS::UInteger length,NS::UInteger stride,NS::UInteger index)
```

Границы Ctags · строки 454–457

```
456 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexBytes_length_attributeStride_atIndex_), bytes, length, stride, index)
```

<a id="sym-1842748"></a>

## MTL::RenderCommandEncoder::setVertexTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 460 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexTexture(const MTL::Texture * texture,NS::UInteger index)
```

Границы Ctags · строки 460–463

```
462 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexTexture_atIndex_), texture, index)
```

<a id="sym-1842749"></a>

## MTL::RenderCommandEncoder::setVertexTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 466 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexTextures(const MTL::Texture * const textures[],NS::Range range)
```

Границы Ctags · строки 466–469

```
468 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexTextures_withRange_), textures, range)
```

<a id="sym-1842750"></a>

## MTL::RenderCommandEncoder::setVertexSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 472 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexSamplerState(const MTL::SamplerState * sampler,NS::UInteger index)
```

Границы Ctags · строки 472–475

```
474 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexSamplerState_atIndex_), sampler, index)
```

<a id="sym-1842751"></a>

## MTL::RenderCommandEncoder::setVertexSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 478 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexSamplerStates(const MTL::SamplerState * const samplers[],NS::Range range)
```

Границы Ctags · строки 478–481

```
480 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexSamplerStates_withRange_), samplers, range)
```

<a id="sym-1842752"></a>

## MTL::RenderCommandEncoder::setVertexSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 484 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexSamplerState(const MTL::SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Границы Ctags · строки 484–487

```
486 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexSamplerState_lodMinClamp_lodMaxClamp_atIndex_), sampler, lodMinClamp, lodMaxClamp, index)
```

<a id="sym-1842753"></a>

## MTL::RenderCommandEncoder::setVertexSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 490 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexSamplerStates(const MTL::SamplerState * const samplers[],const float lodMinClamps[],const float lodMaxClamps[],NS::Range range)
```

Границы Ctags · строки 490–493

```
492 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexSamplerStates_lodMinClamps_lodMaxClamps_withRange_), samplers, lodMinClamps, lodMaxClamps, range)
```

<a id="sym-1842754"></a>

## MTL::RenderCommandEncoder::setVertexVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 496 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexVisibleFunctionTable(const MTL::VisibleFunctionTable * functionTable,NS::UInteger bufferIndex)
```

Границы Ctags · строки 496–499

```
498 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexVisibleFunctionTable_atBufferIndex_), functionTable, bufferIndex)
```

<a id="sym-1842755"></a>

## MTL::RenderCommandEncoder::setVertexVisibleFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 502 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexVisibleFunctionTables(const MTL::VisibleFunctionTable * const functionTables[],NS::Range range)
```

Границы Ctags · строки 502–505

```
504 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexVisibleFunctionTables_withBufferRange_), functionTables, range)
```

<a id="sym-1842756"></a>

## MTL::RenderCommandEncoder::setVertexIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 508 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexIntersectionFunctionTable(const MTL::IntersectionFunctionTable * intersectionFunctionTable,NS::UInteger bufferIndex)
```

Границы Ctags · строки 508–511

```
510 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexIntersectionFunctionTable_atBufferIndex_), intersectionFunctionTable, bufferIndex)
```

<a id="sym-1842757"></a>

## MTL::RenderCommandEncoder::setVertexIntersectionFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 514 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexIntersectionFunctionTables(const MTL::IntersectionFunctionTable * const intersectionFunctionTables[],NS::Range range)
```

Границы Ctags · строки 514–517

```
516 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexIntersectionFunctionTables_withBufferRange_), intersectionFunctionTables, range)
```

<a id="sym-1842758"></a>

## MTL::RenderCommandEncoder::setVertexAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 520 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexAccelerationStructure(const MTL::AccelerationStructure * accelerationStructure,NS::UInteger bufferIndex)
```

Границы Ctags · строки 520–523

```
522 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexAccelerationStructure_atBufferIndex_), accelerationStructure, bufferIndex)
```

<a id="sym-1842759"></a>

## MTL::RenderCommandEncoder::setViewport

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 526 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setViewport(MTL::Viewport viewport)
```

Границы Ctags · строки 526–529

```
528 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setViewport_), viewport)
```

<a id="sym-1842760"></a>

## MTL::RenderCommandEncoder::setViewports

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 532 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setViewports(const MTL::Viewport * viewports,NS::UInteger count)
```

Границы Ctags · строки 532–535

```
534 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setViewports_count_), viewports, count)
```

<a id="sym-1842761"></a>

## MTL::RenderCommandEncoder::setFrontFacingWinding

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 538 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFrontFacingWinding(MTL::Winding frontFacingWinding)
```

Границы Ctags · строки 538–541

```
540 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFrontFacingWinding_), frontFacingWinding)
```

<a id="sym-1842762"></a>

## MTL::RenderCommandEncoder::setVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 544 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVertexAmplificationCount(NS::UInteger count,const MTL::VertexAmplificationViewMapping * viewMappings)
```

Границы Ctags · строки 544–547

```
546 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexAmplificationCount_viewMappings_), count, viewMappings)
```

<a id="sym-1842763"></a>

## MTL::RenderCommandEncoder::setCullMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 550 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setCullMode(MTL::CullMode cullMode)
```

Границы Ctags · строки 550–553

```
552 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setCullMode_), cullMode)
```

<a id="sym-1842764"></a>

## MTL::RenderCommandEncoder::setDepthClipMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 556 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setDepthClipMode(MTL::DepthClipMode depthClipMode)
```

Границы Ctags · строки 556–559

```
558 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthClipMode_), depthClipMode)
```

<a id="sym-1842765"></a>

## MTL::RenderCommandEncoder::setDepthBias

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 562 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setDepthBias(float depthBias,float slopeScale,float clamp)
```

Границы Ctags · строки 562–565

```
564 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthBias_slopeScale_clamp_), depthBias, slopeScale, clamp)
```

<a id="sym-1842766"></a>

## MTL::RenderCommandEncoder::setScissorRect

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 568 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setScissorRect(MTL::ScissorRect rect)
```

Границы Ctags · строки 568–571

```
570 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setScissorRect_), rect)
```

<a id="sym-1842767"></a>

## MTL::RenderCommandEncoder::setScissorRects

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 574 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setScissorRects(const MTL::ScissorRect * scissorRects,NS::UInteger count)
```

Границы Ctags · строки 574–577

```
576 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setScissorRects_count_), scissorRects, count)
```

<a id="sym-1842768"></a>

## MTL::RenderCommandEncoder::setTriangleFillMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 580 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTriangleFillMode(MTL::TriangleFillMode fillMode)
```

Границы Ctags · строки 580–583

```
582 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTriangleFillMode_), fillMode)
```

<a id="sym-1842769"></a>

## MTL::RenderCommandEncoder::setFragmentBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 586 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Границы Ctags · строки 586–589

```
588 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentBytes_length_atIndex_), bytes, length, index)
```

<a id="sym-1842770"></a>

## MTL::RenderCommandEncoder::setFragmentBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 592 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 592–595

```
594 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842771"></a>

## MTL::RenderCommandEncoder::setFragmentBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 598 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 598–601

```
600 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentBufferOffset_atIndex_), offset, index)
```

<a id="sym-1842772"></a>

## MTL::RenderCommandEncoder::setFragmentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 604 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentBuffers(const MTL::Buffer * const buffers[],const NS::UInteger offsets[],NS::Range range)
```

Границы Ctags · строки 604–607

```
606 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentBuffers_offsets_withRange_), buffers, offsets, range)
```

<a id="sym-1842773"></a>

## MTL::RenderCommandEncoder::setFragmentTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 610 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentTexture(const MTL::Texture * texture,NS::UInteger index)
```

Границы Ctags · строки 610–613

```
612 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentTexture_atIndex_), texture, index)
```

<a id="sym-1842774"></a>

## MTL::RenderCommandEncoder::setFragmentTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 616 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentTextures(const MTL::Texture * const textures[],NS::Range range)
```

Границы Ctags · строки 616–619

```
618 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentTextures_withRange_), textures, range)
```

<a id="sym-1842775"></a>

## MTL::RenderCommandEncoder::setFragmentSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 622 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentSamplerState(const MTL::SamplerState * sampler,NS::UInteger index)
```

Границы Ctags · строки 622–625

```
624 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentSamplerState_atIndex_), sampler, index)
```

<a id="sym-1842776"></a>

## MTL::RenderCommandEncoder::setFragmentSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 628 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentSamplerStates(const MTL::SamplerState * const samplers[],NS::Range range)
```

Границы Ctags · строки 628–631

```
630 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentSamplerStates_withRange_), samplers, range)
```

<a id="sym-1842777"></a>

## MTL::RenderCommandEncoder::setFragmentSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 634 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentSamplerState(const MTL::SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Границы Ctags · строки 634–637

```
636 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentSamplerState_lodMinClamp_lodMaxClamp_atIndex_), sampler, lodMinClamp, lodMaxClamp, index)
```

<a id="sym-1842778"></a>

## MTL::RenderCommandEncoder::setFragmentSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 640 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentSamplerStates(const MTL::SamplerState * const samplers[],const float lodMinClamps[],const float lodMaxClamps[],NS::Range range)
```

Границы Ctags · строки 640–643

```
642 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentSamplerStates_lodMinClamps_lodMaxClamps_withRange_), samplers, lodMinClamps, lodMaxClamps, range)
```

<a id="sym-1842779"></a>

## MTL::RenderCommandEncoder::setFragmentVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 646 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentVisibleFunctionTable(const MTL::VisibleFunctionTable * functionTable,NS::UInteger bufferIndex)
```

Границы Ctags · строки 646–649

```
648 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentVisibleFunctionTable_atBufferIndex_), functionTable, bufferIndex)
```

<a id="sym-1842780"></a>

## MTL::RenderCommandEncoder::setFragmentVisibleFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 652 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentVisibleFunctionTables(const MTL::VisibleFunctionTable * const functionTables[],NS::Range range)
```

Границы Ctags · строки 652–655

```
654 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentVisibleFunctionTables_withBufferRange_), functionTables, range)
```

<a id="sym-1842781"></a>

## MTL::RenderCommandEncoder::setFragmentIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 658 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentIntersectionFunctionTable(const MTL::IntersectionFunctionTable * intersectionFunctionTable,NS::UInteger bufferIndex)
```

Границы Ctags · строки 658–661

```
660 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentIntersectionFunctionTable_atBufferIndex_), intersectionFunctionTable, bufferIndex)
```

<a id="sym-1842782"></a>

## MTL::RenderCommandEncoder::setFragmentIntersectionFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 664 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentIntersectionFunctionTables(const MTL::IntersectionFunctionTable * const intersectionFunctionTables[],NS::Range range)
```

Границы Ctags · строки 664–667

```
666 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentIntersectionFunctionTables_withBufferRange_), intersectionFunctionTables, range)
```

<a id="sym-1842783"></a>

## MTL::RenderCommandEncoder::setFragmentAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 670 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setFragmentAccelerationStructure(const MTL::AccelerationStructure * accelerationStructure,NS::UInteger bufferIndex)
```

Границы Ctags · строки 670–673

```
672 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentAccelerationStructure_atBufferIndex_), accelerationStructure, bufferIndex)
```

<a id="sym-1842784"></a>

## MTL::RenderCommandEncoder::setBlendColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 676 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setBlendColor(float red,float green,float blue,float alpha)
```

Границы Ctags · строки 676–679

```
678 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBlendColorRed_green_blue_alpha_), red, green, blue, alpha)
```

<a id="sym-1842785"></a>

## MTL::RenderCommandEncoder::setDepthStencilState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 682 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setDepthStencilState(const MTL::DepthStencilState * depthStencilState)
```

Границы Ctags · строки 682–685

```
684 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthStencilState_), depthStencilState)
```

<a id="sym-1842786"></a>

## MTL::RenderCommandEncoder::setStencilReferenceValue

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 688 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setStencilReferenceValue(uint32_t referenceValue)
```

Границы Ctags · строки 688–691

```
690 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilReferenceValue_), referenceValue)
```

<a id="sym-1842787"></a>

## MTL::RenderCommandEncoder::setStencilReferenceValues

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 694 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setStencilReferenceValues(uint32_t frontReferenceValue,uint32_t backReferenceValue)
```

Границы Ctags · строки 694–697

```
696 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilFrontReferenceValue_backReferenceValue_), frontReferenceValue, backReferenceValue)
```

<a id="sym-1842788"></a>

## MTL::RenderCommandEncoder::setVisibilityResultMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 700 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setVisibilityResultMode(MTL::VisibilityResultMode mode,NS::UInteger offset)
```

Границы Ctags · строки 700–703

```
702 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVisibilityResultMode_offset_), mode, offset)
```

<a id="sym-1842789"></a>

## MTL::RenderCommandEncoder::setColorStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 706 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setColorStoreAction(MTL::StoreAction storeAction,NS::UInteger colorAttachmentIndex)
```

Границы Ctags · строки 706–709

```
708 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setColorStoreAction_atIndex_), storeAction, colorAttachmentIndex)
```

<a id="sym-1842790"></a>

## MTL::RenderCommandEncoder::setDepthStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 712 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setDepthStoreAction(MTL::StoreAction storeAction)
```

Границы Ctags · строки 712–715

```
714 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthStoreAction_), storeAction)
```

<a id="sym-1842791"></a>

## MTL::RenderCommandEncoder::setStencilStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 718 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setStencilStoreAction(MTL::StoreAction storeAction)
```

Границы Ctags · строки 718–721

```
720 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilStoreAction_), storeAction)
```

<a id="sym-1842792"></a>

## MTL::RenderCommandEncoder::setColorStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 724 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setColorStoreActionOptions(MTL::StoreActionOptions storeActionOptions,NS::UInteger colorAttachmentIndex)
```

Границы Ctags · строки 724–727

```
726 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setColorStoreActionOptions_atIndex_), storeActionOptions, colorAttachmentIndex)
```

<a id="sym-1842793"></a>

## MTL::RenderCommandEncoder::setDepthStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 730 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setDepthStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Границы Ctags · строки 730–733

```
732 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthStoreActionOptions_), storeActionOptions)
```

<a id="sym-1842794"></a>

## MTL::RenderCommandEncoder::setStencilStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 736 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setStencilStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Границы Ctags · строки 736–739

```
738 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilStoreActionOptions_), storeActionOptions)
```

<a id="sym-1842795"></a>

## MTL::RenderCommandEncoder::setObjectBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 742 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Границы Ctags · строки 742–745

```
744 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectBytes_length_atIndex_), bytes, length, index)
```

<a id="sym-1842796"></a>

## MTL::RenderCommandEncoder::setObjectBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 748 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 748–751

```
750 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842797"></a>

## MTL::RenderCommandEncoder::setObjectBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 754 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 754–757

```
756 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectBufferOffset_atIndex_), offset, index)
```

<a id="sym-1842798"></a>

## MTL::RenderCommandEncoder::setObjectBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 760 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectBuffers(const MTL::Buffer * const buffers[],const NS::UInteger * offsets,NS::Range range)
```

Границы Ctags · строки 760–763

```
762 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectBuffers_offsets_withRange_), buffers, offsets, range)
```

<a id="sym-1842799"></a>

## MTL::RenderCommandEncoder::setObjectTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 766 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectTexture(const MTL::Texture * texture,NS::UInteger index)
```

Границы Ctags · строки 766–769

```
768 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectTexture_atIndex_), texture, index)
```

<a id="sym-1842800"></a>

## MTL::RenderCommandEncoder::setObjectTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 772 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectTextures(const MTL::Texture * const textures[],NS::Range range)
```

Границы Ctags · строки 772–775

```
774 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectTextures_withRange_), textures, range)
```

<a id="sym-1842801"></a>

## MTL::RenderCommandEncoder::setObjectSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 778 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectSamplerState(const MTL::SamplerState * sampler,NS::UInteger index)
```

Границы Ctags · строки 778–781

```
780 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectSamplerState_atIndex_), sampler, index)
```

<a id="sym-1842802"></a>

## MTL::RenderCommandEncoder::setObjectSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 784 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectSamplerStates(const MTL::SamplerState * const samplers[],NS::Range range)
```

Границы Ctags · строки 784–787

```
786 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectSamplerStates_withRange_), samplers, range)
```

<a id="sym-1842803"></a>

## MTL::RenderCommandEncoder::setObjectSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 790 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectSamplerState(const MTL::SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Границы Ctags · строки 790–793

```
792 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectSamplerState_lodMinClamp_lodMaxClamp_atIndex_), sampler, lodMinClamp, lodMaxClamp, index)
```

<a id="sym-1842804"></a>

## MTL::RenderCommandEncoder::setObjectSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 796 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectSamplerStates(const MTL::SamplerState * const samplers[],const float * lodMinClamps,const float * lodMaxClamps,NS::Range range)
```

Границы Ctags · строки 796–799

```
798 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectSamplerStates_lodMinClamps_lodMaxClamps_withRange_), samplers, lodMinClamps, lodMaxClamps, range)
```

<a id="sym-1842805"></a>

## MTL::RenderCommandEncoder::setObjectThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 802 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setObjectThreadgroupMemoryLength(NS::UInteger length,NS::UInteger index)
```

Границы Ctags · строки 802–805

```
804 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectThreadgroupMemoryLength_atIndex_), length, index)
```

<a id="sym-1842806"></a>

## MTL::RenderCommandEncoder::setMeshBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 808 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Границы Ctags · строки 808–811

```
810 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshBytes_length_atIndex_), bytes, length, index)
```

<a id="sym-1842807"></a>

## MTL::RenderCommandEncoder::setMeshBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 814 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 814–817

```
816 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842808"></a>

## MTL::RenderCommandEncoder::setMeshBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 820 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 820–823

```
822 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshBufferOffset_atIndex_), offset, index)
```

<a id="sym-1842809"></a>

## MTL::RenderCommandEncoder::setMeshBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 826 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshBuffers(const MTL::Buffer * const buffers[],const NS::UInteger * offsets,NS::Range range)
```

Границы Ctags · строки 826–829

```
828 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshBuffers_offsets_withRange_), buffers, offsets, range)
```

<a id="sym-1842810"></a>

## MTL::RenderCommandEncoder::setMeshTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 832 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshTexture(const MTL::Texture * texture,NS::UInteger index)
```

Границы Ctags · строки 832–835

```
834 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshTexture_atIndex_), texture, index)
```

<a id="sym-1842811"></a>

## MTL::RenderCommandEncoder::setMeshTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 838 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshTextures(const MTL::Texture * const textures[],NS::Range range)
```

Границы Ctags · строки 838–841

```
840 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshTextures_withRange_), textures, range)
```

<a id="sym-1842812"></a>

## MTL::RenderCommandEncoder::setMeshSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 844 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshSamplerState(const MTL::SamplerState * sampler,NS::UInteger index)
```

Границы Ctags · строки 844–847

```
846 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshSamplerState_atIndex_), sampler, index)
```

<a id="sym-1842813"></a>

## MTL::RenderCommandEncoder::setMeshSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 850 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshSamplerStates(const MTL::SamplerState * const samplers[],NS::Range range)
```

Границы Ctags · строки 850–853

```
852 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshSamplerStates_withRange_), samplers, range)
```

<a id="sym-1842814"></a>

## MTL::RenderCommandEncoder::setMeshSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 856 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshSamplerState(const MTL::SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Границы Ctags · строки 856–859

```
858 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshSamplerState_lodMinClamp_lodMaxClamp_atIndex_), sampler, lodMinClamp, lodMaxClamp, index)
```

<a id="sym-1842815"></a>

## MTL::RenderCommandEncoder::setMeshSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 862 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setMeshSamplerStates(const MTL::SamplerState * const samplers[],const float * lodMinClamps,const float * lodMaxClamps,NS::Range range)
```

Границы Ctags · строки 862–865

```
864 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshSamplerStates_lodMinClamps_lodMaxClamps_withRange_), samplers, lodMinClamps, lodMaxClamps, range)
```

<a id="sym-1842816"></a>

## MTL::RenderCommandEncoder::drawMeshThreadgroups

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 868 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawMeshThreadgroups(MTL::Size threadgroupsPerGrid,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Границы Ctags · строки 868–871

```
870 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawMeshThreadgroups_threadsPerObjectThreadgroup_threadsPerMeshThreadgroup_), threadgroupsPerGrid, threadsPerObjectThreadgroup, threadsPerMeshThreadgroup)
```

<a id="sym-1842817"></a>

## MTL::RenderCommandEncoder::drawMeshThreads

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 874 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawMeshThreads(MTL::Size threadsPerGrid,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Границы Ctags · строки 874–877

```
876 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawMeshThreads_threadsPerObjectThreadgroup_threadsPerMeshThreadgroup_), threadsPerGrid, threadsPerObjectThreadgroup, threadsPerMeshThreadgroup)
```

<a id="sym-1842818"></a>

## MTL::RenderCommandEncoder::drawMeshThreadgroups

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 880 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawMeshThreadgroups(const MTL::Buffer * indirectBuffer,NS::UInteger indirectBufferOffset,MTL::Size threadsPerObjectThreadgroup,MTL::Size threadsPerMeshThreadgroup)
```

Границы Ctags · строки 880–883

```
882 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawMeshThreadgroupsWithIndirectBuffer_indirectBufferOffset_threadsPerObjectThreadgroup_threadsPerMeshThreadgroup_), indirectBuffer, indirectBufferOffset, threadsPerObjectThreadgroup, threadsPerMeshThreadgroup)
```

<a id="sym-1842819"></a>

## MTL::RenderCommandEncoder::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 886 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger vertexStart,NS::UInteger vertexCount,NS::UInteger instanceCount)
```

Границы Ctags · строки 886–889

```
888 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawPrimitives_vertexStart_vertexCount_instanceCount_), primitiveType, vertexStart, vertexCount, instanceCount)
```

<a id="sym-1842820"></a>

## MTL::RenderCommandEncoder::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 892 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger vertexStart,NS::UInteger vertexCount)
```

Границы Ctags · строки 892–895

```
894 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawPrimitives_vertexStart_vertexCount_), primitiveType, vertexStart, vertexCount)
```

<a id="sym-1842821"></a>

## MTL::RenderCommandEncoder::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 898 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger indexCount,MTL::IndexType indexType,const MTL::Buffer * indexBuffer,NS::UInteger indexBufferOffset,NS::UInteger instanceCount)
```

Границы Ctags · строки 898–901

```
900 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_), primitiveType, indexCount, indexType, indexBuffer, indexBufferOffset, instanceCount)
```

<a id="sym-1842822"></a>

## MTL::RenderCommandEncoder::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 904 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger indexCount,MTL::IndexType indexType,const MTL::Buffer * indexBuffer,NS::UInteger indexBufferOffset)
```

Границы Ctags · строки 904–907

```
906 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_), primitiveType, indexCount, indexType, indexBuffer, indexBufferOffset)
```

<a id="sym-1842823"></a>

## MTL::RenderCommandEncoder::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 910 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger vertexStart,NS::UInteger vertexCount,NS::UInteger instanceCount,NS::UInteger baseInstance)
```

Границы Ctags · строки 910–913

```
912 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance_), primitiveType, vertexStart, vertexCount, instanceCount, baseInstance)
```

<a id="sym-1842824"></a>

## MTL::RenderCommandEncoder::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 916 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,NS::UInteger indexCount,MTL::IndexType indexType,const MTL::Buffer * indexBuffer,NS::UInteger indexBufferOffset,NS::UInteger instanceCount,NS::Integer baseVertex,NS::UInteger baseInstance)
```

Границы Ctags · строки 916–919

```
918 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance_), primitiveType, indexCount, indexType, indexBuffer, indexBufferOffset, instanceCount, baseVertex, baseInstance)
```

<a id="sym-1842825"></a>

## MTL::RenderCommandEncoder::drawPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 922 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawPrimitives(MTL::PrimitiveType primitiveType,const MTL::Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Границы Ctags · строки 922–925

```
924 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawPrimitives_indirectBuffer_indirectBufferOffset_), primitiveType, indirectBuffer, indirectBufferOffset)
```

<a id="sym-1842826"></a>

## MTL::RenderCommandEncoder::drawIndexedPrimitives

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 928 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawIndexedPrimitives(MTL::PrimitiveType primitiveType,MTL::IndexType indexType,const MTL::Buffer * indexBuffer,NS::UInteger indexBufferOffset,const MTL::Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Границы Ctags · строки 928–931

```
930 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawIndexedPrimitives_indexType_indexBuffer_indexBufferOffset_indirectBuffer_indirectBufferOffset_), primitiveType, indexType, indexBuffer, indexBufferOffset, indirectBuffer, indirectBufferOffset)
```

<a id="sym-1842827"></a>

## MTL::RenderCommandEncoder::textureBarrier

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 934 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::textureBarrier()
```

Границы Ctags · строки 934–937

```
936 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(textureBarrier))
```

<a id="sym-1842828"></a>

## MTL::RenderCommandEncoder::updateFence

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 940 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::updateFence(const MTL::Fence * fence,MTL::RenderStages stages)
```

Границы Ctags · строки 940–943

```
942 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(updateFence_afterStages_), fence, stages)
```

<a id="sym-1842829"></a>

## MTL::RenderCommandEncoder::waitForFence

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 946 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::waitForFence(const MTL::Fence * fence,MTL::RenderStages stages)
```

Границы Ctags · строки 946–949

```
948 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(waitForFence_beforeStages_), fence, stages)
```

<a id="sym-1842830"></a>

## MTL::RenderCommandEncoder::setTessellationFactorBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 952 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTessellationFactorBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger instanceStride)
```

Границы Ctags · строки 952–955

```
954 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTessellationFactorBuffer_offset_instanceStride_), buffer, offset, instanceStride)
```

<a id="sym-1842831"></a>

## MTL::RenderCommandEncoder::setTessellationFactorScale

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 958 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTessellationFactorScale(float scale)
```

Границы Ctags · строки 958–961

```
960 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTessellationFactorScale_), scale)
```

<a id="sym-1842832"></a>

## MTL::RenderCommandEncoder::drawPatches

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 964 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawPatches(NS::UInteger numberOfPatchControlPoints,NS::UInteger patchStart,NS::UInteger patchCount,const MTL::Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,NS::UInteger instanceCount,NS::UInteger baseInstance)
```

Границы Ctags · строки 964–967

```
966 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawPatches_patchStart_patchCount_patchIndexBuffer_patchIndexBufferOffset_instanceCount_baseInstance_), numberOfPatchControlPoints, patchStart, patchCount, patchIndexBuffer, patchIndexBufferOffset, instanceCount, baseInstance)
```

<a id="sym-1842833"></a>

## MTL::RenderCommandEncoder::drawPatches

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 970 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawPatches(NS::UInteger numberOfPatchControlPoints,const MTL::Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,const MTL::Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Границы Ctags · строки 970–973

```
972 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawPatches_patchIndexBuffer_patchIndexBufferOffset_indirectBuffer_indirectBufferOffset_), numberOfPatchControlPoints, patchIndexBuffer, patchIndexBufferOffset, indirectBuffer, indirectBufferOffset)
```

<a id="sym-1842834"></a>

## MTL::RenderCommandEncoder::drawIndexedPatches

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 976 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawIndexedPatches(NS::UInteger numberOfPatchControlPoints,NS::UInteger patchStart,NS::UInteger patchCount,const MTL::Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,const MTL::Buffer * controlPointIndexBuffer,NS::UInteger controlPointIndexBufferOffset,NS::UInteger instanceCount,NS::UInteger baseInstance)
```

Границы Ctags · строки 976–979

```
978 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawIndexedPatches_patchStart_patchCount_patchIndexBuffer_patchIndexBufferOffset_controlPointIndexBuffer_controlPointIndexBufferOffset_instanceCount_baseInstance_), numberOfPatchControlPoints, patchStart, patchCount, patchIndexBuffer, patchIndexBufferOffset, controlPointIndexBuffer, controlPointIndexBufferOffset, instanceCount, baseInstance)
```

<a id="sym-1842835"></a>

## MTL::RenderCommandEncoder::drawIndexedPatches

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 982 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::drawIndexedPatches(NS::UInteger numberOfPatchControlPoints,const MTL::Buffer * patchIndexBuffer,NS::UInteger patchIndexBufferOffset,const MTL::Buffer * controlPointIndexBuffer,NS::UInteger controlPointIndexBufferOffset,const MTL::Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Границы Ctags · строки 982–985

```
984 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(drawIndexedPatches_patchIndexBuffer_patchIndexBufferOffset_controlPointIndexBuffer_controlPointIndexBufferOffset_indirectBuffer_indirectBufferOffset_), numberOfPatchControlPoints, patchIndexBuffer, patchIndexBufferOffset, controlPointIndexBuffer, controlPointIndexBufferOffset, indirectBuffer, indirectBufferOffset)
```

<a id="sym-1842836"></a>

## MTL::RenderCommandEncoder::tileWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 988 · function

```
_MTL_INLINE NS::UInteger MTL::RenderCommandEncoder::tileWidth() const
```

Границы Ctags · строки 988–991

```
990 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(tileWidth))
```

<a id="sym-1842837"></a>

## MTL::RenderCommandEncoder::tileHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 994 · function

```
_MTL_INLINE NS::UInteger MTL::RenderCommandEncoder::tileHeight() const
```

Границы Ctags · строки 994–997

```
996 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(tileHeight))
```

<a id="sym-1842838"></a>

## MTL::RenderCommandEncoder::setTileBytes

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1000 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileBytes(const void * bytes,NS::UInteger length,NS::UInteger index)
```

Границы Ctags · строки 1000–1003

```
1002 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileBytes_length_atIndex_), bytes, length, index)
```

<a id="sym-1842839"></a>

## MTL::RenderCommandEncoder::setTileBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1006 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileBuffer(const MTL::Buffer * buffer,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 1006–1009

```
1008 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileBuffer_offset_atIndex_), buffer, offset, index)
```

<a id="sym-1842840"></a>

## MTL::RenderCommandEncoder::setTileBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1012 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileBufferOffset(NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 1012–1015

```
1014 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileBufferOffset_atIndex_), offset, index)
```

<a id="sym-1842841"></a>

## MTL::RenderCommandEncoder::setTileBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1018 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileBuffers(const MTL::Buffer * const buffers[],const NS::UInteger * offsets,NS::Range range)
```

Границы Ctags · строки 1018–1021

```
1020 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileBuffers_offsets_withRange_), buffers, offsets, range)
```

<a id="sym-1842842"></a>

## MTL::RenderCommandEncoder::setTileTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1024 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileTexture(const MTL::Texture * texture,NS::UInteger index)
```

Границы Ctags · строки 1024–1027

```
1026 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileTexture_atIndex_), texture, index)
```

<a id="sym-1842843"></a>

## MTL::RenderCommandEncoder::setTileTextures

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1030 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileTextures(const MTL::Texture * const textures[],NS::Range range)
```

Границы Ctags · строки 1030–1033

```
1032 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileTextures_withRange_), textures, range)
```

<a id="sym-1842844"></a>

## MTL::RenderCommandEncoder::setTileSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1036 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileSamplerState(const MTL::SamplerState * sampler,NS::UInteger index)
```

Границы Ctags · строки 1036–1039

```
1038 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileSamplerState_atIndex_), sampler, index)
```

<a id="sym-1842845"></a>

## MTL::RenderCommandEncoder::setTileSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1042 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileSamplerStates(const MTL::SamplerState * const samplers[],NS::Range range)
```

Границы Ctags · строки 1042–1045

```
1044 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileSamplerStates_withRange_), samplers, range)
```

<a id="sym-1842846"></a>

## MTL::RenderCommandEncoder::setTileSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1048 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileSamplerState(const MTL::SamplerState * sampler,float lodMinClamp,float lodMaxClamp,NS::UInteger index)
```

Границы Ctags · строки 1048–1051

```
1050 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileSamplerState_lodMinClamp_lodMaxClamp_atIndex_), sampler, lodMinClamp, lodMaxClamp, index)
```

<a id="sym-1842847"></a>

## MTL::RenderCommandEncoder::setTileSamplerStates

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1054 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileSamplerStates(const MTL::SamplerState * const samplers[],const float lodMinClamps[],const float lodMaxClamps[],NS::Range range)
```

Границы Ctags · строки 1054–1057

```
1056 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileSamplerStates_lodMinClamps_lodMaxClamps_withRange_), samplers, lodMinClamps, lodMaxClamps, range)
```

<a id="sym-1842848"></a>

## MTL::RenderCommandEncoder::setTileVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1060 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileVisibleFunctionTable(const MTL::VisibleFunctionTable * functionTable,NS::UInteger bufferIndex)
```

Границы Ctags · строки 1060–1063

```
1062 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileVisibleFunctionTable_atBufferIndex_), functionTable, bufferIndex)
```

<a id="sym-1842849"></a>

## MTL::RenderCommandEncoder::setTileVisibleFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1066 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileVisibleFunctionTables(const MTL::VisibleFunctionTable * const functionTables[],NS::Range range)
```

Границы Ctags · строки 1066–1069

```
1068 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileVisibleFunctionTables_withBufferRange_), functionTables, range)
```

<a id="sym-1842850"></a>

## MTL::RenderCommandEncoder::setTileIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1072 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileIntersectionFunctionTable(const MTL::IntersectionFunctionTable * intersectionFunctionTable,NS::UInteger bufferIndex)
```

Границы Ctags · строки 1072–1075

```
1074 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileIntersectionFunctionTable_atBufferIndex_), intersectionFunctionTable, bufferIndex)
```

<a id="sym-1842851"></a>

## MTL::RenderCommandEncoder::setTileIntersectionFunctionTables

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1078 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileIntersectionFunctionTables(const MTL::IntersectionFunctionTable * const intersectionFunctionTables[],NS::Range range)
```

Границы Ctags · строки 1078–1081

```
1080 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileIntersectionFunctionTables_withBufferRange_), intersectionFunctionTables, range)
```

<a id="sym-1842852"></a>

## MTL::RenderCommandEncoder::setTileAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1084 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setTileAccelerationStructure(const MTL::AccelerationStructure * accelerationStructure,NS::UInteger bufferIndex)
```

Границы Ctags · строки 1084–1087

```
1086 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileAccelerationStructure_atBufferIndex_), accelerationStructure, bufferIndex)
```

<a id="sym-1842853"></a>

## MTL::RenderCommandEncoder::dispatchThreadsPerTile

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1090 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::dispatchThreadsPerTile(MTL::Size threadsPerTile)
```

Границы Ctags · строки 1090–1093

```
1092 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(dispatchThreadsPerTile_), threadsPerTile)
```

<a id="sym-1842854"></a>

## MTL::RenderCommandEncoder::setThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1096 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::setThreadgroupMemoryLength(NS::UInteger length,NS::UInteger offset,NS::UInteger index)
```

Границы Ctags · строки 1096–1099

```
1098 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setThreadgroupMemoryLength_offset_atIndex_), length, offset, index)
```

<a id="sym-1842855"></a>

## MTL::RenderCommandEncoder::useResource

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1102 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::useResource(const MTL::Resource * resource,MTL::ResourceUsage usage)
```

Границы Ctags · строки 1102–1105

```
1104 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(useResource_usage_), resource, usage)
```

<a id="sym-1842856"></a>

## MTL::RenderCommandEncoder::useResources

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1108 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::useResources(const MTL::Resource * const resources[],NS::UInteger count,MTL::ResourceUsage usage)
```

Границы Ctags · строки 1108–1111

```
1110 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(useResources_count_usage_), resources, count, usage)
```

<a id="sym-1842857"></a>

## MTL::RenderCommandEncoder::useResource

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1114 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::useResource(const MTL::Resource * resource,MTL::ResourceUsage usage,MTL::RenderStages stages)
```

Границы Ctags · строки 1114–1117

```
1116 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(useResource_usage_stages_), resource, usage, stages)
```

<a id="sym-1842858"></a>

## MTL::RenderCommandEncoder::useResources

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1120 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::useResources(const MTL::Resource * const resources[],NS::UInteger count,MTL::ResourceUsage usage,MTL::RenderStages stages)
```

Границы Ctags · строки 1120–1123

```
1122 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(useResources_count_usage_stages_), resources, count, usage, stages)
```

<a id="sym-1842859"></a>

## MTL::RenderCommandEncoder::useHeap

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1126 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::useHeap(const MTL::Heap * heap)
```

Границы Ctags · строки 1126–1129

```
1128 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(useHeap_), heap)
```

<a id="sym-1842860"></a>

## MTL::RenderCommandEncoder::useHeaps

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1132 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::useHeaps(const MTL::Heap * const heaps[],NS::UInteger count)
```

Границы Ctags · строки 1132–1135

```
1134 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(useHeaps_count_), heaps, count)
```

<a id="sym-1842861"></a>

## MTL::RenderCommandEncoder::useHeap

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1138 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::useHeap(const MTL::Heap * heap,MTL::RenderStages stages)
```

Границы Ctags · строки 1138–1141

```
1140 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(useHeap_stages_), heap, stages)
```

<a id="sym-1842862"></a>

## MTL::RenderCommandEncoder::useHeaps

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1144 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::useHeaps(const MTL::Heap * const heaps[],NS::UInteger count,MTL::RenderStages stages)
```

Границы Ctags · строки 1144–1147

```
1146 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(useHeaps_count_stages_), heaps, count, stages)
```

<a id="sym-1842863"></a>

## MTL::RenderCommandEncoder::executeCommandsInBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1150 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::executeCommandsInBuffer(const MTL::IndirectCommandBuffer * indirectCommandBuffer,NS::Range executionRange)
```

Границы Ctags · строки 1150–1153

```
1152 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(executeCommandsInBuffer_withRange_), indirectCommandBuffer, executionRange)
```

<a id="sym-1842864"></a>

## MTL::RenderCommandEncoder::executeCommandsInBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1156 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::executeCommandsInBuffer(const MTL::IndirectCommandBuffer * indirectCommandbuffer,const MTL::Buffer * indirectRangeBuffer,NS::UInteger indirectBufferOffset)
```

Границы Ctags · строки 1156–1159

```
1158 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(executeCommandsInBuffer_indirectBuffer_indirectBufferOffset_), indirectCommandbuffer, indirectRangeBuffer, indirectBufferOffset)
```

<a id="sym-1842865"></a>

## MTL::RenderCommandEncoder::memoryBarrier

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1162 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::memoryBarrier(MTL::BarrierScope scope,MTL::RenderStages after,MTL::RenderStages before)
```

Границы Ctags · строки 1162–1165

```
1164 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(memoryBarrierWithScope_afterStages_beforeStages_), scope, after, before)
```

<a id="sym-1842866"></a>

## MTL::RenderCommandEncoder::memoryBarrier

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1168 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::memoryBarrier(const MTL::Resource * const resources[],NS::UInteger count,MTL::RenderStages after,MTL::RenderStages before)
```

Границы Ctags · строки 1168–1171

```
1170 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(memoryBarrierWithResources_count_afterStages_beforeStages_), resources, count, after, before)
```

<a id="sym-1842867"></a>

## MTL::RenderCommandEncoder::sampleCountersInBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderCommandEncoder.hpp, строка 1174 · function

```
_MTL_INLINE void MTL::RenderCommandEncoder::sampleCountersInBuffer(const MTL::CounterSampleBuffer * sampleBuffer,NS::UInteger sampleIndex,bool barrier)
```

Границы Ctags · строки 1174–1177

```
1176 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(sampleCountersInBuffer_atSampleIndex_withBarrier_), sampleBuffer, sampleIndex, barrier)
```

<a id="sym-1842868"></a>

## MTL::ClearColor::Make

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 36 · prototype

```
ClearColor MTL::ClearColor::Make(double red,double green,double blue,double alpha)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842967)

<a id="sym-1842869"></a>

## MTL::ClearColor::ClearColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 38 · prototype

```
MTL::ClearColor::ClearColor()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1842870"></a>

## MTL::ClearColor::ClearColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 40 · prototype

```
MTL::ClearColor::ClearColor(double red,double green,double blue,double alpha)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 265](symbols-1843.md#sym-1842967)

<a id="sym-1842871"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 48 · function

```
MTL::_MTL_ENUM(NS::UInteger,LoadAction)
```

AST с фрагментами · строки 48–52

```
49 Операция — LoadActionDontCare = 0, LoadActionLoad = 1, LoadActionClear = 2
```

<a id="sym-1842872"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 54 · function

```
MTL::_MTL_ENUM(NS::UInteger,StoreAction)
```

AST с фрагментами · строки 54–61

```
55 Операция — StoreActionDontCare = 0, StoreActionStore = 1, StoreActionMultisampleResolve = 2, StoreActionStoreAndMultisampleResolve = 3, StoreActionUnknown = 4, StoreActionCustomSampleDepthStore = 5
```

<a id="sym-1842873"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 63 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,StoreActionOptions)
```

AST с фрагментами · строки 63–67

```
64 Операция — StoreActionOptionNone = 0, StoreActionOptionCustomSamplePositions = 1, StoreActionOptionValidMask = 1
```

<a id="sym-1842874"></a>

## MTL::RenderPassAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 72 · prototype

```
class:RenderPassAttachmentDescriptor * MTL::RenderPassAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842969)

<a id="sym-1842875"></a>

## MTL::RenderPassAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 74 · prototype

```
class:RenderPassAttachmentDescriptor * MTL::RenderPassAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842970)

<a id="sym-1842876"></a>

## MTL::RenderPassAttachmentDescriptor::texture

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 76 · prototype

```
class:Texture * MTL::RenderPassAttachmentDescriptor::texture() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842971)

<a id="sym-1842877"></a>

## MTL::RenderPassAttachmentDescriptor::setTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 77 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setTexture(const class Texture * texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842878"></a>

## MTL::RenderPassAttachmentDescriptor::level

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 79 · prototype

```
NS::UInteger MTL::RenderPassAttachmentDescriptor::level() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842879"></a>

## MTL::RenderPassAttachmentDescriptor::setLevel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 80 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setLevel(NS::UInteger level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842880"></a>

## MTL::RenderPassAttachmentDescriptor::slice

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 82 · prototype

```
NS::UInteger MTL::RenderPassAttachmentDescriptor::slice() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842881"></a>

## MTL::RenderPassAttachmentDescriptor::setSlice

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 83 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setSlice(NS::UInteger slice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842882"></a>

## MTL::RenderPassAttachmentDescriptor::depthPlane

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 85 · prototype

```
NS::UInteger MTL::RenderPassAttachmentDescriptor::depthPlane() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842883"></a>

## MTL::RenderPassAttachmentDescriptor::setDepthPlane

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 86 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setDepthPlane(NS::UInteger depthPlane)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842884"></a>

## MTL::RenderPassAttachmentDescriptor::resolveTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 88 · prototype

```
class:Texture * MTL::RenderPassAttachmentDescriptor::resolveTexture() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842979)

<a id="sym-1842885"></a>

## MTL::RenderPassAttachmentDescriptor::setResolveTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 89 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setResolveTexture(const class Texture * resolveTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842886"></a>

## MTL::RenderPassAttachmentDescriptor::resolveLevel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 91 · prototype

```
NS::UInteger MTL::RenderPassAttachmentDescriptor::resolveLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842887"></a>

## MTL::RenderPassAttachmentDescriptor::setResolveLevel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 92 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setResolveLevel(NS::UInteger resolveLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842888"></a>

## MTL::RenderPassAttachmentDescriptor::resolveSlice

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 94 · prototype

```
NS::UInteger MTL::RenderPassAttachmentDescriptor::resolveSlice() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842889"></a>

## MTL::RenderPassAttachmentDescriptor::setResolveSlice

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 95 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setResolveSlice(NS::UInteger resolveSlice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842890"></a>

## MTL::RenderPassAttachmentDescriptor::resolveDepthPlane

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 97 · prototype

```
NS::UInteger MTL::RenderPassAttachmentDescriptor::resolveDepthPlane() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842891"></a>

## MTL::RenderPassAttachmentDescriptor::setResolveDepthPlane

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 98 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setResolveDepthPlane(NS::UInteger resolveDepthPlane)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842892"></a>

## MTL::RenderPassAttachmentDescriptor::loadAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 100 · prototype

```
MTL::LoadAction MTL::RenderPassAttachmentDescriptor::loadAction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842893"></a>

## MTL::RenderPassAttachmentDescriptor::setLoadAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 101 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setLoadAction(MTL::LoadAction loadAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842894"></a>

## MTL::RenderPassAttachmentDescriptor::storeAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 103 · prototype

```
MTL::StoreAction MTL::RenderPassAttachmentDescriptor::storeAction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842895"></a>

## MTL::RenderPassAttachmentDescriptor::setStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 104 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setStoreAction(MTL::StoreAction storeAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842896"></a>

## MTL::RenderPassAttachmentDescriptor::storeActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 106 · prototype

```
MTL::StoreActionOptions MTL::RenderPassAttachmentDescriptor::storeActionOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842897"></a>

## MTL::RenderPassAttachmentDescriptor::setStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 107 · prototype

```
void MTL::RenderPassAttachmentDescriptor::setStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842898"></a>

## MTL::RenderPassColorAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 113 · prototype

```
class:RenderPassColorAttachmentDescriptor * MTL::RenderPassColorAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842993)

<a id="sym-1842899"></a>

## MTL::RenderPassColorAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 115 · prototype

```
class:RenderPassColorAttachmentDescriptor * MTL::RenderPassColorAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842994)

<a id="sym-1842900"></a>

## MTL::RenderPassColorAttachmentDescriptor::clearColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 117 · prototype

```
MTL::ClearColor MTL::RenderPassColorAttachmentDescriptor::clearColor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842901"></a>

## MTL::RenderPassColorAttachmentDescriptor::setClearColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 118 · prototype

```
void MTL::RenderPassColorAttachmentDescriptor::setClearColor(MTL::ClearColor clearColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842902"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 121 · function

```
MTL::_MTL_ENUM(NS::UInteger,MultisampleDepthResolveFilter)
```

AST с фрагментами · строки 121–125

```
122 Операция — MultisampleDepthResolveFilterSample0 = 0, MultisampleDepthResolveFilterMin = 1, MultisampleDepthResolveFilterMax = 2
```

<a id="sym-1842903"></a>

## MTL::RenderPassDepthAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 130 · prototype

```
class:RenderPassDepthAttachmentDescriptor * MTL::RenderPassDepthAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842997)

<a id="sym-1842904"></a>

## MTL::RenderPassDepthAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 132 · prototype

```
class:RenderPassDepthAttachmentDescriptor * MTL::RenderPassDepthAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1843.md#sym-1842998)

<a id="sym-1842905"></a>

## MTL::RenderPassDepthAttachmentDescriptor::clearDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 134 · prototype

```
double MTL::RenderPassDepthAttachmentDescriptor::clearDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842906"></a>

## MTL::RenderPassDepthAttachmentDescriptor::setClearDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 135 · prototype

```
void MTL::RenderPassDepthAttachmentDescriptor::setClearDepth(double clearDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842907"></a>

## MTL::RenderPassDepthAttachmentDescriptor::depthResolveFilter

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 137 · prototype

```
MTL::MultisampleDepthResolveFilter MTL::RenderPassDepthAttachmentDescriptor::depthResolveFilter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842908"></a>

## MTL::RenderPassDepthAttachmentDescriptor::setDepthResolveFilter

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 138 · prototype

```
void MTL::RenderPassDepthAttachmentDescriptor::setDepthResolveFilter(MTL::MultisampleDepthResolveFilter depthResolveFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842909"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 141 · function

```
MTL::_MTL_ENUM(NS::UInteger,MultisampleStencilResolveFilter)
```

AST с фрагментами · строки 141–144

```
142 Фрагмент с неоднозначным синтаксисом — MultisampleStencilResolveFilterSample0 = 0, MultisampleStencilResolveFilterDepthResolvedSample = 1,
```

<a id="sym-1842910"></a>

## MTL::RenderPassStencilAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 149 · prototype

```
class:RenderPassStencilAttachmentDescriptor * MTL::RenderPassStencilAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843003)

<a id="sym-1842911"></a>

## MTL::RenderPassStencilAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 151 · prototype

```
class:RenderPassStencilAttachmentDescriptor * MTL::RenderPassStencilAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843004)

<a id="sym-1842912"></a>

## MTL::RenderPassStencilAttachmentDescriptor::clearStencil

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 153 · prototype

```
uint32_t MTL::RenderPassStencilAttachmentDescriptor::clearStencil() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842913"></a>

## MTL::RenderPassStencilAttachmentDescriptor::setClearStencil

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 154 · prototype

```
void MTL::RenderPassStencilAttachmentDescriptor::setClearStencil(uint32_t clearStencil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842914"></a>

## MTL::RenderPassStencilAttachmentDescriptor::stencilResolveFilter

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 156 · prototype

```
MTL::MultisampleStencilResolveFilter MTL::RenderPassStencilAttachmentDescriptor::stencilResolveFilter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842915"></a>

## MTL::RenderPassStencilAttachmentDescriptor::setStencilResolveFilter

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 157 · prototype

```
void MTL::RenderPassStencilAttachmentDescriptor::setStencilResolveFilter(MTL::MultisampleStencilResolveFilter stencilResolveFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842916"></a>

## MTL::RenderPassColorAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 163 · prototype

```
class:RenderPassColorAttachmentDescriptorArray * MTL::RenderPassColorAttachmentDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843009)

<a id="sym-1842917"></a>

## MTL::RenderPassColorAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 165 · prototype

```
class:RenderPassColorAttachmentDescriptorArray * MTL::RenderPassColorAttachmentDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843010)

<a id="sym-1842918"></a>

## MTL::RenderPassColorAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 167 · prototype

```
class:RenderPassColorAttachmentDescriptor * MTL::RenderPassColorAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843011)

<a id="sym-1842919"></a>

## MTL::RenderPassColorAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 169 · prototype

```
void MTL::RenderPassColorAttachmentDescriptorArray::setObject(const class RenderPassColorAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842920"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 175 · prototype

```
class:RenderPassSampleBufferAttachmentDescriptor * MTL::RenderPassSampleBufferAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843013)

<a id="sym-1842921"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 177 · prototype

```
class:RenderPassSampleBufferAttachmentDescriptor * MTL::RenderPassSampleBufferAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843014)

<a id="sym-1842922"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::sampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 179 · prototype

```
class:CounterSampleBuffer * MTL::RenderPassSampleBufferAttachmentDescriptor::sampleBuffer() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843015)

<a id="sym-1842923"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setSampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 180 · prototype

```
void MTL::RenderPassSampleBufferAttachmentDescriptor::setSampleBuffer(const class CounterSampleBuffer * sampleBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842924"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::startOfVertexSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 182 · prototype

```
NS::UInteger MTL::RenderPassSampleBufferAttachmentDescriptor::startOfVertexSampleIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842925"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setStartOfVertexSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 183 · prototype

```
void MTL::RenderPassSampleBufferAttachmentDescriptor::setStartOfVertexSampleIndex(NS::UInteger startOfVertexSampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842926"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::endOfVertexSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 185 · prototype

```
NS::UInteger MTL::RenderPassSampleBufferAttachmentDescriptor::endOfVertexSampleIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842927"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setEndOfVertexSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 186 · prototype

```
void MTL::RenderPassSampleBufferAttachmentDescriptor::setEndOfVertexSampleIndex(NS::UInteger endOfVertexSampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842928"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::startOfFragmentSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 188 · prototype

```
NS::UInteger MTL::RenderPassSampleBufferAttachmentDescriptor::startOfFragmentSampleIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842929"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setStartOfFragmentSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 189 · prototype

```
void MTL::RenderPassSampleBufferAttachmentDescriptor::setStartOfFragmentSampleIndex(NS::UInteger startOfFragmentSampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842930"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::endOfFragmentSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 191 · prototype

```
NS::UInteger MTL::RenderPassSampleBufferAttachmentDescriptor::endOfFragmentSampleIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842931"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setEndOfFragmentSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 192 · prototype

```
void MTL::RenderPassSampleBufferAttachmentDescriptor::setEndOfFragmentSampleIndex(NS::UInteger endOfFragmentSampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842932"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 198 · prototype

```
class:RenderPassSampleBufferAttachmentDescriptorArray * MTL::RenderPassSampleBufferAttachmentDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843025)

<a id="sym-1842933"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 200 · prototype

```
class:RenderPassSampleBufferAttachmentDescriptorArray * MTL::RenderPassSampleBufferAttachmentDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843026)

<a id="sym-1842934"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 202 · prototype

```
class:RenderPassSampleBufferAttachmentDescriptor * MTL::RenderPassSampleBufferAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843027)

<a id="sym-1842935"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 204 · prototype

```
void MTL::RenderPassSampleBufferAttachmentDescriptorArray::setObject(const class RenderPassSampleBufferAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842936"></a>

## MTL::RenderPassDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 210 · prototype

```
class:RenderPassDescriptor * MTL::RenderPassDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843029)

<a id="sym-1842937"></a>

## MTL::RenderPassDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 212 · prototype

```
class:RenderPassDescriptor * MTL::RenderPassDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843030)

<a id="sym-1842938"></a>

## MTL::RenderPassDescriptor::renderPassDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 214 · prototype

```
class:RenderPassDescriptor * MTL::RenderPassDescriptor::renderPassDescriptor()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843031)

<a id="sym-1842939"></a>

## MTL::RenderPassDescriptor::colorAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 216 · prototype

```
class:RenderPassColorAttachmentDescriptorArray * MTL::RenderPassDescriptor::colorAttachments() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843032)

<a id="sym-1842940"></a>

## MTL::RenderPassDescriptor::depthAttachment

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 218 · prototype

```
class:RenderPassDepthAttachmentDescriptor * MTL::RenderPassDescriptor::depthAttachment() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843033)

<a id="sym-1842941"></a>

## MTL::RenderPassDescriptor::setDepthAttachment

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 219 · prototype

```
void MTL::RenderPassDescriptor::setDepthAttachment(const class RenderPassDepthAttachmentDescriptor * depthAttachment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842942"></a>

## MTL::RenderPassDescriptor::stencilAttachment

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 221 · prototype

```
class:RenderPassStencilAttachmentDescriptor * MTL::RenderPassDescriptor::stencilAttachment() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843035)

<a id="sym-1842943"></a>

## MTL::RenderPassDescriptor::setStencilAttachment

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 222 · prototype

```
void MTL::RenderPassDescriptor::setStencilAttachment(const class RenderPassStencilAttachmentDescriptor * stencilAttachment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842944"></a>

## MTL::RenderPassDescriptor::visibilityResultBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 224 · prototype

```
class:Buffer * MTL::RenderPassDescriptor::visibilityResultBuffer() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843037)

<a id="sym-1842945"></a>

## MTL::RenderPassDescriptor::setVisibilityResultBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 225 · prototype

```
void MTL::RenderPassDescriptor::setVisibilityResultBuffer(const class Buffer * visibilityResultBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842946"></a>

## MTL::RenderPassDescriptor::renderTargetArrayLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 227 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::renderTargetArrayLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842947"></a>

## MTL::RenderPassDescriptor::setRenderTargetArrayLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 228 · prototype

```
void MTL::RenderPassDescriptor::setRenderTargetArrayLength(NS::UInteger renderTargetArrayLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842948"></a>

## MTL::RenderPassDescriptor::imageblockSampleLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 230 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::imageblockSampleLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842949"></a>

## MTL::RenderPassDescriptor::setImageblockSampleLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 231 · prototype

```
void MTL::RenderPassDescriptor::setImageblockSampleLength(NS::UInteger imageblockSampleLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842950"></a>

## MTL::RenderPassDescriptor::threadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 233 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::threadgroupMemoryLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842951"></a>

## MTL::RenderPassDescriptor::setThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 234 · prototype

```
void MTL::RenderPassDescriptor::setThreadgroupMemoryLength(NS::UInteger threadgroupMemoryLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842952"></a>

## MTL::RenderPassDescriptor::tileWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 236 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::tileWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842953"></a>

## MTL::RenderPassDescriptor::setTileWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 237 · prototype

```
void MTL::RenderPassDescriptor::setTileWidth(NS::UInteger tileWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842954"></a>

## MTL::RenderPassDescriptor::tileHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 239 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::tileHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842955"></a>

## MTL::RenderPassDescriptor::setTileHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 240 · prototype

```
void MTL::RenderPassDescriptor::setTileHeight(NS::UInteger tileHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842956"></a>

## MTL::RenderPassDescriptor::defaultRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 242 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::defaultRasterSampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842957"></a>

## MTL::RenderPassDescriptor::setDefaultRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 243 · prototype

```
void MTL::RenderPassDescriptor::setDefaultRasterSampleCount(NS::UInteger defaultRasterSampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842958"></a>

## MTL::RenderPassDescriptor::renderTargetWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 245 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::renderTargetWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842959"></a>

## MTL::RenderPassDescriptor::setRenderTargetWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 246 · prototype

```
void MTL::RenderPassDescriptor::setRenderTargetWidth(NS::UInteger renderTargetWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842960"></a>

## MTL::RenderPassDescriptor::renderTargetHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 248 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::renderTargetHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1842961"></a>

## MTL::RenderPassDescriptor::setRenderTargetHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 249 · prototype

```
void MTL::RenderPassDescriptor::setRenderTargetHeight(NS::UInteger renderTargetHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842962"></a>

## MTL::RenderPassDescriptor::setSamplePositions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 251 · prototype

```
void MTL::RenderPassDescriptor::setSamplePositions(const MTL::SamplePosition * positions,NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842963"></a>

## MTL::RenderPassDescriptor::getSamplePositions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 253 · prototype

```
NS::UInteger MTL::RenderPassDescriptor::getSamplePositions(MTL::SamplePosition * positions,NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842964"></a>

## MTL::RenderPassDescriptor::rasterizationRateMap

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 255 · prototype

```
class:RasterizationRateMap * MTL::RenderPassDescriptor::rasterizationRateMap() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843057)

<a id="sym-1842965"></a>

## MTL::RenderPassDescriptor::setRasterizationRateMap

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 256 · prototype

```
void MTL::RenderPassDescriptor::setRasterizationRateMap(const class RasterizationRateMap * rasterizationRateMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1842966"></a>

## MTL::RenderPassDescriptor::sampleBufferAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 258 · prototype

```
class:RenderPassSampleBufferAttachmentDescriptorArray * MTL::RenderPassDescriptor::sampleBufferAttachments() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843059)

<a id="sym-1842967"></a>

## MTL::ClearColor::Make

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 263 · function

```
_MTL_INLINE MTL::ClearColor MTL::ClearColor::Make(double red,double green,double blue,double alpha)
```

Возвращает результат ClearColor с аргументами red, green, blue, alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–266

```
265 Возвращает ClearColor(red, green, blue, alpha)
```

<a id="sym-1842968"></a>

## MTL::ClearColor::ClearColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 268 · function

```
_MTL_INLINE MTL::ClearColor::ClearColor(double _red,double _green,double _blue,double _alpha)
```

Границы Ctags · строки 268–274

```
273 Пустое тело функции.
```

<a id="sym-1842969"></a>

## MTL::RenderPassAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 277 · function

```
_MTL_INLINE MTL::RenderPassAttachmentDescriptor * MTL::RenderPassAttachmentDescriptor::alloc()
```

Границы Ctags · строки 277–280

```
279 Возвращает NS::Object::alloc<MTL::RenderPassAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPassAttachmentDescriptor))
```

<a id="sym-1842970"></a>

## MTL::RenderPassAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 283 · function

```
_MTL_INLINE MTL::RenderPassAttachmentDescriptor * MTL::RenderPassAttachmentDescriptor::init()
```

Границы Ctags · строки 283–286

```
285 Возвращает NS::Object::init<MTL::RenderPassAttachmentDescriptor>()
```

<a id="sym-1842971"></a>

## MTL::RenderPassAttachmentDescriptor::texture

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 289 · function

```
_MTL_INLINE MTL::Texture * MTL::RenderPassAttachmentDescriptor::texture() const
```

Границы Ctags · строки 289–292

```
291 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(texture))
```

<a id="sym-1842972"></a>

## MTL::RenderPassAttachmentDescriptor::setTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 294 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setTexture(const MTL::Texture * texture)
```

Границы Ctags · строки 294–297

```
296 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTexture_), texture)
```

<a id="sym-1842973"></a>

## MTL::RenderPassAttachmentDescriptor::level

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 300 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassAttachmentDescriptor::level() const
```

Границы Ctags · строки 300–303

```
302 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(level))
```

<a id="sym-1842974"></a>

## MTL::RenderPassAttachmentDescriptor::setLevel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 305 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setLevel(NS::UInteger level)
```

Границы Ctags · строки 305–308

```
307 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLevel_), level)
```

<a id="sym-1842975"></a>

## MTL::RenderPassAttachmentDescriptor::slice

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 311 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassAttachmentDescriptor::slice() const
```

Границы Ctags · строки 311–314

```
313 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(slice))
```

<a id="sym-1842976"></a>

## MTL::RenderPassAttachmentDescriptor::setSlice

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 316 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setSlice(NS::UInteger slice)
```

Границы Ctags · строки 316–319

```
318 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSlice_), slice)
```

<a id="sym-1842977"></a>

## MTL::RenderPassAttachmentDescriptor::depthPlane

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 322 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassAttachmentDescriptor::depthPlane() const
```

Границы Ctags · строки 322–325

```
324 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(depthPlane))
```

<a id="sym-1842978"></a>

## MTL::RenderPassAttachmentDescriptor::setDepthPlane

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 327 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setDepthPlane(NS::UInteger depthPlane)
```

Границы Ctags · строки 327–330

```
329 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthPlane_), depthPlane)
```

<a id="sym-1842979"></a>

## MTL::RenderPassAttachmentDescriptor::resolveTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 333 · function

```
_MTL_INLINE MTL::Texture * MTL::RenderPassAttachmentDescriptor::resolveTexture() const
```

Границы Ctags · строки 333–336

```
335 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(resolveTexture))
```

<a id="sym-1842980"></a>

## MTL::RenderPassAttachmentDescriptor::setResolveTexture

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 338 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setResolveTexture(const MTL::Texture * resolveTexture)
```

Границы Ctags · строки 338–341

```
340 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setResolveTexture_), resolveTexture)
```

<a id="sym-1842981"></a>

## MTL::RenderPassAttachmentDescriptor::resolveLevel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 344 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassAttachmentDescriptor::resolveLevel() const
```

Границы Ctags · строки 344–347

```
346 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(resolveLevel))
```

<a id="sym-1842982"></a>

## MTL::RenderPassAttachmentDescriptor::setResolveLevel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 349 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setResolveLevel(NS::UInteger resolveLevel)
```

Границы Ctags · строки 349–352

```
351 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setResolveLevel_), resolveLevel)
```

<a id="sym-1842983"></a>

## MTL::RenderPassAttachmentDescriptor::resolveSlice

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 355 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassAttachmentDescriptor::resolveSlice() const
```

Границы Ctags · строки 355–358

```
357 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(resolveSlice))
```

<a id="sym-1842984"></a>

## MTL::RenderPassAttachmentDescriptor::setResolveSlice

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 360 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setResolveSlice(NS::UInteger resolveSlice)
```

Границы Ctags · строки 360–363

```
362 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setResolveSlice_), resolveSlice)
```

<a id="sym-1842985"></a>

## MTL::RenderPassAttachmentDescriptor::resolveDepthPlane

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 366 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassAttachmentDescriptor::resolveDepthPlane() const
```

Границы Ctags · строки 366–369

```
368 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(resolveDepthPlane))
```

<a id="sym-1842986"></a>

## MTL::RenderPassAttachmentDescriptor::setResolveDepthPlane

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 371 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setResolveDepthPlane(NS::UInteger resolveDepthPlane)
```

Границы Ctags · строки 371–374

```
373 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setResolveDepthPlane_), resolveDepthPlane)
```

<a id="sym-1842987"></a>

## MTL::RenderPassAttachmentDescriptor::loadAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 377 · function

```
_MTL_INLINE MTL::LoadAction MTL::RenderPassAttachmentDescriptor::loadAction() const
```

Границы Ctags · строки 377–380

```
379 Возвращает Object::sendMessage<MTL::LoadAction>(this, _MTL_PRIVATE_SEL(loadAction))
```

<a id="sym-1842988"></a>

## MTL::RenderPassAttachmentDescriptor::setLoadAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 382 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setLoadAction(MTL::LoadAction loadAction)
```

Границы Ctags · строки 382–385

```
384 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLoadAction_), loadAction)
```

<a id="sym-1842989"></a>

## MTL::RenderPassAttachmentDescriptor::storeAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 388 · function

```
_MTL_INLINE MTL::StoreAction MTL::RenderPassAttachmentDescriptor::storeAction() const
```

Границы Ctags · строки 388–391

```
390 Возвращает Object::sendMessage<MTL::StoreAction>(this, _MTL_PRIVATE_SEL(storeAction))
```

<a id="sym-1842990"></a>

## MTL::RenderPassAttachmentDescriptor::setStoreAction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 393 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setStoreAction(MTL::StoreAction storeAction)
```

Границы Ctags · строки 393–396

```
395 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStoreAction_), storeAction)
```

<a id="sym-1842991"></a>

## MTL::RenderPassAttachmentDescriptor::storeActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 399 · function

```
_MTL_INLINE MTL::StoreActionOptions MTL::RenderPassAttachmentDescriptor::storeActionOptions() const
```

Границы Ctags · строки 399–402

```
401 Возвращает Object::sendMessage<MTL::StoreActionOptions>(this, _MTL_PRIVATE_SEL(storeActionOptions))
```

<a id="sym-1842992"></a>

## MTL::RenderPassAttachmentDescriptor::setStoreActionOptions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 404 · function

```
_MTL_INLINE void MTL::RenderPassAttachmentDescriptor::setStoreActionOptions(MTL::StoreActionOptions storeActionOptions)
```

Границы Ctags · строки 404–407

```
406 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStoreActionOptions_), storeActionOptions)
```

<a id="sym-1842993"></a>

## MTL::RenderPassColorAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 410 · function

```
_MTL_INLINE MTL::RenderPassColorAttachmentDescriptor * MTL::RenderPassColorAttachmentDescriptor::alloc()
```

Границы Ctags · строки 410–413

```
412 Возвращает NS::Object::alloc<MTL::RenderPassColorAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPassColorAttachmentDescriptor))
```

<a id="sym-1842994"></a>

## MTL::RenderPassColorAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 416 · function

```
_MTL_INLINE MTL::RenderPassColorAttachmentDescriptor * MTL::RenderPassColorAttachmentDescriptor::init()
```

Границы Ctags · строки 416–419

```
418 Возвращает NS::Object::init<MTL::RenderPassColorAttachmentDescriptor>()
```

<a id="sym-1842995"></a>

## MTL::RenderPassColorAttachmentDescriptor::clearColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 422 · function

```
_MTL_INLINE MTL::ClearColor MTL::RenderPassColorAttachmentDescriptor::clearColor() const
```

Границы Ctags · строки 422–425

```
424 Возвращает Object::sendMessage<MTL::ClearColor>(this, _MTL_PRIVATE_SEL(clearColor))
```

<a id="sym-1842996"></a>

## MTL::RenderPassColorAttachmentDescriptor::setClearColor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 427 · function

```
_MTL_INLINE void MTL::RenderPassColorAttachmentDescriptor::setClearColor(MTL::ClearColor clearColor)
```

Границы Ctags · строки 427–430

```
429 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setClearColor_), clearColor)
```

<a id="sym-1842997"></a>

## MTL::RenderPassDepthAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 433 · function

```
_MTL_INLINE MTL::RenderPassDepthAttachmentDescriptor * MTL::RenderPassDepthAttachmentDescriptor::alloc()
```

Границы Ctags · строки 433–436

```
435 Возвращает NS::Object::alloc<MTL::RenderPassDepthAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPassDepthAttachmentDescriptor))
```

<a id="sym-1842998"></a>

## MTL::RenderPassDepthAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 439 · function

```
_MTL_INLINE MTL::RenderPassDepthAttachmentDescriptor * MTL::RenderPassDepthAttachmentDescriptor::init()
```

Границы Ctags · строки 439–442

```
441 Возвращает NS::Object::init<MTL::RenderPassDepthAttachmentDescriptor>()
```

<a id="sym-1842999"></a>

## MTL::RenderPassDepthAttachmentDescriptor::clearDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 445 · function

```
_MTL_INLINE double MTL::RenderPassDepthAttachmentDescriptor::clearDepth() const
```

Границы Ctags · строки 445–448

```
447 Возвращает Object::sendMessage<double>(this, _MTL_PRIVATE_SEL(clearDepth))
```

<a id="sym-1843000"></a>

## MTL::RenderPassDepthAttachmentDescriptor::setClearDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 450 · function

```
_MTL_INLINE void MTL::RenderPassDepthAttachmentDescriptor::setClearDepth(double clearDepth)
```

Границы Ctags · строки 450–453

```
452 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setClearDepth_), clearDepth)
```

