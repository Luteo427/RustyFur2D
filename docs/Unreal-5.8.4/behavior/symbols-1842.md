# Записи 1841001–1842000

[По модулям](README.md) · [Предыдущий том](symbols-1841.md) · [Следующий том](symbols-1843.md)

<a id="sym-1841001"></a>

## MTL::ComputeCommandEncoder::executeCommandsInBuffer

Source/ThirdParty/MetalCPP/Metal/MTLComputeCommandEncoder.hpp, строка 341 · function

```
_MTL_INLINE void MTL::ComputeCommandEncoder::executeCommandsInBuffer(const MTL::IndirectCommandBuffer * indirectCommandbuffer,const MTL::Buffer * indirectRangeBuffer,NS::UInteger indirectBufferOffset)
```

Границы Ctags · строки 341–344

```
343 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(executeCommandsInBuffer_indirectBuffer_indirectBufferOffset_), indirectCommandbuffer, indirectRangeBuffer, indirectBufferOffset)
```

<a id="sym-1841002"></a>

## MTL::ComputeCommandEncoder::memoryBarrier

Source/ThirdParty/MetalCPP/Metal/MTLComputeCommandEncoder.hpp, строка 347 · function

```
_MTL_INLINE void MTL::ComputeCommandEncoder::memoryBarrier(MTL::BarrierScope scope)
```

Границы Ctags · строки 347–350

```
349 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(memoryBarrierWithScope_), scope)
```

<a id="sym-1841003"></a>

## MTL::ComputeCommandEncoder::memoryBarrier

Source/ThirdParty/MetalCPP/Metal/MTLComputeCommandEncoder.hpp, строка 353 · function

```
_MTL_INLINE void MTL::ComputeCommandEncoder::memoryBarrier(const MTL::Resource * const resources[],NS::UInteger count)
```

Границы Ctags · строки 353–356

```
355 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(memoryBarrierWithResources_count_), resources, count)
```

<a id="sym-1841004"></a>

## MTL::ComputeCommandEncoder::sampleCountersInBuffer

Source/ThirdParty/MetalCPP/Metal/MTLComputeCommandEncoder.hpp, строка 359 · function

```
_MTL_INLINE void MTL::ComputeCommandEncoder::sampleCountersInBuffer(const MTL::CounterSampleBuffer * sampleBuffer,NS::UInteger sampleIndex,bool barrier)
```

Границы Ctags · строки 359–362

```
361 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(sampleCountersInBuffer_atSampleIndex_withBarrier_), sampleBuffer, sampleIndex, barrier)
```

<a id="sym-1841005"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 36 · prototype

```
class:ComputePassSampleBufferAttachmentDescriptor * MTL::ComputePassSampleBufferAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841023)

<a id="sym-1841006"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 38 · prototype

```
class:ComputePassSampleBufferAttachmentDescriptor * MTL::ComputePassSampleBufferAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841024)

<a id="sym-1841007"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::sampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 40 · prototype

```
class:CounterSampleBuffer * MTL::ComputePassSampleBufferAttachmentDescriptor::sampleBuffer() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841025)

<a id="sym-1841008"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::setSampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 41 · prototype

```
void MTL::ComputePassSampleBufferAttachmentDescriptor::setSampleBuffer(const class CounterSampleBuffer * sampleBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841009"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::startOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 43 · prototype

```
NS::UInteger MTL::ComputePassSampleBufferAttachmentDescriptor::startOfEncoderSampleIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841010"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::setStartOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 44 · prototype

```
void MTL::ComputePassSampleBufferAttachmentDescriptor::setStartOfEncoderSampleIndex(NS::UInteger startOfEncoderSampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841011"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::endOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 46 · prototype

```
NS::UInteger MTL::ComputePassSampleBufferAttachmentDescriptor::endOfEncoderSampleIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841012"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::setEndOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 47 · prototype

```
void MTL::ComputePassSampleBufferAttachmentDescriptor::setEndOfEncoderSampleIndex(NS::UInteger endOfEncoderSampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841013"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 53 · prototype

```
class:ComputePassSampleBufferAttachmentDescriptorArray * MTL::ComputePassSampleBufferAttachmentDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841031)

<a id="sym-1841014"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 55 · prototype

```
class:ComputePassSampleBufferAttachmentDescriptorArray * MTL::ComputePassSampleBufferAttachmentDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841032)

<a id="sym-1841015"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 57 · prototype

```
class:ComputePassSampleBufferAttachmentDescriptor * MTL::ComputePassSampleBufferAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841033)

<a id="sym-1841016"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 59 · prototype

```
void MTL::ComputePassSampleBufferAttachmentDescriptorArray::setObject(const class ComputePassSampleBufferAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841017"></a>

## MTL::ComputePassDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 65 · prototype

```
class:ComputePassDescriptor * MTL::ComputePassDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841035)

<a id="sym-1841018"></a>

## MTL::ComputePassDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 67 · prototype

```
class:ComputePassDescriptor * MTL::ComputePassDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841036)

<a id="sym-1841019"></a>

## MTL::ComputePassDescriptor::computePassDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 69 · prototype

```
class:ComputePassDescriptor * MTL::ComputePassDescriptor::computePassDescriptor()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841037)

<a id="sym-1841020"></a>

## MTL::ComputePassDescriptor::dispatchType

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 71 · prototype

```
MTL::DispatchType MTL::ComputePassDescriptor::dispatchType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841021"></a>

## MTL::ComputePassDescriptor::setDispatchType

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 72 · prototype

```
void MTL::ComputePassDescriptor::setDispatchType(MTL::DispatchType dispatchType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841022"></a>

## MTL::ComputePassDescriptor::sampleBufferAttachments

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 74 · prototype

```
class:ComputePassSampleBufferAttachmentDescriptorArray * MTL::ComputePassDescriptor::sampleBufferAttachments() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841040)

<a id="sym-1841023"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 80 · function

```
_MTL_INLINE MTL::ComputePassSampleBufferAttachmentDescriptor * MTL::ComputePassSampleBufferAttachmentDescriptor::alloc()
```

Границы Ctags · строки 80–83

```
82 Возвращает NS::Object::alloc<MTL::ComputePassSampleBufferAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLComputePassSampleBufferAttachmentDescriptor))
```

<a id="sym-1841024"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 86 · function

```
_MTL_INLINE MTL::ComputePassSampleBufferAttachmentDescriptor * MTL::ComputePassSampleBufferAttachmentDescriptor::init()
```

Границы Ctags · строки 86–89

```
88 Возвращает NS::Object::init<MTL::ComputePassSampleBufferAttachmentDescriptor>()
```

<a id="sym-1841025"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::sampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 92 · function

```
_MTL_INLINE MTL::CounterSampleBuffer * MTL::ComputePassSampleBufferAttachmentDescriptor::sampleBuffer() const
```

Границы Ctags · строки 92–95

```
94 Возвращает Object::sendMessage<MTL::CounterSampleBuffer*>(this, _MTL_PRIVATE_SEL(sampleBuffer))
```

<a id="sym-1841026"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::setSampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 97 · function

```
_MTL_INLINE void MTL::ComputePassSampleBufferAttachmentDescriptor::setSampleBuffer(const MTL::CounterSampleBuffer * sampleBuffer)
```

Границы Ctags · строки 97–100

```
99 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSampleBuffer_), sampleBuffer)
```

<a id="sym-1841027"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::startOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 103 · function

```
_MTL_INLINE NS::UInteger MTL::ComputePassSampleBufferAttachmentDescriptor::startOfEncoderSampleIndex() const
```

Границы Ctags · строки 103–106

```
105 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(startOfEncoderSampleIndex))
```

<a id="sym-1841028"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::setStartOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 108 · function

```
_MTL_INLINE void MTL::ComputePassSampleBufferAttachmentDescriptor::setStartOfEncoderSampleIndex(NS::UInteger startOfEncoderSampleIndex)
```

Границы Ctags · строки 108–111

```
110 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStartOfEncoderSampleIndex_), startOfEncoderSampleIndex)
```

<a id="sym-1841029"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::endOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 114 · function

```
_MTL_INLINE NS::UInteger MTL::ComputePassSampleBufferAttachmentDescriptor::endOfEncoderSampleIndex() const
```

Границы Ctags · строки 114–117

```
116 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(endOfEncoderSampleIndex))
```

<a id="sym-1841030"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptor::setEndOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 119 · function

```
_MTL_INLINE void MTL::ComputePassSampleBufferAttachmentDescriptor::setEndOfEncoderSampleIndex(NS::UInteger endOfEncoderSampleIndex)
```

Границы Ctags · строки 119–122

```
121 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setEndOfEncoderSampleIndex_), endOfEncoderSampleIndex)
```

<a id="sym-1841031"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 125 · function

```
_MTL_INLINE MTL::ComputePassSampleBufferAttachmentDescriptorArray * MTL::ComputePassSampleBufferAttachmentDescriptorArray::alloc()
```

Границы Ctags · строки 125–128

```
127 Возвращает NS::Object::alloc<MTL::ComputePassSampleBufferAttachmentDescriptorArray>(_MTL_PRIVATE_CLS(MTLComputePassSampleBufferAttachmentDescriptorArray))
```

<a id="sym-1841032"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 131 · function

```
_MTL_INLINE MTL::ComputePassSampleBufferAttachmentDescriptorArray * MTL::ComputePassSampleBufferAttachmentDescriptorArray::init()
```

Границы Ctags · строки 131–134

```
133 Возвращает NS::Object::init<MTL::ComputePassSampleBufferAttachmentDescriptorArray>()
```

<a id="sym-1841033"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 137 · function

```
_MTL_INLINE MTL::ComputePassSampleBufferAttachmentDescriptor * MTL::ComputePassSampleBufferAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

Границы Ctags · строки 137–140

```
139 Возвращает Object::sendMessage<MTL::ComputePassSampleBufferAttachmentDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), attachmentIndex)
```

<a id="sym-1841034"></a>

## MTL::ComputePassSampleBufferAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 143 · function

```
_MTL_INLINE void MTL::ComputePassSampleBufferAttachmentDescriptorArray::setObject(const MTL::ComputePassSampleBufferAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Границы Ctags · строки 143–146

```
145 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), attachment, attachmentIndex)
```

<a id="sym-1841035"></a>

## MTL::ComputePassDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 149 · function

```
_MTL_INLINE MTL::ComputePassDescriptor * MTL::ComputePassDescriptor::alloc()
```

Границы Ctags · строки 149–152

```
151 Возвращает NS::Object::alloc<MTL::ComputePassDescriptor>(_MTL_PRIVATE_CLS(MTLComputePassDescriptor))
```

<a id="sym-1841036"></a>

## MTL::ComputePassDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 155 · function

```
_MTL_INLINE MTL::ComputePassDescriptor * MTL::ComputePassDescriptor::init()
```

Границы Ctags · строки 155–158

```
157 Возвращает NS::Object::init<MTL::ComputePassDescriptor>()
```

<a id="sym-1841037"></a>

## MTL::ComputePassDescriptor::computePassDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 161 · function

```
_MTL_INLINE MTL::ComputePassDescriptor * MTL::ComputePassDescriptor::computePassDescriptor()
```

Границы Ctags · строки 161–164

```
163 Возвращает Object::sendMessage<MTL::ComputePassDescriptor*>(_MTL_PRIVATE_CLS(MTLComputePassDescriptor), _MTL_PRIVATE_SEL(computePassDescriptor))
```

<a id="sym-1841038"></a>

## MTL::ComputePassDescriptor::dispatchType

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 167 · function

```
_MTL_INLINE MTL::DispatchType MTL::ComputePassDescriptor::dispatchType() const
```

Границы Ctags · строки 167–170

```
169 Возвращает Object::sendMessage<MTL::DispatchType>(this, _MTL_PRIVATE_SEL(dispatchType))
```

<a id="sym-1841039"></a>

## MTL::ComputePassDescriptor::setDispatchType

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 172 · function

```
_MTL_INLINE void MTL::ComputePassDescriptor::setDispatchType(MTL::DispatchType dispatchType)
```

Границы Ctags · строки 172–175

```
174 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDispatchType_), dispatchType)
```

<a id="sym-1841040"></a>

## MTL::ComputePassDescriptor::sampleBufferAttachments

Source/ThirdParty/MetalCPP/Metal/MTLComputePass.hpp, строка 178 · function

```
_MTL_INLINE MTL::ComputePassSampleBufferAttachmentDescriptorArray * MTL::ComputePassDescriptor::sampleBufferAttachments() const
```

Границы Ctags · строки 178–181

```
180 Возвращает Object::sendMessage<MTL::ComputePassSampleBufferAttachmentDescriptorArray*>(this, _MTL_PRIVATE_SEL(sampleBufferAttachments))
```

<a id="sym-1841041"></a>

## MTL::ComputePipelineReflection::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 37 · prototype

```
class:ComputePipelineReflection * MTL::ComputePipelineReflection::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841088)

<a id="sym-1841042"></a>

## MTL::ComputePipelineReflection::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 39 · prototype

```
class:ComputePipelineReflection * MTL::ComputePipelineReflection::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841089)

<a id="sym-1841043"></a>

## MTL::ComputePipelineReflection::bindings

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 41 · prototype

```
NS::Array * MTL::ComputePipelineReflection::bindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841044"></a>

## MTL::ComputePipelineReflection::arguments

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 43 · prototype

```
NS::Array * MTL::ComputePipelineReflection::arguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841045"></a>

## MTL::ComputePipelineDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 49 · prototype

```
class:ComputePipelineDescriptor * MTL::ComputePipelineDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841092)

<a id="sym-1841046"></a>

## MTL::ComputePipelineDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 51 · prototype

```
class:ComputePipelineDescriptor * MTL::ComputePipelineDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841093)

<a id="sym-1841047"></a>

## MTL::ComputePipelineDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 53 · prototype

```
NS::String * MTL::ComputePipelineDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841048"></a>

## MTL::ComputePipelineDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 54 · prototype

```
void MTL::ComputePipelineDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841049"></a>

## MTL::ComputePipelineDescriptor::computeFunction

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 56 · prototype

```
class:Function * MTL::ComputePipelineDescriptor::computeFunction() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841096)

<a id="sym-1841050"></a>

## MTL::ComputePipelineDescriptor::setComputeFunction

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 57 · prototype

```
void MTL::ComputePipelineDescriptor::setComputeFunction(const class Function * computeFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841051"></a>

## MTL::ComputePipelineDescriptor::threadGroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 59 · prototype

```
bool MTL::ComputePipelineDescriptor::threadGroupSizeIsMultipleOfThreadExecutionWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841052"></a>

## MTL::ComputePipelineDescriptor::setThreadGroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 60 · prototype

```
void MTL::ComputePipelineDescriptor::setThreadGroupSizeIsMultipleOfThreadExecutionWidth(bool threadGroupSizeIsMultipleOfThreadExecutionWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841053"></a>

## MTL::ComputePipelineDescriptor::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 62 · prototype

```
NS::UInteger MTL::ComputePipelineDescriptor::maxTotalThreadsPerThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841054"></a>

## MTL::ComputePipelineDescriptor::setMaxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 63 · prototype

```
void MTL::ComputePipelineDescriptor::setMaxTotalThreadsPerThreadgroup(NS::UInteger maxTotalThreadsPerThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841055"></a>

## MTL::ComputePipelineDescriptor::stageInputDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 65 · prototype

```
class:StageInputOutputDescriptor * MTL::ComputePipelineDescriptor::stageInputDescriptor() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841102)

<a id="sym-1841056"></a>

## MTL::ComputePipelineDescriptor::setStageInputDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 66 · prototype

```
void MTL::ComputePipelineDescriptor::setStageInputDescriptor(const class StageInputOutputDescriptor * stageInputDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841057"></a>

## MTL::ComputePipelineDescriptor::buffers

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 68 · prototype

```
class:PipelineBufferDescriptorArray * MTL::ComputePipelineDescriptor::buffers() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841104)

<a id="sym-1841058"></a>

## MTL::ComputePipelineDescriptor::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 70 · prototype

```
bool MTL::ComputePipelineDescriptor::supportIndirectCommandBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841059"></a>

## MTL::ComputePipelineDescriptor::setSupportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 71 · prototype

```
void MTL::ComputePipelineDescriptor::setSupportIndirectCommandBuffers(bool supportIndirectCommandBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841060"></a>

## MTL::ComputePipelineDescriptor::insertLibraries

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 73 · prototype

```
NS::Array * MTL::ComputePipelineDescriptor::insertLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841061"></a>

## MTL::ComputePipelineDescriptor::setInsertLibraries

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 74 · prototype

```
void MTL::ComputePipelineDescriptor::setInsertLibraries(const NS::Array * insertLibraries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841062"></a>

## MTL::ComputePipelineDescriptor::preloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 76 · prototype

```
NS::Array * MTL::ComputePipelineDescriptor::preloadedLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841063"></a>

## MTL::ComputePipelineDescriptor::setPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 77 · prototype

```
void MTL::ComputePipelineDescriptor::setPreloadedLibraries(const NS::Array * preloadedLibraries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841064"></a>

## MTL::ComputePipelineDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 79 · prototype

```
NS::Array * MTL::ComputePipelineDescriptor::binaryArchives() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841065"></a>

## MTL::ComputePipelineDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 80 · prototype

```
void MTL::ComputePipelineDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841066"></a>

## MTL::ComputePipelineDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 82 · prototype

```
void MTL::ComputePipelineDescriptor::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1841067"></a>

## MTL::ComputePipelineDescriptor::linkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 84 · prototype

```
class:LinkedFunctions * MTL::ComputePipelineDescriptor::linkedFunctions() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841114)

<a id="sym-1841068"></a>

## MTL::ComputePipelineDescriptor::setLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 85 · prototype

```
void MTL::ComputePipelineDescriptor::setLinkedFunctions(const class LinkedFunctions * linkedFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841069"></a>

## MTL::ComputePipelineDescriptor::supportAddingBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 87 · prototype

```
bool MTL::ComputePipelineDescriptor::supportAddingBinaryFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841070"></a>

## MTL::ComputePipelineDescriptor::setSupportAddingBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 88 · prototype

```
void MTL::ComputePipelineDescriptor::setSupportAddingBinaryFunctions(bool supportAddingBinaryFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841071"></a>

## MTL::ComputePipelineDescriptor::maxCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 90 · prototype

```
NS::UInteger MTL::ComputePipelineDescriptor::maxCallStackDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841072"></a>

## MTL::ComputePipelineDescriptor::setMaxCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 91 · prototype

```
void MTL::ComputePipelineDescriptor::setMaxCallStackDepth(NS::UInteger maxCallStackDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841073"></a>

## MTL::ComputePipelineDescriptor::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 93 · prototype

```
MTL::ShaderValidation MTL::ComputePipelineDescriptor::shaderValidation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841074"></a>

## MTL::ComputePipelineDescriptor::setShaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 94 · prototype

```
void MTL::ComputePipelineDescriptor::setShaderValidation(MTL::ShaderValidation shaderValidation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841075"></a>

## MTL::ComputePipelineState::label

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 100 · prototype

```
NS::String * MTL::ComputePipelineState::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841076"></a>

## MTL::ComputePipelineState::device

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 102 · prototype

```
class:Device * MTL::ComputePipelineState::device() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841123)

<a id="sym-1841077"></a>

## MTL::ComputePipelineState::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 104 · prototype

```
NS::UInteger MTL::ComputePipelineState::maxTotalThreadsPerThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841078"></a>

## MTL::ComputePipelineState::threadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 106 · prototype

```
NS::UInteger MTL::ComputePipelineState::threadExecutionWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841079"></a>

## MTL::ComputePipelineState::staticThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 108 · prototype

```
NS::UInteger MTL::ComputePipelineState::staticThreadgroupMemoryLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841080"></a>

## MTL::ComputePipelineState::imageblockMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 110 · prototype

```
NS::UInteger MTL::ComputePipelineState::imageblockMemoryLength(MTL::Size imageblockDimensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841081"></a>

## MTL::ComputePipelineState::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 112 · prototype

```
bool MTL::ComputePipelineState::supportIndirectCommandBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841082"></a>

## MTL::ComputePipelineState::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 114 · prototype

```
MTL::ResourceID MTL::ComputePipelineState::gpuResourceID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841083"></a>

## MTL::ComputePipelineState::functionHandle

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 116 · prototype

```
class:FunctionHandle * MTL::ComputePipelineState::functionHandle(const class Function * function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841084"></a>

## MTL::ComputePipelineState::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 118 · prototype

```
class:ComputePipelineState * MTL::ComputePipelineState::newComputePipelineState(const NS::Array * functions,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841131)

<a id="sym-1841085"></a>

## MTL::ComputePipelineState::newVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 120 · prototype

```
class:VisibleFunctionTable * MTL::ComputePipelineState::newVisibleFunctionTable(const class VisibleFunctionTableDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841086"></a>

## MTL::ComputePipelineState::newIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 122 · prototype

```
class:IntersectionFunctionTable * MTL::ComputePipelineState::newIntersectionFunctionTable(const class IntersectionFunctionTableDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841087"></a>

## MTL::ComputePipelineState::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 124 · prototype

```
MTL::ShaderValidation MTL::ComputePipelineState::shaderValidation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841088"></a>

## MTL::ComputePipelineReflection::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 130 · function

```
_MTL_INLINE MTL::ComputePipelineReflection * MTL::ComputePipelineReflection::alloc()
```

Границы Ctags · строки 130–133

```
132 Возвращает NS::Object::alloc<MTL::ComputePipelineReflection>(_MTL_PRIVATE_CLS(MTLComputePipelineReflection))
```

<a id="sym-1841089"></a>

## MTL::ComputePipelineReflection::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 136 · function

```
_MTL_INLINE MTL::ComputePipelineReflection * MTL::ComputePipelineReflection::init()
```

Границы Ctags · строки 136–139

```
138 Возвращает NS::Object::init<MTL::ComputePipelineReflection>()
```

<a id="sym-1841090"></a>

## MTL::ComputePipelineReflection::bindings

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 142 · function

```
_MTL_INLINE NS::Array * MTL::ComputePipelineReflection::bindings() const
```

Границы Ctags · строки 142–145

```
144 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(bindings))
```

<a id="sym-1841091"></a>

## MTL::ComputePipelineReflection::arguments

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 148 · function

```
_MTL_INLINE NS::Array * MTL::ComputePipelineReflection::arguments() const
```

Границы Ctags · строки 148–151

```
150 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(arguments))
```

<a id="sym-1841092"></a>

## MTL::ComputePipelineDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 154 · function

```
_MTL_INLINE MTL::ComputePipelineDescriptor * MTL::ComputePipelineDescriptor::alloc()
```

Границы Ctags · строки 154–157

```
156 Возвращает NS::Object::alloc<MTL::ComputePipelineDescriptor>(_MTL_PRIVATE_CLS(MTLComputePipelineDescriptor))
```

<a id="sym-1841093"></a>

## MTL::ComputePipelineDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 160 · function

```
_MTL_INLINE MTL::ComputePipelineDescriptor * MTL::ComputePipelineDescriptor::init()
```

Границы Ctags · строки 160–163

```
162 Возвращает NS::Object::init<MTL::ComputePipelineDescriptor>()
```

<a id="sym-1841094"></a>

## MTL::ComputePipelineDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 166 · function

```
_MTL_INLINE NS::String * MTL::ComputePipelineDescriptor::label() const
```

Границы Ctags · строки 166–169

```
168 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841095"></a>

## MTL::ComputePipelineDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 171 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 171–174

```
173 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1841096"></a>

## MTL::ComputePipelineDescriptor::computeFunction

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 177 · function

```
_MTL_INLINE MTL::Function * MTL::ComputePipelineDescriptor::computeFunction() const
```

Границы Ctags · строки 177–180

```
179 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(computeFunction))
```

<a id="sym-1841097"></a>

## MTL::ComputePipelineDescriptor::setComputeFunction

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 182 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setComputeFunction(const MTL::Function * computeFunction)
```

Границы Ctags · строки 182–185

```
184 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setComputeFunction_), computeFunction)
```

<a id="sym-1841098"></a>

## MTL::ComputePipelineDescriptor::threadGroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 188 · function

```
_MTL_INLINE bool MTL::ComputePipelineDescriptor::threadGroupSizeIsMultipleOfThreadExecutionWidth() const
```

Границы Ctags · строки 188–191

```
190 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(threadGroupSizeIsMultipleOfThreadExecutionWidth))
```

<a id="sym-1841099"></a>

## MTL::ComputePipelineDescriptor::setThreadGroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 193 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setThreadGroupSizeIsMultipleOfThreadExecutionWidth(bool threadGroupSizeIsMultipleOfThreadExecutionWidth)
```

Границы Ctags · строки 193–196

```
195 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setThreadGroupSizeIsMultipleOfThreadExecutionWidth_), threadGroupSizeIsMultipleOfThreadExecutionWidth)
```

<a id="sym-1841100"></a>

## MTL::ComputePipelineDescriptor::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 199 · function

```
_MTL_INLINE NS::UInteger MTL::ComputePipelineDescriptor::maxTotalThreadsPerThreadgroup() const
```

Границы Ctags · строки 199–202

```
201 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerThreadgroup))
```

<a id="sym-1841101"></a>

## MTL::ComputePipelineDescriptor::setMaxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 204 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setMaxTotalThreadsPerThreadgroup(NS::UInteger maxTotalThreadsPerThreadgroup)
```

Границы Ctags · строки 204–207

```
206 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxTotalThreadsPerThreadgroup_), maxTotalThreadsPerThreadgroup)
```

<a id="sym-1841102"></a>

## MTL::ComputePipelineDescriptor::stageInputDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 210 · function

```
_MTL_INLINE MTL::StageInputOutputDescriptor * MTL::ComputePipelineDescriptor::stageInputDescriptor() const
```

Границы Ctags · строки 210–213

```
212 Возвращает Object::sendMessage<MTL::StageInputOutputDescriptor*>(this, _MTL_PRIVATE_SEL(stageInputDescriptor))
```

<a id="sym-1841103"></a>

## MTL::ComputePipelineDescriptor::setStageInputDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 215 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setStageInputDescriptor(const MTL::StageInputOutputDescriptor * stageInputDescriptor)
```

Границы Ctags · строки 215–218

```
217 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStageInputDescriptor_), stageInputDescriptor)
```

<a id="sym-1841104"></a>

## MTL::ComputePipelineDescriptor::buffers

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 221 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::ComputePipelineDescriptor::buffers() const
```

Границы Ctags · строки 221–224

```
223 Возвращает Object::sendMessage<MTL::PipelineBufferDescriptorArray*>(this, _MTL_PRIVATE_SEL(buffers))
```

<a id="sym-1841105"></a>

## MTL::ComputePipelineDescriptor::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 227 · function

```
_MTL_INLINE bool MTL::ComputePipelineDescriptor::supportIndirectCommandBuffers() const
```

Границы Ctags · строки 227–230

```
229 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportIndirectCommandBuffers))
```

<a id="sym-1841106"></a>

## MTL::ComputePipelineDescriptor::setSupportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 232 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setSupportIndirectCommandBuffers(bool supportIndirectCommandBuffers)
```

Границы Ctags · строки 232–235

```
234 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportIndirectCommandBuffers_), supportIndirectCommandBuffers)
```

<a id="sym-1841107"></a>

## MTL::ComputePipelineDescriptor::insertLibraries

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 238 · function

```
_MTL_INLINE NS::Array * MTL::ComputePipelineDescriptor::insertLibraries() const
```

Границы Ctags · строки 238–241

```
240 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(insertLibraries))
```

<a id="sym-1841108"></a>

## MTL::ComputePipelineDescriptor::setInsertLibraries

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 243 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setInsertLibraries(const NS::Array * insertLibraries)
```

Границы Ctags · строки 243–246

```
245 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setInsertLibraries_), insertLibraries)
```

<a id="sym-1841109"></a>

## MTL::ComputePipelineDescriptor::preloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 249 · function

```
_MTL_INLINE NS::Array * MTL::ComputePipelineDescriptor::preloadedLibraries() const
```

Границы Ctags · строки 249–252

```
251 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(preloadedLibraries))
```

<a id="sym-1841110"></a>

## MTL::ComputePipelineDescriptor::setPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 254 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setPreloadedLibraries(const NS::Array * preloadedLibraries)
```

Границы Ctags · строки 254–257

```
256 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPreloadedLibraries_), preloadedLibraries)
```

<a id="sym-1841111"></a>

## MTL::ComputePipelineDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 260 · function

```
_MTL_INLINE NS::Array * MTL::ComputePipelineDescriptor::binaryArchives() const
```

Границы Ctags · строки 260–263

```
262 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(binaryArchives))
```

<a id="sym-1841112"></a>

## MTL::ComputePipelineDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 265 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Границы Ctags · строки 265–268

```
267 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBinaryArchives_), binaryArchives)
```

<a id="sym-1841113"></a>

## MTL::ComputePipelineDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 271 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::reset()
```

Границы Ctags · строки 271–274

```
273 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(reset))
```

<a id="sym-1841114"></a>

## MTL::ComputePipelineDescriptor::linkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 277 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::ComputePipelineDescriptor::linkedFunctions() const
```

Границы Ctags · строки 277–280

```
279 Возвращает Object::sendMessage<MTL::LinkedFunctions*>(this, _MTL_PRIVATE_SEL(linkedFunctions))
```

<a id="sym-1841115"></a>

## MTL::ComputePipelineDescriptor::setLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 282 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setLinkedFunctions(const MTL::LinkedFunctions * linkedFunctions)
```

Границы Ctags · строки 282–285

```
284 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLinkedFunctions_), linkedFunctions)
```

<a id="sym-1841116"></a>

## MTL::ComputePipelineDescriptor::supportAddingBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 288 · function

```
_MTL_INLINE bool MTL::ComputePipelineDescriptor::supportAddingBinaryFunctions() const
```

Границы Ctags · строки 288–291

```
290 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportAddingBinaryFunctions))
```

<a id="sym-1841117"></a>

## MTL::ComputePipelineDescriptor::setSupportAddingBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 293 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setSupportAddingBinaryFunctions(bool supportAddingBinaryFunctions)
```

Границы Ctags · строки 293–296

```
295 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportAddingBinaryFunctions_), supportAddingBinaryFunctions)
```

<a id="sym-1841118"></a>

## MTL::ComputePipelineDescriptor::maxCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 299 · function

```
_MTL_INLINE NS::UInteger MTL::ComputePipelineDescriptor::maxCallStackDepth() const
```

Границы Ctags · строки 299–302

```
301 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxCallStackDepth))
```

<a id="sym-1841119"></a>

## MTL::ComputePipelineDescriptor::setMaxCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 304 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setMaxCallStackDepth(NS::UInteger maxCallStackDepth)
```

Границы Ctags · строки 304–307

```
306 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxCallStackDepth_), maxCallStackDepth)
```

<a id="sym-1841120"></a>

## MTL::ComputePipelineDescriptor::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 310 · function

```
_MTL_INLINE MTL::ShaderValidation MTL::ComputePipelineDescriptor::shaderValidation() const
```

Границы Ctags · строки 310–313

```
312 Возвращает Object::sendMessage<MTL::ShaderValidation>(this, _MTL_PRIVATE_SEL(shaderValidation))
```

<a id="sym-1841121"></a>

## MTL::ComputePipelineDescriptor::setShaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 315 · function

```
_MTL_INLINE void MTL::ComputePipelineDescriptor::setShaderValidation(MTL::ShaderValidation shaderValidation)
```

Границы Ctags · строки 315–318

```
317 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setShaderValidation_), shaderValidation)
```

<a id="sym-1841122"></a>

## MTL::ComputePipelineState::label

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 321 · function

```
_MTL_INLINE NS::String * MTL::ComputePipelineState::label() const
```

Границы Ctags · строки 321–324

```
323 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841123"></a>

## MTL::ComputePipelineState::device

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 327 · function

```
_MTL_INLINE MTL::Device * MTL::ComputePipelineState::device() const
```

Границы Ctags · строки 327–330

```
329 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1841124"></a>

## MTL::ComputePipelineState::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 333 · function

```
_MTL_INLINE NS::UInteger MTL::ComputePipelineState::maxTotalThreadsPerThreadgroup() const
```

Границы Ctags · строки 333–336

```
335 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerThreadgroup))
```

<a id="sym-1841125"></a>

## MTL::ComputePipelineState::threadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 339 · function

```
_MTL_INLINE NS::UInteger MTL::ComputePipelineState::threadExecutionWidth() const
```

Границы Ctags · строки 339–342

```
341 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(threadExecutionWidth))
```

<a id="sym-1841126"></a>

## MTL::ComputePipelineState::staticThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 345 · function

```
_MTL_INLINE NS::UInteger MTL::ComputePipelineState::staticThreadgroupMemoryLength() const
```

Границы Ctags · строки 345–348

```
347 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(staticThreadgroupMemoryLength))
```

<a id="sym-1841127"></a>

## MTL::ComputePipelineState::imageblockMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 351 · function

```
_MTL_INLINE NS::UInteger MTL::ComputePipelineState::imageblockMemoryLength(MTL::Size imageblockDimensions)
```

Границы Ctags · строки 351–354

```
353 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(imageblockMemoryLengthForDimensions_), imageblockDimensions)
```

<a id="sym-1841128"></a>

## MTL::ComputePipelineState::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 357 · function

```
_MTL_INLINE bool MTL::ComputePipelineState::supportIndirectCommandBuffers() const
```

Границы Ctags · строки 357–360

```
359 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportIndirectCommandBuffers))
```

<a id="sym-1841129"></a>

## MTL::ComputePipelineState::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 363 · function

```
_MTL_INLINE MTL::ResourceID MTL::ComputePipelineState::gpuResourceID() const
```

Границы Ctags · строки 363–366

```
365 Возвращает Object::sendMessage<MTL::ResourceID>(this, _MTL_PRIVATE_SEL(gpuResourceID))
```

<a id="sym-1841130"></a>

## MTL::ComputePipelineState::functionHandle

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 369 · function

```
_MTL_INLINE MTL::FunctionHandle * MTL::ComputePipelineState::functionHandle(const MTL::Function * function)
```

Границы Ctags · строки 369–372

```
371 Возвращает Object::sendMessage<MTL::FunctionHandle*>(this, _MTL_PRIVATE_SEL(functionHandleWithFunction_), function)
```

<a id="sym-1841131"></a>

## MTL::ComputePipelineState::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 375 · function

```
_MTL_INLINE MTL::ComputePipelineState * MTL::ComputePipelineState::newComputePipelineState(const NS::Array * functions,NS::Error ** error)
```

Границы Ctags · строки 375–378

```
377 Возвращает Object::sendMessage<MTL::ComputePipelineState*>(this, _MTL_PRIVATE_SEL(newComputePipelineStateWithAdditionalBinaryFunctions_error_), functions, error)
```

<a id="sym-1841132"></a>

## MTL::ComputePipelineState::newVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 381 · function

```
_MTL_INLINE MTL::VisibleFunctionTable * MTL::ComputePipelineState::newVisibleFunctionTable(const MTL::VisibleFunctionTableDescriptor * descriptor)
```

Границы Ctags · строки 381–384

```
383 Возвращает Object::sendMessage<MTL::VisibleFunctionTable*>(this, _MTL_PRIVATE_SEL(newVisibleFunctionTableWithDescriptor_), descriptor)
```

<a id="sym-1841133"></a>

## MTL::ComputePipelineState::newIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 387 · function

```
_MTL_INLINE MTL::IntersectionFunctionTable * MTL::ComputePipelineState::newIntersectionFunctionTable(const MTL::IntersectionFunctionTableDescriptor * descriptor)
```

Границы Ctags · строки 387–390

```
389 Возвращает Object::sendMessage<MTL::IntersectionFunctionTable*>(this, _MTL_PRIVATE_SEL(newIntersectionFunctionTableWithDescriptor_), descriptor)
```

<a id="sym-1841134"></a>

## MTL::ComputePipelineState::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLComputePipeline.hpp, строка 393 · function

```
_MTL_INLINE MTL::ShaderValidation MTL::ComputePipelineState::shaderValidation() const
```

Границы Ctags · строки 393–396

```
395 Возвращает Object::sendMessage<MTL::ShaderValidation>(this, _MTL_PRIVATE_SEL(shaderValidation))
```

<a id="sym-1841135"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 60 · prototype

```
MTL::_MTL_CONST(NS::ErrorDomain,CounterErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841136"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 64 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterTimestamp)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841137"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 65 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterTessellationInputPatches)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841138"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 66 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterVertexInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841139"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 67 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterPostTessellationVertexInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841140"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 68 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterClipperInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841141"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 69 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterClipperPrimitivesOut)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841142"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 70 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterFragmentInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841143"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 71 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterFragmentsPassed)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841144"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 72 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterComputeKernelInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841145"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 73 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterTotalCycles)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841146"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 74 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterVertexCycles)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841147"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 75 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterTessellationCycles)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841148"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 76 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterPostTessellationVertexCycles)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841149"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 77 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterFragmentCycles)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841150"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 78 · prototype

```
MTL::_MTL_CONST(CommonCounter,CommonCounterRenderTargetWriteCycles)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841151"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 82 · prototype

```
MTL::_MTL_CONST(CommonCounterSet,CommonCounterSetTimestamp)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841152"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 83 · prototype

```
MTL::_MTL_CONST(CommonCounterSet,CommonCounterSetStageUtilization)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841153"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 84 · prototype

```
MTL::_MTL_CONST(CommonCounterSet,CommonCounterSetStatistic)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841154"></a>

## MTL::Counter::name

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 89 · prototype

```
NS::String * MTL::Counter::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841155"></a>

## MTL::CounterSet::name

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 95 · prototype

```
NS::String * MTL::CounterSet::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841156"></a>

## MTL::CounterSet::counters

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 97 · prototype

```
NS::Array * MTL::CounterSet::counters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841157"></a>

## MTL::CounterSampleBufferDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 103 · prototype

```
class:CounterSampleBufferDescriptor * MTL::CounterSampleBufferDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841194)

<a id="sym-1841158"></a>

## MTL::CounterSampleBufferDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 105 · prototype

```
class:CounterSampleBufferDescriptor * MTL::CounterSampleBufferDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841195)

<a id="sym-1841159"></a>

## MTL::CounterSampleBufferDescriptor::counterSet

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 107 · prototype

```
class:CounterSet * MTL::CounterSampleBufferDescriptor::counterSet() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841196)

<a id="sym-1841160"></a>

## MTL::CounterSampleBufferDescriptor::setCounterSet

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 108 · prototype

```
void MTL::CounterSampleBufferDescriptor::setCounterSet(const class CounterSet * counterSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841161"></a>

## MTL::CounterSampleBufferDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 110 · prototype

```
NS::String * MTL::CounterSampleBufferDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841162"></a>

## MTL::CounterSampleBufferDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 111 · prototype

```
void MTL::CounterSampleBufferDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841163"></a>

## MTL::CounterSampleBufferDescriptor::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 113 · prototype

```
MTL::StorageMode MTL::CounterSampleBufferDescriptor::storageMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841164"></a>

## MTL::CounterSampleBufferDescriptor::setStorageMode

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 114 · prototype

```
void MTL::CounterSampleBufferDescriptor::setStorageMode(MTL::StorageMode storageMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841165"></a>

## MTL::CounterSampleBufferDescriptor::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 116 · prototype

```
NS::UInteger MTL::CounterSampleBufferDescriptor::sampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841166"></a>

## MTL::CounterSampleBufferDescriptor::setSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 117 · prototype

```
void MTL::CounterSampleBufferDescriptor::setSampleCount(NS::UInteger sampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841167"></a>

## MTL::CounterSampleBuffer::device

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 123 · prototype

```
class:Device * MTL::CounterSampleBuffer::device() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841204)

<a id="sym-1841168"></a>

## MTL::CounterSampleBuffer::label

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 125 · prototype

```
NS::String * MTL::CounterSampleBuffer::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841169"></a>

## MTL::CounterSampleBuffer::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 127 · prototype

```
NS::UInteger MTL::CounterSampleBuffer::sampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841170"></a>

## MTL::CounterSampleBuffer::resolveCounterRange

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 129 · prototype

```
NS::Data * MTL::CounterSampleBuffer::resolveCounterRange(NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841171"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 132 · function

```
MTL::_MTL_ENUM(NS::Integer,CounterSampleBufferError)
```

AST с фрагментами · строки 132–136

```
133 Операция — CounterSampleBufferErrorOutOfMemory = 0, CounterSampleBufferErrorInvalid = 1, CounterSampleBufferErrorInternal = 2
```

<a id="sym-1841172"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 143 · prototype

```
_MTL_PRIVATE_DEF_STR(NS::ErrorDomain,CounterErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841173"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 145 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterTimestamp)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841174"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 146 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterTessellationInputPatches)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841175"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 147 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterVertexInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841176"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 148 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterPostTessellationVertexInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841177"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 149 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterClipperInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841178"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 150 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterClipperPrimitivesOut)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841179"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 151 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterFragmentInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841180"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 152 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterFragmentsPassed)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841181"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 153 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterComputeKernelInvocations)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841182"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 154 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterTotalCycles)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841183"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 155 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterVertexCycles)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841184"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 156 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterTessellationCycles)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841185"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 157 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterPostTessellationVertexCycles)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841186"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 158 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterFragmentCycles)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841187"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 159 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounter,CommonCounterRenderTargetWriteCycles)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841188"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 161 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounterSet,CommonCounterSetTimestamp)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841189"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 162 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounterSet,CommonCounterSetStageUtilization)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841190"></a>

## _MTL_PRIVATE_DEF_STR

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 163 · prototype

```
_MTL_PRIVATE_DEF_STR(MTL::CommonCounterSet,CommonCounterSetStatistic)
```

[Одноимённые определения макроса](macros.md#macro-2074)

<a id="sym-1841191"></a>

## MTL::Counter::name

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 166 · function

```
_MTL_INLINE NS::String * MTL::Counter::name() const
```

Границы Ctags · строки 166–169

```
168 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1841192"></a>

## MTL::CounterSet::name

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 172 · function

```
_MTL_INLINE NS::String * MTL::CounterSet::name() const
```

Границы Ctags · строки 172–175

```
174 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1841193"></a>

## MTL::CounterSet::counters

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 178 · function

```
_MTL_INLINE NS::Array * MTL::CounterSet::counters() const
```

Границы Ctags · строки 178–181

```
180 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(counters))
```

<a id="sym-1841194"></a>

## MTL::CounterSampleBufferDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 184 · function

```
_MTL_INLINE MTL::CounterSampleBufferDescriptor * MTL::CounterSampleBufferDescriptor::alloc()
```

Границы Ctags · строки 184–187

```
186 Возвращает NS::Object::alloc<MTL::CounterSampleBufferDescriptor>(_MTL_PRIVATE_CLS(MTLCounterSampleBufferDescriptor))
```

<a id="sym-1841195"></a>

## MTL::CounterSampleBufferDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 190 · function

```
_MTL_INLINE MTL::CounterSampleBufferDescriptor * MTL::CounterSampleBufferDescriptor::init()
```

Границы Ctags · строки 190–193

```
192 Возвращает NS::Object::init<MTL::CounterSampleBufferDescriptor>()
```

<a id="sym-1841196"></a>

## MTL::CounterSampleBufferDescriptor::counterSet

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 196 · function

```
_MTL_INLINE MTL::CounterSet * MTL::CounterSampleBufferDescriptor::counterSet() const
```

Границы Ctags · строки 196–199

```
198 Возвращает Object::sendMessage<MTL::CounterSet*>(this, _MTL_PRIVATE_SEL(counterSet))
```

<a id="sym-1841197"></a>

## MTL::CounterSampleBufferDescriptor::setCounterSet

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 201 · function

```
_MTL_INLINE void MTL::CounterSampleBufferDescriptor::setCounterSet(const MTL::CounterSet * counterSet)
```

Границы Ctags · строки 201–204

```
203 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setCounterSet_), counterSet)
```

<a id="sym-1841198"></a>

## MTL::CounterSampleBufferDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 207 · function

```
_MTL_INLINE NS::String * MTL::CounterSampleBufferDescriptor::label() const
```

Границы Ctags · строки 207–210

```
209 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841199"></a>

## MTL::CounterSampleBufferDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 212 · function

```
_MTL_INLINE void MTL::CounterSampleBufferDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 212–215

```
214 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1841200"></a>

## MTL::CounterSampleBufferDescriptor::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 218 · function

```
_MTL_INLINE MTL::StorageMode MTL::CounterSampleBufferDescriptor::storageMode() const
```

Границы Ctags · строки 218–221

```
220 Возвращает Object::sendMessage<MTL::StorageMode>(this, _MTL_PRIVATE_SEL(storageMode))
```

<a id="sym-1841201"></a>

## MTL::CounterSampleBufferDescriptor::setStorageMode

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 223 · function

```
_MTL_INLINE void MTL::CounterSampleBufferDescriptor::setStorageMode(MTL::StorageMode storageMode)
```

Границы Ctags · строки 223–226

```
225 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStorageMode_), storageMode)
```

<a id="sym-1841202"></a>

## MTL::CounterSampleBufferDescriptor::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 229 · function

```
_MTL_INLINE NS::UInteger MTL::CounterSampleBufferDescriptor::sampleCount() const
```

Границы Ctags · строки 229–232

```
231 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(sampleCount))
```

<a id="sym-1841203"></a>

## MTL::CounterSampleBufferDescriptor::setSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 234 · function

```
_MTL_INLINE void MTL::CounterSampleBufferDescriptor::setSampleCount(NS::UInteger sampleCount)
```

Границы Ctags · строки 234–237

```
236 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSampleCount_), sampleCount)
```

<a id="sym-1841204"></a>

## MTL::CounterSampleBuffer::device

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 240 · function

```
_MTL_INLINE MTL::Device * MTL::CounterSampleBuffer::device() const
```

Границы Ctags · строки 240–243

```
242 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1841205"></a>

## MTL::CounterSampleBuffer::label

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 246 · function

```
_MTL_INLINE NS::String * MTL::CounterSampleBuffer::label() const
```

Границы Ctags · строки 246–249

```
248 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841206"></a>

## MTL::CounterSampleBuffer::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 252 · function

```
_MTL_INLINE NS::UInteger MTL::CounterSampleBuffer::sampleCount() const
```

Границы Ctags · строки 252–255

```
254 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(sampleCount))
```

<a id="sym-1841207"></a>

## MTL::CounterSampleBuffer::resolveCounterRange

Source/ThirdParty/MetalCPP/Metal/MTLCounters.hpp, строка 258 · function

```
_MTL_INLINE NS::Data * MTL::CounterSampleBuffer::resolveCounterRange(NS::Range range)
```

Границы Ctags · строки 258–261

```
260 Возвращает Object::sendMessage<NS::Data*>(this, _MTL_PRIVATE_SEL(resolveCounterRange_), range)
```

<a id="sym-1841208"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 33 · function

```
MTL::_MTL_ENUM(NS::UInteger,CompareFunction)
```

AST с фрагментами · строки 33–42

```
34 Операция — CompareFunctionNever = 0, CompareFunctionLess = 1, CompareFunctionEqual = 2, CompareFunctionLessEqual = 3, CompareFunctionGreater = 4, CompareFunctionNotEqual = 5, CompareFunctionGreaterEqual = 6, CompareFunctionAlways = 7
```

<a id="sym-1841209"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 44 · function

```
MTL::_MTL_ENUM(NS::UInteger,StencilOperation)
```

AST с фрагментами · строки 44–53

```
45 Операция — StencilOperationKeep = 0, StencilOperationZero = 1, StencilOperationReplace = 2, StencilOperationIncrementClamp = 3, StencilOperationDecrementClamp = 4, StencilOperationInvert = 5, StencilOperationIncrementWrap = 6, StencilOperationDecrementWrap = 7
```

<a id="sym-1841210"></a>

## MTL::StencilDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 58 · prototype

```
class:StencilDescriptor * MTL::StencilDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841238)

<a id="sym-1841211"></a>

## MTL::StencilDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 60 · prototype

```
class:StencilDescriptor * MTL::StencilDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841239)

<a id="sym-1841212"></a>

## MTL::StencilDescriptor::stencilCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 62 · prototype

```
MTL::CompareFunction MTL::StencilDescriptor::stencilCompareFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841213"></a>

## MTL::StencilDescriptor::setStencilCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 63 · prototype

```
void MTL::StencilDescriptor::setStencilCompareFunction(MTL::CompareFunction stencilCompareFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841214"></a>

## MTL::StencilDescriptor::stencilFailureOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 65 · prototype

```
MTL::StencilOperation MTL::StencilDescriptor::stencilFailureOperation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841215"></a>

## MTL::StencilDescriptor::setStencilFailureOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 66 · prototype

```
void MTL::StencilDescriptor::setStencilFailureOperation(MTL::StencilOperation stencilFailureOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841216"></a>

## MTL::StencilDescriptor::depthFailureOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 68 · prototype

```
MTL::StencilOperation MTL::StencilDescriptor::depthFailureOperation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841217"></a>

## MTL::StencilDescriptor::setDepthFailureOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 69 · prototype

```
void MTL::StencilDescriptor::setDepthFailureOperation(MTL::StencilOperation depthFailureOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841218"></a>

## MTL::StencilDescriptor::depthStencilPassOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 71 · prototype

```
MTL::StencilOperation MTL::StencilDescriptor::depthStencilPassOperation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841219"></a>

## MTL::StencilDescriptor::setDepthStencilPassOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 72 · prototype

```
void MTL::StencilDescriptor::setDepthStencilPassOperation(MTL::StencilOperation depthStencilPassOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841220"></a>

## MTL::StencilDescriptor::readMask

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 74 · prototype

```
uint32_t MTL::StencilDescriptor::readMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841221"></a>

## MTL::StencilDescriptor::setReadMask

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 75 · prototype

```
void MTL::StencilDescriptor::setReadMask(uint32_t readMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841222"></a>

## MTL::StencilDescriptor::writeMask

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 77 · prototype

```
uint32_t MTL::StencilDescriptor::writeMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841223"></a>

## MTL::StencilDescriptor::setWriteMask

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 78 · prototype

```
void MTL::StencilDescriptor::setWriteMask(uint32_t writeMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841224"></a>

## MTL::DepthStencilDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 84 · prototype

```
class:DepthStencilDescriptor * MTL::DepthStencilDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841252)

<a id="sym-1841225"></a>

## MTL::DepthStencilDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 86 · prototype

```
class:DepthStencilDescriptor * MTL::DepthStencilDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841253)

<a id="sym-1841226"></a>

## MTL::DepthStencilDescriptor::depthCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 88 · prototype

```
MTL::CompareFunction MTL::DepthStencilDescriptor::depthCompareFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841227"></a>

## MTL::DepthStencilDescriptor::setDepthCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 89 · prototype

```
void MTL::DepthStencilDescriptor::setDepthCompareFunction(MTL::CompareFunction depthCompareFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841228"></a>

## MTL::DepthStencilDescriptor::depthWriteEnabled

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 91 · prototype

```
bool MTL::DepthStencilDescriptor::depthWriteEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841229"></a>

## MTL::DepthStencilDescriptor::setDepthWriteEnabled

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 92 · prototype

```
void MTL::DepthStencilDescriptor::setDepthWriteEnabled(bool depthWriteEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841230"></a>

## MTL::DepthStencilDescriptor::frontFaceStencil

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 94 · prototype

```
class:StencilDescriptor * MTL::DepthStencilDescriptor::frontFaceStencil() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841258)

<a id="sym-1841231"></a>

## MTL::DepthStencilDescriptor::setFrontFaceStencil

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 95 · prototype

```
void MTL::DepthStencilDescriptor::setFrontFaceStencil(const class StencilDescriptor * frontFaceStencil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841232"></a>

## MTL::DepthStencilDescriptor::backFaceStencil

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 97 · prototype

```
class:StencilDescriptor * MTL::DepthStencilDescriptor::backFaceStencil() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841260)

<a id="sym-1841233"></a>

## MTL::DepthStencilDescriptor::setBackFaceStencil

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 98 · prototype

```
void MTL::DepthStencilDescriptor::setBackFaceStencil(const class StencilDescriptor * backFaceStencil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841234"></a>

## MTL::DepthStencilDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 100 · prototype

```
NS::String * MTL::DepthStencilDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841235"></a>

## MTL::DepthStencilDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 101 · prototype

```
void MTL::DepthStencilDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841236"></a>

## MTL::DepthStencilState::label

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 107 · prototype

```
NS::String * MTL::DepthStencilState::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841237"></a>

## MTL::DepthStencilState::device

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 109 · prototype

```
class:Device * MTL::DepthStencilState::device() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841265)

<a id="sym-1841238"></a>

## MTL::StencilDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 115 · function

```
_MTL_INLINE MTL::StencilDescriptor * MTL::StencilDescriptor::alloc()
```

Границы Ctags · строки 115–118

```
117 Возвращает NS::Object::alloc<MTL::StencilDescriptor>(_MTL_PRIVATE_CLS(MTLStencilDescriptor))
```

<a id="sym-1841239"></a>

## MTL::StencilDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 121 · function

```
_MTL_INLINE MTL::StencilDescriptor * MTL::StencilDescriptor::init()
```

Границы Ctags · строки 121–124

```
123 Возвращает NS::Object::init<MTL::StencilDescriptor>()
```

<a id="sym-1841240"></a>

## MTL::StencilDescriptor::stencilCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 127 · function

```
_MTL_INLINE MTL::CompareFunction MTL::StencilDescriptor::stencilCompareFunction() const
```

Границы Ctags · строки 127–130

```
129 Возвращает Object::sendMessage<MTL::CompareFunction>(this, _MTL_PRIVATE_SEL(stencilCompareFunction))
```

<a id="sym-1841241"></a>

## MTL::StencilDescriptor::setStencilCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 132 · function

```
_MTL_INLINE void MTL::StencilDescriptor::setStencilCompareFunction(MTL::CompareFunction stencilCompareFunction)
```

Границы Ctags · строки 132–135

```
134 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilCompareFunction_), stencilCompareFunction)
```

<a id="sym-1841242"></a>

## MTL::StencilDescriptor::stencilFailureOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 138 · function

```
_MTL_INLINE MTL::StencilOperation MTL::StencilDescriptor::stencilFailureOperation() const
```

Границы Ctags · строки 138–141

```
140 Возвращает Object::sendMessage<MTL::StencilOperation>(this, _MTL_PRIVATE_SEL(stencilFailureOperation))
```

<a id="sym-1841243"></a>

## MTL::StencilDescriptor::setStencilFailureOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 143 · function

```
_MTL_INLINE void MTL::StencilDescriptor::setStencilFailureOperation(MTL::StencilOperation stencilFailureOperation)
```

Границы Ctags · строки 143–146

```
145 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilFailureOperation_), stencilFailureOperation)
```

<a id="sym-1841244"></a>

## MTL::StencilDescriptor::depthFailureOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 149 · function

```
_MTL_INLINE MTL::StencilOperation MTL::StencilDescriptor::depthFailureOperation() const
```

Границы Ctags · строки 149–152

```
151 Возвращает Object::sendMessage<MTL::StencilOperation>(this, _MTL_PRIVATE_SEL(depthFailureOperation))
```

<a id="sym-1841245"></a>

## MTL::StencilDescriptor::setDepthFailureOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 154 · function

```
_MTL_INLINE void MTL::StencilDescriptor::setDepthFailureOperation(MTL::StencilOperation depthFailureOperation)
```

Границы Ctags · строки 154–157

```
156 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthFailureOperation_), depthFailureOperation)
```

<a id="sym-1841246"></a>

## MTL::StencilDescriptor::depthStencilPassOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 160 · function

```
_MTL_INLINE MTL::StencilOperation MTL::StencilDescriptor::depthStencilPassOperation() const
```

Границы Ctags · строки 160–163

```
162 Возвращает Object::sendMessage<MTL::StencilOperation>(this, _MTL_PRIVATE_SEL(depthStencilPassOperation))
```

<a id="sym-1841247"></a>

## MTL::StencilDescriptor::setDepthStencilPassOperation

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 165 · function

```
_MTL_INLINE void MTL::StencilDescriptor::setDepthStencilPassOperation(MTL::StencilOperation depthStencilPassOperation)
```

Границы Ctags · строки 165–168

```
167 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthStencilPassOperation_), depthStencilPassOperation)
```

<a id="sym-1841248"></a>

## MTL::StencilDescriptor::readMask

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 171 · function

```
_MTL_INLINE uint32_t MTL::StencilDescriptor::readMask() const
```

Границы Ctags · строки 171–174

```
173 Возвращает Object::sendMessage<uint32_t>(this, _MTL_PRIVATE_SEL(readMask))
```

<a id="sym-1841249"></a>

## MTL::StencilDescriptor::setReadMask

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 176 · function

```
_MTL_INLINE void MTL::StencilDescriptor::setReadMask(uint32_t readMask)
```

Границы Ctags · строки 176–179

```
178 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setReadMask_), readMask)
```

<a id="sym-1841250"></a>

## MTL::StencilDescriptor::writeMask

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 182 · function

```
_MTL_INLINE uint32_t MTL::StencilDescriptor::writeMask() const
```

Границы Ctags · строки 182–185

```
184 Возвращает Object::sendMessage<uint32_t>(this, _MTL_PRIVATE_SEL(writeMask))
```

<a id="sym-1841251"></a>

## MTL::StencilDescriptor::setWriteMask

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 187 · function

```
_MTL_INLINE void MTL::StencilDescriptor::setWriteMask(uint32_t writeMask)
```

Границы Ctags · строки 187–190

```
189 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setWriteMask_), writeMask)
```

<a id="sym-1841252"></a>

## MTL::DepthStencilDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 193 · function

```
_MTL_INLINE MTL::DepthStencilDescriptor * MTL::DepthStencilDescriptor::alloc()
```

Границы Ctags · строки 193–196

```
195 Возвращает NS::Object::alloc<MTL::DepthStencilDescriptor>(_MTL_PRIVATE_CLS(MTLDepthStencilDescriptor))
```

<a id="sym-1841253"></a>

## MTL::DepthStencilDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 199 · function

```
_MTL_INLINE MTL::DepthStencilDescriptor * MTL::DepthStencilDescriptor::init()
```

Границы Ctags · строки 199–202

```
201 Возвращает NS::Object::init<MTL::DepthStencilDescriptor>()
```

<a id="sym-1841254"></a>

## MTL::DepthStencilDescriptor::depthCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 205 · function

```
_MTL_INLINE MTL::CompareFunction MTL::DepthStencilDescriptor::depthCompareFunction() const
```

Границы Ctags · строки 205–208

```
207 Возвращает Object::sendMessage<MTL::CompareFunction>(this, _MTL_PRIVATE_SEL(depthCompareFunction))
```

<a id="sym-1841255"></a>

## MTL::DepthStencilDescriptor::setDepthCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 210 · function

```
_MTL_INLINE void MTL::DepthStencilDescriptor::setDepthCompareFunction(MTL::CompareFunction depthCompareFunction)
```

Границы Ctags · строки 210–213

```
212 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthCompareFunction_), depthCompareFunction)
```

<a id="sym-1841256"></a>

## MTL::DepthStencilDescriptor::depthWriteEnabled

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 216 · function

```
_MTL_INLINE bool MTL::DepthStencilDescriptor::depthWriteEnabled() const
```

Границы Ctags · строки 216–219

```
218 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isDepthWriteEnabled))
```

<a id="sym-1841257"></a>

## MTL::DepthStencilDescriptor::setDepthWriteEnabled

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 221 · function

```
_MTL_INLINE void MTL::DepthStencilDescriptor::setDepthWriteEnabled(bool depthWriteEnabled)
```

Границы Ctags · строки 221–224

```
223 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthWriteEnabled_), depthWriteEnabled)
```

<a id="sym-1841258"></a>

## MTL::DepthStencilDescriptor::frontFaceStencil

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 227 · function

```
_MTL_INLINE MTL::StencilDescriptor * MTL::DepthStencilDescriptor::frontFaceStencil() const
```

Границы Ctags · строки 227–230

```
229 Возвращает Object::sendMessage<MTL::StencilDescriptor*>(this, _MTL_PRIVATE_SEL(frontFaceStencil))
```

<a id="sym-1841259"></a>

## MTL::DepthStencilDescriptor::setFrontFaceStencil

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 232 · function

```
_MTL_INLINE void MTL::DepthStencilDescriptor::setFrontFaceStencil(const MTL::StencilDescriptor * frontFaceStencil)
```

Границы Ctags · строки 232–235

```
234 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFrontFaceStencil_), frontFaceStencil)
```

<a id="sym-1841260"></a>

## MTL::DepthStencilDescriptor::backFaceStencil

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 238 · function

```
_MTL_INLINE MTL::StencilDescriptor * MTL::DepthStencilDescriptor::backFaceStencil() const
```

Границы Ctags · строки 238–241

```
240 Возвращает Object::sendMessage<MTL::StencilDescriptor*>(this, _MTL_PRIVATE_SEL(backFaceStencil))
```

<a id="sym-1841261"></a>

## MTL::DepthStencilDescriptor::setBackFaceStencil

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 243 · function

```
_MTL_INLINE void MTL::DepthStencilDescriptor::setBackFaceStencil(const MTL::StencilDescriptor * backFaceStencil)
```

Границы Ctags · строки 243–246

```
245 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBackFaceStencil_), backFaceStencil)
```

<a id="sym-1841262"></a>

## MTL::DepthStencilDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 249 · function

```
_MTL_INLINE NS::String * MTL::DepthStencilDescriptor::label() const
```

Границы Ctags · строки 249–252

```
251 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841263"></a>

## MTL::DepthStencilDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 254 · function

```
_MTL_INLINE void MTL::DepthStencilDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 254–257

```
256 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1841264"></a>

## MTL::DepthStencilState::label

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 260 · function

```
_MTL_INLINE NS::String * MTL::DepthStencilState::label() const
```

Границы Ctags · строки 260–263

```
262 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841265"></a>

## MTL::DepthStencilState::device

Source/ThirdParty/MetalCPP/Metal/MTLDepthStencil.hpp, строка 266 · function

```
_MTL_INLINE MTL::Device * MTL::DepthStencilState::device() const
```

Границы Ctags · строки 266–269

```
268 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1841266"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 40 · function

```
MTL::_MTL_ENUM(NS::Integer,IOCompressionMethod)
```

AST с фрагментами · строки 40–46

```
41 Операция — IOCompressionMethodZlib = 0, IOCompressionMethodLZFSE = 1, IOCompressionMethodLZ4 = 2, IOCompressionMethodLZMA = 3, IOCompressionMethodLZBitmap = 4
```

<a id="sym-1841267"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 48 · function

```
MTL::_MTL_ENUM(NS::UInteger,FeatureSet)
```

AST с фрагментами · строки 48–86

```
49 Операция — FeatureSet_iOS_GPUFamily1_v1 = 0, FeatureSet_iOS_GPUFamily2_v1 = 1, FeatureSet_iOS_GPUFamily1_v2 = 2, FeatureSet_iOS_GPUFamily2_v2 = 3, FeatureSet_iOS_GPUFamily3_v1 = 4, FeatureSet_iOS_GPUFamily1_v3 = 5, FeatureSet_iOS_GPUFamily2_v3 = 6, FeatureSet_iOS_GPUFamily3_v2 = 7, FeatureSet_iOS_GPUFamily1_v4 = 8, FeatureSet_iOS_GPUFamily2_v4 = 9, FeatureSet_iOS_GPUFamily3_v3 = 10, FeatureSet_iOS_GPUFamily4_v1 = 11, FeatureSet_iOS_GPUFamily1_v5 = 12, FeatureSet_iOS_GPUFamily2_v5 = 13, FeatureSet_iOS_GPUFamily3_v4 = 14, FeatureSet_iOS_GPUFamily4_v2 = 15, FeatureSet_iOS_GPUFamily5_v1 = 16, FeatureSet_macOS_GPUFamily1_v1 = 10000, FeatureSet_OSX_GPUFamily1_v1 = 10000, FeatureSet_macOS_GPUFamily1_v2 = 10001, FeatureSet_OSX_GPUFamily1_v2 = 10001, FeatureSet_macOS_ReadWriteTextureTier2 = 10002, FeatureSet_OSX_ReadWriteTextureTier2 = 10002, FeatureSet_macOS_GPUFamily1_v3 = 10003, FeatureSet_macOS_GPUFamily1_v4 = 10004, FeatureSet_macOS_GPUFamily2_v1 = 10005, FeatureSet_watchOS_GPUFamily1_v1 = 20000, FeatureSet_WatchOS_GPUFamily1_v1 = 20000, FeatureSet_watchOS_GPUFamily2_v1 = 20001, FeatureSet_WatchOS_GPUFamily2_v1 = 20001, FeatureSet_tvOS_GPUFamily1_v1 = 30000, FeatureSet_TVOS_GPUFamily1_v1 = 30000, FeatureSet_tvOS_GPUFamily1_v2 = 30001, FeatureSet_tvOS_GPUFamily1_v3 = 30002, FeatureSet_tvOS_GPUFamily2_v1 = 30003, FeatureSet_tvOS_GPUFamily1_v4 = 30004, FeatureSet_tvOS_GPUFamily2_v2 = 30005
```

<a id="sym-1841268"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 88 · function

```
MTL::_MTL_ENUM(NS::Integer,GPUFamily)
```

AST с фрагментами · строки 88–106

```
89 Операция — GPUFamilyApple1 = 1001, GPUFamilyApple2 = 1002, GPUFamilyApple3 = 1003, GPUFamilyApple4 = 1004, GPUFamilyApple5 = 1005, GPUFamilyApple6 = 1006, GPUFamilyApple7 = 1007, GPUFamilyApple8 = 1008, GPUFamilyApple9 = 1009, GPUFamilyMac1 = 2001, GPUFamilyMac2 = 2002, GPUFamilyCommon1 = 3001, GPUFamilyCommon2 = 3002, GPUFamilyCommon3 = 3003, GPUFamilyMacCatalyst1 = 4001, GPUFamilyMacCatalyst2 = 4002, GPUFamilyMetal3 = 5001
```

<a id="sym-1841269"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 108 · function

```
MTL::_MTL_ENUM(NS::UInteger,DeviceLocation)
```

AST с фрагментами · строки 108–113

```
109 Операция — DeviceLocationBuiltIn = 0, DeviceLocationSlot = 1, DeviceLocationExternal = 2, DeviceLocationUnspecified = NS::UIntegerMax
```

<a id="sym-1841270"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 115 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,PipelineOption)
```

AST с фрагментами · строки 115–121

```
116 Операция — PipelineOptionNone = 0, PipelineOptionArgumentInfo = 1, PipelineOptionBindingInfo = 1, PipelineOptionBufferTypeInfo = 2, PipelineOptionFailOnBinaryArchiveMiss = 4
```

<a id="sym-1841271"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 123 · function

```
MTL::_MTL_ENUM(NS::UInteger,ReadWriteTextureTier)
```

AST с фрагментами · строки 123–127

```
124 Операция — ReadWriteTextureTierNone = 0, ReadWriteTextureTier1 = 1, ReadWriteTextureTier2 = 2
```

<a id="sym-1841272"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 129 · function

```
MTL::_MTL_ENUM(NS::UInteger,ArgumentBuffersTier)
```

AST с фрагментами · строки 129–132

```
130 Фрагмент с неоднозначным синтаксисом — ArgumentBuffersTier1 = 0, ArgumentBuffersTier2 = 1,
```

<a id="sym-1841273"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 134 · function

```
MTL::_MTL_ENUM(NS::UInteger,SparseTextureRegionAlignmentMode)
```

AST с фрагментами · строки 134–137

```
135 Фрагмент с неоднозначным синтаксисом — SparseTextureRegionAlignmentModeOutward = 0, SparseTextureRegionAlignmentModeInward = 1,
```

<a id="sym-1841274"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 139 · function

```
MTL::_MTL_ENUM(NS::Integer,SparsePageSize)
```

AST с фрагментами · строки 139–143

```
140 Операция — SparsePageSize16 = 101, SparsePageSize64 = 102, SparsePageSize256 = 103
```

<a id="sym-1841275"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 152 · function

```
MTL::_MTL_ENUM(NS::UInteger,CounterSamplingPoint)
```

AST с фрагментами · строки 152–158

```
153 Операция — CounterSamplingPointAtStageBoundary = 0, CounterSamplingPointAtDrawBoundary = 1, CounterSamplingPointAtDispatchBoundary = 2, CounterSamplingPointAtTileDispatchBoundary = 3, CounterSamplingPointAtBlitBoundary = 4
```

<a id="sym-1841276"></a>

## MTL::ArgumentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 169 · prototype

```
class:ArgumentDescriptor * MTL::ArgumentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841431)

<a id="sym-1841277"></a>

## MTL::ArgumentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 171 · prototype

```
class:ArgumentDescriptor * MTL::ArgumentDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841432)

<a id="sym-1841278"></a>

## MTL::ArgumentDescriptor::argumentDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 173 · prototype

```
class:ArgumentDescriptor * MTL::ArgumentDescriptor::argumentDescriptor()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841433)

<a id="sym-1841279"></a>

## MTL::ArgumentDescriptor::dataType

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 175 · prototype

```
MTL::DataType MTL::ArgumentDescriptor::dataType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841280"></a>

## MTL::ArgumentDescriptor::setDataType

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 176 · prototype

```
void MTL::ArgumentDescriptor::setDataType(MTL::DataType dataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841281"></a>

## MTL::ArgumentDescriptor::index

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 178 · prototype

```
NS::UInteger MTL::ArgumentDescriptor::index() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841282"></a>

## MTL::ArgumentDescriptor::setIndex

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 179 · prototype

```
void MTL::ArgumentDescriptor::setIndex(NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841283"></a>

## MTL::ArgumentDescriptor::arrayLength

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 181 · prototype

```
NS::UInteger MTL::ArgumentDescriptor::arrayLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841284"></a>

## MTL::ArgumentDescriptor::setArrayLength

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 182 · prototype

```
void MTL::ArgumentDescriptor::setArrayLength(NS::UInteger arrayLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841285"></a>

## MTL::ArgumentDescriptor::access

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 184 · prototype

```
MTL::BindingAccess MTL::ArgumentDescriptor::access() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841286"></a>

## MTL::ArgumentDescriptor::setAccess

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 185 · prototype

```
void MTL::ArgumentDescriptor::setAccess(MTL::BindingAccess access)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841287"></a>

## MTL::ArgumentDescriptor::textureType

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 187 · prototype

```
MTL::TextureType MTL::ArgumentDescriptor::textureType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841288"></a>

## MTL::ArgumentDescriptor::setTextureType

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 188 · prototype

```
void MTL::ArgumentDescriptor::setTextureType(MTL::TextureType textureType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841289"></a>

## MTL::ArgumentDescriptor::constantBlockAlignment

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 190 · prototype

```
NS::UInteger MTL::ArgumentDescriptor::constantBlockAlignment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841290"></a>

## MTL::ArgumentDescriptor::setConstantBlockAlignment

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 191 · prototype

```
void MTL::ArgumentDescriptor::setConstantBlockAlignment(NS::UInteger constantBlockAlignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841291"></a>

## MTL::Architecture::alloc

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 197 · prototype

```
class:Architecture * MTL::Architecture::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841446)

<a id="sym-1841292"></a>

## MTL::Architecture::init

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 199 · prototype

```
class:Architecture * MTL::Architecture::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841447)

<a id="sym-1841293"></a>

## MTL::Architecture::name

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 201 · prototype

```
NS::String * MTL::Architecture::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841294"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 205 · prototype

```
MTL::_MTL_CONST(DeviceNotificationName,DeviceWasAddedNotification)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841295"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 206 · prototype

```
MTL::_MTL_CONST(DeviceNotificationName,DeviceRemovalRequestedNotification)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841296"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 207 · prototype

```
MTL::_MTL_CONST(DeviceNotificationName,DeviceWasRemovedNotification)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841297"></a>

## MTL::_MTL_CONST

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 208 · prototype

```
MTL::_MTL_CONST(NS::ErrorUserInfoKey,CommandBufferEncoderInfoErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2070)

<a id="sym-1841298"></a>

## MTL::CreateSystemDefaultDevice

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 240 · prototype

```
MTL::Device * MTL::CreateSystemDefaultDevice()
```

Реализация для этой записи пока не установлена.

<a id="sym-1841299"></a>

## MTL::CopyAllDevices

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 242 · prototype

```
NS::Array * MTL::CopyAllDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1841300"></a>

## MTL::CopyAllDevicesWithObserver

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 244 · prototype

```
NS::Array * MTL::CopyAllDevicesWithObserver(NS::Object ** pOutObserver,DeviceNotificationHandlerBlock handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841301"></a>

## MTL::CopyAllDevicesWithObserver

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 246 · prototype

```
NS::Array * MTL::CopyAllDevicesWithObserver(NS::Object ** pOutObserver,const DeviceNotificationHandlerFunction & handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841302"></a>

## MTL::RemoveDeviceObserver

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 248 · prototype

```
void MTL::RemoveDeviceObserver(const NS::Object * pObserver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841303"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 253 · prototype

```
void MTL::Device::newLibrary(const NS::String * pSource,const class CompileOptions * pOptions,const NewLibraryCompletionHandlerFunction & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841304"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 255 · prototype

```
void MTL::Device::newLibrary(const class StitchedLibraryDescriptor * pDescriptor,const MTL::NewLibraryCompletionHandlerFunction & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841305"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 257 · prototype

```
void MTL::Device::newRenderPipelineState(const class RenderPipelineDescriptor * pDescriptor,const NewRenderPipelineStateCompletionHandlerFunction & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841306"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 259 · prototype

```
void MTL::Device::newRenderPipelineState(const class RenderPipelineDescriptor * pDescriptor,PipelineOption options,const NewRenderPipelineStateWithReflectionCompletionHandlerFunction & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841307"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 261 · prototype

```
void MTL::Device::newRenderPipelineState(const class TileRenderPipelineDescriptor * pDescriptor,PipelineOption options,const NewRenderPipelineStateWithReflectionCompletionHandlerFunction & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841308"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 263 · prototype

```
void MTL::Device::newComputePipelineState(const class Function * pFunction,const NewComputePipelineStateCompletionHandlerFunction & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841309"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 265 · prototype

```
void MTL::Device::newComputePipelineState(const class Function * pFunction,PipelineOption options,const NewComputePipelineStateWithReflectionCompletionHandlerFunction & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841310"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 267 · prototype

```
void MTL::Device::newComputePipelineState(const class ComputePipelineDescriptor * pDescriptor,PipelineOption options,const NewComputePipelineStateWithReflectionCompletionHandlerFunction & completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841311"></a>

## MTL::Device::isHeadless

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 269 · prototype

```
bool MTL::Device::isHeadless() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841312"></a>

## MTL::Device::name

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 271 · prototype

```
NS::String * MTL::Device::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841313"></a>

## MTL::Device::registryID

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 273 · prototype

```
uint64_t MTL::Device::registryID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841314"></a>

## MTL::Device::architecture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 275 · prototype

```
class:Architecture * MTL::Device::architecture() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841473)

<a id="sym-1841315"></a>

## MTL::Device::maxThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 277 · prototype

```
MTL::Size MTL::Device::maxThreadsPerThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841316"></a>

## MTL::Device::lowPower

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 279 · prototype

```
bool MTL::Device::lowPower() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841317"></a>

## MTL::Device::headless

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 281 · prototype

```
bool MTL::Device::headless() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 733](symbols-1842.md#sym-1841470)

<a id="sym-1841318"></a>

## MTL::Device::removable

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 283 · prototype

```
bool MTL::Device::removable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841319"></a>

## MTL::Device::hasUnifiedMemory

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 285 · prototype

```
bool MTL::Device::hasUnifiedMemory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841320"></a>

## MTL::Device::recommendedMaxWorkingSetSize

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 287 · prototype

```
uint64_t MTL::Device::recommendedMaxWorkingSetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841321"></a>

## MTL::Device::location

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 289 · prototype

```
MTL::DeviceLocation MTL::Device::location() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841322"></a>

## MTL::Device::locationNumber

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 291 · prototype

```
NS::UInteger MTL::Device::locationNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841323"></a>

## MTL::Device::maxTransferRate

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 293 · prototype

```
uint64_t MTL::Device::maxTransferRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841324"></a>

## MTL::Device::depth24Stencil8PixelFormatSupported

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 295 · prototype

```
bool MTL::Device::depth24Stencil8PixelFormatSupported() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841325"></a>

## MTL::Device::readWriteTextureSupport

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 297 · prototype

```
MTL::ReadWriteTextureTier MTL::Device::readWriteTextureSupport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841326"></a>

## MTL::Device::argumentBuffersSupport

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 299 · prototype

```
MTL::ArgumentBuffersTier MTL::Device::argumentBuffersSupport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841327"></a>

## MTL::Device::rasterOrderGroupsSupported

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 301 · prototype

```
bool MTL::Device::rasterOrderGroupsSupported() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841328"></a>

## MTL::Device::supports32BitFloatFiltering

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 303 · prototype

```
bool MTL::Device::supports32BitFloatFiltering() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841329"></a>

## MTL::Device::supports32BitMSAA

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 305 · prototype

```
bool MTL::Device::supports32BitMSAA() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841330"></a>

## MTL::Device::supportsQueryTextureLOD

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 307 · prototype

```
bool MTL::Device::supportsQueryTextureLOD() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841331"></a>

## MTL::Device::supportsBCTextureCompression

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 309 · prototype

```
bool MTL::Device::supportsBCTextureCompression() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841332"></a>

## MTL::Device::supportsPullModelInterpolation

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 311 · prototype

```
bool MTL::Device::supportsPullModelInterpolation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841333"></a>

## MTL::Device::barycentricCoordsSupported

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 313 · prototype

```
bool MTL::Device::barycentricCoordsSupported() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841334"></a>

## MTL::Device::supportsShaderBarycentricCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 315 · prototype

```
bool MTL::Device::supportsShaderBarycentricCoordinates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841335"></a>

## MTL::Device::currentAllocatedSize

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 317 · prototype

```
NS::UInteger MTL::Device::currentAllocatedSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841336"></a>

## MTL::Device::newLogState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 319 · prototype

```
class:LogState * MTL::Device::newLogState(const class LogStateDescriptor * descriptor,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841337"></a>

## MTL::Device::newCommandQueue

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 321 · prototype

```
class:CommandQueue * MTL::Device::newCommandQueue()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841496)

<a id="sym-1841338"></a>

## MTL::Device::newCommandQueue

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 323 · prototype

```
class:CommandQueue * MTL::Device::newCommandQueue(NS::UInteger maxCommandBufferCount)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841497)

<a id="sym-1841339"></a>

## MTL::Device::newCommandQueue

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 325 · prototype

```
class:CommandQueue * MTL::Device::newCommandQueue(const class CommandQueueDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841340"></a>

## MTL::Device::heapTextureSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 327 · prototype

```
MTL::SizeAndAlign MTL::Device::heapTextureSizeAndAlign(const class TextureDescriptor * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841341"></a>

## MTL::Device::heapBufferSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 329 · prototype

```
MTL::SizeAndAlign MTL::Device::heapBufferSizeAndAlign(NS::UInteger length,MTL::ResourceOptions options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841342"></a>

## MTL::Device::newHeap

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 331 · prototype

```
class:Heap * MTL::Device::newHeap(const class HeapDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841343"></a>

## MTL::Device::newBuffer

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 333 · prototype

```
class:Buffer * MTL::Device::newBuffer(NS::UInteger length,MTL::ResourceOptions options)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841502)

<a id="sym-1841344"></a>

## MTL::Device::newBuffer

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 335 · prototype

```
class:Buffer * MTL::Device::newBuffer(const void * pointer,NS::UInteger length,MTL::ResourceOptions options)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841503)

<a id="sym-1841345"></a>

## MTL::Device::newDepthStencilState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 339 · prototype

```
class:DepthStencilState * MTL::Device::newDepthStencilState(const class DepthStencilDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841346"></a>

## MTL::Device::newTexture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 341 · prototype

```
class:Texture * MTL::Device::newTexture(const class TextureDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841347"></a>

## MTL::Device::newTexture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 343 · prototype

```
class:Texture * MTL::Device::newTexture(const class TextureDescriptor * descriptor,const IOSurfaceRef iosurface,NS::UInteger plane)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841348"></a>

## MTL::Device::newSharedTexture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 345 · prototype

```
class:Texture * MTL::Device::newSharedTexture(const class TextureDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841349"></a>

## MTL::Device::newSharedTexture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 347 · prototype

```
class:Texture * MTL::Device::newSharedTexture(const class SharedTextureHandle * sharedHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841350"></a>

## MTL::Device::newSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 349 · prototype

```
class:SamplerState * MTL::Device::newSamplerState(const class SamplerDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841351"></a>

## MTL::Device::newDefaultLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 351 · prototype

```
class:Library * MTL::Device::newDefaultLibrary()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841510)

<a id="sym-1841352"></a>

## MTL::Device::newDefaultLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 353 · prototype

```
class:Library * MTL::Device::newDefaultLibrary(const NS::Bundle * bundle,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841511)

<a id="sym-1841353"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 355 · prototype

```
class:Library * MTL::Device::newLibrary(const NS::String * filepath,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841512)

<a id="sym-1841354"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 357 · prototype

```
class:Library * MTL::Device::newLibrary(const NS::URL * url,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841513)

<a id="sym-1841355"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 359 · prototype

```
class:Library * MTL::Device::newLibrary(const dispatch_data_t data,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841514)

<a id="sym-1841356"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 361 · prototype

```
class:Library * MTL::Device::newLibrary(const NS::String * source,const class CompileOptions * options,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841357"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 363 · prototype

```
void MTL::Device::newLibrary(const NS::String * source,const class CompileOptions * options,const MTL::NewLibraryCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841358"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 365 · prototype

```
class:Library * MTL::Device::newLibrary(const class StitchedLibraryDescriptor * descriptor,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841359"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 367 · prototype

```
void MTL::Device::newLibrary(const class StitchedLibraryDescriptor * descriptor,const MTL::NewLibraryCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841360"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 369 · prototype

```
class:RenderPipelineState * MTL::Device::newRenderPipelineState(const class RenderPipelineDescriptor * descriptor,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841361"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 371 · prototype

```
class:RenderPipelineState * MTL::Device::newRenderPipelineState(const class RenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::AutoreleasedRenderPipelineReflection * reflection,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841362"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 373 · prototype

```
void MTL::Device::newRenderPipelineState(const class RenderPipelineDescriptor * descriptor,const MTL::NewRenderPipelineStateCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841363"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 375 · prototype

```
void MTL::Device::newRenderPipelineState(const class RenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::NewRenderPipelineStateWithReflectionCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841364"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 377 · prototype

```
class:ComputePipelineState * MTL::Device::newComputePipelineState(const class Function * computeFunction,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841365"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 379 · prototype

```
class:ComputePipelineState * MTL::Device::newComputePipelineState(const class Function * computeFunction,MTL::PipelineOption options,const MTL::AutoreleasedComputePipelineReflection * reflection,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841366"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 381 · prototype

```
void MTL::Device::newComputePipelineState(const class Function * computeFunction,const MTL::NewComputePipelineStateCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841367"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 383 · prototype

```
void MTL::Device::newComputePipelineState(const class Function * computeFunction,MTL::PipelineOption options,const MTL::NewComputePipelineStateWithReflectionCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841368"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 385 · prototype

```
class:ComputePipelineState * MTL::Device::newComputePipelineState(const class ComputePipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::AutoreleasedComputePipelineReflection * reflection,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841369"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 387 · prototype

```
void MTL::Device::newComputePipelineState(const class ComputePipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::NewComputePipelineStateWithReflectionCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841370"></a>

## MTL::Device::newFence

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 389 · prototype

```
class:Fence * MTL::Device::newFence()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841529)

<a id="sym-1841371"></a>

## MTL::Device::supportsFeatureSet

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 391 · prototype

```
bool MTL::Device::supportsFeatureSet(MTL::FeatureSet featureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841372"></a>

## MTL::Device::supportsFamily

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 393 · prototype

```
bool MTL::Device::supportsFamily(MTL::GPUFamily gpuFamily)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841373"></a>

## MTL::Device::supportsTextureSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 395 · prototype

```
bool MTL::Device::supportsTextureSampleCount(NS::UInteger sampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841374"></a>

## MTL::Device::minimumLinearTextureAlignmentForPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 397 · prototype

```
NS::UInteger MTL::Device::minimumLinearTextureAlignmentForPixelFormat(MTL::PixelFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841375"></a>

## MTL::Device::minimumTextureBufferAlignmentForPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 399 · prototype

```
NS::UInteger MTL::Device::minimumTextureBufferAlignmentForPixelFormat(MTL::PixelFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841376"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 401 · prototype

```
class:RenderPipelineState * MTL::Device::newRenderPipelineState(const class TileRenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::AutoreleasedRenderPipelineReflection * reflection,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841377"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 403 · prototype

```
void MTL::Device::newRenderPipelineState(const class TileRenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::NewRenderPipelineStateWithReflectionCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841378"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 405 · prototype

```
class:RenderPipelineState * MTL::Device::newRenderPipelineState(const class MeshRenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::AutoreleasedRenderPipelineReflection * reflection,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841379"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 407 · prototype

```
void MTL::Device::newRenderPipelineState(const class MeshRenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::NewRenderPipelineStateWithReflectionCompletionHandler completionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841380"></a>

## MTL::Device::maxThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 409 · prototype

```
NS::UInteger MTL::Device::maxThreadgroupMemoryLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841381"></a>

## MTL::Device::maxArgumentBufferSamplerCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 411 · prototype

```
NS::UInteger MTL::Device::maxArgumentBufferSamplerCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841382"></a>

## MTL::Device::programmableSamplePositionsSupported

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 413 · prototype

```
bool MTL::Device::programmableSamplePositionsSupported() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841383"></a>

## MTL::Device::getDefaultSamplePositions

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 415 · prototype

```
void MTL::Device::getDefaultSamplePositions(MTL::SamplePosition * positions,NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841384"></a>

## MTL::Device::newArgumentEncoder

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 417 · prototype

```
class:ArgumentEncoder * MTL::Device::newArgumentEncoder(const NS::Array * arguments)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841543)

<a id="sym-1841385"></a>

## MTL::Device::supportsRasterizationRateMap

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 419 · prototype

```
bool MTL::Device::supportsRasterizationRateMap(NS::UInteger layerCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841386"></a>

## MTL::Device::newRasterizationRateMap

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 421 · prototype

```
class:RasterizationRateMap * MTL::Device::newRasterizationRateMap(const class RasterizationRateMapDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841387"></a>

## MTL::Device::newIndirectCommandBuffer

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 423 · prototype

```
class:IndirectCommandBuffer * MTL::Device::newIndirectCommandBuffer(const class IndirectCommandBufferDescriptor * descriptor,NS::UInteger maxCount,MTL::ResourceOptions options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841388"></a>

## MTL::Device::newEvent

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 425 · prototype

```
class:Event * MTL::Device::newEvent()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841547)

<a id="sym-1841389"></a>

## MTL::Device::newSharedEvent

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 427 · prototype

```
class:SharedEvent * MTL::Device::newSharedEvent()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841548)

<a id="sym-1841390"></a>

## MTL::Device::newSharedEvent

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 429 · prototype

```
class:SharedEvent * MTL::Device::newSharedEvent(const class SharedEventHandle * sharedEventHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841391"></a>

## MTL::Device::peerGroupID

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 431 · prototype

```
uint64_t MTL::Device::peerGroupID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841392"></a>

## MTL::Device::peerIndex

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 433 · prototype

```
uint32_t MTL::Device::peerIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841393"></a>

## MTL::Device::peerCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 435 · prototype

```
uint32_t MTL::Device::peerCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841394"></a>

## MTL::Device::newIOHandle

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 437 · prototype

```
class:IOFileHandle * MTL::Device::newIOHandle(const NS::URL * url,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841553)

<a id="sym-1841395"></a>

## MTL::Device::newIOCommandQueue

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 439 · prototype

```
class:IOCommandQueue * MTL::Device::newIOCommandQueue(const class IOCommandQueueDescriptor * descriptor,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841396"></a>

## MTL::Device::newIOHandle

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 441 · prototype

```
class:IOFileHandle * MTL::Device::newIOHandle(const NS::URL * url,MTL::IOCompressionMethod compressionMethod,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841555)

<a id="sym-1841397"></a>

## MTL::Device::newIOFileHandle

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 443 · prototype

```
class:IOFileHandle * MTL::Device::newIOFileHandle(const NS::URL * url,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841556)

<a id="sym-1841398"></a>

## MTL::Device::newIOFileHandle

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 445 · prototype

```
class:IOFileHandle * MTL::Device::newIOFileHandle(const NS::URL * url,MTL::IOCompressionMethod compressionMethod,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841557)

<a id="sym-1841399"></a>

## MTL::Device::sparseTileSize

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 447 · prototype

```
MTL::Size MTL::Device::sparseTileSize(MTL::TextureType textureType,MTL::PixelFormat pixelFormat,NS::UInteger sampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841400"></a>

## MTL::Device::sparseTileSizeInBytes

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 449 · prototype

```
NS::UInteger MTL::Device::sparseTileSizeInBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841401"></a>

## MTL::Device::convertSparsePixelRegions

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 451 · prototype

```
void MTL::Device::convertSparsePixelRegions(const MTL::Region * pixelRegions,MTL::Region * tileRegions,MTL::Size tileSize,MTL::SparseTextureRegionAlignmentMode mode,NS::UInteger numRegions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841402"></a>

## MTL::Device::convertSparseTileRegions

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 453 · prototype

```
void MTL::Device::convertSparseTileRegions(const MTL::Region * tileRegions,MTL::Region * pixelRegions,MTL::Size tileSize,NS::UInteger numRegions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841403"></a>

## MTL::Device::sparseTileSizeInBytes

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 455 · prototype

```
NS::UInteger MTL::Device::sparseTileSizeInBytes(MTL::SparsePageSize sparsePageSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841404"></a>

## MTL::Device::sparseTileSize

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 457 · prototype

```
MTL::Size MTL::Device::sparseTileSize(MTL::TextureType textureType,MTL::PixelFormat pixelFormat,NS::UInteger sampleCount,MTL::SparsePageSize sparsePageSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841405"></a>

## MTL::Device::maxBufferLength

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 459 · prototype

```
NS::UInteger MTL::Device::maxBufferLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841406"></a>

## MTL::Device::counterSets

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 461 · prototype

```
NS::Array * MTL::Device::counterSets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841407"></a>

## MTL::Device::newCounterSampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 463 · prototype

```
class:CounterSampleBuffer * MTL::Device::newCounterSampleBuffer(const class CounterSampleBufferDescriptor * descriptor,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841408"></a>

## MTL::Device::sampleTimestamps

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 465 · prototype

```
void MTL::Device::sampleTimestamps(MTL::Timestamp * cpuTimestamp,MTL::Timestamp * gpuTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841409"></a>

## MTL::Device::newArgumentEncoder

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 467 · prototype

```
class:ArgumentEncoder * MTL::Device::newArgumentEncoder(const class BufferBinding * bufferBinding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841410"></a>

## MTL::Device::supportsCounterSampling

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 469 · prototype

```
bool MTL::Device::supportsCounterSampling(MTL::CounterSamplingPoint samplingPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841411"></a>

## MTL::Device::supportsVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 471 · prototype

```
bool MTL::Device::supportsVertexAmplificationCount(NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841412"></a>

## MTL::Device::supportsDynamicLibraries

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 473 · prototype

```
bool MTL::Device::supportsDynamicLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841413"></a>

## MTL::Device::supportsRenderDynamicLibraries

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 475 · prototype

```
bool MTL::Device::supportsRenderDynamicLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841414"></a>

## MTL::Device::newDynamicLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 477 · prototype

```
class:DynamicLibrary * MTL::Device::newDynamicLibrary(const class Library * library,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841415"></a>

## MTL::Device::newDynamicLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 479 · prototype

```
class:DynamicLibrary * MTL::Device::newDynamicLibrary(const NS::URL * url,NS::Error ** error)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841574)

<a id="sym-1841416"></a>

## MTL::Device::newBinaryArchive

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 481 · prototype

```
class:BinaryArchive * MTL::Device::newBinaryArchive(const class BinaryArchiveDescriptor * descriptor,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841417"></a>

## MTL::Device::supportsRaytracing

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 483 · prototype

```
bool MTL::Device::supportsRaytracing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841418"></a>

## MTL::Device::accelerationStructureSizes

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 485 · prototype

```
MTL::AccelerationStructureSizes MTL::Device::accelerationStructureSizes(const class AccelerationStructureDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841419"></a>

## MTL::Device::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 487 · prototype

```
class:AccelerationStructure * MTL::Device::newAccelerationStructure(NS::UInteger size)
```

[Разбор связанной реализации](symbols-1842.md#sym-1841578)

<a id="sym-1841420"></a>

## MTL::Device::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 489 · prototype

```
class:AccelerationStructure * MTL::Device::newAccelerationStructure(const class AccelerationStructureDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841421"></a>

## MTL::Device::heapAccelerationStructureSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 491 · prototype

```
MTL::SizeAndAlign MTL::Device::heapAccelerationStructureSizeAndAlign(NS::UInteger size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841422"></a>

## MTL::Device::heapAccelerationStructureSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 493 · prototype

```
MTL::SizeAndAlign MTL::Device::heapAccelerationStructureSizeAndAlign(const class AccelerationStructureDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841423"></a>

## MTL::Device::supportsFunctionPointers

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 495 · prototype

```
bool MTL::Device::supportsFunctionPointers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841424"></a>

## MTL::Device::supportsFunctionPointersFromRender

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 497 · prototype

```
bool MTL::Device::supportsFunctionPointersFromRender() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841425"></a>

## MTL::Device::supportsRaytracingFromRender

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 499 · prototype

```
bool MTL::Device::supportsRaytracingFromRender() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841426"></a>

## MTL::Device::supportsPrimitiveMotionBlur

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 501 · prototype

```
bool MTL::Device::supportsPrimitiveMotionBlur() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841427"></a>

## MTL::Device::shouldMaximizeConcurrentCompilation

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 503 · prototype

```
bool MTL::Device::shouldMaximizeConcurrentCompilation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841428"></a>

## MTL::Device::setShouldMaximizeConcurrentCompilation

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 504 · prototype

```
void MTL::Device::setShouldMaximizeConcurrentCompilation(bool shouldMaximizeConcurrentCompilation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841429"></a>

## MTL::Device::maximumConcurrentCompilationTaskCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 506 · prototype

```
NS::UInteger MTL::Device::maximumConcurrentCompilationTaskCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841430"></a>

## MTL::Device::newResidencySet

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 508 · prototype

```
class:ResidencySet * MTL::Device::newResidencySet(const class ResidencySetDescriptor * desc,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841431"></a>

## MTL::ArgumentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 514 · function

```
_MTL_INLINE MTL::ArgumentDescriptor * MTL::ArgumentDescriptor::alloc()
```

Границы Ctags · строки 514–517

```
516 Возвращает NS::Object::alloc<MTL::ArgumentDescriptor>(_MTL_PRIVATE_CLS(MTLArgumentDescriptor))
```

<a id="sym-1841432"></a>

## MTL::ArgumentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 520 · function

```
_MTL_INLINE MTL::ArgumentDescriptor * MTL::ArgumentDescriptor::init()
```

Границы Ctags · строки 520–523

```
522 Возвращает NS::Object::init<MTL::ArgumentDescriptor>()
```

<a id="sym-1841433"></a>

## MTL::ArgumentDescriptor::argumentDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 526 · function

```
_MTL_INLINE MTL::ArgumentDescriptor * MTL::ArgumentDescriptor::argumentDescriptor()
```

Границы Ctags · строки 526–529

```
528 Возвращает Object::sendMessage<MTL::ArgumentDescriptor*>(_MTL_PRIVATE_CLS(MTLArgumentDescriptor), _MTL_PRIVATE_SEL(argumentDescriptor))
```

<a id="sym-1841434"></a>

## MTL::ArgumentDescriptor::dataType

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 532 · function

```
_MTL_INLINE MTL::DataType MTL::ArgumentDescriptor::dataType() const
```

Границы Ctags · строки 532–535

```
534 Возвращает Object::sendMessage<MTL::DataType>(this, _MTL_PRIVATE_SEL(dataType))
```

<a id="sym-1841435"></a>

## MTL::ArgumentDescriptor::setDataType

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 537 · function

```
_MTL_INLINE void MTL::ArgumentDescriptor::setDataType(MTL::DataType dataType)
```

Границы Ctags · строки 537–540

```
539 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDataType_), dataType)
```

<a id="sym-1841436"></a>

## MTL::ArgumentDescriptor::index

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 543 · function

```
_MTL_INLINE NS::UInteger MTL::ArgumentDescriptor::index() const
```

Границы Ctags · строки 543–546

```
545 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(index))
```

<a id="sym-1841437"></a>

## MTL::ArgumentDescriptor::setIndex

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 548 · function

```
_MTL_INLINE void MTL::ArgumentDescriptor::setIndex(NS::UInteger index)
```

Границы Ctags · строки 548–551

```
550 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setIndex_), index)
```

<a id="sym-1841438"></a>

## MTL::ArgumentDescriptor::arrayLength

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 554 · function

```
_MTL_INLINE NS::UInteger MTL::ArgumentDescriptor::arrayLength() const
```

Границы Ctags · строки 554–557

```
556 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(arrayLength))
```

<a id="sym-1841439"></a>

## MTL::ArgumentDescriptor::setArrayLength

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 559 · function

```
_MTL_INLINE void MTL::ArgumentDescriptor::setArrayLength(NS::UInteger arrayLength)
```

Границы Ctags · строки 559–562

```
561 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setArrayLength_), arrayLength)
```

<a id="sym-1841440"></a>

## MTL::ArgumentDescriptor::access

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 565 · function

```
_MTL_INLINE MTL::BindingAccess MTL::ArgumentDescriptor::access() const
```

Границы Ctags · строки 565–568

```
567 Возвращает Object::sendMessage<MTL::BindingAccess>(this, _MTL_PRIVATE_SEL(access))
```

<a id="sym-1841441"></a>

## MTL::ArgumentDescriptor::setAccess

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 570 · function

```
_MTL_INLINE void MTL::ArgumentDescriptor::setAccess(MTL::BindingAccess access)
```

Границы Ctags · строки 570–573

```
572 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAccess_), access)
```

<a id="sym-1841442"></a>

## MTL::ArgumentDescriptor::textureType

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 576 · function

```
_MTL_INLINE MTL::TextureType MTL::ArgumentDescriptor::textureType() const
```

Границы Ctags · строки 576–579

```
578 Возвращает Object::sendMessage<MTL::TextureType>(this, _MTL_PRIVATE_SEL(textureType))
```

<a id="sym-1841443"></a>

## MTL::ArgumentDescriptor::setTextureType

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 581 · function

```
_MTL_INLINE void MTL::ArgumentDescriptor::setTextureType(MTL::TextureType textureType)
```

Границы Ctags · строки 581–584

```
583 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTextureType_), textureType)
```

<a id="sym-1841444"></a>

## MTL::ArgumentDescriptor::constantBlockAlignment

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 587 · function

```
_MTL_INLINE NS::UInteger MTL::ArgumentDescriptor::constantBlockAlignment() const
```

Границы Ctags · строки 587–590

```
589 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(constantBlockAlignment))
```

<a id="sym-1841445"></a>

## MTL::ArgumentDescriptor::setConstantBlockAlignment

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 592 · function

```
_MTL_INLINE void MTL::ArgumentDescriptor::setConstantBlockAlignment(NS::UInteger constantBlockAlignment)
```

Границы Ctags · строки 592–595

```
594 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setConstantBlockAlignment_), constantBlockAlignment)
```

<a id="sym-1841446"></a>

## MTL::Architecture::alloc

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 598 · function

```
_MTL_INLINE MTL::Architecture * MTL::Architecture::alloc()
```

Границы Ctags · строки 598–601

```
600 Возвращает NS::Object::alloc<MTL::Architecture>(_MTL_PRIVATE_CLS(MTLArchitecture))
```

<a id="sym-1841447"></a>

## MTL::Architecture::init

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 604 · function

```
_MTL_INLINE MTL::Architecture * MTL::Architecture::init()
```

Границы Ctags · строки 604–607

```
606 Возвращает NS::Object::init<MTL::Architecture>()
```

<a id="sym-1841448"></a>

## MTL::Architecture::name

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 610 · function

```
_MTL_INLINE NS::String * MTL::Architecture::name() const
```

Границы Ctags · строки 610–613

```
612 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1841449"></a>

## _MTL_PRIVATE_DEF_WEAK_CONST

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 615 · prototype

```
_MTL_PRIVATE_DEF_WEAK_CONST(MTL::DeviceNotificationName,DeviceWasAddedNotification)
```

[Одноимённые определения макроса](macros.md#macro-2075)

<a id="sym-1841450"></a>

## _MTL_PRIVATE_DEF_WEAK_CONST

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 616 · prototype

```
_MTL_PRIVATE_DEF_WEAK_CONST(MTL::DeviceNotificationName,DeviceRemovalRequestedNotification)
```

[Одноимённые определения макроса](macros.md#macro-2075)

<a id="sym-1841451"></a>

## _MTL_PRIVATE_DEF_WEAK_CONST

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 617 · prototype

```
_MTL_PRIVATE_DEF_WEAK_CONST(MTL::DeviceNotificationName,DeviceWasRemovedNotification)
```

[Одноимённые определения макроса](macros.md#macro-2075)

<a id="sym-1841452"></a>

## _MTL_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 618 · prototype

```
_MTL_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,CommandBufferEncoderInfoErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2072)

<a id="sym-1841453"></a>

## MTLCreateSystemDefaultDevice

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 622 · prototype

```
MTL::Device * MTLCreateSystemDefaultDevice()
```

Реализация для этой записи пока не установлена.

<a id="sym-1841454"></a>

## MTLCopyAllDevices

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 624 · prototype

```
NS::Array * MTLCopyAllDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1841455"></a>

## MTLCopyAllDevicesWithObserver

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 626 · prototype

```
NS::Array * MTLCopyAllDevicesWithObserver(NS::Object **,MTL::DeviceNotificationHandlerBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841456"></a>

## MTLRemoveDeviceObserver

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 628 · prototype

```
void MTLRemoveDeviceObserver(const NS::Object *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841457"></a>

## MTL::CreateSystemDefaultDevice

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 632 · function

```
_NS_EXPORT MTL::Device * MTL::CreateSystemDefaultDevice()
```

AST · строки 632–635

```
634 Возвращает ::MTLCreateSystemDefaultDevice()
```

<a id="sym-1841458"></a>

## MTL::CopyAllDevices

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 637 · function

```
_NS_EXPORT NS::Array * MTL::CopyAllDevices()
```

AST · строки 637–644

```
639 Ветка препроцессора — #if (__IPHONE_OS_VERSION_MIN_REQUIRED >= 180000) || (__MAC_OS_X_VERSION_MIN_REQUIRED >= 101100)
640   Возвращает ::MTLCopyAllDevices()
641   Ветка препроцессора — #else
642     Возвращает nullptr
```

<a id="sym-1841459"></a>

## MTL::CopyAllDevicesWithObserver

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 646 · function

```
_NS_EXPORT NS::Array * MTL::CopyAllDevicesWithObserver(NS::Object ** pOutObserver,DeviceNotificationHandlerBlock handler)
```

AST · строки 646–656

```
648 Ветка препроцессора — #if TARGET_OS_OSX
649   Возвращает ::MTLCopyAllDevicesWithObserver(pOutObserver, handler)
650   Ветка препроцессора — #else
651     Операция — (void)pOutObserver
652     Операция — (void)handler
654     Возвращает nullptr
```

<a id="sym-1841460"></a>

## MTL::CopyAllDevicesWithObserver

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 658 · function

```
_NS_EXPORT NS::Array * MTL::CopyAllDevicesWithObserver(NS::Object ** pOutObserver,const DeviceNotificationHandlerFunction & handler)
```

AST с фрагментами · строки 658–663

```
660 Объявляет — __block DeviceNotificationHandlerFunction function = handler;
662 Возвращает CopyAllDevicesWithObserver(pOutObserver, ^(Device* pDevice, DeviceNotificationName pNotificationName) { function(pDevice, pNotificationName); })
```

<a id="sym-1841461"></a>

## MTL::RemoveDeviceObserver

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 665 · function

```
_NS_EXPORT void MTL::RemoveDeviceObserver(const NS::Object * pObserver)
```

AST · строки 665–671

```
667 Операция — (void)pObserver
668 Ветка препроцессора — #if TARGET_OS_OSX
669   Вызывает ::MTLRemoveDeviceObserver(pObserver)
```

<a id="sym-1841462"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 675 · function

```
_MTL_INLINE void MTL::Device::newLibrary(const NS::String * pSource,const CompileOptions * pOptions,const NewLibraryCompletionHandlerFunction & completionHandler)
```

Границы Ctags с фрагментами · строки 675–680

```
677 Объявляет — __block NewLibraryCompletionHandlerFunction blockCompletionHandler = completionHandler;
679 Вызывает newLibrary(pSource, pOptions, ^(Library* pLibrary, NS::Error* pError) { blockCompletionHandler(pLibrary, pError); })
```

<a id="sym-1841463"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 682 · function

```
_MTL_INLINE void MTL::Device::newLibrary(const class StitchedLibraryDescriptor * pDescriptor,const MTL::NewLibraryCompletionHandlerFunction & completionHandler)
```

Границы Ctags с фрагментами · строки 682–687

```
684 Объявляет — __block NewLibraryCompletionHandlerFunction blockCompletionHandler = completionHandler;
686 Вызывает newLibrary(pDescriptor, ^(Library* pLibrary, NS::Error* pError) { blockCompletionHandler(pLibrary, pError); })
```

<a id="sym-1841464"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 689 · function

```
_MTL_INLINE void MTL::Device::newRenderPipelineState(const RenderPipelineDescriptor * pDescriptor,const NewRenderPipelineStateCompletionHandlerFunction & completionHandler)
```

Границы Ctags с фрагментами · строки 689–694

```
691 Объявляет — __block NewRenderPipelineStateCompletionHandlerFunction blockCompletionHandler = completionHandler;
693 Вызывает newRenderPipelineState(pDescriptor, ^(RenderPipelineState* pPipelineState, NS::Error* pError) { blockCompletionHandler(pPipelineState, pError); })
```

<a id="sym-1841465"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 696 · function

```
_MTL_INLINE void MTL::Device::newRenderPipelineState(const RenderPipelineDescriptor * pDescriptor,PipelineOption options,const NewRenderPipelineStateWithReflectionCompletionHandlerFunction & completionHandler)
```

Границы Ctags с фрагментами · строки 696–701

```
698 Объявляет — __block NewRenderPipelineStateWithReflectionCompletionHandlerFunction blockCompletionHandler = completionHandler;
700 Вызывает newRenderPipelineState(pDescriptor, options, ^(RenderPipelineState* pPipelineState, class RenderPipelineReflection* pReflection, NS::Error* pError) { blockCompletionHandler(pPipelineState, pReflection, pError); })
```

<a id="sym-1841466"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 703 · function

```
_MTL_INLINE void MTL::Device::newRenderPipelineState(const TileRenderPipelineDescriptor * pDescriptor,PipelineOption options,const NewRenderPipelineStateWithReflectionCompletionHandlerFunction & completionHandler)
```

Границы Ctags с фрагментами · строки 703–708

```
705 Объявляет — __block NewRenderPipelineStateWithReflectionCompletionHandlerFunction blockCompletionHandler = completionHandler;
707 Вызывает newRenderPipelineState(pDescriptor, options, ^(RenderPipelineState* pPipelineState, class RenderPipelineReflection* pReflection, NS::Error* pError) { blockCompletionHandler(pPipelineState, pReflection, pError); })
```

<a id="sym-1841467"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 710 · function

```
_MTL_INLINE void MTL::Device::newComputePipelineState(const class Function * pFunction,const NewComputePipelineStateCompletionHandlerFunction & completionHandler)
```

Границы Ctags с фрагментами · строки 710–715

```
712 Объявляет — __block NewComputePipelineStateCompletionHandlerFunction blockCompletionHandler = completionHandler;
714 Вызывает newComputePipelineState(pFunction, ^(ComputePipelineState* pPipelineState, NS::Error* pError) { blockCompletionHandler(pPipelineState, pError); })
```

<a id="sym-1841468"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 717 · function

```
_MTL_INLINE void MTL::Device::newComputePipelineState(const Function * pFunction,PipelineOption options,const NewComputePipelineStateWithReflectionCompletionHandlerFunction & completionHandler)
```

Границы Ctags с фрагментами · строки 717–722

```
719 Объявляет — __block NewComputePipelineStateWithReflectionCompletionHandlerFunction blockCompletionHandler = completionHandler;
721 Вызывает newComputePipelineState(pFunction, options, ^(ComputePipelineState* pPipelineState, ComputePipelineReflection* pReflection, NS::Error* pError) { blockCompletionHandler(pPipelineState, pReflection, pError); })
```

<a id="sym-1841469"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 724 · function

```
_MTL_INLINE void MTL::Device::newComputePipelineState(const ComputePipelineDescriptor * pDescriptor,PipelineOption options,const NewComputePipelineStateWithReflectionCompletionHandlerFunction & completionHandler)
```

Границы Ctags с фрагментами · строки 724–729

```
726 Объявляет — __block NewComputePipelineStateWithReflectionCompletionHandlerFunction blockCompletionHandler = completionHandler;
728 Вызывает newComputePipelineState(pDescriptor, options, ^(ComputePipelineState* pPipelineState, ComputePipelineReflection* pReflection, NS::Error* pError) { blockCompletionHandler(pPipelineState, pReflection, pError); })
```

<a id="sym-1841470"></a>

## MTL::Device::isHeadless

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 731 · function

```
_MTL_INLINE bool MTL::Device::isHeadless() const
```

Возвращает результат headless без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 731–734

```
733 Возвращает headless()
```

<a id="sym-1841471"></a>

## MTL::Device::name

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 737 · function

```
_MTL_INLINE NS::String * MTL::Device::name() const
```

Границы Ctags · строки 737–740

```
739 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1841472"></a>

## MTL::Device::registryID

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 743 · function

```
_MTL_INLINE uint64_t MTL::Device::registryID() const
```

Границы Ctags · строки 743–746

```
745 Возвращает Object::sendMessage<uint64_t>(this, _MTL_PRIVATE_SEL(registryID))
```

<a id="sym-1841473"></a>

## MTL::Device::architecture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 749 · function

```
_MTL_INLINE MTL::Architecture * MTL::Device::architecture() const
```

Границы Ctags · строки 749–752

```
751 Возвращает Object::sendMessage<MTL::Architecture*>(this, _MTL_PRIVATE_SEL(architecture))
```

<a id="sym-1841474"></a>

## MTL::Device::maxThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 755 · function

```
_MTL_INLINE MTL::Size MTL::Device::maxThreadsPerThreadgroup() const
```

Границы Ctags · строки 755–758

```
757 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(maxThreadsPerThreadgroup))
```

<a id="sym-1841475"></a>

## MTL::Device::lowPower

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 761 · function

```
_MTL_INLINE bool MTL::Device::lowPower() const
```

Границы Ctags · строки 761–764

```
763 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isLowPower))
```

<a id="sym-1841476"></a>

## MTL::Device::headless

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 767 · function

```
_MTL_INLINE bool MTL::Device::headless() const
```

Границы Ctags · строки 767–770

```
769 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isHeadless))
```

<a id="sym-1841477"></a>

## MTL::Device::removable

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 773 · function

```
_MTL_INLINE bool MTL::Device::removable() const
```

Границы Ctags · строки 773–776

```
775 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isRemovable))
```

<a id="sym-1841478"></a>

## MTL::Device::hasUnifiedMemory

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 779 · function

```
_MTL_INLINE bool MTL::Device::hasUnifiedMemory() const
```

Границы Ctags · строки 779–782

```
781 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(hasUnifiedMemory))
```

<a id="sym-1841479"></a>

## MTL::Device::recommendedMaxWorkingSetSize

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 785 · function

```
_MTL_INLINE uint64_t MTL::Device::recommendedMaxWorkingSetSize() const
```

Границы Ctags · строки 785–788

```
787 Возвращает Object::sendMessage<uint64_t>(this, _MTL_PRIVATE_SEL(recommendedMaxWorkingSetSize))
```

<a id="sym-1841480"></a>

## MTL::Device::location

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 791 · function

```
_MTL_INLINE MTL::DeviceLocation MTL::Device::location() const
```

Границы Ctags · строки 791–794

```
793 Возвращает Object::sendMessage<MTL::DeviceLocation>(this, _MTL_PRIVATE_SEL(location))
```

<a id="sym-1841481"></a>

## MTL::Device::locationNumber

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 797 · function

```
_MTL_INLINE NS::UInteger MTL::Device::locationNumber() const
```

Границы Ctags · строки 797–800

```
799 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(locationNumber))
```

<a id="sym-1841482"></a>

## MTL::Device::maxTransferRate

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 803 · function

```
_MTL_INLINE uint64_t MTL::Device::maxTransferRate() const
```

Границы Ctags · строки 803–806

```
805 Возвращает Object::sendMessage<uint64_t>(this, _MTL_PRIVATE_SEL(maxTransferRate))
```

<a id="sym-1841483"></a>

## MTL::Device::depth24Stencil8PixelFormatSupported

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 809 · function

```
_MTL_INLINE bool MTL::Device::depth24Stencil8PixelFormatSupported() const
```

Границы Ctags · строки 809–812

```
811 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(isDepth24Stencil8PixelFormatSupported))
```

<a id="sym-1841484"></a>

## MTL::Device::readWriteTextureSupport

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 815 · function

```
_MTL_INLINE MTL::ReadWriteTextureTier MTL::Device::readWriteTextureSupport() const
```

Границы Ctags · строки 815–818

```
817 Возвращает Object::sendMessage<MTL::ReadWriteTextureTier>(this, _MTL_PRIVATE_SEL(readWriteTextureSupport))
```

<a id="sym-1841485"></a>

## MTL::Device::argumentBuffersSupport

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 821 · function

```
_MTL_INLINE MTL::ArgumentBuffersTier MTL::Device::argumentBuffersSupport() const
```

Границы Ctags · строки 821–824

```
823 Возвращает Object::sendMessage<MTL::ArgumentBuffersTier>(this, _MTL_PRIVATE_SEL(argumentBuffersSupport))
```

<a id="sym-1841486"></a>

## MTL::Device::rasterOrderGroupsSupported

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 827 · function

```
_MTL_INLINE bool MTL::Device::rasterOrderGroupsSupported() const
```

Границы Ctags · строки 827–830

```
829 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(areRasterOrderGroupsSupported))
```

<a id="sym-1841487"></a>

## MTL::Device::supports32BitFloatFiltering

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 833 · function

```
_MTL_INLINE bool MTL::Device::supports32BitFloatFiltering() const
```

Границы Ctags · строки 833–836

```
835 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supports32BitFloatFiltering))
```

<a id="sym-1841488"></a>

## MTL::Device::supports32BitMSAA

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 839 · function

```
_MTL_INLINE bool MTL::Device::supports32BitMSAA() const
```

Границы Ctags · строки 839–842

```
841 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supports32BitMSAA))
```

<a id="sym-1841489"></a>

## MTL::Device::supportsQueryTextureLOD

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 845 · function

```
_MTL_INLINE bool MTL::Device::supportsQueryTextureLOD() const
```

Границы Ctags · строки 845–848

```
847 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsQueryTextureLOD))
```

<a id="sym-1841490"></a>

## MTL::Device::supportsBCTextureCompression

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 851 · function

```
_MTL_INLINE bool MTL::Device::supportsBCTextureCompression() const
```

Границы Ctags · строки 851–854

```
853 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsBCTextureCompression))
```

<a id="sym-1841491"></a>

## MTL::Device::supportsPullModelInterpolation

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 857 · function

```
_MTL_INLINE bool MTL::Device::supportsPullModelInterpolation() const
```

Границы Ctags · строки 857–860

```
859 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsPullModelInterpolation))
```

<a id="sym-1841492"></a>

## MTL::Device::barycentricCoordsSupported

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 863 · function

```
_MTL_INLINE bool MTL::Device::barycentricCoordsSupported() const
```

Границы Ctags · строки 863–866

```
865 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(areBarycentricCoordsSupported))
```

<a id="sym-1841493"></a>

## MTL::Device::supportsShaderBarycentricCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 869 · function

```
_MTL_INLINE bool MTL::Device::supportsShaderBarycentricCoordinates() const
```

Границы Ctags · строки 869–872

```
871 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsShaderBarycentricCoordinates))
```

<a id="sym-1841494"></a>

## MTL::Device::currentAllocatedSize

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 875 · function

```
_MTL_INLINE NS::UInteger MTL::Device::currentAllocatedSize() const
```

Границы Ctags · строки 875–878

```
877 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(currentAllocatedSize))
```

<a id="sym-1841495"></a>

## MTL::Device::newLogState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 881 · function

```
_MTL_INLINE MTL::LogState * MTL::Device::newLogState(const MTL::LogStateDescriptor * descriptor,NS::Error ** error)
```

Границы Ctags · строки 881–884

```
883 Возвращает Object::sendMessage<MTL::LogState*>(this, _MTL_PRIVATE_SEL(newLogStateWithDescriptor_error_), descriptor, error)
```

<a id="sym-1841496"></a>

## MTL::Device::newCommandQueue

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 887 · function

```
_MTL_INLINE MTL::CommandQueue * MTL::Device::newCommandQueue()
```

Границы Ctags · строки 887–890

```
889 Возвращает Object::sendMessage<MTL::CommandQueue*>(this, _MTL_PRIVATE_SEL(newCommandQueue))
```

<a id="sym-1841497"></a>

## MTL::Device::newCommandQueue

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 893 · function

```
_MTL_INLINE MTL::CommandQueue * MTL::Device::newCommandQueue(NS::UInteger maxCommandBufferCount)
```

Границы Ctags · строки 893–896

```
895 Возвращает Object::sendMessage<MTL::CommandQueue*>(this, _MTL_PRIVATE_SEL(newCommandQueueWithMaxCommandBufferCount_), maxCommandBufferCount)
```

<a id="sym-1841498"></a>

## MTL::Device::newCommandQueue

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 899 · function

```
_MTL_INLINE MTL::CommandQueue * MTL::Device::newCommandQueue(const MTL::CommandQueueDescriptor * descriptor)
```

Границы Ctags · строки 899–902

```
901 Возвращает Object::sendMessage<MTL::CommandQueue*>(this, _MTL_PRIVATE_SEL(newCommandQueueWithDescriptor_), descriptor)
```

<a id="sym-1841499"></a>

## MTL::Device::heapTextureSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 905 · function

```
_MTL_INLINE MTL::SizeAndAlign MTL::Device::heapTextureSizeAndAlign(const MTL::TextureDescriptor * desc)
```

Границы Ctags · строки 905–908

```
907 Возвращает Object::sendMessage<MTL::SizeAndAlign>(this, _MTL_PRIVATE_SEL(heapTextureSizeAndAlignWithDescriptor_), desc)
```

<a id="sym-1841500"></a>

## MTL::Device::heapBufferSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 911 · function

```
_MTL_INLINE MTL::SizeAndAlign MTL::Device::heapBufferSizeAndAlign(NS::UInteger length,MTL::ResourceOptions options)
```

Границы Ctags · строки 911–914

```
913 Возвращает Object::sendMessage<MTL::SizeAndAlign>(this, _MTL_PRIVATE_SEL(heapBufferSizeAndAlignWithLength_options_), length, options)
```

<a id="sym-1841501"></a>

## MTL::Device::newHeap

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 917 · function

```
_MTL_INLINE MTL::Heap * MTL::Device::newHeap(const MTL::HeapDescriptor * descriptor)
```

Границы Ctags · строки 917–920

```
919 Возвращает Object::sendMessage<MTL::Heap*>(this, _MTL_PRIVATE_SEL(newHeapWithDescriptor_), descriptor)
```

<a id="sym-1841502"></a>

## MTL::Device::newBuffer

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 923 · function

```
_MTL_INLINE MTL::Buffer * MTL::Device::newBuffer(NS::UInteger length,MTL::ResourceOptions options)
```

Границы Ctags · строки 923–926

```
925 Возвращает Object::sendMessage<MTL::Buffer*>(this, _MTL_PRIVATE_SEL(newBufferWithLength_options_), length, options)
```

<a id="sym-1841503"></a>

## MTL::Device::newBuffer

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 929 · function

```
_MTL_INLINE MTL::Buffer * MTL::Device::newBuffer(const void * pointer,NS::UInteger length,MTL::ResourceOptions options)
```

Границы Ctags · строки 929–932

```
931 Возвращает Object::sendMessage<MTL::Buffer*>(this, _MTL_PRIVATE_SEL(newBufferWithBytes_length_options_), pointer, length, options)
```

<a id="sym-1841504"></a>

## MTL::Device::newDepthStencilState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 941 · function

```
_MTL_INLINE MTL::DepthStencilState * MTL::Device::newDepthStencilState(const MTL::DepthStencilDescriptor * descriptor)
```

Границы Ctags · строки 941–944

```
943 Возвращает Object::sendMessage<MTL::DepthStencilState*>(this, _MTL_PRIVATE_SEL(newDepthStencilStateWithDescriptor_), descriptor)
```

<a id="sym-1841505"></a>

## MTL::Device::newTexture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 947 · function

```
_MTL_INLINE MTL::Texture * MTL::Device::newTexture(const MTL::TextureDescriptor * descriptor)
```

Границы Ctags · строки 947–950

```
949 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newTextureWithDescriptor_), descriptor)
```

<a id="sym-1841506"></a>

## MTL::Device::newTexture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 953 · function

```
_MTL_INLINE MTL::Texture * MTL::Device::newTexture(const MTL::TextureDescriptor * descriptor,const IOSurfaceRef iosurface,NS::UInteger plane)
```

Границы Ctags · строки 953–956

```
955 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newTextureWithDescriptor_iosurface_plane_), descriptor, iosurface, plane)
```

<a id="sym-1841507"></a>

## MTL::Device::newSharedTexture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 959 · function

```
_MTL_INLINE MTL::Texture * MTL::Device::newSharedTexture(const MTL::TextureDescriptor * descriptor)
```

Границы Ctags · строки 959–962

```
961 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newSharedTextureWithDescriptor_), descriptor)
```

<a id="sym-1841508"></a>

## MTL::Device::newSharedTexture

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 965 · function

```
_MTL_INLINE MTL::Texture * MTL::Device::newSharedTexture(const MTL::SharedTextureHandle * sharedHandle)
```

Границы Ctags · строки 965–968

```
967 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newSharedTextureWithHandle_), sharedHandle)
```

<a id="sym-1841509"></a>

## MTL::Device::newSamplerState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 971 · function

```
_MTL_INLINE MTL::SamplerState * MTL::Device::newSamplerState(const MTL::SamplerDescriptor * descriptor)
```

Границы Ctags · строки 971–974

```
973 Возвращает Object::sendMessage<MTL::SamplerState*>(this, _MTL_PRIVATE_SEL(newSamplerStateWithDescriptor_), descriptor)
```

<a id="sym-1841510"></a>

## MTL::Device::newDefaultLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 977 · function

```
_MTL_INLINE MTL::Library * MTL::Device::newDefaultLibrary()
```

Границы Ctags · строки 977–980

```
979 Возвращает Object::sendMessage<MTL::Library*>(this, _MTL_PRIVATE_SEL(newDefaultLibrary))
```

<a id="sym-1841511"></a>

## MTL::Device::newDefaultLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 983 · function

```
_MTL_INLINE MTL::Library * MTL::Device::newDefaultLibrary(const NS::Bundle * bundle,NS::Error ** error)
```

Границы Ctags · строки 983–986

```
985 Возвращает Object::sendMessage<MTL::Library*>(this, _MTL_PRIVATE_SEL(newDefaultLibraryWithBundle_error_), bundle, error)
```

<a id="sym-1841512"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 989 · function

```
_MTL_INLINE MTL::Library * MTL::Device::newLibrary(const NS::String * filepath,NS::Error ** error)
```

Границы Ctags · строки 989–992

```
991 Возвращает Object::sendMessage<MTL::Library*>(this, _MTL_PRIVATE_SEL(newLibraryWithFile_error_), filepath, error)
```

<a id="sym-1841513"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 995 · function

```
_MTL_INLINE MTL::Library * MTL::Device::newLibrary(const NS::URL * url,NS::Error ** error)
```

Границы Ctags · строки 995–998

```
997 Возвращает Object::sendMessage<MTL::Library*>(this, _MTL_PRIVATE_SEL(newLibraryWithURL_error_), url, error)
```

<a id="sym-1841514"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1001 · function

```
_MTL_INLINE MTL::Library * MTL::Device::newLibrary(const dispatch_data_t data,NS::Error ** error)
```

Границы Ctags · строки 1001–1004

```
1003 Возвращает Object::sendMessage<MTL::Library*>(this, _MTL_PRIVATE_SEL(newLibraryWithData_error_), data, error)
```

<a id="sym-1841515"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1007 · function

```
_MTL_INLINE MTL::Library * MTL::Device::newLibrary(const NS::String * source,const MTL::CompileOptions * options,NS::Error ** error)
```

Границы Ctags · строки 1007–1010

```
1009 Возвращает Object::sendMessage<MTL::Library*>(this, _MTL_PRIVATE_SEL(newLibraryWithSource_options_error_), source, options, error)
```

<a id="sym-1841516"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1013 · function

```
_MTL_INLINE void MTL::Device::newLibrary(const NS::String * source,const MTL::CompileOptions * options,const MTL::NewLibraryCompletionHandler completionHandler)
```

Границы Ctags · строки 1013–1016

```
1015 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newLibraryWithSource_options_completionHandler_), source, options, completionHandler)
```

<a id="sym-1841517"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1019 · function

```
_MTL_INLINE MTL::Library * MTL::Device::newLibrary(const MTL::StitchedLibraryDescriptor * descriptor,NS::Error ** error)
```

Границы Ctags · строки 1019–1022

```
1021 Возвращает Object::sendMessage<MTL::Library*>(this, _MTL_PRIVATE_SEL(newLibraryWithStitchedDescriptor_error_), descriptor, error)
```

<a id="sym-1841518"></a>

## MTL::Device::newLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1025 · function

```
_MTL_INLINE void MTL::Device::newLibrary(const MTL::StitchedLibraryDescriptor * descriptor,const MTL::NewLibraryCompletionHandler completionHandler)
```

Границы Ctags · строки 1025–1028

```
1027 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newLibraryWithStitchedDescriptor_completionHandler_), descriptor, completionHandler)
```

<a id="sym-1841519"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1031 · function

```
_MTL_INLINE MTL::RenderPipelineState * MTL::Device::newRenderPipelineState(const MTL::RenderPipelineDescriptor * descriptor,NS::Error ** error)
```

Границы Ctags · строки 1031–1034

```
1033 Возвращает Object::sendMessage<MTL::RenderPipelineState*>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithDescriptor_error_), descriptor, error)
```

<a id="sym-1841520"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1037 · function

```
_MTL_INLINE MTL::RenderPipelineState * MTL::Device::newRenderPipelineState(const MTL::RenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::AutoreleasedRenderPipelineReflection * reflection,NS::Error ** error)
```

Границы Ctags · строки 1037–1040

```
1039 Возвращает Object::sendMessage<MTL::RenderPipelineState*>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithDescriptor_options_reflection_error_), descriptor, options, reflection, error)
```

<a id="sym-1841521"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1043 · function

```
_MTL_INLINE void MTL::Device::newRenderPipelineState(const MTL::RenderPipelineDescriptor * descriptor,const MTL::NewRenderPipelineStateCompletionHandler completionHandler)
```

Границы Ctags · строки 1043–1046

```
1045 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithDescriptor_completionHandler_), descriptor, completionHandler)
```

<a id="sym-1841522"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1049 · function

```
_MTL_INLINE void MTL::Device::newRenderPipelineState(const MTL::RenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::NewRenderPipelineStateWithReflectionCompletionHandler completionHandler)
```

Границы Ctags · строки 1049–1052

```
1051 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithDescriptor_options_completionHandler_), descriptor, options, completionHandler)
```

<a id="sym-1841523"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1055 · function

```
_MTL_INLINE MTL::ComputePipelineState * MTL::Device::newComputePipelineState(const MTL::Function * computeFunction,NS::Error ** error)
```

Границы Ctags · строки 1055–1058

```
1057 Возвращает Object::sendMessage<MTL::ComputePipelineState*>(this, _MTL_PRIVATE_SEL(newComputePipelineStateWithFunction_error_), computeFunction, error)
```

<a id="sym-1841524"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1061 · function

```
_MTL_INLINE MTL::ComputePipelineState * MTL::Device::newComputePipelineState(const MTL::Function * computeFunction,MTL::PipelineOption options,const MTL::AutoreleasedComputePipelineReflection * reflection,NS::Error ** error)
```

Границы Ctags · строки 1061–1064

```
1063 Возвращает Object::sendMessage<MTL::ComputePipelineState*>(this, _MTL_PRIVATE_SEL(newComputePipelineStateWithFunction_options_reflection_error_), computeFunction, options, reflection, error)
```

<a id="sym-1841525"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1067 · function

```
_MTL_INLINE void MTL::Device::newComputePipelineState(const MTL::Function * computeFunction,const MTL::NewComputePipelineStateCompletionHandler completionHandler)
```

Границы Ctags · строки 1067–1070

```
1069 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newComputePipelineStateWithFunction_completionHandler_), computeFunction, completionHandler)
```

<a id="sym-1841526"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1073 · function

```
_MTL_INLINE void MTL::Device::newComputePipelineState(const MTL::Function * computeFunction,MTL::PipelineOption options,const MTL::NewComputePipelineStateWithReflectionCompletionHandler completionHandler)
```

Границы Ctags · строки 1073–1076

```
1075 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newComputePipelineStateWithFunction_options_completionHandler_), computeFunction, options, completionHandler)
```

<a id="sym-1841527"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1079 · function

```
_MTL_INLINE MTL::ComputePipelineState * MTL::Device::newComputePipelineState(const MTL::ComputePipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::AutoreleasedComputePipelineReflection * reflection,NS::Error ** error)
```

Границы Ctags · строки 1079–1082

```
1081 Возвращает Object::sendMessage<MTL::ComputePipelineState*>(this, _MTL_PRIVATE_SEL(newComputePipelineStateWithDescriptor_options_reflection_error_), descriptor, options, reflection, error)
```

<a id="sym-1841528"></a>

## MTL::Device::newComputePipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1085 · function

```
_MTL_INLINE void MTL::Device::newComputePipelineState(const MTL::ComputePipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::NewComputePipelineStateWithReflectionCompletionHandler completionHandler)
```

Границы Ctags · строки 1085–1088

```
1087 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newComputePipelineStateWithDescriptor_options_completionHandler_), descriptor, options, completionHandler)
```

<a id="sym-1841529"></a>

## MTL::Device::newFence

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1091 · function

```
_MTL_INLINE MTL::Fence * MTL::Device::newFence()
```

Границы Ctags · строки 1091–1094

```
1093 Возвращает Object::sendMessage<MTL::Fence*>(this, _MTL_PRIVATE_SEL(newFence))
```

<a id="sym-1841530"></a>

## MTL::Device::supportsFeatureSet

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1097 · function

```
_MTL_INLINE bool MTL::Device::supportsFeatureSet(MTL::FeatureSet featureSet)
```

Границы Ctags · строки 1097–1100

```
1099 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsFeatureSet_), featureSet)
```

<a id="sym-1841531"></a>

## MTL::Device::supportsFamily

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1103 · function

```
_MTL_INLINE bool MTL::Device::supportsFamily(MTL::GPUFamily gpuFamily)
```

Границы Ctags · строки 1103–1106

```
1105 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsFamily_), gpuFamily)
```

<a id="sym-1841532"></a>

## MTL::Device::supportsTextureSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1109 · function

```
_MTL_INLINE bool MTL::Device::supportsTextureSampleCount(NS::UInteger sampleCount)
```

Границы Ctags · строки 1109–1112

```
1111 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsTextureSampleCount_), sampleCount)
```

<a id="sym-1841533"></a>

## MTL::Device::minimumLinearTextureAlignmentForPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1115 · function

```
_MTL_INLINE NS::UInteger MTL::Device::minimumLinearTextureAlignmentForPixelFormat(MTL::PixelFormat format)
```

Границы Ctags · строки 1115–1118

```
1117 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(minimumLinearTextureAlignmentForPixelFormat_), format)
```

<a id="sym-1841534"></a>

## MTL::Device::minimumTextureBufferAlignmentForPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1121 · function

```
_MTL_INLINE NS::UInteger MTL::Device::minimumTextureBufferAlignmentForPixelFormat(MTL::PixelFormat format)
```

Границы Ctags · строки 1121–1124

```
1123 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(minimumTextureBufferAlignmentForPixelFormat_), format)
```

<a id="sym-1841535"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1127 · function

```
_MTL_INLINE MTL::RenderPipelineState * MTL::Device::newRenderPipelineState(const MTL::TileRenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::AutoreleasedRenderPipelineReflection * reflection,NS::Error ** error)
```

Границы Ctags · строки 1127–1130

```
1129 Возвращает Object::sendMessage<MTL::RenderPipelineState*>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithTileDescriptor_options_reflection_error_), descriptor, options, reflection, error)
```

<a id="sym-1841536"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1133 · function

```
_MTL_INLINE void MTL::Device::newRenderPipelineState(const MTL::TileRenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::NewRenderPipelineStateWithReflectionCompletionHandler completionHandler)
```

Границы Ctags · строки 1133–1136

```
1135 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithTileDescriptor_options_completionHandler_), descriptor, options, completionHandler)
```

<a id="sym-1841537"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1139 · function

```
_MTL_INLINE MTL::RenderPipelineState * MTL::Device::newRenderPipelineState(const MTL::MeshRenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::AutoreleasedRenderPipelineReflection * reflection,NS::Error ** error)
```

Границы Ctags · строки 1139–1142

```
1141 Возвращает Object::sendMessage<MTL::RenderPipelineState*>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithMeshDescriptor_options_reflection_error_), descriptor, options, reflection, error)
```

<a id="sym-1841538"></a>

## MTL::Device::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1145 · function

```
_MTL_INLINE void MTL::Device::newRenderPipelineState(const MTL::MeshRenderPipelineDescriptor * descriptor,MTL::PipelineOption options,const MTL::NewRenderPipelineStateWithReflectionCompletionHandler completionHandler)
```

Границы Ctags · строки 1145–1148

```
1147 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithMeshDescriptor_options_completionHandler_), descriptor, options, completionHandler)
```

<a id="sym-1841539"></a>

## MTL::Device::maxThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1151 · function

```
_MTL_INLINE NS::UInteger MTL::Device::maxThreadgroupMemoryLength() const
```

Границы Ctags · строки 1151–1154

```
1153 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxThreadgroupMemoryLength))
```

<a id="sym-1841540"></a>

## MTL::Device::maxArgumentBufferSamplerCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1157 · function

```
_MTL_INLINE NS::UInteger MTL::Device::maxArgumentBufferSamplerCount() const
```

Границы Ctags · строки 1157–1160

```
1159 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxArgumentBufferSamplerCount))
```

<a id="sym-1841541"></a>

## MTL::Device::programmableSamplePositionsSupported

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1163 · function

```
_MTL_INLINE bool MTL::Device::programmableSamplePositionsSupported() const
```

Границы Ctags · строки 1163–1166

```
1165 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(areProgrammableSamplePositionsSupported))
```

<a id="sym-1841542"></a>

## MTL::Device::getDefaultSamplePositions

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1169 · function

```
_MTL_INLINE void MTL::Device::getDefaultSamplePositions(MTL::SamplePosition * positions,NS::UInteger count)
```

Границы Ctags · строки 1169–1172

```
1171 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(getDefaultSamplePositions_count_), positions, count)
```

<a id="sym-1841543"></a>

## MTL::Device::newArgumentEncoder

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1175 · function

```
_MTL_INLINE MTL::ArgumentEncoder * MTL::Device::newArgumentEncoder(const NS::Array * arguments)
```

Границы Ctags · строки 1175–1178

```
1177 Возвращает Object::sendMessage<MTL::ArgumentEncoder*>(this, _MTL_PRIVATE_SEL(newArgumentEncoderWithArguments_), arguments)
```

<a id="sym-1841544"></a>

## MTL::Device::supportsRasterizationRateMap

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1181 · function

```
_MTL_INLINE bool MTL::Device::supportsRasterizationRateMap(NS::UInteger layerCount)
```

Границы Ctags · строки 1181–1184

```
1183 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsRasterizationRateMapWithLayerCount_), layerCount)
```

<a id="sym-1841545"></a>

## MTL::Device::newRasterizationRateMap

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1187 · function

```
_MTL_INLINE MTL::RasterizationRateMap * MTL::Device::newRasterizationRateMap(const MTL::RasterizationRateMapDescriptor * descriptor)
```

Границы Ctags · строки 1187–1190

```
1189 Возвращает Object::sendMessage<MTL::RasterizationRateMap*>(this, _MTL_PRIVATE_SEL(newRasterizationRateMapWithDescriptor_), descriptor)
```

<a id="sym-1841546"></a>

## MTL::Device::newIndirectCommandBuffer

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1193 · function

```
_MTL_INLINE MTL::IndirectCommandBuffer * MTL::Device::newIndirectCommandBuffer(const MTL::IndirectCommandBufferDescriptor * descriptor,NS::UInteger maxCount,MTL::ResourceOptions options)
```

Границы Ctags · строки 1193–1196

```
1195 Возвращает Object::sendMessage<MTL::IndirectCommandBuffer*>(this, _MTL_PRIVATE_SEL(newIndirectCommandBufferWithDescriptor_maxCommandCount_options_), descriptor, maxCount, options)
```

<a id="sym-1841547"></a>

## MTL::Device::newEvent

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1199 · function

```
_MTL_INLINE MTL::Event * MTL::Device::newEvent()
```

Границы Ctags · строки 1199–1202

```
1201 Возвращает Object::sendMessage<MTL::Event*>(this, _MTL_PRIVATE_SEL(newEvent))
```

<a id="sym-1841548"></a>

## MTL::Device::newSharedEvent

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1205 · function

```
_MTL_INLINE MTL::SharedEvent * MTL::Device::newSharedEvent()
```

Границы Ctags · строки 1205–1208

```
1207 Возвращает Object::sendMessage<MTL::SharedEvent*>(this, _MTL_PRIVATE_SEL(newSharedEvent))
```

<a id="sym-1841549"></a>

## MTL::Device::newSharedEvent

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1211 · function

```
_MTL_INLINE MTL::SharedEvent * MTL::Device::newSharedEvent(const MTL::SharedEventHandle * sharedEventHandle)
```

Границы Ctags · строки 1211–1214

```
1213 Возвращает Object::sendMessage<MTL::SharedEvent*>(this, _MTL_PRIVATE_SEL(newSharedEventWithHandle_), sharedEventHandle)
```

<a id="sym-1841550"></a>

## MTL::Device::peerGroupID

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1217 · function

```
_MTL_INLINE uint64_t MTL::Device::peerGroupID() const
```

Границы Ctags · строки 1217–1220

```
1219 Возвращает Object::sendMessage<uint64_t>(this, _MTL_PRIVATE_SEL(peerGroupID))
```

<a id="sym-1841551"></a>

## MTL::Device::peerIndex

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1223 · function

```
_MTL_INLINE uint32_t MTL::Device::peerIndex() const
```

Границы Ctags · строки 1223–1226

```
1225 Возвращает Object::sendMessage<uint32_t>(this, _MTL_PRIVATE_SEL(peerIndex))
```

<a id="sym-1841552"></a>

## MTL::Device::peerCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1229 · function

```
_MTL_INLINE uint32_t MTL::Device::peerCount() const
```

Границы Ctags · строки 1229–1232

```
1231 Возвращает Object::sendMessage<uint32_t>(this, _MTL_PRIVATE_SEL(peerCount))
```

<a id="sym-1841553"></a>

## MTL::Device::newIOHandle

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1235 · function

```
_MTL_INLINE MTL::IOFileHandle * MTL::Device::newIOHandle(const NS::URL * url,NS::Error ** error)
```

Границы Ctags · строки 1235–1238

```
1237 Возвращает Object::sendMessage<MTL::IOFileHandle*>(this, _MTL_PRIVATE_SEL(newIOHandleWithURL_error_), url, error)
```

<a id="sym-1841554"></a>

## MTL::Device::newIOCommandQueue

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1241 · function

```
_MTL_INLINE MTL::IOCommandQueue * MTL::Device::newIOCommandQueue(const MTL::IOCommandQueueDescriptor * descriptor,NS::Error ** error)
```

Границы Ctags · строки 1241–1244

```
1243 Возвращает Object::sendMessage<MTL::IOCommandQueue*>(this, _MTL_PRIVATE_SEL(newIOCommandQueueWithDescriptor_error_), descriptor, error)
```

<a id="sym-1841555"></a>

## MTL::Device::newIOHandle

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1247 · function

```
_MTL_INLINE MTL::IOFileHandle * MTL::Device::newIOHandle(const NS::URL * url,MTL::IOCompressionMethod compressionMethod,NS::Error ** error)
```

Границы Ctags · строки 1247–1250

```
1249 Возвращает Object::sendMessage<MTL::IOFileHandle*>(this, _MTL_PRIVATE_SEL(newIOHandleWithURL_compressionMethod_error_), url, compressionMethod, error)
```

<a id="sym-1841556"></a>

## MTL::Device::newIOFileHandle

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1253 · function

```
_MTL_INLINE MTL::IOFileHandle * MTL::Device::newIOFileHandle(const NS::URL * url,NS::Error ** error)
```

Границы Ctags · строки 1253–1256

```
1255 Возвращает Object::sendMessage<MTL::IOFileHandle*>(this, _MTL_PRIVATE_SEL(newIOFileHandleWithURL_error_), url, error)
```

<a id="sym-1841557"></a>

## MTL::Device::newIOFileHandle

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1259 · function

```
_MTL_INLINE MTL::IOFileHandle * MTL::Device::newIOFileHandle(const NS::URL * url,MTL::IOCompressionMethod compressionMethod,NS::Error ** error)
```

Границы Ctags · строки 1259–1262

```
1261 Возвращает Object::sendMessage<MTL::IOFileHandle*>(this, _MTL_PRIVATE_SEL(newIOFileHandleWithURL_compressionMethod_error_), url, compressionMethod, error)
```

<a id="sym-1841558"></a>

## MTL::Device::sparseTileSize

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1265 · function

```
_MTL_INLINE MTL::Size MTL::Device::sparseTileSize(MTL::TextureType textureType,MTL::PixelFormat pixelFormat,NS::UInteger sampleCount)
```

Границы Ctags · строки 1265–1268

```
1267 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(sparseTileSizeWithTextureType_pixelFormat_sampleCount_), textureType, pixelFormat, sampleCount)
```

<a id="sym-1841559"></a>

## MTL::Device::sparseTileSizeInBytes

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1271 · function

```
_MTL_INLINE NS::UInteger MTL::Device::sparseTileSizeInBytes() const
```

Границы Ctags · строки 1271–1274

```
1273 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(sparseTileSizeInBytes))
```

<a id="sym-1841560"></a>

## MTL::Device::convertSparsePixelRegions

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1277 · function

```
_MTL_INLINE void MTL::Device::convertSparsePixelRegions(const MTL::Region * pixelRegions,MTL::Region * tileRegions,MTL::Size tileSize,MTL::SparseTextureRegionAlignmentMode mode,NS::UInteger numRegions)
```

Границы Ctags · строки 1277–1280

```
1279 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(convertSparsePixelRegions_toTileRegions_withTileSize_alignmentMode_numRegions_), pixelRegions, tileRegions, tileSize, mode, numRegions)
```

<a id="sym-1841561"></a>

## MTL::Device::convertSparseTileRegions

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1283 · function

```
_MTL_INLINE void MTL::Device::convertSparseTileRegions(const MTL::Region * tileRegions,MTL::Region * pixelRegions,MTL::Size tileSize,NS::UInteger numRegions)
```

Границы Ctags · строки 1283–1286

```
1285 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(convertSparseTileRegions_toPixelRegions_withTileSize_numRegions_), tileRegions, pixelRegions, tileSize, numRegions)
```

<a id="sym-1841562"></a>

## MTL::Device::sparseTileSizeInBytes

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1289 · function

```
_MTL_INLINE NS::UInteger MTL::Device::sparseTileSizeInBytes(MTL::SparsePageSize sparsePageSize)
```

Границы Ctags · строки 1289–1292

```
1291 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(sparseTileSizeInBytesForSparsePageSize_), sparsePageSize)
```

<a id="sym-1841563"></a>

## MTL::Device::sparseTileSize

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1295 · function

```
_MTL_INLINE MTL::Size MTL::Device::sparseTileSize(MTL::TextureType textureType,MTL::PixelFormat pixelFormat,NS::UInteger sampleCount,MTL::SparsePageSize sparsePageSize)
```

Границы Ctags · строки 1295–1298

```
1297 Возвращает Object::sendMessage<MTL::Size>(this, _MTL_PRIVATE_SEL(sparseTileSizeWithTextureType_pixelFormat_sampleCount_sparsePageSize_), textureType, pixelFormat, sampleCount, sparsePageSize)
```

<a id="sym-1841564"></a>

## MTL::Device::maxBufferLength

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1301 · function

```
_MTL_INLINE NS::UInteger MTL::Device::maxBufferLength() const
```

Границы Ctags · строки 1301–1304

```
1303 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxBufferLength))
```

<a id="sym-1841565"></a>

## MTL::Device::counterSets

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1307 · function

```
_MTL_INLINE NS::Array * MTL::Device::counterSets() const
```

Границы Ctags · строки 1307–1310

```
1309 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(counterSets))
```

<a id="sym-1841566"></a>

## MTL::Device::newCounterSampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1313 · function

```
_MTL_INLINE MTL::CounterSampleBuffer * MTL::Device::newCounterSampleBuffer(const MTL::CounterSampleBufferDescriptor * descriptor,NS::Error ** error)
```

Границы Ctags · строки 1313–1316

```
1315 Возвращает Object::sendMessage<MTL::CounterSampleBuffer*>(this, _MTL_PRIVATE_SEL(newCounterSampleBufferWithDescriptor_error_), descriptor, error)
```

<a id="sym-1841567"></a>

## MTL::Device::sampleTimestamps

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1319 · function

```
_MTL_INLINE void MTL::Device::sampleTimestamps(MTL::Timestamp * cpuTimestamp,MTL::Timestamp * gpuTimestamp)
```

Границы Ctags · строки 1319–1322

```
1321 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(sampleTimestamps_gpuTimestamp_), cpuTimestamp, gpuTimestamp)
```

<a id="sym-1841568"></a>

## MTL::Device::newArgumentEncoder

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1325 · function

```
_MTL_INLINE MTL::ArgumentEncoder * MTL::Device::newArgumentEncoder(const MTL::BufferBinding * bufferBinding)
```

Границы Ctags · строки 1325–1328

```
1327 Возвращает Object::sendMessage<MTL::ArgumentEncoder*>(this, _MTL_PRIVATE_SEL(newArgumentEncoderWithBufferBinding_), bufferBinding)
```

<a id="sym-1841569"></a>

## MTL::Device::supportsCounterSampling

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1331 · function

```
_MTL_INLINE bool MTL::Device::supportsCounterSampling(MTL::CounterSamplingPoint samplingPoint)
```

Границы Ctags · строки 1331–1334

```
1333 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsCounterSampling_), samplingPoint)
```

<a id="sym-1841570"></a>

## MTL::Device::supportsVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1337 · function

```
_MTL_INLINE bool MTL::Device::supportsVertexAmplificationCount(NS::UInteger count)
```

Границы Ctags · строки 1337–1340

```
1339 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsVertexAmplificationCount_), count)
```

<a id="sym-1841571"></a>

## MTL::Device::supportsDynamicLibraries

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1343 · function

```
_MTL_INLINE bool MTL::Device::supportsDynamicLibraries() const
```

Границы Ctags · строки 1343–1346

```
1345 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsDynamicLibraries))
```

<a id="sym-1841572"></a>

## MTL::Device::supportsRenderDynamicLibraries

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1349 · function

```
_MTL_INLINE bool MTL::Device::supportsRenderDynamicLibraries() const
```

Границы Ctags · строки 1349–1352

```
1351 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsRenderDynamicLibraries))
```

<a id="sym-1841573"></a>

## MTL::Device::newDynamicLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1355 · function

```
_MTL_INLINE MTL::DynamicLibrary * MTL::Device::newDynamicLibrary(const MTL::Library * library,NS::Error ** error)
```

Границы Ctags · строки 1355–1358

```
1357 Возвращает Object::sendMessage<MTL::DynamicLibrary*>(this, _MTL_PRIVATE_SEL(newDynamicLibrary_error_), library, error)
```

<a id="sym-1841574"></a>

## MTL::Device::newDynamicLibrary

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1361 · function

```
_MTL_INLINE MTL::DynamicLibrary * MTL::Device::newDynamicLibrary(const NS::URL * url,NS::Error ** error)
```

Границы Ctags · строки 1361–1364

```
1363 Возвращает Object::sendMessage<MTL::DynamicLibrary*>(this, _MTL_PRIVATE_SEL(newDynamicLibraryWithURL_error_), url, error)
```

<a id="sym-1841575"></a>

## MTL::Device::newBinaryArchive

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1367 · function

```
_MTL_INLINE MTL::BinaryArchive * MTL::Device::newBinaryArchive(const MTL::BinaryArchiveDescriptor * descriptor,NS::Error ** error)
```

Границы Ctags · строки 1367–1370

```
1369 Возвращает Object::sendMessage<MTL::BinaryArchive*>(this, _MTL_PRIVATE_SEL(newBinaryArchiveWithDescriptor_error_), descriptor, error)
```

<a id="sym-1841576"></a>

## MTL::Device::supportsRaytracing

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1373 · function

```
_MTL_INLINE bool MTL::Device::supportsRaytracing() const
```

Границы Ctags · строки 1373–1376

```
1375 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsRaytracing))
```

<a id="sym-1841577"></a>

## MTL::Device::accelerationStructureSizes

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1379 · function

```
_MTL_INLINE MTL::AccelerationStructureSizes MTL::Device::accelerationStructureSizes(const MTL::AccelerationStructureDescriptor * descriptor)
```

Границы Ctags · строки 1379–1382

```
1381 Возвращает Object::sendMessage<MTL::AccelerationStructureSizes>(this, _MTL_PRIVATE_SEL(accelerationStructureSizesWithDescriptor_), descriptor)
```

<a id="sym-1841578"></a>

## MTL::Device::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1385 · function

```
_MTL_INLINE MTL::AccelerationStructure * MTL::Device::newAccelerationStructure(NS::UInteger size)
```

Границы Ctags · строки 1385–1388

```
1387 Возвращает Object::sendMessage<MTL::AccelerationStructure*>(this, _MTL_PRIVATE_SEL(newAccelerationStructureWithSize_), size)
```

<a id="sym-1841579"></a>

## MTL::Device::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1391 · function

```
_MTL_INLINE MTL::AccelerationStructure * MTL::Device::newAccelerationStructure(const MTL::AccelerationStructureDescriptor * descriptor)
```

Границы Ctags · строки 1391–1394

```
1393 Возвращает Object::sendMessage<MTL::AccelerationStructure*>(this, _MTL_PRIVATE_SEL(newAccelerationStructureWithDescriptor_), descriptor)
```

<a id="sym-1841580"></a>

## MTL::Device::heapAccelerationStructureSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1397 · function

```
_MTL_INLINE MTL::SizeAndAlign MTL::Device::heapAccelerationStructureSizeAndAlign(NS::UInteger size)
```

Границы Ctags · строки 1397–1400

```
1399 Возвращает Object::sendMessage<MTL::SizeAndAlign>(this, _MTL_PRIVATE_SEL(heapAccelerationStructureSizeAndAlignWithSize_), size)
```

<a id="sym-1841581"></a>

## MTL::Device::heapAccelerationStructureSizeAndAlign

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1403 · function

```
_MTL_INLINE MTL::SizeAndAlign MTL::Device::heapAccelerationStructureSizeAndAlign(const MTL::AccelerationStructureDescriptor * descriptor)
```

Границы Ctags · строки 1403–1406

```
1405 Возвращает Object::sendMessage<MTL::SizeAndAlign>(this, _MTL_PRIVATE_SEL(heapAccelerationStructureSizeAndAlignWithDescriptor_), descriptor)
```

<a id="sym-1841582"></a>

## MTL::Device::supportsFunctionPointers

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1409 · function

```
_MTL_INLINE bool MTL::Device::supportsFunctionPointers() const
```

Границы Ctags · строки 1409–1412

```
1411 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsFunctionPointers))
```

<a id="sym-1841583"></a>

## MTL::Device::supportsFunctionPointersFromRender

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1415 · function

```
_MTL_INLINE bool MTL::Device::supportsFunctionPointersFromRender() const
```

Границы Ctags · строки 1415–1418

```
1417 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsFunctionPointersFromRender))
```

<a id="sym-1841584"></a>

## MTL::Device::supportsRaytracingFromRender

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1421 · function

```
_MTL_INLINE bool MTL::Device::supportsRaytracingFromRender() const
```

Границы Ctags · строки 1421–1424

```
1423 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsRaytracingFromRender))
```

<a id="sym-1841585"></a>

## MTL::Device::supportsPrimitiveMotionBlur

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1427 · function

```
_MTL_INLINE bool MTL::Device::supportsPrimitiveMotionBlur() const
```

Границы Ctags · строки 1427–1430

```
1429 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportsPrimitiveMotionBlur))
```

<a id="sym-1841586"></a>

## MTL::Device::shouldMaximizeConcurrentCompilation

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1433 · function

```
_MTL_INLINE bool MTL::Device::shouldMaximizeConcurrentCompilation() const
```

Границы Ctags · строки 1433–1436

```
1435 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(shouldMaximizeConcurrentCompilation))
```

<a id="sym-1841587"></a>

## MTL::Device::setShouldMaximizeConcurrentCompilation

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1438 · function

```
_MTL_INLINE void MTL::Device::setShouldMaximizeConcurrentCompilation(bool shouldMaximizeConcurrentCompilation)
```

Границы Ctags · строки 1438–1441

```
1440 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setShouldMaximizeConcurrentCompilation_), shouldMaximizeConcurrentCompilation)
```

<a id="sym-1841588"></a>

## MTL::Device::maximumConcurrentCompilationTaskCount

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1444 · function

```
_MTL_INLINE NS::UInteger MTL::Device::maximumConcurrentCompilationTaskCount() const
```

Границы Ctags · строки 1444–1447

```
1446 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maximumConcurrentCompilationTaskCount))
```

<a id="sym-1841589"></a>

## MTL::Device::newResidencySet

Source/ThirdParty/MetalCPP/Metal/MTLDevice.hpp, строка 1450 · function

```
_MTL_INLINE MTL::ResidencySet * MTL::Device::newResidencySet(const MTL::ResidencySetDescriptor * desc,NS::Error ** error)
```

Границы Ctags · строки 1450–1453

```
1452 Возвращает Object::sendMessage<MTL::ResidencySet*>(this, _MTL_PRIVATE_SEL(newResidencySetWithDescriptor_error_), desc, error)
```

<a id="sym-1841590"></a>

## MTL::Drawable::addPresentedHandler

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 41 · prototype

```
void MTL::Drawable::addPresentedHandler(const MTL::DrawablePresentedHandlerFunction & function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841591"></a>

## MTL::Drawable::present

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 43 · prototype

```
void MTL::Drawable::present()
```

Реализация для этой записи пока не установлена.

<a id="sym-1841592"></a>

## MTL::Drawable::presentAtTime

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 45 · prototype

```
void MTL::Drawable::presentAtTime(CFTimeInterval presentationTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841593"></a>

## MTL::Drawable::presentAfterMinimumDuration

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 47 · prototype

```
void MTL::Drawable::presentAfterMinimumDuration(CFTimeInterval duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841594"></a>

## MTL::Drawable::addPresentedHandler

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 49 · prototype

```
void MTL::Drawable::addPresentedHandler(const MTL::DrawablePresentedHandler block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841595"></a>

## MTL::Drawable::presentedTime

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 51 · prototype

```
CFTimeInterval MTL::Drawable::presentedTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841596"></a>

## MTL::Drawable::drawableID

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 53 · prototype

```
NS::UInteger MTL::Drawable::drawableID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841597"></a>

## MTL::Drawable::addPresentedHandler

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 58 · function

```
_MTL_INLINE void MTL::Drawable::addPresentedHandler(const MTL::DrawablePresentedHandlerFunction & function)
```

Границы Ctags с фрагментами · строки 58–63

```
60 Объявляет — __block DrawablePresentedHandlerFunction blockFunction = function;
62 Операция — addPresentedHandler(^(Drawable* pDrawable)
62 Вызывает blockFunction(pDrawable)
62 Фрагмент с неоднозначным синтаксисом — )
62 Операция — ;
```

<a id="sym-1841598"></a>

## MTL::Drawable::present

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 66 · function

```
_MTL_INLINE void MTL::Drawable::present()
```

Границы Ctags · строки 66–69

```
68 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(present))
```

<a id="sym-1841599"></a>

## MTL::Drawable::presentAtTime

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 72 · function

```
_MTL_INLINE void MTL::Drawable::presentAtTime(CFTimeInterval presentationTime)
```

Границы Ctags · строки 72–75

```
74 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(presentAtTime_), presentationTime)
```

<a id="sym-1841600"></a>

## MTL::Drawable::presentAfterMinimumDuration

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 78 · function

```
_MTL_INLINE void MTL::Drawable::presentAfterMinimumDuration(CFTimeInterval duration)
```

Границы Ctags · строки 78–81

```
80 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(presentAfterMinimumDuration_), duration)
```

<a id="sym-1841601"></a>

## MTL::Drawable::addPresentedHandler

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 84 · function

```
_MTL_INLINE void MTL::Drawable::addPresentedHandler(const MTL::DrawablePresentedHandler block)
```

Границы Ctags · строки 84–87

```
86 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(addPresentedHandler_), block)
```

<a id="sym-1841602"></a>

## MTL::Drawable::presentedTime

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 90 · function

```
_MTL_INLINE CFTimeInterval MTL::Drawable::presentedTime() const
```

Границы Ctags · строки 90–93

```
92 Возвращает Object::sendMessage<CFTimeInterval>(this, _MTL_PRIVATE_SEL(presentedTime))
```

<a id="sym-1841603"></a>

## MTL::Drawable::drawableID

Source/ThirdParty/MetalCPP/Metal/MTLDrawable.hpp, строка 96 · function

```
_MTL_INLINE NS::UInteger MTL::Drawable::drawableID() const
```

Границы Ctags · строки 96–99

```
98 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(drawableID))
```

<a id="sym-1841604"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 31 · function

```
MTL::_MTL_ENUM(NS::UInteger,DynamicLibraryError)
```

AST с фрагментами · строки 31–38

```
32 Операция — DynamicLibraryErrorNone = 0, DynamicLibraryErrorInvalidFile = 1, DynamicLibraryErrorCompilationFailure = 2, DynamicLibraryErrorUnresolvedInstallName = 3, DynamicLibraryErrorDependencyLoadFailure = 4, DynamicLibraryErrorUnsupported = 5
```

<a id="sym-1841605"></a>

## MTL::DynamicLibrary::label

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 43 · prototype

```
NS::String * MTL::DynamicLibrary::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841606"></a>

## MTL::DynamicLibrary::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 44 · prototype

```
void MTL::DynamicLibrary::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841607"></a>

## MTL::DynamicLibrary::device

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 46 · prototype

```
class:Device * MTL::DynamicLibrary::device() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841612)

<a id="sym-1841608"></a>

## MTL::DynamicLibrary::installName

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 48 · prototype

```
NS::String * MTL::DynamicLibrary::installName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841609"></a>

## MTL::DynamicLibrary::serializeToURL

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 50 · prototype

```
bool MTL::DynamicLibrary::serializeToURL(const NS::URL * url,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841610"></a>

## MTL::DynamicLibrary::label

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 56 · function

```
_MTL_INLINE NS::String * MTL::DynamicLibrary::label() const
```

Границы Ctags · строки 56–59

```
58 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841611"></a>

## MTL::DynamicLibrary::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 61 · function

```
_MTL_INLINE void MTL::DynamicLibrary::setLabel(const NS::String * label)
```

Границы Ctags · строки 61–64

```
63 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1841612"></a>

## MTL::DynamicLibrary::device

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 67 · function

```
_MTL_INLINE MTL::Device * MTL::DynamicLibrary::device() const
```

Границы Ctags · строки 67–70

```
69 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1841613"></a>

## MTL::DynamicLibrary::installName

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 73 · function

```
_MTL_INLINE NS::String * MTL::DynamicLibrary::installName() const
```

Границы Ctags · строки 73–76

```
75 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(installName))
```

<a id="sym-1841614"></a>

## MTL::DynamicLibrary::serializeToURL

Source/ThirdParty/MetalCPP/Metal/MTLDynamicLibrary.hpp, строка 79 · function

```
_MTL_INLINE bool MTL::DynamicLibrary::serializeToURL(const NS::URL * url,NS::Error ** error)
```

Границы Ctags · строки 79–82

```
81 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(serializeToURL_error_), url, error)
```

<a id="sym-1841615"></a>

## MTL::Event::device

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 36 · prototype

```
class:Device * MTL::Event::device() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841631)

<a id="sym-1841616"></a>

## MTL::Event::label

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 38 · prototype

```
NS::String * MTL::Event::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841617"></a>

## MTL::Event::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 39 · prototype

```
void MTL::Event::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841618"></a>

## MTL::SharedEventListener::alloc

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 45 · prototype

```
class:SharedEventListener * MTL::SharedEventListener::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841634)

<a id="sym-1841619"></a>

## MTL::SharedEventListener::init

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 47 · prototype

```
MTL::SharedEventListener * MTL::SharedEventListener::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1841620"></a>

## MTL::SharedEventListener::init

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 49 · prototype

```
MTL::SharedEventListener * MTL::SharedEventListener::init(const dispatch_queue_t dispatchQueue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841621"></a>

## MTL::SharedEventListener::dispatchQueue

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 51 · prototype

```
dispatch_queue_t MTL::SharedEventListener::dispatchQueue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841622"></a>

## MTL::SharedEvent::notifyListener

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 60 · prototype

```
void MTL::SharedEvent::notifyListener(const class SharedEventListener * listener,uint64_t value,const MTL::SharedEventNotificationBlock block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841623"></a>

## MTL::SharedEvent::notifyListener

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 61 · prototype

```
void MTL::SharedEvent::notifyListener(const class SharedEventListener * listener,uint64_t value,const MTL::SharedEventNotificationFunction & function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841624"></a>

## MTL::SharedEvent::newSharedEventHandle

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 63 · prototype

```
class:SharedEventHandle * MTL::SharedEvent::newSharedEventHandle()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841640)

<a id="sym-1841625"></a>

## MTL::SharedEvent::waitUntilSignaledValue

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 65 · prototype

```
bool MTL::SharedEvent::waitUntilSignaledValue(uint64_t value,uint64_t milliseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841626"></a>

## MTL::SharedEvent::signaledValue

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 67 · prototype

```
uint64_t MTL::SharedEvent::signaledValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841627"></a>

## MTL::SharedEvent::setSignaledValue

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 68 · prototype

```
void MTL::SharedEvent::setSignaledValue(uint64_t signaledValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841628"></a>

## MTL::SharedEventHandle::alloc

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 74 · prototype

```
class:SharedEventHandle * MTL::SharedEventHandle::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841644)

<a id="sym-1841629"></a>

## MTL::SharedEventHandle::init

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 76 · prototype

```
class:SharedEventHandle * MTL::SharedEventHandle::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841645)

<a id="sym-1841630"></a>

## MTL::SharedEventHandle::label

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 78 · prototype

```
NS::String * MTL::SharedEventHandle::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841631"></a>

## MTL::Event::device

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 84 · function

```
_MTL_INLINE MTL::Device * MTL::Event::device() const
```

Границы Ctags · строки 84–87

```
86 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1841632"></a>

## MTL::Event::label

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 90 · function

```
_MTL_INLINE NS::String * MTL::Event::label() const
```

Границы Ctags · строки 90–93

```
92 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841633"></a>

## MTL::Event::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 95 · function

```
_MTL_INLINE void MTL::Event::setLabel(const NS::String * label)
```

Границы Ctags · строки 95–98

```
97 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1841634"></a>

## MTL::SharedEventListener::alloc

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 101 · function

```
_MTL_INLINE MTL::SharedEventListener * MTL::SharedEventListener::alloc()
```

Границы Ctags · строки 101–104

```
103 Возвращает NS::Object::alloc<MTL::SharedEventListener>(_MTL_PRIVATE_CLS(MTLSharedEventListener))
```

<a id="sym-1841635"></a>

## MTL::SharedEventListener::init

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 107 · function

```
_MTL_INLINE MTL::SharedEventListener * MTL::SharedEventListener::init()
```

Границы Ctags · строки 107–110

```
109 Возвращает NS::Object::init<MTL::SharedEventListener>()
```

<a id="sym-1841636"></a>

## MTL::SharedEventListener::init

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 113 · function

```
_MTL_INLINE MTL::SharedEventListener * MTL::SharedEventListener::init(const dispatch_queue_t dispatchQueue)
```

Границы Ctags · строки 113–116

```
115 Возвращает Object::sendMessage<MTL::SharedEventListener*>(this, _MTL_PRIVATE_SEL(initWithDispatchQueue_), dispatchQueue)
```

<a id="sym-1841637"></a>

## MTL::SharedEventListener::dispatchQueue

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 119 · function

```
_MTL_INLINE dispatch_queue_t MTL::SharedEventListener::dispatchQueue() const
```

Границы Ctags · строки 119–122

```
121 Возвращает Object::sendMessage<dispatch_queue_t>(this, _MTL_PRIVATE_SEL(dispatchQueue))
```

<a id="sym-1841638"></a>

## MTL::SharedEvent::notifyListener

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 125 · function

```
_MTL_INLINE void MTL::SharedEvent::notifyListener(const MTL::SharedEventListener * listener,uint64_t value,const MTL::SharedEventNotificationBlock block)
```

Границы Ctags · строки 125–128

```
127 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(notifyListener_atValue_block_), listener, value, block)
```

<a id="sym-1841639"></a>

## MTL::SharedEvent::notifyListener

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 130 · function

```
_MTL_INLINE void MTL::SharedEvent::notifyListener(const class SharedEventListener * listener,uint64_t value,const MTL::SharedEventNotificationFunction & function)
```

Границы Ctags с фрагментами · строки 130–136

```
132 Объявляет — __block MTL::SharedEventNotificationFunction callback = function;
133 Вызывает notifyListener(listener, value, ^void(class SharedEvent* pEvent, std::uint64_t value){ callback(pEvent, value); })
```

<a id="sym-1841640"></a>

## MTL::SharedEvent::newSharedEventHandle

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 139 · function

```
_MTL_INLINE MTL::SharedEventHandle * MTL::SharedEvent::newSharedEventHandle()
```

Границы Ctags · строки 139–142

```
141 Возвращает Object::sendMessage<MTL::SharedEventHandle*>(this, _MTL_PRIVATE_SEL(newSharedEventHandle))
```

<a id="sym-1841641"></a>

## MTL::SharedEvent::waitUntilSignaledValue

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 145 · function

```
_MTL_INLINE bool MTL::SharedEvent::waitUntilSignaledValue(uint64_t value,uint64_t milliseconds)
```

Границы Ctags · строки 145–148

```
147 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(waitUntilSignaledValue_timeoutMS_), value, milliseconds)
```

<a id="sym-1841642"></a>

## MTL::SharedEvent::signaledValue

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 151 · function

```
_MTL_INLINE uint64_t MTL::SharedEvent::signaledValue() const
```

Границы Ctags · строки 151–154

```
153 Возвращает Object::sendMessage<uint64_t>(this, _MTL_PRIVATE_SEL(signaledValue))
```

<a id="sym-1841643"></a>

## MTL::SharedEvent::setSignaledValue

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 156 · function

```
_MTL_INLINE void MTL::SharedEvent::setSignaledValue(uint64_t signaledValue)
```

Границы Ctags · строки 156–159

```
158 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSignaledValue_), signaledValue)
```

<a id="sym-1841644"></a>

## MTL::SharedEventHandle::alloc

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 162 · function

```
_MTL_INLINE MTL::SharedEventHandle * MTL::SharedEventHandle::alloc()
```

Границы Ctags · строки 162–165

```
164 Возвращает NS::Object::alloc<MTL::SharedEventHandle>(_MTL_PRIVATE_CLS(MTLSharedEventHandle))
```

<a id="sym-1841645"></a>

## MTL::SharedEventHandle::init

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 168 · function

```
_MTL_INLINE MTL::SharedEventHandle * MTL::SharedEventHandle::init()
```

Границы Ctags · строки 168–171

```
170 Возвращает NS::Object::init<MTL::SharedEventHandle>()
```

<a id="sym-1841646"></a>

## MTL::SharedEventHandle::label

Source/ThirdParty/MetalCPP/Metal/MTLEvent.hpp, строка 174 · function

```
_MTL_INLINE NS::String * MTL::SharedEventHandle::label() const
```

Границы Ctags · строки 174–177

```
176 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841647"></a>

## MTL::Fence::device

Source/ThirdParty/MetalCPP/Metal/MTLFence.hpp, строка 34 · prototype

```
class:Device * MTL::Fence::device() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841650)

<a id="sym-1841648"></a>

## MTL::Fence::label

Source/ThirdParty/MetalCPP/Metal/MTLFence.hpp, строка 36 · prototype

```
NS::String * MTL::Fence::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841649"></a>

## MTL::Fence::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLFence.hpp, строка 37 · prototype

```
void MTL::Fence::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841650"></a>

## MTL::Fence::device

Source/ThirdParty/MetalCPP/Metal/MTLFence.hpp, строка 43 · function

```
_MTL_INLINE MTL::Device * MTL::Fence::device() const
```

Границы Ctags · строки 43–46

```
45 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1841651"></a>

## MTL::Fence::label

Source/ThirdParty/MetalCPP/Metal/MTLFence.hpp, строка 49 · function

```
_MTL_INLINE NS::String * MTL::Fence::label() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1841652"></a>

## MTL::Fence::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLFence.hpp, строка 54 · function

```
_MTL_INLINE void MTL::Fence::setLabel(const NS::String * label)
```

Границы Ctags · строки 54–57

```
56 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1841653"></a>

## MTL::FunctionConstantValues::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 36 · prototype

```
class:FunctionConstantValues * MTL::FunctionConstantValues::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841659)

<a id="sym-1841654"></a>

## MTL::FunctionConstantValues::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 38 · prototype

```
class:FunctionConstantValues * MTL::FunctionConstantValues::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841660)

<a id="sym-1841655"></a>

## MTL::FunctionConstantValues::setConstantValue

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 40 · prototype

```
void MTL::FunctionConstantValues::setConstantValue(const void * value,MTL::DataType type,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841656"></a>

## MTL::FunctionConstantValues::setConstantValues

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 42 · prototype

```
void MTL::FunctionConstantValues::setConstantValues(const void * values,MTL::DataType type,NS::Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841657"></a>

## MTL::FunctionConstantValues::setConstantValue

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 44 · prototype

```
void MTL::FunctionConstantValues::setConstantValue(const void * value,MTL::DataType type,const NS::String * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841658"></a>

## MTL::FunctionConstantValues::reset

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 46 · prototype

```
void MTL::FunctionConstantValues::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1841659"></a>

## MTL::FunctionConstantValues::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 52 · function

```
_MTL_INLINE MTL::FunctionConstantValues * MTL::FunctionConstantValues::alloc()
```

Границы Ctags · строки 52–55

```
54 Возвращает NS::Object::alloc<MTL::FunctionConstantValues>(_MTL_PRIVATE_CLS(MTLFunctionConstantValues))
```

<a id="sym-1841660"></a>

## MTL::FunctionConstantValues::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 58 · function

```
_MTL_INLINE MTL::FunctionConstantValues * MTL::FunctionConstantValues::init()
```

Границы Ctags · строки 58–61

```
60 Возвращает NS::Object::init<MTL::FunctionConstantValues>()
```

<a id="sym-1841661"></a>

## MTL::FunctionConstantValues::setConstantValue

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 64 · function

```
_MTL_INLINE void MTL::FunctionConstantValues::setConstantValue(const void * value,MTL::DataType type,NS::UInteger index)
```

Границы Ctags · строки 64–67

```
66 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setConstantValue_type_atIndex_), value, type, index)
```

<a id="sym-1841662"></a>

## MTL::FunctionConstantValues::setConstantValues

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 70 · function

```
_MTL_INLINE void MTL::FunctionConstantValues::setConstantValues(const void * values,MTL::DataType type,NS::Range range)
```

Границы Ctags · строки 70–73

```
72 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setConstantValues_type_withRange_), values, type, range)
```

<a id="sym-1841663"></a>

## MTL::FunctionConstantValues::setConstantValue

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 76 · function

```
_MTL_INLINE void MTL::FunctionConstantValues::setConstantValue(const void * value,MTL::DataType type,const NS::String * name)
```

Границы Ctags · строки 76–79

```
78 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setConstantValue_type_withName_), value, type, name)
```

<a id="sym-1841664"></a>

## MTL::FunctionConstantValues::reset

Source/ThirdParty/MetalCPP/Metal/MTLFunctionConstantValues.hpp, строка 82 · function

```
_MTL_INLINE void MTL::FunctionConstantValues::reset()
```

Границы Ctags · строки 82–85

```
84 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(reset))
```

<a id="sym-1841665"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 33 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,FunctionOptions)
```

AST с фрагментами · строки 33–39

```
34 Операция — FunctionOptionNone = 0, FunctionOptionCompileToBinary = 1, FunctionOptionStoreFunctionInMetalScript = 2, FunctionOptionStoreFunctionInMetalPipelinesScript = 2, FunctionOptionFailOnBinaryArchiveMiss = 4
```

<a id="sym-1841666"></a>

## MTL::FunctionDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 44 · prototype

```
class:FunctionDescriptor * MTL::FunctionDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841681)

<a id="sym-1841667"></a>

## MTL::FunctionDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 46 · prototype

```
class:FunctionDescriptor * MTL::FunctionDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841682)

<a id="sym-1841668"></a>

## MTL::FunctionDescriptor::functionDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 48 · prototype

```
class:FunctionDescriptor * MTL::FunctionDescriptor::functionDescriptor()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841683)

<a id="sym-1841669"></a>

## MTL::FunctionDescriptor::name

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 50 · prototype

```
NS::String * MTL::FunctionDescriptor::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841670"></a>

## MTL::FunctionDescriptor::setName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 51 · prototype

```
void MTL::FunctionDescriptor::setName(const NS::String * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841671"></a>

## MTL::FunctionDescriptor::specializedName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 53 · prototype

```
NS::String * MTL::FunctionDescriptor::specializedName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841672"></a>

## MTL::FunctionDescriptor::setSpecializedName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 54 · prototype

```
void MTL::FunctionDescriptor::setSpecializedName(const NS::String * specializedName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841673"></a>

## MTL::FunctionDescriptor::constantValues

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 56 · prototype

```
class:FunctionConstantValues * MTL::FunctionDescriptor::constantValues() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841688)

<a id="sym-1841674"></a>

## MTL::FunctionDescriptor::setConstantValues

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 57 · prototype

```
void MTL::FunctionDescriptor::setConstantValues(const class FunctionConstantValues * constantValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841675"></a>

## MTL::FunctionDescriptor::options

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 59 · prototype

```
MTL::FunctionOptions MTL::FunctionDescriptor::options() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841676"></a>

## MTL::FunctionDescriptor::setOptions

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 60 · prototype

```
void MTL::FunctionDescriptor::setOptions(MTL::FunctionOptions options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841677"></a>

## MTL::FunctionDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 62 · prototype

```
NS::Array * MTL::FunctionDescriptor::binaryArchives() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841678"></a>

## MTL::FunctionDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 63 · prototype

```
void MTL::FunctionDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841679"></a>

## MTL::IntersectionFunctionDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 69 · prototype

```
class:IntersectionFunctionDescriptor * MTL::IntersectionFunctionDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841694)

<a id="sym-1841680"></a>

## MTL::IntersectionFunctionDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 71 · prototype

```
class:IntersectionFunctionDescriptor * MTL::IntersectionFunctionDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841695)

<a id="sym-1841681"></a>

## MTL::FunctionDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 77 · function

```
_MTL_INLINE MTL::FunctionDescriptor * MTL::FunctionDescriptor::alloc()
```

Границы Ctags · строки 77–80

```
79 Возвращает NS::Object::alloc<MTL::FunctionDescriptor>(_MTL_PRIVATE_CLS(MTLFunctionDescriptor))
```

<a id="sym-1841682"></a>

## MTL::FunctionDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 83 · function

```
_MTL_INLINE MTL::FunctionDescriptor * MTL::FunctionDescriptor::init()
```

Границы Ctags · строки 83–86

```
85 Возвращает NS::Object::init<MTL::FunctionDescriptor>()
```

<a id="sym-1841683"></a>

## MTL::FunctionDescriptor::functionDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 89 · function

```
_MTL_INLINE MTL::FunctionDescriptor * MTL::FunctionDescriptor::functionDescriptor()
```

Границы Ctags · строки 89–92

```
91 Возвращает Object::sendMessage<MTL::FunctionDescriptor*>(_MTL_PRIVATE_CLS(MTLFunctionDescriptor), _MTL_PRIVATE_SEL(functionDescriptor))
```

<a id="sym-1841684"></a>

## MTL::FunctionDescriptor::name

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 95 · function

```
_MTL_INLINE NS::String * MTL::FunctionDescriptor::name() const
```

Границы Ctags · строки 95–98

```
97 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1841685"></a>

## MTL::FunctionDescriptor::setName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 100 · function

```
_MTL_INLINE void MTL::FunctionDescriptor::setName(const NS::String * name)
```

Границы Ctags · строки 100–103

```
102 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setName_), name)
```

<a id="sym-1841686"></a>

## MTL::FunctionDescriptor::specializedName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 106 · function

```
_MTL_INLINE NS::String * MTL::FunctionDescriptor::specializedName() const
```

Границы Ctags · строки 106–109

```
108 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(specializedName))
```

<a id="sym-1841687"></a>

## MTL::FunctionDescriptor::setSpecializedName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 111 · function

```
_MTL_INLINE void MTL::FunctionDescriptor::setSpecializedName(const NS::String * specializedName)
```

Границы Ctags · строки 111–114

```
113 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSpecializedName_), specializedName)
```

<a id="sym-1841688"></a>

## MTL::FunctionDescriptor::constantValues

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 117 · function

```
_MTL_INLINE MTL::FunctionConstantValues * MTL::FunctionDescriptor::constantValues() const
```

Границы Ctags · строки 117–120

```
119 Возвращает Object::sendMessage<MTL::FunctionConstantValues*>(this, _MTL_PRIVATE_SEL(constantValues))
```

<a id="sym-1841689"></a>

## MTL::FunctionDescriptor::setConstantValues

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 122 · function

```
_MTL_INLINE void MTL::FunctionDescriptor::setConstantValues(const MTL::FunctionConstantValues * constantValues)
```

Границы Ctags · строки 122–125

```
124 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setConstantValues_), constantValues)
```

<a id="sym-1841690"></a>

## MTL::FunctionDescriptor::options

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 128 · function

```
_MTL_INLINE MTL::FunctionOptions MTL::FunctionDescriptor::options() const
```

Границы Ctags · строки 128–131

```
130 Возвращает Object::sendMessage<MTL::FunctionOptions>(this, _MTL_PRIVATE_SEL(options))
```

<a id="sym-1841691"></a>

## MTL::FunctionDescriptor::setOptions

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 133 · function

```
_MTL_INLINE void MTL::FunctionDescriptor::setOptions(MTL::FunctionOptions options)
```

Границы Ctags · строки 133–136

```
135 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOptions_), options)
```

<a id="sym-1841692"></a>

## MTL::FunctionDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 139 · function

```
_MTL_INLINE NS::Array * MTL::FunctionDescriptor::binaryArchives() const
```

Границы Ctags · строки 139–142

```
141 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(binaryArchives))
```

<a id="sym-1841693"></a>

## MTL::FunctionDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 144 · function

```
_MTL_INLINE void MTL::FunctionDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Границы Ctags · строки 144–147

```
146 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBinaryArchives_), binaryArchives)
```

<a id="sym-1841694"></a>

## MTL::IntersectionFunctionDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 150 · function

```
_MTL_INLINE MTL::IntersectionFunctionDescriptor * MTL::IntersectionFunctionDescriptor::alloc()
```

Границы Ctags · строки 150–153

```
152 Возвращает NS::Object::alloc<MTL::IntersectionFunctionDescriptor>(_MTL_PRIVATE_CLS(MTLIntersectionFunctionDescriptor))
```

<a id="sym-1841695"></a>

## MTL::IntersectionFunctionDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionDescriptor.hpp, строка 156 · function

```
_MTL_INLINE MTL::IntersectionFunctionDescriptor * MTL::IntersectionFunctionDescriptor::init()
```

Границы Ctags · строки 156–159

```
158 Возвращает NS::Object::init<MTL::IntersectionFunctionDescriptor>()
```

<a id="sym-1841696"></a>

## MTL::FunctionHandle::functionType

Source/ThirdParty/MetalCPP/Metal/MTLFunctionHandle.hpp, строка 36 · prototype

```
MTL::FunctionType MTL::FunctionHandle::functionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841697"></a>

## MTL::FunctionHandle::name

Source/ThirdParty/MetalCPP/Metal/MTLFunctionHandle.hpp, строка 38 · prototype

```
NS::String * MTL::FunctionHandle::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841698"></a>

## MTL::FunctionHandle::device

Source/ThirdParty/MetalCPP/Metal/MTLFunctionHandle.hpp, строка 40 · prototype

```
class:Device * MTL::FunctionHandle::device() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841701)

<a id="sym-1841699"></a>

## MTL::FunctionHandle::functionType

Source/ThirdParty/MetalCPP/Metal/MTLFunctionHandle.hpp, строка 46 · function

```
_MTL_INLINE MTL::FunctionType MTL::FunctionHandle::functionType() const
```

Границы Ctags · строки 46–49

```
48 Возвращает Object::sendMessage<MTL::FunctionType>(this, _MTL_PRIVATE_SEL(functionType))
```

<a id="sym-1841700"></a>

## MTL::FunctionHandle::name

Source/ThirdParty/MetalCPP/Metal/MTLFunctionHandle.hpp, строка 52 · function

```
_MTL_INLINE NS::String * MTL::FunctionHandle::name() const
```

Границы Ctags · строки 52–55

```
54 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1841701"></a>

## MTL::FunctionHandle::device

Source/ThirdParty/MetalCPP/Metal/MTLFunctionHandle.hpp, строка 58 · function

```
_MTL_INLINE MTL::Device * MTL::FunctionHandle::device() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1841702"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 33 · function

```
MTL::_MTL_ENUM(NS::UInteger,FunctionLogType)
```

AST с фрагментами · строки 33–35

```
34 Фрагмент с неоднозначным синтаксисом — FunctionLogTypeValidation = 0,
```

<a id="sym-1841703"></a>

## MTL::FunctionLogDebugLocation::functionName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 45 · prototype

```
NS::String * MTL::FunctionLogDebugLocation::functionName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841704"></a>

## MTL::FunctionLogDebugLocation::URL

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 47 · prototype

```
NS::URL * MTL::FunctionLogDebugLocation::URL() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841705"></a>

## MTL::FunctionLogDebugLocation::line

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 49 · prototype

```
NS::UInteger MTL::FunctionLogDebugLocation::line() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841706"></a>

## MTL::FunctionLogDebugLocation::column

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 51 · prototype

```
NS::UInteger MTL::FunctionLogDebugLocation::column() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841707"></a>

## MTL::FunctionLog::type

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 57 · prototype

```
MTL::FunctionLogType MTL::FunctionLog::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841708"></a>

## MTL::FunctionLog::encoderLabel

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 59 · prototype

```
NS::String * MTL::FunctionLog::encoderLabel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841709"></a>

## MTL::FunctionLog::function

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 61 · prototype

```
class:Function * MTL::FunctionLog::function() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841717)

<a id="sym-1841710"></a>

## MTL::FunctionLog::debugLocation

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 63 · prototype

```
class:FunctionLogDebugLocation * MTL::FunctionLog::debugLocation() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841718)

<a id="sym-1841711"></a>

## MTL::FunctionLogDebugLocation::functionName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 69 · function

```
_MTL_INLINE NS::String * MTL::FunctionLogDebugLocation::functionName() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(functionName))
```

<a id="sym-1841712"></a>

## MTL::FunctionLogDebugLocation::URL

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 75 · function

```
_MTL_INLINE NS::URL * MTL::FunctionLogDebugLocation::URL() const
```

Границы Ctags · строки 75–78

```
77 Возвращает Object::sendMessage<NS::URL*>(this, _MTL_PRIVATE_SEL(URL))
```

<a id="sym-1841713"></a>

## MTL::FunctionLogDebugLocation::line

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 81 · function

```
_MTL_INLINE NS::UInteger MTL::FunctionLogDebugLocation::line() const
```

Границы Ctags · строки 81–84

```
83 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(line))
```

<a id="sym-1841714"></a>

## MTL::FunctionLogDebugLocation::column

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 87 · function

```
_MTL_INLINE NS::UInteger MTL::FunctionLogDebugLocation::column() const
```

Границы Ctags · строки 87–90

```
89 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(column))
```

<a id="sym-1841715"></a>

## MTL::FunctionLog::type

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 93 · function

```
_MTL_INLINE MTL::FunctionLogType MTL::FunctionLog::type() const
```

Границы Ctags · строки 93–96

```
95 Возвращает Object::sendMessage<MTL::FunctionLogType>(this, _MTL_PRIVATE_SEL(type))
```

<a id="sym-1841716"></a>

## MTL::FunctionLog::encoderLabel

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 99 · function

```
_MTL_INLINE NS::String * MTL::FunctionLog::encoderLabel() const
```

Границы Ctags · строки 99–102

```
101 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(encoderLabel))
```

<a id="sym-1841717"></a>

## MTL::FunctionLog::function

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 105 · function

```
_MTL_INLINE MTL::Function * MTL::FunctionLog::function() const
```

Границы Ctags · строки 105–108

```
107 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(function))
```

<a id="sym-1841718"></a>

## MTL::FunctionLog::debugLocation

Source/ThirdParty/MetalCPP/Metal/MTLFunctionLog.hpp, строка 111 · function

```
_MTL_INLINE MTL::FunctionLogDebugLocation * MTL::FunctionLog::debugLocation() const
```

Границы Ctags · строки 111–114

```
113 Возвращает Object::sendMessage<MTL::FunctionLogDebugLocation*>(this, _MTL_PRIVATE_SEL(debugLocation))
```

<a id="sym-1841719"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 33 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,StitchedLibraryOptions)
```

AST с фрагментами · строки 33–38

```
34 Операция — StitchedLibraryOptionNone = 0, StitchedLibraryOptionFailOnBinaryArchiveMiss = 1, StitchedLibraryOptionStoreLibraryInMetalScript = 2, StitchedLibraryOptionStoreLibraryInMetalPipelinesScript = 2
```

<a id="sym-1841720"></a>

## MTL::FunctionStitchingAttributeAlwaysInline::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 48 · prototype

```
class:FunctionStitchingAttributeAlwaysInline * MTL::FunctionStitchingAttributeAlwaysInline::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841757)

<a id="sym-1841721"></a>

## MTL::FunctionStitchingAttributeAlwaysInline::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 50 · prototype

```
class:FunctionStitchingAttributeAlwaysInline * MTL::FunctionStitchingAttributeAlwaysInline::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841758)

<a id="sym-1841722"></a>

## MTL::FunctionStitchingInputNode::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 61 · prototype

```
class:FunctionStitchingInputNode * MTL::FunctionStitchingInputNode::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841759)

<a id="sym-1841723"></a>

## MTL::FunctionStitchingInputNode::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 63 · prototype

```
class:FunctionStitchingInputNode * MTL::FunctionStitchingInputNode::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841760)

<a id="sym-1841724"></a>

## MTL::FunctionStitchingInputNode::argumentIndex

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 65 · prototype

```
NS::UInteger MTL::FunctionStitchingInputNode::argumentIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841725"></a>

## MTL::FunctionStitchingInputNode::setArgumentIndex

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 66 · prototype

```
void MTL::FunctionStitchingInputNode::setArgumentIndex(NS::UInteger argumentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841726"></a>

## MTL::FunctionStitchingInputNode::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 68 · prototype

```
MTL::FunctionStitchingInputNode * MTL::FunctionStitchingInputNode::init(NS::UInteger argument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841727"></a>

## MTL::FunctionStitchingFunctionNode::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 74 · prototype

```
class:FunctionStitchingFunctionNode * MTL::FunctionStitchingFunctionNode::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841764)

<a id="sym-1841728"></a>

## MTL::FunctionStitchingFunctionNode::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 76 · prototype

```
class:FunctionStitchingFunctionNode * MTL::FunctionStitchingFunctionNode::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841765)

<a id="sym-1841729"></a>

## MTL::FunctionStitchingFunctionNode::name

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 78 · prototype

```
NS::String * MTL::FunctionStitchingFunctionNode::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841730"></a>

## MTL::FunctionStitchingFunctionNode::setName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 79 · prototype

```
void MTL::FunctionStitchingFunctionNode::setName(const NS::String * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841731"></a>

## MTL::FunctionStitchingFunctionNode::arguments

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 81 · prototype

```
NS::Array * MTL::FunctionStitchingFunctionNode::arguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841732"></a>

## MTL::FunctionStitchingFunctionNode::setArguments

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 82 · prototype

```
void MTL::FunctionStitchingFunctionNode::setArguments(const NS::Array * arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841733"></a>

## MTL::FunctionStitchingFunctionNode::controlDependencies

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 84 · prototype

```
NS::Array * MTL::FunctionStitchingFunctionNode::controlDependencies() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841734"></a>

## MTL::FunctionStitchingFunctionNode::setControlDependencies

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 85 · prototype

```
void MTL::FunctionStitchingFunctionNode::setControlDependencies(const NS::Array * controlDependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841735"></a>

## MTL::FunctionStitchingFunctionNode::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 87 · prototype

```
MTL::FunctionStitchingFunctionNode * MTL::FunctionStitchingFunctionNode::init(const NS::String * name,const NS::Array * arguments,const NS::Array * controlDependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841736"></a>

## MTL::FunctionStitchingGraph::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 93 · prototype

```
class:FunctionStitchingGraph * MTL::FunctionStitchingGraph::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841773)

<a id="sym-1841737"></a>

## MTL::FunctionStitchingGraph::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 95 · prototype

```
class:FunctionStitchingGraph * MTL::FunctionStitchingGraph::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841774)

<a id="sym-1841738"></a>

## MTL::FunctionStitchingGraph::functionName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 97 · prototype

```
NS::String * MTL::FunctionStitchingGraph::functionName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841739"></a>

## MTL::FunctionStitchingGraph::setFunctionName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 98 · prototype

```
void MTL::FunctionStitchingGraph::setFunctionName(const NS::String * functionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841740"></a>

## MTL::FunctionStitchingGraph::nodes

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 100 · prototype

```
NS::Array * MTL::FunctionStitchingGraph::nodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841741"></a>

## MTL::FunctionStitchingGraph::setNodes

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 101 · prototype

```
void MTL::FunctionStitchingGraph::setNodes(const NS::Array * nodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841742"></a>

## MTL::FunctionStitchingGraph::outputNode

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 103 · prototype

```
class:FunctionStitchingFunctionNode * MTL::FunctionStitchingGraph::outputNode() const
```

[Разбор связанной реализации](symbols-1842.md#sym-1841779)

<a id="sym-1841743"></a>

## MTL::FunctionStitchingGraph::setOutputNode

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 104 · prototype

```
void MTL::FunctionStitchingGraph::setOutputNode(const class FunctionStitchingFunctionNode * outputNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841744"></a>

## MTL::FunctionStitchingGraph::attributes

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 106 · prototype

```
NS::Array * MTL::FunctionStitchingGraph::attributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841745"></a>

## MTL::FunctionStitchingGraph::setAttributes

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 107 · prototype

```
void MTL::FunctionStitchingGraph::setAttributes(const NS::Array * attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841746"></a>

## MTL::FunctionStitchingGraph::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 109 · prototype

```
MTL::FunctionStitchingGraph * MTL::FunctionStitchingGraph::init(const NS::String * functionName,const NS::Array * nodes,const class FunctionStitchingFunctionNode * outputNode,const NS::Array * attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841747"></a>

## MTL::StitchedLibraryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 115 · prototype

```
class:StitchedLibraryDescriptor * MTL::StitchedLibraryDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841784)

<a id="sym-1841748"></a>

## MTL::StitchedLibraryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 117 · prototype

```
class:StitchedLibraryDescriptor * MTL::StitchedLibraryDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841785)

<a id="sym-1841749"></a>

## MTL::StitchedLibraryDescriptor::functionGraphs

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 119 · prototype

```
NS::Array * MTL::StitchedLibraryDescriptor::functionGraphs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841750"></a>

## MTL::StitchedLibraryDescriptor::setFunctionGraphs

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 120 · prototype

```
void MTL::StitchedLibraryDescriptor::setFunctionGraphs(const NS::Array * functionGraphs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841751"></a>

## MTL::StitchedLibraryDescriptor::functions

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 122 · prototype

```
NS::Array * MTL::StitchedLibraryDescriptor::functions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841752"></a>

## MTL::StitchedLibraryDescriptor::setFunctions

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 123 · prototype

```
void MTL::StitchedLibraryDescriptor::setFunctions(const NS::Array * functions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841753"></a>

## MTL::StitchedLibraryDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 125 · prototype

```
NS::Array * MTL::StitchedLibraryDescriptor::binaryArchives() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841754"></a>

## MTL::StitchedLibraryDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 126 · prototype

```
void MTL::StitchedLibraryDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841755"></a>

## MTL::StitchedLibraryDescriptor::options

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 128 · prototype

```
MTL::StitchedLibraryOptions MTL::StitchedLibraryDescriptor::options() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841756"></a>

## MTL::StitchedLibraryDescriptor::setOptions

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 129 · prototype

```
void MTL::StitchedLibraryDescriptor::setOptions(MTL::StitchedLibraryOptions options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841757"></a>

## MTL::FunctionStitchingAttributeAlwaysInline::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 135 · function

```
_MTL_INLINE MTL::FunctionStitchingAttributeAlwaysInline * MTL::FunctionStitchingAttributeAlwaysInline::alloc()
```

Границы Ctags · строки 135–138

```
137 Возвращает NS::Object::alloc<MTL::FunctionStitchingAttributeAlwaysInline>(_MTL_PRIVATE_CLS(MTLFunctionStitchingAttributeAlwaysInline))
```

<a id="sym-1841758"></a>

## MTL::FunctionStitchingAttributeAlwaysInline::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 141 · function

```
_MTL_INLINE MTL::FunctionStitchingAttributeAlwaysInline * MTL::FunctionStitchingAttributeAlwaysInline::init()
```

Границы Ctags · строки 141–144

```
143 Возвращает NS::Object::init<MTL::FunctionStitchingAttributeAlwaysInline>()
```

<a id="sym-1841759"></a>

## MTL::FunctionStitchingInputNode::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 147 · function

```
_MTL_INLINE MTL::FunctionStitchingInputNode * MTL::FunctionStitchingInputNode::alloc()
```

Границы Ctags · строки 147–150

```
149 Возвращает NS::Object::alloc<MTL::FunctionStitchingInputNode>(_MTL_PRIVATE_CLS(MTLFunctionStitchingInputNode))
```

<a id="sym-1841760"></a>

## MTL::FunctionStitchingInputNode::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 153 · function

```
_MTL_INLINE MTL::FunctionStitchingInputNode * MTL::FunctionStitchingInputNode::init()
```

Границы Ctags · строки 153–156

```
155 Возвращает NS::Object::init<MTL::FunctionStitchingInputNode>()
```

<a id="sym-1841761"></a>

## MTL::FunctionStitchingInputNode::argumentIndex

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 159 · function

```
_MTL_INLINE NS::UInteger MTL::FunctionStitchingInputNode::argumentIndex() const
```

Границы Ctags · строки 159–162

```
161 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(argumentIndex))
```

<a id="sym-1841762"></a>

## MTL::FunctionStitchingInputNode::setArgumentIndex

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 164 · function

```
_MTL_INLINE void MTL::FunctionStitchingInputNode::setArgumentIndex(NS::UInteger argumentIndex)
```

Границы Ctags · строки 164–167

```
166 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setArgumentIndex_), argumentIndex)
```

<a id="sym-1841763"></a>

## MTL::FunctionStitchingInputNode::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 170 · function

```
_MTL_INLINE MTL::FunctionStitchingInputNode * MTL::FunctionStitchingInputNode::init(NS::UInteger argument)
```

Границы Ctags · строки 170–173

```
172 Возвращает Object::sendMessage<MTL::FunctionStitchingInputNode*>(this, _MTL_PRIVATE_SEL(initWithArgumentIndex_), argument)
```

<a id="sym-1841764"></a>

## MTL::FunctionStitchingFunctionNode::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 176 · function

```
_MTL_INLINE MTL::FunctionStitchingFunctionNode * MTL::FunctionStitchingFunctionNode::alloc()
```

Границы Ctags · строки 176–179

```
178 Возвращает NS::Object::alloc<MTL::FunctionStitchingFunctionNode>(_MTL_PRIVATE_CLS(MTLFunctionStitchingFunctionNode))
```

<a id="sym-1841765"></a>

## MTL::FunctionStitchingFunctionNode::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 182 · function

```
_MTL_INLINE MTL::FunctionStitchingFunctionNode * MTL::FunctionStitchingFunctionNode::init()
```

Границы Ctags · строки 182–185

```
184 Возвращает NS::Object::init<MTL::FunctionStitchingFunctionNode>()
```

<a id="sym-1841766"></a>

## MTL::FunctionStitchingFunctionNode::name

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 188 · function

```
_MTL_INLINE NS::String * MTL::FunctionStitchingFunctionNode::name() const
```

Границы Ctags · строки 188–191

```
190 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(name))
```

<a id="sym-1841767"></a>

## MTL::FunctionStitchingFunctionNode::setName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 193 · function

```
_MTL_INLINE void MTL::FunctionStitchingFunctionNode::setName(const NS::String * name)
```

Границы Ctags · строки 193–196

```
195 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setName_), name)
```

<a id="sym-1841768"></a>

## MTL::FunctionStitchingFunctionNode::arguments

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 199 · function

```
_MTL_INLINE NS::Array * MTL::FunctionStitchingFunctionNode::arguments() const
```

Границы Ctags · строки 199–202

```
201 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(arguments))
```

<a id="sym-1841769"></a>

## MTL::FunctionStitchingFunctionNode::setArguments

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 204 · function

```
_MTL_INLINE void MTL::FunctionStitchingFunctionNode::setArguments(const NS::Array * arguments)
```

Границы Ctags · строки 204–207

```
206 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setArguments_), arguments)
```

<a id="sym-1841770"></a>

## MTL::FunctionStitchingFunctionNode::controlDependencies

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 210 · function

```
_MTL_INLINE NS::Array * MTL::FunctionStitchingFunctionNode::controlDependencies() const
```

Границы Ctags · строки 210–213

```
212 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(controlDependencies))
```

<a id="sym-1841771"></a>

## MTL::FunctionStitchingFunctionNode::setControlDependencies

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 215 · function

```
_MTL_INLINE void MTL::FunctionStitchingFunctionNode::setControlDependencies(const NS::Array * controlDependencies)
```

Границы Ctags · строки 215–218

```
217 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setControlDependencies_), controlDependencies)
```

<a id="sym-1841772"></a>

## MTL::FunctionStitchingFunctionNode::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 221 · function

```
_MTL_INLINE MTL::FunctionStitchingFunctionNode * MTL::FunctionStitchingFunctionNode::init(const NS::String * name,const NS::Array * arguments,const NS::Array * controlDependencies)
```

Границы Ctags · строки 221–224

```
223 Возвращает Object::sendMessage<MTL::FunctionStitchingFunctionNode*>(this, _MTL_PRIVATE_SEL(initWithName_arguments_controlDependencies_), name, arguments, controlDependencies)
```

<a id="sym-1841773"></a>

## MTL::FunctionStitchingGraph::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 227 · function

```
_MTL_INLINE MTL::FunctionStitchingGraph * MTL::FunctionStitchingGraph::alloc()
```

Границы Ctags · строки 227–230

```
229 Возвращает NS::Object::alloc<MTL::FunctionStitchingGraph>(_MTL_PRIVATE_CLS(MTLFunctionStitchingGraph))
```

<a id="sym-1841774"></a>

## MTL::FunctionStitchingGraph::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 233 · function

```
_MTL_INLINE MTL::FunctionStitchingGraph * MTL::FunctionStitchingGraph::init()
```

Границы Ctags · строки 233–236

```
235 Возвращает NS::Object::init<MTL::FunctionStitchingGraph>()
```

<a id="sym-1841775"></a>

## MTL::FunctionStitchingGraph::functionName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 239 · function

```
_MTL_INLINE NS::String * MTL::FunctionStitchingGraph::functionName() const
```

Границы Ctags · строки 239–242

```
241 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(functionName))
```

<a id="sym-1841776"></a>

## MTL::FunctionStitchingGraph::setFunctionName

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 244 · function

```
_MTL_INLINE void MTL::FunctionStitchingGraph::setFunctionName(const NS::String * functionName)
```

Границы Ctags · строки 244–247

```
246 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFunctionName_), functionName)
```

<a id="sym-1841777"></a>

## MTL::FunctionStitchingGraph::nodes

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 250 · function

```
_MTL_INLINE NS::Array * MTL::FunctionStitchingGraph::nodes() const
```

Границы Ctags · строки 250–253

```
252 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(nodes))
```

<a id="sym-1841778"></a>

## MTL::FunctionStitchingGraph::setNodes

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 255 · function

```
_MTL_INLINE void MTL::FunctionStitchingGraph::setNodes(const NS::Array * nodes)
```

Границы Ctags · строки 255–258

```
257 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setNodes_), nodes)
```

<a id="sym-1841779"></a>

## MTL::FunctionStitchingGraph::outputNode

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 261 · function

```
_MTL_INLINE MTL::FunctionStitchingFunctionNode * MTL::FunctionStitchingGraph::outputNode() const
```

Границы Ctags · строки 261–264

```
263 Возвращает Object::sendMessage<MTL::FunctionStitchingFunctionNode*>(this, _MTL_PRIVATE_SEL(outputNode))
```

<a id="sym-1841780"></a>

## MTL::FunctionStitchingGraph::setOutputNode

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 266 · function

```
_MTL_INLINE void MTL::FunctionStitchingGraph::setOutputNode(const MTL::FunctionStitchingFunctionNode * outputNode)
```

Границы Ctags · строки 266–269

```
268 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOutputNode_), outputNode)
```

<a id="sym-1841781"></a>

## MTL::FunctionStitchingGraph::attributes

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 272 · function

```
_MTL_INLINE NS::Array * MTL::FunctionStitchingGraph::attributes() const
```

Границы Ctags · строки 272–275

```
274 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(attributes))
```

<a id="sym-1841782"></a>

## MTL::FunctionStitchingGraph::setAttributes

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 277 · function

```
_MTL_INLINE void MTL::FunctionStitchingGraph::setAttributes(const NS::Array * attributes)
```

Границы Ctags · строки 277–280

```
279 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAttributes_), attributes)
```

<a id="sym-1841783"></a>

## MTL::FunctionStitchingGraph::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 283 · function

```
_MTL_INLINE MTL::FunctionStitchingGraph * MTL::FunctionStitchingGraph::init(const NS::String * functionName,const NS::Array * nodes,const MTL::FunctionStitchingFunctionNode * outputNode,const NS::Array * attributes)
```

Границы Ctags · строки 283–286

```
285 Возвращает Object::sendMessage<MTL::FunctionStitchingGraph*>(this, _MTL_PRIVATE_SEL(initWithFunctionName_nodes_outputNode_attributes_), functionName, nodes, outputNode, attributes)
```

<a id="sym-1841784"></a>

## MTL::StitchedLibraryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 289 · function

```
_MTL_INLINE MTL::StitchedLibraryDescriptor * MTL::StitchedLibraryDescriptor::alloc()
```

Границы Ctags · строки 289–292

```
291 Возвращает NS::Object::alloc<MTL::StitchedLibraryDescriptor>(_MTL_PRIVATE_CLS(MTLStitchedLibraryDescriptor))
```

<a id="sym-1841785"></a>

## MTL::StitchedLibraryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 295 · function

```
_MTL_INLINE MTL::StitchedLibraryDescriptor * MTL::StitchedLibraryDescriptor::init()
```

Границы Ctags · строки 295–298

```
297 Возвращает NS::Object::init<MTL::StitchedLibraryDescriptor>()
```

<a id="sym-1841786"></a>

## MTL::StitchedLibraryDescriptor::functionGraphs

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 301 · function

```
_MTL_INLINE NS::Array * MTL::StitchedLibraryDescriptor::functionGraphs() const
```

Границы Ctags · строки 301–304

```
303 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(functionGraphs))
```

<a id="sym-1841787"></a>

## MTL::StitchedLibraryDescriptor::setFunctionGraphs

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 306 · function

```
_MTL_INLINE void MTL::StitchedLibraryDescriptor::setFunctionGraphs(const NS::Array * functionGraphs)
```

Границы Ctags · строки 306–309

```
308 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFunctionGraphs_), functionGraphs)
```

<a id="sym-1841788"></a>

## MTL::StitchedLibraryDescriptor::functions

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 312 · function

```
_MTL_INLINE NS::Array * MTL::StitchedLibraryDescriptor::functions() const
```

Границы Ctags · строки 312–315

```
314 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(functions))
```

<a id="sym-1841789"></a>

## MTL::StitchedLibraryDescriptor::setFunctions

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 317 · function

```
_MTL_INLINE void MTL::StitchedLibraryDescriptor::setFunctions(const NS::Array * functions)
```

Границы Ctags · строки 317–320

```
319 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFunctions_), functions)
```

<a id="sym-1841790"></a>

## MTL::StitchedLibraryDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 323 · function

```
_MTL_INLINE NS::Array * MTL::StitchedLibraryDescriptor::binaryArchives() const
```

Границы Ctags · строки 323–326

```
325 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(binaryArchives))
```

<a id="sym-1841791"></a>

## MTL::StitchedLibraryDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 328 · function

```
_MTL_INLINE void MTL::StitchedLibraryDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Границы Ctags · строки 328–331

```
330 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBinaryArchives_), binaryArchives)
```

<a id="sym-1841792"></a>

## MTL::StitchedLibraryDescriptor::options

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 334 · function

```
_MTL_INLINE MTL::StitchedLibraryOptions MTL::StitchedLibraryDescriptor::options() const
```

Границы Ctags · строки 334–337

```
336 Возвращает Object::sendMessage<MTL::StitchedLibraryOptions>(this, _MTL_PRIVATE_SEL(options))
```

<a id="sym-1841793"></a>

## MTL::StitchedLibraryDescriptor::setOptions

Source/ThirdParty/MetalCPP/Metal/MTLFunctionStitching.hpp, строка 339 · function

```
_MTL_INLINE void MTL::StitchedLibraryDescriptor::setOptions(MTL::StitchedLibraryOptions options)
```

Границы Ctags · строки 339–342

```
341 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOptions_), options)
```

<a id="sym-1841794"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 27 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructureBoundingBoxGeometryDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841795"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 28 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructureCurveGeometryDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841796"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 29 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructureDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841797"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 30 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructureGeometryDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841798"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 31 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructureMotionBoundingBoxGeometryDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841799"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 32 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructureMotionCurveGeometryDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841800"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 33 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructureMotionTriangleGeometryDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841801"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 34 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructurePassDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841802"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 35 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructurePassSampleBufferAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841803"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 36 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructurePassSampleBufferAttachmentDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841804"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 37 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAccelerationStructureTriangleGeometryDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841805"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 38 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLArchitecture)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841806"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 39 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLArgument)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841807"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 40 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLArgumentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841808"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 41 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLArrayType)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841809"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 42 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAttribute)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841810"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 43 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAttributeDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841811"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 44 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLAttributeDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841812"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 45 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLBinaryArchiveDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841813"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 46 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLBlitPassDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841814"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 47 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLBlitPassSampleBufferAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841815"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 48 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLBlitPassSampleBufferAttachmentDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841816"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 49 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLBufferLayoutDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841817"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 50 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLBufferLayoutDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841818"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 51 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLCaptureDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841819"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 52 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLCaptureManager)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841820"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 53 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLCommandBufferDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841821"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 54 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLCommandQueueDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841822"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 55 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLCompileOptions)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841823"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 56 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLComputePassDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841824"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 57 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLComputePassSampleBufferAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841825"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 58 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLComputePassSampleBufferAttachmentDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841826"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 59 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLComputePipelineDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841827"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 60 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLComputePipelineReflection)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841828"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 61 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLCounterSampleBufferDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841829"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 62 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLDepthStencilDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841830"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 63 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLFunctionConstant)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841831"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 64 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLFunctionConstantValues)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841832"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 65 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLFunctionDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841833"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 66 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLFunctionStitchingAttributeAlwaysInline)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841834"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 67 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLFunctionStitchingFunctionNode)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841835"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 68 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLFunctionStitchingGraph)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841836"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 69 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLFunctionStitchingInputNode)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841837"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 70 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLHeapDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841838"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 71 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLIOCommandQueueDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841839"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 72 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLIndirectCommandBufferDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841840"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 73 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLIndirectInstanceAccelerationStructureDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841841"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 74 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLInstanceAccelerationStructureDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841842"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 75 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLIntersectionFunctionDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841843"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 76 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLIntersectionFunctionTableDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841844"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 77 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLLinkedFunctions)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841845"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 78 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLLogStateDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841846"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 79 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLMeshRenderPipelineDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841847"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 80 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLMotionKeyframeData)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841848"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 81 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLPipelineBufferDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841849"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 82 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLPipelineBufferDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841850"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 83 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLPointerType)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841851"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 84 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLPrimitiveAccelerationStructureDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841852"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 85 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRasterizationRateLayerArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841853"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 86 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRasterizationRateLayerDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841854"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 87 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRasterizationRateMapDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841855"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 88 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRasterizationRateSampleArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841856"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 89 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPassAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841857"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 90 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPassColorAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841858"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 91 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPassColorAttachmentDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841859"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 92 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPassDepthAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841860"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 93 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPassDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841861"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 94 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPassSampleBufferAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841862"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 95 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPassSampleBufferAttachmentDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841863"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 96 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPassStencilAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841864"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 97 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPipelineColorAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841865"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 98 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPipelineColorAttachmentDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841866"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 99 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPipelineDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841867"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 100 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPipelineFunctionsDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841868"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 101 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLRenderPipelineReflection)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841869"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 102 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLResidencySetDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841870"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 103 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLResourceStatePassDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841871"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 104 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLResourceStatePassSampleBufferAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841872"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 105 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLResourceStatePassSampleBufferAttachmentDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841873"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 106 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLSamplerDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841874"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 107 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLSharedEventHandle)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841875"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 108 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLSharedEventListener)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841876"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 109 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLSharedTextureHandle)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841877"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 110 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLStageInputOutputDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841878"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 111 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLStencilDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841879"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 112 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLStitchedLibraryDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841880"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 113 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLStructMember)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841881"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 114 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLStructType)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841882"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 115 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLTextureDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841883"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 116 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLTextureReferenceType)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841884"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 117 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLTileRenderPipelineColorAttachmentDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841885"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 118 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLTileRenderPipelineColorAttachmentDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841886"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 119 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLTileRenderPipelineDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841887"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 120 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLType)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841888"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 121 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLVertexAttribute)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841889"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 122 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLVertexAttributeDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841890"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 123 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLVertexAttributeDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841891"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 124 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLVertexBufferLayoutDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841892"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 125 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLVertexBufferLayoutDescriptorArray)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841893"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 126 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLVertexDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841894"></a>

## MTL::Private::Class::_MTL_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 127 · prototype

```
MTL::Private::Class::_MTL_PRIVATE_DEF_CLS(MTLVisibleFunctionTableDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-2071)

<a id="sym-1841895"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 134 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLAccelerationStructure)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841896"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 135 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLAccelerationStructureCommandEncoder)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841897"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 136 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLAllocation)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841898"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 137 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLArgumentEncoder)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841899"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 138 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLBinaryArchive)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841900"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 139 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLBinding)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841901"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 140 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLBlitCommandEncoder)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841902"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 141 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLBuffer)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841903"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 142 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLBufferBinding)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841904"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 143 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLCommandBuffer)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841905"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 144 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLCommandBufferEncoderInfo)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841906"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 145 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLCommandEncoder)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841907"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 146 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLCommandQueue)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841908"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 147 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLComputeCommandEncoder)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841909"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 148 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLComputePipelineState)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841910"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 149 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLCounter)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841911"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 150 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLCounterSampleBuffer)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841912"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 151 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLCounterSet)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841913"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 152 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLDepthStencilState)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841914"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 153 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLDevice)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841915"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 154 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLDrawable)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841916"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 155 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLDynamicLibrary)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841917"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 156 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLEvent)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841918"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 157 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLFence)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841919"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 158 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLFunction)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841920"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 159 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLFunctionHandle)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841921"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 160 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLFunctionLog)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841922"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 161 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLFunctionLogDebugLocation)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841923"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 162 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLFunctionStitchingAttribute)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841924"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 163 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLFunctionStitchingNode)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841925"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 164 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLHeap)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841926"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 165 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIOCommandBuffer)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841927"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 166 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIOCommandQueue)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841928"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 167 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIOFileHandle)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841929"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 168 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIOScratchBuffer)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841930"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 169 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIOScratchBufferAllocator)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841931"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 170 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIndirectCommandBuffer)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841932"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 171 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIndirectComputeCommand)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841933"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 172 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIndirectRenderCommand)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841934"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 173 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLIntersectionFunctionTable)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841935"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 174 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLLibrary)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841936"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 175 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLLogContainer)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841937"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 176 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLLogState)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841938"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 177 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLObjectPayloadBinding)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841939"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 178 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLParallelRenderCommandEncoder)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841940"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 179 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLRasterizationRateMap)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841941"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 180 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLRenderCommandEncoder)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841942"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 181 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLRenderPipelineState)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841943"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 182 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLResidencySet)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841944"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 183 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLResource)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841945"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 184 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLResourceStateCommandEncoder)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841946"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 185 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLSamplerState)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841947"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 186 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLSharedEvent)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841948"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 187 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLTexture)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841949"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 188 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLTextureBinding)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841950"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 189 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLThreadgroupBinding)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841951"></a>

## MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO

Source/ThirdParty/MetalCPP/Metal/MTLHeaderBridge.hpp, строка 190 · prototype

```
MTL::Private::Protocol::_MTL_PRIVATE_DEF_PRO(MTLVisibleFunctionTable)
```

[Одноимённые определения макроса](macros.md#macro-2073)

<a id="sym-1841952"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 36 · function

```
MTL::_MTL_ENUM(NS::Integer,HeapType)
```

AST с фрагментами · строки 36–40

```
37 Операция — HeapTypeAutomatic = 0, HeapTypePlacement = 1, HeapTypeSparse = 2
```

<a id="sym-1841953"></a>

## MTL::HeapDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 45 · prototype

```
class:HeapDescriptor * MTL::HeapDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841990)

<a id="sym-1841954"></a>

## MTL::HeapDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 47 · prototype

```
class:HeapDescriptor * MTL::HeapDescriptor::init()
```

[Разбор связанной реализации](symbols-1842.md#sym-1841991)

<a id="sym-1841955"></a>

## MTL::HeapDescriptor::size

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 49 · prototype

```
NS::UInteger MTL::HeapDescriptor::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841956"></a>

## MTL::HeapDescriptor::setSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 50 · prototype

```
void MTL::HeapDescriptor::setSize(NS::UInteger size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841957"></a>

## MTL::HeapDescriptor::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 52 · prototype

```
MTL::StorageMode MTL::HeapDescriptor::storageMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841958"></a>

## MTL::HeapDescriptor::setStorageMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 53 · prototype

```
void MTL::HeapDescriptor::setStorageMode(MTL::StorageMode storageMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841959"></a>

## MTL::HeapDescriptor::cpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 55 · prototype

```
MTL::CPUCacheMode MTL::HeapDescriptor::cpuCacheMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841960"></a>

## MTL::HeapDescriptor::setCpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 56 · prototype

```
void MTL::HeapDescriptor::setCpuCacheMode(MTL::CPUCacheMode cpuCacheMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841961"></a>

## MTL::HeapDescriptor::sparsePageSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 58 · prototype

```
MTL::SparsePageSize MTL::HeapDescriptor::sparsePageSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841962"></a>

## MTL::HeapDescriptor::setSparsePageSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 59 · prototype

```
void MTL::HeapDescriptor::setSparsePageSize(MTL::SparsePageSize sparsePageSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841963"></a>

## MTL::HeapDescriptor::hazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 61 · prototype

```
MTL::HazardTrackingMode MTL::HeapDescriptor::hazardTrackingMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841964"></a>

## MTL::HeapDescriptor::setHazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 62 · prototype

```
void MTL::HeapDescriptor::setHazardTrackingMode(MTL::HazardTrackingMode hazardTrackingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841965"></a>

## MTL::HeapDescriptor::resourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 64 · prototype

```
MTL::ResourceOptions MTL::HeapDescriptor::resourceOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841966"></a>

## MTL::HeapDescriptor::setResourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 65 · prototype

```
void MTL::HeapDescriptor::setResourceOptions(MTL::ResourceOptions resourceOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841967"></a>

## MTL::HeapDescriptor::type

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 67 · prototype

```
MTL::HeapType MTL::HeapDescriptor::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841968"></a>

## MTL::HeapDescriptor::setType

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 68 · prototype

```
void MTL::HeapDescriptor::setType(MTL::HeapType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841969"></a>

## MTL::Heap::label

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 74 · prototype

```
NS::String * MTL::Heap::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841970"></a>

## MTL::Heap::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 75 · prototype

```
void MTL::Heap::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841971"></a>

## MTL::Heap::device

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 77 · prototype

```
class:Device * MTL::Heap::device() const
```

[Разбор связанной реализации](symbols-1843.md#sym-1842008)

<a id="sym-1841972"></a>

## MTL::Heap::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 79 · prototype

```
MTL::StorageMode MTL::Heap::storageMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841973"></a>

## MTL::Heap::cpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 81 · prototype

```
MTL::CPUCacheMode MTL::Heap::cpuCacheMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841974"></a>

## MTL::Heap::hazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 83 · prototype

```
MTL::HazardTrackingMode MTL::Heap::hazardTrackingMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841975"></a>

## MTL::Heap::resourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 85 · prototype

```
MTL::ResourceOptions MTL::Heap::resourceOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841976"></a>

## MTL::Heap::size

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 87 · prototype

```
NS::UInteger MTL::Heap::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841977"></a>

## MTL::Heap::usedSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 89 · prototype

```
NS::UInteger MTL::Heap::usedSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841978"></a>

## MTL::Heap::currentAllocatedSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 91 · prototype

```
NS::UInteger MTL::Heap::currentAllocatedSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841979"></a>

## MTL::Heap::maxAvailableSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 93 · prototype

```
NS::UInteger MTL::Heap::maxAvailableSize(NS::UInteger alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841980"></a>

## MTL::Heap::newBuffer

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 95 · prototype

```
class:Buffer * MTL::Heap::newBuffer(NS::UInteger length,MTL::ResourceOptions options)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842017)

<a id="sym-1841981"></a>

## MTL::Heap::newTexture

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 97 · prototype

```
class:Texture * MTL::Heap::newTexture(const class TextureDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841982"></a>

## MTL::Heap::setPurgeableState

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 99 · prototype

```
MTL::PurgeableState MTL::Heap::setPurgeableState(MTL::PurgeableState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841983"></a>

## MTL::Heap::type

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 101 · prototype

```
MTL::HeapType MTL::Heap::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1841984"></a>

## MTL::Heap::newBuffer

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 103 · prototype

```
class:Buffer * MTL::Heap::newBuffer(NS::UInteger length,MTL::ResourceOptions options,NS::UInteger offset)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842021)

<a id="sym-1841985"></a>

## MTL::Heap::newTexture

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 105 · prototype

```
class:Texture * MTL::Heap::newTexture(const class TextureDescriptor * descriptor,NS::UInteger offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841986"></a>

## MTL::Heap::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 107 · prototype

```
class:AccelerationStructure * MTL::Heap::newAccelerationStructure(NS::UInteger size)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842023)

<a id="sym-1841987"></a>

## MTL::Heap::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 109 · prototype

```
class:AccelerationStructure * MTL::Heap::newAccelerationStructure(const class AccelerationStructureDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841988"></a>

## MTL::Heap::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 111 · prototype

```
class:AccelerationStructure * MTL::Heap::newAccelerationStructure(NS::UInteger size,NS::UInteger offset)
```

[Разбор связанной реализации](symbols-1843.md#sym-1842025)

<a id="sym-1841989"></a>

## MTL::Heap::newAccelerationStructure

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 113 · prototype

```
class:AccelerationStructure * MTL::Heap::newAccelerationStructure(const class AccelerationStructureDescriptor * descriptor,NS::UInteger offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1841990"></a>

## MTL::HeapDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 119 · function

```
_MTL_INLINE MTL::HeapDescriptor * MTL::HeapDescriptor::alloc()
```

Границы Ctags · строки 119–122

```
121 Возвращает NS::Object::alloc<MTL::HeapDescriptor>(_MTL_PRIVATE_CLS(MTLHeapDescriptor))
```

<a id="sym-1841991"></a>

## MTL::HeapDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 125 · function

```
_MTL_INLINE MTL::HeapDescriptor * MTL::HeapDescriptor::init()
```

Границы Ctags · строки 125–128

```
127 Возвращает NS::Object::init<MTL::HeapDescriptor>()
```

<a id="sym-1841992"></a>

## MTL::HeapDescriptor::size

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 131 · function

```
_MTL_INLINE NS::UInteger MTL::HeapDescriptor::size() const
```

Границы Ctags · строки 131–134

```
133 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(size))
```

<a id="sym-1841993"></a>

## MTL::HeapDescriptor::setSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 136 · function

```
_MTL_INLINE void MTL::HeapDescriptor::setSize(NS::UInteger size)
```

Границы Ctags · строки 136–139

```
138 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSize_), size)
```

<a id="sym-1841994"></a>

## MTL::HeapDescriptor::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 142 · function

```
_MTL_INLINE MTL::StorageMode MTL::HeapDescriptor::storageMode() const
```

Границы Ctags · строки 142–145

```
144 Возвращает Object::sendMessage<MTL::StorageMode>(this, _MTL_PRIVATE_SEL(storageMode))
```

<a id="sym-1841995"></a>

## MTL::HeapDescriptor::setStorageMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 147 · function

```
_MTL_INLINE void MTL::HeapDescriptor::setStorageMode(MTL::StorageMode storageMode)
```

Границы Ctags · строки 147–150

```
149 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStorageMode_), storageMode)
```

<a id="sym-1841996"></a>

## MTL::HeapDescriptor::cpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 153 · function

```
_MTL_INLINE MTL::CPUCacheMode MTL::HeapDescriptor::cpuCacheMode() const
```

Границы Ctags · строки 153–156

```
155 Возвращает Object::sendMessage<MTL::CPUCacheMode>(this, _MTL_PRIVATE_SEL(cpuCacheMode))
```

<a id="sym-1841997"></a>

## MTL::HeapDescriptor::setCpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 158 · function

```
_MTL_INLINE void MTL::HeapDescriptor::setCpuCacheMode(MTL::CPUCacheMode cpuCacheMode)
```

Границы Ctags · строки 158–161

```
160 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setCpuCacheMode_), cpuCacheMode)
```

<a id="sym-1841998"></a>

## MTL::HeapDescriptor::sparsePageSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 164 · function

```
_MTL_INLINE MTL::SparsePageSize MTL::HeapDescriptor::sparsePageSize() const
```

Границы Ctags · строки 164–167

```
166 Возвращает Object::sendMessage<MTL::SparsePageSize>(this, _MTL_PRIVATE_SEL(sparsePageSize))
```

<a id="sym-1841999"></a>

## MTL::HeapDescriptor::setSparsePageSize

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 169 · function

```
_MTL_INLINE void MTL::HeapDescriptor::setSparsePageSize(MTL::SparsePageSize sparsePageSize)
```

Границы Ctags · строки 169–172

```
171 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSparsePageSize_), sparsePageSize)
```

<a id="sym-1842000"></a>

## MTL::HeapDescriptor::hazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLHeap.hpp, строка 175 · function

```
_MTL_INLINE MTL::HazardTrackingMode MTL::HeapDescriptor::hazardTrackingMode() const
```

Границы Ctags · строки 175–178

```
177 Возвращает Object::sendMessage<MTL::HazardTrackingMode>(this, _MTL_PRIVATE_SEL(hazardTrackingMode))
```

