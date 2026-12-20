# Записи 278001–279000

[По модулям](README.md) · [Предыдущий том](symbols-0278.md) · [Следующий том](symbols-0280.md)

<a id="sym-278001"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::Create

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 21 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::Create(iree_allocator_t HostAllocator,iree_hal_allocator_t ** OutDeviceAllocator)
```

AST · строки 21–34

```
23 Вызывает check(OutDeviceAllocator)
25 Объявляет — FDeviceAllocator* DeviceAllocator;
26 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(HostAllocator, sizeof(*DeviceAllocator), (void**)&DeviceAllocator))
27 Вызывает iree_hal_resource_initialize((const void*)&FDeviceAllocator::VTable, &DeviceAllocator->Resource)
29 Записывает в DeviceAllocator->HostAllocator значение HostAllocator
30 Записывает в DeviceAllocator->Signal значение FGenericPlatformProcess::GetSynchEventFromPool(true)
32 Записывает в *OutDeviceAllocator значение (iree_hal_allocator_t*)DeviceAllocator
33 Возвращает iree_ok_status()
```

<a id="sym-278002"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::SetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 36 · function

```
void UE::IREE::HAL::RDG::Private::FDeviceAllocator::SetGraphBuilder(FRDGBuilder & InGraphBuilder)
```

AST · строки 36–40

```
38 Вызывает check(GraphBuilder == nullptr)
39 Записывает в GraphBuilder значение &InGraphBuilder
```

<a id="sym-278003"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::GetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 42 · function

```
FRDGBuilder & UE::IREE::HAL::RDG::Private::FDeviceAllocator::GetGraphBuilder() const
```

Границы Ctags · строки 42–46

```
44 Вызывает check(GraphBuilder)
45 Возвращает *GraphBuilder
```

<a id="sym-278004"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::ResetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 48 · function

```
void UE::IREE::HAL::RDG::Private::FDeviceAllocator::ResetGraphBuilder()
```

AST · строки 48–52

```
50 Вызывает check(GraphBuilder)
51 Записывает в GraphBuilder значение nullptr
```

<a id="sym-278005"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::Cast

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 55 · function

```
FDeviceAllocator * UE::IREE::HAL::RDG::Private::FDeviceAllocator::Cast(const iree_hal_allocator_t * Allocator)
```

AST · строки 55–59

```
57 Вызывает checkf(iree_hal_resource_is(Allocator, &FDeviceAllocator::VTable), TEXT("FDeviceAllocator: type does not match"))
58 Возвращает (FDeviceAllocator*)Allocator
```

<a id="sym-278006"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 61 · function

```
void UE::IREE::HAL::RDG::Private::FDeviceAllocator::Destroy(iree_hal_allocator_t * BaseAllocator)
```

AST · строки 61–74

```
63 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
64   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
66 Объявляет — FDeviceAllocator* Allocator = Cast(BaseAllocator);
68 Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(Allocator->Signal)
69 Записывает в Allocator->Signal значение nullptr
71 Записывает в Allocator->GraphBuilder значение nullptr
73 Вызывает iree_allocator_free(Allocator->HostAllocator, Allocator)
```

<a id="sym-278007"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::GetHostAllocator

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 76 · function

```
iree_allocator_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::GetHostAllocator(const iree_hal_allocator_t * BaseAllocator)
```

AST · строки 76–82

```
78 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
79   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
81 Возвращает Cast(BaseAllocator)->HostAllocator
```

<a id="sym-278008"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::Trim

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 84 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::Trim(iree_hal_allocator_t * BaseAllocator)
```

AST · строки 84–90

```
86 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
87   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
89 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278009"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::QueryStatistics

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 92 · function

```
void UE::IREE::HAL::RDG::Private::FDeviceAllocator::QueryStatistics(iree_hal_allocator_t * BaseAllocator,iree_hal_allocator_statistics_t * OutStatistics)
```

AST · строки 92–97

```
94 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
95   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
```

<a id="sym-278010"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::QueryMemoryHeaps

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 99 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::QueryMemoryHeaps(iree_hal_allocator_t * BaseAllocator,iree_host_size_t Capacity,iree_hal_allocator_memory_heap_t * Heaps,iree_host_size_t * OutCount)
```

AST · строки 99–105

```
101 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
102   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
104 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278011"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::QueryBufferCompatibility

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 107 · function

```
iree_hal_buffer_compatibility_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::QueryBufferCompatibility(iree_hal_allocator_t * BaseAllocator,iree_hal_buffer_params_t * Params,iree_device_size_t * AllocationSize)
```

AST · строки 107–173

```
109 Вызывает check(BaseAllocator)
110 Вызывает check(Params)
111 Вызывает check(AllocationSize)
113 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
114   Объявляет — iree_bitfield_string_temp_t temp0, temp1, temp2;
115   Объявляет — iree_string_view_t memory_type_str = iree_hal_memory_type_format(Params->type, &temp0);
116   Объявляет — iree_string_view_t usage_str = iree_hal_buffer_usage_format(Params->usage, &temp1);
117   Объявляет — iree_string_view_t access_str = iree_hal_memory_access_format(Params->access, &temp2);
119   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls type %s usage %s access %s allocationSize %lu", StringCast<TCHAR>(__FUNCTION__).Get(), memory_type_str.data, usage_str.data, access_str.data, *AllocationSize)
123 Объявляет — iree_hal_buffer_compatibility_t Compatibility = IREE_HAL_BUFFER_COMPATIBILITY_ALLOCATABLE;
126 Если (iree_all_bits_set(Params->type, IREE_HAL_MEMORY_TYPE_DEVICE_VISIBLE))
128   Если (iree_any_bit_set(Params->usage, IREE_HAL_BUFFER_USAGE_TRANSFER))
130     Обновляет Compatibility операцией |= с IREE_HAL_BUFFER_COMPATIBILITY_QUEUE_TRANSFER
132   Если (iree_any_bit_set(Params->usage, IREE_HAL_BUFFER_USAGE_DISPATCH_STORAGE))
134     Обновляет Compatibility операцией |= с IREE_HAL_BUFFER_COMPATIBILITY_QUEUE_DISPATCH
138 Если (iree_all_bits_set(Params->type, IREE_HAL_MEMORY_TYPE_DEVICE_LOCAL))
140   Если (iree_all_bits_set(Params->type, IREE_HAL_MEMORY_TYPE_HOST_VISIBLE))
142     Вызывает UE_LOGF(LogIREEDriverRDG, Display, "Buffer compability for Size %lld: Device local and host visible not supported, falling back to host local and device visible!", (int64)*AllocationSize)
143     Обновляет Params->type операцией &= с ~(IREE_HAL_MEMORY_TYPE_DEVICE_LOCAL | IREE_HAL_MEMORY_TYPE_HOST_VISIBLE)
144     Обновляет Params->type операцией |= с IREE_HAL_MEMORY_TYPE_HOST_LOCAL | IREE_HAL_MEMORY_TYPE_DEVICE_VISIBLE
148 Если (iree_all_bits_set(Params->type, IREE_HAL_MEMORY_TYPE_HOST_LOCAL))
150   Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "Buffer compability for Size %lld: Host local not supported!", (int64)*AllocationSize)
151   Записывает в Compatibility значение IREE_HAL_BUFFER_COMPATIBILITY_NONE
154 Если (IREE_UNLIKELY(iree_all_bits_set(Params->usage, IREE_HAL_BUFFER_USAGE_MAPPING)))
156   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "Buffer compability for Size %lld contains unsupported IREE_HAL_BUFFER_USAGE_MAPPING bit flag set.", (int64)*AllocationSize)
157   Обновляет Params->usage операцией &= с ~IREE_HAL_BUFFER_USAGE_MAPPING
161 Обновляет Params->type операцией &= с ~IREE_HAL_MEMORY_TYPE_OPTIMAL
166 Если (*AllocationSize == 0)
166   Записывает в *AllocationSize значение 4
170 Записывает в *AllocationSize значение iree_device_align(*AllocationSize, 4)
172 Возвращает Compatibility
```

<a id="sym-278012"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::AllocateBufferInternal

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 175 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::AllocateBufferInternal(iree_hal_allocator_t * BaseAllocator,const iree_hal_buffer_params_t * Params,iree_device_size_t AllocationSize,iree_hal_buffer_release_callback_t UserReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

AST · строки 175–219

```
177 Вызывает check(Params)
179 Объявляет — FDeviceAllocator* Allocator = Cast(BaseAllocator);
181 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
182   Объявляет — iree_bitfield_string_temp_t temp0, temp1, temp2;
183   Объявляет — iree_string_view_t memory_type_str = iree_hal_memory_type_format(Params->type, &temp0);
184   Объявляет — iree_string_view_t usage_str = iree_hal_buffer_usage_format(Params->usage, &temp1);
185   Объявляет — iree_string_view_t access_str = iree_hal_memory_access_format(Params->access, &temp2);
187   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls type %s usage %s access %s AllocationSize %d", StringCast<TCHAR>(__FUNCTION__).Get(), memory_type_str.data, usage_str.data, access_str.data, AllocationSize)
190 Объявляет — iree_status_t Status = iree_ok_status();
192 Если (iree_all_bits_set(Params->type, IREE_HAL_MEMORY_TYPE_DEVICE_LOCAL))
195   Вызывает check(IsInRenderingThread())
197   Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateByteAddressDesc(AllocationSize);
198   Объявляет — TRefCountPtr<FRDGPooledBuffer> PooledBuffer = AllocatePooledBuffer(BufferDesc, TEXT("IREE::PooledBuffer"));
200   Записывает в Status значение BufferWrap(Allocator->HostAllocator, BaseAllocator, Params->type, Params->access, Params->usage, AllocationSize, 0, AllocationSize, PooledBuffer, UserReleaseCallback, OutBuffer)
202 Иначе
205   Вызывает check(iree_all_bits_set(Params->type, IREE_HAL_MEMORY_TYPE_HOST_LOCAL))
207   Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
208     Вызывает UE_LOGF(LogIREEDriverRDG, Display, "Allocate heap buffer of size %d", AllocationSize)
211   Записывает в Status значение iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
214 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
215   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "--> Allocator allocated buffer 0x%x", (uint64)*OutBuffer)
218 Возвращает Status
```

<a id="sym-278013"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::AllocateBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 221 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::AllocateBuffer(iree_hal_allocator_t * BaseAllocator,const iree_hal_buffer_params_t * Params,iree_device_size_t AllocationSize,iree_hal_buffer_t ** OutBuffer)
```

AST · строки 221–241

```
223 Вызывает check(Params)
225 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
226   Объявляет — iree_bitfield_string_temp_t temp0, temp1, temp2;
227   Объявляет — iree_string_view_t memory_type_str = iree_hal_memory_type_format(Params->type, &temp0);
228   Объявляет — iree_string_view_t usage_str = iree_hal_buffer_usage_format(Params->usage, &temp1);
229   Объявляет — iree_string_view_t access_str = iree_hal_memory_access_format(Params->access, &temp2);
231   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls %ls type %s usage %s access %s AllocationSize %d", StringCast<TCHAR>(__FUNCTION__).Get(), TEXT("PooledBuffer"), memory_type_str.data, usage_str.data, access_str.data, AllocationSize)
235 Объявляет — iree_hal_buffer_params_t CompatParams = *Params;
236 Если (!iree_all_bits_set(QueryBufferCompatibility(BaseAllocator, &CompatParams, &AllocationSize), IREE_HAL_BUFFER_COMPATIBILITY_ALLOCATABLE))
237   Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "allocator cannot allocate a buffer with the given parameters")
240 Возвращает AllocateBufferInternal(BaseAllocator, &CompatParams, AllocationSize, iree_hal_buffer_release_callback_null(), OutBuffer)
```

<a id="sym-278014"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::DeallocateBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 243 · function

```
void UE::IREE::HAL::RDG::Private::FDeviceAllocator::DeallocateBuffer(iree_hal_allocator_t * BaseAllocator,iree_hal_buffer_t * Buffer)
```

Передаёт управление iree_hal_buffer_destroy с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает iree_hal_buffer_destroy(Buffer)
```

<a id="sym-278015"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::ImportHostBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 248 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::ImportHostBuffer(iree_hal_allocator_t * BaseAllocator,const iree_hal_buffer_params_t * Params,iree_hal_external_buffer_t * ExternalBuffer,iree_hal_buffer_release_callback_t ReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

AST · строки 248–271

```
250 Вызывает check(IsInRenderingThread())
252 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
253   Объявляет — iree_bitfield_string_temp_t temp0, temp1, temp2;
254   Объявляет — iree_string_view_t memory_type_str = iree_hal_memory_type_format(Params->type, &temp0);
255   Объявляет — iree_string_view_t usage_str = iree_hal_buffer_usage_format(Params->usage, &temp1);
256   Объявляет — iree_string_view_t access_str = iree_hal_memory_access_format(Params->access, &temp2);
258   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls type %s usage %s access %s size %d", StringCast<TCHAR>(__FUNCTION__).Get(), memory_type_str.data, usage_str.data, access_str.data, ExternalBuffer->size)
261 Объявляет — FDeviceAllocator* Allocator = Cast(BaseAllocator);
263 Вызывает IREE_RETURN_IF_ERROR(AllocateBufferInternal(BaseAllocator, Params, ExternalBuffer->size, ReleaseCallback, OutBuffer))
265 Вызывает check(Allocator->GraphBuilder)
266 Объявляет — FRDGBufferRef RDGBuffer = BufferRDGBuffer(*OutBuffer, Allocator->GraphBuilder);
268 Вызывает Allocator->GraphBuilder->QueueBufferUpload(RDGBuffer, ExternalBuffer->handle.host_allocation.ptr, ExternalBuffer->size, ERDGInitialDataFlags::NoCopy)
270 Возвращает iree_ok_status()
```

<a id="sym-278016"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::ImportBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 273 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::ImportBuffer(iree_hal_allocator_t * BaseAllocator,const iree_hal_buffer_params_t * Params,iree_hal_external_buffer_t * ExternalBuffer,iree_hal_buffer_release_callback_t ReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

AST · строки 273–300

```
275 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
276   Объявляет — iree_bitfield_string_temp_t temp0, temp1, temp2;
277   Объявляет — iree_string_view_t memory_type_str = iree_hal_memory_type_format(Params->type, &temp0);
278   Объявляет — iree_string_view_t usage_str = iree_hal_buffer_usage_format(Params->usage, &temp1);
279   Объявляет — iree_string_view_t access_str = iree_hal_memory_access_format(Params->access, &temp2);
281   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls type %s usage %s access %s size %d", StringCast<TCHAR>(__FUNCTION__).Get(), memory_type_str.data, usage_str.data, access_str.data, ExternalBuffer->size)
285 Объявляет — iree_hal_buffer_params_t CompatParams = *Params;
286 Объявляет — iree_device_size_t AllocationSize = ExternalBuffer->size;
287 Если (!iree_all_bits_set(QueryBufferCompatibility(BaseAllocator, &CompatParams, &AllocationSize), IREE_HAL_BUFFER_COMPATIBILITY_ALLOCATABLE))
288   Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "allocator cannot allocate a buffer with the given parameters")
291 Выбор ветви — switch (ExternalBuffer->type)
293   Ветка IREE_HAL_EXTERNAL_BUFFER_TYPE_HOST_ALLOCATION
294     Возвращает ImportHostBuffer(BaseAllocator, Params, ExternalBuffer, ReleaseCallback, OutBuffer)
297   Ветка default
298     Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "external buffer type import not implemented")
```

<a id="sym-278017"></a>

## UE::IREE::HAL::RDG::Private::FDeviceAllocator::ExportBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 302 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDeviceAllocator::ExportBuffer(iree_hal_allocator_t * BaseAllocator,iree_hal_buffer_t * Buffer,iree_hal_external_buffer_type_t RequestedType,iree_hal_external_buffer_flags_t RequestedFlags,iree_hal_external_buffer_t * OutExternalBuffer)
```

AST · строки 302–308

```
304 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
307 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278018"></a>

## UE::IREE::HAL::RDG::DeviceAllocatorCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 346 · function

```
iree_status_t UE::IREE::HAL::RDG::DeviceAllocatorCreate(iree_allocator_t HostAllocator,iree_hal_allocator_t ** OutDeviceAllocator)
```

Возвращает результат Private::FDeviceAllocator::Create с аргументами HostAllocator, OutDeviceAllocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает Private::FDeviceAllocator::Create(HostAllocator, OutDeviceAllocator)
```

<a id="sym-278019"></a>

## UE::IREE::HAL::RDG::DeviceAllocatorSetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 351 · function

```
void UE::IREE::HAL::RDG::DeviceAllocatorSetGraphBuilder(iree_hal_allocator_t * DeviceAllocator,FRDGBuilder & GraphBuilder)
```

AST · строки 351–354

```
353 Вызывает ((Private::FDeviceAllocator*)DeviceAllocator)->SetGraphBuilder(GraphBuilder)
```

<a id="sym-278020"></a>

## UE::IREE::HAL::RDG::DeviceAllocatorGetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 356 · function

```
FRDGBuilder & UE::IREE::HAL::RDG::DeviceAllocatorGetGraphBuilder(iree_hal_allocator_t * DeviceAllocator)
```

Границы Ctags · строки 356–359

```
358 Возвращает ((Private::FDeviceAllocator*)DeviceAllocator)->GetGraphBuilder()
```

<a id="sym-278021"></a>

## UE::IREE::HAL::RDG::DeviceAllocatorResetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.cpp, строка 361 · function

```
void UE::IREE::HAL::RDG::DeviceAllocatorResetGraphBuilder(iree_hal_allocator_t * DeviceAllocator)
```

AST · строки 361–364

```
363 Вызывает ((Private::FDeviceAllocator*)DeviceAllocator)->ResetGraphBuilder()
```

<a id="sym-278022"></a>

## UE::IREE::HAL::RDG::DeviceAllocatorCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDeviceAllocator.h, строка 12 · prototype

```
iree_status_t UE::IREE::HAL::RDG::DeviceAllocatorCreate(iree_allocator_t HostAllocator,iree_hal_allocator_t ** OutDeviceAllocator)
```

[Разбор связанной реализации](symbols-0279.md#sym-278018)

<a id="sym-278023"></a>

## UE::IREE::HAL::RDG::Private::FSubspanKey::FSubspanKey

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 34 · function

```
UE::IREE::HAL::RDG::Private::FSubspanKey::FSubspanKey(FRDGBufferRef InBuffer,uint64 InOffset,uint64 InLength)
```

AST · строки 34–38

```
34 Инициализирует — : Buffer(InBuffer), Offset(InOffset), Length(InLength)
36 Пустое тело функции.
```

<a id="sym-278024"></a>

## UE::IREE::HAL::RDG::Private::FSubspanKey::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 40 · function

```
bool UE::IREE::HAL::RDG::Private::FSubspanKey::operator ==(const FSubspanKey & Rhs) const
```

AST · строки 40–43

```
42 Возвращает Buffer == Rhs.Buffer && Offset == Rhs.Offset && Length == Rhs.Length
```

<a id="sym-278025"></a>

## UE::IREE::HAL::RDG::Private::GetTypeHash

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 46 · function

```
uint32 UE::IREE::HAL::RDG::Private::GetTypeHash(const FSubspanKey & Key)
```

AST · строки 46–49

```
48 Возвращает HashCombine(HashCombine(::GetTypeHash(Key.Buffer), ::GetTypeHash(Key.Offset)), ::GetTypeHash(Key.Length))
```

<a id="sym-278026"></a>

## UE::IREE::HAL::RDG::Private::FTempEntry::FTempEntry

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 55 · function

```
UE::IREE::HAL::RDG::Private::FTempEntry::FTempEntry(FRDGBufferRef InBuffer)
```

AST · строки 55–55

```
55 Инициализирует — : Buffer(InBuffer)
55 Пустое тело функции.
```

<a id="sym-278027"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Create

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 61 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Create(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_command_buffer_mode_t Mode,iree_hal_command_category_t CommandCategories,iree_hal_queue_affinity_t QueueAffinity,iree_host_size_t BindingCapacity,iree_hal_command_buffer_t ** OutCommandBuffer)
```

AST · строки 61–79

```
63 Вызывает SCOPED_NAMED_EVENT_TEXT("FDirectCommandBuffer::Create", FColor::Magenta)
65 Вызывает check(OutCommandBuffer)
67 Объявляет — FDirectCommandBuffer* CommandBuffer = nullptr;
68 Объявляет — iree_host_size_t TotalSize = sizeof(*CommandBuffer) + iree_hal_command_buffer_validation_state_size(Mode, BindingCapacity);
70 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(HostAllocator, TotalSize, (void**)&CommandBuffer))
71 Объявляет — uint8_t* ValidationStatePtr = (uint8_t*)CommandBuffer + sizeof(*CommandBuffer);
73 Вызывает iree_hal_command_buffer_initialize(DeviceAllocator, Mode, CommandCategories, QueueAffinity, BindingCapacity, ValidationStatePtr, &FDirectCommandBuffer::VTable, &CommandBuffer->Base)
74 Записывает в CommandBuffer->HostAllocator значение HostAllocator
75 Записывает в CommandBuffer->DeviceAllocator значение DeviceAllocator
77 Записывает в *OutCommandBuffer значение (iree_hal_command_buffer_t*)CommandBuffer
78 Возвращает iree_ok_status()
```

<a id="sym-278028"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Cast

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 82 · function

```
FDirectCommandBuffer * UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Cast(iree_hal_command_buffer_t * CommandBuffer)
```

AST · строки 82–86

```
84 Вызывает checkf(iree_hal_resource_is(CommandBuffer, &FDirectCommandBuffer::VTable), TEXT("FDirectCommandBuffer: type does not match"))
85 Возвращает (FDirectCommandBuffer*)CommandBuffer
```

<a id="sym-278029"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 88 · function

```
void UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Destroy(iree_hal_command_buffer_t * BaseCommandBuffer)
```

AST · строки 88–95

```
90 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
91   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
93 Объявляет — FDirectCommandBuffer* CommandBuffer = Cast(BaseCommandBuffer);
94 Вызывает iree_allocator_free(CommandBuffer->HostAllocator, CommandBuffer)
```

<a id="sym-278030"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Begin

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 97 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Begin(iree_hal_command_buffer_t * BaseCommandBuffer)
```

AST · строки 97–103

```
99 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
100   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
102 Возвращает iree_ok_status()
```

<a id="sym-278031"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::End

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 105 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::End(iree_hal_command_buffer_t * BaseCommandBuffer)
```

AST · строки 105–111

```
107 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
108   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
110 Возвращает iree_ok_status()
```

<a id="sym-278032"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::BeginDebugGroup

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 113 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::BeginDebugGroup(iree_hal_command_buffer_t * BaseCommandBuffer,iree_string_view_t Label,iree_hal_label_color_t LabelColor,const iree_hal_label_location_t * Location)
```

AST · строки 113–119

```
115 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
116   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
118 Возвращает iree_ok_status()
```

<a id="sym-278033"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::EndDebugGroup

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 121 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::EndDebugGroup(iree_hal_command_buffer_t * BaseCommandBuffer)
```

AST · строки 121–127

```
123 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
124   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
126 Возвращает iree_ok_status()
```

<a id="sym-278034"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::ExecutionBarrier

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 129 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::ExecutionBarrier(iree_hal_command_buffer_t * BaseCommandBuffer,iree_hal_execution_stage_t SourceStageMask,iree_hal_execution_stage_t TargetStageMask,iree_hal_execution_barrier_flags_t Flags,iree_host_size_t MemoryBarrierCount,const iree_hal_memory_barrier_t * MemoryBarriers,iree_host_size_t BufferBarrierCount,const iree_hal_buffer_barrier_t * BufferBarriers)
```

AST · строки 129–135

```
131 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
132   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
134 Возвращает iree_ok_status()
```

<a id="sym-278035"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::SignalEvent

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 137 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::SignalEvent(iree_hal_command_buffer_t * BaseCommandBuffer,iree_hal_event_t * Event,iree_hal_execution_stage_t SourceStageMask)
```

AST · строки 137–143

```
139 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
140   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
142 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278036"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::ResetEvent

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 145 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::ResetEvent(iree_hal_command_buffer_t * BaseCommandBuffer,iree_hal_event_t * Event,iree_hal_execution_stage_t SourceStageMask)
```

AST · строки 145–151

```
147 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
148   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
150 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278037"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::WaitEvents

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 153 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::WaitEvents(iree_hal_command_buffer_t * BaseCommandBuffer,iree_host_size_t EventCount,const iree_hal_event_t ** Events,iree_hal_execution_stage_t SourceStageMask,iree_hal_execution_stage_t TargetStageMask,iree_host_size_t MemoryBarrierCount,const iree_hal_memory_barrier_t * MemoryBarriers,iree_host_size_t BufferBarrierCount,const iree_hal_buffer_barrier_t * BufferBarriers)
```

AST · строки 153–159

```
155 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
156   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
158 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278038"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::AdviseBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 161 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::AdviseBuffer(iree_hal_command_buffer_t * BaseCommandBuffer,iree_hal_buffer_ref_t BufferRef,iree_hal_memory_advise_flags_t Flags,uint64_t Arg0,uint64_t Arg1)
```

AST · строки 161–167

```
163 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
164   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
166 Возвращает iree_ok_status()
```

<a id="sym-278039"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::FillBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 169 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::FillBuffer(iree_hal_command_buffer_t * BaseCommandBuffer,iree_hal_buffer_ref_t TargetRef,const void * Pattern,iree_device_size_t PatternLength,iree_hal_fill_flags_t Flags)
```

AST с фрагментами · строки 169–206

```
171 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
172   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
174 Вызывает SCOPED_NAMED_EVENT_TEXT("FDirectCommandBuffer::FillBuffer", FColor::Magenta)
176 Объявляет — FDirectCommandBuffer* DirectCommandBuffer = Cast(BaseCommandBuffer);
178 Объявляет — FRDGBuilder& GraphBuilder = DeviceAllocatorGetGraphBuilder(DirectCommandBuffer->DeviceAllocator);
180 Объявляет — FRDGBufferRef RDGBuffer = BufferRDGBuffer(TargetRef.buffer, &GraphBuilder);
181 Объявляет — const iree_device_size_t FillOffset = iree_hal_buffer_byte_offset(TargetRef.buffer) + TargetRef.offset;
182 Объявляет — const iree_device_size_t BufferLength = iree_hal_buffer_byte_length(TargetRef.buffer);
183 Объявляет — const iree_device_size_t FillLength = TargetRef.length == IREE_HAL_WHOLE_BUFFER ? (BufferLength - TargetRef.offset) : TargetRef.length;
185 Вызывает check(TargetRef.offset <= BufferLength)
186 Вызывает check(FillLength <= BufferLength - TargetRef.offset)
188 Объявляет — uint32 ShaderPattern = 0;
190 Выбор ветви — switch (PatternLength)
192   Ветка 1
193     Записывает в ShaderPattern значение *static_cast<const uint8*>(Pattern)
194     Выходит из ближайшего цикла или switch — break;
195   Ветка 2
196     Записывает в ShaderPattern значение *static_cast<const uint16*>(Pattern)
197     Выходит из ближайшего цикла или switch — break;
198   Ветка 4
199     Записывает в ShaderPattern значение *static_cast<const uint32*>(Pattern)
200     Выходит из ближайшего цикла или switch — break;
201   Ветка default
202     Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "pattern length (%" PRIhsz") is not a power of two or is too large", PatternLength)
205 Возвращает BuiltinExecutables::AddFillBufferPass(GraphBuilder, RDGBuffer, ShaderPattern, (uint32)PatternLength, (uint32)FillOffset, (uint32)FillLength)
```

<a id="sym-278040"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::UpdateBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 208 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::UpdateBuffer(iree_hal_command_buffer_t * BaseCommandBuffer,const void * SourceBuffer,iree_host_size_t SourceOffset,iree_hal_buffer_ref_t TargetRef,iree_hal_update_flags_t Flags)
```

AST · строки 208–214

```
210 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
211   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
213 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278041"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::CopyBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 216 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::CopyBuffer(iree_hal_command_buffer_t * BaseCommandBuffer,iree_hal_buffer_ref_t SourceRef,iree_hal_buffer_ref_t TargetRef,iree_hal_copy_flags_t Flags)
```

AST · строки 216–265

```
218 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
219   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls s 0x%x t 0x%x", StringCast<TCHAR>(__FUNCTION__).Get(), (uint64)SourceRef.buffer, (uint64)TargetRef.buffer)
221 Вызывает SCOPED_NAMED_EVENT_TEXT("FDirectCommandBuffer::CopyBuffer", FColor::Magenta)
224 Вызывает check(!iree_all_bits_set(SourceRef.buffer->memory_type, IREE_HAL_MEMORY_TYPE_HOST_LOCAL))
225 Вызывает check(!iree_all_bits_set(TargetRef.buffer->memory_type, IREE_HAL_MEMORY_TYPE_HOST_LOCAL))
227 Объявляет — FDirectCommandBuffer* DirectCommandBuffer = Cast(BaseCommandBuffer);
228 Объявляет — FRDGBuilder& GraphBuilder = DeviceAllocatorGetGraphBuilder(DirectCommandBuffer->DeviceAllocator);
230 Объявляет — FRDGBufferRef SourceRDGBuffer = BufferRDGBuffer(SourceRef.buffer, &GraphBuilder);
231 Объявляет — FRDGBufferRef TargetRDGBuffer = BufferRDGBuffer(TargetRef.buffer, &GraphBuilder);
233 Объявляет — const iree_device_size_t SourceOffset = iree_hal_buffer_byte_offset(SourceRef.buffer) + SourceRef.offset;
234 Объявляет — const iree_device_size_t TargetOffset = iree_hal_buffer_byte_offset(TargetRef.buffer) + TargetRef.offset;
236 Объявляет — const iree_device_size_t SourceBufferLength = iree_hal_buffer_byte_length(SourceRef.buffer);
237 Объявляет — const iree_device_size_t TargetBufferLength = iree_hal_buffer_byte_length(TargetRef.buffer);
239 Объявляет — const iree_device_size_t ResolvedSourceCopyLength = SourceRef.length == IREE_HAL_WHOLE_BUFFER ? (iree_hal_buffer_byte_length(SourceRef.buffer) - SourceRef.offset) : SourceRef.length;
240 Объявляет — const iree_device_size_t ResolvedTargetCopyLength = TargetRef.length == IREE_HAL_WHOLE_BUFFER ? (iree_hal_buffer_byte_length(TargetRef.buffer) - TargetRef.offset) : TargetRef.length;
241 Вызывает check(ResolvedSourceCopyLength == ResolvedTargetCopyLength)
242 Объявляет — const iree_device_size_t CopyLength = ResolvedTargetCopyLength;
244 Вызывает check(SourceRef.offset <= SourceBufferLength)
245 Вызывает check(TargetRef.offset <= TargetBufferLength)
247 Вызывает check(CopyLength <= SourceBufferLength - SourceRef.offset)
248 Вызывает check(CopyLength <= TargetBufferLength - TargetRef.offset)
251 Если (SourceRDGBuffer == TargetRDGBuffer)
253   Объявляет — FRDGBufferDesc BufferCopyDesc = FRDGBufferDesc::CreateByteAddressDesc(CopyLength);
254   Объявляет — FRDGBufferRef TmpBuffer = GraphBuilder.CreateBuffer(BufferCopyDesc, TEXT("IREE::CopyBufferTmp"));
256   Вызывает AddCopyBufferPass(GraphBuilder, TmpBuffer, 0, SourceRDGBuffer, SourceOffset, CopyLength)
257   Вызывает AddCopyBufferPass(GraphBuilder, TargetRDGBuffer, TargetOffset, TmpBuffer, 0, CopyLength)
259 Иначе
261   Вызывает AddCopyBufferPass(GraphBuilder, TargetRDGBuffer, TargetOffset, SourceRDGBuffer, SourceOffset, CopyLength)
264 Возвращает iree_ok_status()
```

<a id="sym-278042"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Collective

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 267 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Collective(iree_hal_command_buffer_t * BaseCommandBuffer,iree_hal_channel_t * Channel,iree_hal_collective_op_t Op,uint32 Param,iree_hal_buffer_ref_t SendingRef,iree_hal_buffer_ref_t ReceivingRef,iree_device_size_t ElementCount)
```

AST · строки 267–273

```
269 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
270   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
272 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278043"></a>

## UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Dispatch

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 275 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDirectCommandBuffer::Dispatch(iree_hal_command_buffer_t * BaseCommandBuffer,iree_hal_executable_t * Executable,iree_hal_executable_export_ordinal_t ExportOrdinal,const iree_hal_dispatch_config_t Config,iree_const_byte_span_t Constants,iree_hal_buffer_ref_list_t Bindings,iree_hal_dispatch_flags_t Flags)
```

AST · строки 275–404

```
277 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
278   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
280 Вызывает SCOPED_NAMED_EVENT_TEXT("FDirectCommandBuffer::Dispatch", FColor::Magenta)
282 Вызывает check(BaseCommandBuffer)
283 Вызывает check(Executable)
285 Объявляет — FDirectCommandBuffer* DirectCommandBuffer = Cast(BaseCommandBuffer);
287 Объявляет — FRDGBuilder& GraphBuilder = DeviceAllocatorGetGraphBuilder(DirectCommandBuffer->DeviceAllocator);
289 Объявляет — const FNNERuntimeIREEResource* KernelResource;
290 Вызывает IREE_RETURN_IF_ERROR(ExecutableGetResource(Executable, ExportOrdinal, &KernelResource))
292 Объявляет — const FString& KernelName = KernelResource->GetFriendlyName();
293 Объявляет — const FShaderParametersMetadata* ShaderParameterMetadata = KernelResource->GetShaderParamMetadata();
294 Объявляет — const TArray<FShaderParametersMetadata::FMember> &Members = ShaderParameterMetadata->GetMembers();
296 Объявляет — FNNERuntimeIREEShader::FParameters *ShaderParameters = GraphBuilder.AllocParameters<FNNERuntimeIREEShader::FParameters>(ShaderParameterMetadata);
297 Объявляет — uint8* ShaderParameterDataPtr = (uint8*)ShaderParameters;
299 Объявляет — TMap<FSubspanKey, FTempEntry> BufferCopiesToAppend;
301 Объявляет — const uint32 StructSize = ShaderParameterMetadata->GetSize();
303 Объявляет — uint32 BufferIdx = 0;
305 Цикл — for (int32 i = 0; i < Members.Num(); i++)
307   Объявляет — const FShaderParametersMetadata::FMember& Member = Members[i];
309   Объявляет — const FString MemberName(Member.GetName());
311   Объявляет — EUniformBufferBaseType BaseType = Member.GetBaseType();
312   Если (Member.IsVariableNativeType())
314     Вызывает SCOPED_NAMED_EVENT_TEXT("Constant", FColor::Magenta)
316     Вызывает check(MemberName == TEXT("Constant"))
317     Вызывает check(Constants.data)
318     Вызывает check(Constants.data_length > 0)
319     Вызывает check(Constants.data_length <= Member.GetMemberSize())
320     Вызывает check(Member.GetOffset() + Constants.data_length <= StructSize)
322     Объявляет — uint8* ElementPtr = (uint8*)(ShaderParameterDataPtr + Member.GetOffset());
323     Вызывает FPlatformMemory::Memcpy(ElementPtr, Constants.data, Constants.data_length)
325   Иначе
327     Вызывает SCOPED_NAMED_EVENT_TEXT("Buffer", FColor::Magenta)
329     Вызывает check(MemberName.StartsWith(TEXT("Buffer")))
330     Вызывает check(BaseType == EUniformBufferBaseType::UBMT_RDG_BUFFER_UAV)
332     Объявляет — const int32 BindingIndex = KernelResource->GetBindingIndex(BufferIdx++);
333     Вызывает check(BindingIndex >= 0)
334     Вызывает check(BindingIndex < Bindings.count)
336     Объявляет — const iree_hal_buffer_ref_t& BufferRef = Bindings.values[BindingIndex];
337     Объявляет — const uint64 BufferOffset = iree_hal_buffer_byte_offset(BufferRef.buffer) + BufferRef.offset;
338     Объявляет — const uint64 BufferRangeLength = iree_hal_buffer_byte_length(BufferRef.buffer);
339     Объявляет — const uint64 BufferLength = BufferRef.length == IREE_HAL_WHOLE_BUFFER ? (BufferRangeLength - BufferRef.offset) : (uint64)BufferRef.length;
341     Объявляет — FRDGBufferRef RDGBuffer = BufferRDGBuffer(Bindings.values[BindingIndex].buffer, &GraphBuilder);
343     Вызывает check(BufferLength > 0)
344     Вызывает check((BufferOffset & 3ull) == 0 && (BufferLength & 3ull) == 0)
345     Вызывает check(BufferOffset + BufferLength <= RDGBuffer->Desc.GetSize())
348     Объявляет — FRDGBufferRef RDGWorkingBuffer = nullptr;
349     Если (BufferOffset == 0 && EnumHasAnyFlags(RDGBuffer->Desc.Usage, EBufferUsageFlags::ByteAddressBuffer))
351       Записывает в RDGWorkingBuffer значение RDGBuffer
353     Иначе
355       Объявляет — const FSubspanKey Key(RDGBuffer, BufferOffset, BufferLength);
356       Если (auto FindResult = BufferCopiesToAppend.Find(Key))
358         Записывает в RDGWorkingBuffer значение FindResult->Buffer
360       Иначе
362         Объявляет — FRDGBufferDesc BufferCopyDesc = FRDGBufferDesc::CreateByteAddressDesc(Key.Length);
363         Объявляет — FRDGBufferRef BufferCopy = GraphBuilder.CreateBuffer(BufferCopyDesc, TEXT("BufferCopy"));
365         Вызывает AddCopyBufferPass(GraphBuilder, BufferCopy, 0, RDGBuffer, Key.Offset, Key.Length)
367         Объявляет — FTempEntry& Entry = BufferCopiesToAppend.Emplace(Key, FTempEntry(BufferCopy));
368         Записывает в RDGWorkingBuffer значение Entry.Buffer
372     Вызывает check(Member.GetOffset() + sizeof(FRDGBufferUAVRef) <= StructSize)
374     Объявляет — FRDGBufferUAVRef* ElementPtr = (FRDGBufferUAVRef*)(ShaderParameterDataPtr + Member.GetOffset());
375     Записывает в *ElementPtr значение GraphBuilder.CreateUAV(RDGWorkingBuffer)
379 Объявляет — TShaderRef<FNNERuntimeIREEShader> Shader = KernelResource->GetShader(0);
380 Если (Shader.IsValid())
382   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FDirectCommandBufferDispatch, "DirectCommandBuffer.Dispatch %s", KernelName)
384   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("DirectCommandBuffer.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, Shader, ShaderParameterMetadata, ShaderParameters, FIntVector(Config.workgroup_count[0], Config.workgroup_count[1], Config.workgroup_count[2]))
393 Иначе
395   Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "%ls: Missing shader for executable %ls.", StringCast<TCHAR>(__FUNCTION__).Get(), *KernelName)
398 Перебор — for (const auto& Cp : BufferCopiesToAppend)
400   Вызывает AddCopyBufferPass(GraphBuilder, Cp.Key.Buffer, Cp.Key.Offset, Cp.Value.Buffer, 0, Cp.Key.Length)
403 Возвращает iree_ok_status()
```

<a id="sym-278044"></a>

## UE::IREE::HAL::RDG::DirectCommandBufferCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.cpp, строка 434 · function

```
iree_status_t UE::IREE::HAL::RDG::DirectCommandBufferCreate(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_command_buffer_mode_t Mode,iree_hal_command_category_t CommandCategories,iree_hal_queue_affinity_t QueueAffinity,iree_host_size_t BindingCapacity,iree_hal_command_buffer_t ** OutCommandBuffer)
```

Возвращает результат Private::FDirectCommandBuffer::Create с аргументами HostAllocator, DeviceAllocator, Mode, CommandCategories, QueueAffinity, BindingCapacity, OutCommandBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает Private::FDirectCommandBuffer::Create(HostAllocator, DeviceAllocator, Mode, CommandCategories, QueueAffinity, BindingCapacity, OutCommandBuffer)
```

<a id="sym-278045"></a>

## UE::IREE::HAL::RDG::DirectCommandBufferCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDirectCommandBuffer.h, строка 12 · prototype

```
iree_status_t UE::IREE::HAL::RDG::DirectCommandBufferCreate(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_command_buffer_mode_t Mode,iree_hal_command_category_t CommandCategories,iree_hal_queue_affinity_t QueueAffinity,iree_host_size_t BindingCapacity,iree_hal_command_buffer_t ** OutCommandBuffer)
```

[Разбор связанной реализации](symbols-0279.md#sym-278044)

<a id="sym-278046"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::FExecutable

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 25 · function

```
UE::IREE::HAL::RDG::Private::FExecutable::FExecutable(iree_allocator_t HostAllocator,TArrayView<TSharedRef<FNNERuntimeIREEResource>> KernelResources)
```

AST · строки 25–29

```
26 Инициализирует — : HostAllocator(HostAllocator) , KernelResources(KernelResources)
28 Вызывает iree_hal_resource_initialize((const void*)&FExecutable::VTable, &Resource)
```

<a id="sym-278047"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::Create

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 31 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FExecutable::Create(iree_allocator_t HostAllocator,TArrayView<TSharedRef<FNNERuntimeIREEResource>> KernelResources,iree_hal_executable_t ** OutExecutable)
```

AST · строки 31–44

```
33 Вызывает SCOPED_NAMED_EVENT_TEXT("FExecutable::Create", FColor::Magenta)
35 Вызывает check(OutExecutable)
37 Объявляет — FExecutable* Executable;
38 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(HostAllocator, sizeof(*Executable), (void**)&Executable))
40 Операция — new (Executable) FExecutable(HostAllocator, KernelResources)
42 Записывает в *OutExecutable значение (iree_hal_executable_t*)Executable
43 Возвращает iree_ok_status()
```

<a id="sym-278048"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::GetResource

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 46 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FExecutable::GetResource(iree_hal_executable_t * BaseExecutable,int32 EntryPoint,const FNNERuntimeIREEResource ** OutResource)
```

AST · строки 46–58

```
48 Объявляет — FExecutable* Executable = Cast(BaseExecutable);
50 Если (EntryPoint < 0 || EntryPoint >= Executable->KernelResources.Num())
52   Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "Invalid entry point index %i requested from executable", EntryPoint)
55 Записывает в *OutResource значение &(Executable->KernelResources[EntryPoint].Get())
57 Возвращает iree_ok_status()
```

<a id="sym-278049"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::Cast

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 61 · function

```
FExecutable * UE::IREE::HAL::RDG::Private::FExecutable::Cast(iree_hal_executable_t * Executable)
```

AST · строки 61–65

```
63 Вызывает checkf(iree_hal_resource_is(Executable, &FExecutable::VTable), TEXT("FExecutable: type does not match"))
64 Возвращает (FExecutable*)Executable
```

<a id="sym-278050"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 67 · function

```
void UE::IREE::HAL::RDG::Private::FExecutable::Destroy(iree_hal_executable_t * BaseExecutable)
```

AST · строки 67–79

```
69 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
70   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
72 Объявляет — FExecutable* Executable = Cast(BaseExecutable);
74 Объявляет — iree_allocator_t HostAllocator = Executable->HostAllocator;
76 Вызывает Executable->~FExecutable()
78 Вызывает iree_allocator_free(HostAllocator, Executable)
```

<a id="sym-278051"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::ExportCount

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 81 · function

```
iree_host_size_t UE::IREE::HAL::RDG::Private::FExecutable::ExportCount(iree_hal_executable_t *)
```

AST · строки 81–84

```
83 Возвращает 0
```

<a id="sym-278052"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::ExportInfo

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 86 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FExecutable::ExportInfo(iree_hal_executable_t *,iree_hal_executable_export_ordinal_t,iree_hal_executable_export_info_t *)
```

Возвращает результат iree_make_status с аргументами IREE_STATUS_UNIMPLEMENTED, "reflection not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "reflection not implemented")
```

<a id="sym-278053"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::ExportParameters

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 91 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FExecutable::ExportParameters(iree_hal_executable_t *,iree_hal_executable_export_ordinal_t,iree_host_size_t,iree_hal_executable_export_parameter_t *)
```

Возвращает результат iree_make_status с аргументами IREE_STATUS_UNIMPLEMENTED, "parameter reflection not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "parameter reflection not implemented")
```

<a id="sym-278054"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::LookupExportByName

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 96 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FExecutable::LookupExportByName(iree_hal_executable_t *,iree_string_view_t,iree_hal_executable_export_ordinal_t *)
```

Возвращает результат iree_make_status с аргументами IREE_STATUS_UNIMPLEMENTED, "reflection not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "reflection not implemented")
```

<a id="sym-278055"></a>

## UE::IREE::HAL::RDG::Private::FExecutable::__anon495def740102

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 102 · function

```
UE::IREE::HAL::RDG::Private::FExecutable::__anon495def740102
```

Лямбда AST · строки 102–113

```
101 Захват лямбды — []
103 Объявляет — iree_hal_executable_vtable_t Result = { .destroy = FExecutable::Destroy, .export_count = FExecutable::ExportCount, .export_info = FExecutable::ExportInfo, .export_parameters = FExecutable::ExportParameters, .lookup_export_by_name = FExecutable::LookupExportByName, };
111 Возвращает Result
```

<a id="sym-278056"></a>

## UE::IREE::HAL::RDG::ExecutableCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 118 · function

```
iree_status_t UE::IREE::HAL::RDG::ExecutableCreate(iree_allocator_t HostAllocator,TArrayView<TSharedRef<FNNERuntimeIREEResource>> KernelResources,iree_hal_executable_t ** OutExecutable)
```

Возвращает результат Private::FExecutable::Create с аргументами HostAllocator, KernelResources, OutExecutable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает Private::FExecutable::Create(HostAllocator, KernelResources, OutExecutable)
```

<a id="sym-278057"></a>

## UE::IREE::HAL::RDG::ExecutableGetResource

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.cpp, строка 123 · function

```
iree_status_t UE::IREE::HAL::RDG::ExecutableGetResource(iree_hal_executable_t * Executable,int32 EntryPoint,const FNNERuntimeIREEResource ** OutResource)
```

Возвращает результат Private::FExecutable::GetResource с аргументами Executable, EntryPoint, OutResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает Private::FExecutable::GetResource(Executable, EntryPoint, OutResource)
```

<a id="sym-278058"></a>

## UE::IREE::HAL::RDG::ExecutableCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.h, строка 15 · prototype

```
iree_status_t UE::IREE::HAL::RDG::ExecutableCreate(iree_allocator_t HostAllocator,TArrayView<TSharedRef<FNNERuntimeIREEResource>> KernelResources,iree_hal_executable_t ** OutExecutable)
```

[Разбор связанной реализации](symbols-0279.md#sym-278056)

<a id="sym-278059"></a>

## UE::IREE::HAL::RDG::ExecutableGetResource

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGExecutable.h, строка 17 · prototype

```
iree_status_t UE::IREE::HAL::RDG::ExecutableGetResource(iree_hal_executable_t * Executable,int32 EntryPoint,const FNNERuntimeIREEResource ** OutResource)
```

[Разбор связанной реализации](symbols-0279.md#sym-278057)

<a id="sym-278060"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogIREEDriverRDG)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-278061"></a>

## FIREEDriverRDGModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGModule.cpp, строка 10 · function

```
void FIREEDriverRDGModule::StartupModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-278062"></a>

## FIREEDriverRDGModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGModule.cpp, строка 15 · function

```
void FIREEDriverRDGModule::ShutdownModule()
```

AST · строки 15–18

```
16 Пустое тело функции.
```

<a id="sym-278063"></a>

## FIREEDriverRDGModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGModule.h, строка 11 · prototype

```
void FIREEDriverRDGModule::StartupModule()
```

[Разбор связанной реализации](symbols-0279.md#sym-278061)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-278064"></a>

## FIREEDriverRDGModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGModule.h, строка 12 · prototype

```
void FIREEDriverRDGModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0279.md#sym-278062)

<a id="sym-278065"></a>

## UE::IREE::HAL::RDG::Private::GetBufferBindings

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 40 · function

```
TArray<uint32> UE::IREE::HAL::RDG::Private::GetBufferBindings(const FIREEDriverRDGShaderParametersMetadata & Metadata)
```

AST · строки 40–51

```
42 Объявляет — TArray<uint32> Result;
43 Перебор — for (const FIREEDriverRDGShaderParametersMetadataEntry& Entry : Metadata.Entries)
45   Если (Entry.Type == FIREEDriverRDGUniformBufferBaseType::BUFFER_UAV)
47     Вызывает Result.Add(Entry.Binding)
50 Возвращает Result
```

<a id="sym-278066"></a>

## UE::IREE::HAL::RDG::Private::PreloadIREEResources

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 53 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::PreloadIREEResources(const TMap<FString,TArray<uint8>> * Executables,TMap<FString,TSharedRef<FNNERuntimeIREEResource>> & OutPreloadedResources)
```

AST · строки 53–94

```
55 Вызывает SCOPED_NAMED_EVENT_TEXT("PreloadIREEResources", FColor::Magenta)
57 Перебор — for (const TPair<FString, TArray<uint8>>& Pair : *Executables)
59   Объявляет — const FString& Name = Pair.Key;
60   Объявляет — const TArray<uint8>& Data = Pair.Value;
62   Объявляет — TArray<TSharedRef<FNNERuntimeIREEResource>> Resources;
64   Объявляет — FMemoryReaderView Reader(Data, /*bIsPersitent =*/ true);
66   Объявляет — FIREEDriverRDGShaderParametersMetadata IREEShaderParametersMetadata{};
67   Вызывает FIREEDriverRDGShaderParametersMetadata::StaticStruct()->SerializeBin(Reader, &IREEShaderParametersMetadata)
69   Объявляет — TUniquePtr<FNNERuntimeIREEShaderParametersMetadataAllocations> ShaderParameterMetadataAllocations = MakeUnique<FNNERuntimeIREEShaderParametersMetadataAllocations>();
70   Объявляет — FShaderParametersMetadata* ShaderParametersMetadata = HAL::RDG::BuildShaderParametersMetadata(IREEShaderParametersMetadata, *ShaderParameterMetadataAllocations);
72   Объявляет — TSharedRef<FNNERuntimeIREEResource> KernelResource = MakeShared<FNNERuntimeIREEResource>();
73   Вызывает KernelResource->SetupResource( GMaxRHIFeatureLevel, Name, FString(), FString(), FString(), MoveTemp(ShaderParameterMetadataAllocations), ShaderParametersMetadata, FName(), GetBufferBindings(IREEShaderParametersMetadata) )
85   Если (!KernelResource->SerializeShaderMap(Reader))
87     Возвращает iree_make_status(IREE_STATUS_NOT_FOUND, "Loaded shader map is not valid/complete.")
90   Вызывает OutPreloadedResources.Add(Name, KernelResource)
93 Возвращает iree_ok_status()
```

<a id="sym-278067"></a>

## UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::Create

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 99 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::Create(iree_allocator_t HostAllocator,const TMap<FString,TArray<uint8>> * Executables,iree_hal_executable_cache_t ** OutExecutableCache)
```

AST · строки 99–122

```
101 Вызывает SCOPED_NAMED_EVENT_TEXT("FNoOpExecutableCache::Create", FColor::Magenta)
103 Вызывает checkf(IsInGameThread(), TEXT("IREE Executable Cache must be created on Game Thread"))
105 Вызывает check(Executables)
106 Вызывает check(OutExecutableCache)
108 Объявляет — FNoOpExecutableCache* ExecutableCache;
109 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(HostAllocator, sizeof(*ExecutableCache), (void**)&ExecutableCache))
110 Вызывает iree_hal_resource_initialize((const void*)&FNoOpExecutableCache::VTable, &ExecutableCache->Resource)
111 Записывает в ExecutableCache->HostAllocator значение HostAllocator
113 Объявляет — iree_status_t Status = PreloadIREEResources(Executables, ExecutableCache->PreloadedResources);
114 Если (!iree_status_is_ok(Status))
116   Вызывает iree_allocator_free(ExecutableCache->HostAllocator, ExecutableCache)
117   Возвращает Status
120 Записывает в *OutExecutableCache значение (iree_hal_executable_cache_t*)ExecutableCache
121 Возвращает iree_ok_status()
```

<a id="sym-278068"></a>

## UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::Cast

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 125 · function

```
FNoOpExecutableCache * UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::Cast(iree_hal_executable_cache_t * ExecutableCache)
```

AST · строки 125–129

```
127 Вызывает checkf(iree_hal_resource_is(ExecutableCache, &FNoOpExecutableCache::VTable), TEXT("FNoOpExecutableCache: type does not match"))
128 Возвращает (FNoOpExecutableCache*)ExecutableCache
```

<a id="sym-278069"></a>

## UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 131 · function

```
void UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::Destroy(iree_hal_executable_cache_t * BaseExecutableCache)
```

AST · строки 131–141

```
133 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
134   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
136 Объявляет — FNoOpExecutableCache* ExecutableCache = Cast(BaseExecutableCache);
138 Вызывает ExecutableCache->PreloadedResources.Empty()
140 Вызывает iree_allocator_free(ExecutableCache->HostAllocator, ExecutableCache)
```

<a id="sym-278070"></a>

## UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::InferFormat

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 143 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::InferFormat(iree_hal_executable_cache_t *,iree_hal_executable_caching_mode_t,iree_const_byte_span_t ExecutableData,iree_host_size_t ExecutableFormatCapacity,char * ExecutableFormat,iree_host_size_t * OutInferredSize)
```

AST · строки 143–169

```
146 Объявляет — const bool bUnsafeInferSize = (ExecutableData.data_length == 0);
147 Объявляет — iree_const_byte_span_t FlatbufferData = iree_const_byte_span_empty();
148 Вызывает IREE_RETURN_IF_ERROR(iree_hal_read_executable_flatbuffer_header( ExecutableData, bUnsafeInferSize, iree_hal_unreal_ExecutableDef_file_identifier, &FlatbufferData))
153 Если (!iree_hal_unreal_ExecutableDef_verify_as_root(FlatbufferData.data, FlatbufferData.data_length))
155   Возвращает iree_make_status(IREE_STATUS_INVALID_ARGUMENT, "failed to verify executable flatbuffer structure")
159 Объявляет — iree_string_view_t Format = IREE_SV("vulkan-spirv-fb");
160 Если (Format.size >= ExecutableFormatCapacity)
162   Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "executable format buffer too small")
164 Вызывает memcpy(ExecutableFormat, Format.data, Format.size + /*NUL*/ 1)
167 Записывает в *OutInferredSize значение sizeof(iree_flatbuffer_file_header_t) + FlatbufferData.data_length
168 Возвращает iree_ok_status()
```

<a id="sym-278071"></a>

## UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::CanPrepareFormat

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 171 · function

```
bool UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::CanPrepareFormat(iree_hal_executable_cache_t * BaseExecutableCache,iree_hal_executable_caching_mode_t CachingMode,iree_string_view_t ExecutableFormat)
```

AST · строки 171–185

```
173 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
174   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls format: %*.hs", StringCast<TCHAR>(__FUNCTION__).Get(), (int)ExecutableFormat.size, ExecutableFormat.data)
176 Если (iree_string_view_equal(ExecutableFormat, iree_make_cstring_view("vulkan-spirv-fb")))
178   Возвращает true
184 Возвращает false
```

<a id="sym-278072"></a>

## UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::PrepareExecutable

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 187 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FNoOpExecutableCache::PrepareExecutable(iree_hal_executable_cache_t * BaseExecutableCache,const iree_hal_executable_params_t * ExecutableParams,iree_hal_executable_t ** OutExecutable)
```

AST · строки 187–229

```
189 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
190   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
192 Если (!FNoOpExecutableCache::CanPrepareFormat(BaseExecutableCache, ExecutableParams->caching_mode, ExecutableParams->executable_format))
194   Возвращает iree_make_status(IREE_STATUS_NOT_FOUND, "No executable implementation registered for the given executable format '%.*s'", (int)ExecutableParams->executable_format.size, ExecutableParams->executable_format.data)
197 Объявляет — FNoOpExecutableCache* ExecutableCache = Cast(BaseExecutableCache);
200 Объявляет — iree_const_byte_span_t FlatbufferData = iree_const_byte_span_empty();
201 Объявляет — iree_status_t HeaderStatus = iree_hal_read_executable_flatbuffer_header( ExecutableParams->executable_data, /*unsafe_infer_size=*/false, iree_hal_unreal_ExecutableDef_file_identifier, &FlatbufferData);
204 Если (!iree_status_is_ok(HeaderStatus))
206   Возвращает HeaderStatus
209 Объявляет — iree_hal_unreal_ExecutableDef_table_t ExecutableDef = iree_hal_unreal_ExecutableDef_as_root(FlatbufferData.data);
210 Объявляет — iree_hal_unreal_UnrealShaderDef_vec_t UnrealShaderVec = iree_hal_unreal_ExecutableDef_unreal_shaders_get(ExecutableDef);
211 Объявляет — iree_host_size_t UnrealShaderCount = iree_hal_unreal_UnrealShaderDef_vec_len(UnrealShaderVec);
213 Объявляет — TArray<TSharedRef<FNNERuntimeIREEResource>> KernelResources;
214 Цикл — for (iree_host_size_t i = 0; i < UnrealShaderCount; i++)
216   Объявляет — iree_hal_unreal_UnrealShaderDef_table_t UnrealShaderDef = iree_hal_unreal_UnrealShaderDef_vec_at(UnrealShaderVec, i);
217   Объявляет — flatbuffers_string_t SourceFileName = iree_hal_unreal_UnrealShaderDef_source_file_name_get(UnrealShaderDef);
219   Объявляет — FString ShaderName = FString(UTF8_TO_TCHAR(SourceFileName));
220   Объявляет — TSharedRef<FNNERuntimeIREEResource>* FoundResources = ExecutableCache->PreloadedResources.Find(ShaderName);
221   Если (!FoundResources)
223     Возвращает iree_make_status(IREE_STATUS_NOT_FOUND, "No preloaded IREE resource found for shader '%s'", SourceFileName)
225   Вызывает KernelResources.Add(*FoundResources)
228 Возвращает ExecutableCreate(ExecutableCache->HostAllocator, KernelResources, OutExecutable)
```

<a id="sym-278073"></a>

## UE::IREE::HAL::RDG::NoOpExecutableCacheCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.cpp, строка 248 · function

```
iree_status_t UE::IREE::HAL::RDG::NoOpExecutableCacheCreate(iree_allocator_t HostAllocator,const TMap<FString,TArray<uint8>> * Executables,iree_hal_executable_cache_t ** OutExecutableCache)
```

Возвращает результат Private::FNoOpExecutableCache::Create с аргументами HostAllocator, Executables, OutExecutableCache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает Private::FNoOpExecutableCache::Create(HostAllocator, Executables, OutExecutableCache)
```

<a id="sym-278074"></a>

## UE::IREE::HAL::RDG::NoOpExecutableCacheCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGNoOpExecutableCache.h, строка 12 · prototype

```
iree_status_t UE::IREE::HAL::RDG::NoOpExecutableCacheCreate(iree_allocator_t HostAllocator,const TMap<FString,TArray<uint8>> * Executables,iree_hal_executable_cache_t ** OutExecutableCache)
```

[Разбор связанной реализации](symbols-0279.md#sym-278073)

<a id="sym-278075"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::Create

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 35 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FSemaphore::Create(iree_allocator_t HostAllocator,uint64 InitialValue,iree_hal_semaphore_t ** OutSemaphore)
```

AST · строки 35–46

```
37 Вызывает check(OutSemaphore)
39 Объявляет — FSemaphore* Semaphore;
40 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(HostAllocator, sizeof(*Semaphore), (void**)&Semaphore))
41 Вызывает iree_hal_semaphore_initialize(&FSemaphore::VTable, &Semaphore->Base)
42 Записывает в Semaphore->HostAllocator значение HostAllocator
44 Записывает в *OutSemaphore значение (iree_hal_semaphore_t*)Semaphore
45 Возвращает iree_ok_status()
```

<a id="sym-278076"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::Cast

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 48 · function

```
FSemaphore * UE::IREE::HAL::RDG::Private::FSemaphore::Cast(iree_hal_semaphore_t * Semaphore)
```

AST · строки 48–52

```
50 Вызывает checkf(iree_hal_resource_is(Semaphore, &FSemaphore::VTable), TEXT("FSemaphore: type does not match"))
51 Возвращает (FSemaphore*)Semaphore
```

<a id="sym-278077"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 54 · function

```
void UE::IREE::HAL::RDG::Private::FSemaphore::Destroy(iree_hal_semaphore_t * BaseSemaphore)
```

AST · строки 54–62

```
56 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
57   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
59 Объявляет — FSemaphore* Semaphore = Cast(BaseSemaphore);
60 Вызывает iree_hal_semaphore_deinitialize(&Semaphore->Base)
61 Вызывает iree_allocator_free(Semaphore->HostAllocator, Semaphore)
```

<a id="sym-278078"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::Query

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 64 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FSemaphore::Query(iree_hal_semaphore_t * BaseSemaphore,uint64_t * OutValue)
```

AST · строки 64–71

```
66 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
67   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
70 Возвращает iree_ok_status()
```

<a id="sym-278079"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::Signal

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 73 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FSemaphore::Signal(iree_hal_semaphore_t * BaseSemaphore,uint64_t NewValue)
```

AST · строки 73–80

```
75 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
76   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
79 Возвращает iree_ok_status()
```

<a id="sym-278080"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::Fail

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 82 · function

```
void UE::IREE::HAL::RDG::Private::FSemaphore::Fail(iree_hal_semaphore_t * BaseSemaphore,iree_status_t Status)
```

AST · строки 82–87

```
84 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
85   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
```

<a id="sym-278081"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::Wait

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 89 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FSemaphore::Wait(iree_hal_semaphore_t * BaseSemaphore,uint64_t Value,iree_timeout_t Timeout,iree_hal_wait_flags_t)
```

AST · строки 89–96

```
91 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
92   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
95 Возвращает iree_ok_status()
```

<a id="sym-278082"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::ImportTimepoint

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 98 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FSemaphore::ImportTimepoint(iree_hal_semaphore_t *,uint64_t,iree_hal_queue_affinity_t,iree_hal_external_timepoint_t)
```

Возвращает результат iree_make_status с аргументами IREE_STATUS_UNIMPLEMENTED, "timepoint import is not yet implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "timepoint import is not yet implemented")
```

<a id="sym-278083"></a>

## UE::IREE::HAL::RDG::Private::FSemaphore::ExportTimepoint

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 103 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FSemaphore::ExportTimepoint(iree_hal_semaphore_t *,uint64_t,iree_hal_queue_affinity_t,iree_hal_external_timepoint_type_t,iree_hal_external_timepoint_flags_t,iree_hal_external_timepoint_t * IREE_RESTRICT)
```

Возвращает результат iree_make_status с аргументами IREE_STATUS_UNIMPLEMENTED, "timepoint export is not yet implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "timepoint export is not yet implemented")
```

<a id="sym-278084"></a>

## UE::IREE::HAL::RDG::SemaphoreCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.cpp, строка 124 · function

```
iree_status_t UE::IREE::HAL::RDG::SemaphoreCreate(iree_allocator_t HostAllocator,uint64 InitialValue,iree_hal_semaphore_t ** OutSemaphore)
```

Возвращает результат Private::FSemaphore::Create с аргументами HostAllocator, InitialValue, OutSemaphore. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Private::FSemaphore::Create(HostAllocator, InitialValue, OutSemaphore)
```

<a id="sym-278085"></a>

## UE::IREE::HAL::RDG::SemaphoreCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGSemaphore.h, строка 12 · prototype

```
iree_status_t UE::IREE::HAL::RDG::SemaphoreCreate(iree_allocator_t HostAllocator,uint64 InitialValue,iree_hal_semaphore_t ** OutSemaphore)
```

[Разбор связанной реализации](symbols-0279.md#sym-278084)

<a id="sym-278086"></a>

## UE::IREE::HAL::RDG::GetBaseType

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGShaderParametersMetadata.cpp, строка 16 · function

```
FIREEDriverRDGUniformBufferBaseType UE::IREE::HAL::RDG::GetBaseType(const FString & TypeStr)
```

AST · строки 16–23

```
18 Если (TypeStr == TEXT("PARAM"))
18   Возвращает FIREEDriverRDGUniformBufferBaseType::PARAM
19 Если (TypeStr == TEXT("PARAM_ARRAY"))
19   Возвращает FIREEDriverRDGUniformBufferBaseType::PARAM_ARRAY
20 Если (TypeStr == TEXT("BUFFER_UAV"))
20   Возвращает FIREEDriverRDGUniformBufferBaseType::BUFFER_UAV
21 Вызывает unimplemented()
22 Возвращает FIREEDriverRDGUniformBufferBaseType::INVALID
```

<a id="sym-278087"></a>

## UE::IREE::HAL::RDG::GetElementType

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGShaderParametersMetadata.cpp, строка 25 · function

```
FIREEDriverRDGUniformBufferElementType UE::IREE::HAL::RDG::GetElementType(const FString & TypeStr)
```

AST · строки 25–31

```
27 Если (TypeStr == TEXT("NONE"))
27   Возвращает FIREEDriverRDGUniformBufferElementType::NONE
28 Если (TypeStr == TEXT("UINT32"))
28   Возвращает FIREEDriverRDGUniformBufferElementType::UINT32
29 Вызывает unimplemented()
30 Возвращает FIREEDriverRDGUniformBufferElementType::NONE
```

<a id="sym-278088"></a>

## UE::IREE::HAL::RDG::BuildIREEShaderParametersMetadata

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGShaderParametersMetadata.cpp, строка 33 · function

```
bool UE::IREE::HAL::RDG::BuildIREEShaderParametersMetadata(const FString & Filepath,FIREEDriverRDGShaderParametersMetadata & Metadata)
```

AST · строки 33–84

```
35 Объявляет — constexpr int32 NUM_COLUMNS = 7;
37 Объявляет — FString Filedata;
38 Если (!FFileHelper::LoadFileToString(Filedata, *Filepath))
40   Вызывает UE_LOGF(LogIREEDriverRDG, Log, "Could not load file to string: %ls", *Filepath)
41   Возвращает false
44 Если (Filedata.IsEmpty())
46   Вызывает UE_LOGF(LogIREEDriverRDG, Log, "File %ls is empty!", *Filepath)
47   Возвращает false
50 Объявляет — TArray<FString> Lines;
51 Вызывает Filedata.ParseIntoArray(Lines, TEXT("\n"))
53 Если (Lines.IsEmpty())
55   Вызывает UE_LOGF(LogIREEDriverRDG, Log, "No file content: %ls", *Filepath)
56   Возвращает false
60 Цикл — for (int i = 1; i < Lines.Num(); i++)
62   Объявляет — TArray<FString> Row;
63   Вызывает Lines[i].ParseIntoArray(Row, TEXT(";"), false)
65   Если (Row.Num() != NUM_COLUMNS)
67     Вызывает UE_LOGF(LogIREEDriverRDG, Log, "Expected %d elements", NUM_COLUMNS)
68     Возвращает false
71   Объявляет — FIREEDriverRDGShaderParametersMetadataEntry Entry{};
72   Записывает в Entry.Type значение GetBaseType(Row[0])
73   Записывает в Entry.Name значение Row[1]
74   Записывает в Entry.ShaderType значение Row[2]
75   Записывает в Entry.Binding значение FCString::Atoi(*Row[3])
76   Записывает в Entry.DescriptorSet значение FCString::Atoi(*Row[4])
77   Записывает в Entry.ElementType значение Row[5].IsEmpty() ? FIREEDriverRDGUniformBufferElementType::NONE : GetElementType(Row[5])
78   Записывает в Entry.NumElements значение Row[6].IsEmpty() ? 0 : FCString::Atoi(*Row[6])
80   Вызывает Metadata.Entries.Add(MoveTemp(Entry))
83 Возвращает true
```

<a id="sym-278089"></a>

## UE::IREE::HAL::RDG::BuildShaderParametersMetadata

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGShaderParametersMetadata.cpp, строка 88 · function

```
FShaderParametersMetadata * UE::IREE::HAL::RDG::BuildShaderParametersMetadata(const FIREEDriverRDGShaderParametersMetadata & Metadata,FNNERuntimeIREEShaderParametersMetadataAllocations & Allocations)
```

AST · строки 88–120

```
90 Объявляет — FShaderParametersMetadataBuilder Builder;
91 Перебор — for (const FIREEDriverRDGShaderParametersMetadataEntry& Entry : Metadata.Entries)
93   Объявляет — const FString& Name = Allocations.Names.Add_GetRef(Entry.Name);
95   Выбор ветви — switch(Entry.Type)
97     Ветка FIREEDriverRDGUniformBufferBaseType::PARAM_ARRAY
98       Выбор ветви — switch(Entry.ElementType)
100         Ветка FIREEDriverRDGUniformBufferElementType::UINT32
101           Вызывает Builder.AddParamArray<uint32>(*Name, Entry.NumElements)
102           Выходит из ближайшего цикла или switch — break;
103         Ветка default
104           Вызывает unimplemented()
106       Выходит из ближайшего цикла или switch — break;
107     Ветка FIREEDriverRDGUniformBufferBaseType::BUFFER_UAV
108       Вызывает Builder.AddRDGBufferUAV(*Name, *Allocations.Names.Add_GetRef(Entry.ShaderType))
109       Выходит из ближайшего цикла или switch — break;
110     Ветка default
111       Вызывает unimplemented()
115 Объявляет — FShaderParametersMetadata* ShaderParametersMetadata = Builder.Build(FShaderParametersMetadata::EUseCase::ShaderParameterStruct, TEXT("iree_shader_parameter_metadata"));
117 Вызывает Allocations.ShaderParameterMetadatas.Reset(ShaderParametersMetadata)
119 Возвращает ShaderParametersMetadata
```

<a id="sym-278090"></a>

## UE::IREE::HAL::RDG::BuildIREEShaderParametersMetadata

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGShaderParametersMetadata.h, строка 71 · prototype

```
bool UE::IREE::HAL::RDG::BuildIREEShaderParametersMetadata(const FString & Filepath,FIREEDriverRDGShaderParametersMetadata & Metadata)
```

[Разбор связанной реализации](symbols-0279.md#sym-278088)

<a id="sym-278091"></a>

## UE::IREE::HAL::RDG::BuildShaderParametersMetadata

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGShaderParametersMetadata.h, строка 75 · prototype

```
FShaderParametersMetadata * UE::IREE::HAL::RDG::BuildShaderParametersMetadata(const FIREEDriverRDGShaderParametersMetadata & Metadata,FNNERuntimeIREEShaderParametersMetadataAllocations & Allocations)
```

[Разбор связанной реализации](symbols-0279.md#sym-278089)

<a id="sym-278092"></a>

## iree_tracing_set_thread_name

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Internal/IREETracing.h, строка 23 · prototype

```
void iree_tracing_set_thread_name(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-278093"></a>

## iree_tracing_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Internal/IREETracing.h, строка 25 · prototype

```
uint32_t iree_tracing_zone_begin(const char * name,const char * file,uint32_t line)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-0279.md#sym-278108)

<a id="sym-278094"></a>

## iree_tracing_zone_begin_dynamic

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Internal/IREETracing.h, строка 26 · prototype

```
uint32_t iree_tracing_zone_begin_dynamic(const char * name,size_t name_length,const char * file,uint32_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-278095"></a>

## iree_tracing_zone_begin_external

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Internal/IREETracing.h, строка 27 · prototype

```
uint32_t iree_tracing_zone_begin_external(const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-278096"></a>

## iree_tracing_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Internal/IREETracing.h, строка 28 · prototype

```
void iree_tracing_zone_end(uint32_t zone_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-278097"></a>

## iree_tracing_publish_source_file

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Internal/IREETracing.h, строка 30 · prototype

```
void iree_tracing_publish_source_file(const void * filename,size_t filename_length,const void * content,size_t content_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-278098"></a>

## iree_tracing_zone_append_text_string_view

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Internal/IREETracing.h, строка 31 · prototype

```
void iree_tracing_zone_append_text_string_view(uint32_t zone_id,const char * txt,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-278099"></a>

## UE::IREETracing::Private::FAnsiTerminatedSlice::FAnsiTerminatedSlice

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 22 · function

```
UE::IREETracing::Private::FAnsiTerminatedSlice::FAnsiTerminatedSlice(const ANSICHAR * In,int32 Len)
```

AST · строки 22–44

```
22 Инициализирует — : Ptr("")
24 Если (!In || Len <= 0)
26   Завершает вызов без значения
29 Объявляет — const int32 Size = FCStringAnsi::Strnlen(In, Len);
30 Объявляет — const bool bHasTerminator = (Size < Len);
32 Если (bHasTerminator)
34   Записывает в Ptr значение In
36 Иначе
38   Вызывает Buffer.SetNumUninitialized(Len + 1)
39   Вызывает FMemory::Memcpy(Buffer.GetData(), In, Len)
40   Записывает в Buffer[Len] значение '\0'
42   Записывает в Ptr значение Buffer.GetData()
```

<a id="sym-278100"></a>

## UE::IREETracing::Private::FAnsiTerminatedSlice::Get

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 46 · function

```
const ANSICHAR * UE::IREETracing::Private::FAnsiTerminatedSlice::Get() const
```

AST · строки 46–49

```
48 Возвращает Ptr
```

<a id="sym-278101"></a>

## UE::IREETracing::Private::FAnsiTerminatedSlice::FAnsiTerminatedSlice

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 52 · prototype

```
UE::IREETracing::Private::FAnsiTerminatedSlice::FAnsiTerminatedSlice(const FAnsiTerminatedSlice &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-278102"></a>

## UE::IREETracing::Private::FAnsiTerminatedSlice::operator =

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 53 · prototype

```
FAnsiTerminatedSlice & UE::IREETracing::Private::FAnsiTerminatedSlice::operator =(const FAnsiTerminatedSlice &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-278103"></a>

## UE::IREETracing::Private::FAnsiTerminatedSlice::FAnsiTerminatedSlice

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 56 · prototype

```
UE::IREETracing::Private::FAnsiTerminatedSlice::FAnsiTerminatedSlice(FAnsiTerminatedSlice &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-278104"></a>

## UE::IREETracing::Private::FAnsiTerminatedSlice::operator =

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 57 · prototype

```
FAnsiTerminatedSlice & UE::IREETracing::Private::FAnsiTerminatedSlice::operator =(FAnsiTerminatedSlice &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-278105"></a>

## iree_tracing_set_thread_name

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 66 · function

```
void iree_tracing_set_thread_name(const char * name)
```

AST · строки 66–71

```
68 Объявляет — auto name_conv = StringCast<TCHAR>((const ANSICHAR*)name);
70 Вызывает UE::Trace::ThreadRegister((TCHAR*)name_conv.Get(), FPlatformTLS::GetCurrentThreadId(), -1)
```

<a id="sym-278106"></a>

## iree_tracing_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 73 · function

```
uint32_t iree_tracing_zone_begin(const char * name,const char * file,uint32_t line)
```

AST · строки 73–78

```
75 Объявляет — uint32_t spec = FCpuProfilerTrace::OutputDynamicEventType(name, file, line);
76 Вызывает FCpuProfilerTrace::OutputBeginEvent(spec)
77 Возвращает spec
```

<a id="sym-278107"></a>

## iree_tracing_zone_begin_dynamic

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 80 · function

```
uint32_t iree_tracing_zone_begin_dynamic(const char * name,size_t name_length,const char * file,uint32_t line)
```

AST · строки 80–88

```
82 Объявляет — UE::IREETracing::Private::FAnsiTerminatedSlice name_term((const ANSICHAR*)name, name_length);
83 Объявляет — auto name_conv = StringCast<TCHAR>(name_term.Get());
85 Объявляет — uint32_t spec = FCpuProfilerTrace::OutputDynamicEventType(name_conv.Get(), file, line);
86 Вызывает FCpuProfilerTrace::OutputBeginEvent(spec)
87 Возвращает spec
```

<a id="sym-278108"></a>

## iree_tracing_zone_begin_external

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 90 · function

```
uint32_t iree_tracing_zone_begin_external(const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

AST · строки 90–99

```
92 Объявляет — UE::IREETracing::Private::FAnsiTerminatedSlice function_name_term((const ANSICHAR*)function_name, function_name_length);
93 Объявляет — UE::IREETracing::Private::FAnsiTerminatedSlice file_name_term((const ANSICHAR*)file_name, file_name_length);
95 Объявляет — auto function_name_conv = StringCast<ANSICHAR>(function_name_term.Get());
96 Объявляет — auto file_name_conv = StringCast<ANSICHAR>(file_name_term.Get());
98 Возвращает iree_tracing_zone_begin(function_name_conv.Get(), file_name_conv.Get(), line)
```

<a id="sym-278109"></a>

## iree_tracing_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 101 · function

```
void iree_tracing_zone_end(uint32_t Spec)
```

Передаёт управление FCpuProfilerTrace::OutputEndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает FCpuProfilerTrace::OutputEndEvent()
```

<a id="sym-278110"></a>

## iree_tracing_publish_source_file

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 106 · function

```
void iree_tracing_publish_source_file(const void * filename,size_t filename_length,const void * content,size_t content_length)
```

AST · строки 106–109

```
107 Пустое тело функции.
```

<a id="sym-278111"></a>

## iree_tracing_zone_append_text_string_view

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 111 · function

```
void iree_tracing_zone_append_text_string_view(uint32_t zone_id,const char * txt,size_t size)
```

AST · строки 111–114

```
112 Пустое тело функции.
```

<a id="sym-278112"></a>

## iree_tracing_set_thread_name

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 116 · function

```
void iree_tracing_set_thread_name(const char * name)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-278113"></a>

## iree_tracing_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 117 · function

```
uint32_t iree_tracing_zone_begin(const char * Name,const char * File,uint32_t Line)
```

AST · строки 117–117

```
117 Возвращает 0
```

<a id="sym-278114"></a>

## iree_tracing_zone_begin_dynamic

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 118 · function

```
uint32_t iree_tracing_zone_begin_dynamic(const char * name,size_t name_length,const char * file,uint32_t line)
```

AST · строки 118–118

```
118 Возвращает 0
```

<a id="sym-278115"></a>

## iree_tracing_zone_begin_external

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 119 · function

```
uint32_t iree_tracing_zone_begin_external(const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

AST · строки 119–119

```
119 Возвращает 0
```

<a id="sym-278116"></a>

## iree_tracing_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 120 · function

```
void iree_tracing_zone_end(uint32_t Spec)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-278117"></a>

## iree_tracing_publish_source_file

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 121 · function

```
void iree_tracing_publish_source_file(const void * filename,size_t filename_length,const void * content,size_t content_length)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-278118"></a>

## iree_tracing_zone_append_text_string_view

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracing.cpp, строка 122 · function

```
void iree_tracing_zone_append_text_string_view(uint32_t zone_id,const char * txt,size_t size)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-278119"></a>

## FIREETracingModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracingModule.cpp, строка 9 · function

```
void FIREETracingModule::StartupModule()
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-278120"></a>

## FIREETracingModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/IREETracing/Private/IREETracingModule.cpp, строка 10 · function

```
void FIREETracingModule::ShutdownModule()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-278121"></a>

## UE::IREEUtils::ResolveSdkPaths

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Internal/IREEUtils.h, строка 11 · prototype

```
bool UE::IREEUtils::ResolveSdkPaths(FString & String)
```

[Разбор связанной реализации](symbols-0279.md#sym-278131)

<a id="sym-278122"></a>

## UE::IREEUtils::ResolveEnvironmentVariables

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Internal/IREEUtils.h, строка 13 · prototype

```
bool UE::IREEUtils::ResolveEnvironmentVariables(FString & String)
```

[Разбор связанной реализации](symbols-0279.md#sym-278132)

<a id="sym-278123"></a>

## UE::IREEUtils::RunCommand

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Internal/IREEUtils.h, строка 15 · prototype

```
void UE::IREEUtils::RunCommand(const FString & Command,const FString & Arguments,const FString & WorkingDir,const FString & LogFilePath=FString ())
```

[Разбор связанной реализации](symbols-0279.md#sym-278133)

<a id="sym-278124"></a>

## UE::IREEUtils::ImportOnnx

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Internal/IREEUtils.h, строка 17 · prototype

```
bool UE::IREEUtils::ImportOnnx(const FString & ImporterCommand,const FString & ImporterArguments,TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,TArray64<uint8> & OutMlirData)
```

[Разбор связанной реализации](symbols-0279.md#sym-278136)

<a id="sym-278125"></a>

## UE::IREEUtils::HashAppendFile

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Internal/IREEUtils.h, строка 24 · prototype

```
bool UE::IREEUtils::HashAppendFile(FMD5 & Hash,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0279.md#sym-278137)

Комментарий исходника

```
Hashes the contents of the entire file. Depending on the file size this might be a slow operation.

@return true on success, false otherwise
```

<a id="sym-278126"></a>

## UE::IREEUtils::HashAppendFileStat

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Internal/IREEUtils.h, строка 31 · prototype

```
bool UE::IREEUtils::HashAppendFileStat(FMD5 & Hash,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0279.md#sym-278139)

Комментарий исходника

```
Hashes the modification time and the file size.

@return true on success, false otherwise
```

<a id="sym-278127"></a>

## UE::IREEUtils::HashAppendString

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Internal/IREEUtils.h, строка 36 · prototype

```
void UE::IREEUtils::HashAppendString(FMD5 & Hash,const FString & Data)
```

[Разбор связанной реализации](symbols-0279.md#sym-278140)

Комментарий исходника

```
Hashes the char array of an FString. This isn't guaranteed to produce the same hash for the same string on different platforms.
```

<a id="sym-278128"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Internal/IREEUtilsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIREEUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-278129"></a>

## UE::IREEUtils::Private::GetMacSdkPath

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 22 · function

```
TOptional<FString> UE::IREEUtils::Private::GetMacSdkPath()
```

AST · строки 22–50

```
24 Объявляет — static TOptional<FString> Cached = []() -> TOptional<FString> { // Runs /usr/bin/xcrun --sdk macosx --show-sdk-path and captures stdout FString Output, Error; int32 ReturnCode = -1; const bool bLaunched = FPlatformProcess::ExecProcess(TEXT("/usr/bin/xcrun"), TEXT("--sdk macosx --show-sdk-path"), &ReturnCode, &Output, &Error); Output.TrimStartAndEndInline(); if (bLaunched && ReturnCode == 0 && !Output.IsEmpty() && IFileManager::Get().DirectoryExists(*Output)) { UE_LOGF(LogIREEUtils, Log, "Found macOS SDK at %ls", *Output); return Output; } if (!Output.IsEmpty()) { UE_LOGF(LogIREEUtils, Warning, "xcrun output: %ls", *Output); } UE_LOGF(LogIREEUtils, Warning, "Failed to get macOS SDK path (launched = %d, code = %d). Error: %ls", (bLaunched ? 1 : 0), ReturnCode, *Error); return {}; }();
49 Возвращает Cached
```

<a id="sym-278130"></a>

## UE::IREEUtils::Private::GetMacSdkPath::__anon2bd3dd020102

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 25 · function

```
TOptional<FString> UE::IREEUtils::Private::GetMacSdkPath::__anon2bd3dd020102()
```

Лямбда AST · строки 25–47

```
24 Захват лямбды — []
27 Объявляет — FString Output, Error;
28 Объявляет — int32 ReturnCode = -1;
29 Объявляет — const bool bLaunched = FPlatformProcess::ExecProcess(TEXT("/usr/bin/xcrun"), TEXT("--sdk macosx --show-sdk-path"), &ReturnCode, &Output, &Error);
31 Вызывает Output.TrimStartAndEndInline()
33 Если (bLaunched && ReturnCode == 0 && !Output.IsEmpty() && IFileManager::Get().DirectoryExists(*Output))
35   Вызывает UE_LOGF(LogIREEUtils, Log, "Found macOS SDK at %ls", *Output)
37   Возвращает Output
40 Если (!Output.IsEmpty())
42   Вызывает UE_LOGF(LogIREEUtils, Warning, "xcrun output: %ls", *Output)
44 Вызывает UE_LOGF(LogIREEUtils, Warning, "Failed to get macOS SDK path (launched = %d, code = %d). Error: %ls", (bLaunched ? 1 : 0), ReturnCode, *Error)
46 Возвращает {}
```

<a id="sym-278131"></a>

## UE::IREEUtils::ResolveSdkPaths

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 55 · function

```
bool UE::IREEUtils::ResolveSdkPaths(FString & String)
```

AST · строки 55–74

```
57 Ветка препроцессора — #if PLATFORM_MAC
59   Объявляет — const TOptional<FString> MacSdkPath = Private::GetMacSdkPath();
61   Если (MacSdkPath.IsSet())
63     Вызывает String.ReplaceInline(*FString("${MAC_SDK_ROOT}"), *MacSdkPath.GetValue())
65   Иначе
67     Если (String.Contains(*FString("${MAC_SDK_ROOT}")))
69       Возвращает false
73 Возвращает true
```

<a id="sym-278132"></a>

## UE::IREEUtils::ResolveEnvironmentVariables

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 76 · function

```
bool UE::IREEUtils::ResolveEnvironmentVariables(FString & String)
```

AST · строки 76–107

```
78 Объявляет — const FString StartString = "$ENV{";
79 Объявляет — const FString EndString = "}";
80 Объявляет — FString ResultString = String;
81 Объявляет — int32 StartIndex = ResultString.Find(StartString, ESearchCase::CaseSensitive);
82 Цикл с условием — while (StartIndex != INDEX_NONE)
84   Обновляет StartIndex операцией += с StartString.Len()
85   Объявляет — int32 EndIndex = ResultString.Find(EndString, ESearchCase::CaseSensitive, ESearchDir::FromStart, StartIndex);
86   Если (EndIndex > StartIndex)
88     Объявляет — FString EnvironmentVariableName = ResultString.Mid(StartIndex, EndIndex - StartIndex);
89     Объявляет — FString EnvironmentVariableValue = FPlatformMisc::GetEnvironmentVariable(*EnvironmentVariableName);
90     Если (EnvironmentVariableValue.IsEmpty())
92       Возвращает false
94     Иначе
96       Вызывает ResultString.ReplaceInline(*(StartString + EnvironmentVariableName + EndString), *EnvironmentVariableValue, ESearchCase::CaseSensitive)
99   Иначе
101     Возвращает false
103   Записывает в StartIndex значение ResultString.Find(StartString, ESearchCase::CaseSensitive)
105 Записывает в String значение ResultString
106 Возвращает true
```

<a id="sym-278133"></a>

## UE::IREEUtils::RunCommand

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 109 · function

```
void UE::IREEUtils::RunCommand(const FString & Command,const FString & Arguments,const FString & WorkingDir,const FString & LogFilePath)
```

AST с фрагментами · строки 109–153

```
111 Объявляет — int32 ReturnCode = 0;
112 Объявляет — bool IsCanceled = false;
114 Объявляет — FMonitoredProcess Process(Command, Arguments, WorkingDir, true);
115 Вызывает Process.OnCompleted().BindLambda([&ReturnCode] (int32 _ReturnCode) { ReturnCode = _ReturnCode; })
116 Вызывает Process.OnCanceled().BindLambda([&IsCanceled] (){ IsCanceled = true; })
118 Если (!Process.Launch())
120   Вызывает UE_LOGF(LogIREEUtils, Warning, "Failed to launch subprocess!")
121   Завершает вызов без значения
124 Цикл с условием — while (Process.Update())
129 Если (IsCanceled)
131   Вызывает UE_LOGF(LogIREEUtils, Warning, "Execution of subprocess was canceled!")
133 Иначе
133   Если (ReturnCode)
135     Вызывает UE_LOGF(LogIREEUtils, Warning, "Subprocess exited with non-zero code %d", ReturnCode)
138 Если (!LogFilePath.IsEmpty())
140   Объявляет — const FString Output = Process.GetFullOutputWithoutDelegate();
142   Объявляет — TStringBuilder<256> Builder;
143   Вызывает Builder.Append(Command) .Append(TEXT(" ")) .Append(Arguments) .Append(LINE_TERMINATOR LINE_TERMINATOR) .Append(Output)
149   Вызывает FFileHelper::SaveStringToFile(Builder, *LogFilePath)
151   Вызывает UE_LOGF(LogIREEUtils, Log, "Saved subprocess output to: %ls", *LogFilePath)
```

<a id="sym-278134"></a>

## UE::IREEUtils::RunCommand::__anon2bd3dd020202

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 115 · function

```
UE::IREEUtils::RunCommand::__anon2bd3dd020202(int32 _ReturnCode)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [&ReturnCode]
115 Записывает в ReturnCode значение _ReturnCode
```

<a id="sym-278135"></a>

## UE::IREEUtils::RunCommand::__anon2bd3dd020302

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 116 · function

```
UE::IREEUtils::RunCommand::__anon2bd3dd020302()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [&IsCanceled]
116 Записывает в IsCanceled значение true
```

<a id="sym-278136"></a>

## UE::IREEUtils::ImportOnnx

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 155 · function

```
bool UE::IREEUtils::ImportOnnx(const FString & ImporterCommand,const FString & ImporterArguments,TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,TArray64<uint8> & OutMlirData)
```

AST · строки 155–210

```
157 Вызывает SCOPED_NAMED_EVENT_TEXT("IREEUtils::ImportOnnx", FColor::Magenta)
159 Объявляет — using namespace Private;
161 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
163 Объявляет — FString InputFilePath = FPaths::Combine(InOutputDir, InModelName) + ".onnx";
164 Если (!PlatformFile.FileExists(*InputFilePath))
166   Вызывает SCOPED_NAMED_EVENT_TEXT("InputFile", FColor::Magenta)
168   Если (!FFileHelper::SaveArrayToFile(InFileData, *InputFilePath))
170     Вызывает UE_LOGF(LogIREEUtils, Warning, "IREECompilerRDG failed to save ONNX model \"%ls\"", *InputFilePath)
171     Возвращает false
175 Объявляет — FString OutputFilePath = FPaths::Combine(InOutputDir, InModelName) + ".mlir";
176 Объявляет — FString IntermediateFilePathNoExt = FPaths::Combine(InOutputDir, InModelName);
178 Объявляет — FString ImporterArgumentsCopy = ImporterArguments;
179 Если (!IREEUtils::ResolveEnvironmentVariables(ImporterArgumentsCopy))
181   Вызывает UE_LOGF(LogIREEUtils, Warning, "IREECompilerRDG could not replace environment variables in %ls", *ImporterArgumentsCopy)
182   Возвращает false
184 Вызывает ImporterArgumentsCopy.ReplaceInline(*FString("${INPUT_PATH}"), *(FString("\"") + InputFilePath + "\""))
185 Вызывает ImporterArgumentsCopy.ReplaceInline(*FString("${OUTPUT_PATH}"), *(FString("\"") + OutputFilePath + "\""))
188 Вызывает SCOPED_NAMED_EVENT_TEXT("Import", FColor::Magenta)
190 Вызывает IREEUtils::RunCommand(ImporterCommand, ImporterArgumentsCopy, FPaths::RootDir(), IntermediateFilePathNoExt + "_import-log.txt")
193 Если (!PlatformFile.FileExists(*OutputFilePath))
195   Вызывает UE_LOGF(LogIREEUtils, Warning, "IREECompilerRDG failed to import the model \"%ls\" using the command:", *InputFilePath)
196   Вызывает UE_LOGF(LogIREEUtils, Warning, "\"%ls\" %ls", *ImporterCommand, *ImporterArgumentsCopy)
197   Возвращает false
201 Вызывает SCOPED_NAMED_EVENT_TEXT("Load", FColor::Magenta)
202 Если (!FFileHelper::LoadFileToArray(OutMlirData, *OutputFilePath))
204   Вызывает UE_LOGF(LogIREEUtils, Warning, "IREECompilerRDG failed to load imported model \"%ls\"", *OutputFilePath)
205   Возвращает false
209 Возвращает true
```

<a id="sym-278137"></a>

## UE::IREEUtils::HashAppendFile

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 212 · function

```
bool UE::IREEUtils::HashAppendFile(FMD5 & Hash,const FString & InFilePath)
```

AST · строки 212–222

```
214 Вызывает SCOPED_NAMED_EVENT_TEXT(TEXT("IREEUtils::HashAppendFile"), FColor::Magenta)
216 Объявляет — bool bSuccess = FFileHelper::LoadFileInBlocks(InFilePath, [&Hash](FMemoryView Block) { Hash.Update((uint8*)Block.GetData(), Block.GetSize()); });
221 Возвращает bSuccess
```

<a id="sym-278138"></a>

## UE::IREEUtils::HashAppendFile::__anon2bd3dd020402

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 218 · function

```
UE::IREEUtils::HashAppendFile::__anon2bd3dd020402(FMemoryView Block)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [&Hash]
219 Вызывает Hash.Update((uint8*)Block.GetData(), Block.GetSize())
```

<a id="sym-278139"></a>

## UE::IREEUtils::HashAppendFileStat

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 224 · function

```
bool UE::IREEUtils::HashAppendFileStat(FMD5 & Hash,const FString & InFilePath)
```

AST · строки 224–238

```
226 Объявляет — FFileStatData Stat = IFileManager::Get().GetStatData(*InFilePath);
227 Если (Stat.bIsValid)
229   Объявляет — int64 Data[2] = { Stat.ModificationTime.GetTicks(), Stat.FileSize };
234   Вызывает Hash.Update((uint8*)Data, sizeof(Data))
235   Возвращает true
237 Возвращает false
```

<a id="sym-278140"></a>

## UE::IREEUtils::HashAppendString

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtils.cpp, строка 240 · function

```
void UE::IREEUtils::HashAppendString(FMD5 & Hash,const FString & Data)
```

AST · строки 240–243

```
242 Вызывает Hash.Update((const uint8*)Data.GetCharArray().GetData(), Data.GetCharArray().NumBytes())
```

<a id="sym-278141"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtilsModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogIREEUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-278142"></a>

## FIREEUtilsModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtilsModule.cpp, строка 12 · function

```
void FIREEUtilsModule::StartupModule()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-278143"></a>

## FIREEUtilsModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/IREEUtils/Private/IREEUtilsModule.cpp, строка 13 · function

```
void FIREEUtilsModule::ShutdownModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-278144"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Internal/NNERuntimeIREELog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNERuntimeIREE,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-278145"></a>

## UE::NNERuntimeIREE::FModuleMetaData::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Internal/NNERuntimeIREEMetaData.h, строка 21 · prototype

```
void UE::NNERuntimeIREE::FModuleMetaData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0279.md#sym-278273)

<a id="sym-278146"></a>

## UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Internal/NNERuntimeIREEMetaData.h, строка 23 · prototype

```
bool UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer(TConstArrayView64<uint8> Buffer)
```

[Разбор связанной реализации](symbols-0279.md#sym-278274)

<a id="sym-278147"></a>

## UE::NNERuntimeIREE::Private::CreateDefaultRuntimeSettingsCPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 37 · function

```
UNNERuntimeIREECpuSettings * UE::NNERuntimeIREE::Private::CreateDefaultRuntimeSettingsCPU()
```

AST · строки 37–41

```
39 Объявляет — UNNERuntimeIREECpuSettings* Settings = NewObject<UNNERuntimeIREECpuSettings>();
40 Возвращает Settings
```

<a id="sym-278148"></a>

## UE::NNERuntimeIREE::Private::GetTargetPlatformName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 43 · function

```
FString UE::NNERuntimeIREE::Private::GetTargetPlatformName(const ITargetPlatform * TargetPlatform)
```

AST · строки 43–46

```
45 Возвращает TargetPlatform ? TargetPlatform->IniPlatformName() : UGameplayStatics::GetPlatformName()
```

<a id="sym-278149"></a>

## UE::NNERuntimeIREE::Private::GetBinariesSubdirectory

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 48 · function

```
FString UE::NNERuntimeIREE::Private::GetBinariesSubdirectory(const FString & PlatformName)
```

AST · строки 48–58

```
50 Если (PlatformName.Equals("Windows"))
52   Возвращает TEXT("Win64")
54 Иначе
56   Возвращает PlatformName
```

<a id="sym-278150"></a>

## UE::NNERuntimeIREE::Private::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 60 · function

```
FString UE::NNERuntimeIREE::Private::GetModelDataIdentifier(const FString & RuntimeName,const FGuid & Guid,int32 Version,const FString & FileIdString,const FString & PlatformName,const FString & Architecture)
```

AST · строки 60–63

```
62 Возвращает RuntimeName + "-" + Guid.ToString(EGuidFormats::Digits) + "-" + FString::FromInt(Version) + "-" + FileIdString + "-" + PlatformName + (!Architecture.IsEmpty() ? ("-" + Architecture) : "")
```

<a id="sym-278151"></a>

## UE::NNERuntimeIREE::Private::GuidToString

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 65 · function

```
FString UE::NNERuntimeIREE::Private::GuidToString(const FGuid & Guid)
```

AST · строки 65–68

```
67 Возвращает Guid.ToString(EGuidFormats::Digits).ToLower()
```

<a id="sym-278152"></a>

## UE::NNERuntimeIREE::Private::GetRuntimeIdAndVersionString

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 70 · function

```
FString UE::NNERuntimeIREE::Private::GetRuntimeIdAndVersionString(const FGuid & RuntimeGuid,int32 Version)
```

AST · строки 70–73

```
72 Возвращает GuidToString(RuntimeGuid) + "-" + FString::FromInt(Version)
```

<a id="sym-278153"></a>

## UE::NNERuntimeIREE::Private::GetModelDataDirectoryName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 75 · function

```
FString UE::NNERuntimeIREE::Private::GetModelDataDirectoryName(const FString & RuntimeIdAndVersionString,const FString & FileIdString)
```

AST · строки 75–78

```
77 Возвращает RuntimeIdAndVersionString + "_" + FileIdString
```

<a id="sym-278154"></a>

## UE::NNERuntimeIREE::Private::GetIntermediateModelDirPath

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 80 · function

```
FString UE::NNERuntimeIREE::Private::GetIntermediateModelDirPath(const FString & PlatformName,const FString & RuntimeName,const FString & ModelName)
```

AST · строки 80–83

```
82 Возвращает FPaths::Combine("Intermediate", "Build", GetBinariesSubdirectory(PlatformName), RuntimeName, ModelName)
```

<a id="sym-278155"></a>

## UE::NNERuntimeIREE::Private::GetStagedModelDirPath

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 85 · function

```
FString UE::NNERuntimeIREE::Private::GetStagedModelDirPath(const FString & PlatformName,const FString & RuntimeName,const FString & ModelName)
```

AST · строки 85–88

```
87 Возвращает FPaths::Combine("Binaries", GetBinariesSubdirectory(PlatformName), RuntimeName, ModelName)
```

<a id="sym-278156"></a>

## UE::NNERuntimeIREE::Private::GetPackagedModelDirPath

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 90 · function

```
FString UE::NNERuntimeIREE::Private::GetPackagedModelDirPath(const FString & PlatformName,const FString & RuntimeName,const FString & ModelName)
```

Возвращает результат GetStagedModelDirPath с аргументами PlatformName, RuntimeName, ModelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает GetStagedModelDirPath(PlatformName, RuntimeName, ModelName)
```

<a id="sym-278157"></a>

## UE::NNERuntimeIREE::Private::GetSharedLibDirPath

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 95 · function

```
FString UE::NNERuntimeIREE::Private::GetSharedLibDirPath(const FString & PlatformName,const FString & RuntimeName,const FString & ModelName)
```

AST · строки 95–102

```
97 Ветка препроцессора — #if WITH_EDITOR
98   Возвращает GetIntermediateModelDirPath(PlatformName, RuntimeName, ModelName)
99   Ветка препроцессора — #else
100     Возвращает GetPackagedModelDirPath(PlatformName, RuntimeName, ModelName)
```

<a id="sym-278158"></a>

## UE::NNERuntimeIREE::Private::GetRuntimeSubdir

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 104 · function

```
FString UE::NNERuntimeIREE::Private::GetRuntimeSubdir(bool bIsCooking=false)
```

AST · строки 104–119

```
106 Ветка препроцессора — #if WITH_EDITOR
107   Если (bIsCooking)
109     Возвращает TEXT("Cooked")
111   Иначе
113     Возвращает TEXT("Editor")
115   Ветка препроцессора — #else
116     Вызывает check(!bIsCooking)
117     Возвращает {}
```

<a id="sym-278159"></a>

## UE::NNERuntimeIREE::Private::GetShaderPlatforms

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 121 · function

```
TArray<EShaderPlatform> UE::NNERuntimeIREE::Private::GetShaderPlatforms(const ITargetPlatform * TargetPlatform)
```

AST · строки 121–143

```
123 Объявляет — TArray<EShaderPlatform> ShaderPlatforms;
124 Если (TargetPlatform)
126   Объявляет — TArray<FName> DesiredShaderFormats;
127   Вызывает TargetPlatform->GetAllTargetedShaderFormats(DesiredShaderFormats)
129   Перебор — for (const FName& ShaderFormatName : DesiredShaderFormats)
131     Вызывает ShaderPlatforms.Add(ShaderFormatToLegacyShaderPlatform(ShaderFormatName))
134 Иначе
136   Объявляет — const ERHIFeatureLevel::Type CacheFeatureLevel = GMaxRHIFeatureLevel;
137   Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[CacheFeatureLevel];
139   Вызывает ShaderPlatforms.Add(ShaderPlatform)
142 Возвращает ShaderPlatforms
```

<a id="sym-278160"></a>

## UE::NNERuntimeIREE::Private::DoesArchitectureMatch

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 145 · function

```
bool UE::NNERuntimeIREE::Private::DoesArchitectureMatch(const FString & InArchitecture)
```

AST · строки 145–159

```
147 Если (InArchitecture.IsEmpty())
149   Возвращает true
152 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
153   Возвращает InArchitecture.Equals(TEXT("x86_64"))
154   Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
155     Возвращает InArchitecture.Equals(TEXT("arm64"))
156     Ветка препроцессора — #else
157       Возвращает false
```

<a id="sym-278161"></a>

## UE::NNERuntimeIREE::Private::ParseX86Feature

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 162 · function

```
uint32 UE::NNERuntimeIREE::Private::ParseX86Feature(const FString & InFeature)
```

AST · строки 162–189

```
164 Если (InFeature.Equals(TEXT("sse4.2")))
166   Возвращает ECPUFeatureBits_X86::SSE42
168 Если (InFeature.Equals(TEXT("avx")))
170   Возвращает ECPUFeatureBits_X86::AVX
172 Если (InFeature.Equals(TEXT("avx2")))
174   Возвращает ECPUFeatureBits_X86::AVX2
176 Если (InFeature.Equals(TEXT("avx512")))
178   Возвращает ECPUFeatureBits_X86::AVX512_NOCAVEATS
180 Если (InFeature.Equals(TEXT("f16c")))
182   Возвращает ECPUFeatureBits_X86::F16C
184 Если (InFeature.Equals(TEXT("fma")))
186   Возвращает ECPUFeatureBits_X86::FMA
188 Возвращает 0
```

<a id="sym-278162"></a>

## UE::NNERuntimeIREE::Private::DoX86FeaturesMatch

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 191 · function

```
bool UE::NNERuntimeIREE::Private::DoX86FeaturesMatch(const TConstArrayView<FString> & InFeatures)
```

AST · строки 191–209

```
193 Перебор — for (const FString& Feature : InFeatures)
195   Объявляет — const uint32 FeatureBits = ParseX86Feature(Feature);
196   Если (FeatureBits)
198     Если (!FGenericPlatformMisc::CheckFeatureBit_X86(FeatureBits))
200       Возвращает false
203   Иначе
205     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "NNERuntimeIREE is going to ignore unknown x86 feature %ls.", *Feature)
208 Возвращает true
```

<a id="sym-278163"></a>

## UE::NNERuntimeIREE::Private::DoX86FeaturesMatch

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 211 · function

```
bool UE::NNERuntimeIREE::Private::DoX86FeaturesMatch(const TArray<FString> & InFeatures)
```

Возвращает результат InFeatures.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает InFeatures.IsEmpty()
```

<a id="sym-278164"></a>

## UNNERuntimeIREECpu::Init

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 222 · function

```
void UNNERuntimeIREECpu::Init(TSharedRef<UE::NNERuntimeIREE::Private::FEnvironment> InEnvironment)
```

Выполняет присваивание Environment из InEnvironment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в Environment значение InEnvironment
```

<a id="sym-278165"></a>

## UNNERuntimeIREECpu::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 227 · function

```
FString UNNERuntimeIREECpu::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeIREECpu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает TEXT("NNERuntimeIREECpu")
```

<a id="sym-278166"></a>

## UNNERuntimeIREECpu::CanCreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 232 · function

```
UNNERuntimeIREECpu::ECanCreateModelDataStatus UNNERuntimeIREECpu::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 232–246

```
234 Ветка препроцессора — #if WITH_EDITOR
236   Если ((TArray<uint8>::SizeType)FileData.Num() != FileData.Num())
238     Возвращает ECanCreateModelDataStatus::Fail
242   Возвращает (FileType.Compare(TEXT("mlir"), ESearchCase::IgnoreCase) == 0 || FileType.Compare(TEXT("onnx"), ESearchCase::IgnoreCase) == 0) ? ECanCreateModelDataStatus::Ok : ECanCreateModelDataStatus::FailFileIdNotSupported
243   Ветка препроцессора — #else
244     Возвращает ECanCreateModelDataStatus::Fail
```

<a id="sym-278167"></a>

## UNNERuntimeIREECpu::CreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 248 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeIREECpu::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 248–393

```
250 Вызывает SCOPED_NAMED_EVENT_TEXT("UNNERuntimeIREECpu::CreateModelData", FColor::Magenta)
252 Ветка препроцессора — #if WITH_EDITOR
253   Объявляет — using namespace UE::NNERuntimeIREE;
254   Объявляет — using namespace UE::NNERuntimeIREE::Private;
255   Объявляет — using namespace UE::NNERuntimeIREE::CPU::Private;
257   Объявляет — const FString TargetPlatformName = GetTargetPlatformName(TargetPlatform);
258   Если (CanCreateModelData(FileType, FileData, AdditionalFileData, FileId, TargetPlatform) != ECanCreateModelDataStatus::Ok)
260     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu cannot create the model data with id %ls (Filetype: %ls) for platform %ls", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType, *TargetPlatformName)
261     Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
264   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
266   Объявляет — const bool bIsCooking = TargetPlatform != nullptr;
268   Объявляет — const FString FileIdString = FileId.ToString(EGuidFormats::Digits).ToLower();
269   Объявляет — const FString IntermediateDirFullPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), GetIntermediateModelDirPath(TargetPlatformName, GetRuntimeName(), FileIdString)));
270   Объявляет — const FString SharedLibraryDirFullPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), GetSharedLibDirPath(TargetPlatformName, GetRuntimeName(), FileIdString)));
272   Объявляет — FString IREEModelDataFilePath = FPaths::Combine(IntermediateDirFullPath, FileIdString) + ".ireemodeldata";
274   Объявляет — UNNERuntimeIREECpuSettings* Settings = CreateDefaultRuntimeSettingsCPU();
275   Если (UNNEModelData::DeserializeRuntimeSettings(AdditionalFileData, *Settings) != UNNEModelData::EDeserializeRuntimeSettings::Success)
277     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to deserialize runtime settings")
278     Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
281   Объявляет — TUniquePtr<UE::NNERuntimeIREE::CPU::FCompiler> Compiler = UE::NNERuntimeIREE::CPU::FCompiler::Make(TargetPlatformName, Settings->CompilerSettings);
282   Если (!Compiler.IsValid())
284     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to create a compiler to compile for platform %ls", *TargetPlatformName)
285     Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
287   Объявляет — TArray64<uint8> ResultData;
288   Объявляет — FModelData IREEModelData{};
290   Объявляет — bool bNeedCompileMlir = true;
291   Если (PlatformFile.FileExists(*IREEModelDataFilePath) && FFileHelper::LoadFileToArray(ResultData, *IREEModelDataFilePath))
293     Вызывает SCOPED_NAMED_EVENT_TEXT("Validate", FColor::Magenta)
295     Если (FModelData::IsSameGuidAndVersion(ResultData, GUID, Version) && IREEModelData.Load(ResultData))
297       Вызывает check(FileIdString.Equals(IREEModelData.FileId.ToString(EGuidFormats::Digits).ToLower()))
299       Записывает в bNeedCompileMlir значение Compiler->GetHash() != IREEModelData.CompilerHash
300       Цикл — for (int32 i = 0; i < IREEModelData.CompilerResult.ArchitectureInfos.Num(); i++)
302         Объявляет — const FNNERuntimeIREEArchitectureInfoCPU& Info = IREEModelData.CompilerResult.ArchitectureInfos[i];
303         Объявляет — const FString SharedLibrarySubDirFullPath = FPaths::Combine(SharedLibraryDirFullPath, Info.RelativeDirPath);
305         Объявляет — const FString SharedLibraryFilePath = FPaths::Combine(SharedLibrarySubDirFullPath, Info.SharedLibraryFileName);
306         Объявляет — const FString VmfbFilePath = FPaths::Combine(SharedLibrarySubDirFullPath, Info.VmfbFileName);
308         Обновляет bNeedCompileMlir операцией |= с !PlatformFile.FileExists(*SharedLibraryFilePath)
309         Обновляет bNeedCompileMlir операцией |= с !PlatformFile.FileExists(*VmfbFilePath)
314   Если (bNeedCompileMlir || bIsCooking)
316     Вызывает SCOPED_NAMED_EVENT_TEXT("Compile", FColor::Magenta)
318     Вызывает PlatformFile.DeleteDirectoryRecursively(*IntermediateDirFullPath)
319     Вызывает PlatformFile.CreateDirectoryTree(*IntermediateDirFullPath)
321     Объявляет — TArray64<uint8> ImporterOutputData;
322     Если (FileType.Compare(TEXT("onnx"), ESearchCase::IgnoreCase) == 0)
324       Если (!Compiler->ImportOnnx(FileData, FileIdString, IntermediateDirFullPath, ImporterOutputData))
326         Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to import ONNX model %ls", *FileIdString)
327         Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
329       Записывает в FileData значение ImporterOutputData
334     Если (!Compiler->CompileMlir(FileData, FileIdString, IntermediateDirFullPath, IREEModelData.CompilerResult))
336       Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to compile model %ls", *FileIdString)
337       Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
340     Записывает в IREEModelData.GUID значение UNNERuntimeIREECpu::GUID
341     Записывает в IREEModelData.Version значение UNNERuntimeIREECpu::Version
342     Записывает в IREEModelData.FileId значение FileId
343     Записывает в IREEModelData.CompilerHash значение Compiler->GetHash()
344     Если (AdditionalFileData.Contains("IREEModuleMetaData") && !AdditionalFileData["IREEModuleMetaData"].IsEmpty())
346       Объявляет — FMemoryReaderView Reader(AdditionalFileData["IREEModuleMetaData"], /*bIsPersitent =*/ true);
347       Вызывает IREEModelData.ModuleMetaData.Serialize(Reader)
349     Иначе
351       Если (!IREEModelData.ModuleMetaData.ParseFromBuffer(FileData))
353         Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to parse meta data %ls", *FileIdString)
354         Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
358     Если (!IREEModelData.Store(ResultData) || !FFileHelper::SaveArrayToFile(ResultData, *IREEModelDataFilePath))
360       Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to write model data to disk %ls", *IREEModelDataFilePath)
361       Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
366   Если (bIsCooking)
369     Объявляет — FString StagingDirFullPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), GetPackagedModelDirPath(TargetPlatformName, GetRuntimeName(), FileIdString)));
370     Цикл — for (int32 i = 0; i < IREEModelData.CompilerResult.ArchitectureInfos.Num(); i++)
372       Вызывает SCOPED_NAMED_EVENT_TEXT("Copy", FColor::Magenta)
374       Объявляет — const FNNERuntimeIREEArchitectureInfoCPU& Info = IREEModelData.CompilerResult.ArchitectureInfos[i];
375       Объявляет — const FString SharedLibrarySubDirFullPath = FPaths::Combine(SharedLibraryDirFullPath, Info.RelativeDirPath);
376       Объявляет — const FString StagingSubDirFullPath = FPaths::Combine(StagingDirFullPath, Info.RelativeDirPath);
378       Объявляет — const FString SharedLibraryFilePathSrc = FPaths::Combine(SharedLibrarySubDirFullPath, Info.SharedLibraryFileName);
379       Объявляет — const FString VmfbFilePathSrc = FPaths::Combine(SharedLibrarySubDirFullPath, Info.VmfbFileName);
381       Объявляет — const FString SharedLibraryFilePathDest = FPaths::Combine(StagingSubDirFullPath, Info.SharedLibraryFileName);
382       Объявляет — const FString VmfbFilePathDest = FPaths::Combine(StagingSubDirFullPath, Info.VmfbFileName);
384       Вызывает IFileManager::Get().Copy(*SharedLibraryFilePathDest, *SharedLibraryFilePathSrc)
385       Вызывает IFileManager::Get().Copy(*VmfbFilePathDest, *VmfbFilePathSrc)
389   Возвращает MakeShared<UE::NNE::FSharedModelData>(MakeSharedBufferFromArray(MoveTemp(ResultData)), 0)
390   Ветка препроцессора — #else
391     Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
```

<a id="sym-278168"></a>

## UNNERuntimeIREECpu::CreateDefaultRuntimeSettings

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 395 · function

```
UObject * UNNERuntimeIREECpu::CreateDefaultRuntimeSettings() const
```

Возвращает результат UE::NNERuntimeIREE::Private::CreateDefaultRuntimeSettingsCPU без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает UE::NNERuntimeIREE::Private::CreateDefaultRuntimeSettingsCPU()
```

<a id="sym-278169"></a>

## UNNERuntimeIREECpu::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 400 · function

```
FString UNNERuntimeIREECpu::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 400–405

```
403 Объявляет — FString PlatformName = UE::NNERuntimeIREE::Private::GetTargetPlatformName(TargetPlatform);
404 Возвращает UE::NNERuntimeIREE::Private::GetModelDataIdentifier(GetRuntimeName(), UNNERuntimeIREECpu::GUID, UNNERuntimeIREECpu::Version, FileId.ToString(EGuidFormats::Digits), PlatformName, "")
```

<a id="sym-278170"></a>

## UNNERuntimeIREECpu::CanCreateModelCPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 407 · function

```
UNNERuntimeIREECpu::ECanCreateModelCPUStatus UNNERuntimeIREECpu::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 407–425

```
409 Вызывает check(ModelData != nullptr)
411 Объявляет — using namespace UE::NNERuntimeIREE::CPU::Private;
413 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
414 Если (!SharedData.IsValid())
416   Возвращает ECanCreateModelCPUStatus::Fail
419 Если (!FModelData::IsSameGuidAndVersion(SharedData->GetView(), UNNERuntimeIREECpu::GUID, UNNERuntimeIREECpu::Version))
421   Возвращает ECanCreateModelCPUStatus::Fail
424 Возвращает ECanCreateModelCPUStatus::Ok
```

<a id="sym-278171"></a>

## UNNERuntimeIREECpu::CreateModelCPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 427 · function

```
TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeIREECpu::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 427–484

```
429 Вызывает check(ModelData != nullptr)
431 Объявляет — using namespace UE::NNERuntimeIREE;
432 Объявляет — using namespace UE::NNERuntimeIREE::Private;
433 Объявляет — using namespace UE::NNERuntimeIREE::CPU::Private;
435 Если (CanCreateModelCPU(ModelData) != ECanCreateModelCPUStatus::Ok)
437   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu cannot create a model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
438   Возвращает TSharedPtr<UE::NNE::IModelCPU>()
441 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
442 Вызывает check(SharedData.IsValid())
444 Объявляет — FModelData IREEModelData{};
445 Если (!IREEModelData.Load(SharedData->GetView()))
447   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to load model data %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
448   Возвращает TSharedPtr<UE::NNE::IModelCPU>()
451 Объявляет — int32 TargetIndex = -1;
452 Цикл — for (int32 i = 0; i < IREEModelData.CompilerResult.ArchitectureInfos.Num(); i++)
454   Объявляет — bool bMatches = true;
455   Обновляет bMatches операцией &= с DoesArchitectureMatch(IREEModelData.CompilerResult.ArchitectureInfos[i].Architecture)
456   Обновляет bMatches операцией &= с DoX86FeaturesMatch(IREEModelData.CompilerResult.ArchitectureInfos[i].X86Features)
458   Если (bMatches)
460     Записывает в TargetIndex значение i
461     Выходит из ближайшего цикла или switch — break;
464 Если (TargetIndex < 0)
466   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to find a matching target for the current hardware")
467   Возвращает TSharedPtr<UE::NNE::IModelCPU>()
470 Объявляет — const FNNERuntimeIREEArchitectureInfoCPU& ArchitectureInfo = IREEModelData.CompilerResult.ArchitectureInfos[TargetIndex];
471 Объявляет — const FString FileIdString = IREEModelData.FileId.ToString(EGuidFormats::Digits).ToLower();
472 Объявляет — const FString SharedLibraryDirFullPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), GetSharedLibDirPath(UGameplayStatics::GetPlatformName(), GetRuntimeName(), FileIdString)));
473 Объявляет — const FString SharedLibrarySubDirFullPath = FPaths::Combine(SharedLibraryDirFullPath, ArchitectureInfo.RelativeDirPath);
475 Объявляет — TSharedPtr<UE::NNE::IModelCPU> Model = UE::NNERuntimeIREE::CPU::FModel::Make(*Environment, SharedLibrarySubDirFullPath, ArchitectureInfo.SharedLibraryFileName, ArchitectureInfo.VmfbFileName, ArchitectureInfo.SharedLibraryEntryPointName, IREEModelData.ModuleMetaData);
476 Если (!Model.IsValid())
478   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not initialize the model created from model data with id %ls", *FileIdString)
479   Возвращает TSharedPtr<UE::NNE::IModelCPU>()
481 Вызывает UE_LOGF(LogNNERuntimeIREE, Display, "UNNERuntimeIREECpu successfully loaded target %ls", *ArchitectureInfo.RelativeDirPath)
483 Возвращает Model
```

<a id="sym-278172"></a>

## UNNERuntimeIREEGpu::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 486 · function

```
FString UNNERuntimeIREEGpu::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает TEXT("")
```

<a id="sym-278173"></a>

## UNNERuntimeIREEGpu::CanCreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 491 · function

```
UNNERuntimeIREEGpu::ECanCreateModelDataStatus UNNERuntimeIREEGpu::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 491–504

```
493 Ветка препроцессора — #if WITH_EDITOR
495   Если ((TArray<uint8>::SizeType)FileData.Num() != FileData.Num())
497     Возвращает ECanCreateModelDataStatus::Fail
500   Возвращает FileType.Compare(TEXT("mlir"), ESearchCase::IgnoreCase) == 0 ? ECanCreateModelDataStatus::Ok : ECanCreateModelDataStatus::FailFileIdNotSupported
501   Ветка препроцессора — #else
502     Возвращает ECanCreateModelDataStatus::Fail
```

<a id="sym-278174"></a>

## UNNERuntimeIREEGpu::CreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 506 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeIREEGpu::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 506–509

```
508 Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
```

<a id="sym-278175"></a>

## UNNERuntimeIREEGpu::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 511 · function

```
FString UNNERuntimeIREEGpu::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 511–515

```
513 Объявляет — FString PlatformName = UE::NNERuntimeIREE::Private::GetTargetPlatformName(TargetPlatform);
514 Возвращает UE::NNERuntimeIREE::Private::GetModelDataIdentifier(GetRuntimeName(), GetGUID(), UNNERuntimeIREEGpu::GetVersion(), FileId.ToString(EGuidFormats::Digits), PlatformName, "")
```

<a id="sym-278176"></a>

## UNNERuntimeIREEGpu::CanCreateModelGPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 517 · function

```
UNNERuntimeIREEGpu::ECanCreateModelGPUStatus UNNERuntimeIREEGpu::CanCreateModelGPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 517–541

```
519 Вызывает check(ModelData != nullptr)
521 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
522 Если (!SharedData.IsValid())
524   Возвращает ECanCreateModelGPUStatus::Fail
527 Объявляет — TConstArrayView<uint8> SharedDataView = SharedData->GetView();
528 Объявляет — FGuid Guid = GetGUID();
529 Объявляет — int32 Version = GetVersion();
530 Объявляет — int32 GuidSize = sizeof(Guid);
531 Объявляет — int32 VersionSize = sizeof(Version);
532 Если (SharedDataView.Num() <= GuidSize + VersionSize)
534   Возвращает ECanCreateModelGPUStatus::Fail
537 Объявляет — bool bResult = FGenericPlatformMemory::Memcmp(&(SharedDataView[0]), &(Guid), GuidSize) == 0;
538 Обновляет bResult операцией &= с FGenericPlatformMemory::Memcmp(&(SharedDataView[GuidSize]), &(Version), VersionSize) == 0
540 Возвращает bResult ? ECanCreateModelGPUStatus::Ok : ECanCreateModelGPUStatus::Fail
```

<a id="sym-278177"></a>

## UNNERuntimeIREEGpu::CreateModelGPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 543 · function

```
TSharedPtr<UE::NNE::IModelGPU> UNNERuntimeIREEGpu::CreateModelGPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 543–559

```
545 Вызывает check(ModelData != nullptr)
547 Если (CanCreateModelGPU(ModelData) != ECanCreateModelGPUStatus::Ok)
549   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREEGpu cannot create a model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
550   Возвращает TSharedPtr<UE::NNE::IModelGPU>()
553 Вызывает check(ModelData->GetModelData(GetRuntimeName()).IsValid())
555 Объявляет — UE::NNE::IModelGPU* IModel = nullptr;
556 Объявляет — TConstArrayView<uint8> SharedDataView = ModelData->GetModelData(GetRuntimeName())->GetView();
558 Возвращает TSharedPtr<UE::NNE::IModelGPU>(IModel)
```

<a id="sym-278178"></a>

## UNNERuntimeIREEGpu::IsAvailable

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 561 · function

```
bool UNNERuntimeIREEGpu::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 561–564

```
563 Возвращает false
```

<a id="sym-278179"></a>

## UNNERuntimeIREEGpu::GetGUID

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 566 · function

```
FGuid UNNERuntimeIREEGpu::GetGUID() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает FGuid()
```

<a id="sym-278180"></a>

## UNNERuntimeIREEGpu::GetVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 571 · function

```
int32 UNNERuntimeIREEGpu::GetVersion() const
```

AST · строки 571–574

```
573 Возвращает 0
```

<a id="sym-278181"></a>

## UNNERuntimeIREECuda::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 579 · function

```
FString UNNERuntimeIREECuda::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeIREECuda". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает TEXT("NNERuntimeIREECuda")
```

<a id="sym-278182"></a>

## UNNERuntimeIREECuda::IsAvailable

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 584 · function

```
bool UNNERuntimeIREECuda::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 584–587

```
586 Возвращает false
```

<a id="sym-278183"></a>

## UNNERuntimeIREECuda::GetGUID

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 589 · function

```
FGuid UNNERuntimeIREECuda::GetGUID() const
```

AST · строки 589–592

```
591 Возвращает GUID
```

<a id="sym-278184"></a>

## UNNERuntimeIREECuda::GetVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 594 · function

```
int32 UNNERuntimeIREECuda::GetVersion() const
```

AST · строки 594–597

```
596 Возвращает Version
```

<a id="sym-278185"></a>

## UNNERuntimeIREEVulkan::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 602 · function

```
FString UNNERuntimeIREEVulkan::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeIREEVulkan". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–605

```
604 Возвращает TEXT("NNERuntimeIREEVulkan")
```

<a id="sym-278186"></a>

## UNNERuntimeIREEVulkan::IsAvailable

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 607 · function

```
bool UNNERuntimeIREEVulkan::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 607–610

```
609 Возвращает false
```

<a id="sym-278187"></a>

## UNNERuntimeIREEVulkan::GetGUID

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 612 · function

```
FGuid UNNERuntimeIREEVulkan::GetGUID() const
```

AST · строки 612–615

```
614 Возвращает GUID
```

<a id="sym-278188"></a>

## UNNERuntimeIREEVulkan::GetVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 617 · function

```
int32 UNNERuntimeIREEVulkan::GetVersion() const
```

AST · строки 617–620

```
619 Возвращает Version
```

<a id="sym-278189"></a>

## UNNERuntimeIREERdg::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 627 · function

```
FString UNNERuntimeIREERdg::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeIREERdg". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–630

```
629 Возвращает TEXT("NNERuntimeIREERdg")
```

<a id="sym-278190"></a>

## UNNERuntimeIREERdg::CanCreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 632 · function

```
UNNERuntimeIREERdg::ECanCreateModelDataStatus UNNERuntimeIREERdg::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 632–645

```
634 Ветка препроцессора — #if WITH_EDITOR
636   Если ((TArray<uint8>::SizeType)FileData.Num() != FileData.Num())
638     Возвращает ECanCreateModelDataStatus::Fail
641   Возвращает (FileType.Compare(TEXT("mlir"), ESearchCase::IgnoreCase) == 0 || FileType.Compare(TEXT("onnx"), ESearchCase::IgnoreCase) == 0) ? ECanCreateModelDataStatus::Ok : ECanCreateModelDataStatus::FailFileIdNotSupported
642   Ветка препроцессора — #else
643     Возвращает ECanCreateModelDataStatus::Fail
```

<a id="sym-278191"></a>

## UNNERuntimeIREERdg::CreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 647 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeIREERdg::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 647–775

```
649 Вызывает SCOPED_NAMED_EVENT_TEXT("UNNERuntimeIREERdg::CreateModelData", FColor::Magenta)
651 Ветка препроцессора — #if WITH_EDITOR
652   Объявляет — using namespace UE::NNERuntimeIREE;
653   Объявляет — using namespace UE::NNERuntimeIREE::Private;
654   Объявляет — using namespace UE::NNERuntimeIREE::RDG::Private;
656   Объявляет — const FString TargetPlatformName = GetTargetPlatformName(TargetPlatform);
657   Если (CanCreateModelData(FileType, FileData, AdditionalFileData, FileId, TargetPlatform) != ECanCreateModelDataStatus::Ok)
659     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg cannot create the model data with id %ls (Filetype: %ls) for platform %ls", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType, *TargetPlatformName)
660     Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
663   Объявляет — const TArray<EShaderPlatform> ShaderPlatforms = GetShaderPlatforms(TargetPlatform);
665   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
667   Объявляет — const bool bIsCooking = TargetPlatform != nullptr;
668   Объявляет — const FString RuntimeSubdir = GetRuntimeSubdir(bIsCooking);
670   Объявляет — const FString FileIdString = FileId.ToString(EGuidFormats::Digits).ToLower();
671   Объявляет — const FString IntermediateDirFullPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), GetIntermediateModelDirPath(TargetPlatformName, GetRuntimeName(), FileIdString), RuntimeSubdir));
672   Объявляет — const FString SharedLibraryDirFullPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), GetSharedLibDirPath(TargetPlatformName, GetRuntimeName(), FileIdString), RuntimeSubdir));
674   Объявляет — FString IREEModelDataFilePath = FPaths::Combine(IntermediateDirFullPath, FileIdString) + ".ireemodeldata";
676   Объявляет — TUniquePtr<UE::IREE::Compiler::RDG::FCompiler> Compiler = UE::IREE::Compiler::RDG::FCompiler::Make(TargetPlatform);
677   Если (!Compiler.IsValid())
679     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to create a compiler to compile for platform %ls", *TargetPlatformName)
680     Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
683   Объявляет — bool bNeedCompileMlir = true;
684   Если (PlatformFile.FileExists(*IREEModelDataFilePath))
686     Вызывает SCOPED_NAMED_EVENT_TEXT("Validate", FColor::Magenta)
688     Объявляет — FModelDataHeader Header{};
689     Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*IREEModelDataFilePath));
690     Если (FileReader && FModelData::ReadHeaderAndIsSameGuidAndVersion(*FileReader, GUID, Version, Header))
692       Вызывает check(FileIdString.Equals(Header.FileId.ToString(EGuidFormats::Digits).ToLower()))
694       Записывает в bNeedCompileMlir значение Compiler->GetHash() != Header.CompilerHash
695       Перебор — for (EShaderPlatform ShaderPlatform : ShaderPlatforms)
697         Объявляет — const FString ShaderPlatformName = LexToString(ShaderPlatform);
699         Обновляет bNeedCompileMlir операцией |= с Header.ShaderPlatforms.Find(ShaderPlatformName) == INDEX_NONE
704   Объявляет — TArray64<uint8> ResultData;
705   Если (bNeedCompileMlir || bIsCooking)
707     Вызывает SCOPED_NAMED_EVENT_TEXT("Compile", FColor::Magenta)
709     Вызывает PlatformFile.DeleteDirectoryRecursively(*IntermediateDirFullPath)
710     Вызывает PlatformFile.CreateDirectoryTree(*IntermediateDirFullPath)
712     Объявляет — TArray64<uint8> ImporterOutputData;
713     Если (FileType.Compare(TEXT("onnx"), ESearchCase::IgnoreCase) == 0)
715       Если (!Compiler->ImportOnnx(FileData, FileIdString, IntermediateDirFullPath, ImporterOutputData))
717         Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to import ONNX model %ls", *FileIdString)
718         Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
720       Записывает в FileData значение ImporterOutputData
725     Объявляет — FModelData IREEModelData{};
726     Если (!Compiler->CompileMlir(FileData, FileIdString, IntermediateDirFullPath, ShaderPlatforms, IREEModelData.CompilerResult))
728       Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to compile model %ls", *FileIdString)
729       Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
732     Записывает в IREEModelData.Header.GUID значение UNNERuntimeIREERdg::GUID
733     Записывает в IREEModelData.Header.Version значение UNNERuntimeIREERdg::Version
734     Записывает в IREEModelData.Header.FileId значение FileId
735     Записывает в IREEModelData.Header.CompilerHash значение Compiler->GetHash()
736     Перебор — for (EShaderPlatform ShaderPlatform : ShaderPlatforms)
738       Объявляет — const FString ShaderPlatformName = LexToString(ShaderPlatform);
740       Вызывает IREEModelData.Header.ShaderPlatforms.Add(ShaderPlatformName)
742     Если (AdditionalFileData.Contains("IREEModuleMetaData") && !AdditionalFileData["IREEModuleMetaData"].IsEmpty())
744       Объявляет — FMemoryReaderView Reader(AdditionalFileData["IREEModuleMetaData"]);
745       Вызывает IREEModelData.ModuleMetaData.Serialize(Reader)
747     Иначе
749       Если (!IREEModelData.ModuleMetaData.ParseFromBuffer(FileData))
751         Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to parse meta data %ls", *FileIdString)
752         Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
756     Если (!IREEModelData.Store(ResultData) || !FFileHelper::SaveArrayToFile(ResultData, *IREEModelDataFilePath))
758       Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to write model data to disk %ls", *IREEModelDataFilePath)
759       Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
762   Иначе
764     Если (!FFileHelper::LoadFileToArray(ResultData, *IREEModelDataFilePath))
766       Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to read model data from disk %ls", *IREEModelDataFilePath)
767       Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
771   Возвращает MakeShared<UE::NNE::FSharedModelData>(MakeSharedBufferFromArray(MoveTemp(ResultData)), 0)
772   Ветка препроцессора — #else
773     Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
```

<a id="sym-278192"></a>

## UNNERuntimeIREERdg::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 777 · function

```
FString UNNERuntimeIREERdg::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 777–781

```
779 Объявляет — FString PlatformName = UE::NNERuntimeIREE::Private::GetTargetPlatformName(TargetPlatform);
780 Возвращает UE::NNERuntimeIREE::Private::GetModelDataIdentifier(GetRuntimeName(), UNNERuntimeIREERdg::GUID, UNNERuntimeIREERdg::Version, FileId.ToString(EGuidFormats::Digits), PlatformName, "")
```

<a id="sym-278193"></a>

## UNNERuntimeIREERdg::CanCreateModelRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 783 · function

```
UNNERuntimeIREERdg::ECanCreateModelRDGStatus UNNERuntimeIREERdg::CanCreateModelRDG(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 783–809

```
785 Вызывает check(ModelData != nullptr)
787 Объявляет — using namespace UE::NNERuntimeIREE::RDG::Private;
789 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
790 Если (!SharedData.IsValid())
792   Возвращает ECanCreateModelRDGStatus::Fail
795 Объявляет — FModelDataHeader Header{};
796 Объявляет — FMemoryReaderView Reader(SharedData->GetView(), /*bIsPersitent =*/ true);
797 Если (!FModelData::ReadHeaderAndIsSameGuidAndVersion(Reader, GUID, Version, Header))
799   Возвращает ECanCreateModelRDGStatus::Fail
802 Объявляет — const FString ShaderPlatformName = LexToString(GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]);
803 Если (Header.ShaderPlatforms.Find(ShaderPlatformName) == INDEX_NONE)
805   Возвращает ECanCreateModelRDGStatus::Fail
808 Возвращает ECanCreateModelRDGStatus::Ok
```

<a id="sym-278194"></a>

## UNNERuntimeIREERdg::CreateModelRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 811 · function

```
TSharedPtr<UE::NNE::IModelRDG> UNNERuntimeIREERdg::CreateModelRDG(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 811–874

```
813 Вызывает check(ModelData != nullptr)
815 Объявляет — using namespace UE::NNERuntimeIREE;
816 Объявляет — using namespace UE::NNERuntimeIREE::Private;
817 Объявляет — using namespace UE::NNERuntimeIREE::RDG::Private;
819 Если (CanCreateModelRDG(ModelData) != ECanCreateModelRDGStatus::Ok)
821   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg cannot create a model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
822   Возвращает TSharedPtr<UE::NNE::IModelRDG>()
825 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
826 Вызывает check(SharedData.IsValid())
828 Объявляет — FModelData IREEModelData{};
829 Если (!IREEModelData.Load(SharedData->GetView()))
831   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to load model data %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
832   Возвращает TSharedPtr<UE::NNE::IModelRDG>()
835 Объявляет — const FString ShaderPlatformName = LexToString(GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]);
836 Объявляет — const FIREECompilerRDGBuildTargetResult* BuildTargetResult = IREEModelData.CompilerResult.BuildTargetResults.FindByPredicate([ShaderPlatformName](const FIREECompilerRDGBuildTargetResult &Element) { return Element.ShaderPlatform == ShaderPlatformName; });
837 Если (!BuildTargetResult)
839   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to find a matching shader platform for \'%ls\'", *ShaderPlatformName)
840   Возвращает {}
843 Объявляет — TMap<FString, TConstArrayView<uint8>> ExecutableMap;
844 Перебор — for (const FIREECompilerRDGExecutableData& ExecutableData : BuildTargetResult->Executables)
846   Если (ExecutableData.Name.IsEmpty())
848     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to load executable map, key is empty")
849     Возвращает {}
852   Если (ExecutableData.Data.IsEmpty())
854     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg failed to load executable map, value for key %ls is empty", *ExecutableData.Name)
855     Возвращает {}
858   Вызывает ExecutableMap.Emplace(ExecutableData.Name, ExecutableData.Data)
861 Объявляет — const FString FileIdString = IREEModelData.Header.FileId.ToString(EGuidFormats::Digits).ToLower();
862 Объявляет — const FString RuntimeSubdir = GetRuntimeSubdir();
863 Объявляет — const FString SharedLibraryDirFullPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), GetSharedLibDirPath(UGameplayStatics::GetPlatformName(), GetRuntimeName(), FileIdString), RuntimeSubdir));
864 Объявляет — const FString SharedLibrarySubDirFullPath = FPaths::Combine(SharedLibraryDirFullPath, BuildTargetResult->ShaderPlatform);
866 Объявляет — TSharedPtr<UE::NNE::IModelRDG> Model = UE::NNERuntimeIREE::RDG::FModel::Make(SharedLibrarySubDirFullPath, BuildTargetResult->VmfbData, IREEModelData.ModuleMetaData, ExecutableMap);
867 Если (!Model.IsValid())
869   Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREERdg could not initialize the model created from model data with id %ls", *FileIdString)
870   Возвращает {}
873 Возвращает Model
```

<a id="sym-278195"></a>

## UNNERuntimeIREERdg::CreateModelRDG::__anona8bd03ca0102

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 836 · function

```
UNNERuntimeIREERdg::CreateModelRDG::__anona8bd03ca0102(const FIREECompilerRDGBuildTargetResult &Element)
```

Лямбда AST · строки 836–836

```
836 Захват лямбды — [ShaderPlatformName]
836 Возвращает Element.ShaderPlatform == ShaderPlatformName
```

<a id="sym-278196"></a>

## UNNERuntimeIREERdg::IsAvailable

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.cpp, строка 876 · function

```
bool UNNERuntimeIREERdg::IsAvailable() const
```

AST · строки 876–893

```
878 Ветка препроцессора — #if !WITH_EDITOR
879   Если (GMaxRHIFeatureLevel != ERHIFeatureLevel::SM6)
881     Вызывает UE_LOGF(LogNNERuntimeIREE, Log, "Minimum feature level required is SM6 for current RHI platform.")
882     Возвращает false
885   Если (!GRHIGlobals.SupportsNative16BitOps)
887     Вызывает UE_LOGF(LogNNERuntimeIREE, Log, "Current RHI platform doesn't support native 16-bit operations.")
888     Возвращает false
892 Возвращает true
```

<a id="sym-278197"></a>

## UNNERuntimeIREECpu::Init

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 32 · prototype

```
void UNNERuntimeIREECpu::Init(TSharedRef<UE::NNERuntimeIREE::Private::FEnvironment> InEnvironment)
```

[Разбор связанной реализации](symbols-0279.md#sym-278164)

<a id="sym-278198"></a>

## UNNERuntimeIREECpu::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 35 · prototype

```
FString UNNERuntimeIREECpu::GetRuntimeName() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278165)

Комментарий исходника

```
~ Begin INNERuntime Interface
```

<a id="sym-278199"></a>

## UNNERuntimeIREECpu::CanCreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 36 · prototype

```
ECanCreateModelDataStatus UNNERuntimeIREECpu::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278166)

<a id="sym-278200"></a>

## UNNERuntimeIREECpu::CreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 37 · prototype

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeIREECpu::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0279.md#sym-278167)

<a id="sym-278201"></a>

## UNNERuntimeIREECpu::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 38 · prototype

```
FString UNNERuntimeIREECpu::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278169)

<a id="sym-278202"></a>

## UNNERuntimeIREECpu::CreateDefaultRuntimeSettings

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 39 · prototype

```
UObject * UNNERuntimeIREECpu::CreateDefaultRuntimeSettings() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278168)

<a id="sym-278203"></a>

## UNNERuntimeIREECpu::CanCreateModelCPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 43 · prototype

```
ECanCreateModelCPUStatus UNNERuntimeIREECpu::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278170)

Комментарий исходника

```
~ Begin INNERuntimeCPU Interface
```

<a id="sym-278204"></a>

## UNNERuntimeIREECpu::CreateModelCPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 44 · prototype

```
TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeIREECpu::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0279.md#sym-278171)

<a id="sym-278205"></a>

## UNNERuntimeIREEGpu::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 73 · prototype

```
FString UNNERuntimeIREEGpu::GetRuntimeName() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278172)

Комментарий исходника

```
~ Begin INNERuntime Interface
```

<a id="sym-278206"></a>

## UNNERuntimeIREEGpu::CanCreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 74 · prototype

```
ECanCreateModelDataStatus UNNERuntimeIREEGpu::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278173)

<a id="sym-278207"></a>

## UNNERuntimeIREEGpu::CreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 75 · prototype

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeIREEGpu::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0279.md#sym-278174)

<a id="sym-278208"></a>

## UNNERuntimeIREEGpu::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 76 · prototype

```
FString UNNERuntimeIREEGpu::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278175)

<a id="sym-278209"></a>

## UNNERuntimeIREEGpu::CanCreateModelGPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 80 · prototype

```
ECanCreateModelGPUStatus UNNERuntimeIREEGpu::CanCreateModelGPU(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278176)

Комментарий исходника

```
~ Begin INNERuntimeGPU Interface
```

<a id="sym-278210"></a>

## UNNERuntimeIREEGpu::CreateModelGPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 81 · prototype

```
TSharedPtr<UE::NNE::IModelGPU> UNNERuntimeIREEGpu::CreateModelGPU(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0279.md#sym-278177)

<a id="sym-278211"></a>

## UNNERuntimeIREEGpu::IsAvailable

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 84 · prototype

```
bool UNNERuntimeIREEGpu::IsAvailable() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278178)

<a id="sym-278212"></a>

## UNNERuntimeIREEGpu::GetGUID

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 85 · prototype

```
FGuid UNNERuntimeIREEGpu::GetGUID() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278179)

<a id="sym-278213"></a>

## UNNERuntimeIREEGpu::GetVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 86 · prototype

```
int32 UNNERuntimeIREEGpu::GetVersion() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278180)

<a id="sym-278214"></a>

## UNNERuntimeIREECuda::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 113 · prototype

```
FString UNNERuntimeIREECuda::GetRuntimeName() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278181)

Комментарий исходника

```
~ Begin INNERuntime Interface
```

<a id="sym-278215"></a>

## UNNERuntimeIREECuda::IsAvailable

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 117 · prototype

```
bool UNNERuntimeIREECuda::IsAvailable() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278182)

Комментарий исходника

```
~ Begin UNNERuntimeIREEGpu Interface
```

<a id="sym-278216"></a>

## UNNERuntimeIREECuda::GetGUID

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 118 · prototype

```
FGuid UNNERuntimeIREECuda::GetGUID() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278183)

<a id="sym-278217"></a>

## UNNERuntimeIREECuda::GetVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 119 · prototype

```
int32 UNNERuntimeIREECuda::GetVersion() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278184)

<a id="sym-278218"></a>

## UNNERuntimeIREEVulkan::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 135 · prototype

```
FString UNNERuntimeIREEVulkan::GetRuntimeName() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278185)

Комментарий исходника

```
~ Begin INNERuntime Interface
```

<a id="sym-278219"></a>

## UNNERuntimeIREEVulkan::IsAvailable

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 139 · prototype

```
bool UNNERuntimeIREEVulkan::IsAvailable() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278186)

Комментарий исходника

```
~ Begin UNNERuntimeIREEGpu Interface
```

<a id="sym-278220"></a>

## UNNERuntimeIREEVulkan::GetGUID

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 140 · prototype

```
FGuid UNNERuntimeIREEVulkan::GetGUID() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278187)

<a id="sym-278221"></a>

## UNNERuntimeIREEVulkan::GetVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 141 · prototype

```
int32 UNNERuntimeIREEVulkan::GetVersion() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278188)

<a id="sym-278222"></a>

## UNNERuntimeIREERdg::GetRuntimeName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 157 · prototype

```
FString UNNERuntimeIREERdg::GetRuntimeName() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278189)

Комментарий исходника

```
~ Begin INNERuntime Interface
```

<a id="sym-278223"></a>

## UNNERuntimeIREERdg::CanCreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 158 · prototype

```
ECanCreateModelDataStatus UNNERuntimeIREERdg::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278190)

<a id="sym-278224"></a>

## UNNERuntimeIREERdg::CreateModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 159 · prototype

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeIREERdg::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0279.md#sym-278191)

<a id="sym-278225"></a>

## UNNERuntimeIREERdg::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 160 · prototype

```
FString UNNERuntimeIREERdg::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278192)

<a id="sym-278226"></a>

## UNNERuntimeIREERdg::CanCreateModelRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 164 · prototype

```
ECanCreateModelRDGStatus UNNERuntimeIREERdg::CanCreateModelRDG(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278193)

Комментарий исходника

```
~ Begin INNERuntimeRdg Interface
```

<a id="sym-278227"></a>

## UNNERuntimeIREERdg::CreateModelRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 165 · prototype

```
TSharedPtr<UE::NNE::IModelRDG> UNNERuntimeIREERdg::CreateModelRDG(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0279.md#sym-278194)

<a id="sym-278228"></a>

## UNNERuntimeIREERdg::IsAvailable

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREE.h, строка 168 · prototype

```
bool UNNERuntimeIREERdg::IsAvailable() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278196)

<a id="sym-278229"></a>

## UE::NNERuntimeIREE::CPU::Private::GetSharedLibraryEntryPointName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.cpp, строка 34 · function

```
FString UE::NNERuntimeIREE::CPU::Private::GetSharedLibraryEntryPointName(const FString & HeaderString)
```

AST · строки 34–49

```
36 Объявляет — FString SearchString = "iree_hal_executable_library_header_t**";
37 Объявляет — int32 Start = HeaderString.Find(SearchString);
38 Если (Start == INDEX_NONE)
40   Возвращает ""
42 Обновляет Start операцией += с SearchString.Len()
43 Объявляет — int32 End = HeaderString.Find("(", ESearchCase::CaseSensitive, ESearchDir::FromStart, Start);
44 Если (End <= Start)
46   Возвращает ""
48 Возвращает HeaderString.Mid(Start, End - Start).TrimStartAndEnd()
```

<a id="sym-278230"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::FCompiler

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.cpp, строка 52 · function

```
UE::NNERuntimeIREE::CPU::FCompiler::FCompiler(const FString & InImporterCommand,const FString & InImporterArguments,const FString & InCompilerCommand,const FString & InLinkerCommand,const FString & InSharedLibExt,TConstArrayView<FBuildTarget> InBuildTargets,const FMD5Hash & InHash)
```

AST · строки 52–56

```
53 Инициализирует — : ImporterCommand(InImporterCommand), ImporterArguments(InImporterArguments), CompilerCommand(InCompilerCommand), LinkerCommand(InLinkerCommand), SharedLibExt(InSharedLibExt), BuildTargets(InBuildTargets), Hash(InHash)
54 Пустое тело функции.
```

<a id="sym-278231"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.cpp, строка 58 · function

```
TUniquePtr<FCompiler> UE::NNERuntimeIREE::CPU::FCompiler::Make(const FString & InTargetPlatformName,const FNNERuntimeIREECpuCompilerSettings & CompilerSettings)
```

AST · строки 58–240

```
60 Вызывает SCOPED_NAMED_EVENT_TEXT("FCompiler::Make", FColor::Magenta)
62 Объявляет — using namespace Private;
64 Объявляет — FString PluginDir = FPaths::ConvertRelativePathToFull(*IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetBaseDir());
65 Объявляет — FString BuildConfigFileName = FString("IREE_") + UGameplayStatics::GetPlatformName() + "_To_" + InTargetPlatformName + ".json";
66 Объявляет — TArray<FString> BuildConfigFilePaths = { FPaths::Combine(FPaths::ConvertRelativePathToFull(*FPaths::ProjectConfigDir()), BuildConfigFileName), FPaths::Combine(PluginDir, "Config", BuildConfigFileName), FPaths::Combine(FPaths::ConvertRelativePathToFull(*FPaths::EngineDir()), "Platforms", InTargetPlatformName, "Plugins", UE_PLUGIN_NAME, "Config", BuildConfigFileName), FPaths::Combine(FPaths::ConvertRelativePathToFull(*FPaths::EngineDir()), "Platforms", InTargetPlatformName, "Plugins", "Experimental", UE_PLUGIN_NAME, "Config", BuildConfigFileName) };
74 Объявляет — FString ImporterCommand;
75 Объявляет — FString ImporterArguments;
76 Объявляет — FString CompilerCommand;
77 Объявляет — FString LinkerCommand;
78 Объявляет — FString SharedLibExt;
79 Объявляет — TArray<FBuildTarget> BuildTargets;
80 Объявляет — FMD5Hash Hash;
81 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
82 Перебор — for (FString BuildConfigFilePath : BuildConfigFilePaths)
84   Если (PlatformFile.FileExists(*BuildConfigFilePath))
86     Объявляет — FString BuildConfigFileString;
87     Если (FFileHelper::LoadFileToString(BuildConfigFileString, *BuildConfigFilePath))
89       Объявляет — FBuildConfig BuildConfig;
90       Если (BuildConfig.FromJson(BuildConfigFileString))
92         Если (BuildConfig.BuildTargets.IsEmpty())
94           Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not find targets in %ls", *BuildConfigFilePath)
95           Переходит к следующей итерации — continue;
98         Объявляет — FString TmpImporterCommand;
99         Цикл — for (int32 i = 0; i < BuildConfig.ImporterCommand.Num(); i++)
101           Если (IREEUtils::ResolveEnvironmentVariables(BuildConfig.ImporterCommand[i]))
103             Вызывает BuildConfig.ImporterCommand[i].ReplaceInline(*FString("${PLUGIN_DIR}"), *PluginDir)
104             Вызывает BuildConfig.ImporterCommand[i].ReplaceInline(*FString("${PROJECT_DIR}"), *FPaths::ProjectDir())
105             Если (PlatformFile.FileExists(*BuildConfig.ImporterCommand[i]))
107               Записывает в TmpImporterCommand значение BuildConfig.ImporterCommand[i]
108               Выходит из ближайшего цикла или switch — break;
111           Иначе
113             Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not replace environment variables in %ls", *BuildConfig.ImporterCommand[i])
116         Если (TmpImporterCommand.IsEmpty())
118           Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not find the importer executable in %ls", *BuildConfigFilePath)
119           Переходит к следующей итерации — continue;
122         Объявляет — FString TmpCompilerCommand;
123         Цикл — for (int32 i = 0; i < BuildConfig.CompilerCommand.Num(); i++)
125           Если (IREEUtils::ResolveEnvironmentVariables(BuildConfig.CompilerCommand[i]))
127             Вызывает BuildConfig.CompilerCommand[i].ReplaceInline(*FString("${PLUGIN_DIR}"), *PluginDir)
128             Вызывает BuildConfig.CompilerCommand[i].ReplaceInline(*FString("${PROJECT_DIR}"), *FPaths::ProjectDir())
129             Если (PlatformFile.FileExists(*BuildConfig.CompilerCommand[i]))
131               Записывает в TmpCompilerCommand значение BuildConfig.CompilerCommand[i]
132               Выходит из ближайшего цикла или switch — break;
135           Иначе
137             Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not replace environment variables in %ls", *BuildConfig.CompilerCommand[i])
140         Если (TmpCompilerCommand.IsEmpty())
142           Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not find the compiler executable in %ls", *BuildConfigFilePath)
143           Переходит к следующей итерации — continue;
146         Объявляет — FString TmpLinkerCommand;
147         Цикл — for (int32 i = 0; i < BuildConfig.LinkerCommand.Num(); i++)
149           Если (IREEUtils::ResolveEnvironmentVariables(BuildConfig.LinkerCommand[i]))
151             Вызывает BuildConfig.LinkerCommand[i].ReplaceInline(*FString("${PLUGIN_DIR}"), *PluginDir)
152             Вызывает BuildConfig.LinkerCommand[i].ReplaceInline(*FString("${PROJECT_DIR}"), *FPaths::ProjectDir())
153             Если (PlatformFile.FileExists(*BuildConfig.LinkerCommand[i]))
155               Записывает в TmpLinkerCommand значение BuildConfig.LinkerCommand[i]
156               Выходит из ближайшего цикла или switch — break;
159           Иначе
161             Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not replace environment variables in %ls", *BuildConfig.LinkerCommand[i])
164         Если (TmpLinkerCommand.IsEmpty())
166           Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not find the linker executable in %ls", *BuildConfigFilePath)
167           Переходит к следующей итерации — continue;
170         Объявляет — TArray<FBuildTarget> TmpBuildTargets = BuildConfig.BuildTargets;
171         Объявляет — FString SettingsToHash;
172         Перебор — for (FBuildTarget& Target : TmpBuildTargets)
174           Перебор — for (const FNNERuntimeIREECpuCompilerFlags& FlagSettings: CompilerSettings.CompilerFlags)
176             Если (!FlagSettings.Platform.IsEmpty() && FlagSettings.Platform.Compare(InTargetPlatformName, ESearchCase::IgnoreCase) != 0)
178               Переходит к следующей итерации — continue;
181             Если (!FlagSettings.Target.IsEmpty() && FlagSettings.Target.Compare(Target.Name, ESearchCase::IgnoreCase) != 0)
183               Переходит к следующей итерации — continue;
186             Вызывает Target.CompilerArguments.AppendChar(' ')
187             Вызывает Target.CompilerArguments.Append(FlagSettings.Flags)
189             Вызывает UE_LOGF(LogNNERuntimeIREE, Verbose, "Updated IREE compiler flags for %ls on %ls: %ls", *Target.Name, *InTargetPlatformName, *Target.CompilerArguments)
191             Вызывает SettingsToHash.Append(FlagSettings.Platform) .AppendChar('|') .Append(FlagSettings.Target) .AppendChar('|') .Append(FlagSettings.Flags)
197             Выходит из ближайшего цикла или switch — break;
200           Вызывает SettingsToHash.AppendChar('\n')
203         Записывает в ImporterCommand значение TmpImporterCommand
204         Записывает в ImporterArguments значение BuildConfig.ImporterArguments
205         Записывает в CompilerCommand значение TmpCompilerCommand
206         Записывает в LinkerCommand значение TmpLinkerCommand
207         Записывает в SharedLibExt значение BuildConfig.SharedLibExt
208         Записывает в BuildTargets значение MoveTemp(TmpBuildTargets)
210         Объявляет — FMD5 HashBuilder{};
211         Объявляет — bool bHashSuccess = true;
212         Вызывает UE::IREEUtils::HashAppendString(HashBuilder, BuildConfigFileString)
213         Вызывает UE::IREEUtils::HashAppendString(HashBuilder, SettingsToHash)
214         Обновляет bHashSuccess операцией &= с UE::IREEUtils::HashAppendFileStat(HashBuilder, ImporterCommand)
215         Обновляет bHashSuccess операцией &= с UE::IREEUtils::HashAppendFileStat(HashBuilder, CompilerCommand)
216         Обновляет bHashSuccess операцией &= с UE::IREEUtils::HashAppendFileStat(HashBuilder, LinkerCommand)
217         Вызывает Hash.Set(HashBuilder)
218         Если (!bHashSuccess)
220           Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to create a valid compiler hash, while loading %ls", *BuildConfigFilePath)
222         Выходит из ближайшего цикла или switch — break;
224       Иначе
226         Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not parse build config file %ls", *BuildConfigFilePath)
229     Иначе
231       Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not read build config file %ls", *BuildConfigFilePath)
235 Если (CompilerCommand.IsEmpty() || LinkerCommand.IsEmpty() || BuildTargets.IsEmpty())
237   Возвращает TUniquePtr<FCompiler>()
239 Возвращает TUniquePtr<FCompiler>(new FCompiler(ImporterCommand, ImporterArguments, CompilerCommand, LinkerCommand, SharedLibExt, BuildTargets, Hash))
```

<a id="sym-278232"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::ImportOnnx

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.cpp, строка 242 · function

```
bool UE::NNERuntimeIREE::CPU::FCompiler::ImportOnnx(TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,TArray64<uint8> & OutMlirData)
```

Возвращает результат IREEUtils::ImportOnnx с аргументами ImporterCommand, ImporterArguments, InFileData, InModelName, InOutputDir, OutMlirData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает IREEUtils::ImportOnnx(ImporterCommand, ImporterArguments, InFileData, InModelName, InOutputDir, OutMlirData)
```

<a id="sym-278233"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::CompileMlir

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.cpp, строка 247 · function

```
bool UE::NNERuntimeIREE::CPU::FCompiler::CompileMlir(TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,FNNERuntimeIREECompilerResultCPU & OutCompilerResult)
```

AST · строки 247–400

```
249 Вызывает SCOPED_NAMED_EVENT_TEXT("FCompiler::CompileMlir", FColor::Magenta)
251 Объявляет — using namespace Private;
253 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
255 Объявляет — FString InputFilePath = FPaths::Combine(InOutputDir, InModelName) + ".mlir";
256 Если (!PlatformFile.FileExists(*InputFilePath))
258   Вызывает SCOPED_NAMED_EVENT_TEXT("InputFile", FColor::Magenta)
260   Вызывает FFileHelper::SaveArrayToFile(InFileData, *InputFilePath)
263 Объявляет — const FString PluginDir = FPaths::ConvertRelativePathToFull(*IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetBaseDir());
265 Объявляет — bool bResult = true;
266 Вызывает OutCompilerResult.Reset()
267 Объявляет — TArray<FString> PreviousRelativeDirPaths;
268 Цикл — for (int32 i = 0; i < BuildTargets.Num(); i++)
270   Объявляет — FString RelativeDirPath;
271   Если (BuildTargets.Num() > 1)
273     Если (!BuildTargets[i].Name.IsEmpty())
275       Записывает в RelativeDirPath значение FPaths::MakeValidFileName(BuildTargets[i].Name)
276       Если (RelativeDirPath.StartsWith(TEXT("Target_")))
278         Вызывает RelativeDirPath.Empty()
281     Если (RelativeDirPath.IsEmpty() || PreviousRelativeDirPaths.Contains(RelativeDirPath))
283       Записывает в RelativeDirPath значение FString::Printf(TEXT("Target_%d"), i)
285     Вызывает PreviousRelativeDirPaths.Add(RelativeDirPath)
287   Объявляет — FString IntermediateDirPath = FPaths::Combine(InOutputDir, RelativeDirPath);
288   Вызывает PlatformFile.CreateDirectoryTree(*IntermediateDirPath)
289   Объявляет — FString IntermediateFilePathNoExt = FPaths::Combine(IntermediateDirPath, InModelName);
290   Объявляет — FString ObjectFilePath = IntermediateFilePathNoExt + ".o";
291   Объявляет — FString VmfbFilePath = IntermediateFilePathNoExt + ".vmfb";
292   Объявляет — FString SharedLibFilePath = IntermediateFilePathNoExt + SharedLibExt;
294   Объявляет — FString CompilerArguments = BuildTargets[i].CompilerArguments;
295   Если (!IREEUtils::ResolveEnvironmentVariables(CompilerArguments))
297     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not replace environment variables in %ls", *BuildTargets[i].CompilerArguments)
298     Записывает в bResult значение false
299     Выходит из ближайшего цикла или switch — break;
301   Если (!IREEUtils::ResolveSdkPaths(CompilerArguments))
303     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not replace SDK paths in %ls", *BuildTargets[i].CompilerArguments)
304     Записывает в bResult значение false
305     Выходит из ближайшего цикла или switch — break;
307   Вызывает CompilerArguments.ReplaceInline(*FString("${OBJECT_PATH}"), *(FString("\"") + ObjectFilePath + "\""))
308   Вызывает CompilerArguments.ReplaceInline(*FString("${VMFB_PATH}"), *(FString("\"") + VmfbFilePath + "\""))
309   Вызывает CompilerArguments.ReplaceInline(*FString("${INPUT_PATH}"), *(FString("\"") + InputFilePath + "\""))
310   Вызывает CompilerArguments.ReplaceInline(*FString("${PLUGIN_DIR}"), *PluginDir)
311   Вызывает CompilerArguments.ReplaceInline(*FString("${PROJECT_DIR}"), *FPaths::ProjectDir())
314   Вызывает SCOPED_NAMED_EVENT_TEXT("Compile", FColor::Magenta)
316   Вызывает IREEUtils::RunCommand(CompilerCommand, CompilerArguments, PluginDir, IntermediateFilePathNoExt + "_compile-log.txt")
319   Если (!PlatformFile.FileExists(*ObjectFilePath) || !PlatformFile.FileExists(*VmfbFilePath))
321     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to compile the model \"%ls\" using the command:", *InputFilePath)
322     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "\"%ls\" %ls", *CompilerCommand, *CompilerArguments)
323     Записывает в bResult значение false
324     Выходит из ближайшего цикла или switch — break;
327   Объявляет — FString LinkerArguments = BuildTargets[i].LinkerArguments;
328   Если (!IREEUtils::ResolveEnvironmentVariables(LinkerArguments))
330     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not replace environment variables in %ls", *BuildTargets[i].LinkerArguments)
331     Записывает в bResult значение false
332     Выходит из ближайшего цикла или switch — break;
334   Если (!IREEUtils::ResolveSdkPaths(LinkerArguments))
336     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not replace SDK paths in %ls", *BuildTargets[i].LinkerArguments)
337     Записывает в bResult значение false
338     Выходит из ближайшего цикла или switch — break;
340   Вызывает LinkerArguments.ReplaceInline(*FString("${OBJECT_PATH}"), *(FString("\"") + ObjectFilePath + "\""))
341   Вызывает LinkerArguments.ReplaceInline(*FString("${SHARED_LIB_PATH}"), *(FString("\"") + SharedLibFilePath + "\""))
342   Вызывает LinkerArguments.ReplaceInline(*FString("${PLUGIN_DIR}"), *PluginDir)
343   Вызывает LinkerArguments.ReplaceInline(*FString("${PROJECT_DIR}"), *FPaths::ProjectDir())
346   Вызывает SCOPED_NAMED_EVENT_TEXT("Link", FColor::Magenta)
348   Вызывает IREEUtils::RunCommand(LinkerCommand, LinkerArguments, PluginDir, IntermediateFilePathNoExt + "_link-log.txt")
351   Если (!PlatformFile.FileExists(*SharedLibFilePath))
353     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu failed to link the model \"%ls\" using the command:", *InputFilePath)
354     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "\"%ls\" %ls", *LinkerCommand, *LinkerArguments)
355     Записывает в bResult значение false
356     Выходит из ближайшего цикла или switch — break;
359   Объявляет — FString SharedLibraryEntryPointName = "";
360   Объявляет — FString HeaderPath = IntermediateFilePathNoExt + ".h";
361   Если (!PlatformFile.FileExists(*HeaderPath))
363     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not find the model header \"%ls\"", *HeaderPath)
364     Записывает в bResult значение false
365     Выходит из ближайшего цикла или switch — break;
367   Объявляет — FString HeaderString;
368   Если (!FFileHelper::LoadFileToString(HeaderString, *HeaderPath) || HeaderString.IsEmpty())
370     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not read the model header \"%ls\"", *HeaderPath)
371     Записывает в bResult значение false
372     Выходит из ближайшего цикла или switch — break;
374   Записывает в SharedLibraryEntryPointName значение GetSharedLibraryEntryPointName(HeaderString)
375   Если (SharedLibraryEntryPointName.IsEmpty())
377     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "UNNERuntimeIREECpu could not find the entry point in model header \"%ls\"", *HeaderPath)
378     Записывает в bResult значение false
379     Выходит из ближайшего цикла или switch — break;
382   Объявляет — FNNERuntimeIREEArchitectureInfoCPU ArchitectureInfo;
383   Записывает в ArchitectureInfo.Architecture значение BuildTargets[i].Architecture
384   Записывает в ArchitectureInfo.X86Features значение BuildTargets[i].X86Features
385   Записывает в ArchitectureInfo.RelativeDirPath значение RelativeDirPath
386   Записывает в ArchitectureInfo.SharedLibraryFileName значение InModelName + SharedLibExt
387   Записывает в ArchitectureInfo.VmfbFileName значение InModelName + ".vmfb"
388   Записывает в ArchitectureInfo.SharedLibraryEntryPointName значение SharedLibraryEntryPointName
389   Вызывает OutCompilerResult.ArchitectureInfos.Add(MoveTemp(ArchitectureInfo))
392 Обновляет bResult операцией &= с !OutCompilerResult.ArchitectureInfos.IsEmpty()
394 Если (!bResult)
396   Вызывает OutCompilerResult.Reset()
399 Возвращает bResult
```

<a id="sym-278234"></a>

## FNNERuntimeIREECompilerResultCPU::Reset

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.h, строка 45 · function

```
void FNNERuntimeIREECompilerResultCPU::Reset()
```

Передаёт управление ArchitectureInfos.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ArchitectureInfos.Reset()
```

<a id="sym-278235"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::FCompiler

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.h, строка 95 · prototype

```
UE::NNERuntimeIREE::CPU::FCompiler::FCompiler(const FString & InImporterCommand,const FString & InImporterArguments,const FString & InCompilerCommand,const FString & InLinkerCommand,const FString & InSharedLibExt,TConstArrayView<FBuildTarget> InBuildTargets,const FMD5Hash & InHash)
```

[Разбор связанной реализации](symbols-0279.md#sym-278230)

<a id="sym-278236"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::~FCompiler

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.h, строка 98 · function

```
UE::NNERuntimeIREE::CPU::FCompiler::~FCompiler()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-278237"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.h, строка 99 · prototype

```
TUniquePtr<FCompiler> UE::NNERuntimeIREE::CPU::FCompiler::Make(const FString & InTargetPlatformName,const FNNERuntimeIREECpuCompilerSettings & CompilerSettings)
```

[Разбор связанной реализации](symbols-0279.md#sym-278231)

<a id="sym-278238"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::GetHash

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.h, строка 102 · function

```
const FMD5Hash & UE::NNERuntimeIREE::CPU::FCompiler::GetHash() const
```

Границы Ctags · строки 102–102

```
102 Возвращает Hash
```

<a id="sym-278239"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::ImportOnnx

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.h, строка 103 · prototype

```
bool UE::NNERuntimeIREE::CPU::FCompiler::ImportOnnx(TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,TArray64<uint8> & OutMlirData)
```

[Разбор связанной реализации](symbols-0279.md#sym-278232)

<a id="sym-278240"></a>

## UE::NNERuntimeIREE::CPU::FCompiler::CompileMlir

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREECompiler.h, строка 104 · prototype

```
bool UE::NNERuntimeIREE::CPU::FCompiler::CompileMlir(TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,FNNERuntimeIREECompilerResultCPU & OutCompilerResult)
```

[Разбор связанной реализации](symbols-0279.md#sym-278233)

<a id="sym-278241"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 24 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END LLM_DEFINE_TAG(NNERuntimeIREE_Global)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-278242"></a>

## UE::NNERuntimeIREE::Private::HostAllocatorUtils::HostAllocatorImplAlloc

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 32 · function

```
iree_status_t UE::NNERuntimeIREE::Private::HostAllocatorUtils::HostAllocatorImplAlloc(iree_allocator_command_t Command,const iree_allocator_alloc_params_t * Params,void ** InoutPtr)
```

AST · строки 32–55

```
34 Вызывает check(Params)
35 Вызывает check(InoutPtr)
36 Выбор ветви — switch (Command)
38   Ветка IREE_ALLOCATOR_COMMAND_MALLOC
39     Записывает в *InoutPtr значение FMemory::Malloc(Params->byte_length, IREE_HAL_HEAP_BUFFER_ALIGNMENT)
40     Выходит из ближайшего цикла или switch — break;
41   Ветка IREE_ALLOCATOR_COMMAND_CALLOC
42     Записывает в *InoutPtr значение FMemory::MallocZeroed(Params->byte_length, IREE_HAL_HEAP_BUFFER_ALIGNMENT)
43     Выходит из ближайшего цикла или switch — break;
44   Ветка IREE_ALLOCATOR_COMMAND_REALLOC
45     Записывает в *InoutPtr значение FMemory::Realloc(*InoutPtr, Params->byte_length, IREE_HAL_HEAP_BUFFER_ALIGNMENT)
46     Выходит из ближайшего цикла или switch — break;
47   Ветка default
48     Вызывает check(false)
50 Если (!*InoutPtr)
52   Возвращает iree_make_status(IREE_STATUS_RESOURCE_EXHAUSTED, "Host allocator failed during alloc")
54 Возвращает iree_ok_status()
```

<a id="sym-278243"></a>

## UE::NNERuntimeIREE::Private::HostAllocatorUtils::HostAllocatorImpl

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 57 · function

```
iree_status_t UE::NNERuntimeIREE::Private::HostAllocatorUtils::HostAllocatorImpl(void * Self,iree_allocator_command_t Command,const void * Params,void ** InoutPtr)
```

AST · строки 57–74

```
59 Вызывает LLM_SCOPE_BYTAG(NNERuntimeIREE_Global)
60 Вызывает check(InoutPtr)
61 Выбор ветви — switch (Command)
63   Ветка IREE_ALLOCATOR_COMMAND_MALLOC
64   Ветка IREE_ALLOCATOR_COMMAND_CALLOC
65   Ветка IREE_ALLOCATOR_COMMAND_REALLOC
66     Возвращает HostAllocatorImplAlloc(Command, static_cast<const iree_allocator_alloc_params_t*>(Params), InoutPtr)
67   Ветка IREE_ALLOCATOR_COMMAND_FREE
68     Вызывает FMemory::Free(*InoutPtr)
69     Выходит из ближайшего цикла или switch — break;
70   Ветка default
71     Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "Host allocator command not recognised")
73 Возвращает iree_ok_status()
```

<a id="sym-278244"></a>

## UE::NNERuntimeIREE::Private::MakeHostAllocator

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 78 · function

```
iree_allocator_t UE::NNERuntimeIREE::Private::MakeHostAllocator()
```

AST · строки 78–82

```
80 Объявляет — iree_allocator_t Allocator = { NULL, HostAllocatorUtils::HostAllocatorImpl };
81 Возвращает Allocator
```

<a id="sym-278245"></a>

## UE::NNERuntimeIREE::Private::PrintIREEError

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 84 · function

```
void UE::NNERuntimeIREE::Private::PrintIREEError(const FString & InMessage,iree_status_t InStatus)
```

AST · строки 84–93

```
86 Объявляет — iree_host_size_t TrueLength = 0;
87 Вызывает iree_status_format(InStatus, 0, (char*)nullptr, &TrueLength)
88 Объявляет — void* ErrorString = FMemory::Malloc(TrueLength + 1);
89 Записывает в ((char*)ErrorString)[TrueLength] значение (char)0
90 Вызывает iree_status_format(InStatus, TrueLength, (char*)ErrorString, &TrueLength)
91 Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "%ls: %ls", *InMessage, *FString(StringCast<TCHAR>(static_cast<const ANSICHAR*>(ErrorString)).Get()))
92 Вызывает FMemory::Free(ErrorString)
```

<a id="sym-278246"></a>

## UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 98 · function

```
bool UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology(const TArray<FNNERuntimeIREEThreadingAffinity> & TaskTopologyGroups,TArray<iree_task_topology_t> & TaskTopologies)
```

AST · строки 98–233

```
100 Если (TaskTopologyGroups.IsEmpty())
102   Вызывает UE_LOGF(LogNNERuntimeIREE, Log, "Using default task topology...")
104   Объявляет — const iree_host_size_t MaxCoreCount = 64;
105   Объявляет — iree_task_topology_t TaskTopology;
106   Объявляет — iree_status_t Status = iree_task_topology_initialize_from_physical_cores(IREE_TASK_TOPOLOGY_NODE_ID_ANY, IREE_TASK_TOPOLOGY_PERFORMANCE_LEVEL_ANY, IREE_TASK_TOPOLOGY_DISTRIBUTION_SCATTER, MaxCoreCount, &TaskTopology);
107   Если (!iree_status_is_ok(Status))
109     Вызывает Private::PrintIREEError("Failed to initialize task topology", Status)
110     Возвращает false
113   Вызывает TaskTopologies.Add(TaskTopology)
115   Возвращает true
118 Объявляет — const iree_host_size_t NumNodes = iree_task_topology_query_node_count();
119 Объявляет — const iree_task_topology_node_id_t CurrentNode = iree_task_topology_query_current_node();
121 Объявляет — bool bSuccess = true;
123 Если (Algo::AllOf(TaskTopologyGroups, [](FNNERuntimeIREEThreadingAffinity Group) { return Group.CoreIndex == -1; }))
125   Вызывает check(!TaskTopologyGroups.IsEmpty())
127   Объявляет — const int32 NumCores = TaskTopologyGroups.Num();
128   Объявляет — const ENNERuntimeIREEThreadingAffinityGroupSpecifierType Type = TaskTopologyGroups[0].GroupSpecifierType;
129   Объявляет — const int32 GroupIndex = TaskTopologyGroups[0].GroupIndex;
132   Если (!Algo::AllOf(TaskTopologyGroups, [Type](FNNERuntimeIREEThreadingAffinity Group) { return Group.GroupSpecifierType == Type; }))
134     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "All task topology groups require the same specifier type")
135     Возвращает false
137   Если (Type == ENNERuntimeIREEThreadingAffinityGroupSpecifierType::Index && !Algo::AllOf(TaskTopologyGroups, [GroupIndex](FNNERuntimeIREEThreadingAffinity Group) { return Group.GroupIndex == GroupIndex; }))
140     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "All task topology groups require the same NUMA node index")
141     Возвращает false
144   Объявляет — const int32 TotalCores = Type == ENNERuntimeIREEThreadingAffinityGroupSpecifierType::All ? NumCores * NumNodes : NumCores;
145   Объявляет — const iree_host_size_t MaxCoreCount = TotalCores == 0 ? 64 : TotalCores;
147   Объявляет — const uint32 NodeId = Type == ENNERuntimeIREEThreadingAffinityGroupSpecifierType::Index ? GroupIndex : Type == ENNERuntimeIREEThreadingAffinityGroupSpecifierType::Current ? CurrentNode : IREE_TASK_TOPOLOGY_NODE_ID_ANY;
152   Объявляет — iree_task_topology_t TaskTopology;
153   Объявляет — iree_status_t Status = iree_task_topology_initialize_from_physical_cores(NodeId, IREE_TASK_TOPOLOGY_PERFORMANCE_LEVEL_ANY, IREE_TASK_TOPOLOGY_DISTRIBUTION_SCATTER, MaxCoreCount, &TaskTopology);
154   Если (!iree_status_is_ok(Status))
156     Вызывает Private::PrintIREEError("Failed to initialize task topology", Status)
157     Возвращает false
160   Вызывает TaskTopologies.Add(TaskTopology)
162 Иначе
162   Если (Algo::AllOf(TaskTopologyGroups, [](FNNERuntimeIREEThreadingAffinity Group) { return Group.CoreIndex > -1; }))
164     Объявляет — TArray<iree_thread_affinity_t> ThreadAffinities;
165     Перебор — for (const FNNERuntimeIREEThreadingAffinity& Group : TaskTopologyGroups)
167       Объявляет — TArray<uint32> Nodes;
169       Если (Group.GroupSpecifierType == ENNERuntimeIREEThreadingAffinityGroupSpecifierType::Current || Group.GroupSpecifierType == ENNERuntimeIREEThreadingAffinityGroupSpecifierType::Any)
171         Вызывает Nodes.Add(CurrentNode)
173       Иначе
173         Если (Group.GroupSpecifierType == ENNERuntimeIREEThreadingAffinityGroupSpecifierType::All)
175           Цикл — for (int i = 0; i < NumNodes; ++i)
177             Вызывает Nodes.Add(i)
180         Иначе
182           Вызывает check(Group.GroupSpecifierType == ENNERuntimeIREEThreadingAffinityGroupSpecifierType::Index)
183           Вызывает Nodes.Add(Group.GroupIndex)
186       Цикл — for (uint32 n = 0; n < (uint32)Nodes.Num(); ++n)
188         Вызывает check(Group.CoreIndex >= 0)
190         Вызывает ThreadAffinities.Add(iree_thread_affinity_t { .group_any = 0, .group = (uint32_t)Nodes[n], .id_assigned = 1, .id = static_cast<uint32>(Group.CoreIndex), .smt = 1 })
201     Объявляет — iree_task_topology_t TaskTopology;
202     Объявляет — iree_status_t Status = iree_task_topology_initialize_from_thread_affinities(ThreadAffinities.Num(), ThreadAffinities.GetData(), &TaskTopology);
203     Если (!iree_status_is_ok(Status))
205       Вызывает Private::PrintIREEError("Failed to initialize task topology from thread affinities: ", Status)
206       Записывает в bSuccess значение false
208     Иначе
210       Вызывает TaskTopologies.Add(TaskTopology)
213   Иначе
215     Вызывает UE_LOGF(LogNNERuntimeIREE, Warning, "Inhomogeneous core assignment not supported yet")
218 Если (!bSuccess)
220   Перебор — for (auto TaskTopology : TaskTopologies)
222     Вызывает iree_task_topology_deinitialize(&TaskTopology)
224   Вызывает TaskTopologies.Empty()
227 Если (!bSuccess || TaskTopologies.IsEmpty())
229   Возвращает false
232 Возвращает true
```

<a id="sym-278247"></a>

## UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology::__anon007a1edf0102

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 123 · function

```
UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology::__anon007a1edf0102(FNNERuntimeIREEThreadingAffinity Group)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Возвращает Group.CoreIndex == -1
```

<a id="sym-278248"></a>

## UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology::__anon007a1edf0202

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 132 · function

```
UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology::__anon007a1edf0202(FNNERuntimeIREEThreadingAffinity Group)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [Type]
132 Возвращает Group.GroupSpecifierType == Type
```

<a id="sym-278249"></a>

## UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology::__anon007a1edf0302

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 138 · function

```
UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology::__anon007a1edf0302(FNNERuntimeIREEThreadingAffinity Group)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [GroupIndex]
138 Возвращает Group.GroupIndex == GroupIndex
```

<a id="sym-278250"></a>

## UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology::__anon007a1edf0402

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 162 · function

```
UE::NNERuntimeIREE::Private::TaskUtils::CreateTaskTopology::__anon007a1edf0402(FNNERuntimeIREEThreadingAffinity Group)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Возвращает Group.CoreIndex > -1
```

<a id="sym-278251"></a>

## UE::NNERuntimeIREE::Private::TaskUtils::DumpTaskTopology

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 238 · function

```
void UE::NNERuntimeIREE::Private::TaskUtils::DumpTaskTopology(iree_host_size_t TopologyId,const iree_task_topology_t * Topology)
```

AST · строки 238–293

```
240 Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "# ===--------------------------------------------------------------===")
241 Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "# topology[%llu]: %llu worker groups", static_cast<uint64>(TopologyId), static_cast<uint64>(Topology->group_count))
242 Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "# ===--------------------------------------------------------------===\n#")
244 Цикл — for (iree_host_size_t j = 0; j < Topology->group_count; ++j)
246   Объявляет — const iree_task_topology_group_t* Group = &Topology->groups[j];
248   Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "# group[%d]: '%ls'", Group->group_index, UTF8_TO_TCHAR(Group->name))
249   Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "#      processor: %u", Group->processor_index)
251   Если (Group->ideal_thread_affinity.id_assigned)
253     Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "#       affinity: group=%u, id=%u, smt=%u", Group->ideal_thread_affinity.group, Group->ideal_thread_affinity.id, Group->ideal_thread_affinity.smt)
255   Иначе
257     Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "#       affinity: (unassigned)")
260   Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "#  caches: l1d=%u, l2d=%u", Group->caches.l1_data, Group->caches.l2_data)
262   Если (Group->constructive_sharing_mask == 0)
264     Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "#  last level cache sharing: (none)")
266   Иначе
266     Если (Group->constructive_sharing_mask == IREE_TASK_TOPOLOGY_GROUP_MASK_ALL)
268       Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "#  last level cache sharing: (all/undefined)")
270     Иначе
272       Объявляет — const uint32 ShareCount = iree_math_count_ones_u64(Group->constructive_sharing_mask);
274       Объявляет — FString MaskString;
275       Цикл — for (iree_host_size_t ic = 0, jc = 0; ic < IREE_TASK_TOPOLOGY_GROUP_BIT_COUNT; ++ic)
277         Если ((Group->constructive_sharing_mask >> ic) & 1)
279           Если (jc++ > 0)
281             Вызывает MaskString.Append(TEXT(", "))
284           Вызывает MaskString.Append(FString::Printf(TEXT("%llu"), static_cast<uint64>(ic)))
288       Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "#  last level cache sharing: %u group(s): %ls", ShareCount, *MaskString)
291   Вызывает UE_LOGF(LogNNERuntimeIREE, DUMP_TASK_TOPOLOGY_LOG_CATEGORY, "#")
```

<a id="sym-278252"></a>

## UE::NNERuntimeIREE::Private::FTaskExecutor::FTaskExecutor

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 301 · function

```
UE::NNERuntimeIREE::Private::FTaskExecutor::FTaskExecutor(iree_task_executor_t * TaskExecutor)
```

AST · строки 301–305

```
301 Инициализирует — : TaskExecutor(TaskExecutor)
303 Вызывает check(TaskExecutor != nullptr)
304 Вызывает iree_task_executor_retain(TaskExecutor)
```

<a id="sym-278253"></a>

## UE::NNERuntimeIREE::Private::FTaskExecutor::~FTaskExecutor

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 307 · function

```
UE::NNERuntimeIREE::Private::FTaskExecutor::~FTaskExecutor()
```

AST · строки 307–313

```
309 Если (TaskExecutor)
311   Вызывает iree_task_executor_release(TaskExecutor)
```

<a id="sym-278254"></a>

## UE::NNERuntimeIREE::Private::FTaskExecutor::FTaskExecutor

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 316 · prototype

```
UE::NNERuntimeIREE::Private::FTaskExecutor::FTaskExecutor(const FTaskExecutor &)
```

Явное объявление · строки 316–316

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-278255"></a>

## UE::NNERuntimeIREE::Private::FTaskExecutor::operator =

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 317 · prototype

```
FTaskExecutor & UE::NNERuntimeIREE::Private::FTaskExecutor::operator =(const FTaskExecutor &)
```

Явное объявление · строки 317–317

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-278256"></a>

## UE::NNERuntimeIREE::Private::FTaskExecutor::FTaskExecutor

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 320 · function

```
UE::NNERuntimeIREE::Private::FTaskExecutor::FTaskExecutor(FTaskExecutor && Other)
```

AST · строки 320–323

```
320 Инициализирует — : TaskExecutor(Other.TaskExecutor)
322 Записывает в Other.TaskExecutor значение nullptr
```

<a id="sym-278257"></a>

## UE::NNERuntimeIREE::Private::FTaskExecutor::operator =

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 325 · function

```
FTaskExecutor & UE::NNERuntimeIREE::Private::FTaskExecutor::operator =(FTaskExecutor && Other)
```

Границы Ctags · строки 325–338

```
327 Если (this != &Other)
329   Если (TaskExecutor)
331     Вызывает iree_task_executor_release(TaskExecutor)
334   Записывает в TaskExecutor значение Other.TaskExecutor
335   Записывает в Other.TaskExecutor значение nullptr
337 Возвращает *this
```

<a id="sym-278258"></a>

## UE::NNERuntimeIREE::Private::FTaskExecutor::Get

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 340 · function

```
iree_task_executor_t * UE::NNERuntimeIREE::Private::FTaskExecutor::Get() const
```

AST · строки 340–343

```
342 Возвращает TaskExecutor
```

<a id="sym-278259"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::FEnvironment

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 354 · prototype

```
UE::NNERuntimeIREE::Private::FEnvironment::FEnvironment()
```

Явное объявление · строки 354–354

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-278260"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::~FEnvironment

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 355 · prototype

```
UE::NNERuntimeIREE::Private::FEnvironment::~FEnvironment()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-278261"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::Configure

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 357 · function

```
void UE::NNERuntimeIREE::Private::FEnvironment::Configure(const FConfig & InConfig)
```

AST · строки 357–369

```
359 Объявляет — FScopeLock ScopeLock(&CriticalSection);
361 Ветка препроцессора — #if WITH_EDITOR
363   Вызывает InternalState.Reset()
366 Вызывает checkf(!InternalState.IsValid(), TEXT("IREE environment already created!"))
368 Записывает в Config значение InConfig
```

<a id="sym-278262"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::GetTaskExecutors

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 371 · function

```
TArray<iree_task_executor_t * > UE::NNERuntimeIREE::Private::FEnvironment::GetTaskExecutors() const
```

AST · строки 371–395

```
373 Объявляет — FScopeLock ScopeLock(&CriticalSection);
375 Если (!InternalState.IsValid())
377   Если (!Create())
379     Возвращает {}
383 Вызывает check(InternalState.IsValid())
384 Вызывает check(!InternalState->TaskExecutors.IsEmpty())
386 Объявляет — TArray<iree_task_executor_t*> Result;
387 Вызывает Result.SetNumUninitialized(InternalState->TaskExecutors.Num())
389 Цикл — for (int32 i = 0; i < InternalState->TaskExecutors.Num(); i++)
391   Записывает в Result[i] значение InternalState->TaskExecutors[i].Get()
394 Возвращает Result
```

<a id="sym-278263"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::Create

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.cpp, строка 397 · function

```
bool UE::NNERuntimeIREE::Private::FEnvironment::Create() const
```

AST · строки 397–459

```
399 Вызывает checkf(!Config.ThreadingOptions.bIsSingleThreaded, TEXT("Can not request task executors in single threaded mode!"))
400 Вызывает checkf(!InternalState.IsValid(), TEXT("IREE environment already created!"))
402 Объявляет — TArray<iree_task_topology_t> TaskTopologies;
403 Если (!TaskUtils::CreateTaskTopology(Config.ThreadingOptions.TaskTopology.TaskTopologyGroups, TaskTopologies))
405   Возвращает false
408 Вызывает check(!TaskTopologies.IsEmpty())
410 Объявляет — iree_allocator_t HostAllocator = MakeHostAllocator();
412 Объявляет — iree_task_executor_options_t TaskExecutorOptions;
413 Вызывает iree_task_executor_options_initialize(&TaskExecutorOptions)
415 Объявляет — iree_status_t Status = iree_ok_status();
417 Объявляет — TArray<FTaskExecutor> TaskExecutors;
418 Вызывает TaskExecutors.SetNumZeroed(TaskTopologies.Num())
419 Цикл — for (int i = 0; i < TaskTopologies.Num(); ++i)
421   Вызывает TaskUtils::DumpTaskTopology(i, &TaskTopologies[i])
423   Объявляет — iree_task_executor_t* TaskExecutor = nullptr;
424   Записывает в Status значение iree_task_executor_create(TaskExecutorOptions, &TaskTopologies[i], HostAllocator, &TaskExecutor)
425   Если (!iree_status_is_ok(Status))
426     Вызывает Private::PrintIREEError("Failed to initialize task executor", Status)
427     Выходит из ближайшего цикла или switch — break;
430   Записывает в TaskExecutors[i] значение FTaskExecutor(TaskExecutor)
433   Вызывает iree_task_executor_release(TaskExecutor)
437 Перебор — for (iree_task_topology_t TaskTopology : TaskTopologies)
439   Вызывает iree_task_topology_deinitialize(&TaskTopology)
442 Если (!iree_status_is_ok(Status))
447   Возвращает false
450 Записывает в InternalState значение MakeUnique<FInternalState>()
451 Записывает в InternalState->TaskExecutors значение MoveTemp(TaskExecutors)
458 Возвращает true
```

<a id="sym-278264"></a>

## UE::NNERuntimeIREE::Private::MakeHostAllocator

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.h, строка 19 · prototype

```
iree_allocator_t UE::NNERuntimeIREE::Private::MakeHostAllocator()
```

[Разбор связанной реализации](symbols-0279.md#sym-278244)

Комментарий исходника

```
Make IREE host allocator that uses Unreal Engine FMemory
```

<a id="sym-278265"></a>

## UE::NNERuntimeIREE::Private::PrintIREEError

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.h, строка 22 · prototype

```
void UE::NNERuntimeIREE::Private::PrintIREEError(const FString & InMessage,iree_status_t InStatus)
```

[Разбор связанной реализации](symbols-0279.md#sym-278245)

Комментарий исходника

```
Print IREE error formatted
```

<a id="sym-278266"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::FEnvironment

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.h, строка 33 · prototype

```
UE::NNERuntimeIREE::Private::FEnvironment::FEnvironment()
```

[Разбор связанной реализации](symbols-0279.md#sym-278259)

<a id="sym-278267"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::~FEnvironment

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.h, строка 34 · prototype

```
UE::NNERuntimeIREE::Private::FEnvironment::~FEnvironment()
```

[Разбор связанной реализации](symbols-0279.md#sym-278260)

<a id="sym-278268"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::Configure

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.h, строка 36 · prototype

```
void UE::NNERuntimeIREE::Private::FEnvironment::Configure(const FConfig & InConfig)
```

[Разбор связанной реализации](symbols-0279.md#sym-278261)

<a id="sym-278269"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::GetTaskExecutors

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.h, строка 38 · prototype

```
TArray<iree_task_executor_t * > UE::NNERuntimeIREE::Private::FEnvironment::GetTaskExecutors() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278262)

<a id="sym-278270"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::GetConfig

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.h, строка 40 · function

```
FConfig UE::NNERuntimeIREE::Private::FEnvironment::GetConfig() const
```

AST · строки 40–40

```
40 Возвращает Config
```

<a id="sym-278271"></a>

## UE::NNERuntimeIREE::Private::FEnvironment::Create

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEEnvironment.h, строка 43 · prototype

```
bool UE::NNERuntimeIREE::Private::FEnvironment::Create() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278263)

<a id="sym-278272"></a>

## UE::NNERuntimeIREE::ModuleMetaData::Private::ConvertTypeString

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEMetaData.cpp, строка 36 · function

```
ENNETensorDataType UE::NNERuntimeIREE::ModuleMetaData::Private::ConvertTypeString(const FString & TypeString)
```

AST · строки 36–112

```
38 Если (TypeString.StartsWith("char"))
40   Возвращает ENNETensorDataType::Char
42 Если (TypeString.StartsWith("bool") || TypeString.StartsWith("i1"))
44   Возвращает ENNETensorDataType::Boolean
46 Иначе
46   Если (TypeString.StartsWith("half"))
48     Возвращает ENNETensorDataType::Half
50   Иначе
50     Если (TypeString.StartsWith("bf16"))
52       Возвращает ENNETensorDataType::BFloat16
54     Иначе
54       Если (TypeString.StartsWith("f"))
56         Если (TypeString.StartsWith("f16"))
58           Возвращает ENNETensorDataType::Half
60         Иначе
60           Если (TypeString.StartsWith("float") || TypeString.StartsWith("f32"))
62             Возвращает ENNETensorDataType::Float
64           Иначе
64             Если (TypeString.StartsWith("f64"))
66               Возвращает ENNETensorDataType::Double
69       Иначе
69         Если (TypeString.StartsWith("double"))
71           Возвращает ENNETensorDataType::Double
73         Иначе
73           Если (TypeString.StartsWith("i") || TypeString.StartsWith("si"))
75             Если (TypeString.EndsWith("i8"))
77               Возвращает ENNETensorDataType::Int8
79             Иначе
79               Если (TypeString.EndsWith("i16"))
81                 Возвращает ENNETensorDataType::Int16
83               Иначе
83                 Если (TypeString.EndsWith("i32") || TypeString.EndsWith("int"))
85                   Возвращает ENNETensorDataType::Int32
87                 Иначе
87                   Если (TypeString.EndsWith("i64"))
89                     Возвращает ENNETensorDataType::Int64
92           Иначе
92             Если (TypeString.StartsWith("ui"))
94               Если (TypeString.EndsWith("i8"))
96                 Возвращает ENNETensorDataType::UInt8
98               Иначе
98                 Если (TypeString.EndsWith("i16"))
100                   Возвращает ENNETensorDataType::UInt16
102                 Иначе
102                   Если (TypeString.EndsWith("i32"))
104                     Возвращает ENNETensorDataType::UInt32
106                   Иначе
106                     Если (TypeString.EndsWith("i64"))
108                       Возвращает ENNETensorDataType::UInt64
111 Возвращает ENNETensorDataType::None
```

<a id="sym-278273"></a>

## UE::NNERuntimeIREE::FModuleMetaData::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEMetaData.cpp, строка 115 · function

```
void UE::NNERuntimeIREE::FModuleMetaData::Serialize(FArchive & Ar)
```

AST · строки 115–204

```
118 Вызывает Ar.UsingCustomVersion(UE::NNERuntimeIREE::ModuleMetaData::Private::GUID)
120 Если (Ar.IsSaving() || Ar.IsCountingMemory())
122   Объявляет — int32 NumItems = FunctionMetaData.Num();
123   Операция — Ar << NumItems
124   Цикл — for (int32 i = 0; i < NumItems; i++)
126     Операция — Ar << FunctionMetaData[i].Name
128     Объявляет — int32 NumInputs = FunctionMetaData[i].InputDescs.Num();
129     Операция — Ar << NumInputs
130     Цикл — for (int32 j = 0; j < NumInputs; j++)
132       Объявляет — FString Name = FunctionMetaData[i].InputDescs[j].GetName();
133       Операция — Ar << Name
135       Объявляет — ENNETensorDataType Type = FunctionMetaData[i].InputDescs[j].GetDataType();
136       Операция — Ar << Type
138       Объявляет — TArray<int32> Shape = (TArray<int32>)FunctionMetaData[i].InputDescs[j].GetShape().GetData();
139       Операция — Ar << Shape
142     Объявляет — int32 NumOutputs = FunctionMetaData[i].OutputDescs.Num();
143     Операция — Ar << NumOutputs
144     Цикл — for (int32 j = 0; j < NumOutputs; j++)
146       Объявляет — FString Name = FunctionMetaData[i].OutputDescs[j].GetName();
147       Операция — Ar << Name
149       Объявляет — ENNETensorDataType Type = FunctionMetaData[i].OutputDescs[j].GetDataType();
150       Операция — Ar << Type
152       Объявляет — TArray<int32> Shape = (TArray<int32>)FunctionMetaData[i].OutputDescs[j].GetShape().GetData();
153       Операция — Ar << Shape
157 Иначе
159   Объявляет — int32 NumItems = 0;
160   Объявляет — int32 NumInputs = 0;
161   Объявляет — int32 NumOutputs = 0;
162   Объявляет — UE::NNERuntimeIREE::FFunctionMetaData MetaData;
163   Объявляет — FString Name;
164   Объявляет — ENNETensorDataType Type;
165   Объявляет — TArray<int32> Shape;
167   Выбор ветви — switch (Ar.CustomVer(UE::NNERuntimeIREE::ModuleMetaData::Private::GUID))
169     Ветка UE::NNERuntimeIREE::ModuleMetaData::Private::Version::V0
170       Операция — Ar << NumItems
171       Вызывает FunctionMetaData.SetNum(NumItems, EAllowShrinking::Yes)
172       Цикл — for (int32 i = 0; i < NumItems; i++)
174         Операция — Ar << MetaData.Name
176         Операция — Ar << NumInputs
177         Вызывает MetaData.InputDescs.Empty()
178         Цикл — for (int32 j = 0; j < NumInputs; j++)
180           Операция — Ar << Name
181           Операция — Ar << Type
182           Операция — Ar << Shape
183           Вызывает MetaData.InputDescs.Add(UE::NNE::FTensorDesc::Make(Name, UE::NNE::FSymbolicTensorShape::Make(Shape), Type))
186         Операция — Ar << NumOutputs
187         Вызывает MetaData.OutputDescs.Empty()
188         Цикл — for (int32 j = 0; j < NumOutputs; j++)
190           Операция — Ar << Name
191           Операция — Ar << Type
192           Операция — Ar << Shape
193           Вызывает MetaData.OutputDescs.Add(UE::NNE::FTensorDesc::Make(Name, UE::NNE::FSymbolicTensorShape::Make(Shape), Type))
196         Записывает в FunctionMetaData[i] значение MetaData
198       Выходит из ближайшего цикла или switch — break;
199     Ветка default
200       Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "UNNERuntimeIREEModuleMetaData: Unknown asset version %d: Deserialisation failed, please reimport the original model.", Ar.CustomVer(UE::NNERuntimeIREE::ModuleMetaData::Private::GUID))
201       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-278274"></a>

## UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEMetaData.cpp, строка 206 · function

```
bool UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer(TConstArrayView64<uint8> Buffer)
```

AST с фрагментами · строки 206–308

```
208 Объявляет — using namespace UE::NNE;
209 Объявляет — using namespace UE::NNERuntimeIREE::ModuleMetaData::Private;
211 Объявляет — const char* BufferPtr = reinterpret_cast<const char*>(Buffer.GetData());
212 Объявляет — const size_t BufferSize = static_cast<size_t>(Buffer.Num());
214 Ветка препроцессора — #if WITH_EDITOR
215   Фрагмент с неоднозначным синтаксисом — try
218 Объявляет — NNEMlirTools::Context Ctx;
219 Объявляет — const NNEMlirTools::Module Mod = NNEMlirTools::Module::ParseFromBuffer(Ctx, BufferPtr, BufferSize);
221 Объявляет — auto MakeValueName = [] (const FString& Name, const FString& DefaultPrefix, int32 DefaultIndex) { return !Name.IsEmpty() ? Name : (DefaultPrefix + FString::FromInt(DefaultIndex)); };
226 Объявляет — auto GetShape = [] (const NNEMlirTools::Value& Val) { const int32 Rank = static_cast<int32>(Val.GetRank()); TArray<int64_t> Shape64; Shape64.SetNumUninitialized(Rank); Val.GetShape(Shape64.GetData(), Rank); TArray<int32> Result; Result.SetNumUninitialized(Rank); for (int i = 0; i < Rank; i++) { Result[i] = static_cast<int32>(Shape64[i]); } return Result; };
245 Объявляет — auto GetTensorDesc = [&GetShape] (const FString& Name, const NNEMlirTools::Value& Val) { const TArray<int32> Shape = GetShape(Val); FSymbolicTensorShape SymbolicShape = FSymbolicTensorShape::Make(Shape); const FString TypeStr = Val.GetElementType().c_str(); check(!TypeStr.IsEmpty()); const ENNETensorDataType DataType = ConvertTypeString(TypeStr); return FTensorDesc::Make(Name, SymbolicShape, DataType); };
258 Объявляет — const int32 NumFun = Mod.GetFunctionCount();
259 Вызывает FunctionMetaData.Reset(NumFun)
261 Цикл — for (int32 i = 0; i < NumFun; i++)
263   Объявляет — const NNEMlirTools::Function Fun = Mod.GetFunction(i);
265   Объявляет — UE::NNERuntimeIREE::FFunctionMetaData MetaData;
266   Записывает в MetaData.Name значение Fun.GetName().c_str()
267   Вызывает check(!MetaData.Name.IsEmpty())
269   Объявляет — const int32 NumInputs = Fun.GetInputCount();
270   Вызывает MetaData.InputDescs.Reserve(NumInputs)
272   Цикл — for (int j = 0; j < NumInputs; j++)
274     Объявляет — const NNEMlirTools::Value Input = Fun.GetInput(j);
275     Объявляет — const FString Name = MakeValueName(Input.GetName().c_str(), TEXT("arg"), j);
277     Вызывает MetaData.InputDescs.Add(GetTensorDesc(Name, Input))
280   Объявляет — const int32 NumOutputs = Fun.GetResultCount();
281   Вызывает MetaData.OutputDescs.Reserve(NumOutputs)
283   Цикл — for (int j = 0; j < NumOutputs; j++)
285     Объявляет — const NNEMlirTools::Value Output = Fun.GetResult(j);
286     Объявляет — const FString Name = MakeValueName(Output.GetName().c_str(), TEXT("res"), j);
288     Вызывает MetaData.OutputDescs.Add(GetTensorDesc(Name, Output))
291   Вызывает FunctionMetaData.Add(MoveTemp(MetaData))
294 Ветка препроцессора — #if WITH_EDITOR
295   Вложенное определение — catch (const std::exception& Exception)
300   Вложенное определение — catch (...)
307 Возвращает true
```

<a id="sym-278275"></a>

## UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer::__anonac2cbcab0102

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEMetaData.cpp, строка 222 · function

```
UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer::__anonac2cbcab0102(const FString& Name, const FString& DefaultPrefix, int32 DefaultIndex)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — []
223 Возвращает !Name.IsEmpty() ? Name : (DefaultPrefix + FString::FromInt(DefaultIndex))
```

<a id="sym-278276"></a>

## UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer::__anonac2cbcab0202

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEMetaData.cpp, строка 227 · function

```
UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer::__anonac2cbcab0202(const NNEMlirTools::Value& Val)
```

Лямбда AST · строки 227–243

```
226 Захват лямбды — []
228 Объявляет — const int32 Rank = static_cast<int32>(Val.GetRank());
230 Объявляет — TArray<int64_t> Shape64;
231 Вызывает Shape64.SetNumUninitialized(Rank)
232 Вызывает Val.GetShape(Shape64.GetData(), Rank)
234 Объявляет — TArray<int32> Result;
235 Вызывает Result.SetNumUninitialized(Rank)
237 Цикл — for (int i = 0; i < Rank; i++)
239   Записывает в Result[i] значение static_cast<int32>(Shape64[i])
242 Возвращает Result
```

<a id="sym-278277"></a>

## UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer::__anonac2cbcab0302

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEMetaData.cpp, строка 246 · function

```
UE::NNERuntimeIREE::FModuleMetaData::ParseFromBuffer::__anonac2cbcab0302(const FString& Name, const NNEMlirTools::Value& Val)
```

Лямбда AST · строки 246–256

```
245 Захват лямбды — [&GetShape]
247 Объявляет — const TArray<int32> Shape = GetShape(Val);
248 Объявляет — FSymbolicTensorShape SymbolicShape = FSymbolicTensorShape::Make(Shape);
250 Объявляет — const FString TypeStr = Val.GetElementType().c_str();
251 Вызывает check(!TypeStr.IsEmpty())
253 Объявляет — const ENNETensorDataType DataType = ConvertTypeString(TypeStr);
255 Возвращает FTensorDesc::Make(Name, SymbolicShape, DataType)
```

<a id="sym-278278"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 44 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END LLM_DEFINE_TAG(NNERuntimeIREE_Cpu)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-278279"></a>

## RDG_BUFFER_ACCESS_ARRAY

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 47 · prototype

```
FIREESessionRDGParameters, RDG_BUFFER_ACCESS_ARRAY(InputBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1712)

<a id="sym-278280"></a>

## UE::NNERuntimeIREE::Private::NNEToIREEType

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 58 · function

```
iree_hal_element_types_t UE::NNERuntimeIREE::Private::NNEToIREEType(ENNETensorDataType Type)
```

AST · строки 58–99

```
60 Выбор ветви — switch (Type)
62   Ветка ENNETensorDataType::None
63     Возвращает IREE_HAL_ELEMENT_TYPE_NONE
64   Ветка ENNETensorDataType::Char
65     Возвращает IREE_HAL_ELEMENT_TYPE_UINT_8
66   Ветка ENNETensorDataType::Boolean
67     Возвращает IREE_HAL_ELEMENT_TYPE_BOOL_8
68   Ветка ENNETensorDataType::Half
69     Возвращает IREE_HAL_ELEMENT_TYPE_FLOAT_16
70   Ветка ENNETensorDataType::Float
71     Возвращает IREE_HAL_ELEMENT_TYPE_FLOAT_32
72   Ветка ENNETensorDataType::Double
73     Возвращает IREE_HAL_ELEMENT_TYPE_FLOAT_64
74   Ветка ENNETensorDataType::Int8
75     Возвращает IREE_HAL_ELEMENT_TYPE_INT_8
76   Ветка ENNETensorDataType::Int16
77     Возвращает IREE_HAL_ELEMENT_TYPE_INT_16
78   Ветка ENNETensorDataType::Int32
79     Возвращает IREE_HAL_ELEMENT_TYPE_INT_32
80   Ветка ENNETensorDataType::Int64
81     Возвращает IREE_HAL_ELEMENT_TYPE_INT_64
82   Ветка ENNETensorDataType::UInt8
83     Возвращает IREE_HAL_ELEMENT_TYPE_UINT_8
84   Ветка ENNETensorDataType::UInt16
85     Возвращает IREE_HAL_ELEMENT_TYPE_UINT_16
86   Ветка ENNETensorDataType::UInt32
87     Возвращает IREE_HAL_ELEMENT_TYPE_UINT_32
88   Ветка ENNETensorDataType::UInt64
89     Возвращает IREE_HAL_ELEMENT_TYPE_UINT_64
90   Ветка ENNETensorDataType::Complex64
91     Возвращает IREE_HAL_ELEMENT_TYPE_COMPLEX_FLOAT_64
92   Ветка ENNETensorDataType::Complex128
93     Возвращает IREE_HAL_ELEMENT_TYPE_COMPLEX_FLOAT_128
94   Ветка ENNETensorDataType::BFloat16
95     Возвращает IREE_HAL_ELEMENT_TYPE_BFLOAT_16
96   Ветка default
97     Возвращает IREE_HAL_ELEMENT_TYPE_NONE
```

<a id="sym-278281"></a>

## UE::NNERuntimeIREE::Private::ShapeEqualDims

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 101 · function

```
bool UE::NNERuntimeIREE::Private::ShapeEqualDims(const UE::NNE::FTensorShape & Shape,const iree_hal_dim_t * Dims,iree_host_size_t Rank)
```

AST · строки 101–116

```
103 Если (Shape.Rank() != Rank)
105   Возвращает false
107 Объявляет — TConstArrayView<uint32> ShapeData = Shape.GetData();
108 Цикл — for (int i = 0; i < Rank; i++)
110   Если (ShapeData[i] != Dims[i])
112     Возвращает false
115 Возвращает true
```

<a id="sym-278282"></a>

## UE::NNERuntimeIREE::Private::DimsToShape

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 118 · function

```
UE::NNE::FTensorShape UE::NNERuntimeIREE::Private::DimsToShape(const iree_hal_dim_t * Dims,iree_host_size_t Rank)
```

AST · строки 118–127

```
120 Объявляет — uint32 Shape[UE::NNE::FTensorShape::MaxRank];
121 Объявляет — int32 ShapeRank = FMath::Min((int32)Rank, UE::NNE::FTensorShape::MaxRank);
122 Цикл — for (int32 ShapeIndex = 0; ShapeIndex < ShapeRank; ShapeIndex++)
124   Записывает в Shape[ShapeIndex] значение (uint32)Dims[ShapeIndex]
126 Возвращает UE::NNE::FTensorShape::Make(TConstArrayView<uint32>(Shape, ShapeRank))
```

<a id="sym-278283"></a>

## UE::NNERuntimeIREE::Private::FInstance::FInstance

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 136 · function

```
UE::NNERuntimeIREE::Private::FInstance::FInstance(iree_runtime_instance_t * InInstance)
```

AST · строки 136–139

```
136 Инициализирует — : Instance(InInstance)
138 Вызывает check(InInstance)
```

<a id="sym-278284"></a>

## UE::NNERuntimeIREE::Private::FInstance::~FInstance

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 142 · function

```
UE::NNERuntimeIREE::Private::FInstance::~FInstance()
```

Передаёт управление iree_runtime_instance_release с аргументами Instance. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает iree_runtime_instance_release(Instance)
```

<a id="sym-278285"></a>

## UE::NNERuntimeIREE::Private::FInstance::GetInstance

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 147 · function

```
TSharedPtr<FInstance> UE::NNERuntimeIREE::Private::FInstance::GetInstance()
```

AST · строки 147–187

```
149 Объявляет — FScopeLock ScopeLock(&CriticalSection);
151 Если (WeakInstancePtr.IsValid())
153   Возвращает WeakInstancePtr.Pin()
156 Объявляет — iree_status_t Status = iree_ok_status();
157 Если (!iree_status_is_ok(Status))
159   Вызывает iree_status_free(Status)
160   Возвращает TSharedPtr<FInstance>()
163 Объявляет — iree_runtime_instance_options_t InstanceOptions;
164 Вызывает iree_runtime_instance_options_initialize(&InstanceOptions)
165 Вызывает iree_runtime_instance_options_use_all_available_drivers(&InstanceOptions)
167 Объявляет — iree_runtime_instance_t* Instance = nullptr;
168 Записывает в Status значение iree_runtime_instance_create(&InstanceOptions, MakeHostAllocator(), &Instance)
169 Если (!iree_status_is_ok(Status))
171   Вызывает Private::PrintIREEError("CPU instance: Failed to create the instance", Status)
173   Если (Instance)
175     Вызывает iree_runtime_instance_release(Instance)
178   Вызывает iree_status_free(Status)
179   Возвращает TSharedPtr<FInstance>()
182 Объявляет — TSharedPtr<FInstance> SharedInstance = TSharedPtr<FInstance>(new FInstance(Instance));
183 Записывает в WeakInstancePtr значение SharedInstance
185 Вызывает iree_status_free(Status)
186 Возвращает SharedInstance
```

<a id="sym-278286"></a>

## UE::NNERuntimeIREE::Private::FInstance::CreateModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 189 · function

```
bool UE::NNERuntimeIREE::Private::FInstance::CreateModule(TConstArrayView<uint8> InVmfbDataView,iree_vm_module_t ** OutModule)
```

AST · строки 189–220

```
191 Объявляет — FScopeLock ScopeLock(&CriticalSection);
193 Вызывает check(!InVmfbDataView.IsEmpty())
194 Вызывает check(OutModule)
196 Объявляет — iree_status_t Status = iree_ok_status();
197 Вызывает check(iree_status_is_ok(Status))
199 Объявляет — const iree_const_byte_span_t ModuleData = iree_make_const_byte_span(InVmfbDataView.GetData(), InVmfbDataView.Num());
201 Объявляет — iree_vm_module_t* Module = nullptr;
202 Записывает в Status значение iree_vm_bytecode_module_create(iree_runtime_instance_vm_instance(Instance), IREE_VM_BYTECODE_MODULE_FLAG_NONE, ModuleData, iree_allocator_null(), GetHostAllocator(), &Module)
203 Если (!iree_status_is_ok(Status))
205   Вызывает Private::PrintIREEError("CPU instance: Failed to create the module", Status)
207   Если (Module)
209     Вызывает iree_vm_module_release(Module)
212   Вызывает iree_status_free(Status)
213   Возвращает false
216 Записывает в *OutModule значение Module
218 Вызывает iree_status_free(Status)
219 Возвращает true
```

<a id="sym-278287"></a>

## UE::NNERuntimeIREE::Private::FInstance::CreateSyncDevice

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 222 · function

```
bool UE::NNERuntimeIREE::Private::FInstance::CreateSyncDevice(void * InLibraryQueryFuntionPointer,iree_hal_device_t ** OutDevice)
```

AST · строки 222–293

```
224 Объявляет — FScopeLock ScopeLock(&CriticalSection);
226 Вызывает check(InLibraryQueryFuntionPointer)
227 Вызывает check(OutDevice)
229 Объявляет — iree_status_t Status = iree_ok_status();
230 Вызывает check(iree_status_is_ok(Status))
232 Объявляет — iree_allocator_t HostAllocator = GetHostAllocator();
234 Объявляет — iree_hal_executable_loader_t* LibraryLoader = nullptr;
235 Объявляет — const iree_hal_executable_library_query_fn_t LibraryList[] = { (iree_hal_executable_library_query_fn_t)InLibraryQueryFuntionPointer };
236 Записывает в Status значение iree_hal_static_library_loader_create(IREE_ARRAYSIZE(LibraryList), LibraryList, iree_hal_executable_import_provider_null(), HostAllocator, &LibraryLoader)
237 Если (!iree_status_is_ok(Status))
239   Вызывает Private::PrintIREEError("CPU instance: Failed to create the library loader", Status)
241   Если (LibraryLoader)
243     Вызывает iree_hal_executable_loader_release(LibraryLoader)
246   Вызывает iree_status_free(Status)
247   Возвращает false
250 Объявляет — iree_hal_allocator_t* DeviceAllocator = nullptr;
251 Объявляет — iree_string_view_t Identifier = iree_make_cstring_view("local-sync");
252 Записывает в Status значение iree_hal_allocator_create_heap(Identifier, HostAllocator, HostAllocator, &DeviceAllocator)
253 Если (!iree_status_is_ok(Status))
255   Вызывает Private::PrintIREEError("CPU instance: Failed to create the device allocator", Status)
257   Если (DeviceAllocator)
259     Вызывает iree_hal_allocator_release(DeviceAllocator)
262   Вызывает iree_hal_executable_loader_release(LibraryLoader)
263   Вызывает iree_status_free(Status)
264   Возвращает false
267 Объявляет — iree_hal_device_t* Device = nullptr;
268 Объявляет — iree_hal_sync_device_params_t DeviceParams;
269 Вызывает iree_hal_sync_device_params_initialize(&DeviceParams)
270 Записывает в Status значение iree_hal_sync_device_create(Identifier, &DeviceParams, 1, &LibraryLoader, DeviceAllocator, HostAllocator, &Device)
271 Если (!iree_status_is_ok(Status))
273   Вызывает Private::PrintIREEError("CPU instance: Failed to create the device", Status)
275   Если (Device)
277     Вызывает iree_hal_device_release(Device)
280   Вызывает iree_hal_allocator_release(DeviceAllocator)
281   Вызывает iree_hal_executable_loader_release(LibraryLoader)
282   Вызывает iree_status_free(Status)
283   Возвращает false
286 Вызывает iree_hal_allocator_release(DeviceAllocator)
287 Вызывает iree_hal_executable_loader_release(LibraryLoader)
289 Записывает в *OutDevice значение Device
291 Вызывает iree_status_free(Status)
292 Возвращает true
```

<a id="sym-278288"></a>

## UE::NNERuntimeIREE::Private::FInstance::CreateTaskDevice

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 295 · function

```
bool UE::NNERuntimeIREE::Private::FInstance::CreateTaskDevice(UE::NNERuntimeIREE::Private::FEnvironment & InEnvironment,void * InLibraryQueryFuntionPointer,iree_hal_device_t ** OutDevice)
```

AST · строки 295–354

```
297 Объявляет — TArray<iree_task_executor_t*> TaskExecutors = InEnvironment.GetTaskExecutors();
298 Если (TaskExecutors.IsEmpty())
300   Возвращает false
303 Объявляет — iree_status_t Status = iree_ok_status();
305 Объявляет — iree_hal_task_device_params_t TaskDeviceParams;
306 Вызывает iree_hal_task_device_params_initialize(&TaskDeviceParams)
308 Объявляет — const iree_hal_executable_library_query_fn_t Libraries[] = { (iree_hal_executable_library_query_fn_t)InLibraryQueryFuntionPointer };
309 Объявляет — iree_hal_executable_loader_t* LibraryLoader = NULL;
310 Если (iree_status_is_ok(Status))
311   Записывает в Status значение iree_hal_static_library_loader_create(IREE_ARRAYSIZE(Libraries), Libraries, iree_hal_executable_import_provider_null(), GetHostAllocator(), &LibraryLoader)
312   Если (!iree_status_is_ok(Status))
314     Вызывает Private::PrintIREEError("CPU Task instance: Failed to create the static library loader", Status)
315     Записывает в LibraryLoader значение NULL
319 Объявляет — iree_string_view_t Identifier = iree_make_cstring_view("local-task");
320 Объявляет — iree_hal_allocator_t* DeviceAllocator = NULL;
321 Если (iree_status_is_ok(Status))
322   Записывает в Status значение iree_hal_allocator_create_heap(Identifier, GetHostAllocator(), GetHostAllocator(), &DeviceAllocator)
323   Если (!iree_status_is_ok(Status))
325     Вызывает Private::PrintIREEError("CPU Task instance: Failed to create the heap allocator", Status)
326     Записывает в DeviceAllocator значение NULL
330 Если (iree_status_is_ok(Status))
331   Записывает в Status значение iree_hal_task_device_create( Identifier, &TaskDeviceParams, TaskExecutors.Num(), TaskExecutors.GetData(), /*loader_count=*/1, &LibraryLoader, DeviceAllocator, GetHostAllocator(), OutDevice)
341   Если (!iree_status_is_ok(Status))
343     Вызывает Private::PrintIREEError("CPU Task instance: Failed to create the task device", Status)
347 Если (DeviceAllocator)
347   Вызывает iree_hal_allocator_release(DeviceAllocator)
348 Если (LibraryLoader)
348   Вызывает iree_hal_executable_loader_release(LibraryLoader)
350 Объявляет — bool bResult = iree_status_is_ok(Status);
351 Вызывает iree_status_free(Status)
353 Возвращает bResult
```

<a id="sym-278289"></a>

## UE::NNERuntimeIREE::Private::FInstance::CreateSession

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 356 · function

```
bool UE::NNERuntimeIREE::Private::FInstance::CreateSession(iree_hal_device_t * InDevice,iree_runtime_session_t ** OutSession)
```

AST · строки 356–388

```
358 Объявляет — FScopeLock ScopeLock(&CriticalSection);
360 Вызывает check(InDevice)
361 Вызывает check(OutSession)
363 Объявляет — iree_status_t Status = iree_ok_status();
364 Вызывает check(iree_status_is_ok(Status))
366 Объявляет — iree_runtime_session_options_t SessionOptions;
367 Вызывает iree_runtime_session_options_initialize(&SessionOptions)
369 Объявляет — iree_runtime_session_t* Session = nullptr;
370 Записывает в Status значение iree_runtime_session_create_with_device(Instance, &SessionOptions, InDevice, GetHostAllocator(), &Session)
371 Если (!iree_status_is_ok(Status))
373   Вызывает Private::PrintIREEError("Failed to create the session", Status)
375   Если (Session)
377     Вызывает iree_runtime_session_release(Session)
380   Вызывает iree_status_free(Status)
381   Возвращает false
384 Записывает в *OutSession значение Session
386 Вызывает iree_status_free(Status)
387 Возвращает true
```

<a id="sym-278290"></a>

## UE::NNERuntimeIREE::Private::FInstance::GetHostAllocator

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 390 · function

```
iree_allocator_t UE::NNERuntimeIREE::Private::FInstance::GetHostAllocator()
```

AST · строки 390–394

```
392 Объявляет — FScopeLock ScopeLock(&CriticalSection);
393 Возвращает iree_runtime_instance_host_allocator(Instance)
```

<a id="sym-278291"></a>

## UE::NNERuntimeIREE::Private::FModule::FModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 408 · function

```
UE::NNERuntimeIREE::Private::FModule::FModule(TSharedRef<FInstance> InInstance,TSharedRef<UE::NNE::FSharedModelData> InModelData,iree_vm_module_t * InModule,TConstArrayView<UE::NNERuntimeIREE::FFunctionMetaData> InFunctionMetaData)
```

AST · строки 408–414

```
409 Инициализирует — : Instance(InInstance), ModelData(InModelData), Module(InModule), FunctionMetaData(InFunctionMetaData)
411 Вызывает check(!ModelData->GetView().IsEmpty())
412 Вызывает check(InModule)
413 Вызывает check(!InFunctionMetaData.IsEmpty())
```

<a id="sym-278292"></a>

## UE::NNERuntimeIREE::Private::FModule::~FModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 417 · function

```
UE::NNERuntimeIREE::Private::FModule::~FModule()
```

Передаёт управление iree_vm_module_release с аргументами Module. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает iree_vm_module_release(Module)
```

<a id="sym-278293"></a>

## UE::NNERuntimeIREE::Private::FModule::GetVmfbAsModelData

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 422 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UE::NNERuntimeIREE::Private::FModule::GetVmfbAsModelData(const FString & InVmfbPath)
```

AST · строки 422–443

```
424 Вызывает check(!InVmfbPath.IsEmpty())
426 Объявляет — TUniquePtr<FArchive> Reader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*InVmfbPath));
427 Если (!Reader)
429   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU module: Failed to open the vmfb data file '%ls'", *InVmfbPath)
430   Возвращает {}
432 Объявляет — int64 DataSize = Reader->TotalSize();
433 Если (DataSize < 1)
435   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU module: vmfb data file '%ls' is empty", *InVmfbPath)
436   Возвращает {}
439 Объявляет — void* Data = FMemory::Malloc(DataSize, IREE_HAL_HEAP_BUFFER_ALIGNMENT);
440 Вызывает Reader->Serialize(Data, DataSize)
442 Возвращает MakeShared<UE::NNE::FSharedModelData>(FSharedBuffer::TakeOwnership(Data, DataSize, FMemory::Free), IREE_HAL_HEAP_BUFFER_ALIGNMENT)
```

<a id="sym-278294"></a>

## UE::NNERuntimeIREE::Private::FModule::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 445 · function

```
TSharedPtr<FModule> UE::NNERuntimeIREE::Private::FModule::Make(const FString & InVmfbPath,TSharedRef<UE::NNE::FSharedModelData> ModelData,const FModuleMetaData & InModuleMetaData)
```

AST · строки 445–470

```
447 Вызывает check(!InVmfbPath.IsEmpty())
448 Вызывает check(!InModuleMetaData.FunctionMetaData.IsEmpty())
450 Если (Modules.Contains(InVmfbPath) && Modules[InVmfbPath].IsValid())
452   Возвращает Modules[InVmfbPath].Pin()
455 Объявляет — TSharedPtr<FInstance> Instance = FInstance::GetInstance();
456 Если (!Instance.IsValid())
458   Возвращает TSharedPtr<FModule>()
461 Объявляет — iree_vm_module_t* Module = nullptr;
462 Если (!Instance->CreateModule(ModelData->GetView(), &Module))
464   Возвращает TSharedPtr<FModule>()
467 Объявляет — TSharedPtr<FModule> Result = TSharedPtr<FModule>(new FModule(Instance.ToSharedRef(), ModelData, Module, InModuleMetaData.FunctionMetaData));
468 Вызывает Modules.Add(InVmfbPath, Result)
469 Возвращает Result
```

<a id="sym-278295"></a>

## UE::NNERuntimeIREE::Private::FModule::AppendToSession

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 472 · function

```
bool UE::NNERuntimeIREE::Private::FModule::AppendToSession(iree_runtime_session_t * InSession)
```

AST · строки 472–489

```
474 Вызывает check(InSession)
476 Объявляет — iree_status_t Status = iree_ok_status();
477 Вызывает check(iree_status_is_ok(Status))
479 Записывает в Status значение iree_runtime_session_append_module(InSession, Module)
480 Если (!iree_status_is_ok(Status))
482   Вызывает PrintIREEError("CPU module: Failed to append the module to the session", Status)
483   Вызывает iree_status_free(Status)
484   Возвращает false
487 Вызывает iree_status_free(Status)
488 Возвращает true
```

<a id="sym-278296"></a>

## UE::NNERuntimeIREE::Private::FModule::GetFunctionMetaDataView

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 491 · function

```
TConstArrayView<UE::NNERuntimeIREE::FFunctionMetaData> UE::NNERuntimeIREE::Private::FModule::GetFunctionMetaDataView()
```

AST · строки 491–494

```
493 Возвращает FunctionMetaData
```

<a id="sym-278297"></a>

## UE::NNERuntimeIREE::Private::FModule::GetFunctionByName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 496 · function

```
bool UE::NNERuntimeIREE::Private::FModule::GetFunctionByName(const FString & InFunctionName,iree_vm_function_t * OutFunction)
```

AST · строки 496–528

```
498 Объявляет — iree_status_t Status = iree_ok_status();
500 Объявляет — bool bFound = false;
501 Объявляет — iree_host_size_t Ordinal = 0;
502 Объявляет — iree_vm_function_t Function;
503 Тело цикла — do
505   Записывает в Status значение iree_vm_module_lookup_function_by_ordinal(Module, IREE_VM_FUNCTION_LINKAGE_EXPORT, Ordinal, &Function)
506   Если (iree_status_is_ok(Status))
508     Операция — Ordinal++
509     Объявляет — iree_string_view_t FunctionNameView = iree_vm_function_name(&Function);
510     Объявляет — FString FunctionName = FString::ConstructFromPtrSize(FunctionNameView.data, FunctionNameView.size);
511     Если (FunctionName.Equals(InFunctionName))
513       Записывает в bFound значение true
514       Выходит из ближайшего цикла или switch — break;
503 Условие продолжения — (iree_status_is_ok(Status))
519 Если (!bFound)
521   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU module: Failed to find the module function %ls", *InFunctionName)
522   Вызывает iree_status_free(Status)
523   Возвращает false
526 Записывает в *OutFunction значение Function
527 Возвращает true
```

<a id="sym-278298"></a>

## UE::NNERuntimeIREE::CPU::Private::FLibrary::FLibrary

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 543 · function

```
UE::NNERuntimeIREE::CPU::Private::FLibrary::FLibrary(void * InLibrary)
```

AST · строки 543–546

```
543 Инициализирует — : Library(InLibrary)
545 Вызывает check(InLibrary)
```

<a id="sym-278299"></a>

## UE::NNERuntimeIREE::CPU::Private::FLibrary::~FLibrary

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 549 · function

```
UE::NNERuntimeIREE::CPU::Private::FLibrary::~FLibrary()
```

Передаёт управление FPlatformProcess::FreeDllHandle с аргументами Library. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает FPlatformProcess::FreeDllHandle(Library)
```

<a id="sym-278300"></a>

## UE::NNERuntimeIREE::CPU::Private::FLibrary::GetLibrary

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 554 · function

```
TSharedPtr<FLibrary> UE::NNERuntimeIREE::CPU::Private::FLibrary::GetLibrary(const FString & InLibraryPath,const FString & InLibraryName)
```

AST · строки 554–585

```
556 Вызывает check(!InLibraryName.IsEmpty())
558 Объявляет — FString CombinedPath = FPaths::Combine(InLibraryPath, InLibraryName);
559 Если (Libraries.Contains(CombinedPath) && Libraries[CombinedPath].IsValid())
561   Возвращает Libraries[CombinedPath].Pin()
564 Ветка препроцессора — #ifdef NNE_RUNTIME_IREE_USE_COMBINED_LIB_PATH
565   Объявляет — void* Library = FPlatformProcess::GetDllHandle(*CombinedPath);
566   Если (!Library)
568     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU library: Failed to load the shared library '%ls'", *CombinedPath)
569     Возвращает TSharedPtr<FLibrary>()
571   Ветка препроцессора — #else
572     Вызывает FPlatformProcess::PushDllDirectory(*InLibraryPath)
573     Объявляет — void* Library = FPlatformProcess::GetDllHandle(*InLibraryName);
574     Вызывает FPlatformProcess::PopDllDirectory(*InLibraryPath)
575     Если (!Library)
577       Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU library: Failed to load the shared library '%ls' from '%ls'", *InLibraryName, *InLibraryPath)
578       Возвращает TSharedPtr<FLibrary>()
582 Объявляет — TSharedPtr<FLibrary> Result = TSharedPtr<FLibrary>(new FLibrary(Library));
583 Вызывает Libraries.Add(CombinedPath, Result)
584 Возвращает Result
```

<a id="sym-278301"></a>

## UE::NNERuntimeIREE::CPU::Private::FLibrary::GetFunctionPointer

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 587 · function

```
bool UE::NNERuntimeIREE::CPU::Private::FLibrary::GetFunctionPointer(const FString & InFunctionName,void ** OutFunctionPointer) const
```

AST · строки 587–597

```
589 Объявляет — void* Result = FPlatformProcess::GetDllExport(Library, *InFunctionName);
590 Если (Result)
592   Записывает в *OutFunctionPointer значение Result
593   Возвращает true
595 Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU library: Failed to get the function %ls", *InFunctionName)
596 Возвращает false
```

<a id="sym-278302"></a>

## UE::NNERuntimeIREE::CPU::Private::FDevice::FDevice

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 609 · function

```
UE::NNERuntimeIREE::CPU::Private::FDevice::FDevice(TSharedRef<UE::NNERuntimeIREE::Private::FInstance> InInstance,TSharedRef<FLibrary> InLibrary,iree_hal_device_t * InDevice)
```

AST · строки 609–612

```
609 Инициализирует — : Instance(InInstance), Library(InLibrary), Device(InDevice)
611 Вызывает check(InDevice)
```

<a id="sym-278303"></a>

## UE::NNERuntimeIREE::CPU::Private::FDevice::~FDevice

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 615 · function

```
UE::NNERuntimeIREE::CPU::Private::FDevice::~FDevice()
```

Передаёт управление iree_hal_device_release с аргументами Device. Сам вызов записан как отдельная инструкция.

AST · строки 615–618

```
617 Вызывает iree_hal_device_release(Device)
```

<a id="sym-278304"></a>

## UE::NNERuntimeIREE::CPU::Private::FDevice::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 620 · function

```
TSharedPtr<FDevice> UE::NNERuntimeIREE::CPU::Private::FDevice::Make(UE::NNERuntimeIREE::Private::FEnvironment & InEnvironment,const FString & InLibraryPath,const FString & InLibraryName,const FString & LibraryQueryFunctionName)
```

AST · строки 620–671

```
622 Вызывает check(!InLibraryName.IsEmpty())
623 Вызывает check(!LibraryQueryFunctionName.IsEmpty())
625 Объявляет — FString CombinedPathPlusFunction = FPaths::Combine(InLibraryPath, InLibraryName) + "::" + LibraryQueryFunctionName;
626 Если (Devices.Contains(CombinedPathPlusFunction) && Devices[CombinedPathPlusFunction].IsValid())
628   Возвращает Devices[CombinedPathPlusFunction].Pin()
631 Объявляет — TSharedPtr<FLibrary> Library = FLibrary::GetLibrary(InLibraryPath, InLibraryName);
632 Если (!Library.IsValid())
634   Возвращает TSharedPtr<FDevice>()
637 Объявляет — void* LibraryQueryFunctionPointer = nullptr;
638 Вызывает Library->GetFunctionPointer(LibraryQueryFunctionName, &LibraryQueryFunctionPointer)
639 Если (!LibraryQueryFunctionPointer)
641   Возвращает TSharedPtr<FDevice>()
644 Объявляет — TSharedPtr<UE::NNERuntimeIREE::Private::FInstance> Instance = UE::NNERuntimeIREE::Private::FInstance::GetInstance();
645 Если (!Instance.IsValid())
647   Возвращает TSharedPtr<FDevice>()
650 Объявляет — iree_hal_device_t* Device = nullptr;
651 Если (InEnvironment.GetConfig().ThreadingOptions.bIsSingleThreaded)
653   Если (!Instance->CreateSyncDevice(LibraryQueryFunctionPointer, &Device))
655     Возвращает TSharedPtr<FDevice>()
658 Иначе
660   Если (!Instance->CreateTaskDevice(InEnvironment, LibraryQueryFunctionPointer, &Device))
662     Возвращает TSharedPtr<FDevice>()
666 Вызывает check(Device)
668 Объявляет — TSharedPtr<FDevice> Result = TSharedPtr<FDevice>(new FDevice(Instance.ToSharedRef(), Library.ToSharedRef(), Device));
669 Вызывает Devices.Add(CombinedPathPlusFunction, Result)
670 Возвращает Result
```

<a id="sym-278305"></a>

## UE::NNERuntimeIREE::CPU::Private::FDevice::CreateSession

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 673 · function

```
bool UE::NNERuntimeIREE::CPU::Private::FDevice::CreateSession(iree_runtime_session_t ** OutSession)
```

Возвращает результат Instance->CreateSession с аргументами Device, OutSession. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–676

```
675 Возвращает Instance->CreateSession(Device, OutSession)
```

<a id="sym-278306"></a>

## UE::NNERuntimeIREE::CPU::Private::FDevice::GetDeviceAllocator

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 678 · function

```
iree_hal_allocator_t * UE::NNERuntimeIREE::CPU::Private::FDevice::GetDeviceAllocator()
```

Возвращает результат iree_hal_device_allocator с аргументами Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает iree_hal_device_allocator(Device)
```

<a id="sym-278307"></a>

## UE::NNERuntimeIREE::CPU::Private::FDevice::GetHostAllocator

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 683 · function

```
iree_allocator_t UE::NNERuntimeIREE::CPU::Private::FDevice::GetHostAllocator()
```

Возвращает результат iree_hal_device_host_allocator с аргументами Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–686

```
685 Возвращает iree_hal_device_host_allocator(Device)
```

<a id="sym-278308"></a>

## UE::NNERuntimeIREE::CPU::Private::FDevice::CopyFromBuffer

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 688 · function

```
iree_status_t UE::NNERuntimeIREE::CPU::Private::FDevice::CopyFromBuffer(iree_hal_buffer_t * Source,void * Target,iree_device_size_t CopySizeInBytes)
```

AST · строки 688–691

```
690 Возвращает iree_hal_device_transfer_d2h(Device, Source, 0, Target, CopySizeInBytes, IREE_HAL_TRANSFER_BUFFER_FLAG_DEFAULT, iree_infinite_timeout())
```

<a id="sym-278309"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::FSession

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 708 · function

```
UE::NNERuntimeIREE::CPU::Private::FSession::FSession(TSharedRef<FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule,iree_runtime_session_t * InSession,const iree_runtime_call_t & InCall,TConstArrayView<UE::NNE::FTensorDesc> InInputTensorDescs,TConstArrayView<UE::NNE::FTensorDesc> InOutputTensorDescs)
```

AST · строки 708–715

```
709 Инициализирует — : Device(InDevice), Module(InModule), Session(InSession), Call(InCall), InputTensorDescs(InInputTensorDescs), OutputTensorDescs(InOutputTensorDescs)
711 Вызывает check(InSession)
712 Вызывает check(!InputTensorDescs.IsEmpty())
713 Вызывает PreviousInputBindings.SetNum(InputTensorDescs.Num())
714 Вызывает iree_vm_list_resize(iree_runtime_call_inputs(&Call), InputTensorDescs.Num())
```

<a id="sym-278310"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::~FSession

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 721 · function

```
UE::NNERuntimeIREE::CPU::Private::FSession::~FSession()
```

AST · строки 721–725

```
723 Вызывает iree_runtime_call_deinitialize(&Call)
724 Вызывает iree_runtime_session_release(Session)
```

<a id="sym-278311"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 727 · function

```
TSharedPtr<FSession> UE::NNERuntimeIREE::CPU::Private::FSession::Make(TSharedRef<FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

AST · строки 727–782

```
729 Вызывает check(!InModule->GetFunctionMetaDataView().IsEmpty())
731 Объявляет — iree_runtime_session_t* Session = nullptr;
732 Если (!InDevice->CreateSession(&Session))
734   Возвращает TSharedPtr<FSession>()
737 Если (!InModule->AppendToSession(Session))
739   Вызывает iree_runtime_session_release(Session)
740   Возвращает TSharedPtr<FSession>()
743 Объявляет — iree_status_t Status = iree_ok_status();
744 Вызывает check(iree_status_is_ok(Status))
746 Объявляет — FString MainFunctionName = InModule->GetFunctionMetaDataView()[0].Name;
747 Объявляет — iree_vm_function_t MainFunction;
748 Если (!InModule->GetFunctionByName(MainFunctionName, &MainFunction))
750   Вызывает iree_runtime_session_release(Session)
751   Вызывает iree_status_free(Status)
752   Возвращает TSharedPtr<FSession>()
755 Объявляет — iree_host_size_t NumInputs = 0;
756 Объявляет — iree_host_size_t NumOutputs = 0;
757 Объявляет — iree_vm_function_signature_t Signature = iree_vm_function_signature(&MainFunction);
758 Записывает в Status значение iree_vm_function_call_count_arguments_and_results(&Signature, &NumInputs, &NumOutputs)
759 Объявляет — TConstArrayView<UE::NNE::FTensorDesc> InputTensorDescs = InModule->GetFunctionMetaDataView()[0].InputDescs;
760 Объявляет — TConstArrayView<UE::NNE::FTensorDesc> OutputTensorDescs = InModule->GetFunctionMetaDataView()[0].OutputDescs;
761 Если (!iree_status_is_ok(Status) || NumInputs != InputTensorDescs.Num() || NumOutputs != OutputTensorDescs.Num())
763   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Function signature mismatch in function %ls", *MainFunctionName)
764   Вызывает iree_runtime_session_release(Session)
765   Вызывает iree_status_free(Status)
766   Возвращает TSharedPtr<FSession>()
769 Объявляет — iree_runtime_call_t Call;
770 Записывает в Status значение iree_runtime_call_initialize(Session, MainFunction, &Call)
771 Если (!iree_status_is_ok(Status))
773   Вызывает UE::NNERuntimeIREE::Private::PrintIREEError("CPU session: Failed to initialize the session call", Status)
774   Вызывает iree_runtime_session_release(Session)
775   Вызывает iree_status_free(Status)
776   Возвращает TSharedPtr<FSession>()
779 Объявляет — TSharedPtr<FSession> Result = TSharedPtr<FSession>(new FSession(InDevice, InModule, Session, Call, InputTensorDescs, OutputTensorDescs));
780 Вызывает iree_status_free(Status)
781 Возвращает Result
```

<a id="sym-278312"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::GetInputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 784 · function

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::CPU::Private::FSession::GetInputTensorDescs() const
```

AST · строки 784–787

```
786 Возвращает InputTensorDescs
```

<a id="sym-278313"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 789 · function

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::CPU::Private::FSession::GetOutputTensorDescs() const
```

AST · строки 789–792

```
791 Возвращает OutputTensorDescs
```

<a id="sym-278314"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::GetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 794 · function

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::CPU::Private::FSession::GetInputTensorShapes() const
```

AST · строки 794–797

```
796 Возвращает InputTensorShapes
```

<a id="sym-278315"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 799 · function

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::CPU::Private::FSession::GetOutputTensorShapes() const
```

AST · строки 799–802

```
801 Возвращает OutputTensorShapes
```

<a id="sym-278316"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::SetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 804 · function

```
ESetInputTensorShapesStatus UE::NNERuntimeIREE::CPU::Private::FSession::SetInputTensorShapes(TConstArrayView<UE::NNE::FTensorShape> InInputShapes)
```

AST · строки 804–840

```
807 Вызывает OutputTensorShapes.Reset()
808 Объявляет — bool bAllOutputShapeAreConcrete = true;
809 Цикл — for (int32 i = 0; i < OutputTensorDescs.Num(); i++)
811   Обновляет bAllOutputShapeAreConcrete операцией &= с OutputTensorDescs[i].GetShape().IsConcrete()
813 Если (bAllOutputShapeAreConcrete)
815   Цикл — for (int32 i = 0; i < OutputTensorDescs.Num(); i++)
817     Вызывает OutputTensorShapes.Add(UE::NNE::FTensorShape::MakeFromSymbolic(OutputTensorDescs[i].GetShape()))
821 Вызывает InputTensorShapes.Reset(InInputShapes.Num())
822 Если (InInputShapes.Num() != InputTensorDescs.Num())
824   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Number of input shapes does not match number of input tensors")
825   Возвращает ESetInputTensorShapesStatus::Fail
828 Цикл — for (int32 i = 0; i < InInputShapes.Num(); ++i)
830   Объявляет — const UE::NNE::FTensorDesc SymbolicDesc = InputTensorDescs[i];
831   Если (!InInputShapes[i].IsCompatibleWith(SymbolicDesc.GetShape()))
833     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Input shape does not match input tensor %ls of index %d", *SymbolicDesc.GetName(), i)
834     Возвращает ESetInputTensorShapesStatus::Fail
837 Записывает в InputTensorShapes значение InInputShapes
839 Возвращает ESetInputTensorShapesStatus::Ok
```

<a id="sym-278317"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::RunSyncCPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 842 · function

```
ERunSyncStatus UE::NNERuntimeIREE::CPU::Private::FSession::RunSyncCPU(TConstArrayView<UE::NNE::FTensorBindingCPU> InInputBindings,TConstArrayView<UE::NNE::FTensorBindingCPU> InOutputBindings)
```

AST · строки 842–900

```
844 Вызывает LLM_SCOPE_BYTAG(NNERuntimeIREE_Cpu)
845 Вызывает SCOPED_NAMED_EVENT_TEXT("NNERuntimeIREE::CPU::RunSync", FColor::Magenta)
847 Если (InputTensorShapes.IsEmpty())
849   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Input shapes are not set, please call SetInputTensorShapes.")
850   Возвращает ERunSyncStatus::Fail
852 Если (InInputBindings.Num() != InputTensorShapes.Num())
854   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Input bindings need to match input tensor descriptor count (got %d, expected %d).", InInputBindings.Num(), InputTensorShapes.Num())
855   Возвращает ERunSyncStatus::Fail
857 Если (!InOutputBindings.IsEmpty() && InOutputBindings.Num() != OutputTensorDescs.Num())
859   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Output binding can be empty or needs to match output tensor descriptor count (got %d, expected %d).", InOutputBindings.Num(), OutputTensorDescs.Num())
860   Возвращает ERunSyncStatus::Fail
863 Цикл — for (int32 i = 0; i < InInputBindings.Num(); i++)
865   Если (!InInputBindings[i].Data && InInputBindings[i].SizeInBytes != 0)
867     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Binding input tensor %d is not set but given size is non-zero %lld.", i, InInputBindings[i].SizeInBytes)
868     Возвращает ERunSyncStatus::Fail
870   Если (InInputBindings[i].SizeInBytes != (InputTensorShapes[i].Volume() * InputTensorDescs[i].GetElementByteSize()))
872     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Binding input tensor %d size does not match size given by tensor descriptor (got %lld, expected %lld).", i, InInputBindings[i].SizeInBytes, InputTensorShapes[i].Volume() * InputTensorDescs[i].GetElementByteSize())
873     Возвращает ERunSyncStatus::Fail
875   Если (FMath::Modulo<uint64>((uint64)InInputBindings[i].Data, IREE_HAL_HEAP_BUFFER_ALIGNMENT) != 0)
877     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Input bindings memory need to be aligned with %d bytes", IREE_HAL_HEAP_BUFFER_ALIGNMENT)
878     Возвращает ERunSyncStatus::Fail
882 Цикл — for (int32 i = 0; i < InOutputBindings.Num(); i++)
884   Если (InOutputBindings[i].Data && FMath::Modulo<uint64>((uint64)InOutputBindings[i].Data, IREE_HAL_HEAP_BUFFER_ALIGNMENT) != 0)
886     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "CPU session: Output bindings memory need to be aligned with %d bytes", IREE_HAL_HEAP_BUFFER_ALIGNMENT)
887     Возвращает ERunSyncStatus::Fail
891 Объявляет — iree_status_t Status = RunSyncCPUInternal(InInputBindings, InOutputBindings);
893 Если (!iree_status_is_ok(Status))
895   Вызывает UE::NNERuntimeIREE::Private::PrintIREEError("CPU session: RunSyncCPU failed", Status)
896   Вызывает iree_status_free(Status)
897   Возвращает ERunSyncStatus::Fail
899 Возвращает ERunSyncStatus::Ok
```

<a id="sym-278318"></a>

## UE::NNERuntimeIREE::CPU::Private::FSession::RunSyncCPUInternal

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 904 · function

```
iree_status_t UE::NNERuntimeIREE::CPU::Private::FSession::RunSyncCPUInternal(TConstArrayView<UE::NNE::FTensorBindingCPU> InInputBindings,TConstArrayView<UE::NNE::FTensorBindingCPU> InOutputBindings)
```

AST · строки 904–1020

```
906 Объявляет — iree_hal_allocator_t *DeviceAllocator = Device->GetDeviceAllocator();
907 Объявляет — iree_allocator_t HostAllocator = Device->GetHostAllocator();
908 Объявляет — iree_vm_list_t *Inputs = iree_runtime_call_inputs(&Call);
909 Объявляет — iree_vm_list_t *Outputs = iree_runtime_call_outputs(&Call);
910 Вызывает check(PreviousInputBindings.Num() == InInputBindings.Num())
911 Вызывает check(iree_vm_list_size(Inputs) == InInputBindings.Num())
912 Цикл — for (int32 i = 0; i < InInputBindings.Num(); i++)
916   Если (PreviousInputBindings[i].Data != InInputBindings[i].Data || PreviousInputBindings[i].SizeInBytes != InInputBindings[i].SizeInBytes)
922     Объявляет — const iree_hal_memory_type_t HEAP_MEMORY_TYPE = IREE_HAL_MEMORY_TYPE_HOST_VISIBLE;
923     Объявляет — const iree_hal_buffer_usage_t HEAP_BUFFER_USAGE = IREE_HAL_BUFFER_USAGE_MAPPING_SCOPED | IREE_HAL_BUFFER_USAGE_MAPPING_PERSISTENT | IREE_HAL_BUFFER_USAGE_MAPPING_ACCESS_RANDOM | IREE_HAL_BUFFER_USAGE_TRANSFER;
929     Объявляет — iree_hal_buffer_t* Buffer = nullptr;
930     Вызывает IREE_RETURN_IF_ERROR( iree_hal_heap_buffer_wrap(iree_hal_buffer_placement_undefined(), IREE_HAL_MEMORY_TYPE_DEVICE_LOCAL | HEAP_MEMORY_TYPE, IREE_HAL_MEMORY_ACCESS_READ, IREE_HAL_BUFFER_USAGE_DEFAULT | HEAP_BUFFER_USAGE, InInputBindings[i].SizeInBytes, iree_make_byte_span(InInputBindings[i].Data, InInputBindings[i].SizeInBytes), iree_hal_buffer_release_callback_null(), HostAllocator, &Buffer), "heap buffer wrap failed")
942     Объявляет — iree_hal_dim_t Shape[UE::NNE::FTensorShape::MaxRank];
943     Цикл — for (int32 j = 0; j < InputTensorShapes[i].Rank(); j++)
945       Записывает в Shape[j] значение InputTensorShapes[i].GetData()[j]
947     Объявляет — ENNETensorDataType NNEType = InputTensorDescs[i].GetDataType();
948     Объявляет — iree_hal_element_types_t IREEType = UE::NNERuntimeIREE::Private::NNEToIREEType(NNEType);
949     Объявляет — iree_hal_buffer_view_t* BufferView = nullptr;
950     Вызывает IREE_RETURN_AND_EVAL_IF_ERROR(iree_hal_buffer_release(Buffer), iree_hal_buffer_view_create(Buffer, InputTensorShapes[i].Rank(), Shape, IREEType, IREE_HAL_ENCODING_TYPE_DENSE_ROW_MAJOR, HostAllocator, &BufferView), "creation of input BufferView failed")
956     Вызывает iree_hal_buffer_release(Buffer)
958     Объявляет — iree_vm_ref_t BufferViewRef = {0};
960     Вызывает IREE_RETURN_AND_EVAL_IF_ERROR(iree_hal_buffer_view_release(BufferView), iree_vm_ref_wrap_assign(BufferView, iree_hal_buffer_view_type(), &BufferViewRef), "wrap assignment of BufferView failed")
964     Вызывает IREE_RETURN_AND_EVAL_IF_ERROR(iree_vm_ref_release(&BufferViewRef), iree_vm_list_set_ref_move(Inputs, i, &BufferViewRef), "set BufferView to input list failed")
967     Записывает в PreviousInputBindings[i] значение InInputBindings[i]
972 Вызывает iree_vm_list_clear(Outputs)
974 Вызывает IREE_RETURN_IF_ERROR( iree_runtime_call_invoke(&Call, 0), "UE::NNERuntimeIREE::CPU::Private::FSession failed to call the model function")
978 Вызывает check(iree_vm_list_size(Outputs) == OutputTensorDescs.Num())
979 Вызывает check(OutputTensorShapes.Num() == 0 || OutputTensorShapes.Num() == OutputTensorDescs.Num())
980 Если (OutputTensorShapes.Num() == 0 && OutputTensorDescs.Num() > 0)
982   Вызывает OutputTensorShapes.SetNum(OutputTensorDescs.Num())
984 Вызывает check(OutputTensorShapes.Num() == OutputTensorDescs.Num())
985 Вызывает check(InOutputBindings.IsEmpty() || InOutputBindings.Num() == OutputTensorDescs.Num())
987 Цикл — for (int32 i = 0; i < OutputTensorDescs.Num(); i++)
989   Объявляет — iree_hal_buffer_view_t* BufferView = nullptr;
990   Вызывает IREE_RETURN_IF_ERROR( iree_runtime_call_outputs_pop_front_buffer_view(&Call, &BufferView), "failed to get output at index %d", i)
993   Объявляет — iree_host_size_t Rank = iree_hal_buffer_view_shape_rank(BufferView);
994   Объявляет — const iree_hal_dim_t* Dims = iree_hal_buffer_view_shape_dims(BufferView);
995   Если (!UE::NNERuntimeIREE::Private::ShapeEqualDims(OutputTensorShapes[i], Dims, Rank))
997     Записывает в OutputTensorShapes[i] значение UE::NNERuntimeIREE::Private::DimsToShape(Dims, Rank)
1000   Объявляет — const uint64 DataSizeInBytes = iree_hal_buffer_view_byte_length(BufferView);
1004   Если (!InOutputBindings.IsEmpty() && InOutputBindings[i].Data && DataSizeInBytes <= InOutputBindings[i].SizeInBytes)
1006     Объявляет — iree_hal_buffer_t* Buffer = iree_hal_buffer_view_buffer(BufferView);
1007     Если (!Buffer)
1009       Вызывает iree_hal_buffer_view_release(BufferView)
1010       Возвращает iree_make_status(IREE_STATUS_UNKNOWN, "Failed to get the result buffer")
1013     Вызывает IREE_RETURN_AND_EVAL_IF_ERROR(iree_hal_buffer_view_release(BufferView), Device->CopyFromBuffer(Buffer, InOutputBindings[i].Data, DataSizeInBytes), "Copy to the output buffer failed")
1017   Вызывает iree_hal_buffer_view_release(BufferView)
1019 Возвращает iree_ok_status()
```

<a id="sym-278319"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::FModelInstance

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1024 · function

```
UE::NNERuntimeIREE::CPU::FModelInstance::FModelInstance(TSharedRef<UE::NNERuntimeIREE::CPU::Private::FSession> InSession)
```

AST · строки 1024–1027

```
1024 Инициализирует — : Session(InSession)
1025 Пустое тело функции.
```

<a id="sym-278320"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1029 · function

```
TSharedPtr<FModelInstance> UE::NNERuntimeIREE::CPU::FModelInstance::Make(TSharedRef<UE::NNERuntimeIREE::CPU::Private::FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

AST · строки 1029–1038

```
1031 Объявляет — TSharedPtr<Private::FSession> Session = Private::FSession::Make(InDevice, InModule);
1032 Если (!Session.IsValid())
1034   Возвращает TSharedPtr<FModelInstance>()
1037 Возвращает TSharedPtr<FModelInstance>(new FModelInstance(Session.ToSharedRef()))
```

<a id="sym-278321"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::GetInputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1040 · function

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::CPU::FModelInstance::GetInputTensorDescs() const
```

Возвращает результат Session->GetInputTensorDescs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1043

```
1042 Возвращает Session->GetInputTensorDescs()
```

<a id="sym-278322"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1045 · function

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::CPU::FModelInstance::GetOutputTensorDescs() const
```

Возвращает результат Session->GetOutputTensorDescs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1045–1048

```
1047 Возвращает Session->GetOutputTensorDescs()
```

<a id="sym-278323"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::GetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1050 · function

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::CPU::FModelInstance::GetInputTensorShapes() const
```

Возвращает результат Session->GetInputTensorShapes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1050–1053

```
1052 Возвращает Session->GetInputTensorShapes()
```

<a id="sym-278324"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1055 · function

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::CPU::FModelInstance::GetOutputTensorShapes() const
```

Возвращает результат Session->GetOutputTensorShapes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1058

```
1057 Возвращает Session->GetOutputTensorShapes()
```

<a id="sym-278325"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::SetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1060 · function

```
FModelInstance::ESetInputTensorShapesStatus UE::NNERuntimeIREE::CPU::FModelInstance::SetInputTensorShapes(TConstArrayView<UE::NNE::FTensorShape> InInputShapes)
```

Возвращает результат Session->SetInputTensorShapes с аргументами InInputShapes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1063

```
1062 Возвращает Session->SetInputTensorShapes(InInputShapes)
```

<a id="sym-278326"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::RunSync

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1065 · function

```
FModelInstance::ERunSyncStatus UE::NNERuntimeIREE::CPU::FModelInstance::RunSync(TConstArrayView<UE::NNE::FTensorBindingCPU> InInputBindings,TConstArrayView<UE::NNE::FTensorBindingCPU> InOutputBindings)
```

Возвращает результат Session->RunSyncCPU с аргументами InInputBindings, InOutputBindings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1065–1068

```
1067 Возвращает Session->RunSyncCPU(InInputBindings, InOutputBindings)
```

<a id="sym-278327"></a>

## UE::NNERuntimeIREE::CPU::FModel::FModel

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1070 · function

```
UE::NNERuntimeIREE::CPU::FModel::FModel(TSharedRef<UE::NNERuntimeIREE::CPU::Private::FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

AST · строки 1070–1073

```
1070 Инициализирует — : Device(InDevice), Module(InModule)
1071 Пустое тело функции.
```

<a id="sym-278328"></a>

## UE::NNERuntimeIREE::CPU::FModel::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1075 · function

```
TSharedPtr<FModel> UE::NNERuntimeIREE::CPU::FModel::Make(UE::NNERuntimeIREE::Private::FEnvironment & InEnvironment,const FString & InDirPath,const FString & InSharedLibraryFileName,const FString & InVmfbFileName,const FString & InLibraryQueryFunctionName,const FModuleMetaData & InModuleMetaData)
```

AST · строки 1075–1102

```
1077 Вызывает check(!InSharedLibraryFileName.IsEmpty())
1078 Вызывает check(!InVmfbFileName.IsEmpty())
1079 Вызывает check(!InLibraryQueryFunctionName.IsEmpty())
1080 Вызывает check(!InModuleMetaData.FunctionMetaData.IsEmpty())
1082 Объявляет — TSharedPtr<Private::FDevice> Device = Private::FDevice::Make(InEnvironment, InDirPath, InSharedLibraryFileName, InLibraryQueryFunctionName);
1083 Если (!Device.IsValid())
1085   Возвращает {}
1088 Объявляет — const FString CombinedPath = FPaths::Combine(InDirPath, InVmfbFileName);
1089 Объявляет — const TSharedPtr<UE::NNE::FSharedModelData> ModelData = UE::NNERuntimeIREE::Private::FModule::GetVmfbAsModelData(CombinedPath);
1090 Если (!ModelData.IsValid())
1092   Возвращает {}
1095 Объявляет — TSharedPtr<UE::NNERuntimeIREE::Private::FModule> Module = UE::NNERuntimeIREE::Private::FModule::Make(CombinedPath, ModelData.ToSharedRef(), InModuleMetaData);
1096 Если (!Module.IsValid())
1098   Возвращает {}
1101 Возвращает TSharedPtr<FModel>(new FModel(Device.ToSharedRef(), Module.ToSharedRef()))
```

<a id="sym-278329"></a>

## UE::NNERuntimeIREE::CPU::FModel::CreateModelInstanceCPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1104 · function

```
TSharedPtr<UE::NNE::IModelInstanceCPU> UE::NNERuntimeIREE::CPU::FModel::CreateModelInstanceCPU()
```

Возвращает результат FModelInstance::Make с аргументами Device, Module. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1104–1107

```
1106 Возвращает FModelInstance::Make(Device, Module)
```

<a id="sym-278330"></a>

## UE::NNERuntimeIREE::RDG::Private::FDevice::FDevice

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1117 · function

```
UE::NNERuntimeIREE::RDG::Private::FDevice::FDevice(TSharedRef<UE::NNERuntimeIREE::Private::FInstance> InInstance,iree_hal_device_t * InDevice)
```

AST · строки 1117–1120

```
1117 Инициализирует — : Instance(InInstance), Device(InDevice)
1119 Вызывает check(InDevice)
```

<a id="sym-278331"></a>

## UE::NNERuntimeIREE::RDG::Private::FDevice::~FDevice

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1123 · function

```
UE::NNERuntimeIREE::RDG::Private::FDevice::~FDevice()
```

Передаёт управление iree_hal_device_release с аргументами Device. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает iree_hal_device_release(Device)
```

<a id="sym-278332"></a>

## UE::NNERuntimeIREE::RDG::Private::FDevice::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1128 · function

```
TSharedPtr<FDevice> UE::NNERuntimeIREE::RDG::Private::FDevice::Make(const TMap<FString,TConstArrayView<uint8>> & Executables)
```

AST · строки 1128–1152

```
1130 Объявляет — TSharedPtr<UE::NNERuntimeIREE::Private::FInstance> Instance = UE::NNERuntimeIREE::Private::FInstance::GetInstance();
1131 Если (!Instance.IsValid())
1133   Возвращает {}
1136 Объявляет — iree_string_view_t Identifier = iree_make_cstring_view("unreal");
1138 Объявляет — iree_hal_device_t* Device = nullptr;
1139 Объявляет — iree_status_t Status = IREE::HAL::RDG::DeviceCreate(Identifier, Instance->GetHostAllocator(), Executables, &Device);
1140 Если (!iree_status_is_ok(Status))
1142   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "Could not create IREE RDG device!")
1143   Вызывает iree_status_free(Status)
1144   Возвращает {}
1147 Объявляет — TSharedPtr<FDevice> Result = TSharedPtr<FDevice>(new FDevice(Instance.ToSharedRef(), Device));
1149 Вызывает Devices.Add("RDG", Result)
1151 Возвращает Result
```

<a id="sym-278333"></a>

## UE::NNERuntimeIREE::RDG::Private::FDevice::CreateSession

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1154 · function

```
bool UE::NNERuntimeIREE::RDG::Private::FDevice::CreateSession(iree_runtime_session_t ** OutSession)
```

Возвращает результат Instance->CreateSession с аргументами Device, OutSession. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1154–1157

```
1156 Возвращает Instance->CreateSession(Device, OutSession)
```

<a id="sym-278334"></a>

## UE::NNERuntimeIREE::RDG::Private::FDevice::GetDeviceAllocator

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1159 · function

```
iree_hal_allocator_t * UE::NNERuntimeIREE::RDG::Private::FDevice::GetDeviceAllocator() const
```

Возвращает результат iree_hal_device_allocator с аргументами Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1159–1162

```
1161 Возвращает iree_hal_device_allocator(Device)
```

<a id="sym-278335"></a>

## UE::NNERuntimeIREE::RDG::Private::FDevice::GetHostAllocator

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1164 · function

```
iree_allocator_t UE::NNERuntimeIREE::RDG::Private::FDevice::GetHostAllocator()
```

Возвращает результат iree_hal_device_host_allocator с аргументами Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1164–1167

```
1166 Возвращает iree_hal_device_host_allocator(Device)
```

<a id="sym-278336"></a>

## UE::NNERuntimeIREE::RDG::Private::FGraphBuilderSetter::FGraphBuilderSetter

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1179 · function

```
UE::NNERuntimeIREE::RDG::Private::FGraphBuilderSetter::FGraphBuilderSetter(TSharedRef<FDevice> Device,FRDGBuilder & GraphBuilder)
```

AST · строки 1179–1182

```
1179 Инициализирует — : Device(Device)
1181 Вызывает IREE::HAL::RDG::DeviceAllocatorSetGraphBuilder(Device->GetDeviceAllocator(), GraphBuilder)
```

<a id="sym-278337"></a>

## UE::NNERuntimeIREE::RDG::Private::FGraphBuilderSetter::~FGraphBuilderSetter

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1184 · function

```
UE::NNERuntimeIREE::RDG::Private::FGraphBuilderSetter::~FGraphBuilderSetter()
```

AST · строки 1184–1187

```
1186 Вызывает IREE::HAL::RDG::DeviceAllocatorResetGraphBuilder(Device->GetDeviceAllocator())
```

<a id="sym-278338"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::~FSession

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1198 · function

```
UE::NNERuntimeIREE::RDG::Private::FSession::~FSession()
```

AST · строки 1198–1202

```
1200 Вызывает iree_runtime_call_deinitialize(&Call)
1201 Вызывает iree_runtime_session_release(Session)
```

<a id="sym-278339"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1204 · function

```
TSharedPtr<FSession> UE::NNERuntimeIREE::RDG::Private::FSession::Make(TSharedRef<FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

AST · строки 1204–1284

```
1206 Вызывает check(!InModule->GetFunctionMetaDataView().IsEmpty())
1208 Объявляет — iree_runtime_session_t* Session = nullptr;
1209 Если (!InDevice->CreateSession(&Session))
1211   Возвращает {}
1215 Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(true);
1216 Объявляет — bool bAppendToSessionSuccess = true;
1218 Вызывает ENQUEUE_RENDER_COMMAND(FModelInstanceRDG_Run) ( [Signal, &bAppendToSessionSuccess, &InModule, &Session, &InDevice](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); { FGraphBuilderSetter GraphBuilderSetter(InDevice, GraphBuilder); if (!InModule->AppendToSession(Session)) { iree_runtime_session_release(Session); bAppendToSessionSuccess = false; } } GraphBuilder.Execute(); RHICmdList.SubmitAndBlockUntilGPUIdle(); Signal->Trigger(); } )
1241 Вызывает Signal->Wait()
1243 Если (!bAppendToSessionSuccess)
1245   Возвращает {}
1249 Объявляет — FString MainFunctionName = InModule->GetFunctionMetaDataView()[0].Name;
1250 Объявляет — iree_vm_function_t MainFunction;
1251 Если (!InModule->GetFunctionByName(MainFunctionName, &MainFunction))
1253   Вызывает iree_runtime_session_release(Session)
1254   Возвращает {}
1257 Объявляет — iree_host_size_t NumInputs = 0;
1258 Объявляет — iree_host_size_t NumOutputs = 0;
1259 Объявляет — iree_vm_function_signature_t Signature = iree_vm_function_signature(&MainFunction);
1260 Объявляет — iree_status_t Status = iree_vm_function_call_count_arguments_and_results(&Signature, &NumInputs, &NumOutputs);
1261 Объявляет — TConstArrayView<UE::NNE::FTensorDesc> InputTensorDescs = InModule->GetFunctionMetaDataView()[0].InputDescs;
1262 Объявляет — TConstArrayView<UE::NNE::FTensorDesc> OutputTensorDescs = InModule->GetFunctionMetaDataView()[0].OutputDescs;
1263 Если (!iree_status_is_ok(Status) || NumInputs != InputTensorDescs.Num() || NumOutputs != OutputTensorDescs.Num())
1265   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "RDG session: Function signature mismatch in function %ls", *MainFunctionName)
1266   Вызывает iree_runtime_session_release(Session)
1267   Вызывает iree_status_free(Status)
1268   Возвращает {}
1271 Объявляет — iree_runtime_call_t Call;
1272 Записывает в Status значение iree_runtime_call_initialize(Session, MainFunction, &Call)
1273 Если (!iree_status_is_ok(Status))
1275   Вызывает UE::NNERuntimeIREE::Private::PrintIREEError("RDG session: Failed to initialize the session call", Status)
1276   Вызывает iree_runtime_session_release(Session)
1277   Вызывает iree_status_free(Status)
1278   Возвращает {}
1281 Объявляет — TSharedPtr<FSession> Result = TSharedPtr<FSession>(new FSession(InDevice, InModule, Session, Call, InputTensorDescs, OutputTensorDescs));
1282 Вызывает iree_status_free(Status)
1283 Возвращает Result
```

<a id="sym-278340"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::Make::__anonfe0a479b0102

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1221 · function

```
UE::NNERuntimeIREE::RDG::Private::FSession::Make::__anonfe0a479b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1221–1238

```
1220 Захват лямбды — [Signal, &bAppendToSessionSuccess, &InModule, &Session, &InDevice]
1222 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
1225 Объявляет — FGraphBuilderSetter GraphBuilderSetter(InDevice, GraphBuilder);
1227 Если (!InModule->AppendToSession(Session))
1229   Вызывает iree_runtime_session_release(Session)
1230   Записывает в bAppendToSessionSuccess значение false
1234 Вызывает GraphBuilder.Execute()
1236 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1237 Вызывает Signal->Trigger()
```

<a id="sym-278341"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::GetInputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1286 · function

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::RDG::Private::FSession::GetInputTensorDescs() const
```

AST · строки 1286–1289

```
1288 Возвращает InputTensorDescs
```

<a id="sym-278342"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1291 · function

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::RDG::Private::FSession::GetOutputTensorDescs() const
```

AST · строки 1291–1294

```
1293 Возвращает OutputTensorDescs
```

<a id="sym-278343"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::GetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1296 · function

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::RDG::Private::FSession::GetInputTensorShapes() const
```

AST · строки 1296–1299

```
1298 Возвращает InputTensorShapes
```

<a id="sym-278344"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1301 · function

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::RDG::Private::FSession::GetOutputTensorShapes() const
```

AST · строки 1301–1304

```
1303 Возвращает OutputTensorShapes
```

<a id="sym-278345"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::SetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1306 · function

```
ESetInputTensorShapesStatus UE::NNERuntimeIREE::RDG::Private::FSession::SetInputTensorShapes(TConstArrayView<UE::NNE::FTensorShape> InInputShapes)
```

AST · строки 1306–1349

```
1309 Вызывает OutputTensors.Reset()
1310 Вызывает OutputTensorShapes.Reset()
1311 Объявляет — bool bAllOutputShapeAreConcrete = true;
1312 Цикл — for (int32 i = 0; i < OutputTensorDescs.Num(); i++)
1314   Обновляет bAllOutputShapeAreConcrete операцией &= с OutputTensorDescs[i].GetShape().IsConcrete()
1316 Если (bAllOutputShapeAreConcrete)
1318   Цикл — for (int32 i = 0; i < OutputTensorDescs.Num(); i++)
1320     Объявляет — NNERuntimeIREE::Private::FTensor Tensor = NNERuntimeIREE::Private::FTensor::MakeFromSymbolicDesc(OutputTensorDescs[i]);
1321     Вызывает OutputTensors.Add(Tensor)
1322     Вызывает OutputTensorShapes.Add(Tensor.GetShape())
1326 Вызывает InputTensors.Reset()
1327 Вызывает InputTensorShapes.Reset(InInputShapes.Num())
1328 Если (InInputShapes.Num() != InputTensorDescs.Num())
1330   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "RDG session: Number of input shapes does not match number of input tensors")
1331   Возвращает ESetInputTensorShapesStatus::Fail
1334 Цикл — for (int32 i = 0; i < InInputShapes.Num(); ++i)
1336   Объявляет — const UE::NNE::FTensorDesc SymbolicDesc = InputTensorDescs[i];
1337   Если (!InInputShapes[i].IsCompatibleWith(SymbolicDesc.GetShape()))
1339     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "RDG session: Input shape does not match input tensor %ls of index %d", *SymbolicDesc.GetName(), i)
1340     Возвращает ESetInputTensorShapesStatus::Fail
1343   Объявляет — NNERuntimeIREE::Private::FTensor Tensor = NNERuntimeIREE::Private::FTensor::Make(InInputShapes[i], SymbolicDesc.GetDataType());
1344   Вызывает InputTensors.Emplace(Tensor)
1346 Записывает в InputTensorShapes значение InInputShapes
1348 Возвращает ESetInputTensorShapesStatus::Ok
```

<a id="sym-278346"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::EnqueueRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1351 · function

```
EEnqueueRDGStatus UE::NNERuntimeIREE::RDG::Private::FSession::EnqueueRDG(FRDGBuilder & GraphBuilder,TConstArrayView<UE::NNE::FTensorBindingRDG> InInputBindings,TConstArrayView<UE::NNE::FTensorBindingRDG> InOutputBindings)
```

AST · строки 1351–1541

```
1353 Вызывает SCOPED_NAMED_EVENT_TEXT("NNERuntimeIREE::RDG::EnqueueRDG", FColor::Magenta)
1355 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNERuntimeIREERDGEnqueue, "NNERuntimeIREERdg.EnqueueRDG")
1358 Если (InputTensorShapes.IsEmpty())
1360   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "RDG session: Input shapes are not set, please call SetInputTensorShapes.")
1361   Возвращает EEnqueueRDGStatus::Fail
1364 Если (InInputBindings.Num() != InputTensorShapes.Num())
1366   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "RDG session: Input bindings need to match input tensor descriptor count (got %d, expected %d).", InInputBindings.Num(), InputTensorShapes.Num())
1367   Возвращает EEnqueueRDGStatus::Fail
1370 Если (!InOutputBindings.IsEmpty() && InOutputBindings.Num() != OutputTensorDescs.Num())
1372   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "RDG session: Output binding can be empty or needs to match output tensor descriptor count (got %d, expected %d).", InOutputBindings.Num(), OutputTensorDescs.Num())
1373   Возвращает EEnqueueRDGStatus::Fail
1376 Цикл — for (int32 i = 0; i < InInputBindings.Num(); i++)
1378   Объявляет — const NNE::FTensorBindingRDG& Binding = InInputBindings[i];
1379   Если (!Binding.Buffer)
1381     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "RDG session: Binding input tensor %d is null.", i)
1382     Возвращает EEnqueueRDGStatus::Fail
1385   Если (Binding.Buffer->Desc.GetSize() < InputTensors[i].GetDataSize())
1387     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "RDG session: Binding input tensor %d size (%d) is smaller than the size (%lld) given by tensor descriptor.", i, Binding.Buffer->Desc.GetSize(), InputTensorShapes[i].Volume() * InputTensorDescs[i].GetElementByteSize())
1388     Возвращает EEnqueueRDGStatus::Fail
1392 Вызывает iree_runtime_call_reset(&Call)
1394 Объявляет — iree_status_t Status = iree_ok_status();
1396 Объявляет — FGraphBuilderSetter GraphBuilderSetter(Device, GraphBuilder);
1398 Объявляет — const iree_hal_memory_type_t MemoryType = IREE_HAL_MEMORY_TYPE_DEVICE_LOCAL;
1399 Объявляет — const iree_hal_memory_access_t BufferAccess = IREE_HAL_MEMORY_ACCESS_ALL;
1400 Объявляет — const iree_hal_buffer_usage_t BufferUsage = IREE_HAL_BUFFER_USAGE_TRANSFER | IREE_HAL_BUFFER_USAGE_DISPATCH_STORAGE;
1402 Объявляет — TArray<iree_hal_buffer_t*> IREEInputBuffers;
1403 Цикл — for (int i = 0; i < InInputBindings.Num(); i++)
1405   Объявляет — iree_hal_buffer_t* IREEBuffer = NULL;
1406   Если (iree_status_is_ok(Status))
1408     Записывает в Status значение IREE::HAL::RDG::BufferWrapRDG( Device->GetHostAllocator(), Device->GetDeviceAllocator(), MemoryType, BufferAccess, BufferUsage, InInputBindings[i].Buffer->Desc.GetSize(), 0, InInputBindings[i].Buffer->Desc.GetSize(), &GraphBuilder, InInputBindings[i].Buffer, iree_hal_buffer_release_callback_null(), &IREEBuffer)
1422   Если (iree_status_is_ok(Status))
1424     Вызывает IREEInputBuffers.Add(IREEBuffer)
1427   Объявляет — TArray<iree_hal_dim_t> IREEShape;
1428   Перебор — for (uint32 Dim : InputTensorShapes[i].GetData())
1430     Вызывает IREEShape.Add(Dim)
1433   Объявляет — iree_hal_buffer_view_t* IREEBufferView = NULL;
1434   Если (iree_status_is_ok(Status))
1436     Записывает в Status значение iree_hal_buffer_view_create( IREEBuffer, IREEShape.Num(), IREEShape.GetData(), UE::NNERuntimeIREE::Private::NNEToIREEType(InputTensorDescs[i].GetDataType()), IREE_HAL_ENCODING_TYPE_DENSE_ROW_MAJOR, Device->GetHostAllocator(), &IREEBufferView)
1445   Если (iree_status_is_ok(Status))
1447     Записывает в Status значение iree_runtime_call_inputs_push_back_buffer_view(&Call, IREEBufferView)
1448     Вызывает iree_hal_buffer_view_release(IREEBufferView)
1451   Если (!iree_status_is_ok(Status))
1453     Выходит из ближайшего цикла или switch — break;
1459 Перебор — for (iree_hal_buffer_t* IREEBuffer : IREEInputBuffers)
1461   Вызывает iree_hal_buffer_release(IREEBuffer)
1464 Если (iree_status_is_ok(Status))
1466   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNERuntimeIREERDGCall, "NNERuntimeIREERdg.EnqueueRDG.Call")
1468   Вызывает UE_LOGF(LogNNERuntimeIREE, Verbose, "NNERuntimeIREERDG::FSession::EnqueueRDG: synchronous invocation of IREE call.")
1470   Записывает в Status значение iree_runtime_call_invoke(&Call, 0)
1473 Если (iree_status_is_ok(Status))
1475   Вызывает check(OutputTensorShapes.Num() == 0 || OutputTensorShapes.Num() == OutputTensorDescs.Num())
1476   Объявляет — bool bSetOutputTensorShapes = false;
1477   Если (OutputTensorShapes.Num() == 0 && OutputTensorDescs.Num() > 0)
1479     Записывает в bSetOutputTensorShapes значение true
1480     Вызывает OutputTensorShapes.SetNum(OutputTensorDescs.Num())
1482   Вызывает check(OutputTensorShapes.Num() == OutputTensorDescs.Num())
1483   Вызывает check(InOutputBindings.IsEmpty() || InOutputBindings.Num() == OutputTensorDescs.Num())
1485   Цикл — for (int32 i = 0; i < OutputTensorDescs.Num(); i++)
1487     Объявляет — iree_hal_buffer_view_t* IREEBufferView = nullptr;
1488     Записывает в Status значение iree_runtime_call_outputs_pop_front_buffer_view(&Call, &IREEBufferView)
1489     Если (!iree_status_is_ok(Status))
1491       Если (bSetOutputTensorShapes)
1493         Вызывает OutputTensorShapes.Reset()
1495       Выходит из ближайшего цикла или switch — break;
1497     Объявляет — iree_host_size_t Rank = iree_hal_buffer_view_shape_rank(IREEBufferView);
1498     Объявляет — const iree_hal_dim_t* Dims = iree_hal_buffer_view_shape_dims(IREEBufferView);
1499     Если (!UE::NNERuntimeIREE::Private::ShapeEqualDims(OutputTensorShapes[i], Dims, Rank))
1501       Записывает в OutputTensorShapes[i] значение UE::NNERuntimeIREE::Private::DimsToShape(Dims, Rank)
1504     Если (InOutputBindings.IsEmpty() || !InOutputBindings[i].Buffer)
1506       Вызывает iree_hal_buffer_view_release(IREEBufferView)
1507       Переходит к следующей итерации — continue;
1510     Объявляет — iree_hal_buffer_t* IREEBuffer = iree_hal_buffer_view_buffer(IREEBufferView);
1511     Если (!IREEBuffer)
1513       Записывает в Status значение iree_make_status(IREE_STATUS_UNKNOWN, "Failed to get the result buffer")
1514       Вызывает iree_hal_buffer_view_release(IREEBufferView)
1515       Выходит из ближайшего цикла или switch — break;
1518     Объявляет — const uint64 Length = (uint64)iree_hal_buffer_view_byte_length(IREEBufferView);
1519     Объявляет — const uint64 Offset = (uint64)iree_hal_buffer_byte_offset(IREEBuffer);
1521     Объявляет — FRDGBufferRef RDGBuffer = IREE::HAL::RDG::BufferRDGBuffer(IREEBuffer, &GraphBuilder);
1522     Вызывает check(Length <= RDGBuffer->Desc.GetSize() - Offset)
1525     Если (Length <= (uint64)InOutputBindings[i].Buffer->Desc.GetSize())
1527       Вызывает AddCopyBufferPass(GraphBuilder, InOutputBindings[i].Buffer, 0, RDGBuffer, Offset, Length)
1530     Вызывает iree_hal_buffer_view_release(IREEBufferView)
1534 Если (!iree_status_is_ok(Status))
1536   Вызывает NNERuntimeIREE::Private::PrintIREEError("EnqueueRDG Failed!", Status)
1539 Вызывает iree_status_free(Status)
1540 Возвращает iree_status_is_ok(Status) ? EEnqueueRDGStatus::Ok : EEnqueueRDGStatus::Fail
```

<a id="sym-278347"></a>

## UE::NNERuntimeIREE::RDG::Private::FSession::FSession

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1555 · function

```
UE::NNERuntimeIREE::RDG::Private::FSession::FSession(TSharedRef<FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule,iree_runtime_session_t * InSession,const iree_runtime_call_t & InCall,TConstArrayView<UE::NNE::FTensorDesc> InInputTensorDescs,TConstArrayView<UE::NNE::FTensorDesc> InOutputTensorDescs)
```

AST · строки 1555–1560

```
1556 Инициализирует — : Device(InDevice), Module(InModule), Session(InSession), Call(InCall), InputTensorDescs(InInputTensorDescs), OutputTensorDescs(InOutputTensorDescs)
1558 Вызывает check(InSession)
1559 Вызывает check(!InputTensorDescs.IsEmpty())
```

<a id="sym-278348"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::FModelInstance

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1565 · function

```
UE::NNERuntimeIREE::RDG::FModelInstance::FModelInstance(TSharedRef<UE::NNERuntimeIREE::RDG::Private::FSession> InSession)
```

AST · строки 1565–1568

```
1565 Инициализирует — : Session(InSession)
1566 Пустое тело функции.
```

<a id="sym-278349"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1570 · function

```
TSharedPtr<FModelInstance> UE::NNERuntimeIREE::RDG::FModelInstance::Make(TSharedRef<UE::NNERuntimeIREE::RDG::Private::FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

AST · строки 1570–1579

```
1572 Объявляет — TSharedPtr<Private::FSession> Session = Private::FSession::Make(InDevice, InModule);
1573 Если (!Session.IsValid())
1575   Возвращает TSharedPtr<FModelInstance>()
1578 Возвращает TSharedPtr<FModelInstance>(new FModelInstance(Session.ToSharedRef()))
```

<a id="sym-278350"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::GetInputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1581 · function

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::RDG::FModelInstance::GetInputTensorDescs() const
```

Возвращает результат Session->GetInputTensorDescs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1581–1584

```
1583 Возвращает Session->GetInputTensorDescs()
```

<a id="sym-278351"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1586 · function

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::RDG::FModelInstance::GetOutputTensorDescs() const
```

Возвращает результат Session->GetOutputTensorDescs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1586–1589

```
1588 Возвращает Session->GetOutputTensorDescs()
```

<a id="sym-278352"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::GetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1591 · function

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::RDG::FModelInstance::GetInputTensorShapes() const
```

Возвращает результат Session->GetInputTensorShapes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1591–1594

```
1593 Возвращает Session->GetInputTensorShapes()
```

<a id="sym-278353"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1596 · function

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::RDG::FModelInstance::GetOutputTensorShapes() const
```

Возвращает результат Session->GetOutputTensorShapes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1596–1599

```
1598 Возвращает Session->GetOutputTensorShapes()
```

<a id="sym-278354"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::SetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1601 · function

```
FModelInstance::ESetInputTensorShapesStatus UE::NNERuntimeIREE::RDG::FModelInstance::SetInputTensorShapes(TConstArrayView<UE::NNE::FTensorShape> InInputShapes)
```

Возвращает результат Session->SetInputTensorShapes с аргументами InInputShapes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1601–1604

```
1603 Возвращает Session->SetInputTensorShapes(InInputShapes)
```

<a id="sym-278355"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::EnqueueRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1606 · function

```
FModelInstance::EEnqueueRDGStatus UE::NNERuntimeIREE::RDG::FModelInstance::EnqueueRDG(FRDGBuilder & GraphBuilder,TConstArrayView<UE::NNE::FTensorBindingRDG> InInputBindings,TConstArrayView<UE::NNE::FTensorBindingRDG> InOutputBindings)
```

Возвращает результат Session->EnqueueRDG с аргументами GraphBuilder, InInputBindings, InOutputBindings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1606–1609

```
1608 Возвращает Session->EnqueueRDG(GraphBuilder, InInputBindings, InOutputBindings)
```

<a id="sym-278356"></a>

## UE::NNERuntimeIREE::RDG::FModel::FModel

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1611 · function

```
UE::NNERuntimeIREE::RDG::FModel::FModel(TSharedRef<UE::NNERuntimeIREE::RDG::Private::FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

AST · строки 1611–1614

```
1611 Инициализирует — : Device(InDevice), Module(InModule)
1612 Пустое тело функции.
```

<a id="sym-278357"></a>

## UE::NNERuntimeIREE::RDG::FModel::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1616 · function

```
TSharedPtr<FModel> UE::NNERuntimeIREE::RDG::FModel::Make(const FString & InDirPath,TConstArrayView64<uint8> VmfbData,const FModuleMetaData & InModuleMetaData,const TMap<FString,TConstArrayView<uint8>> & Executables)
```

AST · строки 1616–1646

```
1618 Вызывает check(!InDirPath.IsEmpty())
1619 Вызывает check(!VmfbData.IsEmpty())
1620 Вызывает check(!InModuleMetaData.FunctionMetaData.IsEmpty())
1622 Объявляет — TSharedPtr<Private::FDevice> Device = Private::FDevice::Make(Executables);
1623 Если (!Device.IsValid())
1625   Возвращает {}
1628 Объявляет — const int64 DataSize = VmfbData.Num();
1630 Объявляет — void* Data = FMemory::Malloc(DataSize, IREE_HAL_HEAP_BUFFER_ALIGNMENT);
1631 Вызывает FMemory::Memcpy(Data, VmfbData.GetData(), DataSize)
1633 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> ModelData = MakeShared<UE::NNE::FSharedModelData>(FSharedBuffer::TakeOwnership(Data, DataSize, FMemory::Free), IREE_HAL_HEAP_BUFFER_ALIGNMENT);
1634 Если (!ModelData.IsValid())
1636   Возвращает {}
1639 Объявляет — TSharedPtr<UE::NNERuntimeIREE::Private::FModule> Module = UE::NNERuntimeIREE::Private::FModule::Make(InDirPath, ModelData.ToSharedRef(), InModuleMetaData);
1640 Если (!Module.IsValid())
1642   Возвращает {}
1645 Возвращает TSharedPtr<FModel>(new FModel(Device.ToSharedRef(), Module.ToSharedRef()))
```

<a id="sym-278358"></a>

## UE::NNERuntimeIREE::RDG::FModel::CreateModelInstanceRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.cpp, строка 1648 · function

```
TSharedPtr<UE::NNE::IModelInstanceRDG> UE::NNERuntimeIREE::RDG::FModel::CreateModelInstanceRDG()
```

Возвращает результат FModelInstance::Make с аргументами Device, Module. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1648–1651

```
1650 Возвращает FModelInstance::Make(Device, Module)
```

<a id="sym-278359"></a>

## LLM_DECLARE_TAG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 13 · prototype

```
LLM_DECLARE_TAG(NNERuntimeIREE_Cpu)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-278360"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::FModelInstance

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 34 · prototype

```
UE::NNERuntimeIREE::CPU::FModelInstance::FModelInstance(TSharedRef<UE::NNERuntimeIREE::CPU::Private::FSession> InSession)
```

[Разбор связанной реализации](symbols-0279.md#sym-278319)

<a id="sym-278361"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 37 · prototype

```
TSharedPtr<FModelInstance> UE::NNERuntimeIREE::CPU::FModelInstance::Make(TSharedRef<UE::NNERuntimeIREE::CPU::Private::FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

[Разбор связанной реализации](symbols-0279.md#sym-278320)

<a id="sym-278362"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::GetInputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 44 · prototype

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::CPU::FModelInstance::GetInputTensorDescs() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278321)

Комментарий исходника

```
~ Begin IModelInstanceCPU Interface
```

<a id="sym-278363"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 45 · prototype

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::CPU::FModelInstance::GetOutputTensorDescs() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278322)

<a id="sym-278364"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::GetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 46 · prototype

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::CPU::FModelInstance::GetInputTensorShapes() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278323)

<a id="sym-278365"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 47 · prototype

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::CPU::FModelInstance::GetOutputTensorShapes() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278324)

<a id="sym-278366"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::SetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 48 · prototype

```
ESetInputTensorShapesStatus UE::NNERuntimeIREE::CPU::FModelInstance::SetInputTensorShapes(TConstArrayView<UE::NNE::FTensorShape> InInputShapes)
```

[Разбор связанной реализации](symbols-0279.md#sym-278325)

<a id="sym-278367"></a>

## UE::NNERuntimeIREE::CPU::FModelInstance::RunSync

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 49 · prototype

```
ERunSyncStatus UE::NNERuntimeIREE::CPU::FModelInstance::RunSync(TConstArrayView<UE::NNE::FTensorBindingCPU> InInputBindings,TConstArrayView<UE::NNE::FTensorBindingCPU> InOutputBindings)
```

[Разбор связанной реализации](symbols-0279.md#sym-278326)

<a id="sym-278368"></a>

## UE::NNERuntimeIREE::CPU::FModel::FModel

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 59 · prototype

```
UE::NNERuntimeIREE::CPU::FModel::FModel(TSharedRef<UE::NNERuntimeIREE::CPU::Private::FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

[Разбор связанной реализации](symbols-0279.md#sym-278327)

<a id="sym-278369"></a>

## UE::NNERuntimeIREE::CPU::FModel::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 62 · prototype

```
TSharedPtr<FModel> UE::NNERuntimeIREE::CPU::FModel::Make(UE::NNERuntimeIREE::Private::FEnvironment & InEnvironment,const FString & InDirPath,const FString & InSharedLibraryFileName,const FString & InVmfbFileName,const FString & InLibraryQueryFunctionName,const FModuleMetaData & InModuleMetaData)
```

[Разбор связанной реализации](symbols-0279.md#sym-278328)

<a id="sym-278370"></a>

## UE::NNERuntimeIREE::CPU::FModel::CreateModelInstanceCPU

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 66 · prototype

```
TSharedPtr<UE::NNE::IModelInstanceCPU> UE::NNERuntimeIREE::CPU::FModel::CreateModelInstanceCPU()
```

[Разбор связанной реализации](symbols-0279.md#sym-278329)

Комментарий исходника

```
~ Begin IModelCPU Interface
```

<a id="sym-278371"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::FModelInstance

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 87 · prototype

```
UE::NNERuntimeIREE::RDG::FModelInstance::FModelInstance(TSharedRef<UE::NNERuntimeIREE::RDG::Private::FSession> InSession)
```

[Разбор связанной реализации](symbols-0279.md#sym-278348)

<a id="sym-278372"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 90 · prototype

```
TSharedPtr<FModelInstance> UE::NNERuntimeIREE::RDG::FModelInstance::Make(TSharedRef<UE::NNERuntimeIREE::RDG::Private::FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

[Разбор связанной реализации](symbols-0279.md#sym-278349)

<a id="sym-278373"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::GetInputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 97 · prototype

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::RDG::FModelInstance::GetInputTensorDescs() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278350)

Комментарий исходника

```
~ Begin IModelInstanceRDG Interface
```

<a id="sym-278374"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 98 · prototype

```
TConstArrayView<UE::NNE::FTensorDesc> UE::NNERuntimeIREE::RDG::FModelInstance::GetOutputTensorDescs() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278351)

<a id="sym-278375"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::GetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 99 · prototype

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::RDG::FModelInstance::GetInputTensorShapes() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278352)

<a id="sym-278376"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 100 · prototype

```
TConstArrayView<UE::NNE::FTensorShape> UE::NNERuntimeIREE::RDG::FModelInstance::GetOutputTensorShapes() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278353)

<a id="sym-278377"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::SetInputTensorShapes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 101 · prototype

```
ESetInputTensorShapesStatus UE::NNERuntimeIREE::RDG::FModelInstance::SetInputTensorShapes(TConstArrayView<UE::NNE::FTensorShape> InInputShapes)
```

[Разбор связанной реализации](symbols-0279.md#sym-278354)

<a id="sym-278378"></a>

## UE::NNERuntimeIREE::RDG::FModelInstance::EnqueueRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 102 · prototype

```
EEnqueueRDGStatus UE::NNERuntimeIREE::RDG::FModelInstance::EnqueueRDG(FRDGBuilder & RDGBuilder,TConstArrayView<UE::NNE::FTensorBindingRDG> InInputBindings,TConstArrayView<UE::NNE::FTensorBindingRDG> InOutputBindings)
```

[Разбор связанной реализации](symbols-0279.md#sym-278355)

<a id="sym-278379"></a>

## UE::NNERuntimeIREE::RDG::FModel::FModel

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 112 · prototype

```
UE::NNERuntimeIREE::RDG::FModel::FModel(TSharedRef<UE::NNERuntimeIREE::RDG::Private::FDevice> InDevice,TSharedRef<UE::NNERuntimeIREE::Private::FModule> InModule)
```

[Разбор связанной реализации](symbols-0279.md#sym-278356)

<a id="sym-278380"></a>

## UE::NNERuntimeIREE::RDG::FModel::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 115 · prototype

```
TSharedPtr<FModel> UE::NNERuntimeIREE::RDG::FModel::Make(const FString & InDirPath,TConstArrayView64<uint8> VmfbData,const FModuleMetaData & InModuleMetaData,const TMap<FString,TConstArrayView<uint8>> & Executables)
```

[Разбор связанной реализации](symbols-0279.md#sym-278357)

<a id="sym-278381"></a>

## UE::NNERuntimeIREE::RDG::FModel::CreateModelInstanceRDG

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModel.h, строка 119 · prototype

```
TSharedPtr<UE::NNE::IModelInstanceRDG> UE::NNERuntimeIREE::RDG::FModel::CreateModelInstanceRDG()
```

[Разбор связанной реализации](symbols-0279.md#sym-278358)

Комментарий исходника

```
~ Begin IModelRDG Interface
```

<a id="sym-278382"></a>

## UE::NNERuntimeIREE::CPU::Private::FModelData::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 14 · function

```
void UE::NNERuntimeIREE::CPU::Private::FModelData::Serialize(FArchive & Ar)
```

AST · строки 14–22

```
16 Операция — Ar << GUID
17 Операция — Ar << Version
18 Операция — Ar << FileId
19 Вызывает ModuleMetaData.Serialize(Ar)
20 Вызывает FNNERuntimeIREECompilerResultCPU::StaticStruct()->SerializeBin(Ar, &CompilerResult)
21 Операция — Ar << CompilerHash
```

<a id="sym-278383"></a>

## UE::NNERuntimeIREE::CPU::Private::FModelData::Load

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 24 · function

```
bool UE::NNERuntimeIREE::CPU::Private::FModelData::Load(TConstArrayView64<uint8> Data)
```

AST · строки 24–29

```
26 Объявляет — FMemoryReaderView Reader(Data, /*bIsPersitent =*/ true);
27 Вызывает Serialize(Reader)
28 Возвращает !Reader.IsError()
```

<a id="sym-278384"></a>

## UE::NNERuntimeIREE::CPU::Private::FModelData::Store

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 31 · function

```
bool UE::NNERuntimeIREE::CPU::Private::FModelData::Store(TArray64<uint8> & Data)
```

AST · строки 31–36

```
33 Объявляет — FMemoryWriter64 Writer(Data, /*bIsPersitent =*/ true);
34 Вызывает Serialize(Writer)
35 Возвращает !Writer.IsError()
```

<a id="sym-278385"></a>

## UE::NNERuntimeIREE::CPU::Private::FModelData::IsSameGuidAndVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 38 · function

```
bool UE::NNERuntimeIREE::CPU::Private::FModelData::IsSameGuidAndVersion(TConstArrayView64<uint8> Data,FGuid Guid,int32 Version)
```

AST · строки 38–45

```
40 Объявляет — FModelData ModelData{};
41 Объявляет — FMemoryReaderView Reader(Data, /*bIsPersitent =*/ true);
42 Операция — Reader << ModelData.GUID
43 Операция — Reader << ModelData.Version
44 Возвращает !Reader.IsError() && Guid == ModelData.GUID && Version == ModelData.Version
```

<a id="sym-278386"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelDataHeader::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 50 · function

```
void UE::NNERuntimeIREE::RDG::Private::FModelDataHeader::Serialize(FArchive & Ar)
```

AST · строки 50–57

```
52 Операция — Ar << GUID
53 Операция — Ar << Version
54 Операция — Ar << FileId
55 Операция — Ar << ShaderPlatforms
56 Операция — Ar << CompilerHash
```

<a id="sym-278387"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelData::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 59 · function

```
void UE::NNERuntimeIREE::RDG::Private::FModelData::Serialize(FArchive & Ar)
```

AST · строки 59–64

```
61 Вызывает Header.Serialize(Ar)
62 Вызывает ModuleMetaData.Serialize(Ar)
63 Вызывает FIREECompilerRDGResult::StaticStruct()->SerializeBin(Ar, &CompilerResult)
```

<a id="sym-278388"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelData::Load

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 66 · function

```
bool UE::NNERuntimeIREE::RDG::Private::FModelData::Load(TConstArrayView64<uint8> Data)
```

AST · строки 66–71

```
68 Объявляет — FMemoryReaderView Reader(Data, /*bIsPersitent =*/ true);
69 Вызывает Serialize(Reader)
70 Возвращает !Reader.IsError()
```

<a id="sym-278389"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelData::Store

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 73 · function

```
bool UE::NNERuntimeIREE::RDG::Private::FModelData::Store(TArray64<uint8> & Data)
```

AST · строки 73–78

```
75 Объявляет — FMemoryWriter64 Writer(Data, /*bIsPersitent =*/ true);
76 Вызывает Serialize(Writer)
77 Возвращает !Writer.IsError()
```

<a id="sym-278390"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelData::ReadHeaderAndIsSameGuidAndVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.cpp, строка 80 · function

```
bool UE::NNERuntimeIREE::RDG::Private::FModelData::ReadHeaderAndIsSameGuidAndVersion(FArchive & Ar,FGuid Guid,int32 Version,FModelDataHeader & OutHeader)
```

AST · строки 80–84

```
82 Вызывает OutHeader.Serialize(Ar)
83 Возвращает !Ar.IsError() && Guid == OutHeader.GUID && Version == OutHeader.Version
```

<a id="sym-278391"></a>

## UE::NNERuntimeIREE::CPU::Private::FModelData::Load

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 25 · prototype

```
bool UE::NNERuntimeIREE::CPU::Private::FModelData::Load(TConstArrayView64<uint8> Data)
```

[Разбор связанной реализации](symbols-0279.md#sym-278383)

Комментарий исходника

```
Loads this model from Data that was produced using the Store method

@return true if loading was successfull, false otherwise, this leaves the object in an undefined state
```

<a id="sym-278392"></a>

## UE::NNERuntimeIREE::CPU::Private::FModelData::Store

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 32 · prototype

```
bool UE::NNERuntimeIREE::CPU::Private::FModelData::Store(TArray64<uint8> & Data)
```

[Разбор связанной реализации](symbols-0279.md#sym-278384)

Комментарий исходника

```
Serializes this model into Data

@return true if storing was successfull, false otherwise
```

<a id="sym-278393"></a>

## UE::NNERuntimeIREE::CPU::Private::FModelData::IsSameGuidAndVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 37 · prototype

```
bool UE::NNERuntimeIREE::CPU::Private::FModelData::IsSameGuidAndVersion(TConstArrayView64<uint8> Data,FGuid Guid,int32 Version)
```

[Разбор связанной реализации](symbols-0279.md#sym-278385)

Комментарий исходника

```
Check data for matching Guid and Version without deserializing everything.
```

<a id="sym-278394"></a>

## UE::NNERuntimeIREE::CPU::Private::FModelData::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 70 · prototype

```
void UE::NNERuntimeIREE::CPU::Private::FModelData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0279.md#sym-278382)

<a id="sym-278395"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelDataHeader::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 82 · prototype

```
void UE::NNERuntimeIREE::RDG::Private::FModelDataHeader::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0279.md#sym-278386)

<a id="sym-278396"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelData::Load

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 121 · prototype

```
bool UE::NNERuntimeIREE::RDG::Private::FModelData::Load(TConstArrayView64<uint8> Data)
```

[Разбор связанной реализации](symbols-0279.md#sym-278388)

Комментарий исходника

```
Loads this model from Data that was produced using the Store method

@return true if loading was successfull, false otherwise, this leaves the object in an undefined state
```

<a id="sym-278397"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelData::Store

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 128 · prototype

```
bool UE::NNERuntimeIREE::RDG::Private::FModelData::Store(TArray64<uint8> & Data)
```

[Разбор связанной реализации](symbols-0279.md#sym-278389)

Комментарий исходника

```
Serializes this model into Data

@return true if storing was successfull, false otherwise
```

<a id="sym-278398"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelData::ReadHeaderAndIsSameGuidAndVersion

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 133 · prototype

```
bool UE::NNERuntimeIREE::RDG::Private::FModelData::ReadHeaderAndIsSameGuidAndVersion(FArchive & Ar,FGuid Guid,int32 Version,FModelDataHeader & OutHeader)
```

[Разбор связанной реализации](symbols-0279.md#sym-278390)

Комментарий исходника

```
Gets Header without loading entire ModelData and checks for matching Guid and Version
```

<a id="sym-278399"></a>

## UE::NNERuntimeIREE::RDG::Private::FModelData::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModelData.h, строка 151 · prototype

```
void UE::NNERuntimeIREE::RDG::Private::FModelData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0279.md#sym-278387)

<a id="sym-278400"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModule.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogNNERuntimeIREE)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-278401"></a>

## UE::NNERuntimeIREE::Private::DllHelper::GetDllHandle

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModule.cpp, строка 35 · function

```
void * UE::NNERuntimeIREE::Private::DllHelper::GetDllHandle(const FString & Path)
```

AST · строки 35–53

```
37 Объявляет — void* Result = nullptr;
39 Если (!FPaths::FileExists(Path))
41   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "Failed to find the third party library %ls.", *Path)
42   Возвращает nullptr
45 Записывает в Result значение FPlatformProcess::GetDllHandle(*Path)
46 Если (!Result)
48   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "Failed to load the third party library %ls.", *Path)
49   Возвращает nullptr
52 Возвращает Result
```

<a id="sym-278402"></a>

## UE::NNERuntimeIREE::Private::EnvironmentHelper::CreateEnvironmentFromSettings

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModule.cpp, строка 60 · function

```
void UE::NNERuntimeIREE::Private::EnvironmentHelper::CreateEnvironmentFromSettings(const UNNERuntimeIREESettings * Settings,FEnvironment & Environment)
```

AST · строки 60–72

```
62 Ветка препроцессора — #if WITH_EDITOR
63   Объявляет — const FNNERuntimeIREEThreadingOptions& ThreadingOptions = Settings->EditThreadingOptions;
64   Ветка препроцессора — #else
65     Объявляет — const FNNERuntimeIREEThreadingOptions& ThreadingOptions = Settings->GameThreadingOptions;
68 Объявляет — UE::NNERuntimeIREE::Private::FEnvironment::FConfig Config{};
69 Записывает в Config.ThreadingOptions значение ThreadingOptions
71 Вызывает Environment.Configure(Config)
```

<a id="sym-278403"></a>

## FNNERuntimeIREEModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModule.cpp, строка 77 · function

```
void FNNERuntimeIREEModule::StartupModule()
```

AST · строки 77–168

```
79 Объявляет — using namespace UE::NNERuntimeIREE::Private;
81 Ветка препроцессора — #if WITH_EDITOR
82   Объявляет — const FString PluginDir = IPluginManager::Get().FindPlugin("NNERuntimeIREE")->GetBaseDir();
83   Объявляет — const FString MlirToolsSharedLibPath = FPaths::Combine(PluginDir, TEXT(UE_STRINGIZE(NNEMLIRTOOLS_SHAREDLIB_PATH)));
85   Записывает в DllHandle значение DllHelper::GetDllHandle(MlirToolsSharedLibPath)
86   Если (!DllHandle)
88     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "Failed to load MLIR Tools shared library.")
89     Завершает вызов без значения
92   Объявляет — auto* GetInterface = reinterpret_cast<const NNEMlirApi* (NNEMLIR_CALL*)(std::uint32_t)>(FPlatformProcess::GetDllExport(DllHandle, TEXT("NNEMlirGetInterface")));
93   Если (!GetInterface)
95     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "MLIR Tools shared library symbol 'NNEMlirGetInterface' not found.")
96     Завершает вызов без значения
99   Объявляет — const NNEMlirApi* ApiPtr = GetInterface(NNEMLIR_ABI_VERSION);
100   Если (!ApiPtr)
102     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "MLIR Tools shared library ABI mismatch (want %d).", NNEMLIR_ABI_VERSION)
103     Завершает вызов без значения
106   Вызывает NNEMlirTools::Api::Initialize(ApiPtr)
109 Ветка препроцессора — #ifdef WITH_NNE_RUNTIME_IREE
110   Записывает в Environment значение MakeShared<FEnvironment>()
112   Вызывает EnvironmentHelper::CreateEnvironmentFromSettings(GetDefault<UNNERuntimeIREESettings>(), *Environment)
114   Записывает в NNERuntimeIREECpu значение NewObject<UNNERuntimeIREECpu>()
115   Если (NNERuntimeIREECpu.IsValid())
117     Вызывает NNERuntimeIREECpu->Init(Environment.ToSharedRef())
119     Вызывает NNERuntimeIREECpu->AddToRoot()
120     Вызывает UE::NNE::RegisterRuntime(NNERuntimeIREECpu.Get())
123   Записывает в NNERuntimeIREECuda значение NewObject<UNNERuntimeIREECuda>()
124   Если (NNERuntimeIREECuda.IsValid())
126     Если (NNERuntimeIREECuda->IsAvailable())
128       Вызывает NNERuntimeIREECuda->AddToRoot()
129       Вызывает UE::NNE::RegisterRuntime(NNERuntimeIREECuda.Get())
131     Иначе
133       Вызывает NNERuntimeIREECuda.Reset()
137   Записывает в NNERuntimeIREEVulkan значение NewObject<UNNERuntimeIREEVulkan>()
138   Если (NNERuntimeIREEVulkan.IsValid())
140     Если (NNERuntimeIREEVulkan->IsAvailable())
142       Вызывает NNERuntimeIREEVulkan->AddToRoot()
143       Вызывает UE::NNE::RegisterRuntime(NNERuntimeIREEVulkan.Get())
145     Иначе
147       Вызывает NNERuntimeIREEVulkan.Reset()
151   Ветка препроцессора — #ifdef WITH_NNE_RUNTIME_IREE_RDG
152     Записывает в NNERuntimeIREERdg значение NewObject<UNNERuntimeIREERdg>()
153     Если (NNERuntimeIREERdg.IsValid())
155       Если (NNERuntimeIREERdg->IsAvailable())
157         Вызывает NNERuntimeIREERdg->AddToRoot()
158         Вызывает UE::NNE::RegisterRuntime(NNERuntimeIREERdg.Get())
160       Иначе
162         Вызывает NNERuntimeIREERdg.Reset()
```

<a id="sym-278404"></a>

## FNNERuntimeIREEModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModule.cpp, строка 170 · function

```
void FNNERuntimeIREEModule::ShutdownModule()
```

AST · строки 170–203

```
172 Ветка препроцессора — #ifdef WITH_NNE_RUNTIME_IREE
173   Если (NNERuntimeIREECpu.IsValid())
175     Вызывает UE::NNE::UnregisterRuntime(NNERuntimeIREECpu.Get())
176     Вызывает NNERuntimeIREECpu->RemoveFromRoot()
177     Вызывает NNERuntimeIREECpu.Reset()
180   Если (NNERuntimeIREECuda.IsValid())
182     Вызывает UE::NNE::UnregisterRuntime(NNERuntimeIREECuda.Get())
183     Вызывает NNERuntimeIREECuda->RemoveFromRoot()
184     Вызывает NNERuntimeIREECuda.Reset()
187   Если (NNERuntimeIREEVulkan.IsValid())
189     Вызывает UE::NNE::UnregisterRuntime(NNERuntimeIREEVulkan.Get())
190     Вызывает NNERuntimeIREEVulkan->RemoveFromRoot()
191     Вызывает NNERuntimeIREEVulkan.Reset()
194   Если (NNERuntimeIREERdg.IsValid())
196     Вызывает UE::NNE::UnregisterRuntime(NNERuntimeIREERdg.Get())
197     Вызывает NNERuntimeIREERdg->RemoveFromRoot()
198     Вызывает NNERuntimeIREERdg.Reset()
201   Вызывает Environment.Reset()
```

<a id="sym-278405"></a>

## FNNERuntimeIREEModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModule.h, строка 16 · prototype

```
void FNNERuntimeIREEModule::StartupModule()
```

[Разбор связанной реализации](symbols-0279.md#sym-278403)

<a id="sym-278406"></a>

## FNNERuntimeIREEModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREEModule.h, строка 17 · prototype

```
void FNNERuntimeIREEModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0279.md#sym-278404)

<a id="sym-278407"></a>

## UNNERuntimeIREESettings::UNNERuntimeIREESettings

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREESettings.cpp, строка 8 · function

```
UNNERuntimeIREESettings::UNNERuntimeIREESettings(const FObjectInitializer & ObjectInitlaizer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitlaizer)
10 Пустое тело функции.
```

<a id="sym-278408"></a>

## UNNERuntimeIREESettings::GetCategoryName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREESettings.cpp, строка 14 · function

```
FName UNNERuntimeIREESettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает TEXT("Plugins")
```

<a id="sym-278409"></a>

## UNNERuntimeIREESettings::GetSectionText

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREESettings.cpp, строка 20 · function

```
FText UNNERuntimeIREESettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "NNERuntimeIREEPlugin", "NNERuntimeIREESettingsSection", "NNERuntimeIREE". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает NSLOCTEXT("NNERuntimeIREEPlugin", "NNERuntimeIREESettingsSection", "NNERuntimeIREE")
```

<a id="sym-278410"></a>

## UNNERuntimeIREESettings::UNNERuntimeIREESettings

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREESettings.h, строка 83 · prototype

```
UNNERuntimeIREESettings::UNNERuntimeIREESettings(const FObjectInitializer & ObjectInitlaizer)
```

[Разбор связанной реализации](symbols-0279.md#sym-278407)

<a id="sym-278411"></a>

## UNNERuntimeIREESettings::GetCategoryName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREESettings.h, строка 96 · prototype

```
FName UNNERuntimeIREESettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278408)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-278412"></a>

## UNNERuntimeIREESettings::GetSectionText

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREESettings.h, строка 98 · prototype

```
FText UNNERuntimeIREESettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278409)

<a id="sym-278413"></a>

## UE::NNERuntimeIREE::Private::FTensor::FTensor

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREETensor.h, строка 15 · prototype

```
UE::NNERuntimeIREE::Private::FTensor::FTensor()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-278414"></a>

## UE::NNERuntimeIREE::Private::FTensor::GetShape

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREETensor.h, строка 18 · function

```
const NNE::FTensorShape & UE::NNERuntimeIREE::Private::FTensor::GetShape() const
```

Границы Ctags · строки 18–21

```
20 Возвращает Shape
```

<a id="sym-278415"></a>

## UE::NNERuntimeIREE::Private::FTensor::GetDataSize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREETensor.h, строка 23 · function

```
uint64 UE::NNERuntimeIREE::Private::FTensor::GetDataSize() const
```

AST · строки 23–26

```
25 Возвращает DataSize
```

<a id="sym-278416"></a>

## UE::NNERuntimeIREE::Private::FTensor::Make

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREETensor.h, строка 28 · function

```
FTensor UE::NNERuntimeIREE::Private::FTensor::Make(const NNE::FTensorShape & InShape,ENNETensorDataType DataType)
```

AST · строки 28–36

```
30 Вызывает check(InShape.Volume() <= TNumericLimits<uint32>::Max())
32 Объявляет — FTensor Tensor;
33 Записывает в Tensor.Shape значение InShape
34 Записывает в Tensor.DataSize значение (uint64)NNE::GetTensorDataTypeSizeInBytes(DataType) * InShape.Volume()
35 Возвращает Tensor
```

<a id="sym-278417"></a>

## UE::NNERuntimeIREE::Private::FTensor::MakeFromSymbolicDesc

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREE/Private/NNERuntimeIREETensor.h, строка 38 · function

```
FTensor UE::NNERuntimeIREE::Private::FTensor::MakeFromSymbolicDesc(const NNE::FTensorDesc & TensorDesc)
```

AST · строки 38–41

```
40 Возвращает Make(NNE::FTensorShape::MakeFromSymbolic(TensorDesc.GetShape()), TensorDesc.GetDataType())
```

<a id="sym-278418"></a>

## FNNERuntimeIREEEditorModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEEditorModule.cpp, строка 8 · function

```
void FNNERuntimeIREEEditorModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-278419"></a>

## FNNERuntimeIREEEditorModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEEditorModule.cpp, строка 12 · function

```
void FNNERuntimeIREEEditorModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-278420"></a>

## FNNERuntimeIREEEditorModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEEditorModule.h, строка 11 · prototype

```
void FNNERuntimeIREEEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0279.md#sym-278418)

<a id="sym-278421"></a>

## FNNERuntimeIREEEditorModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEEditorModule.h, строка 12 · prototype

```
void FNNERuntimeIREEEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0279.md#sym-278419)

<a id="sym-278422"></a>

## SMLIRImportWindow::SLATE_BEGIN_ARGS

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 32 · function

```
SMLIRImportWindow::SLATE_BEGIN_ARGS(SMLIRImportWindow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-278423"></a>

## SMLIRImportWindow::SLATE_ARGUMENT

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 33 · prototype

```
SMLIRImportWindow::SLATE_ARGUMENT(TConstArrayView<UE::NNERuntimeIREE::FFunctionMetaData>,MetaData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-278424"></a>

## SMLIRImportWindow::OnSelectFunctionContent

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 39 · prototype

```
TSharedRef<SWidget> SMLIRImportWindow::OnSelectFunctionContent()
```

[Разбор связанной реализации](symbols-0279.md#sym-278431)

<a id="sym-278425"></a>

## SMLIRImportWindow::OnSelectFunctionChange

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 40 · prototype

```
void SMLIRImportWindow::OnSelectFunctionChange(int32 Index)
```

[Разбор связанной реализации](symbols-0279.md#sym-278432)

<a id="sym-278426"></a>

## SMLIRImportWindow::GetCurrentSelectedFunction

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 41 · prototype

```
FText SMLIRImportWindow::GetCurrentSelectedFunction() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278433)

<a id="sym-278427"></a>

## SMLIRImportWindow::GetCurrentSelectedFunctionIndex

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 42 · prototype

```
int32 SMLIRImportWindow::GetCurrentSelectedFunctionIndex() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278434)

<a id="sym-278428"></a>

## SMLIRImportWindow::OnImportButtonClicked

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 44 · prototype

```
FReply SMLIRImportWindow::OnImportButtonClicked()
```

[Разбор связанной реализации](symbols-0279.md#sym-278435)

<a id="sym-278429"></a>

## SMLIRImportWindow::ImportButtonClicked

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 45 · prototype

```
bool SMLIRImportWindow::ImportButtonClicked() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278436)

<a id="sym-278430"></a>

## SMLIRImportWindow::Construct

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 54 · function

```
void SMLIRImportWindow::Construct(const FArguments & InArgs)
```

AST · строки 54–93

```
56 Записывает в bImportButtonClicked значение false
57 Записывает в Selection значение 0
58 Записывает в MetaData значение InArgs._MetaData
59 Записывает в WidgetWindow значение InArgs._WidgetWindow
61 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(10.0f, 10.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(NSLOCTEXT("UnrealEd", "NNERuntimeIREEImportFunctionSelectionText", "Neural network main function:")) ] +SVerticalBox::Slot() [ SNew(SComboButton) .OnGetMenuContent(this, &SMLIRImportWindow::OnSelectFunctionContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &SMLIRImportWindow::GetCurrentSelectedFunction) ] ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 10.0f)) [ SNew(SButton) .HAlign(HAlign_Center) .Text(NSLOCTEXT("UnrealEd", "NNERuntimeIREEImportButton", "Import")) .OnClicked(this, &SMLIRImportWindow::OnImportButtonClicked) ] ] ]
```

<a id="sym-278431"></a>

## SMLIRImportWindow::OnSelectFunctionContent

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 95 · function

```
TSharedRef<SWidget> SMLIRImportWindow::OnSelectFunctionContent()
```

AST · строки 95–104

```
97 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
98 Цикл — for (int32 i = 0; i < MetaData.Num(); i++)
100   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &SMLIRImportWindow::OnSelectFunctionChange, i));
101   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(FName(MetaData[i].Name)), TAttribute<FText>(), FSlateIcon(), ItemAction)
103 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-278432"></a>

## SMLIRImportWindow::OnSelectFunctionChange

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 106 · function

```
void SMLIRImportWindow::OnSelectFunctionChange(int32 Index)
```

Выполняет присваивание Selection из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в Selection значение Index
```

<a id="sym-278433"></a>

## SMLIRImportWindow::GetCurrentSelectedFunction

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 111 · function

```
FText SMLIRImportWindow::GetCurrentSelectedFunction() const
```

AST · строки 111–118

```
113 Если (Selection >= 0 && Selection < MetaData.Num())
115   Возвращает FText::FromString(MetaData[Selection].Name)
117 Возвращает FText()
```

<a id="sym-278434"></a>

## SMLIRImportWindow::GetCurrentSelectedFunctionIndex

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 120 · function

```
int32 SMLIRImportWindow::GetCurrentSelectedFunctionIndex() const
```

AST · строки 120–123

```
122 Возвращает Selection
```

<a id="sym-278435"></a>

## SMLIRImportWindow::OnImportButtonClicked

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 125 · function

```
FReply SMLIRImportWindow::OnImportButtonClicked()
```

AST · строки 125–133

```
127 Записывает в bImportButtonClicked значение true
128 Если (WidgetWindow.IsValid())
130   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
132 Возвращает FReply::Handled()
```

<a id="sym-278436"></a>

## SMLIRImportWindow::ImportButtonClicked

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 135 · function

```
bool SMLIRImportWindow::ImportButtonClicked() const
```

AST · строки 135–138

```
137 Возвращает bImportButtonClicked
```

<a id="sym-278437"></a>

## UNNERuntimeIREEModelDataFactory::UNNERuntimeIREEModelDataFactory

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 140 · function

```
UNNERuntimeIREEModelDataFactory::UNNERuntimeIREEModelDataFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 140–147

```
140 Инициализирует — : UFactory(ObjectInitializer)
142 Записывает в bCreateNew значение false
143 Записывает в bEditorImport значение true
144 Записывает в SupportedClass значение UNNEModelData::StaticClass()
145 Записывает в ImportPriority значение DefaultImportPriority
146 Вызывает Formats.Add("mlir;Multi-Level Intermediate Representation Format")
```

<a id="sym-278438"></a>

## UNNERuntimeIREEModelDataFactory::FactoryCreateBinary

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 149 · function

```
UObject * UNNERuntimeIREEModelDataFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 149–221

```
151 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, Class, InParent, Name, Type)
153 Если (!Type || !Buffer || !BufferEnd || BufferEnd - Buffer <= 0)
155   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
156   Возвращает nullptr
159 Объявляет — TConstArrayView<uint8> BufferView = MakeArrayView(Buffer, BufferEnd - Buffer);
161 Объявляет — UE::NNERuntimeIREE::FModuleMetaData ModuleMetaData{};
162 Если (!ModuleMetaData.ParseFromBuffer(BufferView))
164   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "UNNERuntimeIREEModelDataFactory failed to parse the models meta data")
165   Возвращает nullptr
167 Если (ModuleMetaData.FunctionMetaData.IsEmpty())
169   Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "UNNERuntimeIREEModelDataFactory no public functions found in models meta data")
170   Возвращает nullptr
173 Если (ModuleMetaData.FunctionMetaData.Num() > 1)
175   Объявляет — TSharedPtr<SWindow> ParentWindow;
176   Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
178     Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
179     Записывает в ParentWindow значение MainFrame.GetParentWindow()
182   Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(NSLOCTEXT("UnrealEd", "NNERuntimeIREEImportWindowTitle", "MLIR Import Options")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea);
187   Объявляет — TSharedPtr<SMLIRImportWindow> ImportWindow;
188   Вызывает Window->SetContent ( SAssignNew(ImportWindow, SMLIRImportWindow) .MetaData(ModuleMetaData.FunctionMetaData) .WidgetWindow(Window) )
195   Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
197   Если (!ImportWindow->ImportButtonClicked())
199     Вызывает UE_LOGF(LogNNERuntimeIREE, Error, "UNNERuntimeIREEModelDataFactory could not import the model! Please select the neural network main function in the import dialog!")
200     Возвращает nullptr
203   Объявляет — UE::NNERuntimeIREE::FFunctionMetaData Swapper = ModuleMetaData.FunctionMetaData[0];
204   Записывает в ModuleMetaData.FunctionMetaData[0] значение ModuleMetaData.FunctionMetaData[ImportWindow->GetCurrentSelectedFunctionIndex()]
205   Записывает в ModuleMetaData.FunctionMetaData[ImportWindow->GetCurrentSelectedFunctionIndex()] значение Swapper
208 Объявляет — TArray<uint8> MetaDataByteArray;
209 Объявляет — FMemoryWriter Writer(MetaDataByteArray, /*bIsPersitent =*/ true);
210 Вызывает ModuleMetaData.Serialize(Writer)
212 Объявляет — TMap<FString, TConstArrayView64<uint8>> AdditionalFileData;
213 Вызывает AdditionalFileData.Add("IREEModuleMetaData", MetaDataByteArray)
215 Объявляет — UNNEModelData* ModelData = NewObject<UNNEModelData>(InParent, Class, Name, Flags);
216 Вызывает ModelData->Init(Type, BufferView, AdditionalFileData)
218 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, ModelData)
220 Возвращает ModelData
```

<a id="sym-278439"></a>

## UNNERuntimeIREEModelDataFactory::FactoryCanImport

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Private/NNERuntimeIREEModelDataFactory.cpp, строка 223 · function

```
bool UNNERuntimeIREEModelDataFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 223–226

```
225 Возвращает Filename.EndsWith(FString("mlir"))
```

<a id="sym-278440"></a>

## UNNERuntimeIREEModelDataFactory::UNNERuntimeIREEModelDataFactory

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Public/NNERuntimeIREEModelDataFactory.h, строка 16 · prototype

```
UNNERuntimeIREEModelDataFactory::UNNERuntimeIREEModelDataFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0279.md#sym-278437)

<a id="sym-278441"></a>

## UNNERuntimeIREEModelDataFactory::FactoryCreateBinary

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Public/NNERuntimeIREEModelDataFactory.h, строка 20 · prototype

```
UObject * UNNERuntimeIREEModelDataFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0279.md#sym-278438)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-278442"></a>

## UNNERuntimeIREEModelDataFactory::FactoryCanImport

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEEditor/Public/NNERuntimeIREEModelDataFactory.h, строка 21 · prototype

```
bool UNNERuntimeIREEModelDataFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0279.md#sym-278439)

<a id="sym-278443"></a>

## FNNERuntimeIREEShader::DECLARE_SHADER_TYPE

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShader.h, строка 14 · prototype

```
FNNERuntimeIREEShader::DECLARE_SHADER_TYPE(FNNERuntimeIREEShader,NNERuntimeIREE)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-278444"></a>

## FNNERuntimeIREEShader::FNNERuntimeIREEShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShader.h, строка 17 · prototype

```
FNNERuntimeIREEShader::FNNERuntimeIREEShader()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-278445"></a>

## FNNERuntimeIREEShader::FNNERuntimeIREEShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShader.h, строка 18 · prototype

```
FNNERuntimeIREEShader::FNNERuntimeIREEShader(const FNNERuntimeIREEShaderType::CompiledShaderInitializerType & Initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-278446"></a>

## FNNERuntimeIREEShaderCompileMessage::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderCompileResult.h, строка 29 · function

```
bool FNNERuntimeIREEShaderCompileMessage::operator ==(FNNERuntimeIREEShaderCompileMessage const & Rhs) const
```

AST · строки 29–32

```
31 Возвращает Type == Rhs.Type && Text == Rhs.Text && VirtualFilePath == Rhs.VirtualFilePath && RealFilePath == Rhs.RealFilePath && Line == Rhs.Line && ColumnStart == Rhs.ColumnStart && ColumnEnd == Rhs.ColumnEnd
```

<a id="sym-278447"></a>

## UE::NNERuntimeIREEShader::Internal::FFillBufferCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderFillBufferCS.h, строка 22 · prototype

```
UE::NNERuntimeIREEShader::Internal::FFillBufferCS::DECLARE_GLOBAL_SHADER(FFillBufferCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-278448"></a>

## UE::NNERuntimeIREEShader::Internal::FFillBufferCS::SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderFillBufferCS.h, строка 27 · prototype

```
FParameters, UE::NNERuntimeIREEShader::Internal::FFillBufferCS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWByteAddressBuffer,TargetBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1781)

<a id="sym-278449"></a>

## UE::NNERuntimeIREEShader::Internal::FFillBufferCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderFillBufferCS.h, строка 33 · prototype

```
void UE::NNERuntimeIREEShader::Internal::FFillBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0279.md#sym-278556)

<a id="sym-278450"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNERuntimeIREEShader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-278451"></a>

## FNNERuntimeIREEShaderParametersMetadataAllocations::FNNERuntimeIREEShaderParametersMetadataAllocations

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderMetadataAllocations.h, строка 19 · prototype

```
FNNERuntimeIREEShaderParametersMetadataAllocations::FNNERuntimeIREEShaderParametersMetadataAllocations()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-278452"></a>

## FNNERuntimeIREEShaderParametersMetadataAllocations::FNNERuntimeIREEShaderParametersMetadataAllocations

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderMetadataAllocations.h, строка 20 · prototype

```
FNNERuntimeIREEShaderParametersMetadataAllocations::FNNERuntimeIREEShaderParametersMetadataAllocations(FNNERuntimeIREEShaderParametersMetadataAllocations & Other)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-278453"></a>

## FNNERuntimeIREEShaderParametersMetadataAllocations::~FNNERuntimeIREEShaderParametersMetadataAllocations

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderMetadataAllocations.h, строка 22 · prototype

```
FNNERuntimeIREEShaderParametersMetadataAllocations::~FNNERuntimeIREEShaderParametersMetadataAllocations()
```

[Разбор связанной реализации](symbols-0279.md#sym-278579)

<a id="sym-278454"></a>

## FNNERuntimeIREECompilationOutput::DECLARE_TYPE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 26 · prototype

```
FNNERuntimeIREECompilationOutput::DECLARE_TYPE_LAYOUT(FNNERuntimeIREECompilationOutput,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-278455"></a>

## FNNERuntimeIREECompilationOutput::FNNERuntimeIREECompilationOutput

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 28 · function

```
FNNERuntimeIREECompilationOutput::FNNERuntimeIREECompilationOutput()
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-278456"></a>

## FNNERuntimeIREEShaderMapId::DECLARE_TYPE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 35 · prototype

```
FNNERuntimeIREEShaderMapId::DECLARE_TYPE_LAYOUT(FNNERuntimeIREEShaderMapId,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-278457"></a>

## FNNERuntimeIREEShaderMapId::LAYOUT_FIELD

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 38 · prototype

```
FNNERuntimeIREEShaderMapId::LAYOUT_FIELD(ERHIFeatureLevel::Type,FeatureLevel)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Feature level that the shader map is going to be compiled for.
```

<a id="sym-278458"></a>

## FNNERuntimeIREEShaderMapId::LAYOUT_FIELD

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 43 · prototype

```
FNNERuntimeIREEShaderMapId::LAYOUT_FIELD(uint64,ShaderCodeHash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The hash computed from the shader code generated by the library.
```

<a id="sym-278459"></a>

## FNNERuntimeIREEShaderMapId::LAYOUT_FIELD

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 46 · prototype

```
FNNERuntimeIREEShaderMapId::LAYOUT_FIELD(TMemoryImageArray<FShaderTypeDependency>,ShaderTypeDependencies)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Shader types of shaders that are inlined in this shader map in the DDC.
```

<a id="sym-278460"></a>

## FNNERuntimeIREEShaderMapId::LAYOUT_FIELD

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 51 · prototype

```
FNNERuntimeIREEShaderMapId::LAYOUT_FIELD(FPlatformTypeLayoutParameters,LayoutParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Type layout parameters of the memory image
```

<a id="sym-278461"></a>

## FNNERuntimeIREEShaderMapId::FNNERuntimeIREEShaderMapId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 54 · function

```
FNNERuntimeIREEShaderMapId::FNNERuntimeIREEShaderMapId()
```

AST · строки 54–56

```
55 Инициализирует — : FeatureLevel(ERHIFeatureLevel::SM5)
56 Пустое тело функции.
```

<a id="sym-278462"></a>

## FNNERuntimeIREEShaderMapId::~FNNERuntimeIREEShaderMapId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 58 · prototype

```
FNNERuntimeIREEShaderMapId::~FNNERuntimeIREEShaderMapId()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-278463"></a>

## FNNERuntimeIREEShaderMapId::SetShaderDependencies

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 61 · prototype

```
void FNNERuntimeIREEShaderMapId::SetShaderDependencies(const TArray<FShaderType * > & InShaderTypes,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0279.md#sym-278606)

<a id="sym-278464"></a>

## GetTypeHash

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 66 · function

```
uint32 GetTypeHash(const FNNERuntimeIREEShaderMapId & Ref)
```

Возвращает результат GetTypeHash с аргументами Ref.ShaderCodeHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GetTypeHash(Ref.ShaderCodeHash)
```

<a id="sym-278465"></a>

## FNNERuntimeIREEShaderMapId::GetSizeBytes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 71 · function

```
SIZE_T FNNERuntimeIREEShaderMapId::GetSizeBytes() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает sizeof(*this)
```

<a id="sym-278466"></a>

## FNNERuntimeIREEShaderMapId::GetKernelHash

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 77 · prototype

```
uint64 FNNERuntimeIREEShaderMapId::GetKernelHash() const
```

[Разбор связанной реализации](symbols-0279.md#sym-278560)

Комментарий исходника

```
Hashes the kernel specific part of this shader map Id.
```

<a id="sym-278467"></a>

## FNNERuntimeIREEShaderMapId::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 85 · prototype

```
bool FNNERuntimeIREEShaderMapId::operator ==(const FNNERuntimeIREEShaderMapId & InReferenceSet) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278561)

Комментарий исходника

```
Tests this set against another for equality, disregarding override settings.

@param InReferenceSet	The set to compare against
@return					true if the sets are equal
```

<a id="sym-278468"></a>

## FNNERuntimeIREEShaderMapId::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 87 · function

```
bool FNNERuntimeIREEShaderMapId::operator !=(const FNNERuntimeIREEShaderMapId & InReferenceSet) const
```

AST · строки 87–90

```
89 Возвращает !(*this == InReferenceSet)
```

<a id="sym-278469"></a>

## FNNERuntimeIREEShaderMapId::AppendKeyString

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 94 · prototype

```
void FNNERuntimeIREEShaderMapId::AppendKeyString(FString & OutKeyString) const
```

Комментарий исходника

```
Appends string representations of this Id to a key string.
```

<a id="sym-278470"></a>

## FNNERuntimeIREEShaderMapId::ContainsShaderType

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 98 · prototype

```
bool FNNERuntimeIREEShaderMapId::ContainsShaderType(const FShaderType * ShaderType) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278607)

Комментарий исходника

```
Returns true if the requested shader type is a dependency of this shader map Id.
```

<a id="sym-278471"></a>

## FNNERuntimeIREEShaderMapContent::DECLARE_TYPE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 105 · prototype

```
FNNERuntimeIREEShaderMapContent::DECLARE_TYPE_LAYOUT(FNNERuntimeIREEShaderMapContent,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-278472"></a>

## FNNERuntimeIREEShaderMapContent::FNNERuntimeIREEShaderMapContent

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 107 · function

```
FNNERuntimeIREEShaderMapContent::FNNERuntimeIREEShaderMapContent(EShaderPlatform InPlatform)
```

AST · строки 107–107

```
107 Инициализирует — : Super(InPlatform)
107 Пустое тело функции.
```

<a id="sym-278473"></a>

## FNNERuntimeIREEShaderMapContent::LAYOUT_FIELD

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 110 · prototype

```
FNNERuntimeIREEShaderMapContent::LAYOUT_FIELD(FMemoryImageString,FriendlyName)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The kernel's user friendly name
```

<a id="sym-278474"></a>

## FNNERuntimeIREEShaderMapContent::LAYOUT_FIELD

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 113 · prototype

```
FNNERuntimeIREEShaderMapContent::LAYOUT_FIELD(FNNERuntimeIREEShaderMapId,ShaderMapId)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The static parameter set that this shader map was compiled with
```

<a id="sym-278475"></a>

## FNNERuntimeIREEShaderMapContent::LAYOUT_FIELD

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 116 · prototype

```
FNNERuntimeIREEShaderMapContent::LAYOUT_FIELD(FNNERuntimeIREECompilationOutput,CompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Shader compilation output
```

<a id="sym-278476"></a>

## FNNERuntimeIREEShaderMap::FindId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 134 · prototype

```
FNNERuntimeIREEShaderMap * FNNERuntimeIREEShaderMap::FindId(const FNNERuntimeIREEShaderMapId & InShaderMapId,EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-0279.md#sym-278564)

Комментарий исходника

```
Finds the shader map for a kernel.
@param InShaderMapId - Id to find
@param Platform - The platform to lookup for
@return nullptr if no cached shader map was found.
```

<a id="sym-278477"></a>

## FNNERuntimeIREEShaderMap::GetShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 137 · function

```
TShaderRef<ShaderType> FNNERuntimeIREEShaderMap::GetShader(int32 PermutationId) const
```

AST · строки 137–137

```
137 Возвращает TShaderRef<ShaderType>(GetContent()->GetShader<ShaderType>(PermutationId), *this)
```

<a id="sym-278478"></a>

## FNNERuntimeIREEShaderMap::GetShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 138 · function

```
TShaderRef<FShader> FNNERuntimeIREEShaderMap::GetShader(FShaderType * ShaderType,int32 PermutationId) const
```

AST · строки 138–138

```
138 Возвращает TShaderRef<FShader>(GetContent()->GetShader(ShaderType, PermutationId), *this)
```

<a id="sym-278479"></a>

## FNNERuntimeIREEShaderMap::FNNERuntimeIREEShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 140 · prototype

```
FNNERuntimeIREEShaderMap::FNNERuntimeIREEShaderMap()
```

[Разбор связанной реализации](symbols-0279.md#sym-278576)

<a id="sym-278480"></a>

## FNNERuntimeIREEShaderMap::~FNNERuntimeIREEShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 141 · prototype

```
FNNERuntimeIREEShaderMap::~FNNERuntimeIREEShaderMap()
```

[Разбор связанной реализации](symbols-0279.md#sym-278577)

<a id="sym-278481"></a>

## FNNERuntimeIREEShaderMap::Compile

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 150 · prototype

```
void FNNERuntimeIREEShaderMap::Compile(FNNERuntimeIREEResource * InKernel,const FNNERuntimeIREEShaderMapId & InShaderMapId,TRefCountPtr<FSharedShaderCompilerEnvironment> InCompilationEnvironment,const FNNERuntimeIREECompilationOutput & InCompilationOutput,EShaderPlatform InPlatform,bool bSynchronousCompile,bool bApplyCompletedShaderMapForRendering)
```

[Разбор связанной реализации](symbols-0279.md#sym-278565)

Комментарий исходника

```
Compiles the shaders for a kernel and caches them in this shader map.
@param InKernel - The kernel to compile shaders for.
@param InShaderMapId - the set of static parameters to compile for
@param InPlatform - The platform to compile to
```

<a id="sym-278482"></a>

## FNNERuntimeIREEShaderMap::ProcessCompilationResults

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 161 · prototype

```
bool FNNERuntimeIREEShaderMap::ProcessCompilationResults(const TArray<FShaderCommonCompileJobPtr> & InCompilationResults,int32 & InOutResultIndex,float & InOutTimeBudget)
```

[Разбор связанной реализации](symbols-0279.md#sym-278567)

Комментарий исходника

```
Sorts the incoming compiled jobs into the appropriate shader maps, and finalizes this shader map so that it can be used for rendering.
```

<a id="sym-278483"></a>

## FNNERuntimeIREEShaderMap::IsComplete

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 169 · prototype

```
bool FNNERuntimeIREEShaderMap::IsComplete(const FNNERuntimeIREEResource * InKernel,bool bSilent)
```

[Разбор связанной реализации](symbols-0279.md#sym-278569)

Комментарий исходника

```
Checks whether the shader map is missing any shader types necessary for the given kernel.
@param InKernel - The NNERuntimeIREE shader resource which is checked.
@return True if the shader map has all of the shader types necessary.
```

<a id="sym-278484"></a>

## FNNERuntimeIREEShaderMap::GetShaderList

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 172 · prototype

```
void FNNERuntimeIREEShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278570)

Комментарий исходника

```
Builds a list of the shaders in a shader map.
```

<a id="sym-278485"></a>

## FNNERuntimeIREEShaderMap::GetShaderList

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 173 · prototype

```
void FNNERuntimeIREEShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278571)

<a id="sym-278486"></a>

## FNNERuntimeIREEShaderMap::GetShaderPipelineList

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 174 · prototype

```
void FNNERuntimeIREEShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278572)

<a id="sym-278487"></a>

## FNNERuntimeIREEShaderMap::Register

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 177 · prototype

```
void FNNERuntimeIREEShaderMap::Register(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0279.md#sym-278573)

Комментарий исходника

```
Registers a NNERuntimeIREE shader map in the global map so it can be used.
```

<a id="sym-278488"></a>

## FNNERuntimeIREEShaderMap::AddRef

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 180 · prototype

```
void FNNERuntimeIREEShaderMap::AddRef()
```

[Разбор связанной реализации](symbols-0279.md#sym-278574)

Комментарий исходника

```
Reference counting.
```

<a id="sym-278489"></a>

## FNNERuntimeIREEShaderMap::Release

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 181 · prototype

```
void FNNERuntimeIREEShaderMap::Release()
```

[Разбор связанной реализации](symbols-0279.md#sym-278575)

<a id="sym-278490"></a>

## FNNERuntimeIREEShaderMap::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 184 · prototype

```
bool FNNERuntimeIREEShaderMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0279.md#sym-278578)

Комментарий исходника

```
Serializes the shader map.
```

<a id="sym-278491"></a>

## FNNERuntimeIREEShaderMap::GetShaderMapId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 187 · function

```
const FNNERuntimeIREEShaderMapId & FNNERuntimeIREEShaderMap::GetShaderMapId() const
```

Границы Ctags · строки 187–187

```
187 Возвращает GetContent()->ShaderMapId
```

<a id="sym-278492"></a>

## FNNERuntimeIREEShaderMap::GetShaderPlatform

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 188 · function

```
EShaderPlatform FNNERuntimeIREEShaderMap::GetShaderPlatform() const
```

AST · строки 188–188

```
188 Возвращает GetContent()->GetShaderPlatform()
```

<a id="sym-278493"></a>

## FNNERuntimeIREEShaderMap::GetFriendlyName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 189 · function

```
const FMemoryImageString & FNNERuntimeIREEShaderMap::GetFriendlyName() const
```

Границы Ctags · строки 189–189

```
189 Возвращает GetContent()->FriendlyName
```

<a id="sym-278494"></a>

## FNNERuntimeIREEShaderMap::IsCompilationFinalized

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 190 · function

```
bool FNNERuntimeIREEShaderMap::IsCompilationFinalized() const
```

AST · строки 190–190

```
190 Возвращает bCompilationFinalized
```

<a id="sym-278495"></a>

## FNNERuntimeIREEShaderMap::CompiledSuccessfully

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 191 · function

```
bool FNNERuntimeIREEShaderMap::CompiledSuccessfully() const
```

AST · строки 191–191

```
191 Возвращает bCompiledSuccessfully
```

<a id="sym-278496"></a>

## FNNERuntimeIREEShaderMap::GetInFlightShaderMaps

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 194 · function

```
TMap<TRefCountPtr<FNNERuntimeIREEShaderMap>,TArray<FNNERuntimeIREEResource * >> & FNNERuntimeIREEShaderMap::GetInFlightShaderMaps()
```

Границы Ctags · строки 194–194

```
194 Возвращает ShaderMapsBeingCompiled
```

<a id="sym-278497"></a>

## FNNERuntimeIREEShaderMap::SetCompiledSuccessfully

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 196 · function

```
void FNNERuntimeIREEShaderMap::SetCompiledSuccessfully(bool bSuccess)
```

Выполняет присваивание bCompiledSuccessfully из bSuccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в bCompiledSuccessfully значение bSuccess
```

<a id="sym-278498"></a>

## FNNERuntimeIREEShaderMap::GetNumRefs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 199 · function

```
int32 FNNERuntimeIREEShaderMap::GetNumRefs() const
```

AST · строки 199–199

```
199 Возвращает NumRefs
```

<a id="sym-278499"></a>

## FNNERuntimeIREEShaderMap::GetCompilingId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 200 · function

```
uint32 FNNERuntimeIREEShaderMap::GetCompilingId()
```

AST · строки 200–200

```
200 Возвращает CompilingId
```

<a id="sym-278500"></a>

## FNNERuntimeIREEShaderMap::ProcessCompilationResultsForSingleJob

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 204 · prototype

```
FShader * FNNERuntimeIREEShaderMap::ProcessCompilationResultsForSingleJob(FShaderCompileJob & InSingleJob,uint64 InShaderMapHash)
```

[Разбор связанной реализации](symbols-0279.md#sym-278566)

<a id="sym-278501"></a>

## FNNERuntimeIREEShaderMap::IsIREEShaderComplete

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 207 · prototype

```
bool FNNERuntimeIREEShaderMap::IsIREEShaderComplete(const FNNERuntimeIREEResource * InKernel,const FNNERuntimeIREEShaderType * InShaderType,bool bSilent)
```

[Разбор связанной реализации](symbols-0279.md#sym-278568)

<a id="sym-278502"></a>

## FNNERuntimeIREEResource::FNNERuntimeIREEResource

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 251 · prototype

```
FNNERuntimeIREEResource::FNNERuntimeIREEResource()
```

[Разбор связанной реализации](symbols-0279.md#sym-278588)

<a id="sym-278503"></a>

## FNNERuntimeIREEResource::~FNNERuntimeIREEResource

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 252 · prototype

```
FNNERuntimeIREEResource::~FNNERuntimeIREEResource()
```

[Разбор связанной реализации](symbols-0279.md#sym-278589)

<a id="sym-278504"></a>

## FNNERuntimeIREEResource::CacheShaders

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 258 · prototype

```
bool FNNERuntimeIREEResource::CacheShaders(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

[Разбор связанной реализации](symbols-0279.md#sym-278598)

Комментарий исходника

```
Caches the shaders for this kernel with no static parameters on the given platform.
This is used by UKernel
```

<a id="sym-278505"></a>

## FNNERuntimeIREEResource::CacheShaders

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 259 · prototype

```
bool FNNERuntimeIREEResource::CacheShaders(const FNNERuntimeIREEShaderMapId & InShaderMapId,EShaderPlatform InPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

[Разбор связанной реализации](symbols-0279.md#sym-278599)

<a id="sym-278506"></a>

## FNNERuntimeIREEResource::ShouldCache

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 269 · prototype

```
bool FNNERuntimeIREEResource::ShouldCache(EShaderPlatform InPlatform,const FShaderType * InShaderType) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278590)

Комментарий исходника

```
Should the shader for this kernel with the given platform and shader type combination be compiled

@param InPlatform		The platform currently being compiled for
@param InShaderType		Which shader is being compiled

@return true if the shader should be compiled
```

<a id="sym-278507"></a>

## FNNERuntimeIREEResource::SerializeShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 271 · prototype

```
bool FNNERuntimeIREEResource::SerializeShaderMap(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0279.md#sym-278591)

<a id="sym-278508"></a>

## FNNERuntimeIREEResource::GetDependentShaderTypes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 273 · prototype

```
void FNNERuntimeIREEResource::GetDependentShaderTypes(EShaderPlatform InPlatform,TArray<FShaderType * > & OutShaderTypes) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278596)

<a id="sym-278509"></a>

## FNNERuntimeIREEResource::GetShaderMapId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 274 · prototype

```
void FNNERuntimeIREEResource::GetShaderMapId(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,FNNERuntimeIREEShaderMapId & OutId) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278597)

<a id="sym-278510"></a>

## FNNERuntimeIREEResource::NotifyCompilationFinished

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 279 · prototype

```
void FNNERuntimeIREEResource::NotifyCompilationFinished(FString const & ResultMessage)
```

[Разбор связанной реализации](symbols-0279.md#sym-278594)

Комментарий исходника

```
Called when compilation finishes, after the GameThreadShaderMap is set and the render command to set the RenderThreadShaderMap is queued
```

<a id="sym-278511"></a>

## FNNERuntimeIREEResource::CancelCompilation

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 285 · prototype

```
void FNNERuntimeIREEResource::CancelCompilation()
```

Комментарий исходника

```
Cancels all outstanding compilation jobs
```

<a id="sym-278512"></a>

## FNNERuntimeIREEResource::FinishCompilation

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 290 · prototype

```
void FNNERuntimeIREEResource::FinishCompilation()
```

[Разбор связанной реализации](symbols-0279.md#sym-278595)

Комментарий исходника

```
Blocks until compilation has completed. Returns immediately if a compilation is not outstanding.
```

<a id="sym-278513"></a>

## FNNERuntimeIREEResource::GetCompilationResults

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 294 · function

```
FNNERuntimeIREEShaderCompileResults const & FNNERuntimeIREEResource::GetCompilationResults() const
```

Границы Ctags · строки 294–294

```
294 Возвращает CompilationResults
```

<a id="sym-278514"></a>

## FNNERuntimeIREEResource::SetCompilationResults

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 295 · function

```
void FNNERuntimeIREEResource::SetCompilationResults(FNNERuntimeIREEShaderCompileResults const & InCompilationResults)
```

Выполняет присваивание CompilationResults из InCompilationResults. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–295

```
295 Записывает в CompilationResults значение InCompilationResults
```

<a id="sym-278515"></a>

## FNNERuntimeIREEResource::GetFeatureLevel

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 297 · function

```
ERHIFeatureLevel::Type FNNERuntimeIREEResource::GetFeatureLevel() const
```

AST · строки 297–297

```
297 Возвращает FeatureLevel
```

<a id="sym-278516"></a>

## FNNERuntimeIREEResource::GetGameThreadShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 299 · function

```
FNNERuntimeIREEShaderMap * FNNERuntimeIREEResource::GetGameThreadShaderMap() const
```

AST · строки 299–303

```
301 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
302 Возвращает GameThreadShaderMap
```

<a id="sym-278517"></a>

## FNNERuntimeIREEResource::GetOwnerFName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 306 · function

```
FName FNNERuntimeIREEResource::GetOwnerFName() const
```

AST · строки 306–309

```
308 Возвращает AssetPath
```

<a id="sym-278518"></a>

## FNNERuntimeIREEResource::SetGameThreadShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 312 · function

```
void FNNERuntimeIREEResource::SetGameThreadShaderMap(FNNERuntimeIREEShaderMap * InShaderMap)
```

AST · строки 312–320

```
314 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
315 Записывает в GameThreadShaderMap значение InShaderMap
316 Если (LIKELY(GameThreadShaderMap))
318   Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
```

<a id="sym-278519"></a>

## FNNERuntimeIREEResource::SetRenderingThreadShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 323 · prototype

```
void FNNERuntimeIREEResource::SetRenderingThreadShaderMap(FNNERuntimeIREEShaderMap * InShaderMap)
```

[Разбор связанной реализации](symbols-0279.md#sym-278592)

Комментарий исходника

```
Note: SetGameThreadShaderMap must also be called with the same value, but from the game thread.
```

<a id="sym-278520"></a>

## FNNERuntimeIREEResource::AddCompileId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 325 · function

```
void FNNERuntimeIREEResource::AddCompileId(uint32 InIdentifier)
```

Передаёт управление OutstandingCompileShaderMapIds.Add с аргументами InIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает OutstandingCompileShaderMapIds.Add(InIdentifier)
```

<a id="sym-278521"></a>

## FNNERuntimeIREEResource::RemoveOutstandingCompileId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 330 · prototype

```
void FNNERuntimeIREEResource::RemoveOutstandingCompileId(const int32 InOldOutstandingCompileShaderMapId)
```

[Разбор связанной реализации](symbols-0279.md#sym-278593)

<a id="sym-278522"></a>

## FNNERuntimeIREEResource::GetHLSLSource

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 332 · function

```
const FString & FNNERuntimeIREEResource::GetHLSLSource() const
```

Границы Ctags · строки 332–335

```
334 Возвращает ShaderSource
```

<a id="sym-278523"></a>

## FNNERuntimeIREEResource::GetEntryPoint

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 337 · function

```
const FString & FNNERuntimeIREEResource::GetEntryPoint() const
```

Границы Ctags · строки 337–340

```
339 Возвращает ShaderEntryPoint
```

<a id="sym-278524"></a>

## FNNERuntimeIREEResource::GetShaderParamMetadata

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 342 · function

```
const FShaderParametersMetadata * FNNERuntimeIREEResource::GetShaderParamMetadata() const
```

AST · строки 342–345

```
344 Возвращает ShaderParameterMetadata
```

<a id="sym-278525"></a>

## FNNERuntimeIREEResource::GetFriendlyName

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 347 · function

```
const FString & FNNERuntimeIREEResource::GetFriendlyName() const
```

Границы Ctags · строки 347–347

```
347 Возвращает FriendlyName
```

<a id="sym-278526"></a>

## FNNERuntimeIREEResource::GetNumPermutations

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 349 · function

```
int32 FNNERuntimeIREEResource::GetNumPermutations() const
```

AST · строки 349–349

```
349 Возвращает 1
```

<a id="sym-278527"></a>

## FNNERuntimeIREEResource::SetupResource

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 351 · prototype

```
void FNNERuntimeIREEResource::SetupResource(ERHIFeatureLevel::Type InFeatureLevel,FString const & InFriendlyName,FString const & InShaderEntryPoint,FString const & InShaderHashKey,FString const & InShaderSource,TUniquePtr<FNNERuntimeIREEShaderParametersMetadataAllocations> InShaderParameterMetadataAllocations,FShaderParametersMetadata * InShaderParameterMetadata,FName const & InAssetPath,TConstArrayView<uint32> InBufferBindings)
```

[Разбор связанной реализации](symbols-0279.md#sym-278600)

<a id="sym-278528"></a>

## FNNERuntimeIREEResource::GetShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 363 · prototype

```
TShaderRef<FNNERuntimeIREEShader> FNNERuntimeIREEResource::GetShader(int32 PermutationId) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278601)

<a id="sym-278529"></a>

## FNNERuntimeIREEResource::IsSame

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 365 · prototype

```
bool FNNERuntimeIREEResource::IsSame(const FNNERuntimeIREEShaderMapId & InId) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278602)

<a id="sym-278530"></a>

## FNNERuntimeIREEResource::GetBindingIndex

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 367 · prototype

```
uint32 FNNERuntimeIREEResource::GetBindingIndex(uint32 BufferIdx) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278603)

<a id="sym-278531"></a>

## FNNERuntimeIREEResource::GetShaderMapIDsWithUnfinishedCompilation

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 374 · prototype

```
void FNNERuntimeIREEResource::GetShaderMapIDsWithUnfinishedCompilation(TArray<int32> & OutShaderMapIds)
```

[Разбор связанной реализации](symbols-0279.md#sym-278604)

Комментарий исходника

```
Fills the passed array with IDs of shader maps unfinished compilation jobs.
```

<a id="sym-278532"></a>

## FNNERuntimeIREEResource::BeginCompileShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderShared.h, строка 418 · prototype

```
bool FNNERuntimeIREEResource::BeginCompileShaderMap(const FNNERuntimeIREEShaderMapId & InShaderMapId,EShaderPlatform InPlatform,TRefCountPtr<FNNERuntimeIREEShaderMap> & OutShaderMap,bool bApplyCompletedShaderMapForRendering,bool bSynchronous=false)
```

[Разбор связанной реализации](symbols-0279.md#sym-278605)

Комментарий исходника

```
Compiles this kernel for InPlatform, storing the result in OutShaderMap if the compile was synchronous
```

<a id="sym-278533"></a>

## FNNERuntimeIREEShaderPermutationParameters::FNNERuntimeIREEShaderPermutationParameters

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderType.h, строка 24 · function

```
FNNERuntimeIREEShaderPermutationParameters::FNNERuntimeIREEShaderPermutationParameters(EShaderPlatform InPlatform)
```

AST · строки 24–27

```
25 Инициализирует — : FShaderPermutationParameters(InPlatform)
26 Пустое тело функции.
```

<a id="sym-278534"></a>

## FNNERuntimeIREEShaderType::FParameters::FParameters

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderType.h, строка 37 · function

```
FNNERuntimeIREEShaderType::FParameters::FParameters(const FShaderParametersMetadata & InShaderParamMetadata)
```

AST · строки 37–42

```
40 Инициализирует — : ShaderParamMetadata(InShaderParamMetadata)
41 Пустое тело функции.
```

<a id="sym-278535"></a>

## FNNERuntimeIREEShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderType.h, строка 49 · function

```
FNNERuntimeIREEShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType(const FShaderType * InType,const FParameters * InParameters,int32 InPermutationId,const FShaderCompilerOutput & CompilerOutput,uint64 InKernelShaderMapHash,const FString & InDebugDescription)
```

AST · строки 49–68

```
57 Инициализирует — : FGlobalShaderType::CompiledShaderInitializerType( InType, InParameters, InPermutationId, CompilerOutput, InKernelShaderMapHash, nullptr, nullptr ) , DebugDescription(InDebugDescription)
67 Пустое тело функции.
```

<a id="sym-278536"></a>

## FNNERuntimeIREEShaderType::FNNERuntimeIREEShaderType

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderType.h, строка 71 · function

```
FNNERuntimeIREEShaderType::FNNERuntimeIREEShaderType(FTypeLayoutDesc & InTypeLayout,const TCHAR * InName,const TCHAR * InSourceFilename,const TCHAR * InFunctionName,uint32 InFrequency,int32 InTotalPermutationCount,int32 InTotalSpecializationCount,ConstructSerializedType InConstructSerializedRef,ConstructCompiledType InConstructCompiledRef,ShouldCompilePermutationType InShouldCompilePermutationRef,ShouldPrecachePermutationType InShouldPrecachePermutationRef,GetUnspecializedIdType InGetUnspecializedIdRef,GetSpecializationValuesType InGetSpecializationValuesRef,GetRayTracingPayloadTypeType InGetRayTracingPayloadTypeRef,GetShaderBindingLayoutType InGetShaderBindingLayoutTypeRef,ModifyCompilationEnvironmentType InModifyCompilationEnvironmentRef,ValidateCompiledResultType InValidateCompiledResultRef,GetOverrideJobPriorityType InGetOverrideJobPriorityRef,uint32 InTypeSize,const FShaderParametersMetadata * InRootParametersMetadata=nullptr,GetPermutationIdStringType InGetPermutationIdStringRef=nullptr)
```

AST · строки 71–127

```
97 Инициализирует — : FShaderType( EShaderTypeForDynamicCast::NNERuntimeIREE, InTypeLayout, InName, InSourceFilename, InFunctionName, SF_Compute, InTotalPermutationCount, InTotalSpecializationCount, InConstructSerializedRef, InConstructCompiledRef, InShouldCompilePermutationRef, InShouldPrecachePermutationRef, InGetUnspecializedIdRef, InGetSpecializationValuesRef, InGetRayTracingPayloadTypeRef, InGetShaderBindingLayoutTypeRef, #if WITH_EDITOR InModifyCompilationEnvironmentRef, InValidateCompiledResultRef, InGetOverrideJobPriorityRef, #endif // WITH_EDITOR InTypeSize, InRootParametersMetadata #if WITH_EDITOR , InGetPermutationIdStringRef #endif // WITH_EDITOR )
126 Пустое тело функции.
```

<a id="sym-278537"></a>

## FNNERuntimeIREEShaderType::BeginCompileShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderType.h, строка 130 · prototype

```
void FNNERuntimeIREEShaderType::BeginCompileShader(uint32 ShaderMapId,int32 PermutationId,const FNNERuntimeIREEResource * InKernel,FSharedShaderCompilerEnvironment * InCompilationEnvironment,EShaderPlatform Platform,TArray<FShaderCommonCompileJobPtr> & InOutNewJobs,FShaderTarget Target)
```

[Разбор связанной реализации](symbols-0279.md#sym-278562)

<a id="sym-278538"></a>

## FNNERuntimeIREEShaderType::FinishCompileShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderType.h, строка 143 · prototype

```
FShader * FNNERuntimeIREEShaderType::FinishCompileShader(uint64 InKernelShaderMapHash,const FShaderCompileJob & CurrentJob,const FString & InDebugDescription) const
```

[Разбор связанной реализации](symbols-0279.md#sym-278563)

Комментарий исходника

```
Either creates a new instance of this type or returns an equivalent existing shader.
```

<a id="sym-278539"></a>

## FNNERuntimeIREEShaderType::ShouldCache

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderType.h, строка 154 · function

```
bool FNNERuntimeIREEShaderType::ShouldCache(EShaderPlatform InPlatform,const FNNERuntimeIREEResource * Kernel) const
```

AST · строки 154–157

```
156 Возвращает ShouldCompilePermutation(FNNERuntimeIREEShaderPermutationParameters(InPlatform))
```

<a id="sym-278540"></a>

## FNNERuntimeIREEShaderType::SetupCompileEnvironment

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Internal/NNERuntimeIREEShaderType.h, строка 166 · function

```
void FNNERuntimeIREEShaderType::SetupCompileEnvironment(EShaderPlatform InPlatform,const FNNERuntimeIREEResource * Kernel,FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 166–177

```
168 Вызывает ModifyCompilationEnvironment(FNNERuntimeIREEShaderPermutationParameters(InPlatform), OutEnvironment)
170 Если (FDataDrivenShaderPlatformInfo::GetSupportsRealTypes(InPlatform) != ERHIFeatureSupport::Unsupported)
172   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowRealTypes)
176 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_Wave32)
```

<a id="sym-278541"></a>

## FNNERuntimeIREEShader::FNNERuntimeIREEShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShader.cpp, строка 11 · function

```
,FNNERuntimeIREEShader,TEXT ("/Plugin/NNERuntimeIREEShader/NNERuntimeIREEShader.usf"),TEXT ("__"),SF_Compute FNNERuntimeIREEShader::FNNERuntimeIREEShader(const FNNERuntimeIREEShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 11–17

```
12 Инициализирует — : FShader(Initializer)
14 Объявляет — const FShaderParametersMetadata& ShaderParametersMetadata = static_cast<const FNNERuntimeIREEShaderType::FParameters*>(Initializer.Parameters)->ShaderParamMetadata;
16 Вызывает Bindings.BindForLegacyShaderParameters(this, Initializer.PermutationId, Initializer.ParameterMap, ShaderParametersMetadata, true)
```

<a id="sym-278542"></a>

## FNNERuntimeIREEShaderCompilationManager::Tick

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.cpp, строка 31 · function

```
void FNNERuntimeIREEShaderCompilationManager::Tick(float DeltaSeconds)
```

Передаёт управление ProcessAsyncResults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает ProcessAsyncResults()
```

<a id="sym-278543"></a>

## FNNERuntimeIREEShaderCompilationManager::AddJobs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.cpp, строка 36 · function

```
void FNNERuntimeIREEShaderCompilationManager::AddJobs(TArray<FShaderCommonCompileJobPtr> InNewJobs)
```

AST · строки 36–60

```
38 Вызывает check(IsInGameThread())
39 Вызывает JobQueue.Append(InNewJobs)
41 Перебор — for (FShaderCommonCompileJobPtr& Job : InNewJobs)
43   Объявляет — FNNERuntimeIREEShaderMapCompileResults& ShaderMapInfo = NNERuntimeIREEShaderMapJobs.FindOrAdd(Job->Id);
44   Операция — ShaderMapInfo.NumJobsQueued++
46   Объявляет — FShaderCompileJob* CurrentJob = Job->GetSingleShaderJob();
48   Записывает в CurrentJob->Input.DumpDebugInfoRootPath значение GShaderCompilingManager->GetAbsoluteShaderDebugInfoDirectory() / CurrentJob->Input.ShaderPlatformName.ToString()
49   Вызывает FPaths::NormalizeDirectoryName(CurrentJob->Input.DumpDebugInfoRootPath)
51   Вызывает CurrentJob->Input.DebugExtension.Empty()
52   Вызывает CurrentJob->Input.DumpDebugInfoPath.Empty()
53   Если (GShaderCompilingManager->GetDumpShaderDebugInfo() == FShaderCompilingManager::EDumpShaderDebugInfo::Always)
55     Записывает в CurrentJob->Input.DumpDebugInfoRootPath значение GShaderCompilingManager->CreateShaderDebugInfoPath(CurrentJob->Input)
59 Вызывает GShaderCompilingManager->SubmitJobs(InNewJobs, FString(), FString())
```

<a id="sym-278544"></a>

## FNNERuntimeIREEShaderCompilationManager::ProcessAsyncResults

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.cpp, строка 62 · function

```
void FNNERuntimeIREEShaderCompilationManager::ProcessAsyncResults()
```

AST · строки 62–107

```
64 Вызывает check(IsInGameThread())
67 Цикл — for (int32 JobIndex = JobQueue.Num() - 1; JobIndex >= 0; JobIndex--)
69   Объявляет — auto CurrentJob = JobQueue[JobIndex]->GetSingleShaderJob();
71   Если (CurrentJob->GetStatus() != EShaderCompileJobStatus::Released)
73     Переходит к следующей итерации — continue;
76   Записывает в CurrentJob->bSucceeded значение CurrentJob->Output.bSucceeded
77   Если (CurrentJob->Output.bSucceeded)
79     Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "GPU shader compile succeeded. Id %d", CurrentJob->Id)
81   Иначе
83     Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "GPU shader compile failed! Id %d", CurrentJob->Id)
86   Объявляет — FNNERuntimeIREEShaderMapCompileResults& ShaderMapResults = NNERuntimeIREEShaderMapJobs.FindChecked(CurrentJob->Id);
87   Вызывает ShaderMapResults.FinishedJobs.Add(JobQueue[JobIndex])
88   Записывает в ShaderMapResults.bAllJobsSucceeded значение ShaderMapResults.bAllJobsSucceeded && CurrentJob->bSucceeded
89   Вызывает JobQueue.RemoveAt(JobIndex)
92 Цикл — for (TMap<int32, FNNERuntimeIREEShaderMapCompileResults>::TIterator It(NNERuntimeIREEShaderMapJobs); It; ++It)
94   Объявляет — const FNNERuntimeIREEShaderMapCompileResults& Results = It.Value();
96   Если (Results.FinishedJobs.Num() == Results.NumJobsQueued)
98     Вызывает PendingFinalizeNNERuntimeIREEShaderMaps.Add(It.Key(), FNNERuntimeIREEShaderMapCompileResults(Results))
99     Вызывает It.RemoveCurrent()
103 Если (PendingFinalizeNNERuntimeIREEShaderMaps.Num() > 0)
105   Вызывает ProcessCompiledNNERuntimeIREEShaderMaps(PendingFinalizeNNERuntimeIREEShaderMaps, 10)
```

<a id="sym-278545"></a>

## ParseShaderCompilerError

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.cpp, строка 109 · function

```
bool ParseShaderCompilerError(FShaderCompilerError const & InError,bool bInCompilationSucceeded,FNNERuntimeIREEShaderCompileMessage & OutMessage)
```

AST · строки 109–184

```
111 Объявляет — FShaderCompilerError Error = InError;
113 Если (Error.StrippedErrorMessage.RemoveFromStart(TEXT("error: ")))
115   Записывает в OutMessage.Type значение FNNERuntimeIREEShaderCompileMessage::EMessageType::Error
117 Иначе
117   Если (Error.StrippedErrorMessage.RemoveFromStart(TEXT("warning: ")))
119     Записывает в OutMessage.Type значение FNNERuntimeIREEShaderCompileMessage::EMessageType::Warning
121   Иначе
121     Если (Error.StrippedErrorMessage.RemoveFromStart(TEXT("note: ")))
123       Записывает в OutMessage.Type значение FNNERuntimeIREEShaderCompileMessage::EMessageType::Info
125     Иначе
128       Записывает в OutMessage.Type значение bInCompilationSucceeded ? FNNERuntimeIREEShaderCompileMessage::EMessageType::Warning : FNNERuntimeIREEShaderCompileMessage::EMessageType::Error
131 Записывает в OutMessage.Text значение Error.StrippedErrorMessage
132 Записывает в OutMessage.VirtualFilePath значение Error.ErrorVirtualFilePath
136 Если (OutMessage.VirtualFilePath.RemoveFromStart(TEXT("/Engine/Generated/DataInterface/")))
138   Вызывает OutMessage.VirtualFilePath.MidInline(OutMessage.VirtualFilePath.Find(TEXT("/")))
141 Если (OutMessage.VirtualFilePath.StartsWith(TEXT("/")) && !OutMessage.VirtualFilePath.StartsWith(TEXT("/Engine/Generated/")))
143   Записывает в OutMessage.RealFilePath значение GetShaderSourceFilePath(OutMessage.VirtualFilePath)
147 Объявляет — FString Line, Column;
149 Если (!Error.ErrorLineString.Split(TEXT(","), &Line, &Column))
152   Если (Error.ErrorLineString.IsNumeric())
154     Записывает в Line значение Error.ErrorLineString
155     Вызывает Column.Empty()
157   Иначе
159     Вызывает Line.Empty()
160     Вызывает Column.Empty()
164 Если (Line.IsNumeric())
166   Вызывает LexFromString(OutMessage.Line, *Line)
169 Если (Column.IsNumeric())
171   Вызывает LexFromString(OutMessage.ColumnStart, *Column)
172   Записывает в OutMessage.ColumnEnd значение OutMessage.ColumnStart
174   Если (Error.HasLineMarker())
176     Перебор — for (TCHAR Character : Error.HighlightedLineMarker)
178       Обновляет OutMessage.ColumnEnd операцией += с (Character == TEXT('~')) ? 1 : 0
183 Возвращает true
```

<a id="sym-278546"></a>

## LogShaderCompilerErrors

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.cpp, строка 186 · function

```
void LogShaderCompilerErrors(FNNERuntimeIREEShaderCompileResults const & Results)
```

AST · строки 186–220

```
188 Перебор — for (FNNERuntimeIREEShaderCompileMessage const& Message : Results.Messages)
190   Объявляет — FString Path = Message.RealFilePath.IsEmpty() ? Message.VirtualFilePath : Message.RealFilePath;
192   Объявляет — const bool bPreparePathForVisualStudioHotlink = !Message.RealFilePath.IsEmpty() && FPlatformMisc::IsDebuggerPresent();
193   Если (bPreparePathForVisualStudioHotlink)
196     Записывает в Path значение TEXT("\n") + IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*Message.RealFilePath)
199   Объявляет — FString Line;
200   Если (Message.ColumnStart == Message.ColumnEnd)
202     Записывает в Line значение FString::Printf(TEXT("(%d,%d)"), Message.Line, Message.ColumnStart)
204   Иначе
206     Записывает в Line значение FString::Printf(TEXT("(%d,%d-%d)"), Message.Line, Message.ColumnStart, Message.ColumnEnd)
209   Объявляет — FString MessageText = FString::Printf(TEXT("%s%s: %s"), *Path, *Line, *Message.Text);
211   Если (Message.Type == FNNERuntimeIREEShaderCompileMessage::EMessageType::Warning)
213     Вызывает UE_LOGF(LogNNERuntimeIREEShader, Warning, "%ls", *MessageText)
215   Иначе
215     Если (Message.Type == FNNERuntimeIREEShaderCompileMessage::EMessageType::Error)
217       Вызывает UE_LOGF(LogNNERuntimeIREEShader, Error, "%ls", *MessageText)
```

<a id="sym-278547"></a>

## FNNERuntimeIREEShaderCompilationManager::ProcessCompiledNNERuntimeIREEShaderMaps

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.cpp, строка 222 · function

```
void FNNERuntimeIREEShaderCompilationManager::ProcessCompiledNNERuntimeIREEShaderMaps(TMap<int32,FNNERuntimeIREEShaderMapFinalizeResults> & CompiledShaderMaps,float TimeBudget)
```

AST с фрагментами · строки 222–398

```
225 Объявляет — TArray<TRefCountPtr<FNNERuntimeIREEShaderMap> > LocalShaderMapReferences;
226 Объявляет — TMap<FNNERuntimeIREEResource*, FNNERuntimeIREEShaderMap*> KernelsToUpdate;
230 Цикл — for (TMap<int32, FNNERuntimeIREEShaderMapFinalizeResults>::TIterator ProcessIt(CompiledShaderMaps); ProcessIt; ++ProcessIt)
232   Объявляет — TRefCountPtr<FNNERuntimeIREEShaderMap> ShaderMap = nullptr;
233   Объявляет — TArray<FNNERuntimeIREEResource*>* Kernels = nullptr;
235   Цикл — for (TMap<TRefCountPtr<FNNERuntimeIREEShaderMap>, TArray<FNNERuntimeIREEResource*> >::TIterator ShaderMapIt(FNNERuntimeIREEShaderMap::GetInFlightShaderMaps()); ShaderMapIt; ++ShaderMapIt)
237     Если (ShaderMapIt.Key()->GetCompilingId() == ProcessIt.Key())
239       Записывает в ShaderMap значение ShaderMapIt.Key()
240       Записывает в Kernels значение &ShaderMapIt.Value()
241       Выходит из ближайшего цикла или switch — break;
245   Если (ShaderMap && Kernels)
247     Объявляет — FNNERuntimeIREEShaderMapFinalizeResults& CompileResults = ProcessIt.Value();
248     Объявляет — TArray<FShaderCommonCompileJobPtr>& ResultArray = CompileResults.FinishedJobs;
249     Объявляет — FNNERuntimeIREEShaderCompileResults ProcessedCompileResults;
252     Объявляет — TArray<FNNERuntimeIREEResource*> KernelsArray = *Kernels;
253     Объявляет — bool bSuccess = true;
255     Цикл — for (int32 JobIndex = 0; JobIndex < ResultArray.Num(); JobIndex++)
257       Объявляет — FShaderCompileJob& CurrentJob = static_cast<FShaderCompileJob&>(*ResultArray[JobIndex].GetReference());
258       Записывает в bSuccess значение bSuccess && CurrentJob.bSucceeded
260       Если (bSuccess)
262         Вызывает check(CurrentJob.Output.ShaderCode.GetShaderCodeSize() > 0)
265       Если (GShowNNERuntimeIREEShaderWarnings || !CurrentJob.bSucceeded)
267         Объявляет — TArray<FShaderCompilerError> Errors = CurrentJob.Output.Errors;
268         Вызывает FShaderCompilerError::ExtractSourceLocations(Errors)
270         Цикл — for (int32 ErrorIndex = 0; ErrorIndex < Errors.Num(); ErrorIndex++)
272           Объявляет — FNNERuntimeIREEShaderCompileMessage Message;
273           Если (ParseShaderCompilerError(Errors[ErrorIndex], CurrentJob.Output.bSucceeded, Message))
275             Вызывает ProcessedCompileResults.Messages.AddUnique(Message)
279         Если (ProcessedCompileResults.Messages.Num())
281           Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "There were errors for job \"%ls\"", *CurrentJob.Input.DebugGroupName)
284       Иначе
286         Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "There were NO errors for job \"%ls\"", *CurrentJob.Input.DebugGroupName)
290     Объявляет — bool bShaderMapComplete = true;
292     Если (bSuccess)
294       Записывает в bShaderMapComplete значение ShaderMap->ProcessCompilationResults(ResultArray, CompileResults.FinalizeJobIndex, TimeBudget)
297     Если (bShaderMapComplete)
299       Вызывает ShaderMap->SetCompiledSuccessfully(bSuccess)
302       Вызывает LocalShaderMapReferences.Add(ShaderMap)
303       Вызывает FNNERuntimeIREEShaderMap::GetInFlightShaderMaps().Remove(ShaderMap)
305       Перебор — for (FNNERuntimeIREEResource* Kernel : KernelsArray)
307         Объявляет — FNNERuntimeIREEShaderMap* CompletedShaderMap = ShaderMap;
309         Вызывает Kernel->RemoveOutstandingCompileId(ShaderMap->GetCompilingId())
313         Если (Kernel->IsSame(CompletedShaderMap->GetShaderMapId()))
315           Если (!bSuccess)
318             Вызывает LogShaderCompilerErrors(ProcessedCompileResults)
319             Вызывает Kernel->SetCompilationResults(ProcessedCompileResults)
320             Вызывает KernelsToUpdate.Add(Kernel, nullptr)
322           Иначе
327             Если (CompletedShaderMap->IsComplete(Kernel, true))
329               Вызывает KernelsToUpdate.Add(Kernel, CompletedShaderMap)
332             Если (GShowNNERuntimeIREEShaderWarnings && ProcessedCompileResults.Messages.Num() > 0)
334               Вызывает UE_LOGF(LogNNERuntimeIREEShader, Warning, "Warnings while compiling NNERuntimeIREE shader %ls for platform %ls:", *Kernel->GetFriendlyName(), *LegacyShaderPlatformToShaderFormat(ShaderMap->GetShaderPlatform()).ToString())
338               Вызывает LogShaderCompilerErrors(ProcessedCompileResults)
339               Вызывает Kernel->SetCompilationResults(ProcessedCompileResults)
343         Иначе
345           Если (CompletedShaderMap->IsComplete(Kernel, true))
347             Объявляет — const FString ShaderFormatName = FDataDrivenShaderPlatformInfo::GetShaderFormat(ShaderMap->GetShaderPlatform()).ToString();
348             Если (bSuccess)
350               Объявляет — const FString SuccessMessage = FString::Printf(TEXT("%s: %s shader compilation success!"), *Kernel->GetFriendlyName(), *ShaderFormatName);
351               Вызывает Kernel->NotifyCompilationFinished(SuccessMessage)
353             Иначе
355               Объявляет — const FString FailMessage = FString::Printf(TEXT("%s: %s shader compilation failed."), *Kernel->GetFriendlyName(), *ShaderFormatName);
356               Вызывает Kernel->NotifyCompilationFinished(FailMessage)
363       Вызывает ResultArray.Empty()
364       Вызывает ProcessIt.RemoveCurrent()
367     Если (TimeBudget < 0)
369       Выходит из ближайшего цикла или switch — break;
374 Если (KernelsToUpdate.Num() > 0)
376   Цикл — for (TMap<FNNERuntimeIREEResource*, FNNERuntimeIREEShaderMap*>::TConstIterator It(KernelsToUpdate); It; ++It)
378     Объявляет — FNNERuntimeIREEResource* Kernel = It.Key();
379     Объявляет — FNNERuntimeIREEShaderMap* ShaderMap = It.Value();
381     Вызывает Kernel->SetGameThreadShaderMap(It.Value())
383     Если (ShaderMap && ShaderMap->CompiledSuccessfully())
385       Объявляет — const FString ShaderFormatName = FDataDrivenShaderPlatformInfo::GetShaderFormat(ShaderMap->GetShaderPlatform()).ToString();
386       Объявляет — const FString SuccessMessage = FString::Printf(TEXT("%s: %s shader compilation success!"), *Kernel->GetFriendlyName(), *ShaderFormatName);
389       Вызывает Kernel->NotifyCompilationFinished(SuccessMessage)
391     Иначе
393       Объявляет — const FString FailMessage = FString::Printf(TEXT("%s: Shader compilation failed."), *Kernel->GetFriendlyName());
394       Вызывает Kernel->NotifyCompilationFinished(FailMessage)
```

<a id="sym-278548"></a>

## FNNERuntimeIREEShaderCompilationManager::FinishCompilation

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.cpp, строка 400 · function

```
void FNNERuntimeIREEShaderCompilationManager::FinishCompilation(const TCHAR * InKernelName,const TArray<int32> & ShaderMapIdsToFinishCompiling)
```

AST · строки 400–408

```
402 Вызывает check(!FPlatformProperties::RequiresCookedData())
404 Вызывает GShaderCompilingManager->FinishCompilation(NULL, ShaderMapIdsToFinishCompiling)
405 Вызывает ProcessAsyncResults()
407 Вызывает check(NNERuntimeIREEShaderMapJobs.Num() == 0)
```

<a id="sym-278549"></a>

## FNNERuntimeIREEShaderMapCompileResults::FNNERuntimeIREEShaderMapCompileResults

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.h, строка 13 · function

```
FNNERuntimeIREEShaderMapCompileResults::FNNERuntimeIREEShaderMapCompileResults()
```

AST · строки 13–17

```
13 Инициализирует — : NumJobsQueued(0), bAllJobsSucceeded(true), bRecreateComponentRenderStateOnCompletion(false)
17 Пустое тело функции.
```

<a id="sym-278550"></a>

## FNNERuntimeIREEShaderMapFinalizeResults::FNNERuntimeIREEShaderMapFinalizeResults

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.h, строка 31 · function

```
FNNERuntimeIREEShaderMapFinalizeResults::FNNERuntimeIREEShaderMapFinalizeResults(const FNNERuntimeIREEShaderMapCompileResults & InCompileResults)
```

AST · строки 31–34

```
31 Инициализирует — : FNNERuntimeIREEShaderMapCompileResults(InCompileResults), FinalizeJobIndex(0)
34 Пустое тело функции.
```

<a id="sym-278551"></a>

## FNNERuntimeIREEShaderCompilationManager::Tick

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.h, строка 43 · prototype

```
void FNNERuntimeIREEShaderCompilationManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0279.md#sym-278542)

<a id="sym-278552"></a>

## FNNERuntimeIREEShaderCompilationManager::AddJobs

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.h, строка 44 · prototype

```
void FNNERuntimeIREEShaderCompilationManager::AddJobs(TArray<FShaderCommonCompileJobPtr> InNewJobs)
```

[Разбор связанной реализации](symbols-0279.md#sym-278543)

<a id="sym-278553"></a>

## FNNERuntimeIREEShaderCompilationManager::FinishCompilation

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.h, строка 45 · prototype

```
void FNNERuntimeIREEShaderCompilationManager::FinishCompilation(const TCHAR * InKernelName,const TArray<int32> & ShaderMapIdsToFinishCompiling)
```

[Разбор связанной реализации](symbols-0279.md#sym-278548)

<a id="sym-278554"></a>

## FNNERuntimeIREEShaderCompilationManager::ProcessAsyncResults

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.h, строка 48 · prototype

```
void FNNERuntimeIREEShaderCompilationManager::ProcessAsyncResults()
```

[Разбор связанной реализации](symbols-0279.md#sym-278544)

<a id="sym-278555"></a>

## FNNERuntimeIREEShaderCompilationManager::ProcessCompiledNNERuntimeIREEShaderMaps

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderCompilationManager.h, строка 49 · prototype

```
void FNNERuntimeIREEShaderCompilationManager::ProcessCompiledNNERuntimeIREEShaderMaps(TMap<int32,FNNERuntimeIREEShaderMapFinalizeResults> & CompiledShaderMaps,float TimeBudget)
```

[Разбор связанной реализации](symbols-0279.md#sym-278547)

<a id="sym-278556"></a>

## UE::NNERuntimeIREEShader::Internal::FFillBufferCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderFillBufferCS.cpp, строка 10 · function

```
void UE::NNERuntimeIREEShader::Internal::FFillBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 10–14

```
12 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
13 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), FFillBufferConstants::THREAD_GROUP_SIZE)
```

<a id="sym-278557"></a>

## UE::NNERuntimeIREEShader::Internal::FFillBufferCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderFillBufferCS.cpp, строка 16 · function

```
bool UE::NNERuntimeIREEShader::Internal::FFillBufferCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-278558"></a>

## NNERuntimeIREEShaderCookStats::__anon0f3c47f60102

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 28 · function

```
NNERuntimeIREEShaderCookStats::__anon0f3c47f60102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 28–33

```
27 Захват лямбды — []
29 Вызывает UsageStats.LogStats(AddStat, TEXT("NNERuntimeIREEShader.Usage"), TEXT(""))
30 Вызывает AddStat(TEXT("NNERuntimeIREEShader.Misc"), FCookStatsManager::CreateKeyValueArray( TEXT("ShadersCompiled"), ShadersCompiled ))
```

<a id="sym-278559"></a>

## ShouldCacheNNERuntimeIREEShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 51 · function

```
bool ShouldCacheNNERuntimeIREEShader(const FNNERuntimeIREEShaderType * InShaderType,EShaderPlatform InPlatform,const FNNERuntimeIREEResource * InKernel)
```

AST · строки 51–54

```
53 Возвращает InShaderType->ShouldCache(InPlatform, InKernel) && InKernel->ShouldCache(InPlatform, InShaderType)
```

<a id="sym-278560"></a>

## FNNERuntimeIREEShaderMapId::GetKernelHash

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 57 · function

```
uint64 FNNERuntimeIREEShaderMapId::GetKernelHash() const
```

AST · строки 57–65

```
59 Объявляет — FXxHash64Builder HashState;
61 Вызывает HashState.Update((const uint8*)&ShaderCodeHash, sizeof(ShaderCodeHash))
62 Вызывает HashState.Update((const uint8*)&FeatureLevel, sizeof(FeatureLevel))
64 Возвращает HashState.Finalize().Hash
```

<a id="sym-278561"></a>

## FNNERuntimeIREEShaderMapId::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 73 · function

```
bool FNNERuntimeIREEShaderMapId::operator ==(const FNNERuntimeIREEShaderMapId & InReferenceSet) const
```

AST · строки 73–102

```
75 Если ( ShaderCodeHash != InReferenceSet.ShaderCodeHash || FeatureLevel != InReferenceSet.FeatureLevel)
78   Возвращает false
81 Если (ShaderTypeDependencies.Num() != InReferenceSet.ShaderTypeDependencies.Num())
83   Возвращает false
86 Если (LayoutParams != InReferenceSet.LayoutParams)
88   Возвращает false
91 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < ShaderTypeDependencies.Num(); ShaderIndex++)
93   Объявляет — const FShaderTypeDependency& ShaderTypeDependency = ShaderTypeDependencies[ShaderIndex];
95   Если (ShaderTypeDependency != InReferenceSet.ShaderTypeDependencies[ShaderIndex])
97     Возвращает false
101 Возвращает true
```

<a id="sym-278562"></a>

## FNNERuntimeIREEShaderType::BeginCompileShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 110 · function

```
void FNNERuntimeIREEShaderType::BeginCompileShader(uint32 InShaderMapId,int32 PermutationId,const FNNERuntimeIREEResource * InKernel,FSharedShaderCompilerEnvironment * InCompilationEnvironment,EShaderPlatform InPlatform,TArray<FShaderCommonCompileJobPtr> & NewJobs,FShaderTarget InTarget)
```

AST · строки 110–163

```
120 Объявляет — FShaderCompileJob* NewJob = GShaderCompilingManager->PrepareShaderCompileJob( InShaderMapId, FShaderCompileJobKey(this, InPlatform, nullptr, PermutationId), EShaderCompileJobPriority::Normal );
126 Объявляет — TCHAR const* SourceFilePath = TEXT("/Plugin/NNERuntimeIREEShader/NNERuntimeIREEShader.usf");
127 Объявляет — TCHAR const* GeneratedFilePath = TEXT("/Plugin/NNERuntimeIREEShader/Generated/NNERuntimeIREEShader.ush");
129 Записывает в NewJob->ShaderParameters значение MakeShared<const FParameters, ESPMode::ThreadSafe>(*InKernel->GetShaderParamMetadata())
130 Записывает в NewJob->Input.SharedEnvironment значение InCompilationEnvironment
131 Записывает в NewJob->Input.Target значение InTarget
132 Записывает в NewJob->Input.ShaderFormat значение LegacyShaderPlatformToShaderFormat(InPlatform)
133 Записывает в NewJob->Input.VirtualSourceFilePath значение SourceFilePath
134 Записывает в NewJob->Input.EntryPointName значение InKernel->GetEntryPoint()
135 Вызывает NewJob->Input.Environment.IncludeVirtualPathToContentsMap.Add(GeneratedFilePath, InKernel->GetHLSLSource())
136 Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "%ls", *InKernel->GetHLSLSource())
138 Вызывает AddUniformBufferIncludesToEnvironment(NewJob->Input.Environment, InPlatform)
140 Объявляет — FShaderCompilerEnvironment& ShaderEnvironment = NewJob->Input.Environment;
142 Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "			%ls", GetName())
143 Вызывает COOK_STAT(NNERuntimeIREEShaderCookStats::ShadersCompiled++)
148 Вызывает SetupCompileEnvironment(InPlatform, InKernel, ShaderEnvironment)
150 Вызывает ::GlobalBeginCompileShader( InKernel->GetFriendlyName(), nullptr, this, nullptr,//ShaderPipeline, PermutationId, SourceFilePath, *InKernel->GetEntryPoint(), FShaderTarget(GetFrequency(), InPlatform), NewJob->Input )
162 Вызывает NewJobs.Add(FShaderCommonCompileJobPtr(NewJob))
```

<a id="sym-278563"></a>

## FNNERuntimeIREEShaderType::FinishCompileShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 170 · function

```
FShader * FNNERuntimeIREEShaderType::FinishCompileShader(uint64 InShaderMapHash,const FShaderCompileJob & InCurrentJob,const FString & InDebugDescription) const
```

AST · строки 170–192

```
176 Вызывает check(InCurrentJob.bSucceeded)
178 Объявляет — FShader* Shader = ConstructCompiled( FNNERuntimeIREEShaderType::CompiledShaderInitializerType( this, static_cast<const FParameters*>(InCurrentJob.ShaderParameters.Get()), InCurrentJob.Key.PermutationId, InCurrentJob.Output, InShaderMapHash, InDebugDescription ) );
189 Вызывает InCurrentJob.Output.ParameterMap.VerifyBindingsAreComplete(GetName(), InCurrentJob.Output.Target, InCurrentJob.Key.VFType)
191 Возвращает Shader
```

<a id="sym-278564"></a>

## FNNERuntimeIREEShaderMap::FindId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 201 · function

```
FNNERuntimeIREEShaderMap * FNNERuntimeIREEShaderMap::FindId(const FNNERuntimeIREEShaderMapId & InShaderMapId,EShaderPlatform InPlatform)
```

AST · строки 201–206

```
203 Объявляет — FNNERuntimeIREEShaderMap* Result = GIdToIREEShaderMap[InPlatform].FindRef(InShaderMapId);
204 Вызывает check(Result == nullptr || !Result->bDeletedThroughDeferredCleanup)
205 Возвращает Result
```

<a id="sym-278565"></a>

## FNNERuntimeIREEShaderMap::Compile

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 216 · function

```
void FNNERuntimeIREEShaderMap::Compile(FNNERuntimeIREEResource * InKernel,const FNNERuntimeIREEShaderMapId & InShaderMapId,TRefCountPtr<FSharedShaderCompilerEnvironment> InCompilationEnvironment,const FNNERuntimeIREECompilationOutput & InKernelCompilationOutput,EShaderPlatform InPlatform,bool bSynchronousCompile,bool bApplyCompletedShaderMapForRendering)
```

AST · строки 216–335

```
226 Если (FPlatformProperties::RequiresCookedData())
228   Вызывает UE_LOGF(LogNNERuntimeIREEShader, Fatal, "Trying to compile NNERuntimeIREE shader %ls at run-time, which is not supported on consoles!", *InKernel->GetFriendlyName() )
230 Иначе
234   Вызывает check(NumRefs > 0)
237   Объявляет — TArray<FNNERuntimeIREEResource*>* Kernel = ShaderMapsBeingCompiled.Find(this);
239   Если (Kernel)
241     Вызывает check(!bSynchronousCompile)
242     Вызывает Kernel->AddUnique(InKernel)
244   Иначе
247     Записывает в CompilingId значение FShaderCommonCompileJob::GetNextJobId()
248     Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "CompilingId = %p %d", InKernel, CompilingId)
249     Вызывает InKernel->AddCompileId(CompilingId)
255     Объявляет — FNNERuntimeIREEShaderMapContent* NewContent = new FNNERuntimeIREEShaderMapContent(InPlatform);
256     Записывает в NewContent->FriendlyName значение InKernel->GetFriendlyName()
257     Записывает в NewContent->CompilationOutput значение InKernelCompilationOutput
258     Записывает в NewContent->ShaderMapId значение InShaderMapId
259     Вызывает AssignContent(NewContent)
261     Объявляет — uint32 NumShaders = 0;
262     Объявляет — TArray<FShaderCommonCompileJobPtr> NewJobs;
265     Цикл — for(TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList());ShaderTypeIt;ShaderTypeIt.Next())
267       Объявляет — FNNERuntimeIREEShaderType* ShaderType = ShaderTypeIt->GetNNERuntimeIREEShaderType();
268       Если (ShaderType && ShouldCacheNNERuntimeIREEShader(ShaderType, InPlatform, InKernel))
271         Вызывает checkf(InShaderMapId.ContainsShaderType(ShaderType), TEXT("IREE kernel shader map %s missing expected shader type %s"), *GetFriendlyName(), ShaderType->GetName())
274         Цикл — for (int32 PermutationId = 0; PermutationId < InKernel->GetNumPermutations(); ++PermutationId)
277           Если (!NewContent->HasShader(ShaderType, PermutationId))
279             Вызывает ShaderType->BeginCompileShader( CompilingId, PermutationId, InKernel, InCompilationEnvironment, InPlatform, NewJobs, FShaderTarget(ShaderType->GetFrequency(), GetShaderPlatform()) )
289           Операция — NumShaders++
292       Иначе
292         Если (ShaderType)
294           Вызывает InKernel->RemoveOutstandingCompileId(CompilingId)
295           Объявляет — const FString ShaderFormatName = FDataDrivenShaderPlatformInfo::GetShaderFormat(InPlatform).ToString();
297           Объявляет — FString Message = FString::Printf(TEXT("%s: Compilation not supported on %s."), *InKernel->GetFriendlyName(), *ShaderFormatName);
299           Вызывает UE_LOGF(LogNNERuntimeIREEShader, Fatal, "%ls", *Message)
303     Если (!Kernel)
305       Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "		%u Shaders", NumShaders)
309     Вызывает Register(InPlatform)
312     Записывает в bCompilationFinalized значение false
315     Записывает в bCompiledSuccessfully значение false
317     Если (NumShaders > 0)
319       Вызывает GNNERuntimeIREEShaderCompilationManager.AddJobs(NewJobs)
321       Объявляет — TArray<FNNERuntimeIREEResource*> NewCorrespondingKernels;
322       Вызывает NewCorrespondingKernels.Add(InKernel)
323       Вызывает ShaderMapsBeingCompiled.Add(this, NewCorrespondingKernels)
327     Если (bSynchronousCompile)
329       Объявляет — TArray<int32> CurrentShaderMapId;
330       Вызывает CurrentShaderMapId.Add(CompilingId)
331       Вызывает GNNERuntimeIREEShaderCompilationManager.FinishCompilation(*NewContent->FriendlyName, CurrentShaderMapId)
```

<a id="sym-278566"></a>

## FNNERuntimeIREEShaderMap::ProcessCompilationResultsForSingleJob

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 337 · function

```
FShader * FNNERuntimeIREEShaderMap::ProcessCompilationResultsForSingleJob(FShaderCompileJob & CurrentJob,uint64 InShaderMapHash)
```

AST · строки 337–357

```
339 Вызывает check(CurrentJob.Id == CompilingId)
341 Вызывает GetResourceCode()->AddShaderCompilerOutput(CurrentJob.Output, CurrentJob.Key, CurrentJob.Input.GenerateDebugInfo())
343 Объявляет — FShader* Shader = nullptr;
345 Объявляет — const FNNERuntimeIREEShaderType* NNERuntimeIREEShaderType = CurrentJob.Key.ShaderType->GetNNERuntimeIREEShaderType();
346 Вызывает check(NNERuntimeIREEShaderType)
348 Записывает в Shader значение NNERuntimeIREEShaderType->FinishCompileShader(InShaderMapHash, CurrentJob, GetContent()->FriendlyName)
350 Записывает в bCompiledSuccessfully значение CurrentJob.bSucceeded
352 Объявляет — FNNERuntimeIREEShader* NNERuntimeIREEShader = static_cast<FNNERuntimeIREEShader*>(Shader);
353 Вызывает check(NNERuntimeIREEShader)
355 Вызывает check(!GetContent()->HasShader(NNERuntimeIREEShaderType, CurrentJob.Key.PermutationId))
356 Возвращает GetMutableContent()->FindOrAddShader(NNERuntimeIREEShaderType->GetHashedName(), CurrentJob.Key.PermutationId, Shader)
```

<a id="sym-278567"></a>

## FNNERuntimeIREEShaderMap::ProcessCompilationResults

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 359 · function

```
bool FNNERuntimeIREEShaderMap::ProcessCompilationResults(const TArray<FShaderCommonCompileJobPtr> & InCompilationResults,int32 & InOutJobIndex,float & InOutTimeBudget)
```

AST · строки 359–390

```
361 Вызывает check(InOutJobIndex < InCompilationResults.Num())
363 Объявляет — double StartTime = FPlatformTime::Seconds();
365 Объявляет — uint64 ShaderMapHash = GetContent()->ShaderMapId.GetKernelHash();
367 Тело цикла — do
369   Вызывает ProcessCompilationResultsForSingleJob(static_cast<FShaderCompileJob&>(*InCompilationResults[InOutJobIndex].GetReference()), ShaderMapHash)
371   Операция — InOutJobIndex++
373   Объявляет — double NewStartTime = FPlatformTime::Seconds();
374   Обновляет InOutTimeBudget операцией -= с NewStartTime - StartTime
375   Записывает в StartTime значение NewStartTime
367 Условие продолжения — ((InOutTimeBudget > 0.0f) && (InOutJobIndex < InCompilationResults.Num()))
379 Если (InOutJobIndex == InCompilationResults.Num())
381   Вызывает FinalizeContent()
385   Записывает в bCompilationFinalized значение true
386   Возвращает true
389 Возвращает false
```

<a id="sym-278568"></a>

## FNNERuntimeIREEShaderMap::IsIREEShaderComplete

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 394 · function

```
bool FNNERuntimeIREEShaderMap::IsIREEShaderComplete(const FNNERuntimeIREEResource * InKernel,const FNNERuntimeIREEShaderType * InShaderType,bool bSilent)
```

AST · строки 394–413

```
397 Если (ShouldCacheNNERuntimeIREEShader(InShaderType, GetShaderPlatform(), InKernel))
399   Цикл — for (int32 PermutationId = 0; PermutationId < InKernel->GetNumPermutations(); ++PermutationId)
401     Если (!GetContent()->HasShader((FShaderType*)InShaderType, PermutationId))
403       Если (!bSilent)
405         Вызывает UE_LOGF(LogNNERuntimeIREEShader, Warning, "Incomplete shader %ls, missing FNNERuntimeIREEShader %ls.", *InKernel->GetFriendlyName(), InShaderType->GetName())
407       Возвращает false
412 Возвращает true
```

<a id="sym-278569"></a>

## FNNERuntimeIREEShaderMap::IsComplete

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 415 · function

```
bool FNNERuntimeIREEShaderMap::IsComplete(const FNNERuntimeIREEResource * InKernel,bool bSilent)
```

AST · строки 415–442

```
419 Вызывает check(NumRefs > 0)
421 Ветка препроцессора — #if WITH_EDITOR
422   Объявляет — const TArray<FNNERuntimeIREEResource*>* CorrespondingKernels = FNNERuntimeIREEShaderMap::ShaderMapsBeingCompiled.Find(this);
423   Если (CorrespondingKernels)
425     Вызывает check(!bCompilationFinalized)
426     Возвращает false
431 Цикл — for(TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList()); ShaderTypeIt; ShaderTypeIt.Next())
434   Объявляет — const FNNERuntimeIREEShaderType* ShaderType = ShaderTypeIt->GetNNERuntimeIREEShaderType();
435   Если (ShaderType && !IsIREEShaderComplete(InKernel, ShaderType, bSilent))
437     Возвращает false
441 Возвращает true
```

<a id="sym-278570"></a>

## FNNERuntimeIREEShaderMap::GetShaderList

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 444 · function

```
void FNNERuntimeIREEShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 444–447

```
446 Вызывает GetContent()->GetShaderList(*this, 0u, OutShaders)
```

<a id="sym-278571"></a>

## FNNERuntimeIREEShaderMap::GetShaderList

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 449 · function

```
void FNNERuntimeIREEShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 449–452

```
451 Вызывает GetContent()->GetShaderList(*this, OutShaders)
```

<a id="sym-278572"></a>

## FNNERuntimeIREEShaderMap::GetShaderPipelineList

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 454 · function

```
void FNNERuntimeIREEShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

AST · строки 454–457

```
456 Вызывает GetContent()->GetShaderPipelineList(*this, OutShaderPipelines, FShaderPipeline::EAll)
```

<a id="sym-278573"></a>

## FNNERuntimeIREEShaderMap::Register

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 462 · function

```
void FNNERuntimeIREEShaderMap::Register(EShaderPlatform InShaderPlatform)
```

AST · строки 462–471

```
464 Если (!bRegistered)
466   Вызывает INC_DWORD_STAT(STAT_Shaders_NumShaderMaps)
469 Вызывает GIdToIREEShaderMap[GetShaderPlatform()].Add(GetContent()->ShaderMapId,this)
470 Записывает в bRegistered значение true
```

<a id="sym-278574"></a>

## FNNERuntimeIREEShaderMap::AddRef

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 473 · function

```
void FNNERuntimeIREEShaderMap::AddRef()
```

AST · строки 473–477

```
475 Вызывает check(!bDeletedThroughDeferredCleanup)
476 Вызывает FPlatformAtomics::InterlockedIncrement(&NumRefs)
```

<a id="sym-278575"></a>

## FNNERuntimeIREEShaderMap::Release

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 479 · function

```
void FNNERuntimeIREEShaderMap::Release()
```

AST · строки 479–496

```
481 Вызывает check(NumRefs > 0)
482 Если (FPlatformAtomics::InterlockedDecrement(&NumRefs) == 0)
484   Если (bRegistered)
486     Вызывает DEC_DWORD_STAT(STAT_Shaders_NumShaderMaps)
488     Вызывает GIdToIREEShaderMap[GetShaderPlatform()].Remove(GetContent()->ShaderMapId)
489     Записывает в bRegistered значение false
492   Вызывает check(!bDeletedThroughDeferredCleanup)
493   Записывает в bDeletedThroughDeferredCleanup значение true
494   Вызывает BeginCleanup(this)
```

<a id="sym-278576"></a>

## FNNERuntimeIREEShaderMap::FNNERuntimeIREEShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 498 · function

```
FNNERuntimeIREEShaderMap::FNNERuntimeIREEShaderMap()
```

AST · строки 498–509

```
498 Инициализирует — : CompilingId(1), NumRefs(0), bDeletedThroughDeferredCleanup(false), bRegistered(false), bCompilationFinalized(true), bCompiledSuccessfully(true)
508 Вызывает AllKernelShaderMaps.Add(this)
```

<a id="sym-278577"></a>

## FNNERuntimeIREEShaderMap::~FNNERuntimeIREEShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 511 · function

```
FNNERuntimeIREEShaderMap::~FNNERuntimeIREEShaderMap()
```

AST · строки 511–517

```
513 Вызывает checkSlow(IsInGameThread() || IsAsyncLoading())
514 Вызывает check(bDeletedThroughDeferredCleanup)
515 Вызывает check(!bRegistered)
516 Вызывает AllKernelShaderMaps.RemoveSwap(this)
```

<a id="sym-278578"></a>

## FNNERuntimeIREEShaderMap::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMap.cpp, строка 519 · function

```
bool FNNERuntimeIREEShaderMap::Serialize(FArchive & Ar)
```

AST · строки 519–523

```
521 Объявляет — FShaderSerializeContext Ctx(Ar);
522 Возвращает Super::Serialize(Ctx)
```

<a id="sym-278579"></a>

## FNNERuntimeIREEShaderParametersMetadataAllocations::~FNNERuntimeIREEShaderParametersMetadataAllocations

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderMetadataAllocations.cpp, строка 7 · function

```
FNNERuntimeIREEShaderParametersMetadataAllocations::~FNNERuntimeIREEShaderParametersMetadataAllocations()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-278580"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogNNERuntimeIREEShader)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-278581"></a>

## FNNERuntimeIREEShaderModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderModule.cpp, строка 13 · function

```
void FNNERuntimeIREEShaderModule::StartupModule()
```

AST · строки 13–28

```
15 Ветка препроцессора — #ifdef WITH_NNE_RUNTIME_IREE_SHADER
16   Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("NNERuntimeIREE"));
17   Если (Plugin.IsValid())
19     Объявляет — const FString ShadersDir = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Shaders"));
21     Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/NNERuntimeIREEShader"), ShadersDir)
23   Иначе
25     Вызывает UE_LOGF(LogNNERuntimeIREEShader, Warning, "Shaders directory not added. Failed to find NNERuntimeIREE plugin")
```

<a id="sym-278582"></a>

## FNNERuntimeIREEShaderModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderModule.cpp, строка 30 · function

```
void FNNERuntimeIREEShaderModule::ShutdownModule()
```

AST · строки 30–33

```
31 Пустое тело функции.
```

<a id="sym-278583"></a>

## FNNERuntimeIREEShaderModule::StartupModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderModule.h, строка 11 · prototype

```
void FNNERuntimeIREEShaderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0279.md#sym-278581)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-278584"></a>

## FNNERuntimeIREEShaderModule::ShutdownModule

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderModule.h, строка 12 · prototype

```
void FNNERuntimeIREEShaderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0279.md#sym-278582)

<a id="sym-278585"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 23 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNNERuntimeIREECompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-278586"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 24 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNNERuntimeIREEShaderMapId)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-278587"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 25 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNNERuntimeIREEShaderMapContent)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-278588"></a>

## FNNERuntimeIREEResource::FNNERuntimeIREEResource

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 27 · function

```
FNNERuntimeIREEResource::FNNERuntimeIREEResource()
```

AST · строки 27–29

```
27 Инициализирует — : bLoadedCookedShaderMapId(false)
28 Пустое тело функции.
```

<a id="sym-278589"></a>

## FNNERuntimeIREEResource::~FNNERuntimeIREEResource

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 31 · function

```
FNNERuntimeIREEResource::~FNNERuntimeIREEResource()
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-278590"></a>

## FNNERuntimeIREEResource::ShouldCache

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 36 · function

```
bool FNNERuntimeIREEResource::ShouldCache(EShaderPlatform InPlatform,const FShaderType * InShaderType) const
```

AST с фрагментами · строки 36–40

```
38 Вызывает check(InShaderType->GetNNERuntimeIREEShaderType())
39 Возвращает true
```

<a id="sym-278591"></a>

## FNNERuntimeIREEResource::SerializeShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 42 · function

```
bool FNNERuntimeIREEResource::SerializeShaderMap(FArchive & Ar)
```

AST · строки 42–82

```
44 Объявляет — bool bSuccess = false;
46 Если (Ar.IsSaving())
48   Ветка препроцессора — #if WITH_EDITOR
49     Вызывает FinishCompilation()
51     Объявляет — bool bValid = bSuccess = GameThreadShaderMap != nullptr && GameThreadShaderMap->CompiledSuccessfully();
52     Операция — Ar << bValid
54     Если (bValid)
56       Вызывает GameThreadShaderMap->AssociateWithAsset(AssetPath)
57       Вызывает GameThreadShaderMap->Serialize(Ar)
61 Иначе
63   Объявляет — bool bValid = false;
64   Операция — Ar << bValid
66   Если (bValid)
68     Объявляет — TRefCountPtr<FNNERuntimeIREEShaderMap> LoadedShaderMap = new FNNERuntimeIREEShaderMap();
69     Записывает в bSuccess значение LoadedShaderMap->Serialize(Ar)
73     Если (bSuccess && FApp::CanEverRender())
75       Записывает в GameThreadShaderMap значение RenderingThreadShaderMap = LoadedShaderMap
76       Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
81 Возвращает bSuccess
```

<a id="sym-278592"></a>

## FNNERuntimeIREEResource::SetRenderingThreadShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 84 · function

```
void FNNERuntimeIREEResource::SetRenderingThreadShaderMap(FNNERuntimeIREEShaderMap * InShaderMap)
```

AST · строки 84–88

```
86 Вызывает check(IsInRenderingThread())
87 Записывает в RenderingThreadShaderMap значение InShaderMap
```

<a id="sym-278593"></a>

## FNNERuntimeIREEResource::RemoveOutstandingCompileId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 90 · function

```
void FNNERuntimeIREEResource::RemoveOutstandingCompileId(const int32 InOldOutstandingCompileShaderMapId)
```

AST · строки 90–96

```
92 Если (0 <= OutstandingCompileShaderMapIds.Remove(InOldOutstandingCompileShaderMapId))
94   Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "RemoveOutstandingCompileId %p %d", this, InOldOutstandingCompileShaderMapId)
```

<a id="sym-278594"></a>

## FNNERuntimeIREEResource::NotifyCompilationFinished

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 98 · function

```
void FNNERuntimeIREEResource::NotifyCompilationFinished(FString const & ResultMessage)
```

AST · строки 98–106

```
100 Вызывает UE_LOGF(LogNNERuntimeIREEShader, Log, "%ls", *ResultMessage)
101 Объявляет — FNNERuntimeIREEShaderCompileMessage Message;
102 Записывает в Message.Type значение FNNERuntimeIREEShaderCompileMessage::EMessageType::Info
103 Записывает в Message.Text значение ResultMessage
104 Вызывает CompilationResults.Messages.Add(Message)
```

<a id="sym-278595"></a>

## FNNERuntimeIREEResource::FinishCompilation

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 109 · function

```
void FNNERuntimeIREEResource::FinishCompilation()
```

AST · строки 109–129

```
111 Объявляет — TArray<int32> ShaderMapIdsToFinish;
112 Вызывает GetShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish)
114 Если (ShaderMapIdsToFinish.Num() > 0)
116   Цикл — for (int32 i = 0; i < ShaderMapIdsToFinish.Num(); i++)
118     Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "FinishCompilation()[%d] %ls id %d!", i, *GetFriendlyName(), ShaderMapIdsToFinish[i])
122   Вызывает GNNERuntimeIREEShaderCompilationManager.FinishCompilation(*GetFriendlyName(), ShaderMapIdsToFinish)
125   Объявляет — TArray<int32> ShaderMapIdsToFinish2;
126   Вызывает GetShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish2)
127   Вызывает ensure(ShaderMapIdsToFinish2.Num() == 0)
```

<a id="sym-278596"></a>

## FNNERuntimeIREEResource::GetDependentShaderTypes

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 132 · function

```
void FNNERuntimeIREEResource::GetDependentShaderTypes(EShaderPlatform InPlatform,TArray<FShaderType * > & OutShaderTypes) const
```

AST · строки 132–145

```
134 Цикл — for (TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList()); ShaderTypeIt; ShaderTypeIt.Next())
136   Объявляет — FNNERuntimeIREEShaderType* ShaderType = ShaderTypeIt->GetNNERuntimeIREEShaderType();
138   Если (ShaderType && ShaderType->ShouldCache(InPlatform, this) && ShouldCache(InPlatform, ShaderType) )
140     Вызывает OutShaderTypes.Add(ShaderType)
144 Вызывает OutShaderTypes.Sort(FCompareShaderTypes())
```

<a id="sym-278597"></a>

## FNNERuntimeIREEResource::GetShaderMapId

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 147 · function

```
void FNNERuntimeIREEResource::GetShaderMapId(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,FNNERuntimeIREEShaderMapId & OutId) const
```

AST · строки 147–178

```
149 Если (bLoadedCookedShaderMapId)
151   Записывает в OutId значение CookedShaderMapId
153 Иначе
155   Объявляет — TArray<FShaderType*> ShaderTypes;
156   Вызывает GetDependentShaderTypes(InPlatform, ShaderTypes)
158   Записывает в OutId.FeatureLevel значение GetFeatureLevel()
159   Записывает в OutId.ShaderCodeHash значение ShaderCodeHash
160   Ветка препроцессора — #if WITH_EDITOR
161     Вызывает OutId.SetShaderDependencies(ShaderTypes, InPlatform)
162     Если (TargetPlatform)
164       Вызывает OutId.LayoutParams.InitializeForPlatform(TargetPlatform->IniPlatformName(), TargetPlatform->HasEditorOnlyData())
166     Иначе
168       Вызывает OutId.LayoutParams.InitializeForCurrent()
170     Ветка препроцессора — #else
171       Если (TargetPlatform != nullptr)
173         Вызывает UE_LOGF(LogNNERuntimeIREEShader, Error, "FNNERuntimeIREEResource::GetShaderMapId: TargetPlatform is not null, but a cooked executable cannot target platforms other than its own.")
175       Вызывает OutId.LayoutParams.InitializeForCurrent()
```

<a id="sym-278598"></a>

## FNNERuntimeIREEResource::CacheShaders

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 180 · function

```
bool FNNERuntimeIREEResource::CacheShaders(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

AST · строки 180–185

```
182 Объявляет — FNNERuntimeIREEShaderMapId ShaderMapId;
183 Вызывает GetShaderMapId(InPlatform, TargetPlatform, ShaderMapId)
184 Возвращает CacheShaders(ShaderMapId, InPlatform, bApplyCompletedShaderMapForRendering, bSynchronous)
```

<a id="sym-278599"></a>

## FNNERuntimeIREEResource::CacheShaders

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 187 · function

```
bool FNNERuntimeIREEResource::CacheShaders(const FNNERuntimeIREEShaderMapId & InShaderMapId,EShaderPlatform InPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

AST · строки 187–210

```
190 Записывает в GameThreadShaderMap значение FNNERuntimeIREEShaderMap::FindId(InShaderMapId, InPlatform)
191 Если (GameThreadShaderMap && GameThreadShaderMap->IsComplete(this, false))
193   Возвращает true
196 Объявляет — bool bSucceeded = false;
198 Ветка препроцессора — #if WITH_EDITOR
201   Записывает в bSucceeded значение BeginCompileShaderMap(InShaderMapId, InPlatform, GameThreadShaderMap, bApplyCompletedShaderMapForRendering, bSynchronous)
204 Если (!bSucceeded)
206   Записывает в GameThreadShaderMap значение nullptr
209 Возвращает bSucceeded
```

<a id="sym-278600"></a>

## FNNERuntimeIREEResource::SetupResource

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 212 · function

```
void FNNERuntimeIREEResource::SetupResource(ERHIFeatureLevel::Type InFeatureLevel,FString const & InFriendlyName,FString const & InShaderEntryPoint,FString const & InShaderHashKey,FString const & InShaderSource,TUniquePtr<FNNERuntimeIREEShaderParametersMetadataAllocations> InShaderParameterMetadataAllocations,FShaderParametersMetadata * InShaderParameterMetadata,FName const & InAssetPath,TConstArrayView<uint32> InBufferBindings)
```

AST · строки 212–234

```
224 Записывает в FeatureLevel значение InFeatureLevel
225 Записывает в FriendlyName значение InFriendlyName
226 Записывает в ShaderEntryPoint значение InShaderEntryPoint
227 Записывает в ShaderCodeHash значение GetTypeHash(InShaderHashKey)
228 Записывает в ShaderSource значение InShaderSource
229 Записывает в ShaderParameterMetadataAllocations значение MoveTemp(InShaderParameterMetadataAllocations)
230 Записывает в ShaderParameterMetadata значение InShaderParameterMetadata
231 Вызывает CompilationResults.Messages.Reset()
232 Записывает в AssetPath значение InAssetPath
233 Записывает в BufferBindings значение InBufferBindings
```

<a id="sym-278601"></a>

## FNNERuntimeIREEResource::GetShader

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 236 · function

```
TShaderRef<FNNERuntimeIREEShader> FNNERuntimeIREEResource::GetShader(int32 PermutationId) const
```

AST · строки 236–244

```
238 Вызывает check(!GIsThreadedRendering || !IsInGameThread())
239 Если (!GIsEditor || RenderingThreadShaderMap)
241   Возвращает RenderingThreadShaderMap->GetShader<FNNERuntimeIREEShader>(PermutationId)
243 Возвращает TShaderRef<FNNERuntimeIREEShader>()
```

<a id="sym-278602"></a>

## FNNERuntimeIREEResource::IsSame

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 246 · function

```
bool FNNERuntimeIREEResource::IsSame(const FNNERuntimeIREEShaderMapId & InIdentifier) const
```

AST · строки 246–251

```
248 Возвращает InIdentifier.ShaderCodeHash == ShaderCodeHash && InIdentifier.FeatureLevel == FeatureLevel
```

<a id="sym-278603"></a>

## FNNERuntimeIREEResource::GetBindingIndex

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 253 · function

```
uint32 FNNERuntimeIREEResource::GetBindingIndex(uint32 BufferIdx) const
```

AST · строки 253–257

```
255 Вызывает check(BufferIdx < (uint32)BufferBindings.Num())
256 Возвращает BufferBindings[BufferIdx]
```

<a id="sym-278604"></a>

## FNNERuntimeIREEResource::GetShaderMapIDsWithUnfinishedCompilation

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 260 · function

```
void FNNERuntimeIREEResource::GetShaderMapIDsWithUnfinishedCompilation(TArray<int32> & OutShaderMapIds)
```

AST · строки 260–271

```
263 Если (GameThreadShaderMap && GameThreadShaderMap.IsValid() && !GameThreadShaderMap->IsCompilationFinalized())
265   Вызывает OutShaderMapIds.Add(GameThreadShaderMap->GetCompilingId())
267 Иначе
267   Если (OutstandingCompileShaderMapIds.Num() != 0)
269     Вызывает OutShaderMapIds.Append(OutstandingCompileShaderMapIds)
```

<a id="sym-278605"></a>

## FNNERuntimeIREEResource::BeginCompileShaderMap

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 281 · function

```
bool FNNERuntimeIREEResource::BeginCompileShaderMap(const FNNERuntimeIREEShaderMapId & InShaderMapId,EShaderPlatform InPlatform,TRefCountPtr<FNNERuntimeIREEShaderMap> & OutShaderMap,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

AST с фрагментами · строки 281–314

```
283 Объявляет — bool bSuccess = false;
285 Фрагмент с неоднозначным синтаксисом — STAT(double NNERuntimeIREEShaderCompileTime = 0)
285 Операция — ;
287 Вызывает SCOPE_SECONDS_COUNTER(NNERuntimeIREEShaderCompileTime)
289 Объявляет — TRefCountPtr<FNNERuntimeIREEShaderMap> NewShaderMap = new FNNERuntimeIREEShaderMap();
292 Объявляет — TRefCountPtr<FSharedShaderCompilerEnvironment> Environment = new FSharedShaderCompilerEnvironment();
295 Объявляет — FNNERuntimeIREECompilationOutput CompilationOutput;
296 Вызывает NewShaderMap->Compile(this, InShaderMapId, Environment, CompilationOutput, InPlatform, bSynchronous, bApplyCompletedShaderMapForRendering)
298 Если (bSynchronous)
301   Записывает в OutShaderMap значение NewShaderMap->CompiledSuccessfully() ? NewShaderMap : nullptr
303 Иначе
305   Вызывает UE_LOGF(LogNNERuntimeIREEShader, Verbose, "BeginCompileShaderMap AddUnique %p %d", this, NewShaderMap->GetCompilingId())
306   Вызывает unimplemented()
310   Записывает в OutShaderMap значение nullptr
313 Возвращает true
```

<a id="sym-278606"></a>

## FNNERuntimeIREEShaderMapId::SetShaderDependencies

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 316 · function

```
void FNNERuntimeIREEShaderMapId::SetShaderDependencies(const TArray<FShaderType * > & InShaderTypes,EShaderPlatform InShaderPlatform)
```

AST · строки 316–331

```
318 Если (!FPlatformProperties::RequiresCookedData())
320   Перебор — for (FShaderType* ShaderType : InShaderTypes)
322     Если (ShaderType != nullptr)
324       Объявляет — FShaderTypeDependency Dependency;
325       Записывает в Dependency.ShaderTypeName значение ShaderType->GetHashedName()
326       Записывает в Dependency.SourceHash значение ShaderType->GetSourceHash(InShaderPlatform)
327       Вызывает ShaderTypeDependencies.Add(Dependency)
```

<a id="sym-278607"></a>

## FNNERuntimeIREEShaderMapId::ContainsShaderType

Plugins/Experimental/NNERuntimeIREE/Source/NNERuntimeIREEShader/Private/NNERuntimeIREEShaderShared.cpp, строка 335 · function

```
bool FNNERuntimeIREEShaderMapId::ContainsShaderType(const FShaderType * ShaderType) const
```

AST · строки 335–346

```
337 Цикл — for (int32 TypeIndex = 0; TypeIndex < ShaderTypeDependencies.Num(); TypeIndex++)
339   Если (ShaderTypeDependencies[TypeIndex].ShaderTypeName == ShaderType->GetHashedName())
341     Возвращает true
345 Возвращает false
```

<a id="sym-278608"></a>

## alloca

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/Clang/alloca.h, строка 9 · prototype

```
void * alloca(size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-278609"></a>

## flatcc_init_options

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc.h, строка 105 · prototype

```
void flatcc_init_options(flatcc_options_t * opts)
```

Комментарий исходника

```
Runtime configurable optoins.
```

<a id="sym-278610"></a>

## flatcc_create_context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc.h, строка 155 · prototype

```
flatcc_context_t flatcc_create_context(flatcc_options_t * options,const char * name,flatcc_error_fun error_out,void * error_ctx)
```

Комментарий исходника

```
`name` is the name of the schema file or buffer. If it is path, the
basename is extracted (leading path stripped), and the default schema
extension is stripped if present. The resulting name is used
internally when generating output files. Typically the `name`
argument will be the same as a schema file path given to
`flatcc_parse_file`, but it does not have to be.

`name` may be null if only common files are generated.

`error_out` is an optional error handler. If null output is truncated
to a reasonable size and sent to stderr. `error_ctx` is provided as
first argument to `error_out` if `error_out` is non-zero, otherwise
it is ignored.

Returns context or null on error.
```

<a id="sym-278611"></a>

## flatcc_parse_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc.h, строка 175 · prototype

```
int flatcc_parse_buffer(flatcc_context_t ctx,const char * buf,size_t buflen)
```

Комментарий исходника

```
Parse is optional - not needed for common files. If the input buffer version
is called, the buffer must be zero terminated, otherwise an input
path can be specified. The output path can be null.

Only one parse can be called per context.

The buffer size is limited to the max_schema_size option unless it is
0. The default is reasonable size like 64K depending on config flags.

The buffer must remain valid for the duration of the context.

The schema cannot contain include statements when parsed as a buffer.

Returns 0 on success.
```

<a id="sym-278612"></a>

## flatcc_parse_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc.h, строка 189 · prototype

```
int flatcc_parse_file(flatcc_context_t ctx,const char * filename)
```

Комментарий исходника

```
If options contain a non-zero `inpath` option, the resulting filename is
prefixed with that path unless the filename is an absolute path.

Errors are sent to the error handler given during initialization,
or to stderr.

The file size is limited to the max_schema_size option unless it is
0. The default is reasonable size like 64K depending on config flags.

Returns 0 on success.
```

<a id="sym-278613"></a>

## flatcc_generate_files

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc.h, строка 219 · prototype

```
int flatcc_generate_files(flatcc_context_t ctx)
```

Комментарий исходника

```
Generate output files. The basename derived when the context was
created is used used to name the output files with respective
extensions. If the outpath option is not null it is prefixed the
output files. The `cgen_common_reader, cgen_common_builder,
cgen_reader, and cgen_builder` must be set or reset depending on what
is to be generated. The common files do not require a parse, and the
non-common files require a successfull parse or the result is
undefined.

Unlinke the parser, the code generator produce errors to stderr
always. These errors are rare, such as using too long namespace
names.

If the `gen_stdout` option is set, all files are generated to stdout.
In this case it is unwise to mix C and binary schema output options.

If `bgen_bfbs` is set, a binary schema is generated to a file with
the `.bfbs` extension. See also `flatcc_generate_binary_schema` for
further details. Only `flatcc_generate_files` is called via the
`flatcc` cli command.

The option `bgen_length_prefix` option will cause a length prefix to be
written to the each output binary schema. This option is only
understood when writing to files.

Returns 0 on success.
```

<a id="sym-278614"></a>

## flatcc_generate_binary_schema

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc.h, строка 247 · prototype

```
void * flatcc_generate_binary_schema(flatcc_context_t ctx,size_t * size)
```

Комментарий исходника

```
Returns a buffer with a binary schema for a previous parse.
The user is responsible for calling `free` on the returned buffer
unless it returns 0 on error.

Can be called instead of generate files, before, or after, but a
schema must be parsed first.

Returns a binary schema in `reflection.fbs` format. Any included
files will be contained in the schema and there are no separate
schema files for included schema.

All type names are scoped, mening that they are refixed their
namespace using `.` as the namespace separator, for example:
"MyGame.Example.Monster". Note that the this differs from the current
`flatc` compiler which does not prefix names. Enum names are not
scoped, but the scope is implied by the containing enum type.
The option `bgen_qualify_names=0` changes this behavior.

If the default option `ascending_enum` is disabled, the `flatcc` will
accept duplicate values and overlapping ranges like the C programming
language. In this case enum values in the binary schema will not be
searchable. At any rate enum names are not searchable in the current
schema format.
```

<a id="sym-278615"></a>

## flatcc_generate_binary_schema_to_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc.h, строка 254 · prototype

```
int flatcc_generate_binary_schema_to_buffer(flatcc_context_t ctx,void * buf,size_t bufsiz)
```

Комментарий исходника

```
Similar to `flatcc_generate_binary_schema` but copies the binary
schema into a user supplied buffer. If the buffer is too small
the return value will be negative and the buffer content undefined.
```

<a id="sym-278616"></a>

## flatcc_destroy_context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc.h, строка 258 · prototype

```
void flatcc_destroy_context(flatcc_context_t ctx)
```

Комментарий исходника

```
Must be called to deallocate resources eventually - it valid but
without effect to call with a null context.
```

<a id="sym-278617"></a>

## flatcc_builder_init

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 471 · prototype

```
int flatcc_builder_init(flatcc_builder_t * B)
```

Комментарий исходника

```
Call this before any other API call.

The emitter handles the completed chunks of the buffer that will no
longer be required by the builder. It is largely a `write` function
that can append to both positive and negative offsets.

No memory is allocated during init. Buffers will be allocated as
needed. The `emit_context` is only used by the emitter, if at all.

`flatcc_builder_reset/clear` calls are automtically forwarded to the
default emitter.

Returns -1 on failure, 0 on success.
```

<a id="sym-278618"></a>

## flatcc_builder_custom_init

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 482 · prototype

```
int flatcc_builder_custom_init(flatcc_builder_t * B,flatcc_builder_emit_fun * emit,void * emit_context,flatcc_builder_alloc_fun * alloc,void * alloc_context)
```

Комментарий исходника

```
Use instead of `flatcc_builder_init` when providing a custom allocator
or emitter. Leave emitter or allocator null to use default.
Cleanup of emit and alloc context must be handled manually after
the builder is cleared or reset, except if emitter is null the
default will be automatically cleared and reset.

Returns -1 on failure, 0 on success.
```

<a id="sym-278619"></a>

## flatcc_builder_get_emit_context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 490 · prototype

```
void * flatcc_builder_get_emit_context(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns (flatcc_emitter_t *) if the default context is used.
Other emitter might have null contexts.
```

<a id="sym-278620"></a>

## flatcc_builder_custom_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 504 · prototype

```
int flatcc_builder_custom_reset(flatcc_builder_t * B,int reduce_buffers,int set_defaults)
```

Комментарий исходника

```
Prepares builder for a new build. The emitter is not told when a
buffer is finished or when a new begins, and must be told so
separately. Allocated buffers will be zeroed, but may optionally be
reduced to their defaults (signalled by reallocating each non-empty
buffer to a single byte). General settings are cleared optionally,
such as cache flushing. Buffer specific settings such as buffer
identifier are always cleared.

Returns -1 if allocator complains during buffer reduction, 0 on
success.
```

<a id="sym-278621"></a>

## flatcc_builder_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 511 · prototype

```
int flatcc_builder_reset(flatcc_builder_t * B)
```

Комментарий исходника

```
Same as `flatcc_builder_custom_reset` with default arguments
where buffers are not reduced and default settings are not reset.
```

<a id="sym-278622"></a>

## flatcc_builder_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 517 · prototype

```
void flatcc_builder_clear(flatcc_builder_t * B)
```

Комментарий исходника

```
Deallocates all memory by calling allocate with a zero size request
on each buffer, then zeroing the builder structure itself.
```

<a id="sym-278623"></a>

## flatcc_builder_default_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 526 · prototype

```
int flatcc_builder_default_alloc(void * alloc_context,flatcc_iovec_t * b,size_t request,int zero_fill,int alloc_type)
```

Комментарий исходника

```
Allocates to next higher power of 2 using system realloc and ignores
`alloc_context`. Only reduces size if a small subsequent increase in
size would not trigger a reallocation. `alloc_type` is used to
set minimum sizes. Hash tables are allocated to the exact requested
size. See also `alloc_fun`.
```

<a id="sym-278624"></a>

## flatcc_builder_set_vtable_cache_limit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 535 · prototype

```
void flatcc_builder_set_vtable_cache_limit(flatcc_builder_t * B,size_t size)
```

Комментарий исходника

```
If non-zero, the vtable cache will get flushed whenever it reaches
the given limit at a point in time where more space is needed. The
limit is not exact as it is only tested when reallocation is
required.
```

<a id="sym-278625"></a>

## flatcc_builder_flush_vtable_cache

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 541 · prototype

```
void flatcc_builder_flush_vtable_cache(flatcc_builder_t * B)
```

Комментарий исходника

```
Manual flushing of vtable for long running tasks. Mostly used
internally to deal with nested buffers.
```

<a id="sym-278626"></a>

## flatcc_builder_push_buffer_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 558 · prototype

```
uint16_t flatcc_builder_push_buffer_alignment(flatcc_builder_t * B)
```

Комментарий исходника

```
Low-level support function to aid in constructing nested buffers without
allocation. Not for regular use.

Call where `start_buffer` would have been placed when using
`create_buffer` in a nested context. Save the return value on a stack
as argument to `pop_buffer_alignment`.

The call resets the current derived buffer alignment so the nested
buffer will not be aligned to more than required.

Often it will not be necessary to be so careful with alignment since
the alignment cannot be invalid by failing to use push and pop, but
for code generation it will ensure the correct result every time.
```

<a id="sym-278627"></a>

## flatcc_builder_pop_buffer_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 567 · prototype

```
void flatcc_builder_pop_buffer_alignment(flatcc_builder_t * B,uint16_t buffer_align)
```

Комментарий исходника

```
Low-level call.

Call with the return value from push_buffer_alignment after a nested
`create_buffer_call`. The alignments merge back up in the buffer
hierarchy so the top level buffer gets the largest of all aligments.
```

<a id="sym-278628"></a>

## flatcc_builder_get_buffer_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 574 · prototype

```
uint16_t flatcc_builder_get_buffer_alignment(flatcc_builder_t * B)
```

Комментарий исходника

```
This value may be of interest when the buffer has been ended, for
example when subsequently allocating memory for the buffer to ensure
that memory is properly aligned.
```

<a id="sym-278629"></a>

## flatcc_builder_get_level

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 586 · prototype

```
int flatcc_builder_get_level(flatcc_builder_t * B)
```

Комментарий исходника

```
Level 0 means no buffer is started, otherwise it increments with
start calls and decrements with end calls (approximately for
optimized operations such as table vectors).

If `max_level` has been set, `get_level` always returns a value <=
`max_level` provided no start call has failed.

Level continues to increment inside nested buffers.
```

<a id="sym-278630"></a>

## flatcc_builder_set_max_level

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 598 · prototype

```
void flatcc_builder_set_max_level(flatcc_builder_t * B,int level)
```

Комментарий исходника

```
Setting the max level triggers a failure on start of new nestings
when the level is reached. May be used to protect recursive descend
parsers etc. or later buffer readers.

The builder itself is not sensitive to depth, and the allocator is a
better way to protect resource abuse.

`max_level` is not reset inside nested buffers.
```

<a id="sym-278631"></a>

## flatcc_builder_set_vtable_clustering

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 609 · prototype

```
void flatcc_builder_set_vtable_clustering(flatcc_builder_t * B,int enable)
```

Комментарий исходника

```
By default ordinary data such as tables are placed in front of
earlier produced content and vtables are placed at the very end thus
clustering vtables together. This can be disabled so all content is
placed in front. Nested buffers ignores this setting because they can
only place content in front because they cannot blend with the
containing buffers content. Clustering could be more cache friendly
and also enables pre-shipping of the vtables during transmission.
```

<a id="sym-278632"></a>

## flatcc_builder_set_refmap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 673 · function

```
flatcc_refmap_t * flatcc_builder_set_refmap(flatcc_builder_t * B,flatcc_refmap_t * refmap)
```

AST · строки 673–680

```
675 Объявляет — flatcc_refmap_t *refmap_old;
677 Записывает в refmap_old значение B->refmap
678 Записывает в B->refmap значение refmap
679 Возвращает refmap_old
```

<a id="sym-278633"></a>

## flatcc_builder_get_refmap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 683 · function

```
flatcc_refmap_t * flatcc_builder_get_refmap(flatcc_builder_t * B)
```

AST · строки 683–686

```
685 Возвращает B->refmap
```

<a id="sym-278634"></a>

## flatcc_builder_refmap_find

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 689 · function

```
flatcc_builder_ref_t flatcc_builder_refmap_find(flatcc_builder_t * B,const void * src)
```

AST · строки 689–692

```
691 Возвращает B->refmap ? flatcc_refmap_find(B->refmap, src) : flatcc_refmap_not_found
```

<a id="sym-278635"></a>

## flatcc_builder_refmap_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 702 · function

```
flatcc_builder_ref_t flatcc_builder_refmap_insert(flatcc_builder_t * B,const void * src,flatcc_builder_ref_t ref)
```

AST · строки 702–705

```
704 Возвращает B->refmap ? flatcc_refmap_insert(B->refmap, src, ref) : ref
```

<a id="sym-278636"></a>

## flatcc_builder_refmap_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 707 · function

```
void flatcc_builder_refmap_reset(flatcc_builder_t * B)
```

AST · строки 707–710

```
709 Если (B->refmap)
709   Вызывает flatcc_refmap_reset(B->refmap)
```

<a id="sym-278637"></a>

## flatcc_builder_create_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 779 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_buffer(flatcc_builder_t * B,const char identifier[FLATBUFFERS_IDENTIFIER_SIZE],uint16_t block_align,flatcc_builder_ref_t ref,uint16_t align,flatcc_builder_buffer_flags_t flags)
```

Комментарий исходника

```
An alternative to start buffer, start struct/table ... end buffer.

This call is mostly of interest as a means to quicly create a zero
allocation top-level buffer header following a call to create_struct,
or to create_vtable/create_table. For that, it is quite simple to
use. For general buffer construction without allocation, more care is
needed, as discussed below.

If the content is created with `start/end_table` calls, or similar,
it is better to use `start/end_buffer` since stack allocation is used
anyway.

The buffer alignment must be provided manually as it is not derived
from constructed content, unlike `start/end_buffer`. Typically
`align` would be same argument as provided to `create_struct`.
`get_buffer_alignment` may also used (note: `get_buffer_alignment`
may return different after the call because it will be updated with
the `block_align` argument to `create_buffer` but that is ok).

The buffer may be constructed as a nested buffer with the `is_nested
= 1` flag. As a nested buffer a ubyte vector header is placed before
the aligned buffer header. A top-level buffer will normally have
flags set to 0.

A top-level buffer may also be constructed with the `with_size = 2`
flag for top level buffers. It adds a size prefix similar to
`is_nested` but the size is part of the aligned buffer. A size
prefixed top level buffer must be accessed with a size prefix aware
reader, or the buffer given to a standard reader must point to after
the size field while keeping the buffer aligned to the size field
(this will depend on the readers API which may be an arbitrary other
language).

If the `with_size` is used with the `is_nested` flag, the size is
added as usual and all fields remain aligned as before, but padding
is adjusted to ensure the buffer is aligned to the size field so
that, for example, the nested buffer with size can safely be copied
to a new memory buffer for consumption.

Generally, references may only be used within the same buffer
context. With `create_buffer` this becomes less precise. The rule
here is that anything that would be valid with start/end_buffer
nestings is also valid when removing the `start_buffer` call and
replacing `end_buffer` with `create_buffer`.

Note the additional burden of tracking buffer alignment manually -
To help with this use `push_buffer_alignment` where `start_buffer`
would have been placed, and  `pop_buffer_alignment after the
`create_buffer` call, and use `get_buffer_alignemnt` as described
above.

`create_buffer` is not suitable as a container for buffers created
with `start/end_buffer` as these make assumptions about context that
create buffer does not provide. Also, there is no point in doing so,
since the idea of `create_buffer` is to avoid allocation in the first
place.
```

<a id="sym-278638"></a>

## flatcc_builder_create_struct

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 801 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_struct(flatcc_builder_t * B,const void * data,size_t size,uint16_t align)
```

Комментарий исходника

```
Creates a struct within the current buffer without using any
allocation.

The struct should be used as a root in the `end_buffer` call or as a
union value as there are no other ways to use struct while conforming
to the FlatBuffer format - noting that tables embed structs in their
own data area except in union fields.

The struct should be in little endian format and follow the usual
FlatBuffers alignment rules, although this API won't care about what
is being stored.

May also be used to simply emit a struct through the emitter
interface without being in a buffer and without being a valid
FlatBuffer.
```

<a id="sym-278639"></a>

## flatcc_builder_start_struct

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 811 · prototype

```
void * flatcc_builder_start_struct(flatcc_builder_t * B,size_t size,uint16_t align)
```

Комментарий исходника

```
Starts a struct and returns a pointer that should be used immediately
to fill in the struct in protocol endian format, and when done,
`end_struct` should be called. The returned reference should be used
as argument to `end_buffer` or as a union value. See also
`create_struct`.
```

<a id="sym-278640"></a>

## flatcc_builder_struct_edit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 818 · prototype

```
void * flatcc_builder_struct_edit(flatcc_builder_t * B)
```

Комментарий исходника

```
Return a pointer also returned at start struct, e.g. for endian
conversion.
```

<a id="sym-278641"></a>

## flatcc_builder_end_struct

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 826 · prototype

```
flatcc_builder_ref_t flatcc_builder_end_struct(flatcc_builder_t * B)
```

Комментарий исходника

```
Emits the struct started by `start_struct` and returns a reference to
be used as root in an enclosing `end_buffer` call or as a union
value.  As mentioned in `create_struct`, these can also be used more
freely, but not while being conformant FlatBuffers.
```

<a id="sym-278642"></a>

## flatcc_builder_start_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 871 · prototype

```
int flatcc_builder_start_buffer(flatcc_builder_t * B,const char identifier[FLATBUFFERS_IDENTIFIER_SIZE],uint16_t block_align,flatcc_builder_buffer_flags_t flags)
```

Комментарий исходника

```
The buffer always aligns to at least the offset size (typically 4)
and the internal alignment requirements of the buffer content which
is derived as content is added.

In addition, block_align can be specified. This ensures the resulting
buffer is at least aligned to the block size and that the total size
is zero padded to fill a block multiple if necessary. Because the
emitter operates on a virtual address range before the full buffer is
aligned, it may have to make assumptions based on that: For example,
it may be processing encryption blocks in the fly, and the resulting
buffer should be aligned to the encryption block size, even if the
content is just a byte aligned struct. Block align helps ensure this.
If the block align as 1 there will be no attempt to zero pad at the
end, but the content may still warrant padding after the header. End
padding is only needed with clustered vtables (which is the default).

`block_align` is allowed to be 0 meaning it will inherit from parent if
present, and otherwise it defaults to 1.

The identifier may be null, and it may optionally be set later with
`set_identifier` before the `end_buffer` call.

General note:

Only references returned with this buffer as current (i.e. last
unended buffer) can be stored in other objects (tables, offset
vectors) also belonging to this buffer, or used as the root argument
to `end_buffer`. A reference may be stored at most once, and unused
references will result in buffer garbage. All calls must be balanced
around the respective start / end operations, but may otherwise nest
freely, including nested buffers. Nested buffers are supposed to be
stored in a table offset field to comply with FlatBuffers, but the
API does not place any restrictions on where references are stored,
as long as they are indicated as offset fields.

All alignment in all API calls must be between 1 and 256 and must be a
power of 2. This is not checked. Only if explicitly documented can it
also be 0 for a default value.

`flags` can be `with_size` but `is_nested` is derived from context
see also `create_buffer`.
```

<a id="sym-278643"></a>

## flatcc_builder_end_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 883 · prototype

```
flatcc_builder_ref_t flatcc_builder_end_buffer(flatcc_builder_t * B,flatcc_builder_ref_t root)
```

Комментарий исходника

```
The root object should be a struct or a table to conform to the
FlatBuffers format, but technically it can also be a vector or a
string, or even a child buffer (which is also vector as seen by the
buffer). The object must be created within the current buffer
context, that is, while the current buffer is the deepest nested
buffer on the stack.
```

<a id="sym-278644"></a>

## flatcc_builder_embed_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 927 · prototype

```
flatcc_builder_ref_t flatcc_builder_embed_buffer(flatcc_builder_t * B,uint16_t block_align,const void * data,size_t size,uint16_t align,flatcc_builder_buffer_flags_t flags)
```

Комментарий исходника

```
The embed buffer is mostly intended to add an existing buffer as a
nested buffer. The buffer will be wrapped in a ubyte vector such that
the buffer is aligned at vector start, after the size field.

If `align` is 0 it will default to 8 so that all FlatBuffer numeric
types will be readable. NOTE: generally do not count on align 0 being
valid or even checked by the API, but in this case it may be
difficult to know the internal buffer alignment, and 1 would be the wrong
choice.

If `block_align` is set (non-zero), the buffer is placed in an isolated
block multiple. This may cost up to almost 2 block sizes in padding.
If the `block_align` argument is 0, it inherits from the parent
buffer block_size, or defaults to 1.

The `align` argument must be set to respect the buffers internal
alignment requirements, but if the buffer is smaller it will not be
padded to isolate the buffer. For example a buffer of with
`align = 64` and `size = 65` may share its last 64 byte block with
other content, but not if `block_align = 64`.

Because the ubyte size field is not, by default, part of the aligned
buffer, significant space can be wasted if multiple blocks are added
in sequence with a large block size.

In most cases the distinction between the two alignments is not
important, but it allows separate configuration of block internal
alignment and block size, which can be important for auto-generated
code that may know the alignment of the buffer, but not the users
operational requirements.

If the buffer is embedded without a parent buffer, it will simply
emit the buffer through the emit interface, but may also add padding
up to block alignment. At top-level there will be no size field
header.

If `with_size` flag is set, the buffer is aligned to size field and
the above note about padding space no longer applies. The size field
is added regardless. The `is_nested` flag has no effect since it is
impplied.
```

<a id="sym-278645"></a>

## flatcc_builder_set_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 936 · prototype

```
void flatcc_builder_set_identifier(flatcc_builder_t * B,const char identifier[FLATBUFFERS_IDENTIFIER_SIZE])
```

Комментарий исходника

```
Applies to the innermost open buffer. The identifier may be null or
contain all zero. Overrides any identifier given to the start buffer
call.
```

<a id="sym-278646"></a>

## flatcc_builder_get_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 959 · prototype

```
enum:flatcc_builder_type flatcc_builder_get_type(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns the object type currently on the stack, for example if
needing to decide how to close a buffer. Because a table is
automatically added when starting a table buffer,
`flatcc_builder_table_buffer` should not normally be seen and the level
should be 2 before when closing a top-level table buffer, and 0
after. A `flatcc_builder_struct_buffer` will be visible at level 1.
```

<a id="sym-278647"></a>

## flatcc_builder_get_type_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 967 · prototype

```
enum:flatcc_builder_type flatcc_builder_get_type_at(flatcc_builder_t * B,int level)
```

Комментарий исходника

```
Similar to `get_type` but for a specific level. `get_type_at(B, 1)`
will return `flatcc_builder_table_buffer` if this is the root buffer
type. get_type_at(B, 0) is always `flatcc_builder_empty` and so are any
level above `get_level`.
```

<a id="sym-278648"></a>

## flatcc_builder_enter_user_frame

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 988 · prototype

```
size_t flatcc_builder_enter_user_frame(flatcc_builder_t * B,size_t size)
```

Комментарий исходника

```
The user stack is available for custom data. It may be used as
a simple stack by extending or reducing the inner-most frame.

A frame has a size and a location on the user stack. Entering
a frame ensures the start is aligned to sizeof(size_t) and
ensures the requested space is available without reallocation.
When exiting a frame, the previous frame is restored.

A user frame works completely independently of the builders
frame stack for tracking tables vectors etc. and does not have
to be completely at exit, but obviously it is not valid to
exit more often the entered.

The frame is zeroed when entered.

Returns a non-zero handle to the user frame upon success or
0 on allocation failure.
```

<a id="sym-278649"></a>

## flatcc_builder_exit_user_frame

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 995 · prototype

```
size_t flatcc_builder_exit_user_frame(flatcc_builder_t * B)
```

Комментарий исходника

```
Makes the parent user frame current, if any. It is not valid to call
if there isn't any current frame. Returns handle to parent frame if
any, or 0.
```

<a id="sym-278650"></a>

## flatcc_builder_exit_user_frame_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1002 · prototype

```
size_t flatcc_builder_exit_user_frame_at(flatcc_builder_t * B,size_t handle)
```

Комментарий исходника

```
Exits the frame represented by the given handle. All more
recently entered frames will also be exited. Returns the parent
frame handle if any, or 0.
```

<a id="sym-278651"></a>

## flatcc_builder_get_current_user_frame

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1008 · prototype

```
size_t flatcc_builder_get_current_user_frame(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns a non-zero handle to the current inner-most user frame if
any, or 0.
```

<a id="sym-278652"></a>

## flatcc_builder_get_user_frame_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1015 · prototype

```
void * flatcc_builder_get_user_frame_ptr(flatcc_builder_t * B,size_t handle)
```

Комментарий исходника

```
Returns a pointer to the user frame at the given handle. Any active
frame can be accessed in this manner but the pointer is invalidated
by user frame enter and exit operations.
```

<a id="sym-278653"></a>

## flatcc_builder_get_buffer_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1033 · prototype

```
size_t flatcc_builder_get_buffer_size(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns the size of the buffer and the logical start and end address
of with respect to the emitters address range. `end` - `start` also
yields the size. During construction `size` is the emitted number of
bytes and after buffer close it is the actual buffer size - by then
the start is also the return value of close buffer. End marks the end
of the virtual table cluster block.

NOTE: there is no guarantee that all vtables end up in the cluster
block if there is placed a limit on the vtable size, or if nested
buffers are being used. On the other hand, if these conditions are
met, it is guaranteed that all vtables are present if the vtable
block is available (this depends on external transmission - the
vtables are always emitted before tables using them). In all cases
the vtables will behave as valid vtables in a flatbuffer.
```

<a id="sym-278654"></a>

## flatcc_builder_get_buffer_start

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1040 · prototype

```
flatcc_builder_ref_t flatcc_builder_get_buffer_start(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns the reference to the start of the emitter buffer so far, or
in total after buffer end, in the virtual address range used
by the emitter. Start is also returned by buffer end.
```

<a id="sym-278655"></a>

## flatcc_builder_get_buffer_mark

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1048 · prototype

```
flatcc_builder_ref_t flatcc_builder_get_buffer_mark(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns the reference to the end of buffer emitted so far. When
clustering vtables, this is the end of tables, or after buffer end,
also zero padding if block aligned. If clustering is disabled, this
method will return 0 as the buffer only grows down then.
```

<a id="sym-278656"></a>

## flatcc_builder_create_vtable

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1083 · prototype

```
flatcc_builder_vt_ref_t flatcc_builder_create_vtable(flatcc_builder_t * B,const flatbuffers_voffset_t * vt,flatbuffers_voffset_t vt_size)
```

Комментарий исходника

```
Creates the vtable in the current buffer context, somewhat similar to
how create_vector operates. Each call results in a new table even if
an identical has already been emitted.

Also consider `create_cached_vtable` which will reuse existing
vtables.

This is low-low-level function intended to support
`create_cached_vtable` or equivalent, and `create_table`, both of
which are normally used indirectly via `start_table`, `table_add`,
`table_add_offset`..., `table_end`.

Creates a vtable as a verbatim copy. This means the vtable must
include the header fields containing the vtable size and the table
size in little endian voffset_t encoding followed by the vtable
entries in same encoding.

The function may be used to copy vtables from other other buffers
since they are directly transferable.

The returned reference is actually the emitted location + 1. This
ensures the vtable is not mistaken for error because 0 is a valid
vtable reference. `create_table` is aware of this and substracts one
before computing the final offset relative to the table. This also
means vtable references are uniquely identifiable by having the
lowest bit set.

vtable references may be reused within the same buffer, not any
parent or other related buffer (technically this is possible though,
as long as it is within same builder context, but it will not construct
valid FlatBuffers because the buffer cannot be extracted in isolation).
```

<a id="sym-278657"></a>

## flatcc_builder_create_cached_vtable

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1117 · prototype

```
flatcc_builder_vt_ref_t flatcc_builder_create_cached_vtable(flatcc_builder_t * B,const flatbuffers_voffset_t * vt,flatbuffers_voffset_t vt_size,uint32_t vt_hash)
```

Комментарий исходника

```
Support function to `create_vtable`. See also the uncached version
`create_vtable`.

Looks up the constructed vtable on the vs stack too see if it matches
a cached entry. If not, it emits a new vtable either at the end if
top-level and clustering is enabled, or at the front (always for
nested buffers).

If the same vtable was already emitted in a different buffer, but not
in the current buffer, the cache entry will be reused, but a new
table will be emitted the first it happens in the same table.

The returned reference is + 1 relative to the emitted address range
to identify it as a vtable and to avoid mistaking the valid 0
reference for an error (clustered vtables tend to start at the end at
the virtual address 0, and up).

The hash function can be chosen arbitrarily but may result in
duplicate emitted vtables if different hash functions are being used
concurrently, such as mixing the default used by `start/end table`
with a custom function (this is not incorrect, it only increases the
buffer size and cache pressure).

If a vtable has a unique ID by other means than hashing the content,
such as an integer id, and offset into another buffer, or a pointer,
a good hash may be multiplication by a 32-bit prime number. The hash
table is not very sensitive to collissions as it uses externally
chained hashing with move to front semantics.
```

<a id="sym-278658"></a>

## flatcc_builder_create_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1196 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_table(flatcc_builder_t * B,const void * data,size_t size,uint16_t align,flatbuffers_voffset_t * offsets,int offset_count,flatcc_builder_vt_ref_t vt_ref)
```

Комментарий исходника

```
Normally use `start_table` instead of this call.

This is a low-level call only intended for high-performance
applications that repeatedly churn about similar tables of known
layout, or as a support layer for other builders that maintain their
own allocation rather than using the stack of this builder.

Creates a table from an already emitted vtable, actual data that is
properly aligned relative to data start and in little endian
encoding. Unlike structs, tables can have offset fields. These must
be stored as flatcc_builder_ref_t types (which have uoffset_t size) as
returned by the api in native encoding. The `offsets` table contain
voffsets relative to `data` start (this is different from how vtables
store offsets because they are relative to a table header). The
`offsets` table is only used temporarily to translate the stored
references and is not part of final buffer content. `offsets` may be
null if `offset_count` is 0. `align` should be the highest aligned
field in the table, but `size` need not be a multiple of `align`.
Aside from endian encoding, the vtable must record a table size equal
to `size + sizeof(flatbuffers_uoffset_t)` because it includes the
table header field size. The vtable is not accessed by this call (nor
is it available). Unlike other references, the vtable reference may
be shared between tables in the same buffer (not with any related
buffer such as a parent buffer).

The operation will not use any allocation, but will update the
alignment of the containing buffer if any.

Note: unlike other create calls, except `create_offset_vector`,
the source data is modified in order to translate references intok
offsets before emitting the table.
```

<a id="sym-278659"></a>

## flatcc_builder_start_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1228 · prototype

```
int flatcc_builder_start_table(flatcc_builder_t * B,int count)
```

Комментарий исходника

```
Starts a table, typically following a start_buffer call as an
alternative to starting a struct, or to create table fields to be
stored in a parent table, or in an offset vector.
A number of `table_add` and table_add_offset` call may be placed
before the `end_table` call. Struct fields should NOT use `struct`
related call (because table structs are in-place), rather they should
use the `table_add` call with the appropriate size and alignment.

A table, like other reference returning calls, may also be started
outside a buffer if the buffer header and alignment is of no
interest to the application, for example as part of an externally
built buffer.

`count` must be larger than the largest id used for this table
instance. Normally it is set to the number of fields defined in the
schema, but it may be less if memory is constrained and only few
fields with low valued id's are in use. The count can extended later
with `reserve_table` if necessary. `count` may be also be set to a
large enough value such as FLATBUFFERS_ID_MAX + 1 if memory is not a
concern (reserves about twice the maximum vtable size to track the
current vtable and voffsets where references must be translated to
offsets at table end). `count` may be zero if for example
`reserve_table` is being used.

Returns -1 on error, 0 on success.
```

<a id="sym-278660"></a>

## flatcc_builder_reserve_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1242 · prototype

```
int flatcc_builder_reserve_table(flatcc_builder_t * B,int count)
```

Комментарий исходника

```
Call before adding a field with an id that is not below the count set
at table start. Not needed in most cases. For performance reasons
the builder does not check all bounds all the the time, but the user
can do so if memory constraints prevent start_table from using a
conservative value. See also `table_start`.

Note: this call has absolutely no effect on the table layout, it just
prevents internal buffer overruns.

Returns -1 on error, 0 on success.
```

<a id="sym-278661"></a>

## flatcc_builder_end_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1263 · prototype

```
flatcc_builder_ref_t flatcc_builder_end_table(flatcc_builder_t * B)
```

Комментарий исходника

```
Completes the table constructed on the internal stack including
emitting a vtable, or finding a matching vtable that has already been
emitted to the same buffer. (Vtables cannot be shared between
buffers, but they can between tables of the same buffer).

Note: there is a considerable, but necessary, amount of bookkeeping
involved in constructing tables. The `create_table` call is much
faster, but it also expects a lot of work to be done already.

Tables can be created with no fields added. This will result in an
empty vtable and a table with just a vtable reference. If a table is
used as a sub-table, such a table might also not be stored at all,
but we do not return a special reference for that, nor do we provide
and option to not create the table in this case. This may be
interpreted as the difference between a null table (not stored in
parent), and an empty table with a unique offset (and thus identity)
different from other empty tables.
```

<a id="sym-278662"></a>

## flatcc_builder_check_required

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1280 · prototype

```
int flatcc_builder_check_required(flatcc_builder_t * B,const flatbuffers_voffset_t * required,int count)
```

Комментарий исходника

```
Optionally this method can be called just before `flatcc_builder_end_table`
to verify that all required fields have been set.
Each entry is a table field id.

Union fields should use the type field when checking for presence and
may also want to check the soundness of the union field overall using
`check_union_field` with the id one higher than the type field id.

This funcion is typically called by an assertion in generated builder
interfaces while release builds may want to avoid this performance
overhead.

Returns 1 if all fields are matched, 0 otherwise.
```

<a id="sym-278663"></a>

## flatcc_builder_check_required_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1289 · prototype

```
int flatcc_builder_check_required_field(flatcc_builder_t * B,flatbuffers_voffset_t id)
```

Комментарий исходника

```
Same as `check_required` when called with a single element.

Typically used when direct calls are more convenient than building an
array first. Useful when dealing with untrusted intput such as parsed
text from an external source.
```

<a id="sym-278664"></a>

## flatcc_builder_check_union_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1309 · prototype

```
int flatcc_builder_check_union_field(flatcc_builder_t * B,flatbuffers_voffset_t id)
```

Комментарий исходника

```
Checks that a union field is valid.

The criteria is:

If the type field is not present (at id - 1), or it holds a zero value,
then the table field (at id) must be present.

Generated builder code may be able to enforce valid unions without
this check by setting both type and table together, but e.g. parsers
may receive the type and the table independently and then it makes
sense to validate the union fields before table completion.

Note that an absent union field is perfectly valid. If a union is
required, the type field (id - 1), should be checked separately
while the table field should only be checked here because it can
(and must) be absent when the type is NONE (= 0).
```

<a id="sym-278665"></a>

## flatcc_builder_table_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1348 · prototype

```
void * flatcc_builder_table_add(flatcc_builder_t * B,int id,size_t size,uint16_t align)
```

Комментарий исходника

```
A struct, enum or scalar added should be stored in little endian in
the return pointer location. The pointer is short lived and will
not necessarily survive other builder calls.

A union type field can also be set using this call. In fact, this is
the only way to deal with unions via this API. Consequently, it is
the users repsonsibility to ensure the appropriate type is added
at the next higher id.

Null and default values:

FlatBuffers does not officially  provide an option for null values
because it does not distinguish between default values and values
that are not present. At this api level, we do not deal with defaults
at all. Callee should test the stored value against the default value
and only add the field if it does not match the default. This only
applies to scalar and enum values. Structs cannot have defaults so
their absence means null, and strings, vectors and subtables do have
natural null values different from the empty object and empty objects
with different identity is also possible.

To handle Null for scalars, the following approach is recommended:

Provide a schema-specific `add` operation that only calls this
low-level add method if the default does not match, and also provide
another `set` operation that always stores the value, regardless of
default. For most readers this will be transparent, except for extra
space used, but for Null aware readers, these can support operations
to test for Null/default/other value while still supporting the
normal read operation that returns default when a value is absent
(i.e. Null).

It is valid to call with a size of 0 - the effect being adding the
vtable entry. The call may also be dropped in this case to reduce
the vtable size - the difference will be in null detection.
```

<a id="sym-278666"></a>

## flatcc_builder_table_edit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1356 · prototype

```
void * flatcc_builder_table_edit(flatcc_builder_t * B,size_t size)
```

Комментарий исходника

```
Returns a pointer to the buffer holding the last field added. The
size argument must match the field size added. May, for example, be
used to perform endian conversion after initially updating field
as a native struct. Must be called before the table is ended.
```

<a id="sym-278667"></a>

## flatcc_builder_table_add_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1363 · prototype

```
void * flatcc_builder_table_add_copy(flatcc_builder_t * B,int id,const void * data,size_t size,uint16_t align)
```

Комментарий исходника

```
Similar to `table_add` but copies source data into the buffer before
it is returned. Useful when adding a larger struct already encoded in
little endian.
```

<a id="sym-278668"></a>

## flatcc_builder_table_add_offset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1381 · prototype

```
flatcc_builder_ref_t * flatcc_builder_table_add_offset(flatcc_builder_t * B,int id)
```

Комментарий исходника

```
Add a string, vector, or sub-table depending on the type if the
field identifier. The offset ref obtained when the field object was
closed should be stored as is in the given pointer. The pointer
is only valid short term, so create the object before calling
add to table, but the owner table can be started earlier. Never mix
refs from nested buffers with parent buffers.

Also uses this method to add nested buffers. A nested buffer is
simple a buffer created while another buffer is open. The buffer
close operation provides the necessary reference.

When the table closes, all references get converted into offsets.
Before that point, it is not required that the offset is written
to.
```

<a id="sym-278669"></a>

## flatcc_builder_table_add_union

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1395 · prototype

```
int flatcc_builder_table_add_union(flatcc_builder_t * B,int id,flatcc_builder_union_ref_t uref)
```

Комментарий исходника

```
Adds a union type and reference in a single operation and returns 0
on success. Stores the type field at `id - 1` and the value at
`id`. The `value` is a reference to a table, to a string, or to a
standalone `struct` outside the table.

If the type is 0, the value field must also be 0.

Unions can also be added as separate calls to the type and the offset
separately which can lead to better packing when the type is placed
together will other small fields.
```

<a id="sym-278670"></a>

## flatcc_builder_table_add_union_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1408 · prototype

```
int flatcc_builder_table_add_union_vector(flatcc_builder_t * B,int id,flatcc_builder_union_vec_ref_t uvref)
```

Комментарий исходника

```
Adds a union type vector and value vector in a single operations
and returns 0 on success.

If both the type and value vector is null, nothing is added.
Otherwise both must be present and have the same length.

Any 0 entry in the type vector must also have a 0 entry in
the value vector.
```

<a id="sym-278671"></a>

## flatcc_builder_create_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1435 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_vector(flatcc_builder_t * B,const void * data,size_t count,size_t elem_size,uint16_t align,size_t max_count)
```

Комментарий исходника

```
Creates a vector in a single operation using an externally supplied
buffer. This completely bypasses the stack, but the size must be
known and the content must be little endian. Do not use for strings
and offset vectors. Other flatbuffer vectors could be used as a
source, but the length prefix is not required.

Set `max_count` to `FLATBUFFERS_COUNT_MAX(elem_size)` before a call
to any string or vector operation to the get maximum safe vector
size, or use (size_t)-1 if overflow is not a concern.

The max count property is a global property that remains until
explicitly changed.

`max_count` is to prevent malicous or accidental overflow which is
difficult to detect by multiplication alone, depending on the type
sizes being used and having `max_count` thus avoids a division for
every vector created. `max_count` does not guarantee a vector will
fit in an empty buffer, it just ensures the internal size checks do
not overflow. A safe, sane limit woud be max_count / 4 because that
is half the maximum buffer size that can realistically be
constructed, corresponding to a vector size of `UOFFSET_MAX / 4`
which can always hold the vector in 1GB excluding the size field when
sizeof(uoffset_t) = 4.
```

<a id="sym-278672"></a>

## flatcc_builder_start_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1452 · prototype

```
int flatcc_builder_start_vector(flatcc_builder_t * B,size_t elem_size,uint16_t align,size_t max_count)
```

Комментарий исходника

```
Starts a vector on the stack.

Do not use these calls for string or offset vectors, but do store
scalars, enums and structs, always in little endian encoding.

Use `extend_vector` subsequently to add zero, one or more elements
at time.

See `create_vector` for `max_count` argument (strings and offset
vectors have a fixed element size and does not need this argument).

Returns 0 on success.
```

<a id="sym-278673"></a>

## flatcc_builder_end_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1466 · prototype

```
flatcc_builder_ref_t flatcc_builder_end_vector(flatcc_builder_t * B)
```

Комментарий исходника

```
Emits the vector constructed on the stack by start_vector.

The vector may be accessed in the emitted stream using the returned
reference, even if the containing buffer is still under construction.
This may be useful for sorting. This api does not support sorting
because offset vectors cannot read their references after emission,
and while plain vectors could be sorted, it has been chosen that this
task is better left as a separate processing step. Generated code can
provide sorting functions that work on final in-memory buffers.
```

<a id="sym-278674"></a>

## flatcc_builder_vector_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1469 · prototype

```
size_t flatcc_builder_vector_count(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns the number of elements currently on the stack.
```

<a id="sym-278675"></a>

## flatcc_builder_vector_edit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1475 · prototype

```
void * flatcc_builder_vector_edit(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns a pointer ot the first vector element on stack,
accessible up to the number of elements currently on stack.
```

<a id="sym-278676"></a>

## flatcc_builder_extend_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1485 · prototype

```
void * flatcc_builder_extend_vector(flatcc_builder_t * B,size_t count)
```

Комментарий исходника

```
Returns a zero initialized buffer to a new region of the vector which
is extended at the end. The buffer must be consumed before other api
calls that may affect the stack, including `extend_vector`.

Do not use for strings, offset or union vectors. May be used for nested
buffers, but these have dedicated calls to provide better alignment.
```

<a id="sym-278677"></a>

## flatcc_builder_vector_push

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1495 · prototype

```
void * flatcc_builder_vector_push(flatcc_builder_t * B,const void * data)
```

Комментарий исходника

```
A specialized `vector_extend` that pushes a single element.

Returns the buffer holding a modifiable copy of the added content,
or null on error. Note: for structs, care must be taken to ensure
the source has been zero padded. For this reason it may be better to
use extend(B, 1) and assign specific fields instead.
```

<a id="sym-278678"></a>

## flatcc_builder_append_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1503 · prototype

```
void * flatcc_builder_append_vector(flatcc_builder_t * B,const void * data,size_t count)
```

Комментарий исходника

```
Pushes multiple elements at a time.

Returns the buffer holding a modifiable copy of the added content,
or null on error.
```

<a id="sym-278679"></a>

## flatcc_builder_truncate_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1513 · prototype

```
int flatcc_builder_truncate_vector(flatcc_builder_t * B,size_t count)
```

Комментарий исходника

```
Removes elements already added to vector that has not been ended.
For example, a vector of parsed list may remove the trailing comma,
or the vector may simply overallocate to get some temporary working
space. The total vector size must never become negative.

Returns -1 if the count as larger than current count, or 0 on success.
```

<a id="sym-278680"></a>

## flatcc_builder_create_offset_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1525 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_offset_vector(flatcc_builder_t * B,const flatcc_builder_ref_t * data,size_t count)
```

Комментарий исходника

```
Similar to `create_vector` but with references that get translated
into offsets. The references must, as usual, belong to the current
buffer. Strings, scalar and struct vectors can emit directly without
stack allocation, but offset vectors must translate the offsets
and therefore need the temporary space. Thus, this function is
roughly equivalent to to start, append, end offset vector.

See also `flatcc_builder_create_offset_vector_direct`.
```

<a id="sym-278681"></a>

## flatcc_builder_create_offset_vector_direct

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1536 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_offset_vector_direct(flatcc_builder_t * B,flatcc_builder_ref_t * data,size_t count)
```

Комментарий исходника

```
NOTE: this call takes non-const source array of references
and destroys the content.

This is a faster version of `create_offset_vector` where the
source references are destroyed. In return the vector can be
emitted directly without passing over the stack.
```

<a id="sym-278682"></a>

## flatcc_builder_start_offset_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1546 · prototype

```
int flatcc_builder_start_offset_vector(flatcc_builder_t * B)
```

Комментарий исходника

```
Starts a vector holding offsets to tables or strings. Before
completion it will hold `flatcc_builder_ref_t` references because the
offset is not known until the vector start location is known, which
depends to the final size, which for parsers is generally unknown.
```

<a id="sym-278683"></a>

## flatcc_builder_end_offset_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1552 · prototype

```
flatcc_builder_ref_t flatcc_builder_end_offset_vector(flatcc_builder_t * B)
```

Комментарий исходника

```
Similar to `end_vector` but updates all stored references so they
become offsets to the vector start.
```

<a id="sym-278684"></a>

## flatcc_builder_end_offset_vector_for_unions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1561 · prototype

```
flatcc_builder_ref_t flatcc_builder_end_offset_vector_for_unions(flatcc_builder_t * B,const flatcc_builder_utype_t * type)
```

Комментарий исходника

```
Same as `flatcc_builder_end_offset_vector` except null references are
permitted when the corresponding `type` entry is 0 (the 'NONE' type).
This makes it possible to build union vectors with less overhead when
the `type` vector is already known. Use standand offset vector calls
prior to this call.
```

<a id="sym-278685"></a>

## flatcc_builder_offset_vector_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1565 · prototype

```
size_t flatcc_builder_offset_vector_count(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns the number of elements currently on the stack.
```

<a id="sym-278686"></a>

## flatcc_builder_offset_vector_edit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1571 · prototype

```
void * flatcc_builder_offset_vector_edit(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns a pointer ot the first vector element on stack,
accessible up to the number of elements currently on stack.
```

<a id="sym-278687"></a>

## flatcc_builder_extend_offset_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1583 · prototype

```
flatcc_builder_ref_t * flatcc_builder_extend_offset_vector(flatcc_builder_t * B,size_t count)
```

Комментарий исходника

```
Similar to `extend_vector` but returns a buffer indexable as
`flatcc_builder_ref_t` array. All elements must be set to a valid
unique non-null reference, but truncate and extend may be used to
perform edits. Unused references will leave garbage in the buffer.
References should not originate from any other buffer than the
current, including parents and nested buffers.  It is valid to reuse
references in DAG form when contained in the sammer, excluding any
nested, sibling or parent buffers.
```

<a id="sym-278688"></a>

## flatcc_builder_truncate_offset_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1586 · prototype

```
int flatcc_builder_truncate_offset_vector(flatcc_builder_t * B,size_t count)
```

Комментарий исходника

```
Similar to truncate_vector.
```

<a id="sym-278689"></a>

## flatcc_builder_offset_vector_push

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1594 · prototype

```
flatcc_builder_ref_t * flatcc_builder_offset_vector_push(flatcc_builder_t * B,flatcc_builder_ref_t ref)
```

Комментарий исходника

```
A specialized extend that pushes a single element.

Returns the buffer holding a modifiable copy of the added content,
or null on error.
```

<a id="sym-278690"></a>

## flatcc_builder_append_offset_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1603 · prototype

```
flatcc_builder_ref_t * flatcc_builder_append_offset_vector(flatcc_builder_t * B,const flatcc_builder_ref_t * refs,size_t count)
```

Комментарий исходника

```
Takes an array of refs as argument to do a multi push operation.

Returns the buffer holding a modifiable copy of the added content,
or null on error.
```

<a id="sym-278691"></a>

## flatcc_builder_create_union_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1619 · prototype

```
flatcc_builder_union_vec_ref_t flatcc_builder_create_union_vector(flatcc_builder_t * B,const flatcc_builder_union_ref_t * urefs,size_t count)
```

Комментарий исходника

```
Creates a union vector which is in reality two vectors, a type vector
and an offset vector. Both vectors references are returned.
```

<a id="sym-278692"></a>

## flatcc_builder_create_union_vector_direct

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1634 · prototype

```
flatcc_builder_union_vec_ref_t flatcc_builder_create_union_vector_direct(flatcc_builder_t * B,const flatcc_builder_utype_t * types,flatcc_builder_ref_t * data,size_t count)
```

Комментарий исходника

```
NOTE: this call takes non-const source array of references
and destroys the content. The type array remains intact.

This is a faster version of `create_union_vector` where the source
references are destroyed and where the types are given in a separate
array. In return the vector can be emitted directly without passing
over the stack.

Unlike `create_offset_vector` we do allow null references but only if
the union type is NONE (0).
```

<a id="sym-278693"></a>

## flatcc_builder_create_type_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1645 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_type_vector(flatcc_builder_t * B,const flatcc_builder_utype_t * types,size_t count)
```

Комментарий исходника

```
Creates just the type vector part of a union vector. This is
similar to a normal `create_vector` call except that the size
and alignment are given implicitly. Can be used during
cloning or similar operations where the types are all given
but the values must be handled one by one as prescribed by
the type. The values can be added separately as an offset vector.
```

<a id="sym-278694"></a>

## flatcc_builder_start_union_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1657 · prototype

```
int flatcc_builder_start_union_vector(flatcc_builder_t * B)
```

Комментарий исходника

```
Starts a vector holding types and offsets to tables or strings. Before
completion it will hold `flatcc_builder_union_ref_t` references because the
offset is not known until the vector start location is known, which
depends to the final size, which for parsers is generally unknown,
and also because the union type must be separated out into a separate
vector. It would not be practicaly to push on two different vectors
during construction.
```

<a id="sym-278695"></a>

## flatcc_builder_end_union_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1664 · prototype

```
flatcc_builder_union_vec_ref_t flatcc_builder_end_union_vector(flatcc_builder_t * B)
```

Комментарий исходника

```
Similar to `end_vector` but updates all stored references so they
become offsets to the vector start and splits the union references
into a type vector and an offset vector.
```

<a id="sym-278696"></a>

## flatcc_builder_union_vector_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1667 · prototype

```
size_t flatcc_builder_union_vector_count(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns the number of elements currently on the stack.
```

<a id="sym-278697"></a>

## flatcc_builder_union_vector_edit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1673 · prototype

```
void * flatcc_builder_union_vector_edit(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns a pointer ot the first vector element on stack,
accessible up to the number of elements currently on stack.
```

<a id="sym-278698"></a>

## flatcc_builder_extend_union_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1681 · prototype

```
flatcc_builder_union_ref_t * flatcc_builder_extend_union_vector(flatcc_builder_t * B,size_t count)
```

Комментарий исходника

```
Similar to `extend_offset_vector` but returns a buffer indexable as a
`flatcc_builder_union_ref_t` array. All elements must be set to a valid
unique non-null reference with a valid union type to match, or it
must be null with a zero union type.
```

<a id="sym-278699"></a>

## flatcc_builder_truncate_union_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1684 · prototype

```
int flatcc_builder_truncate_union_vector(flatcc_builder_t * B,size_t count)
```

Комментарий исходника

```
Similar to truncate_vector.
```

<a id="sym-278700"></a>

## flatcc_builder_union_vector_push

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1692 · prototype

```
flatcc_builder_union_ref_t * flatcc_builder_union_vector_push(flatcc_builder_t * B,flatcc_builder_union_ref_t uref)
```

Комментарий исходника

```
A specialized extend that pushes a single element.

Returns the buffer holding a modifiable copy of the added content,
or null on error.
```

<a id="sym-278701"></a>

## flatcc_builder_append_union_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1701 · prototype

```
flatcc_builder_union_ref_t * flatcc_builder_append_union_vector(flatcc_builder_t * B,const flatcc_builder_union_ref_t * urefs,size_t count)
```

Комментарий исходника

```
Takes an array of union_refs as argument to do a multi push operation.

Returns the buffer holding a modifiable copy of the added content,
or null on error.
```

<a id="sym-278702"></a>

## flatcc_builder_create_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1711 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_string(flatcc_builder_t * B,const char * s,size_t len)
```

Комментарий исходника

```
Faster string operation that avoids temporary stack storage. The
string is not required to be zero-terminated, but is expected
(unchecked) to be utf-8. Embedded zeroes would be allowed but
ubyte vectors should be used for that. The resulting string will
have a zero termination added, not included in length.
```

<a id="sym-278703"></a>

## flatcc_builder_create_string_str

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1715 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_string_str(flatcc_builder_t * B,const char * s)
```

Комментарий исходника

```
`create_string` up to zero termination of source.
```

<a id="sym-278704"></a>

## flatcc_builder_create_string_strn

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1725 · prototype

```
flatcc_builder_ref_t flatcc_builder_create_string_strn(flatcc_builder_t * B,const char * s,size_t max_len)
```

Комментарий исходника

```
`create_string` up to zero termination or at most max_len of source.

Note that like `strncpy` it will include `max_len` characters if
the source is longer than `max_len`, but unlike `strncpy` it will
always add zero termination.
```

<a id="sym-278705"></a>

## flatcc_builder_start_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1737 · prototype

```
int flatcc_builder_start_string(flatcc_builder_t * B)
```

Комментарий исходника

```
Starts an empty string that can be extended subsequently.

While the string is being created, it is guaranteed that there is
always a null character after the end of the current string length.
This also holds after `extend` and `append` operations. It is not
allowed to modify the null character.

Returns 0 on success.
```

<a id="sym-278706"></a>

## flatcc_builder_extend_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1748 · prototype

```
char * flatcc_builder_extend_string(flatcc_builder_t * B,size_t len)
```

Комментарий исходника

```
Similar to `extend_vector` except for the buffer return type and a
slight speed advantage. Strings are expected to contain utf-8 content
but this isn't verified, and null characters would be accepted. The
length is given in bytes.

Appending too much, then truncating can be used to trim string
escapes during parsing, or convert between unicode formats etc.
```

<a id="sym-278707"></a>

## flatcc_builder_append_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1757 · prototype

```
char * flatcc_builder_append_string(flatcc_builder_t * B,const char * s,size_t len)
```

Комментарий исходника

```
Concatenes a length of string. If the string contains zeroes (which
it formally shouldn't), they will be copied in.

Returns the buffer holding a modifiable copy of the added content,
or null on error.
```

<a id="sym-278708"></a>

## flatcc_builder_append_string_str

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1760 · prototype

```
char * flatcc_builder_append_string_str(flatcc_builder_t * B,const char * s)
```

Комментарий исходника

```
`append_string` up to zero termination of source.
```

<a id="sym-278709"></a>

## flatcc_builder_append_string_strn

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1763 · prototype

```
char * flatcc_builder_append_string_strn(flatcc_builder_t * B,const char * s,size_t max_len)
```

Комментарий исходника

```
`append_string` up zero termination or at most max_len of source.
```

<a id="sym-278710"></a>

## flatcc_builder_truncate_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1773 · prototype

```
int flatcc_builder_truncate_string(flatcc_builder_t * B,size_t len)
```

Комментарий исходника

```
Similar to `truncate_vector` available for consistency and a slight
speed advantage. Reduces string by `len` bytes - it does not set
the length. The resulting length must not become negative. Zero
termination is not counted.

Returns -1 of the length becomes negative, 0 on success.
```

<a id="sym-278711"></a>

## flatcc_builder_end_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1781 · prototype

```
flatcc_builder_ref_t flatcc_builder_end_string(flatcc_builder_t * B)
```

Комментарий исходника

```
Similar to `end_vector` but adds a trailing zero not included
in the length. The trailing zero is added regardless of whatever
zero content may exist in the provided string (although it
formally should not contain any).
```

<a id="sym-278712"></a>

## flatcc_builder_string_len

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1784 · prototype

```
size_t flatcc_builder_string_len(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns the length of string currently on the stack.
```

<a id="sym-278713"></a>

## flatcc_builder_string_edit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1790 · prototype

```
char * flatcc_builder_string_edit(flatcc_builder_t * B)
```

Комментарий исходника

```
Returns a ponter to the start of the string
accessible up the length of string currently on the stack.
```

<a id="sym-278714"></a>

## flatcc_builder_get_direct_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1817 · prototype

```
void * flatcc_builder_get_direct_buffer(flatcc_builder_t * B,size_t * size_out)
```

Комментарий исходника

```
Only for use with the default emitter.

Fast acces to small buffers from default emitter.

Only valid for default emitters before `flatcc_builder_clear`. The
return buffer is not valid after a call to `flatcc_builder_reset` or
`flatcc_builder_clear`.

Returns null if the buffer size is too large to a have a linear
memory representation or if the emitter is not the default. A valid
size is between half and a full emitter page size depending on vtable
content.

Non-default emitters must be accessed by means specific to the
particular emitter.

If `size_out` is not null, it is set to the buffer size, or 0 if
operation failed.

The returned buffer should NOT be deallocated explicitly.

The buffer size is the size reported by `flatcc_builder_get_buffer_size`.
```

<a id="sym-278715"></a>

## flatcc_builder_finalize_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1841 · prototype

```
void * flatcc_builder_finalize_buffer(flatcc_builder_t * B,size_t * size_out)
```

Комментарий исходника

```
Only for use with the default emitter.

Default finalizer that allocates a buffer from the default emitter.

Returns null if memory could not be allocated or if the emitter is
not the default. This is just a convenience method - there are many
other possible ways to extract the result of the emitter depending on
use case.

If `size_out` is not null, it is set to the buffer size, or 0 if
operation failed.

The allocated buffer is aligned according to malloc which may not be
sufficient in advanced cases - for that purpose
`flatcc_builder_finalize_aligned_buffer` may be used.

It may be worth calling `flatcc_builder_get_direct_buffer` first to see
if the buffer is small enough to avoid copying.

The returned buffer must be deallocated using `free`.
```

<a id="sym-278716"></a>

## flatcc_builder_finalize_aligned_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1864 · prototype

```
void * flatcc_builder_finalize_aligned_buffer(flatcc_builder_t * B,size_t * size_out)
```

Комментарий исходника

```
Only for use with the default emitter.

Similar to `flatcc_builder_finalize_buffer` but ensures the returned
memory is aligned to the overall alignment required for the buffer.
Often it is not necessary unless special operations rely on larger
alignments than the stored scalars.

If `size_out` is not null, it is set to the buffer size, or 0 if
operation failed.

The returned buffer must be deallocated using `aligned_free` which is
implemented via `flatcc_flatbuffers.h`. `free` will usually work but
is not portable to platforms without posix_memalign or C11
aligned_alloc support.

NOTE: if a library might be compiled with a version of aligned_free
that differs from the application using it, use
`flatcc_builder_aligned_free` to make sure the correct deallocation
function is used.
```

<a id="sym-278717"></a>

## flatcc_builder_aligned_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1870 · prototype

```
void * flatcc_builder_aligned_alloc(size_t alignment,size_t size)
```

Комментарий исходника

```
A stable implementation of `aligned_alloc` that is not sensitive
to the applications compile time flags.
```

<a id="sym-278718"></a>

## flatcc_builder_aligned_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1876 · prototype

```
void flatcc_builder_aligned_free(void * p)
```

Комментарий исходника

```
A stable implementation of `aligned_free` that is not sensitive
to the applications compile time flags.
```

<a id="sym-278719"></a>

## flatcc_builder_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1882 · prototype

```
void * flatcc_builder_alloc(size_t size)
```

Комментарий исходника

```
Same allocation as `flatcc_builder_finalize_buffer` returnes. Usually
same as `malloc` but can redefined via macros.
```

<a id="sym-278720"></a>

## flatcc_builder_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1890 · prototype

```
void flatcc_builder_free(void * p)
```

Комментарий исходника

```
A stable implementation of `free` when the default allocation
methods have been redefined.

Deallocates memory returned from `flatcc_builder_finalize_buffer`.
```

<a id="sym-278721"></a>

## flatcc_builder_copy_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_builder.h, строка 1905 · prototype

```
void * flatcc_builder_copy_buffer(flatcc_builder_t * B,void * buffer,size_t size)
```

Комментарий исходника

```
Only for use with the default emitter.

Convenience method to copy buffer from default emitter. Forwards
call to default emitter and returns input pointer, or null if
the emitter is not default or of the given size is smaller than
the buffer size.

Note: the `size` argument is the target buffers capacity, not the
flatcc_builders buffer size.

Other emitters have custom interfaces for reaching their content.
```

<a id="sym-278722"></a>

## flatcc_emitter_init

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_emitter.h, строка 115 · function

```
void flatcc_emitter_init(flatcc_emitter_t * E)
```

AST · строки 115–118

```
117 Вызывает memset(E, 0, sizeof(*E))
```

<a id="sym-278723"></a>

## flatcc_emitter_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_emitter.h, строка 121 · prototype

```
void flatcc_emitter_clear(flatcc_emitter_t * E)
```

Комментарий исходника

```
Deallocates all buffer memory making the emitter ready for next use.
```

<a id="sym-278724"></a>

## flatcc_emitter_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_emitter.h, строка 129 · prototype

```
void flatcc_emitter_reset(flatcc_emitter_t * E)
```

Комментарий исходника

```
Similar to `clear_flatcc_emitter` but heuristacally keeps some allocated
memory between uses while gradually reducing peak allocations.
For small buffers, a single page will remain available with no
additional allocations or deallocations after first use.
```

<a id="sym-278725"></a>

## flatcc_emitter_recycle_page

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_emitter.h, строка 148 · prototype

```
int flatcc_emitter_recycle_page(flatcc_emitter_t * E,flatcc_emitter_page_t * p)
```

Комментарий исходника

```
Helper function that allows a page between front and back to be
recycled while the buffer is still being constructed - most likely as part
of partial copy or transmission. Attempting to recycle front or back
pages will result in an error. Recycling pages outside the
front and back will be valid but pointless. After recycling and copy
operations are no longer well-defined and should be replaced with
whatever logic is recycling the pages.  The reset operation
automatically recycles all (remaining) pages when emission is
complete. After recycling, the `flatcc_emitter_size` function will
return as if recycle was not called, but will only represent the
logical size, not the size of the active buffer. Because a recycled
page is fully utilized, it is fairly easy to compensate for this if
required.

Returns 0 on success.
```

<a id="sym-278726"></a>

## flatcc_emitter_get_buffer_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_emitter.h, строка 157 · function

```
size_t flatcc_emitter_get_buffer_size(flatcc_emitter_t * E)
```

AST · строки 157–160

```
159 Возвращает E->used
```

<a id="sym-278727"></a>

## flatcc_emitter_get_direct_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_emitter.h, строка 171 · function

```
void * flatcc_emitter_get_direct_buffer(flatcc_emitter_t * E,size_t * size_out)
```

AST · строки 171–183

```
173 Если (E->front == E->back)
174   Если (size_out)
175     Записывает в *size_out значение E->used
177   Возвращает E->front_cursor
179 Если (size_out)
180   Записывает в *size_out значение 0
182 Возвращает 0
```

<a id="sym-278728"></a>

## flatcc_emitter_copy_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_emitter.h, строка 197 · prototype

```
void * flatcc_emitter_copy_buffer(flatcc_emitter_t * E,void * buf,size_t size)
```

Комментарий исходника

```
Copies the internal flatcc_emitter representation to an externally
provided linear buffer that must have size `flatcc_emitter_get_size`.

If pages have been recycled, only the remaining pages will be copied
and thus less data than what `flatcc_emitter_get_size` would suggest. It
makes more sense to provide a customized copy operation when
recycling pages.

If the buffer is too small, nothing is copied, otherwise the
full buffer is copied and the input buffer is returned.
```

<a id="sym-278729"></a>

## flatcc_emitter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_emitter.h, строка 207 · prototype

```
int flatcc_emitter(void * emit_context,const flatcc_iovec_t * iov,int iov_count,flatbuffers_soffset_t offset,size_t len)
```

Комментарий исходника

```
The emitter interface function to the flatbuilder API.
`emit_context` should be of type `flatcc_emitter_t` for this
particular implementation.

This function is compatible with the `flatbuilder_emit_fun`
type defined in "flatbuilder.h".
```

<a id="sym-278730"></a>

## flatbuffers_type_hash_from_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_identifier.h, строка 45 · function

```
flatbuffers_thash_t flatbuffers_type_hash_from_name(const char * name)
```

AST · строки 45–57

```
47 Объявляет — uint32_t hash = UINT32_C(2166136261);
48 Цикл с условием — while (*name)
49   Обновляет hash операцией ^= с (unsigned char)*name
50   Записывает в hash значение hash * UINT32_C(16777619)
51   Операция — ++name
53 Если (hash == 0)
54   Записывает в hash значение UINT32_C(2166136261)
56 Возвращает hash
```

<a id="sym-278731"></a>

## flatbuffers_identifier_from_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_identifier.h, строка 64 · function

```
void flatbuffers_identifier_from_type_hash(flatbuffers_thash_t type_hash,flatbuffers_fid_t out_identifier)
```

AST · строки 64–73

```
66 Записывает в out_identifier[0] значение (char)(type_hash & 0xff)
67 Обновляет type_hash операцией >>= с 8
68 Записывает в out_identifier[1] значение (char)(type_hash & 0xff)
69 Обновляет type_hash операцией >>= с 8
70 Записывает в out_identifier[2] значение (char)(type_hash & 0xff)
71 Обновляет type_hash операцией >>= с 8
72 Записывает в out_identifier[3] значение (char)(type_hash & 0xff)
```

<a id="sym-278732"></a>

## flatbuffers_type_hash_from_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_identifier.h, строка 76 · function

```
flatbuffers_thash_t flatbuffers_type_hash_from_identifier(const flatbuffers_fid_t identifier)
```

AST · строки 76–82

```
78 Объявляет — uint8_t *p = (uint8_t *)identifier;
80 Возвращает identifier ? (uint32_t)p[0] + (((uint32_t)p[1]) << 8) + (((uint32_t)p[2]) << 16) + (((uint32_t)p[3]) << 24) : 0
```

<a id="sym-278733"></a>

## flatbuffers_type_hash_from_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_identifier.h, строка 89 · function

```
flatbuffers_thash_t flatbuffers_type_hash_from_string(const char * identifier)
```

AST · строки 89–103

```
91 Объявляет — flatbuffers_thash_t h = 0;
92 Объявляет — const uint8_t *p = (const uint8_t *)identifier;
94 Если (!p[0])
94   Возвращает h
95 Обновляет h операцией += с ((flatbuffers_thash_t)p[0])
96 Если (!p[1])
96   Возвращает h
97 Обновляет h операцией += с ((flatbuffers_thash_t)p[1]) << 8
98 Если (!p[2])
98   Возвращает h
99 Обновляет h операцией += с ((flatbuffers_thash_t)p[2]) << 16
101 Обновляет h операцией += с ((flatbuffers_thash_t)p[3]) << 24
102 Возвращает h
```

<a id="sym-278734"></a>

## flatbuffers_identifier_from_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_identifier.h, строка 112 · function

```
void flatbuffers_identifier_from_name(const char * name,flatbuffers_fid_t out_identifier)
```

AST · строки 112–115

```
114 Вызывает flatbuffers_identifier_from_type_hash(flatbuffers_type_hash_from_name(name), out_identifier)
```

<a id="sym-278735"></a>

## flatbuffers_disperse_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_identifier.h, строка 128 · function

```
uint32_t flatbuffers_disperse_type_hash(flatbuffers_thash_t type_hash)
```

AST · строки 128–137

```
131 Объявляет — uint32_t x = type_hash;
133 Записывает в x значение ((x >> 16) ^ x) * UINT32_C(0x45d9f3b)
134 Записывает в x значение ((x >> 16) ^ x) * UINT32_C(0x45d9f3b)
135 Записывает в x значение ((x >> 16) ^ x)
136 Возвращает x
```

<a id="sym-278736"></a>

## flatcc_json_parser_error_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 77 · prototype

```
const char * flatcc_json_parser_error_string(int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-278737"></a>

## flatcc_json_parser_get_error

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 108 · function

```
int flatcc_json_parser_get_error(flatcc_json_parser_t * ctx)
```

AST · строки 108–111

```
110 Возвращает ctx->error
```

<a id="sym-278738"></a>

## flatcc_json_parser_init

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 113 · function

```
void flatcc_json_parser_init(flatcc_json_parser_t * ctx,flatcc_builder_t * B,const char * buf,const char * end,flatcc_json_parser_flags_t flags)
```

AST · строки 113–124

```
115 Вызывает memset(ctx, 0, sizeof(*ctx))
116 Записывает в ctx->ctx значение B
117 Записывает в ctx->line_start значение buf
118 Записывает в ctx->line значение 1
119 Записывает в ctx->flags значение flags
121 Записывает в ctx->start значение buf
122 Записывает в ctx->end значение end
123 Записывает в ctx->error_loc значение buf
```

<a id="sym-278739"></a>

## flatcc_json_parser_set_error

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 126 · prototype

```
const char * flatcc_json_parser_set_error(flatcc_json_parser_t * ctx,const char * loc,const char * end,int reason)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 152](symbols-0279.md#sym-278742) · [строка 160](symbols-0279.md#sym-278743) · [строка 225](symbols-0279.md#sym-278748) · [строка 399](symbols-0279.md#sym-278755)

<a id="sym-278740"></a>

## flatcc_json_parser_space_ext

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 133 · prototype

```
const char * flatcc_json_parser_space_ext(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

Комментарий исходника

```
Wide space is not necessarily beneficial in the typical space, but it
also isn't expensive so it may be added when there are applications
that can benefit.
```

<a id="sym-278741"></a>

## flatcc_json_parser_space

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 135 · function

```
const char * flatcc_json_parser_space(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

AST · строки 135–146

```
137 Если (end - buf > 1)
138   Если (buf[0] > 0x20)
139     Возвращает buf
141   Если (buf[0] == 0x20 && buf[1] > 0x20)
142     Возвращает buf + 1
145 Возвращает flatcc_json_parser_space_ext(ctx, buf, end)
```

<a id="sym-278742"></a>

## flatcc_json_parser_string_start

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 149 · function

```
const char * flatcc_json_parser_string_start(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

AST · строки 149–155

```
151 Если (buf == end || *buf != '\"')
152   Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_expected_string)
154 Возвращает ++buf
```

<a id="sym-278743"></a>

## flatcc_json_parser_string_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 157 · function

```
const char * flatcc_json_parser_string_end(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

AST · строки 157–163

```
159 Если (buf == end || *buf != '\"')
160   Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unterminated_string)
162 Возвращает ++buf
```

<a id="sym-278744"></a>

## flatcc_json_parser_char_array

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 173 · prototype

```
const char * flatcc_json_parser_char_array(flatcc_json_parser_t * ctx,const char * buf,const char * end,char * s,size_t n)
```

Комментарий исходника

```
Parse a string as a fixed length char array as `s` with length `n`.
and raise errors according to overflow/underflow runtime flags. Zero
and truncate as needed. A trailing zero is not inserted if the input
is at least the same length as the char array.

Runtime flags: `skip_array_overflow`, `pad_array_underflow`.
```

<a id="sym-278745"></a>

## flatcc_json_parser_build_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 180 · prototype

```
const char * flatcc_json_parser_build_string(flatcc_json_parser_t * ctx,const char * buf,const char * end,flatcc_builder_ref_t * ref)
```

Комментарий исходника

```
Creates a string. Returns *ref == 0 on unrecoverable error or
sets *ref to a valid new string reference.
```

<a id="sym-278746"></a>

## flatcc_json_parser_string_escape

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 204 · prototype

```
const char * flatcc_json_parser_string_escape(flatcc_json_parser_t * ctx,const char * buf,const char * end,flatcc_json_parser_escape_buffer_t code)
```

Комментарий исходника

```
If the buffer does not hold a valid escape sequence, an error is
returned with code[0] = 0/

Otherwise code[0] the length (1-4) of the remaining
characters in the code, transcoded from the escape sequence
where a length of 4 only happens with escapaped surrogate pairs.

The JSON extension `\xXX` is supported and may produced invalid UTF-8
characters such as 0xff. The standard JSON escape `\uXXXX` is not
checked for invalid code points and may produce invalid UTF-8.

Regular characters are expected to valid UTF-8 but they are not checked
and may therefore produce invalid UTF-8.

Control characters within a string are rejected except in the
standard JSON escpaped form for `\n \r \t \b \f`.

Additional escape codes as per standard JSON: `\\ \/ \"`.
```

<a id="sym-278747"></a>

## flatcc_json_parser_string_part

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 210 · prototype

```
const char * flatcc_json_parser_string_part(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

Комментарий исходника

```
Parses the longest unescaped run of string content followed by either
an escape encoding, string termination, or error.
```

<a id="sym-278748"></a>

## flatcc_json_parser_symbol_start

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 212 · function

```
const char * flatcc_json_parser_symbol_start(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

AST · строки 212–233

```
214 Если (buf == end)
215   Возвращает buf
217 Если (*buf == '\"')
218   Операция — ++buf
219   Ветка препроцессора — #if FLATCC_JSON_PARSE_ALLOW_UNQUOTED
220     Записывает в ctx->unquoted значение 0
222 Иначе
223   Ветка препроцессора — #if FLATCC_JSON_PARSE_ALLOW_UNQUOTED
224     Если (*buf == '.')
225       Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unexpected_character)
227     Записывает в ctx->unquoted значение 1
228     Ветка препроцессора — #else
229       Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unexpected_character)
232 Возвращает buf
```

<a id="sym-278749"></a>

## flatcc_json_parser_symbol_part_ext

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 235 · function

```
uint64_t flatcc_json_parser_symbol_part_ext(const char * buf,const char * end)
```

AST · строки 235–293

```
237 Объявляет — uint64_t w = 0;
238 Объявляет — size_t n = (size_t)(end - buf);
240 Если (n > 8)
241   Записывает в n значение 8
244 Ветка препроцессора — #if 1
245   Выбор ветви — switch (n)
246     Ветка 8
247       Обновляет w операцией |= с ((uint64_t)buf[7]) << (0 * 8)
248       Переходит к метке — goto lbl_n_7;
249     Ветка 7
250       Операция — lbl_n_7: w |= ((uint64_t)buf[6]) << (1 * 8);
252       Переходит к метке — goto lbl_n_6;
253     Ветка 6
254       Операция — lbl_n_6: w |= ((uint64_t)buf[5]) << (2 * 8);
256       Переходит к метке — goto lbl_n_5;
257     Ветка 5
258       Операция — lbl_n_5: w |= ((uint64_t)buf[4]) << (3 * 8);
260       Переходит к метке — goto lbl_n_4;
261     Ветка 4
262       Операция — lbl_n_4: w |= ((uint64_t)buf[3]) << (4 * 8);
264       Переходит к метке — goto lbl_n_3;
265     Ветка 3
266       Операция — lbl_n_3: w |= ((uint64_t)buf[2]) << (5 * 8);
268       Переходит к метке — goto lbl_n_2;
269     Ветка 2
270       Операция — lbl_n_2: w |= ((uint64_t)buf[1]) << (6 * 8);
272       Переходит к метке — goto lbl_n_1;
273     Ветка 1
274       Операция — lbl_n_1: w |= ((uint64_t)buf[0]) << (7 * 8);
276       Выходит из ближайшего цикла или switch — break;
277     Ветка 0
278       Выходит из ближайшего цикла или switch — break;
280   Ветка препроцессора — #else
283     Объявляет — size_t i;
284     Цикл — for (i = 0; i < n; ++i)
285       Обновляет w операцией <<= с 8
286       Если (i < n)
287         Записывает в w значение buf[i]
292 Возвращает w
```

<a id="sym-278750"></a>

## flatcc_json_parser_symbol_part

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 306 · function

```
uint64_t flatcc_json_parser_symbol_part(const char * buf,const char * end)
```

AST · строки 306–316

```
308 Объявляет — size_t n = (size_t)(end - buf);
310 Ветка препроцессора — #if FLATCC_ALLOW_UNALIGNED_ACCESS
311   Если (n >= 8)
312     Возвращает be64toh(*(uint64_t *)buf)
315 Возвращает flatcc_json_parser_symbol_part_ext(buf, end)
```

<a id="sym-278751"></a>

## flatcc_json_parser_match_scope

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 319 · function

```
const char * flatcc_json_parser_match_scope(flatcc_json_parser_t * ctx,const char * buf,const char * end,int pos)
```

AST · строки 319–332

```
321 Объявляет — const char *mark = buf;
323 Операция — (void)ctx
325 Если (end - buf <= pos)
326   Возвращает mark
328 Если (buf[pos] != '.')
329   Возвращает mark
331 Возвращает buf + pos + 1
```

<a id="sym-278752"></a>

## flatcc_json_parser_match_constant

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 334 · prototype

```
const char * flatcc_json_parser_match_constant(flatcc_json_parser_t * ctx,const char * buf,const char * end,int pos,int * more)
```

Реализация для этой записи пока не установлена.

<a id="sym-278753"></a>

## flatcc_json_parser_symbol_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 337 · function

```
const char * flatcc_json_parser_symbol_end(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

Текст тела в диапазоне Ctags · строки 337–380

```
339 Строка реализации — char c, clast = 0;
342 Директива препроцессора — #if FLATCC_JSON_PARSE_ALLOW_UNQUOTED
343 Условие в исходнике — if (ctx->unquoted) {
344 Условие цикла — while (buf != end && *buf > 0x20) {
345 Строка реализации — clast = c = *buf;
346 Условие в исходнике — if (c == '_' || c == '.' || (c & 0x80) || (c >= '0' && c <= '9')) {
347 Строка реализации — ++buf;
348 Строка реализации — continue;
351 Строка реализации — c |= 0x20;
352 Условие в исходнике — if (c >= 'a' && c <= 'z') {
353 Строка реализации — ++buf;
354 Строка реализации — continue;
356 Строка реализации — break;
358 Условие в исходнике — if (clast == '.') {
359 Возвращает — return flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unexpected_character);
361 Строка реализации — } else {
362 Директива препроцессора — #else
364 Директива препроцессора — #endif
365 Условие цикла — while (buf != end && *buf != '\"') {
366 Условие в исходнике — if (*buf == '\\') {
367 Условие в исходнике — if (end - buf < 2) {
368 Строка реализации — break;
370 Строка реализации — ++buf;
372 Строка реализации — ++buf;
374 Условие в исходнике — if (buf == end || *buf != '\"') {
375 Возвращает — return flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unterminated_string);
377 Строка реализации — ++buf;
379 Возвращает — return buf;
```

<a id="sym-278754"></a>

## flatcc_json_parser_constant_start

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 382 · function

```
const char * flatcc_json_parser_constant_start(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

Текст тела в диапазоне Ctags · строки 382–393

```
384 Строка реализации — buf = flatcc_json_parser_symbol_start(ctx, buf, end);
385 Директива препроцессора — #if FLATCC_JSON_PARSE_ALLOW_UNQUOTED
386 Условие в исходнике — if (!ctx->unquoted) {
387 Директива препроцессора — #else
389 Директива препроцессора — #endif
390 Строка реализации — buf = flatcc_json_parser_space(ctx, buf, end);
392 Возвращает — return buf;
```

<a id="sym-278755"></a>

## flatcc_json_parser_object_start

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 395 · function

```
const char * flatcc_json_parser_object_start(flatcc_json_parser_t * ctx,const char * buf,const char * end,int * more)
```

AST · строки 395–408

```
397 Если (buf == end || *buf != '{')
398   Записывает в *more значение 0
399   Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_expected_object)
401 Записывает в buf значение flatcc_json_parser_space(ctx, buf + 1, end)
402 Если (buf != end && *buf == '}')
403   Записывает в *more значение 0
404   Возвращает flatcc_json_parser_space(ctx, buf + 1, end)
406 Записывает в *more значение 1
407 Возвращает buf
```

<a id="sym-278756"></a>

## flatcc_json_parser_object_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 410 · function

```
const char * flatcc_json_parser_object_end(flatcc_json_parser_t * ctx,const char * buf,const char * end,int * more)
```

AST · строки 410–439

```
413 Записывает в buf значение flatcc_json_parser_space(ctx, buf, end)
414 Если (buf == end)
415   Записывает в *more значение 0
416   Возвращает buf
418 Если (*buf != ',')
419   Записывает в *more значение 0
420   Если (*buf != '}')
421     Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unbalanced_object)
422   Иначе
423     Возвращает flatcc_json_parser_space(ctx, buf + 1, end)
426 Записывает в buf значение flatcc_json_parser_space(ctx, buf + 1, end)
427 Если (buf == end)
428   Записывает в *more значение 0
429   Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unbalanced_object)
431 Ветка препроцессора — #if FLATCC_JSON_PARSE_ALLOW_TRAILING_COMMA
432   Если (*buf == '}')
433     Записывает в *more значение 0
434     Возвращает flatcc_json_parser_space(ctx, buf + 1, end)
437 Записывает в *more значение 1
438 Возвращает buf
```

<a id="sym-278757"></a>

## flatcc_json_parser_array_start

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 441 · function

```
const char * flatcc_json_parser_array_start(flatcc_json_parser_t * ctx,const char * buf,const char * end,int * more)
```

AST · строки 441–454

```
443 Если (buf == end || *buf != '[')
444   Записывает в *more значение 0
445   Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_expected_array)
447 Записывает в buf значение flatcc_json_parser_space(ctx, buf + 1, end)
448 Если (buf != end && *buf == ']')
449   Записывает в *more значение 0
450   Возвращает flatcc_json_parser_space(ctx, buf + 1, end)
452 Записывает в *more значение 1
453 Возвращает buf
```

<a id="sym-278758"></a>

## flatcc_json_parser_array_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 456 · function

```
const char * flatcc_json_parser_array_end(flatcc_json_parser_t * ctx,const char * buf,const char * end,int * more)
```

AST · строки 456–485

```
459 Записывает в buf значение flatcc_json_parser_space(ctx, buf, end)
460 Если (buf == end)
461   Записывает в *more значение 0
462   Возвращает buf
464 Если (*buf != ',')
465   Записывает в *more значение 0
466   Если (*buf != ']')
467     Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unbalanced_array)
468   Иначе
469     Возвращает flatcc_json_parser_space(ctx, buf + 1, end)
472 Записывает в buf значение flatcc_json_parser_space(ctx, buf + 1, end)
473 Если (buf == end)
474   Записывает в *more значение 0
475   Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_unbalanced_array)
477 Ветка препроцессора — #if FLATCC_JSON_PARSE_ALLOW_TRAILING_COMMA
478   Если (*buf == ']')
479     Записывает в *more значение 0
480     Возвращает flatcc_json_parser_space(ctx, buf + 1, end)
483 Записывает в *more значение 1
484 Возвращает buf
```

<a id="sym-278759"></a>

## flatcc_json_parser_match_symbol

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 500 · function

```
const char * flatcc_json_parser_match_symbol(flatcc_json_parser_t * ctx,const char * buf,const char * end,int pos)
```

Текст тела в диапазоне Ctags · строки 500–530

```
503 Строка реализации — const char *mark = buf;
505 Условие в исходнике — if (end - buf <= pos) {
506 Возвращает — return mark;
508 Директива препроцессора — #if FLATCC_JSON_PARSE_ALLOW_UNQUOTED
509 Условие в исходнике — if (ctx->unquoted) {
510 Условие в исходнике — if (buf[pos] > 0x20 && buf[pos] != ':') {
511 Возвращает — return mark;
513 Строка реализации — buf += pos;
514 Строка реализации — ctx->unquoted = 0;
515 Строка реализации — } else {
516 Директива препроцессора — #else
518 Директива препроцессора — #endif
519 Условие в исходнике — if (buf[pos] != '\"') {
520 Возвращает — return mark;
522 Строка реализации — buf += pos + 1;
524 Строка реализации — buf = flatcc_json_parser_space(ctx, buf, end);
525 Условие в исходнике — if (buf != end && *buf == ':') {
526 Строка реализации — ++buf;
527 Возвращает — return flatcc_json_parser_space(ctx, buf, end);
529 Возвращает — return flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_expected_colon);
```

<a id="sym-278760"></a>

## flatcc_json_parser_match_type_suffix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 532 · function

```
const char * flatcc_json_parser_match_type_suffix(flatcc_json_parser_t * ctx,const char * buf,const char * end,int pos)
```

AST · строки 532–541

```
534 Если (end - buf <= pos + 5)
535   Возвращает buf
537 Если (memcmp(buf + pos, "_type", 5))
538   Возвращает buf
540 Возвращает flatcc_json_parser_match_symbol(ctx, buf, end, pos + 5)
```

<a id="sym-278761"></a>

## flatcc_json_parser_unmatched_symbol

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 543 · prototype

```
const char * flatcc_json_parser_unmatched_symbol(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-278762"></a>

## flatcc_json_parser_coerce_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 545 · function

```
const char * flatcc_json_parser_coerce_uint64(flatcc_json_parser_t * ctx,const char * buf,const char * end,int value_sign,uint64_t value,uint64_t * v)
```

AST · строки 545–554

```
549 Если (value_sign)
550   Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_underflow)
552 Записывает в *v значение value
553 Возвращает buf
```

<a id="sym-278763"></a>

## flatcc_json_parser_coerce_bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 556 · function

```
const char * flatcc_json_parser_coerce_bool(flatcc_json_parser_t * ctx,const char * buf,const char * end,int value_sign,uint64_t value,uint8_t * v)
```

AST · строки 556–564

```
559 Если (value_sign)
560   Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_underflow)
562 Записывает в *v значение (uint8_t)!!value
563 Возвращает buf
```

<a id="sym-278764"></a>

## __flatcc_json_parser_define_coerce_unsigned

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 583 · function

```
__flatcc_json_parser_define_coerce_unsigned(uint32,uint32_t,UINT32)
```

Границы Ctags · строки 583–622

```
617 Операция — (void)ctx
618 Операция — (void)end
620 Записывает в *v значение value_sign ? -(float)value : (float)value
621 Возвращает buf
```

<a id="sym-278765"></a>

## flatcc_json_parser_coerce_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 624 · function

```
const char * flatcc_json_parser_coerce_double(flatcc_json_parser_t * ctx,const char * buf,const char * end,int value_sign,uint64_t value,double * v)
```

AST · строки 624–633

```
628 Операция — (void)ctx
629 Операция — (void)end
631 Записывает в *v значение value_sign ? -(double)value : (double)value
632 Возвращает buf
```

<a id="sym-278766"></a>

## flatcc_json_parser_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 635 · prototype

```
const char * flatcc_json_parser_double(flatcc_json_parser_t * ctx,const char * buf,const char * end,double * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278767"></a>

## flatcc_json_parser_float

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 637 · prototype

```
const char * flatcc_json_parser_float(flatcc_json_parser_t * ctx,const char * buf,const char * end,float * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278768"></a>

## flatcc_json_parser_integer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 644 · prototype

```
const char * flatcc_json_parser_integer(flatcc_json_parser_t * ctx,const char * buf,const char * end,int * value_sign,uint64_t * value)
```

Комментарий исходника

```
If the buffer does not contain a valid start character for a numeric
value, the function will return the the input buffer without failure.
This makes is possible to try a symbolic parse.
```

<a id="sym-278769"></a>

## flatcc_json_parser_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 648 · function

```
const char * flatcc_json_parser_null(const char * buf,const char * end)
```

AST · строки 648–654

```
650 Если (end - buf >= 4 && memcmp(buf, "null", 4) == 0)
651   Возвращает buf + 4
653 Возвращает buf
```

<a id="sym-278770"></a>

## flatcc_json_parser_none

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 656 · function

```
const char * flatcc_json_parser_none(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

AST · строки 656–664

```
659 Если (end - buf >= 4 && memcmp(buf, "null", 4) == 0)
660   Возвращает buf + 4
662 Возвращает flatcc_json_parser_set_error(ctx, buf, end, flatcc_json_parser_error_union_none_not_null)
```

<a id="sym-278771"></a>

## __flatcc_json_parser_define_integral_parser

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 691 · function

```
__flatcc_json_parser_define_integral_parser(uint64,uint64_t)
```

Границы Ctags · строки 691–716

```
702 Объявляет — const char *k;
703 Объявляет — uint8_t tmp;
705 Записывает в k значение buf
706 Если (end - buf >= 4 && memcmp(buf, "true", 4) == 0)
707   Записывает в *v значение 1
708   Возвращает k + 4
709 Иначе
709   Если (end - buf >= 5 && memcmp(buf, "false", 5) == 0)
710     Записывает в *v значение 0
711     Возвращает k + 5
713 Записывает в buf значение flatcc_json_parser_uint8(ctx, buf, end, &tmp)
714 Записывает в *v значение !!tmp
715 Возвращает buf
```

<a id="sym-278772"></a>

## __flatcc_json_parser_define_symbolic_integral_parser

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 801 · prototype

```
__flatcc_json_parser_define_symbolic_integral_parser(uint64,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-2092)

<a id="sym-278773"></a>

## flatcc_json_parser_generic_json

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 831 · prototype

```
const char * flatcc_json_parser_generic_json(flatcc_json_parser_t * ctx,const char * buf,const char * end)
```

Комментарий исходника

```
This doesn't do anything other than validate and advance past
a JSON value which may use unquoted symbols.

Upon call it is assumed that leading space has been stripped and that
a JSON value is expected (i.e. root, or just after ':' in a
container object, or less likely as an array member). Any trailing
comma is assumed to belong to the parent context. Returns a parse
location stripped from space so container should post call expect
',', '}', or ']', or EOF if the JSON is valid.
```

<a id="sym-278774"></a>

## flatcc_json_parser_prepare_unions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 848 · prototype

```
const char * flatcc_json_parser_prepare_unions(flatcc_json_parser_t * ctx,const char * buf,const char * end,size_t union_total,size_t * handle)
```

Комментарий исходника

```
Called at start by table parsers with at least 1 union.
```

<a id="sym-278775"></a>

## flatcc_json_parser_finalize_unions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 851 · prototype

```
const char * flatcc_json_parser_finalize_unions(flatcc_json_parser_t * ctx,const char * buf,const char * end,size_t handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-278776"></a>

## flatcc_json_parser_union

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 854 · prototype

```
const char * flatcc_json_parser_union(flatcc_json_parser_t * ctx,const char * buf,const char * end,size_t union_index,flatbuffers_voffset_t id,size_t handle,flatcc_json_parser_union_f * union_parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-278777"></a>

## flatcc_json_parser_union_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 859 · prototype

```
const char * flatcc_json_parser_union_type(flatcc_json_parser_t * ctx,const char * buf,const char * end,size_t union_index,flatbuffers_voffset_t id,size_t handle,flatcc_json_parser_integral_symbol_f * type_parsers[],flatcc_json_parser_union_f * union_parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-278778"></a>

## flatcc_json_parser_union_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 865 · prototype

```
const char * flatcc_json_parser_union_vector(flatcc_json_parser_t * ctx,const char * buf,const char * end,size_t union_index,flatbuffers_voffset_t id,size_t handle,flatcc_json_parser_union_f * union_parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-278779"></a>

## flatcc_json_parser_union_type_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 870 · prototype

```
const char * flatcc_json_parser_union_type_vector(flatcc_json_parser_t * ctx,const char * buf,const char * end,size_t union_index,flatbuffers_voffset_t id,size_t handle,flatcc_json_parser_integral_symbol_f * type_parsers[],flatcc_json_parser_union_f * union_parser,flatcc_json_parser_is_known_type_f accept_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-278780"></a>

## flatcc_json_parser_table_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 890 · prototype

```
int flatcc_json_parser_table_as_root(flatcc_builder_t * B,flatcc_json_parser_t * ctx,const char * buf,size_t bufsiz,flatcc_json_parser_flags_t flags,const char * fid,flatcc_json_parser_table_f * parser)
```

Комментарий исходника

```
Parses a table as root.

Use the flag `flatcc_json_parser_f_with_size` to create a buffer with
size prefix.

`ctx` may be null or an uninitialized json parser to receive parse results.
`builder` must a newly initialized or reset builder object.
`buf`, `bufsiz` may be larger than the parsed json if trailing
space or zeroes are expected, but they must represent a valid memory buffer.
`fid` must be null, or a valid file identifier.
`flags` default to 0. See also `flatcc_json_parser_f_` constants.
```

<a id="sym-278781"></a>

## flatcc_json_parser_struct_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_parser.h, строка 898 · prototype

```
int flatcc_json_parser_struct_as_root(flatcc_builder_t * B,flatcc_json_parser_t * ctx,const char * buf,size_t bufsiz,flatcc_json_parser_flags_t flags,const char * fid,flatcc_json_parser_struct_f * parser)
```

Комментарий исходника

```
Similar to `flatcc_json_parser_table_as_root` but parses a struct as
root.
```

<a id="sym-278782"></a>

## flatcc_json_printer_set_error

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 89 · function

```
void flatcc_json_printer_set_error(flatcc_json_printer_t * ctx,int err)
```

AST · строки 89–94

```
91 Если (!ctx->error)
92   Записывает в ctx->error значение err
```

<a id="sym-278783"></a>

## flatcc_json_printer_error_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 96 · prototype

```
const char * flatcc_json_printer_error_string(int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-278784"></a>

## flatcc_json_printer_get_error

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 98 · function

```
int flatcc_json_printer_get_error(flatcc_json_printer_t * ctx)
```

AST · строки 98–101

```
100 Возвращает ctx->error
```

<a id="sym-278785"></a>

## flatcc_json_printer_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 111 · function

```
void flatcc_json_printer_reset(flatcc_json_printer_t * ctx)
```

AST · строки 111–117

```
113 Записывает в ctx->p значение ctx->buf
114 Записывает в ctx->level значение 0
115 Записывает в ctx->total значение 0
116 Записывает в ctx->error значение 0
```

<a id="sym-278786"></a>

## flatcc_json_printer_init

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 143 · prototype

```
int flatcc_json_printer_init(flatcc_json_printer_t * ctx,void * fp)
```

Комментарий исходника

```
A custom init function can be implemented with a custom flush
function can be custom implemented. A few have been provided:
init with external fixed length buffer, and init with dynamically
growing buffer.

Because there are a lot of small print functions, it is essentially
always faster to print to local buffer than moving to io directly
such as using fprintf or fwrite. The flush callback is used to
move data when enough has been collected.

`fp` should be of type `FILE *` but we do not enforce it here
because it allows the header to be independent of <stdio.h>
when not required. If `fp` is null, it defaults to stdout.

Returns -1 on alloc error (no cleanup needed), or 0 on success.
Eventually the clear method must be called to return memory.

The file pointer may be stdout or a custom file. The file pointer
is not affected by reset or clear and should be closed manually.

`set_flags` and related may be called subsequently to modify
behavior.
```

<a id="sym-278787"></a>

## flatcc_json_printer_init_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 162 · prototype

```
int flatcc_json_printer_init_buffer(flatcc_json_printer_t * ctx,char * buffer,size_t buffer_size)
```

Комментарий исходника

```
Prints to external buffer and sets overflow error if buffer is too
small. Earlier content is then overwritten. A custom version of this
function could flush the content to elsewhere before allowing the
buffer content to be overwritten. The `buffers_size` must be large
enough to hold `FLATCC_JSON_PRINT_RESERVED_SIZE` which is small but
large enough value to hold entire numbers and the like.

It is not strictly necessary to call clear because the buffer is
external, but still good form and case the context type is changed
later.

Returns -1 on buffer size error (no cleanup needed), or 0 on success.

`set_flags` and related may be called subsequently to modify
behavior.
```

<a id="sym-278788"></a>

## flatcc_json_printer_get_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 179 · prototype

```
void * flatcc_json_printer_get_buffer(flatcc_json_printer_t * ctx,size_t * buffer_size)
```

Комментарий исходника

```
Returns the current buffer pointer and also the content size in
`buffer_size` if it is null. The operation is not very useful for
file oriented printers (created with `init`) and will then only
return the unflushed buffer content. For fixed length buffers
(`init_buffer`), only the last content is available if the buffer
overflowed. Works well with (`init_buffer`) when the dynamic buffer
is be reused, otherwise `finalize_dynamic_buffer` could be more
appropriate.

The returned buffer is zero terminated.

The returned pointer is only valid until next operation and should
not deallocated manually.
```

<a id="sym-278789"></a>

## flatcc_json_printer_set_unquoted

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 186 · function

```
void flatcc_json_printer_set_unquoted(flatcc_json_printer_t * ctx,int x)
```

AST · строки 186–189

```
188 Записывает в ctx->unquote значение !!x
```

<a id="sym-278790"></a>

## flatcc_json_printer_set_noenum

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 200 · function

```
void flatcc_json_printer_set_noenum(flatcc_json_printer_t * ctx,int x)
```

AST · строки 200–203

```
202 Записывает в ctx->noenum значение !!x
```

<a id="sym-278791"></a>

## flatcc_json_printer_set_skip_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 209 · function

```
void flatcc_json_printer_set_skip_default(flatcc_json_printer_t * ctx,int x)
```

AST · строки 209–212

```
211 Записывает в ctx->skip_default значение !!x
```

<a id="sym-278792"></a>

## flatcc_json_printer_set_force_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 218 · function

```
void flatcc_json_printer_set_force_default(flatcc_json_printer_t * ctx,int x)
```

AST · строки 218–221

```
220 Записывает в ctx->force_default значение !!x
```

<a id="sym-278793"></a>

## flatcc_json_printer_set_indent

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 229 · function

```
void flatcc_json_printer_set_indent(flatcc_json_printer_t * ctx,uint8_t x)
```

Выполняет присваивание ctx->indent из x. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в ctx->indent значение x
```

<a id="sym-278794"></a>

## flatcc_json_printer_set_nonstrict

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 239 · function

```
void flatcc_json_printer_set_nonstrict(flatcc_json_printer_t * ctx)
```

AST · строки 239–244

```
241 Вызывает flatcc_json_printer_set_indent(ctx, 2)
242 Вызывает flatcc_json_printer_set_unquoted(ctx, 1)
243 Вызывает flatcc_json_printer_set_noenum(ctx, 0)
```

<a id="sym-278795"></a>

## flatcc_json_printer_set_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 270 · function

```
void flatcc_json_printer_set_flags(flatcc_json_printer_t * ctx,flatcc_json_printer_flags_t flags)
```

AST · строки 270–282

```
272 Записывает в ctx->unquote значение !!(flags & flatcc_json_printer_f_unquote)
273 Записывает в ctx->noenum значение !!(flags & flatcc_json_printer_f_noenum)
274 Записывает в ctx->skip_default значение !!(flags & flatcc_json_printer_f_skip_default)
275 Записывает в ctx->force_default значение !!(flags & flatcc_json_printer_f_force_default)
276 Если (flags & flatcc_json_printer_f_pretty)
277   Вызывает flatcc_json_printer_set_indent(ctx, 2)
279 Если (flags & flatcc_json_printer_f_nonstrict)
280   Вызывает flatcc_json_printer_set_nonstrict(ctx)
```

<a id="sym-278796"></a>

## flatcc_json_printer_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 291 · prototype

```
void flatcc_json_printer_clear(flatcc_json_printer_t * ctx)
```

Комментарий исходника

```
Detects if the conctext type uses dynamically allocated memory
using malloc and realloc and frees any such memory.

Not all context types needs to be cleared.
```

<a id="sym-278797"></a>

## flatcc_json_printer_flush_partial

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 316 · function

```
void flatcc_json_printer_flush_partial(flatcc_json_printer_t * ctx)
```

AST · строки 316–321

```
318 Если (ctx->p >= ctx->pflush)
319   Вызывает ctx->flush(ctx, 0)
```

<a id="sym-278798"></a>

## flatcc_json_printer_total

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 324 · function

```
size_t flatcc_json_printer_total(flatcc_json_printer_t * ctx)
```

AST · строки 324–327

```
326 Возвращает ctx->total + (size_t)(ctx->p - ctx->buf)
```

<a id="sym-278799"></a>

## flatcc_json_printer_flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 346 · function

```
size_t flatcc_json_printer_flush(flatcc_json_printer_t * ctx)
```

AST · строки 346–350

```
348 Вызывает ctx->flush(ctx, 1)
349 Возвращает flatcc_json_printer_total(ctx)
```

<a id="sym-278800"></a>

## flatcc_json_printer_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 362 · prototype

```
void flatcc_json_printer_string(flatcc_json_printer_t * ctx,const char * s,size_t n)
```

Комментарий исходника

```
Escaped and quoted string.
```

<a id="sym-278801"></a>

## flatcc_json_printer_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 364 · prototype

```
void flatcc_json_printer_write(flatcc_json_printer_t * ctx,const char * s,size_t n)
```

Комментарий исходника

```
Unescaped and unquoted string.
```

<a id="sym-278802"></a>

## flatcc_json_printer_nl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 366 · prototype

```
void flatcc_json_printer_nl(flatcc_json_printer_t * ctx)
```

Комментарий исходника

```
Print a newline and issues a partial flush.
```

<a id="sym-278803"></a>

## flatcc_json_printer_char

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 368 · prototype

```
void flatcc_json_printer_char(flatcc_json_printer_t * ctx,char c)
```

Комментарий исходника

```
Like numbers, a partial flush is not issued.
```

<a id="sym-278804"></a>

## flatcc_json_printer_indent

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 370 · prototype

```
void flatcc_json_printer_indent(flatcc_json_printer_t * ctx)
```

Комментарий исходника

```
Indents and issues a partial flush.
```

<a id="sym-278805"></a>

## flatcc_json_printer_add_level

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 372 · prototype

```
void flatcc_json_printer_add_level(flatcc_json_printer_t * ctx,int n)
```

Комментарий исходника

```
Adjust identation level, usually +/-1.
```

<a id="sym-278806"></a>

## flatcc_json_printer_get_level

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 374 · prototype

```
int flatcc_json_printer_get_level(flatcc_json_printer_t * ctx)
```

Комментарий исходника

```
Returns current identation level (0 is top level).
```

<a id="sym-278807"></a>

## flatcc_json_printer_uint8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 380 · prototype

```
void flatcc_json_printer_uint8(flatcc_json_printer_t * ctx,uint8_t v)
```

Комментарий исходника

```
If called explicitly be aware that repeated calls to numeric
printers may cause buffer overflow without flush in-between.
```

<a id="sym-278808"></a>

## flatcc_json_printer_uint16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 381 · prototype

```
void flatcc_json_printer_uint16(flatcc_json_printer_t * ctx,uint16_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278809"></a>

## flatcc_json_printer_uint32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 382 · prototype

```
void flatcc_json_printer_uint32(flatcc_json_printer_t * ctx,uint32_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278810"></a>

## flatcc_json_printer_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 383 · prototype

```
void flatcc_json_printer_uint64(flatcc_json_printer_t * ctx,uint64_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278811"></a>

## flatcc_json_printer_int8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 384 · prototype

```
void flatcc_json_printer_int8(flatcc_json_printer_t * ctx,int8_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278812"></a>

## flatcc_json_printer_int16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 385 · prototype

```
void flatcc_json_printer_int16(flatcc_json_printer_t * ctx,int16_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278813"></a>

## flatcc_json_printer_int32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 386 · prototype

```
void flatcc_json_printer_int32(flatcc_json_printer_t * ctx,int32_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278814"></a>

## flatcc_json_printer_int64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 387 · prototype

```
void flatcc_json_printer_int64(flatcc_json_printer_t * ctx,int64_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278815"></a>

## flatcc_json_printer_bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 388 · prototype

```
void flatcc_json_printer_bool(flatcc_json_printer_t * ctx,int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278816"></a>

## flatcc_json_printer_float

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 389 · prototype

```
void flatcc_json_printer_float(flatcc_json_printer_t * ctx,float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278817"></a>

## flatcc_json_printer_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 390 · prototype

```
void flatcc_json_printer_double(flatcc_json_printer_t * ctx,double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-278818"></a>

## flatcc_json_printer_enum

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 392 · prototype

```
void flatcc_json_printer_enum(flatcc_json_printer_t * ctx,const char * symbol,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-278819"></a>

## flatcc_json_printer_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 404 · function

```
int flatcc_json_printer_finalize(flatcc_json_printer_t * ctx)
```

AST · строки 404–414

```
406 Объявляет — int ret;
407 Вызывает flatcc_json_printer_nl(ctx)
408 Записывает в ret значение (int)flatcc_json_printer_flush(ctx)
409 Если (ctx->error)
410   Записывает в ret значение -1
412 Вызывает flatcc_json_printer_reset(ctx)
413 Возвращает ret
```

<a id="sym-278820"></a>

## flatcc_json_printer_init_dynamic_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 429 · prototype

```
int flatcc_json_printer_init_dynamic_buffer(flatcc_json_printer_t * ctx,size_t buffer_size)
```

Комментарий исходника

```
Allocates a small buffer and grows it dynamically.
Buffer survives past reset. To reduce size between uses, call clear
followed by init call. To reuse buffer just call reset between uses.
If `buffer_size` is 0 a sensible default is being used. The size is
automatically rounded up to reserved size if too small.

Returns -1 on alloc error (no cleanup needed), or 0 on success.
Eventually the clear method must be called to return memory.

`set_flags` and related may be called subsequently to modify
behavior.
```

<a id="sym-278821"></a>

## flatcc_json_printer_finalize_dynamic_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 446 · prototype

```
void * flatcc_json_printer_finalize_dynamic_buffer(flatcc_json_printer_t * ctx,size_t * buffer_size)
```

Комментарий исходника

```
Similar to calling `finalize` but returns the buffer and does NOT
reset, but rather clears printer object and the returned buffer must
be deallocated with `free`.

The returned buffer is zero terminated.

NOTE: it is entirely optional to use this method. For repeated used
of dynamic buffers, `newline` (or not) followed by `get_buffer`
and `reset` will be an alternative.

Stores the printed buffer size in `buffer_size` if it is not null.

See also `get_dynamic_buffer`.
```

<a id="sym-278822"></a>

## __define_print_scalar_field_proto

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 553 · prototype

```
__define_print_scalar_field_proto(uint8,uint8_t)
```

[Одноимённые определения макроса](macros.md#macro-2089)

<a id="sym-278823"></a>

## flatcc_json_printer_table_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 680 · prototype

```
int flatcc_json_printer_table_as_root(flatcc_json_printer_t * ctx,const void * buf,size_t bufsiz,const char * fid,flatcc_json_printer_table_f * pf)
```

Комментарий исходника

```
If `fid` is null, the identifier is not checked and is allowed to be
entirely absent.

The buffer must at least be aligned to uoffset_t on systems that
require aligned memory addresses (as always for flatbuffers).
```

<a id="sym-278824"></a>

## flatcc_json_printer_struct_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 684 · prototype

```
int flatcc_json_printer_struct_as_root(flatcc_json_printer_t * ctx,const void * buf,size_t bufsiz,const char * fid,flatcc_json_printer_struct_f * pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278825"></a>

## flatcc_json_printer_delimit_enum_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 703 · prototype

```
void flatcc_json_printer_delimit_enum_flags(flatcc_json_printer_t * ctx,int multiple)
```

Комментарий исходника

```
Call before and after enum flags to ensure proper quotation. Enum
quotes may be configured runtime, but regardless of this, multiple
flags may be forced to be quoted depending on compile time flag since
not all parsers may be able to handle unquoted space separated values
even if they handle non-strict unquoted json otherwise.

Flags should only be called when not empty (0) and when there are no
unknown flags in the value. Otherwise print the numeric value. The
auto generated code deals with this.

This bit twiddling hack may be useful:

    `multiple = 0 != (v & (v - 1);`
```

<a id="sym-278826"></a>

## flatcc_json_printer_enum_flag

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 706 · prototype

```
void flatcc_json_printer_enum_flag(flatcc_json_printer_t * ctx,int index,const char * symbol,size_t len)
```

Комментарий исходника

```
The index increments from 0 to handle space. It is not the flag bit position.
```

<a id="sym-278827"></a>

## flatcc_json_printer_embedded_struct_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 709 · prototype

```
void flatcc_json_printer_embedded_struct_field(flatcc_json_printer_t * ctx,int index,const void * p,size_t offset,const char * name,size_t len,flatcc_json_printer_struct_f pf)
```

Комментарий исходника

```
A struct inside another struct, as opposed to inside a table or a root.
```

<a id="sym-278828"></a>

## flatcc_json_printer_embedded_struct_array_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 714 · prototype

```
void flatcc_json_printer_embedded_struct_array_field(flatcc_json_printer_t * ctx,int index,const void * p,size_t offset,const char * name,size_t len,size_t size,size_t count,flatcc_json_printer_struct_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278829"></a>

## flatcc_json_printer_struct_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 720 · prototype

```
void flatcc_json_printer_struct_field(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len,flatcc_json_printer_struct_f * pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278830"></a>

## flatcc_json_printer_string_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 725 · prototype

```
void flatcc_json_printer_string_field(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-278831"></a>

## flatcc_json_printer_string_vector_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 729 · prototype

```
void flatcc_json_printer_string_vector_field(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-278832"></a>

## flatcc_json_printer_table_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 733 · prototype

```
void flatcc_json_printer_table_field(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len,flatcc_json_printer_table_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278833"></a>

## flatcc_json_printer_struct_vector_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 738 · prototype

```
void flatcc_json_printer_struct_vector_field(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len,size_t size,flatcc_json_printer_struct_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278834"></a>

## flatcc_json_printer_table_vector_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 744 · prototype

```
void flatcc_json_printer_table_vector_field(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len,flatcc_json_printer_table_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278835"></a>

## flatcc_json_printer_union_vector_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 749 · prototype

```
void flatcc_json_printer_union_vector_field(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len,flatcc_json_printer_union_type_f ptf,flatcc_json_printer_union_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278836"></a>

## flatcc_json_printer_struct_as_nested_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 755 · prototype

```
void flatcc_json_printer_struct_as_nested_root(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len,const char * fid,flatcc_json_printer_struct_f * pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278837"></a>

## flatcc_json_printer_table_as_nested_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 761 · prototype

```
void flatcc_json_printer_table_as_nested_root(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len,const char * fid,flatcc_json_printer_table_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278838"></a>

## flatcc_json_printer_union_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 767 · prototype

```
void flatcc_json_printer_union_field(flatcc_json_printer_t * ctx,flatcc_json_printer_table_descriptor_t * td,int id,const char * name,size_t len,flatcc_json_printer_union_type_f ptf,flatcc_json_printer_union_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278839"></a>

## flatcc_json_printer_union_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 773 · prototype

```
void flatcc_json_printer_union_table(flatcc_json_printer_t * ctx,flatcc_json_printer_union_descriptor_t * ud,flatcc_json_printer_table_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278840"></a>

## flatcc_json_printer_union_struct

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 777 · prototype

```
void flatcc_json_printer_union_struct(flatcc_json_printer_t * ctx,flatcc_json_printer_union_descriptor_t * ud,flatcc_json_printer_struct_f pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278841"></a>

## flatcc_json_printer_union_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_json_printer.h, строка 781 · prototype

```
void flatcc_json_printer_union_string(flatcc_json_printer_t * ctx,flatcc_json_printer_union_descriptor_t * ud)
```

Реализация для этой записи пока не установлена.

<a id="sym-278842"></a>

## flatcc_refmap_init

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_refmap.h, строка 85 · function

```
int flatcc_refmap_init(flatcc_refmap_t * refmap)
```

AST · строки 85–91

```
87 Записывает в refmap->count значение 0
88 Записывает в refmap->buckets значение 0
89 Записывает в refmap->table значение 0
90 Возвращает 0
```

<a id="sym-278843"></a>

## flatcc_refmap_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_refmap.h, строка 98 · prototype

```
void flatcc_refmap_clear(flatcc_refmap_t * refmap)
```

Комментарий исходника

```
Removes all items and deallocates memory.
Not required unless `insert` or `resize` took place. The map can be
reused subsequently without calling `init`.
```

<a id="sym-278844"></a>

## flatcc_refmap_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_refmap.h, строка 104 · prototype

```
void flatcc_refmap_reset(flatcc_refmap_t * refmap)
```

Комментарий исходника

```
Keeps allocated memory as is, but removes all items. The map
must intialized first.
```

<a id="sym-278845"></a>

## flatcc_refmap_find

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_refmap.h, строка 113 · prototype

```
flatcc_refmap_ref_t flatcc_refmap_find(flatcc_refmap_t * refmap,const void * src)
```

Комментарий исходника

```
Returns the inserted reference if the `src` pointer was found,
without inspecting the content of the `src` pointer.

Returns flatcc_refmap_not_found (default 0) if the `src` pointer was
not found.
```

<a id="sym-278846"></a>

## flatcc_refmap_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_refmap.h, строка 127 · prototype

```
flatcc_refmap_ref_t flatcc_refmap_insert(flatcc_refmap_t * refmap,const void * src,flatcc_refmap_ref_t ref)
```

Комментарий исходника

```
Inserts a `src` source pointer and its associated `ref` reference
into the refmap without inspecting the `src` pointer content. The
`ref` value will be replaced if the the `src` pointer already exists.

Inserting null will just return the ref without updating the map.

There is no delete operation which simplifies an open
addressing hash table, and it isn't needed for this use case.

Returns the input ref or not_found on allocation error.
```

<a id="sym-278847"></a>

## flatcc_refmap_resize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_refmap.h, строка 138 · prototype

```
int flatcc_refmap_resize(flatcc_refmap_t * refmap,size_t count)
```

Комментарий исходника

```
Set the hash table to accommodate at least `count` items while staying
within the predefined load factor.

Resize is primarily an internal operation, but the user may resize
ahead of a large anticipated load, or after a large load to shrink
the table using 0 as the `count` argument. The table never shrinks
on its own account.
```

<a id="sym-278848"></a>

## flatcc_verify_error_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 106 · prototype

```
const char * flatcc_verify_error_string(int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-278849"></a>

## flatcc_verify_struct_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 172 · prototype

```
int flatcc_verify_struct_as_root(const void * buf,size_t bufsiz,const char * fid,size_t size,uint16_t align)
```

Комментарий исходника

```
The `as_root` functions are normally the only functions called
explicitly in this interface.

If `fid` is null, the identifier is not checked and is allowed to be entirely absent.

The buffer must at least be aligned to uoffset_t on systems that
require aligned memory addresses. The buffer pointers alignment is
not significant to internal verification of the buffer.

The `_with_size` variant handles size prefixed buffers which aligns slighly differently
due to the size prefix, notably for buffers with alignment above the uoffset_t type.
```

<a id="sym-278850"></a>

## flatcc_verify_struct_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 175 · prototype

```
int flatcc_verify_struct_as_root_with_size(const void * buf,size_t bufsiz,const char * fid,size_t size,uint16_t align)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 20](symbols-0280.md#sym-279747) · [строка 50](symbols-0280.md#sym-279753)

<a id="sym-278851"></a>

## flatcc_verify_struct_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 178 · prototype

```
int flatcc_verify_struct_as_typed_root(const void * buf,size_t bufsiz,flatbuffers_thash_t thash,size_t size,uint16_t align)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25](symbols-0280.md#sym-279748) · [строка 35](symbols-0280.md#sym-279750)

<a id="sym-278852"></a>

## flatcc_verify_struct_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 181 · prototype

```
int flatcc_verify_struct_as_typed_root_with_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash,size_t size,uint16_t align)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-0280.md#sym-279749) · [строка 40](symbols-0280.md#sym-279751)

<a id="sym-278853"></a>

## flatcc_verify_table_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 184 · prototype

```
int flatcc_verify_table_as_root(const void * buf,size_t bufsiz,const char * fid,flatcc_table_verifier_f * root_tvf)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 34](symbols-0280.md#sym-279012) · [строка 39](symbols-0280.md#sym-279013) · [строка 44](symbols-0280.md#sym-279014) · [строка 62](symbols-0280.md#sym-279017)

<a id="sym-278854"></a>

## flatcc_verify_table_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 187 · prototype

```
int flatcc_verify_table_as_root_with_size(const void * buf,size_t bufsiz,const char * fid,flatcc_table_verifier_f * root_tvf)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 32](symbols-0283.md#sym-282200) · [строка 42](symbols-0283.md#sym-282202) · [строка 52](symbols-0283.md#sym-282204) · [строка 80](symbols-0283.md#sym-282209)

<a id="sym-278855"></a>

## flatcc_verify_table_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 190 · prototype

```
int flatcc_verify_table_as_typed_root(const void * buf,size_t bufsiz,flatbuffers_thash_t thash,flatcc_table_verifier_f * root_tvf)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 49](symbols-0280.md#sym-279015) · [строка 77](symbols-0280.md#sym-279020) · [строка 108](symbols-0280.md#sym-279025) · [строка 140](symbols-0280.md#sym-279030)

<a id="sym-278856"></a>

## flatcc_verify_table_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 193 · prototype

```
int flatcc_verify_table_as_typed_root_with_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash,flatcc_table_verifier_f * root_tvf)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-0283.md#sym-282206) · [строка 110](symbols-0283.md#sym-282215) · [строка 159](symbols-0283.md#sym-282224) · [строка 207](symbols-0283.md#sym-282233)

<a id="sym-278857"></a>

## flatcc_verify_buffer_header

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 200 · prototype

```
int flatcc_verify_buffer_header(const void * buf,size_t bufsiz,const char * fid)
```

Комментарий исходника

```
The buffer header is verified by any of the `_as_root` verifiers, but
this function may be used as a quick sanity check.
```

<a id="sym-278858"></a>

## flatcc_verify_typed_buffer_header

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 202 · prototype

```
int flatcc_verify_typed_buffer_header(const void * buf,size_t bufsiz,flatbuffers_thash_t type_hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-278859"></a>

## flatcc_verify_buffer_header_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 210 · prototype

```
int flatcc_verify_buffer_header_with_size(const void * buf,size_t * bufsiz,const char * fid)
```

Комментарий исходника

```
Verifies size prefixed buffer headers. The `bufsiz` argument is a pointer that will be updated
with the size stored in the buffer header iff it is no larger than the input argument, and
otherwise the verifer fails. The updated size field adds sizeof(flatbuffers_uoffset_t) to the size
to be compatible with bufsiz since the header size field does not include itself.
```

<a id="sym-278860"></a>

## flatcc_verify_typed_buffer_header_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 212 · prototype

```
int flatcc_verify_typed_buffer_header_with_size(const void * buf,size_t * bufsiz,flatbuffers_thash_t type_hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-278861"></a>

## flatcc_verify_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 220 · prototype

```
int flatcc_verify_field(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,size_t size,uint16_t align)
```

Комментарий исходника

```
Scalar, enum or struct field.
```

<a id="sym-278862"></a>

## flatcc_verify_vector_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 223 · prototype

```
int flatcc_verify_vector_field(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required,size_t elem_size,uint16_t align,size_t max_count)
```

Комментарий исходника

```
Vector of scalars, enums or structs.
```

<a id="sym-278863"></a>

## flatcc_verify_string_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 225 · prototype

```
int flatcc_verify_string_field(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required)
```

Реализация для этой записи пока не установлена.

<a id="sym-278864"></a>

## flatcc_verify_string_vector_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 227 · prototype

```
int flatcc_verify_string_vector_field(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required)
```

Реализация для этой записи пока не установлена.

<a id="sym-278865"></a>

## flatcc_verify_table_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 229 · prototype

```
int flatcc_verify_table_field(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required,flatcc_table_verifier_f tvf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278866"></a>

## flatcc_verify_table_vector_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 231 · prototype

```
int flatcc_verify_table_vector_field(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required,flatcc_table_verifier_f tvf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278867"></a>

## flatcc_verify_struct_as_nested_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 234 · prototype

```
int flatcc_verify_struct_as_nested_root(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required,const char * fid,size_t size,uint16_t align)
```

Комментарий исходника

```
Table verifiers pass 0 as fid.
```

<a id="sym-278868"></a>

## flatcc_verify_table_as_nested_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 237 · prototype

```
int flatcc_verify_table_as_nested_root(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required,const char * fid,uint16_t align,flatcc_table_verifier_f tvf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278869"></a>

## flatcc_verify_union_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 253 · prototype

```
int flatcc_verify_union_field(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required,flatcc_union_verifier_f uvf)
```

Комментарий исходника

```
A NONE type will not accept a table being present, and a required
union will not accept a type field being absent, and an absent type
field will not accept a table field being present.

If the above checks out and the type is not NONE, the uvf callback
is executed. It must test each known table type and silently accept
any unknown table type for forward compatibility. A union table
value is verified without the required flag because an absent table
encodes a typed NULL value while an absent type field encodes a
missing union which fails if required.
```

<a id="sym-278870"></a>

## flatcc_verify_union_vector_field

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 256 · prototype

```
int flatcc_verify_union_vector_field(flatcc_table_verifier_descriptor_t * td,flatbuffers_voffset_t id,int required,flatcc_union_verifier_f uvf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278871"></a>

## flatcc_verify_union_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 259 · prototype

```
int flatcc_verify_union_table(flatcc_union_verifier_descriptor_t * ud,flatcc_table_verifier_f * tvf)
```

Реализация для этой записи пока не установлена.

<a id="sym-278872"></a>

## flatcc_verify_union_struct

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 260 · prototype

```
int flatcc_verify_union_struct(flatcc_union_verifier_descriptor_t * ud,size_t size,uint16_t align)
```

Реализация для этой записи пока не установлена.

<a id="sym-278873"></a>

## flatcc_verify_union_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/flatcc_verifier.h, строка 261 · prototype

```
int flatcc_verify_union_string(flatcc_union_verifier_descriptor_t * ud)
```

Реализация для этой записи пока не установлена.

<a id="sym-278874"></a>

## grisu3_cast_uint64_from_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 120 · function

```
uint64_t grisu3_cast_uint64_from_double(double d)
```

AST · строки 120–125

```
122 Объявляет — grisu3_cast_double_t cd;
123 Записывает в cd.d64 значение d
124 Возвращает cd.u64
```

<a id="sym-278875"></a>

## grisu3_cast_double_from_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 127 · function

```
double grisu3_cast_double_from_uint64(uint64_t u)
```

AST · строки 127–132

```
129 Объявляет — grisu3_cast_double_t cd;
130 Записывает в cd.u64 значение u
131 Возвращает cd.d64
```

<a id="sym-278876"></a>

## grisu3_iceil

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 229 · function

```
int grisu3_iceil(double v)
```

AST · строки 229–234

```
231 Объявляет — int k = (int)v;
232 Если (v < 0)
232   Возвращает k
233 Возвращает v - k == 0 ? k : k + 1
```

<a id="sym-278877"></a>

## grisu3_diy_fp_cached_pow

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 236 · function

```
int grisu3_diy_fp_cached_pow(int exp,grisu3_diy_fp_t * p)
```

AST · строки 236–243

```
238 Объявляет — int k = grisu3_iceil((exp+GRISU3_DIY_FP_FRACT_SIZE-1) * GRISU3_D_1_LOG2_10);
239 Объявляет — int i = (k-GRISU3_MIN_CACHED_EXP-1) / GRISU3_CACHED_EXP_STEP + 1;
240 Записывает в p->f значение grisu3_diy_fp_pow_cache[i].fract
241 Записывает в p->e значение grisu3_diy_fp_pow_cache[i].b_exp
242 Возвращает grisu3_diy_fp_pow_cache[i].d_exp
```

<a id="sym-278878"></a>

## grisu3_diy_fp_minus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 245 · function

```
grisu3_diy_fp_t grisu3_diy_fp_minus(grisu3_diy_fp_t x,grisu3_diy_fp_t y)
```

AST · строки 245–250

```
247 Объявляет — grisu3_diy_fp_t d;
247 Записывает в d.f значение x.f - y.f
247 Записывает в d.e значение x.e
248 Вызывает GRISU3_ASSERT(x.e == y.e && x.f >= y.f)
249 Возвращает d
```

<a id="sym-278879"></a>

## grisu3_diy_fp_multiply

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 252 · function

```
grisu3_diy_fp_t grisu3_diy_fp_multiply(grisu3_diy_fp_t x,grisu3_diy_fp_t y)
```

AST · строки 252–265

```
254 Объявляет — uint64_t a, b, c, d, ac, bc, ad, bd, tmp;
255 Объявляет — grisu3_diy_fp_t r;
256 Записывает в a значение x.f >> 32
256 Записывает в b значение x.f & GRISU3_MASK32
257 Записывает в c значение y.f >> 32
257 Записывает в d значение y.f & GRISU3_MASK32
258 Записывает в ac значение a*c
258 Записывает в bc значение b*c
259 Записывает в ad значение a*d
259 Записывает в bd значение b*d
260 Записывает в tmp значение (bd >> 32) + (ad & GRISU3_MASK32) + (bc & GRISU3_MASK32)
261 Обновляет tmp операцией += с 1U << 31
262 Записывает в r.f значение ac + (ad >> 32) + (bc >> 32) + (tmp >> 32)
263 Записывает в r.e значение x.e + y.e + 64
264 Возвращает r
```

<a id="sym-278880"></a>

## grisu3_diy_fp_normalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 267 · function

```
grisu3_diy_fp_t grisu3_diy_fp_normalize(grisu3_diy_fp_t n)
```

AST · строки 267–273

```
269 Вызывает GRISU3_ASSERT(n.f != 0)
270 Цикл с условием — while(!(n.f & 0xFFC0000000000000ULL))
270   Обновляет n.f операцией <<= с 10
270   Обновляет n.e операцией -= с 10
271 Цикл с условием — while(!(n.f & GRISU3_D64_SIGN))
271   Обновляет n.f операцией <<= с 1
271   Операция — --n.e
272 Возвращает n
```

<a id="sym-278881"></a>

## grisu3_cast_diy_fp_from_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 275 · function

```
grisu3_diy_fp_t grisu3_cast_diy_fp_from_double(double d)
```

AST · строки 275–282

```
277 Объявляет — grisu3_diy_fp_t fp;
278 Объявляет — uint64_t u64 = grisu3_cast_uint64_from_double(d);
279 Если (!(u64 & GRISU3_D64_EXP_MASK))
279   Записывает в fp.f значение u64 & GRISU3_D64_FRACT_MASK
279   Записывает в fp.e значение 1 - GRISU3_D64_EXP_BIAS
280 Иначе
280   Записывает в fp.f значение (u64 & GRISU3_D64_FRACT_MASK) + GRISU3_D64_IMPLICIT_ONE
280   Записывает в fp.e значение (int)((u64 & GRISU3_D64_EXP_MASK) >> GRISU3_D64_EXP_POS) - GRISU3_D64_EXP_BIAS
281 Возвращает fp
```

<a id="sym-278882"></a>

## grisu3_cast_double_from_diy_fp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 284 · function

```
double grisu3_cast_double_from_diy_fp(grisu3_diy_fp_t n)
```

AST · строки 284–312

```
286 Объявляет — const uint64_t hidden_bit = GRISU3_D64_IMPLICIT_ONE;
287 Объявляет — const uint64_t frac_mask = GRISU3_D64_FRACT_MASK;
288 Объявляет — const int denorm_exp = GRISU3_D64_DENORM_EXP;
289 Объявляет — const int exp_bias = GRISU3_D64_EXP_BIAS;
290 Объявляет — const int exp_pos = GRISU3_D64_EXP_POS;
292 Объявляет — grisu3_diy_fp_t v = n;
293 Объявляет — uint64_t e_biased;
295 Цикл с условием — while (v.f > hidden_bit + frac_mask)
296   Обновляет v.f операцией >>= с 1
297   Операция — ++v.e
299 Если (v.e < denorm_exp)
300   Возвращает 0.0
302 Цикл с условием — while (v.e > denorm_exp && (v.f & hidden_bit) == 0)
303   Обновляет v.f операцией <<= с 1
304   Операция — --v.e
306 Если (v.e == denorm_exp && (v.f & hidden_bit) == 0)
307   Записывает в e_biased значение 0
308 Иначе
309   Записывает в e_biased значение (uint64_t)(v.e + exp_bias)
311 Возвращает grisu3_cast_double_from_uint64((v.f & frac_mask) | (e_biased << exp_pos))
```

<a id="sym-278883"></a>

## grisu3_largest_pow10

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_math.h, строка 317 · function

```
int grisu3_largest_pow10(uint32_t n,int n_bits,uint32_t * power)
```

AST · строки 317–323

```
319 Объявляет — int guess = ((n_bits + 1) * 1233 >> 12) + 1/*skip first entry*/;
320 Если (n < grisu3_pow10_cache[guess])
320   Операция — --guess
321 Записывает в *power значение grisu3_pow10_cache[guess]
322 Возвращает guess
```

<a id="sym-278884"></a>

## grisu3_diy_fp_cached_dec_pow

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_parse.h, строка 73 · function

```
int grisu3_diy_fp_cached_dec_pow(int d_exp,grisu3_diy_fp_t * p)
```

AST · строки 73–91

```
75 Объявляет — const int cached_offset = -GRISU3_MIN_CACHED_EXP;
76 Объявляет — const int d_exp_dist = GRISU3_CACHED_EXP_STEP;
77 Объявляет — int i, a_exp;
79 Вызывает GRISU3_ASSERT(GRISU3_MIN_CACHED_EXP <= d_exp)
80 Вызывает GRISU3_ASSERT(d_exp < GRISU3_MAX_CACHED_EXP + d_exp_dist)
82 Записывает в i значение (d_exp + cached_offset) / d_exp_dist
83 Записывает в a_exp значение grisu3_diy_fp_pow_cache[i].d_exp
84 Записывает в p->f значение grisu3_diy_fp_pow_cache[i].fract
85 Записывает в p->e значение grisu3_diy_fp_pow_cache[i].b_exp
87 Вызывает GRISU3_ASSERT(a_exp <= d_exp)
88 Вызывает GRISU3_ASSERT(d_exp < a_exp + d_exp_dist)
90 Возвращает a_exp
```

<a id="sym-278885"></a>

## grisu3_diy_fp_encode_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_parse.h, строка 138 · function

```
int grisu3_diy_fp_encode_double(uint64_t fraction,int exponent,int fraction_exp,int ulp_half_error,double * result)
```

AST · строки 138–253

```
144 Объявляет — const int log2_error_one = 3;
145 Объявляет — const int error_one = 1 << log2_error_one;
146 Объявляет — const int denorm_exp = GRISU3_D64_DENORM_EXP;
147 Объявляет — const uint64_t hidden_bit = GRISU3_D64_IMPLICIT_ONE;
148 Объявляет — const int diy_size = GRISU3_DIY_FP_FRACT_SIZE;
149 Объявляет — const int max_digits = 19;
151 Объявляет — int error = ulp_half_error ? error_one / 2 : 0;
152 Объявляет — int d_exp = (exponent - fraction_exp);
153 Объявляет — int a_exp;
154 Объявляет — int o_exp;
155 Объявляет — grisu3_diy_fp_t v = { fraction, 0 };
156 Объявляет — grisu3_diy_fp_t cp;
157 Объявляет — grisu3_diy_fp_t rounded;
158 Объявляет — int mag;
159 Объявляет — int prec;
160 Объявляет — int prec_bits;
161 Объявляет — int half_way;
166 Записывает в v значение grisu3_diy_fp_normalize(v)
168 Обновляет error операцией <<= с -v.e
170 Записывает в a_exp значение grisu3_diy_fp_cached_dec_pow(d_exp, &cp)
173 Если (a_exp != d_exp)
174   Объявляет — int adj_exp = d_exp - a_exp - 1;
175   Объявляет — static grisu3_diy_fp_t cp_10_lut[] = { { 0xa000000000000000ULL, -60 }, { 0xc800000000000000ULL, -57 }, { 0xfa00000000000000ULL, -54 }, { 0x9c40000000000000ULL, -50 }, { 0xc350000000000000ULL, -47 }, { 0xf424000000000000ULL, -44 }, { 0x9896800000000000ULL, -40 }, };
184   Вызывает GRISU3_ASSERT(adj_exp >= 0 && adj_exp < 7)
185   Записывает в v значение grisu3_diy_fp_multiply(v, cp_10_lut[adj_exp])
192   Если (1 + fraction_exp + adj_exp > max_digits)
193     Обновляет error операцией += с error_one / 2
197 Записывает в v значение grisu3_diy_fp_multiply(v, cp)
216 Обновляет error операцией += с error_one + (error ? 1 : 0)
218 Записывает в o_exp значение v.e
219 Записывает в v значение grisu3_diy_fp_normalize(v)
221 Обновляет error операцией <<= с o_exp - v.e
227 Записывает в mag значение diy_size + v.e
230 Записывает в mag значение mag >= diy_size + denorm_exp ? diy_size : mag <= denorm_exp ? 0 : mag - denorm_exp
231 Записывает в prec значение diy_size - mag
232 Если (prec + log2_error_one >= diy_size)
233   Объявляет — int e_scale = prec + log2_error_one - diy_size - 1;
234   Обновляет v.f операцией >>= с e_scale
235   Обновляет v.e операцией += с e_scale
236   Записывает в error значение (error >> e_scale) + 1 + error_one
237   Обновляет prec операцией -= с e_scale
239 Записывает в rounded.f значение v.f >> prec
240 Записывает в rounded.e значение v.e + prec
241 Записывает в prec_bits значение (int)(v.f & ((uint64_t)1 << (prec - 1))) * error_one
242 Записывает в half_way значение (int)((uint64_t)1 << (prec - 1)) * error_one
243 Если (prec >= half_way + error)
244   Операция — rounded.f++
246   Если (rounded.f & (hidden_bit << 1))
247     Обновляет rounded.f операцией >>= с 1
248     Обновляет rounded.e операцией += с 1
251 Записывает в *result значение grisu3_cast_double_from_diy_fp(rounded)
252 Возвращает half_way - error >= prec_bits || prec_bits >= half_way + error
```

<a id="sym-278886"></a>

## grisu3_encode_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_parse.h, строка 259 · function

```
const char * grisu3_encode_double(const char * buf,const char * end,int sign,uint64_t fraction,int exponent,int fraction_exp,int ulp_half_error,double * result)
```

AST · строки 259–365

```
261 Объявляет — const int max_d_exp = GRISU3_D64_MAX_DEC_EXP;
262 Объявляет — const int min_d_exp = GRISU3_D64_MIN_DEC_EXP;
264 Объявляет — char *v_end;
267 Если (fraction == 0 || exponent < min_d_exp)
268   Записывает в *result значение 0.0
269   Переходит к метке — goto done;
271 Если (exponent - 1 > max_d_exp)
272   Записывает в *result значение grisu3_double_infinity
273   Переходит к метке — goto done;
293 Ветка препроцессора — #ifdef GRISU3_PARSE_FAST_CASE
294   Если (fraction < (1ULL << 53) && exponent >= 0 && exponent <= 22)
295     Объявляет — double v = (double)fraction;
297     Выбор ветви — switch (exponent - fraction_exp)
298       Ветка -22
298         Обновляет v операцией /= с 1e22
298         Выходит из ближайшего цикла или switch — break;
299       Ветка -21
299         Обновляет v операцией /= с 1e21
299         Выходит из ближайшего цикла или switch — break;
300       Ветка -20
300         Обновляет v операцией /= с 1e20
300         Выходит из ближайшего цикла или switch — break;
301       Ветка -19
301         Обновляет v операцией /= с 1e19
301         Выходит из ближайшего цикла или switch — break;
302       Ветка -18
302         Обновляет v операцией /= с 1e18
302         Выходит из ближайшего цикла или switch — break;
303       Ветка -17
303         Обновляет v операцией /= с 1e17
303         Выходит из ближайшего цикла или switch — break;
304       Ветка -16
304         Обновляет v операцией /= с 1e16
304         Выходит из ближайшего цикла или switch — break;
305       Ветка -15
305         Обновляет v операцией /= с 1e15
305         Выходит из ближайшего цикла или switch — break;
306       Ветка -14
306         Обновляет v операцией /= с 1e14
306         Выходит из ближайшего цикла или switch — break;
307       Ветка -13
307         Обновляет v операцией /= с 1e13
307         Выходит из ближайшего цикла или switch — break;
308       Ветка -12
308         Обновляет v операцией /= с 1e12
308         Выходит из ближайшего цикла или switch — break;
309       Ветка -11
309         Обновляет v операцией /= с 1e11
309         Выходит из ближайшего цикла или switch — break;
310       Ветка -10
310         Обновляет v операцией /= с 1e10
310         Выходит из ближайшего цикла или switch — break;
311       Ветка -9
311         Обновляет v операцией /= с 1e9
311         Выходит из ближайшего цикла или switch — break;
312       Ветка -8
312         Обновляет v операцией /= с 1e8
312         Выходит из ближайшего цикла или switch — break;
313       Ветка -7
313         Обновляет v операцией /= с 1e7
313         Выходит из ближайшего цикла или switch — break;
314       Ветка -6
314         Обновляет v операцией /= с 1e6
314         Выходит из ближайшего цикла или switch — break;
315       Ветка -5
315         Обновляет v операцией /= с 1e5
315         Выходит из ближайшего цикла или switch — break;
316       Ветка -4
316         Обновляет v операцией /= с 1e4
316         Выходит из ближайшего цикла или switch — break;
317       Ветка -3
317         Обновляет v операцией /= с 1e3
317         Выходит из ближайшего цикла или switch — break;
318       Ветка -2
318         Обновляет v операцией /= с 1e2
318         Выходит из ближайшего цикла или switch — break;
319       Ветка -1
319         Обновляет v операцией /= с 1e1
319         Выходит из ближайшего цикла или switch — break;
320       Ветка 0
320         Выходит из ближайшего цикла или switch — break;
321       Ветка 1
321         Обновляет v операцией *= с 1e1
321         Выходит из ближайшего цикла или switch — break;
322       Ветка 2
322         Обновляет v операцией *= с 1e2
322         Выходит из ближайшего цикла или switch — break;
323       Ветка 3
323         Обновляет v операцией *= с 1e3
323         Выходит из ближайшего цикла или switch — break;
324       Ветка 4
324         Обновляет v операцией *= с 1e4
324         Выходит из ближайшего цикла или switch — break;
325       Ветка 5
325         Обновляет v операцией *= с 1e5
325         Выходит из ближайшего цикла или switch — break;
326       Ветка 6
326         Обновляет v операцией *= с 1e6
326         Выходит из ближайшего цикла или switch — break;
327       Ветка 7
327         Обновляет v операцией *= с 1e7
327         Выходит из ближайшего цикла или switch — break;
328       Ветка 8
328         Обновляет v операцией *= с 1e8
328         Выходит из ближайшего цикла или switch — break;
329       Ветка 9
329         Обновляет v операцией *= с 1e9
329         Выходит из ближайшего цикла или switch — break;
330       Ветка 10
330         Обновляет v операцией *= с 1e10
330         Выходит из ближайшего цикла или switch — break;
331       Ветка 11
331         Обновляет v операцией *= с 1e11
331         Выходит из ближайшего цикла или switch — break;
332       Ветка 12
332         Обновляет v операцией *= с 1e12
332         Выходит из ближайшего цикла или switch — break;
333       Ветка 13
333         Обновляет v операцией *= с 1e13
333         Выходит из ближайшего цикла или switch — break;
334       Ветка 14
334         Обновляет v операцией *= с 1e14
334         Выходит из ближайшего цикла или switch — break;
335       Ветка 15
335         Обновляет v операцией *= с 1e15
335         Выходит из ближайшего цикла или switch — break;
336       Ветка 16
336         Обновляет v операцией *= с 1e16
336         Выходит из ближайшего цикла или switch — break;
337       Ветка 17
337         Обновляет v операцией *= с 1e17
337         Выходит из ближайшего цикла или switch — break;
338       Ветка 18
338         Обновляет v операцией *= с 1e18
338         Выходит из ближайшего цикла или switch — break;
339       Ветка 19
339         Обновляет v операцией *= с 1e19
339         Выходит из ближайшего цикла или switch — break;
340       Ветка 20
340         Обновляет v операцией *= с 1e20
340         Выходит из ближайшего цикла или switch — break;
341       Ветка 21
341         Обновляет v операцией *= с 1e21
341         Выходит из ближайшего цикла или switch — break;
342       Ветка 22
342         Обновляет v операцией *= с 1e22
342         Выходит из ближайшего цикла или switch — break;
344     Записывает в *result значение v
345     Переходит к метке — goto done;
349 Если (grisu3_diy_fp_encode_double(fraction, exponent, fraction_exp, ulp_half_error, result))
350   Переходит к метке — goto done;
352 Ветка препроцессора — #ifdef GRISU3_PARSE_ALLOW_ERROR
353   Переходит к метке — goto done;
355 Записывает в *result значение strtod(buf, &v_end)
356 Если (v_end < end)
357   Возвращает v_end
359 Возвращает end
360 Операция — done: if (sign) { *result = -*result; }
364 Возвращает end
```

<a id="sym-278887"></a>

## grisu3_parse_hex_fp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_parse.h, строка 371 · function

```
const char * grisu3_parse_hex_fp(const char * buf,const char * end,int sign,double * result)
```

AST · строки 371–379

```
373 Операция — (void)buf
374 Операция — (void)end
375 Операция — (void)sign
376 Записывает в *result значение 0.0
378 Возвращает buf
```

<a id="sym-278888"></a>

## grisu3_parse_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_parse.h, строка 399 · function

```
const char * grisu3_parse_double(const char * buf,size_t len,double * result)
```

AST · строки 399–576

```
401 Объявляет — const char *mark, *k, *end;
402 Объявляет — int sign = 0, esign = 0;
403 Объявляет — uint64_t fraction = 0;
404 Объявляет — int exponent = 0;
405 Объявляет — int ee = 0;
406 Объявляет — int fraction_exp = 0;
407 Объявляет — int ulp_half_error = 0;
409 Записывает в *result значение 0.0
411 Записывает в end значение buf + len + 1
414 Если (len > GRISU3_NUM_MAX_LEN)
415   Записывает в end значение buf + GRISU3_NUM_MAX_LEN + 1
418 Если (buf == end)
419   Возвращает buf
421 Записывает в mark значение buf
422 Если (*buf == '-')
423   Операция — ++buf
424   Записывает в sign значение 1
425   Если (buf == end)
426     Возвращает 0
429 Если (*buf == '0')
430   Операция — ++buf
432   Если (buf != end && (*buf | 0x20) == 'x')
433     Записывает в k значение grisu3_parse_hex_fp(buf, end, sign, result)
434     Если (k == buf)
435       Возвращает mark
437     Возвращает k
440   Цикл с условием — while (buf != end && *buf == '0')
441     Операция — ++buf
443 Иначе
444   Если (*buf < '1' || *buf > '9')
449     Возвращает sign ? 0 : mark
451   Записывает в fraction значение (uint64_t)(*buf++ - '0')
453 Записывает в k значение buf
460 Цикл с условием — while (buf != end && *buf >= '0' && *buf <= '9')
461   Если (fraction >= UINT64_MAX / 10)
462     Обновляет fraction операцией += с *buf >= '5'
463     Записывает в ulp_half_error значение 1
464     Выходит из ближайшего цикла или switch — break;
466   Записывает в fraction значение fraction * 10 + (uint64_t)(*buf++ - '0')
468 Записывает в fraction_exp значение (int)(buf - k)
470 Цикл с условием — while (buf != end && *buf == '0')
471   Операция — ++exponent
472   Операция — ++buf
474 Если (buf != end && *buf >= '1' && *buf <= '9')
475   Записывает в ulp_half_error значение 1
476   Операция — ++exponent
477   Операция — ++buf
478   Цикл с условием — while (buf != end && *buf >= '0' && *buf <= '9')
479     Операция — ++exponent
480     Операция — ++buf
483 Если (buf != end && *buf == '.')
484   Операция — ++buf
485   Записывает в k значение buf
486   Если (*buf < '0' || *buf > '9')
488     Возвращает 0
490   Цикл с условием — while (buf != end && *buf >= '0' && *buf <= '9')
491     Если (fraction >= UINT64_MAX / 10)
492       Если (!ulp_half_error)
493         Обновляет fraction операцией += с *buf >= '5'
494         Записывает в ulp_half_error значение 1
496       Выходит из ближайшего цикла или switch — break;
498     Записывает в fraction значение fraction * 10 + (uint64_t)(*buf++ - '0')
499     Операция — --exponent
501   Обновляет fraction_exp операцией += с (int)(buf - k)
502   Цикл с условием — while (buf != end && *buf == '0')
503     Операция — ++exponent
504     Операция — ++buf
506   Если (buf != end && *buf >= '1' && *buf <= '9')
507     Записывает в ulp_half_error значение 1
508     Операция — ++buf
509     Цикл с условием — while (buf != end && *buf >= '0' && *buf <= '9')
510       Операция — ++buf
519 Обновляет exponent операцией += с fraction_exp
520 Если (buf != end && (*buf | 0x20) == 'e')
521   Если (end - buf < 2)
522     Возвращает 0
524   Операция — ++buf
525   Если (*buf == '+')
526     Операция — ++buf
527     Если (buf == end)
528       Возвращает 0
530   Иначе
530     Если (*buf == '-')
531       Записывает в esign значение 1
532       Операция — ++buf
533       Если (buf == end)
534         Возвращает 0
537   Если (*buf < '0' || *buf > '9')
538     Возвращает 0
540   Записывает в ee значение *buf++ - '0'
541   Цикл с условием — while (buf != end && *buf >= '0' && *buf <= '9')
547     Если (ee <= 0x7fff)
548       Записывает в ee значение ee * 10 + *buf - '0'
550     Операция — ++buf
553 Записывает в exponent значение exponent + (esign ? -ee : ee)
572 Если (buf == end)
573   Возвращает 0
575 Возвращает grisu3_encode_double(mark, buf, sign, fraction, exponent, fraction_exp, ulp_half_error, result)
```

<a id="sym-278889"></a>

## grisu3_round_weed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_print.h, строка 67 · function

```
int grisu3_round_weed(char * buffer,int len,uint64_t wp_W,uint64_t delta,uint64_t rest,uint64_t ten_kappa,uint64_t ulp)
```

AST · строки 67–82

```
69 Объявляет — uint64_t wp_Wup = wp_W - ulp;
70 Объявляет — uint64_t wp_Wdown = wp_W + ulp;
71 Цикл с условием — while(rest < wp_Wup && delta - rest >= ten_kappa && (rest + ten_kappa < wp_Wup || wp_Wup - rest >= rest + ten_kappa - wp_Wup))
74   Операция — --buffer[len-1]
75   Обновляет rest операцией += с ten_kappa
77 Если (rest < wp_Wdown && delta - rest >= ten_kappa && (rest + ten_kappa < wp_Wdown || wp_Wdown - rest > rest + ten_kappa - wp_Wdown))
79   Возвращает 0
81 Возвращает 2*ulp <= rest && rest <= delta - 4*ulp
```

<a id="sym-278890"></a>

## grisu3_digit_gen

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_print.h, строка 84 · function

```
int grisu3_digit_gen(grisu3_diy_fp_t low,grisu3_diy_fp_t w,grisu3_diy_fp_t high,char * buffer,int * length,int * kappa)
```

AST · строки 84–124

```
86 Объявляет — uint64_t unit = 1;
87 Объявляет — grisu3_diy_fp_t too_low = { low.f - unit, low.e };
88 Объявляет — grisu3_diy_fp_t too_high = { high.f + unit, high.e };
89 Объявляет — grisu3_diy_fp_t unsafe_interval = grisu3_diy_fp_minus(too_high, too_low);
90 Объявляет — grisu3_diy_fp_t one = { 1ULL << -w.e, w.e };
91 Объявляет — uint32_t p1 = (uint32_t)(too_high.f >> -one.e);
92 Объявляет — uint64_t p2 = too_high.f & (one.f - 1);
93 Объявляет — uint32_t div;
94 Записывает в *kappa значение grisu3_largest_pow10(p1, GRISU3_DIY_FP_FRACT_SIZE + one.e, &div)
95 Записывает в *length значение 0
97 Цикл с условием — while(*kappa > 0)
99   Объявляет — uint64_t rest;
100   Объявляет — char digit = (char)(p1 / div);
101   Записывает в buffer[*length] значение '0' + digit
102   Операция — ++*length
103   Обновляет p1 операцией %= с div
104   Операция — --*kappa
105   Записывает в rest значение ((uint64_t)p1 << -one.e) + p2
106   Если (rest < unsafe_interval.f)
106     Возвращает grisu3_round_weed(buffer, *length, grisu3_diy_fp_minus(too_high, w).f, unsafe_interval.f, rest, (uint64_t)div << -one.e, unit)
107   Обновляет div операцией /= с 10
110 Цикл — for(;;)
112   Объявляет — char digit;
113   Обновляет p2 операцией *= с 10
114   Обновляет unit операцией *= с 10
115   Обновляет unsafe_interval.f операцией *= с 10
117   Записывает в digit значение (char)(p2 >> -one.e)
118   Записывает в buffer[*length] значение '0' + digit
119   Операция — ++*length
120   Обновляет p2 операцией &= с one.f - 1
121   Операция — --*kappa
122   Если (p2 < unsafe_interval.f)
122     Возвращает grisu3_round_weed(buffer, *length, grisu3_diy_fp_minus(too_high, w).f * unit, unsafe_interval.f, p2, one.f, unit)
```

<a id="sym-278891"></a>

## grisu3

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_print.h, строка 126 · function

```
int grisu3(double v,char * buffer,int * length,int * d_exp)
```

AST · строки 126–153

```
128 Объявляет — int mk, kappa, success;
129 Объявляет — grisu3_diy_fp_t dfp = grisu3_cast_diy_fp_from_double(v);
130 Объявляет — grisu3_diy_fp_t w = grisu3_diy_fp_normalize(dfp);
133 Объявляет — grisu3_diy_fp_t t = { (dfp.f << 1) + 1, dfp.e - 1 };
134 Объявляет — grisu3_diy_fp_t b_plus = grisu3_diy_fp_normalize(t);
135 Объявляет — grisu3_diy_fp_t b_minus;
136 Объявляет — grisu3_diy_fp_t c_mk;
137 Объявляет — uint64_t u64 = grisu3_cast_uint64_from_double(v);
138 Вызывает assert(v > 0 && v <= 1.7976931348623157e308)
139 Если (!(u64 & GRISU3_D64_FRACT_MASK) && (u64 & GRISU3_D64_EXP_MASK) != 0)
139   Записывает в b_minus.f значение (dfp.f << 2) - 1
139   Записывает в b_minus.e значение dfp.e - 2
140 Иначе
140   Записывает в b_minus.f значение (dfp.f << 1) - 1
140   Записывает в b_minus.e значение dfp.e - 1
141 Записывает в b_minus.f значение b_minus.f << (b_minus.e - b_plus.e)
142 Записывает в b_minus.e значение b_plus.e
144 Записывает в mk значение grisu3_diy_fp_cached_pow(GRISU3_MIN_TARGET_EXP - GRISU3_DIY_FP_FRACT_SIZE - w.e, &c_mk)
146 Записывает в w значение grisu3_diy_fp_multiply(w, c_mk)
147 Записывает в b_minus значение grisu3_diy_fp_multiply(b_minus, c_mk)
148 Записывает в b_plus значение grisu3_diy_fp_multiply(b_plus, c_mk)
150 Записывает в success значение grisu3_digit_gen(b_minus, w, b_plus, buffer, length, &kappa)
151 Записывает в *d_exp значение kappa - mk
152 Возвращает success
```

<a id="sym-278892"></a>

## grisu3_i_to_str

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_print.h, строка 155 · function

```
int grisu3_i_to_str(int val,char * str)
```

AST · строки 155–182

```
157 Объявляет — int len, i;
158 Объявляет — char *s;
159 Объявляет — char *begin = str;
160 Если (val < 0)
160   Записывает в *str++ значение '-'
160   Записывает в val значение -val
161 Записывает в s значение str
163 Цикл — for(;;)
165   Объявляет — int ni = val / 10;
166   Объявляет — int digit = val - ni*10;
167   Записывает в *s++ значение (char)('0' + digit)
168   Если (ni == 0)
169     Выходит из ближайшего цикла или switch — break;
170   Записывает в val значение ni
172 Записывает в *s значение '\0'
173 Записывает в len значение (int)(s - str)
174 Цикл — for(i = 0; i < len/2; ++i)
176   Объявляет — char ch = str[i];
177   Записывает в str[i] значение str[len-1-i]
178   Записывает в str[len-1-i] значение ch
181 Возвращает (int)(s - begin)
```

<a id="sym-278893"></a>

## grisu3_print_nan

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_print.h, строка 184 · function

```
int grisu3_print_nan(uint64_t v,char * dst)
```

AST · строки 184–201

```
186 Объявляет — static char hexdigits[16] = "0123456789ABCDEF";
187 Объявляет — int i = 0;
189 Записывает в dst[0] значение 'N'
190 Записывает в dst[1] значение 'a'
191 Записывает в dst[2] значение 'N'
192 Записывает в dst[3] значение '('
193 Записывает в dst[20] значение ')'
194 Записывает в dst[21] значение '\0'
195 Обновляет dst операцией += с 4
196 Цикл — for (i = 15; i >= 0; --i)
197   Записывает в dst[i] значение hexdigits[v & 0x0F]
198   Обновляет v операцией >>= с 4
200 Возвращает 21
```

<a id="sym-278894"></a>

## grisu3_print_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/grisu3_print.h, строка 203 · function

```
int grisu3_print_double(double v,char * dst)
```

AST · строки 203–259

```
205 Объявляет — int d_exp, len, success, decimals, i;
206 Объявляет — uint64_t u64 = grisu3_cast_uint64_from_double(v);
207 Объявляет — char *s2 = dst;
208 Вызывает assert(dst)
211 Если ((u64 << 1) > 0xFFE0000000000000ULL)
211   Возвращает grisu3_print_nan(u64, dst)
213 Если ((u64 & GRISU3_D64_SIGN) != 0)
213   Записывает в *s2++ значение '-'
213   Записывает в v значение -v
213   Обновляет u64 операцией ^= с GRISU3_D64_SIGN
215 Если (!u64)
215   Записывает в *s2++ значение '0'
215   Записывает в *s2 значение '\0'
215   Возвращает (int)(s2 - dst)
217 Если (u64 == GRISU3_D64_EXP_MASK)
217   Записывает в *s2++ значение 'i'
217   Записывает в *s2++ значение 'n'
217   Записывает в *s2++ значение 'f'
217   Записывает в *s2 значение '\0'
217   Возвращает (int)(s2 - dst)
219 Записывает в success значение grisu3(v, s2, &len, &d_exp)
221 Если (!success)
221   Возвращает sprintf(s2, "%.17g", v) + (int)(s2 - dst)
228 Записывает в decimals значение GRISU3_MIN(-d_exp, GRISU3_MAX(1, len-1))
236 Если (d_exp < 0 && (len + d_exp) > -3 && len <= -d_exp)
239   Вызывает memmove(s2 + 2 - d_exp - len, s2, (size_t)len)
240   Записывает в s2[0] значение '0'
241   Записывает в s2[1] значение '.'
242   Цикл — for (i = 2; i < 2-d_exp-len; ++i)
242     Записывает в s2[i] значение '0'
243   Обновляет len операцией += с i
245 Иначе
245   Если (d_exp < 0 && len > 1)
247     Цикл — for(i = 0; i < decimals; ++i)
247       Записывает в s2[len-i] значение s2[len-i-1]
248     Записывает в s2[len++ - decimals] значение '.'
249     Обновляет d_exp операцией += с decimals
251     Если (d_exp != 0)
251       Записывает в s2[len++] значение 'e'
251       Обновляет len операцией += с grisu3_i_to_str(d_exp, s2+len)
254   Иначе
254     Если (d_exp < 0 || d_exp > 2)
254       Записывает в s2[len++] значение 'e'
254       Обновляет len операцией += с grisu3_i_to_str(d_exp, s2+len)
256     Иначе
256       Если (d_exp > 0)
256         Цикл с условием — while(d_exp-- > 0)
256           Записывает в s2[len++] значение '0'
257 Записывает в s2[len] значение '\0'
258 Возвращает (int)(s2+len-dst)
```

<a id="sym-278895"></a>

## base64_strerror

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 27 · prototype

```
const char * base64_strerror(int err)
```

[Разбор связанной реализации](symbols-0279.md#sym-278900)

<a id="sym-278896"></a>

## base64_encoded_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 51 · prototype

```
size_t base64_encoded_size(size_t len,int mode)
```

[Разбор связанной реализации](symbols-0279.md#sym-278901)

Комментарий исходника

```
Encoded size with or without padding.
```

<a id="sym-278897"></a>

## base64_decoded_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 58 · prototype

```
size_t base64_decoded_size(size_t len)
```

[Разбор связанной реализации](symbols-0279.md#sym-278902)

Комментарий исходника

```
Decoded size assuming no padding.
If `len` does include padding, the actual size may be less
when decoding, but never more.
```

<a id="sym-278898"></a>

## base64_encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 79 · prototype

```
int base64_encode(uint8_t * dst,const uint8_t * src,size_t * dst_len,size_t * src_len,int mode)
```

[Разбор связанной реализации](symbols-0279.md#sym-278903)

Комментарий исходника

```
`dst` must hold ceil(len * 4 / 3) bytes.
`src_len` points to length of source and is updated with length of
parse on both success and failure. If `dst_len` is not null
it is used to store resulting output lengt withh length of decoded
output on both success and failure.
If `hyphen` is non-zero a hyphen is encoded every `hyphen` output bytes.
`mode` selects encoding alphabet defaulting to Crockfords base64.
Returns 0 on success.

A terminal space can be added with `dst[dst_len++] = ' '` after the
encode call. All non-alphabet can be used as terminators except the
padding character '='. The following characters will work as
terminator for all modes: { '\0', '\n', ' ', '\t' }. A terminator is
optional when the source length is given to the decoder. Note that
crockford also reserves a few extra characters for checksum but the
checksum must be separate from the main buffer and is not supported
by this library.
```

<a id="sym-278899"></a>

## base64_decode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 99 · prototype

```
int base64_decode(uint8_t * dst,const uint8_t * src,size_t * dst_len,size_t * src_len,int mode)
```

[Разбор связанной реализации](symbols-0279.md#sym-278904)

Комментарий исходника

```
Decodes according to mode while ignoring encoding modifiers.
`src_len` and `dst_len` are optional pointers. If `src_len` is set it
must contain the length of the input, otherwise the input must be
terminated with a non-alphabet character or valid padding (a single
padding character is accepted) - if the src_len output is needed but
not the input due to guaranteed termination, then set it to
(size_t)-1. `dst_len` must contain length of output buffer if present
and parse will fail with BASE64_EMORE after decoding a block multiple
if dst_len is exhausted - the parse can thus be resumed after
draining destination. `src_len` and `dst_len` are updated with parsed
and decoded length, when present, on both success and failure.
Returns 0 on success. Invalid characters are not considered errors -
they simply terminate the parse, however, if the termination is not
at a block multiple or a valid partial block length then BASE64_ETAIL
without output holding the last full block, if any. BASE64_ETAIL is also
returned if the a valid length holds non-zero unused tail bits.
```

<a id="sym-278900"></a>

## base64_strerror

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 101 · function

```
const char * base64_strerror(int err)
```

AST · строки 101–112

```
103 Выбор ветви — switch (err)
104   Ветка BASE64_EOK
104     Возвращает "ok"
105   Ветка BASE64_EARGS
105     Возвращает "invalid argument"
106   Ветка BASE64_EMODE
106     Возвращает "invalid mode"
107   Ветка BASE64_EMORE
107     Возвращает "destination full"
108   Ветка BASE64_ETAIL
108     Возвращает "invalid tail length"
109   Ветка BASE64_EDIRTY
109     Возвращает "invalid tail content"
110   Ветка default
110     Возвращает "unknown error"
```

<a id="sym-278901"></a>

## base64_encoded_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 114 · function

```
size_t base64_encoded_size(size_t len,int mode)
```

AST · строки 114–133

```
116 Объявляет — size_t k = len % 3;
117 Объявляет — size_t n = (len * 4 / 3 + 3) & ~(size_t)3;
118 Объявляет — int pad = mode & base64_enc_modifier_padding;
120 Если (!pad)
121   Выбор ветви — switch (k)
122     Ветка 2
123       Обновляет n операцией -= с 1
124       Выходит из ближайшего цикла или switch — break;
125     Ветка 1
126       Обновляет n операцией -= с 2
127       Выходит из ближайшего цикла или switch — break;
128     Ветка default
129       Выходит из ближайшего цикла или switch — break;
132 Возвращает n
```

<a id="sym-278902"></a>

## base64_decoded_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 135 · function

```
size_t base64_decoded_size(size_t len)
```

AST · строки 135–150

```
137 Объявляет — size_t k = len % 4;
138 Объявляет — size_t n = len / 4 * 3;
140 Выбор ветви — switch (k)
141   Ветка 3
142     Возвращает n + 2
143   Ветка 2
144     Возвращает n + 1
145   Ветка 1
146   Ветка 0
147   Ветка default
148     Возвращает n
```

<a id="sym-278903"></a>

## base64_encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 152 · function

```
int base64_encode(uint8_t * dst,const uint8_t * src,size_t * dst_len,size_t * src_len,int mode)
```

AST · строки 152–228

```
154 Объявляет — const uint8_t *rfc4648_alphabet = (const uint8_t *) "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
156 Объявляет — const uint8_t *url_alphabet = (const uint8_t *) "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
159 Объявляет — const uint8_t *T;
160 Объявляет — uint8_t *dst_base = dst;
161 Объявляет — int pad = mode & base64_enc_modifier_padding;
162 Объявляет — size_t len = 0;
163 Объявляет — int ret = BASE64_EMODE;
165 Если (!src_len)
166   Записывает в ret значение BASE64_EARGS
167   Переходит к метке — goto done;
169 Записывает в len значение *src_len
170 Записывает в mode значение mode & ~base64_modifier_mask
171 Выбор ветви — switch (mode)
172   Ветка base64_mode_rfc4648
173     Записывает в T значение rfc4648_alphabet
174     Выходит из ближайшего цикла или switch — break;
175   Ветка base64_mode_url
176     Записывает в T значение url_alphabet
177     Выходит из ближайшего цикла или switch — break;
178   Ветка default
180     Переходит к метке — goto done;
183 Записывает в ret значение BASE64_EOK
186 Цикл с условием — while (len >= 3)
187   Записывает в dst[0] значение T[((src[0] >> 2))]
188   Записывает в dst[1] значение T[((src[0] << 4) & 0x30) | (src[1] >> 4)]
189   Записывает в dst[2] значение T[((src[1] << 2) & 0x3c) | (src[2] >> 6)]
190   Записывает в dst[3] значение T[((src[2] & 0x3f))]
191   Обновляет len операцией -= с 3
192   Обновляет dst операцией += с 4
193   Обновляет src операцией += с 3
196 Выбор ветви — switch(len)
197   Ветка 2
198     Записывает в dst[0] значение T[((src[0] >> 2))]
199     Записывает в dst[1] значение T[((src[0] << 4) & 0x30) | (src[1] >> 4)]
200     Записывает в dst[2] значение T[((src[1] << 2) & 0x3c)]
201     Обновляет dst операцией += с 3
202     Если (pad)
203       Записывает в *dst++ значение '='
205     Выходит из ближайшего цикла или switch — break;
206   Ветка 1
207     Записывает в dst[0] значение T[((src[0] >> 2))]
208     Записывает в dst[1] значение T[((src[0] << 4) & 0x30)]
209     Обновляет dst операцией += с 2
210     Если (pad)
211       Записывает в *dst++ значение '='
212       Записывает в *dst++ значение '='
214     Выходит из ближайшего цикла или switch — break;
215   Ветка default
216     Записывает в pad значение 0
217     Выходит из ближайшего цикла или switch — break;
219 Записывает в len значение 0
220 Операция — done: if (dst_len) { *dst_len = (size_t)(dst - dst_base); }
224 Если (src_len)
225   Обновляет *src_len операцией -= с len
227 Возвращает ret
```

<a id="sym-278904"></a>

## base64_decode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pbase64.h, строка 230 · function

```
int base64_decode(uint8_t * dst,const uint8_t * src,size_t * dst_len,size_t * src_len,int mode)
```

AST · строки 230–442

```
232 Объявляет — static const uint8_t cinvalid = 64;
233 Объявляет — static const uint8_t cignore = 65;
234 Объявляет — static const uint8_t cpadding = 66;
250 Объявляет — static const uint8_t base64rfc4648_decode[256] = { 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 62, 64, 64, 64, 63, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 64, 64, 64, 66, 64, 64, 64, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 64, 64, 64, 64, 64, 64, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64 };
269 Объявляет — static const uint8_t base64url_decode[256] = { 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 62, 64, 64, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 64, 64, 64, 66, 64, 64, 64, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 64, 64, 64, 64, 63, 64, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64 };
288 Объявляет — static const uint8_t base64rfc4648_decode_skipspace[256] = { 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 65, 64, 64, 65, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 65, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 62, 64, 64, 64, 63, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 64, 64, 64, 66, 64, 64, 64, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 64, 64, 64, 64, 64, 64, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64 };
307 Объявляет — static const uint8_t base64url_decode_skipspace[256] = { 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 65, 64, 64, 65, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 65, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 62, 64, 64, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 64, 64, 64, 66, 64, 64, 64, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 64, 64, 64, 64, 63, 64, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64 };
326 Объявляет — int ret = BASE64_EOK;
327 Объявляет — size_t i, k;
328 Объявляет — uint8_t hold[4];
329 Объявляет — uint8_t *dst_base = dst;
330 Объявляет — size_t limit = (size_t)-1;
331 Объявляет — size_t len = (size_t)-1, mark;
332 Объявляет — const uint8_t *T = base64rfc4648_decode;
333 Объявляет — int skipspace = mode & base64_dec_modifier_skipspace;
335 Если (src_len)
336   Записывает в len значение *src_len
338 Записывает в mark значение len
339 Записывает в mode значение mode & ~base64_modifier_mask
340 Выбор ветви — switch (mode)
341   Ветка base64_mode_rfc4648
342     Записывает в T значение skipspace ? base64rfc4648_decode_skipspace : base64rfc4648_decode
343     Выходит из ближайшего цикла или switch — break;
344   Ветка base64_mode_url
345     Записывает в T значение skipspace ? base64url_decode_skipspace : base64url_decode
346     Выходит из ближайшего цикла или switch — break;
347   Ветка default
348     Записывает в ret значение BASE64_EMODE
349     Переходит к метке — goto done;
352 Если (dst_len && *dst_len > 0)
353   Записывает в limit значение *dst_len
355 Цикл с условием — while(limit > 0)
356   Цикл — for (i = 0; i < 4; ++i)
357     Если (len == i)
358       Записывает в k значение i
359       Обновляет len операцией -= с i
360       Переходит к метке — goto tail;
362     Если ((hold[i] = T[src[i]]) >= cinvalid)
363       Если (hold[i] == cignore)
364         Операция — ++src
365         Операция — --len
366         Операция — --i
367         Переходит к следующей итерации — continue;
369       Записывает в k значение i
371       Если (hold[i] == cpadding)
372         Операция — ++i
373         Цикл с условием — while (i < len && i < 8)
374           Если (T[src[i]] != cpadding && T[src[i]] != cignore)
375             Выходит из ближайшего цикла или switch — break;
377           Операция — ++i
380       Обновляет len операцией -= с i
381       Переходит к метке — goto tail;
384   Если (limit < 3)
385     Переходит к метке — goto more;
387   Записывает в dst[0] значение (uint8_t)((hold[0] << 2) | (hold[1] >> 4))
388   Записывает в dst[1] значение (uint8_t)((hold[1] << 4) | (hold[2] >> 2))
389   Записывает в dst[2] значение (uint8_t)((hold[2] << 6) | (hold[3]))
390   Обновляет dst операцией += с 3
391   Обновляет src операцией += с 4
392   Обновляет limit операцией -= с 3
393   Обновляет len операцией -= с 4
394   Записывает в mark значение len
396 Операция — done: if (dst_len) { *dst_len = (size_t)(dst - dst_base); }
400 Если (src_len)
401   Обновляет *src_len операцией -= с mark
403 Возвращает ret
405 Операция — tail: switch (k) { case 0: break; case 2: if ((hold[1] << 4) & 0xff) { goto dirty; } if (limit < 1) { goto more; } dst[0] = (uint8_t)((hold[0] << 2) | (hold[1] >> 4)); dst += 1; break; case 3: if ((hold[2] << 6) & 0xff) { goto dirty; } if (limit < 2) { goto more; } dst[0] = (uint8_t)((hold[0] << 2) | (hold[1] >> 4)); dst[1] = (uint8_t)((hold[1] << 4) | (hold[2] >> 2)); dst += 2; break; default: ret = BASE64_ETAIL; goto done; }
434 Записывает в mark значение len
435 Переходит к метке — goto done;
436 Операция — dirty: ret = BASE64_EDIRTY;
438 Переходит к метке — goto done;
439 Операция — more: ret = BASE64_EMORE;
441 Переходит к метке — goto done;
```

<a id="sym-278905"></a>

## _portable_msvc_headless_report_hook

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pcrt.h, строка 27 · function

```
int _portable_msvc_headless_report_hook(int reportType,char * message,int * returnValue)
```

AST · строки 27–33

```
29 Вызывает fprintf(stderr, "CRT[%d]: %s\n", reportType, message)
30 Записывает в *returnValue значение 1
31 Вызывает exit(1)
32 Возвращает 1
```

<a id="sym-278906"></a>

## mem_copy_word

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pmemaccess.h, строка 146 · function

```
void mem_copy_word(void * restrict dest,const void * restrict src,int len)
```

AST · строки 146–151

```
148 Объявляет — char *d = (char *)dest;
149 Объявляет — const char *s = (const char *)src;
150 Цикл с условием — while(len--)
150   Записывает в *d++ значение *s++
```

<a id="sym-278907"></a>

## mem_read_16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pmemaccess.h, строка 199 · function

```
uint16_t mem_read_16(const void * p)
```

AST · строки 199–199

```
199 Объявляет — uint16_t v;
199 Вызывает mem_copy_word_(&v, p, 2)
199 Возвращает v
```

<a id="sym-278908"></a>

## mem_read_32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pmemaccess.h, строка 200 · function

```
uint32_t mem_read_32(const void * p)
```

AST · строки 200–200

```
200 Объявляет — uint32_t v;
200 Вызывает mem_copy_word_(&v, p, 4)
200 Возвращает v
```

<a id="sym-278909"></a>

## mem_read_64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pmemaccess.h, строка 201 · function

```
uint64_t mem_read_64(const void * p)
```

AST · строки 201–201

```
201 Объявляет — uint64_t v;
201 Вызывает mem_copy_word_(&v, p, 8)
201 Возвращает v
```

<a id="sym-278910"></a>

## mem_read_float_32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pmemaccess.h, строка 207 · function

```
float mem_read_float_32(const void * p)
```

AST · строки 207–207

```
207 Объявляет — float v;
207 Вызывает mem_copy_word_(&v, p, 4)
207 Возвращает v
```

<a id="sym-278911"></a>

## mem_read_float_64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pmemaccess.h, строка 208 · function

```
double mem_read_float_64(const void * p)
```

AST · строки 208–208

```
208 Объявляет — double v;
208 Вызывает mem_copy_word_(&v, p, 8)
208 Возвращает v
```

<a id="sym-278912"></a>

## mem_read_128

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pmemaccess.h, строка 215 · function

```
uint128_t mem_read_128(const void * p)
```

AST · строки 215–215

```
215 Объявляет — uint128_t v;
215 Вызывает mem_copy_word_(&v, p, 16)
215 Возвращает v
```

<a id="sym-278913"></a>

## parse_double_is_range_error

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 96 · function

```
int parse_double_is_range_error(double x)
```

AST · строки 96–99

```
98 Возвращает parse_double_isinf(x) ? (x < 0.0 ? -1 : 1) : 0
```

<a id="sym-278914"></a>

## parse_float_is_range_error

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 101 · function

```
int parse_float_is_range_error(float x)
```

AST · строки 101–104

```
103 Возвращает parse_float_isinf(x) ? (x < 0.0f ? -1 : 1) : 0
```

<a id="sym-278915"></a>

## parse_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 115 · function

```
const char * parse_double(const char * buf,size_t len,double * result)
```

Возвращает результат grisu3_parse_double с аргументами buf, len, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает grisu3_parse_double(buf, len, result)
```

<a id="sym-278916"></a>

## parse_double

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 121 · function

```
const char * parse_double(const char * buf,size_t len,double * result)
```

AST · строки 121–128

```
123 Объявляет — char *end;
125 Операция — (void)len
126 Записывает в *result значение strtod(buf, &end)
127 Возвращает end
```

<a id="sym-278917"></a>

## parse_float

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 131 · function

```
const char * parse_float(const char * buf,size_t len,float * result)
```

AST · строки 131–145

```
133 Объявляет — const char *end;
134 Объявляет — double v;
135 Объявляет — union { uint32_t u32; float f32; } inf;
136 Записывает в inf.u32 значение 0x7f800000
138 Записывает в end значение parse_double(buf, len, &v)
139 Записывает в *result значение (float)v
140 Если (parse_float_isinf(*result))
141   Записывает в *result значение v < 0 ? -inf.f32 : inf.f32
142   Возвращает buf
144 Возвращает end
```

<a id="sym-278918"></a>

## parse_double_compare

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 150 · function

```
int64_t parse_double_compare(const double x,const double y)
```

AST · строки 150–161

```
152 Объявляет — int64_t i64x, i64y;
154 Если (x == y)
154   Возвращает 0
155 Если (parse_double_isnan(x))
155   Возвращает INT64_MAX
156 Если (parse_double_isnan(y))
156   Возвращает INT64_MAX
157 Вызывает memcpy(&i64x, &x, sizeof(i64x))
158 Вызывает memcpy(&i64y, &y, sizeof(i64y))
159 Если ((i64x < 0) != (i64y < 0))
159   Возвращает INT64_MAX
160 Возвращает i64x - i64y
```

<a id="sym-278919"></a>

## parse_float_compare

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 164 · function

```
int32_t parse_float_compare(const float x,const float y)
```

AST · строки 164–175

```
166 Объявляет — int32_t i32x, i32y;
168 Если (x == y)
168   Возвращает 0
169 Если (parse_float_isnan(x))
169   Возвращает INT32_MAX
170 Если (parse_float_isnan(y))
170   Возвращает INT32_MAX
171 Вызывает memcpy(&i32x, &x, sizeof(i32x))
172 Вызывает memcpy(&i32y, &y, sizeof(i32y))
173 Если ((i32x < 0) != (i32y < 0))
173   Возвращает INT32_MAX
174 Возвращает i32x - i32y
```

<a id="sym-278920"></a>

## parse_double_dist

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 182 · function

```
int64_t parse_double_dist(const double x,const double y)
```

AST · строки 182–191

```
184 Объявляет — uint64_t m64;
185 Объявляет — int64_t i64;
187 Записывает в i64 значение parse_double_compare(x, y)
189 Записывает в m64 значение (uint64_t)-(i64 < 0)
190 Возвращает (int64_t)(((uint64_t)i64 + m64) ^ m64)
```

<a id="sym-278921"></a>

## parse_float_dist

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 194 · function

```
int32_t parse_float_dist(const float x,const float y)
```

AST · строки 194–203

```
196 Объявляет — uint32_t m32;
197 Объявляет — int32_t i32;
199 Записывает в i32 значение parse_float_compare(x, y)
201 Записывает в m32 значение (uint32_t)-(i32 < 0)
202 Возвращает (int32_t)(((uint32_t)i32 + m32) ^ m32)
```

<a id="sym-278922"></a>

## parse_double_is_equal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 209 · function

```
int parse_double_is_equal(const double x,const double y)
```

AST · строки 209–212

```
211 Возвращает parse_double_dist(x, y) >> 1 == 0
```

<a id="sym-278923"></a>

## parse_float_is_equal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparsefp.h, строка 215 · function

```
int parse_float_is_equal(const float x,const float y)
```

AST · строки 215–218

```
217 Возвращает parse_float_dist(x, y) >> 1 == 0
```

<a id="sym-278924"></a>

## parse_integer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparseint.h, строка 77 · function

```
const char * parse_integer(const char * buf,size_t len,uint64_t * value,int * status)
```

AST · строки 77–120

```
79 Объявляет — uint64_t x0, x = 0;
80 Объявляет — const char *k, *end = buf + len;
81 Объявляет — int sign, status_;
83 Если (!status)
84   Записывает в status значение &status_
86 Если (buf == end)
87   Записывает в *status значение PARSE_INTEGER_END
88   Возвращает buf
90 Записывает в k значение buf
91 Записывает в sign значение *buf == '-'
92 Обновляет buf операцией += с sign
93 Цикл с условием — while (buf != end && *buf >= '0' && *buf <= '9')
94   Записывает в x0 значение x
95   Записывает в x значение x * 10 + (uint64_t)(*buf - '0')
96   Если (x0 > x)
97     Записывает в *status значение sign ? PARSE_INTEGER_UNDERFLOW : PARSE_INTEGER_OVERFLOW
98     Возвращает 0
100   Операция — ++buf
102 Если (buf == k)
104   Записывает в *status значение PARSE_INTEGER_UNMATCHED
105   Возвращает buf
107 Если (buf == k + sign)
108   Записывает в *status значение PARSE_INTEGER_INVALID
109   Возвращает 0
111 Если (buf != end)
112   Выбор ветви — switch (*buf)
113     Ветка 'e'
113     Ветка 'E'
113     Ветка '.'
113     Ветка 'p'
113     Ветка 'P'
114       Записывает в *status значение PARSE_INTEGER_INVALID
115       Возвращает 0
117 Записывает в *value значение x
118 Записывает в *status значение sign
119 Возвращает buf
```

<a id="sym-278925"></a>

## parse_hex_integer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparseint.h, строка 126 · function

```
const char * parse_hex_integer(const char * buf,size_t len,uint64_t * value,int * status)
```

AST · строки 126–201

```
128 Объявляет — uint64_t x = 0;
129 Объявляет — const char *k, *k2, *end = buf + len;
130 Объявляет — int sign, status_;
131 Объявляет — unsigned char c;
133 Если (!status)
134   Записывает в status значение &status_
136 Если (buf == end)
137   Записывает в *status значение PARSE_INTEGER_END
138   Возвращает buf
140 Записывает в sign значение *buf == '-'
141 Обновляет buf операцией += с sign
142 Если (end - buf < 2 || buf[0] != '0' || (buf[1] | 0x20) != 'x')
143   Записывает в *status значение PARSE_INTEGER_UNMATCHED
144   Возвращает buf - sign
146 Обновляет buf операцией += с 2
147 Записывает в k значение buf
148 Записывает в k2 значение end
149 Если (end - buf > 16)
150   Записывает в k2 значение buf + 16
152 Цикл с условием — while (buf != k2)
153   Записывает в c значение (unsigned char)*buf
154   Если (c >= '0' && c <= '9')
155     Записывает в x значение x * 16 + c - '0'
156   Иначе
158     Обновляет c операцией |= с 0x20
159     Если (c >= 'a' && c <= 'f')
160       Записывает в x значение x * 16 + c - 'a' + 10
161     Иначе
162       Выходит из ближайшего цикла или switch — break;
165   Операция — ++buf
167 Если (buf == k)
168   Если (sign)
169     Записывает в *status значение PARSE_INTEGER_INVALID
170     Возвращает 0
171   Иначе
173     Записывает в *status значение PARSE_INTEGER_UNMATCHED
174     Возвращает buf
177 Если (buf == end)
178   Переходит к метке — goto done;
180 Записывает в c значение (unsigned char)*buf
181 Если (buf == k2)
182   Если (c >= '0' && c <= '9')
183     Записывает в *status значение sign ? PARSE_INTEGER_UNDERFLOW : PARSE_INTEGER_OVERFLOW
184     Возвращает 0
186   Обновляет c операцией |= с 0x20
187   Если (c >= 'a' && c <= 'f')
188     Записывает в *status значение sign ? PARSE_INTEGER_UNDERFLOW : PARSE_INTEGER_OVERFLOW
189     Возвращает 0
192 Выбор ветви — switch (c)
193   Ветка '.'
193   Ветка 'p'
193   Ветка 'P'
194     Записывает в *status значение PARSE_INTEGER_INVALID
195     Возвращает 0
197 Операция — done: *value = x;
199 Записывает в *status значение sign
200 Возвращает buf
```

<a id="sym-278926"></a>

## parse_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparseint.h, строка 322 · function

```
const char * parse_uint64(const char * buf,size_t len,uint64_t * value,int * status)
```

AST · строки 322–330

```
324 Записывает в buf значение parse_integer(buf, len, value, status)
325 Если (*status == PARSE_INTEGER_SIGNED)
326   Записывает в *status значение PARSE_INTEGER_UNDERFLOW
327   Возвращает 0
329 Возвращает buf
```

<a id="sym-278927"></a>

## parse_hex_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pparseint.h, строка 332 · function

```
const char * parse_hex_uint64(const char * buf,size_t len,uint64_t * value,int * status)
```

AST · строки 332–340

```
334 Записывает в buf значение parse_hex_integer(buf, len, value, status)
335 Если (*status == PARSE_INTEGER_SIGNED)
336   Записывает в *status значение PARSE_INTEGER_UNDERFLOW
337   Возвращает 0
339 Возвращает buf
```

<a id="sym-278928"></a>

## print_bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 83 · prototype

```
int print_bool(int n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278941)

<a id="sym-278929"></a>

## print_uint8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 85 · prototype

```
int print_uint8(uint8_t n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278942)

<a id="sym-278930"></a>

## print_uint16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 86 · prototype

```
int print_uint16(uint16_t n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278943)

<a id="sym-278931"></a>

## print_uint32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 87 · prototype

```
int print_uint32(uint32_t n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278944)

<a id="sym-278932"></a>

## print_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 88 · prototype

```
int print_uint64(uint64_t n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278945)

<a id="sym-278933"></a>

## print_int8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 89 · prototype

```
int print_int8(int8_t n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278946)

<a id="sym-278934"></a>

## print_int16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 90 · prototype

```
int print_int16(int16_t n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278947)

<a id="sym-278935"></a>

## print_int32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 91 · prototype

```
int print_int32(int32_t n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278948)

<a id="sym-278936"></a>

## print_int64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 92 · prototype

```
int print_int64(int64_t n,char * p)
```

[Разбор связанной реализации](symbols-0279.md#sym-278949)

<a id="sym-278937"></a>

## print_ulong

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 99 · prototype

```
int print_ulong(unsigned long n,char * p)
```

Комментарий исходника

```
Uses slightly slower, but more compact alogrithm
that is not hardcoded to implementation size.
Other types may be defined using macros below.
```

<a id="sym-278938"></a>

## print_uint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 100 · prototype

```
int print_uint(unsigned int n,char * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-278939"></a>

## print_int

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 101 · prototype

```
int print_int(int n,char * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-278940"></a>

## print_long

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 102 · prototype

```
int print_long(long n,char * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-278941"></a>

## print_bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 134 · function

```
int print_bool(int n,char * buf)
```

AST · строки 134–143

```
136 Если (n)
137   Вызывает memcpy(buf, "true\0", 5)
138   Возвращает 4
139 Иначе
140   Вызывает memcpy(buf, "false\0", 6)
141   Возвращает 5
```

<a id="sym-278942"></a>

## print_uint8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 145 · function

```
int print_uint8(uint8_t n,char * p)
```

AST · строки 145–165

```
147 Объявляет — const char *dp;
149 Если (n >= 100)
150   Обновляет p операцией += с 3
151   Записывает в *p значение '\0'
152   Вызывает __print_stage()
153   Записывает в p[-1] значение (char)n + '0'
154   Возвращает 3
156 Если (n >= 10)
157   Обновляет p операцией += с 2
158   Записывает в *p значение '\0'
159   Вызывает __print_stage()
160   Возвращает 2
162 Записывает в p[1] значение '\0'
163 Записывает в p[0] значение (char)n + '0'
164 Возвращает 1
```

<a id="sym-278943"></a>

## print_uint16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 167 · function

```
int print_uint16(uint16_t n,char * p)
```

AST · строки 167–210

```
169 Объявляет — int k = 0;
170 Объявляет — const char *dp;
172 Если (n >= 1000)
173   Если (n >= 10000)
174     Записывает в k значение 5
175   Иначе
176     Записывает в k значение 4
178 Иначе
179   Если (n >= 100)
180     Записывает в k значение 3
181   Иначе
181     Если (n >= 10)
182       Записывает в k значение 2
183     Иначе
184       Записывает в k значение 1
187 Обновляет p операцией += с k
188 Записывает в *p значение '\0'
189 Если (k & 1)
190   Выбор ветви — switch (k)
191     Ветка 5
192       Вызывает __print_stage()
193       Вызывает pattribute(fallthrough)
194     Ветка 3
195       Вызывает __print_stage()
196       Вызывает pattribute(fallthrough)
197     Ветка 1
198       Записывает в p[-1] значение (char)n + '0'
200 Иначе
201   Выбор ветви — switch (k)
202     Ветка 4
203       Вызывает __print_stage()
204       Вызывает pattribute(fallthrough)
205     Ветка 2
206       Вызывает __print_stage()
209 Возвращает k
```

<a id="sym-278944"></a>

## print_uint32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 212 · function

```
int print_uint32(uint32_t n,char * p)
```

AST · строки 212–288

```
214 Объявляет — int k = 0;
215 Объявляет — const char *dp;
217 Если (n >= 10000UL)
218   Если (n >= 10000000UL)
219     Если (n >= 1000000000UL)
220       Записывает в k значение 10
221     Иначе
221       Если (n >= 100000000UL)
222         Записывает в k значение 9
223       Иначе
224         Записывает в k значение 8
226   Иначе
227     Если (n >= 1000000UL)
228       Записывает в k значение 7
229     Иначе
229       Если (n >= 100000UL)
230         Записывает в k значение 6
231       Иначе
232         Записывает в k значение 5
235 Иначе
236   Если (n >= 100UL)
237     Если (n >= 1000UL)
238       Записывает в k значение 4
239     Иначе
240       Записывает в k значение 3
242   Иначе
243     Если (n >= 10UL)
244       Записывает в k значение 2
245     Иначе
246       Записывает в k значение 1UL
250 Обновляет p операцией += с k
251 Записывает в *p значение '\0'
252 Если (k & 1)
253   Выбор ветви — switch (k)
254     Ветка 9
255       Вызывает __print_stage()
256       Вызывает pattribute(fallthrough)
257     Ветка 7
258       Вызывает __print_stage()
259       Вызывает pattribute(fallthrough)
260     Ветка 5
261       Вызывает __print_stage()
262       Вызывает pattribute(fallthrough)
263     Ветка 3
264       Вызывает __print_stage()
265       Вызывает pattribute(fallthrough)
266     Ветка 1
267       Записывает в p[-1] значение (char)n + '0'
269 Иначе
270   Выбор ветви — switch (k)
271     Ветка 10
272       Вызывает __print_stage()
273       Вызывает pattribute(fallthrough)
274     Ветка 8
275       Вызывает __print_stage()
276       Вызывает pattribute(fallthrough)
277     Ветка 6
278       Вызывает __print_stage()
279       Вызывает pattribute(fallthrough)
280     Ветка 4
281       Вызывает __print_stage()
282       Вызывает pattribute(fallthrough)
283     Ветка 2
284       Вызывает __print_stage()
287 Возвращает k
```

<a id="sym-278945"></a>

## print_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 290 · function

```
int print_uint64(uint64_t n,char * p)
```

AST с фрагментами · строки 290–380

```
292 Объявляет — int k = 0;
293 Объявляет — const char *dp;
294 Объявляет — const uint64_t x = 1000000000ULL;
296 Если (n < x)
297   Возвращает print_uint32((uint32_t)n, p)
299 Если (n >= 10000ULL * x)
300   Если (n >= 10000000ULL * x)
301     Если (n >= 1000000000ULL * x)
302       Если (n >= 10000000000ULL * x)
303         Записывает в k значение 11 + 9
304       Иначе
305         Записывает в k значение 10 + 9
307     Иначе
307       Если (n >= 100000000ULL * x)
308         Записывает в k значение 9 + 9
309       Иначе
310         Записывает в k значение 8 + 9
312   Иначе
313     Если (n >= 1000000ULL * x)
314       Записывает в k значение 7 + 9
315     Иначе
315       Если (n >= 100000ULL * x)
316         Записывает в k значение 6 + 9
317       Иначе
318         Записывает в k значение 5 + 9
321 Иначе
322   Если (n >= 100ULL * x)
323     Если (n >= 1000ULL * x)
324       Записывает в k значение 4 + 9
325     Иначе
326       Записывает в k значение 3 + 9
328   Иначе
329     Если (n >= 10ULL * x)
330       Записывает в k значение 2 + 9
331     Иначе
332       Записывает в k значение 1 + 9
336 Обновляет p операцией += с k
337 Записывает в *p значение '\0'
338 Если (k & 1)
339   Выбор ветви — switch (k)
340     Ветка 19
341       Вызывает __print_stage()
342       Вызывает pattribute(fallthrough)
343     Ветка 17
344       Вызывает __print_stage()
345       Вызывает pattribute(fallthrough)
346     Ветка 15
347       Вызывает __print_stage()
348       Вызывает pattribute(fallthrough)
349     Ветка 13
350       Вызывает __print_stage()
351       Вызывает pattribute(fallthrough)
352     Ветка 11
353       Вызывает __print_stage()
354       Вызывает __print_short_stage()
356 Иначе
357   Выбор ветви — switch (k)
358     Ветка 20
359       Вызывает __print_stage()
360       Вызывает pattribute(fallthrough)
361     Ветка 18
362       Вызывает __print_stage()
363       Вызывает pattribute(fallthrough)
364     Ветка 16
365       Вызывает __print_stage()
366       Вызывает pattribute(fallthrough)
367     Ветка 14
368       Вызывает __print_stage()
369       Вызывает pattribute(fallthrough)
370     Ветка 12
371       Вызывает __print_stage()
372       Вызывает pattribute(fallthrough)
373     Ветка 10
374       Вызывает __print_stage()
377 Вызывает __print_long_stage()
378 Вызывает __print_long_stage()
379 Возвращает k
```

<a id="sym-278946"></a>

## print_int8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 382 · function

```
int print_int8(int8_t n,char * p)
```

AST · строки 382–391

```
384 Объявляет — int sign;
386 Если ((sign = n < 0))
387   Записывает в *p++ значение '-'
388   Записывает в n значение -n
390 Возвращает print_uint8((uint8_t)n, p) + sign
```

<a id="sym-278947"></a>

## print_int16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 393 · function

```
int print_int16(int16_t n,char * p)
```

AST · строки 393–402

```
395 Объявляет — int sign;
397 Если ((sign = n < 0))
398   Записывает в *p++ значение '-'
399   Записывает в n значение -n
401 Возвращает print_uint16((uint16_t)n, p) + sign
```

<a id="sym-278948"></a>

## print_int32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 404 · function

```
int print_int32(int32_t n,char * p)
```

AST · строки 404–413

```
406 Объявляет — int sign;
408 Если ((sign = n < 0))
409   Записывает в *p++ значение '-'
410   Записывает в n значение -n
412 Возвращает print_uint32((uint32_t)n, p) + sign
```

<a id="sym-278949"></a>

## print_int64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 415 · function

```
int print_int64(int64_t n,char * p)
```

AST · строки 415–424

```
417 Объявляет — int sign;
419 Если ((sign = n < 0))
420   Записывает в *p++ значение '-'
421   Записывает в n значение -n
423 Возвращает print_uint64((uint64_t)n, p) + sign
```

<a id="sym-278950"></a>

## __define_print_int_simple

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 465 · function

```
__define_print_int_simple(print_int,print_uint,int,unsigned int)
```

Границы Ctags · строки 465–484

```
470 Объявляет — int64_t count = 10000000;
471 Ветка препроцессора — #if 0
472   Объявляет — int64_t base = 0;
473   Объявляет — int64_t base = 10000000000000000;
474   Объявляет — int64_t base = 1000000000;
476 Объявляет — int64_t base = INT64_MIN - count/2;
477 Объявляет — char buf[100];
478 Объявляет — int i, k = 0, n = 0;
479 Цикл — for (i = 0; i < count; i++)
480   Записывает в k значение print_int64(i + base, buf)
481   Обновляет n операцией += с buf[0] + buf[k - 1]
483 Возвращает n
```

<a id="sym-278951"></a>

## main

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pprintint.h, строка 493 · function

```
int main()
```

AST файла с фрагментами · строки 493–619

```
495 Объявляет — char buf[21];
496 Объявляет — int failed = 0;
497 Объявляет — int k;
499 Записывает в k значение print_uint64(UINT64_MAX, buf)
500 Если (strlen(buf) != k)
500   Вызывает printf("length error\n")
501 Если (strcmp("18446744073709551615", buf))
502   Вызывает printf("UINT64_MAX didn't print correctly, got:\n'%s'\n", buf)
503   Операция — ++failed
505 Записывает в k значение print_int64(INT64_MAX, buf)
506 Если (strlen(buf) != k)
506   Вызывает printf("length error\n")
507 Если (strcmp("9223372036854775807", buf))
508   Вызывает printf("INT64_MAX didn't print correctly, got:\n'%s'\n", buf)
509   Операция — ++failed
511 Записывает в k значение print_int64(INT64_MIN, buf)
512 Если (strlen(buf) != k)
512   Вызывает printf("length error\n")
513 Если (strcmp("-9223372036854775808", buf))
514   Вызывает printf("INT64_MIN didn't print correctly, got:\n'%s'\n", buf)
515   Операция — ++failed
517 Записывает в k значение print_uint32(UINT32_MAX, buf)
518 Если (strlen(buf) != k)
518   Вызывает printf("length error\n")
519 Если (strcmp("4294967295", buf))
520   Вызывает printf("UINT32_MAX didn't print correctly, got:\n'%s'\n", buf)
521   Операция — ++failed
523 Записывает в k значение print_int32(INT32_MAX, buf)
524 Если (strlen(buf) != k)
524   Вызывает printf("length error\n")
525 Если (strcmp("2147483647", buf))
526   Вызывает printf("INT32_MAX didn't print correctly, got:\n'%s'\n", buf)
527   Операция — ++failed
529 Записывает в k значение print_int32(INT32_MIN, buf)
530 Если (strlen(buf) != k)
530   Вызывает printf("length error\n")
531 Если (strcmp("-2147483648", buf))
532   Вызывает printf("INT32_MIN didn't print correctly, got:\n'%s'\n", buf)
533   Операция — ++failed
535 Записывает в k значение print_uint16(UINT16_MAX, buf)
536 Если (strlen(buf) != k)
536   Вызывает printf("length error\n")
537 Если (strcmp("65535", buf))
538   Вызывает printf("UINT16_MAX didn't print correctly, got:\n'%s'\n", buf)
539   Операция — ++failed
541 Записывает в k значение print_int16(INT16_MAX, buf)
542 Если (strlen(buf) != k)
542   Вызывает printf("length error\n")
543 Если (strcmp("32767", buf))
544   Вызывает printf("INT16_MAX didn't print correctly, got:\n'%s'\n", buf)
545   Операция — ++failed
547 Записывает в k значение print_int16(INT16_MIN, buf)
548 Если (strlen(buf) != k)
548   Вызывает printf("length error\n")
549 Если (strcmp("-32768", buf))
550   Вызывает printf("INT16_MIN didn't print correctly, got:\n'%s'\n", buf)
551   Операция — ++failed
553 Записывает в k значение print_uint8(UINT8_MAX, buf)
554 Если (strlen(buf) != k)
554   Вызывает printf("length error\n")
555 Если (strcmp("255", buf))
556   Вызывает printf("INT8_MAX didn't print correctly, got:\n'%s'\n", buf)
557   Операция — ++failed
559 Записывает в k значение print_int8(INT8_MAX, buf)
560 Если (strlen(buf) != k)
560   Вызывает printf("length error\n")
561 Если (strcmp("127", buf))
562   Вызывает printf("INT8_MAX didn't print correctly, got:\n'%s'\n", buf)
563   Операция — ++failed
565 Записывает в k значение print_int8(INT8_MIN, buf)
566 Если (strlen(buf) != k)
566   Вызывает printf("length error\n")
567 Если (strcmp("-128", buf))
568   Вызывает printf("INT8_MIN didn't print correctly, got:\n'%s'\n", buf)
569   Операция — ++failed
571 Записывает в k значение print_int(INT32_MAX, buf)
572 Если (strlen(buf) != k)
572   Вызывает printf("length error\n")
573 Если (strcmp("2147483647", buf))
574   Вызывает printf("INT32_MAX didn't print correctly with k = print_int, got:\n'%s'\n", buf)
575   Операция — ++failed
577 Записывает в k значение print_int(INT32_MIN, buf)
578 Если (strlen(buf) != k)
578   Вызывает printf("length error\n")
579 Если (strcmp("-2147483648", buf))
580   Вызывает printf("INT32_MIN didn't print correctly k = print_int, got:\n'%s'\n", buf)
581   Операция — ++failed
583 Записывает в k значение print_long(INT32_MAX, buf)
584 Если (strlen(buf) != k)
584   Вызывает printf("length error\n")
585 Если (strcmp("2147483647", buf))
586   Вызывает printf("INT32_MAX didn't print correctly with fmt_long, got:\n'%s'\n", buf)
587   Операция — ++failed
589 Записывает в k значение print_long(INT32_MIN, buf)
590 Если (strlen(buf) != k)
590   Вызывает printf("length error\n")
591 Если (strcmp("-2147483648", buf))
592   Вызывает printf("INT32_MIN didn't print correctly fmt_long, got:\n'%s'\n", buf)
593   Операция — ++failed
595 Записывает в k значение print_bool(1, buf)
596 Если (strlen(buf) != k)
596   Вызывает printf("length error\n")
597 Если (strcmp("true", buf)
598   Вызывает printf("1 didn't print 'true' as expected, got:\n'%s'\n", buf)
599   Операция — ++failed
601 Записывает в k значение print_bool(-1, buf)
602 Если (strlen(buf) != k)
602   Вызывает printf("length error\n")
603 Если (strcmp("true", buf)
604   Вызывает printf("-1 didn't print 'true' as expected, got:\n'%s'\n", buf)
605   Операция — ++failed
607 Записывает в k значение print_bool(, buf)
608 Если (strlen(buf) != k)
608   Вызывает printf("length error\n")
609 Если (strcmp("false", buf)
610   Вызывает printf("0 didn't print 'false' as expected, got:\n'%s'\n", buf)
611   Операция — ++failed
613 Если (failed)
614   Вызывает printf("FAILED\n")
615   Возвращает -1
617 Вызывает printf("SUCCESS\n")
618 Возвращает 0
```

<a id="sym-278952"></a>

## main

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/portable/pstdint.h, строка 816 · function

```
int main()
```

AST с фрагментами · строки 816–896

```
817 Объявляет — int err_n = 0;
818 Объявляет — int err_first = 0;
819 Вызывает DECL(I,8)
820 Вызывает DECL(U,8)
821 Вызывает DECL(I,16)
822 Вызывает DECL(U,16)
823 Вызывает DECL(I,32)
824 Вызывает DECL(U,32)
825 Ветка препроцессора — #ifdef INT64_MAX
826   Фрагмент с неоднозначным синтаксисом — DECL(I,64) DECL(U,64)
829 Объявляет — intmax_t imax = INTMAX_C(0);
830 Объявляет — uintmax_t umax = UINTMAX_C(0);
831 Объявляет — char str0[256], str1[256];
833 Вызывает sprintf (str0, "%" PRINTF_INT32_MODIFIER "d", INT32_C(2147483647))
834 Если (0 != strcmp (str0, "2147483647"))
834   Вызывает REPORTERROR (("Something wrong with PRINTF_INT32_MODIFIER : %s\n", str0))
835 Если (atoi(PRINTF_INT32_DEC_WIDTH) != (int) strlen(str0))
835   Вызывает REPORTERROR (("Something wrong with PRINTF_INT32_DEC_WIDTH : %s\n", PRINTF_INT32_DEC_WIDTH))
836 Вызывает sprintf (str0, "%" PRINTF_INT32_MODIFIER "u", UINT32_C(4294967295))
837 Если (0 != strcmp (str0, "4294967295"))
837   Вызывает REPORTERROR (("Something wrong with PRINTF_INT32_MODIFIER : %s\n", str0))
838 Если (atoi(PRINTF_UINT32_DEC_WIDTH) != (int) strlen(str0))
838   Вызывает REPORTERROR (("Something wrong with PRINTF_UINT32_DEC_WIDTH : %s\n", PRINTF_UINT32_DEC_WIDTH))
839 Ветка препроцессора — #ifdef INT64_MAX
840   Вызывает sprintf (str1, "%" PRINTF_INT64_MODIFIER "d", INT64_C(9223372036854775807))
841   Если (0 != strcmp (str1, "9223372036854775807"))
841     Вызывает REPORTERROR (("Something wrong with PRINTF_INT32_MODIFIER : %s\n", str1))
842   Если (atoi(PRINTF_INT64_DEC_WIDTH) != (int) strlen(str1))
842     Вызывает REPORTERROR (("Something wrong with PRINTF_INT64_DEC_WIDTH : %s, %d\n", PRINTF_INT64_DEC_WIDTH, (int) strlen(str1)))
843   Вызывает sprintf (str1, "%" PRINTF_INT64_MODIFIER "u", UINT64_C(18446744073709550591))
844   Если (0 != strcmp (str1, "18446744073709550591"))
844     Вызывает REPORTERROR (("Something wrong with PRINTF_INT32_MODIFIER : %s\n", str1))
845   Если (atoi(PRINTF_UINT64_DEC_WIDTH) != (int) strlen(str1))
845     Вызывает REPORTERROR (("Something wrong with PRINTF_UINT64_DEC_WIDTH : %s, %d\n", PRINTF_UINT64_DEC_WIDTH, (int) strlen(str1)))
848 Вызывает sprintf (str0, "%d %x\n", 0, ~0)
850 Вызывает sprintf (str1, "%d %x\n", i8, ~0)
851 Если (0 != strcmp (str0, str1))
851   Вызывает REPORTERROR (("Something wrong with i8 : %s\n", str1))
852 Вызывает sprintf (str1, "%u %x\n", u8, ~0)
853 Если (0 != strcmp (str0, str1))
853   Вызывает REPORTERROR (("Something wrong with u8 : %s\n", str1))
854 Вызывает sprintf (str1, "%d %x\n", i16, ~0)
855 Если (0 != strcmp (str0, str1))
855   Вызывает REPORTERROR (("Something wrong with i16 : %s\n", str1))
856 Вызывает sprintf (str1, "%u %x\n", u16, ~0)
857 Если (0 != strcmp (str0, str1))
857   Вызывает REPORTERROR (("Something wrong with u16 : %s\n", str1))
858 Вызывает sprintf (str1, "%" PRINTF_INT32_MODIFIER "d %x\n", i32, ~0)
859 Если (0 != strcmp (str0, str1))
859   Вызывает REPORTERROR (("Something wrong with i32 : %s\n", str1))
860 Вызывает sprintf (str1, "%" PRINTF_INT32_MODIFIER "u %x\n", u32, ~0)
861 Если (0 != strcmp (str0, str1))
861   Вызывает REPORTERROR (("Something wrong with u32 : %s\n", str1))
862 Ветка препроцессора — #ifdef INT64_MAX
863   Вызывает sprintf (str1, "%" PRINTF_INT64_MODIFIER "d %x\n", i64, ~0)
864   Если (0 != strcmp (str0, str1))
864     Вызывает REPORTERROR (("Something wrong with i64 : %s\n", str1))
866 Вызывает sprintf (str1, "%" PRINTF_INTMAX_MODIFIER "d %x\n", imax, ~0)
867 Если (0 != strcmp (str0, str1))
867   Вызывает REPORTERROR (("Something wrong with imax : %s\n", str1))
868 Вызывает sprintf (str1, "%" PRINTF_INTMAX_MODIFIER "u %x\n", umax, ~0)
869 Если (0 != strcmp (str0, str1))
869   Вызывает REPORTERROR (("Something wrong with umax : %s\n", str1))
871 Вызывает TESTUMAX(8)
872 Вызывает TESTUMAX(16)
873 Вызывает TESTUMAX(32)
874 Ветка препроцессора — #ifdef INT64_MAX
875   Вызывает TESTUMAX(64)
878 Операция — #define STR(v) #v
879 Операция — #define Q(v) printf ("sizeof " STR(v) " = %u\n", (unsigned) sizeof (v));
880 Если (err_n)
881   Вызывает printf ("pstdint.h is not correct.  Please use sizes below to correct it:\n")
884 Фрагмент с неоднозначным синтаксисом — Q(int)
885 Вызывает Q(unsigned)
886 Фрагмент с неоднозначным синтаксисом — Q(long int) Q(short int) Q(int8_t) Q(int16_t) Q(int32_t)
891 Ветка препроцессора — #ifdef INT64_MAX
892   Фрагмент с неоднозначным синтаксисом — Q(int64_t)
895 Возвращает EXIT_SUCCESS
```

<a id="sym-278953"></a>

## flatbuffers_string_cast_from_generic

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 140 · function

```
flatbuffers_string_t flatbuffers_string_cast_from_generic(const flatbuffers_generic_t p)
```

AST · строки 140–141

```
141 Возвращает p ? ((const char *)p) + __flatbuffers_uoffset__size() : 0
```

<a id="sym-278954"></a>

## flatbuffers_mutable_union_cast

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 166 · function

```
flatbuffers_mutable_union_t flatbuffers_mutable_union_cast(flatbuffers_union_t u__tmp)
```

AST · строки 166–168

```
167 Объявляет — flatbuffers_mutable_union_t mu = { u__tmp.type, (flatbuffers_mutable_generic_t)u__tmp.value };
168 Возвращает mu
```

<a id="sym-278955"></a>

## flatbuffers_mutable_union_vec_cast

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 169 · function

```
flatbuffers_mutable_union_vec_t flatbuffers_mutable_union_vec_cast(flatbuffers_union_vec_t uv__tmp)
```

AST · строки 169–171

```
170 Объявляет — flatbuffers_mutable_union_vec_t muv =\ { (flatbuffers_union_type_t *)uv__tmp.type, (flatbuffers_uoffset_t *)uv__tmp.value };
171 Возвращает muv
```

<a id="sym-278956"></a>

## flatbuffers_string_cast_from_union

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 177 · function

```
flatbuffers_string_t flatbuffers_string_cast_from_union(const flatbuffers_union_t u__tmp)
```

Возвращает результат flatbuffers_string_cast_from_generic с аргументами u__tmp.value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–178

```
178 Возвращает flatbuffers_string_cast_from_generic(u__tmp.value)
```

<a id="sym-278957"></a>

## __flatbuffers_string_n_cmp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 235 · function

```
int __flatbuffers_string_n_cmp(flatbuffers_string_t v,const char * s,size_t n)
```

AST · строки 235–237

```
236 Объявляет — size_t nv = flatbuffers_string_len(v);
236 Объявляет — int x = strncmp(v, s, nv < n ? nv : n);
237 Возвращает x != 0 ? x : nv < n ? -1 : nv > n
```

<a id="sym-278958"></a>

## __flatbuffers_string_cmp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 239 · function

```
int __flatbuffers_string_cmp(flatbuffers_string_t v,const char * s,size_t n)
```

AST · строки 239–239

```
239 Операция — (void)n
239 Возвращает strcmp(v, s)
```

<a id="sym-278959"></a>

## __flatbuffers_define_scalar_vector

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 470 · function

```
__flatbuffers_define_scalar_vector(flatbuffers_bool,flatbuffers_bool_t)
```

Границы Ctags · строки 470–536

```
533 Объявляет — flatbuffers_thash_t id, id2 = 0;
533 Если (fid == 0)
533   Возвращает 1
533 Операция — ;
534 Записывает в id2 значение flatbuffers_type_hash_from_string(fid)
535 Записывает в id значение __flatbuffers_thash_read_from_pe(((flatbuffers_uoffset_t *)buffer) + 1)
536 Возвращает id2 == 0 || id == id2
```

<a id="sym-278960"></a>

## flatbuffers_has_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 537 · function

```
int flatbuffers_has_type_hash(const void * buffer,flatbuffers_thash_t thash)
```

AST · строки 537–538

```
538 Возвращает thash == 0 || (__flatbuffers_thash_read_from_pe((flatbuffers_uoffset_t *)buffer + 1) == thash)
```

<a id="sym-278961"></a>

## flatbuffers_get_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 540 · function

```
flatbuffers_thash_t flatbuffers_get_type_hash(const void * buffer)
```

AST · строки 540–541

```
541 Возвращает __flatbuffers_thash_read_from_pe((flatbuffers_uoffset_t *)buffer + 1)
```

<a id="sym-278962"></a>

## flatbuffers_read_size_prefix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/flatbuffers_common_reader.h, строка 544 · function

```
void * flatbuffers_read_size_prefix(void * b,size_t * size_out)
```

AST · строки 544–546

```
545 Если (size_out)
545   Записывает в *size_out значение (size_t)__flatbuffers_uoffset_read_from_pe(b)
546 Возвращает (uint8_t *)b + sizeof(flatbuffers_uoffset_t)
```

<a id="sym-278963"></a>

## __flatbuffers_build_scalar

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 20 · prototype

```
__flatbuffers_build_scalar(flatbuffers_,reflection_BaseType,reflection_BaseType_enum_t) const
```

[Одноимённые определения макроса](macros.md#macro-2090)

<a id="sym-278964"></a>

## reflection_Type_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 24 · prototype

```
reflection_Type_ref_t reflection_Type_clone(flatbuffers_builder_t * B,reflection_Type_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278983)

<a id="sym-278965"></a>

## reflection_KeyValue_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 29 · prototype

```
reflection_KeyValue_ref_t reflection_KeyValue_clone(flatbuffers_builder_t * B,reflection_KeyValue_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278985)

<a id="sym-278966"></a>

## reflection_EnumVal_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 34 · prototype

```
reflection_EnumVal_ref_t reflection_EnumVal_clone(flatbuffers_builder_t * B,reflection_EnumVal_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278987)

<a id="sym-278967"></a>

## reflection_Enum_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 39 · prototype

```
reflection_Enum_ref_t reflection_Enum_clone(flatbuffers_builder_t * B,reflection_Enum_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278989)

<a id="sym-278968"></a>

## reflection_Field_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 44 · prototype

```
reflection_Field_ref_t reflection_Field_clone(flatbuffers_builder_t * B,reflection_Field_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278991)

<a id="sym-278969"></a>

## reflection_Object_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 49 · prototype

```
reflection_Object_ref_t reflection_Object_clone(flatbuffers_builder_t * B,reflection_Object_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278993)

<a id="sym-278970"></a>

## reflection_RPCCall_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 54 · prototype

```
reflection_RPCCall_ref_t reflection_RPCCall_clone(flatbuffers_builder_t * B,reflection_RPCCall_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278995)

<a id="sym-278971"></a>

## reflection_Service_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 59 · prototype

```
reflection_Service_ref_t reflection_Service_clone(flatbuffers_builder_t * B,reflection_Service_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278997)

<a id="sym-278972"></a>

## reflection_Schema_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 64 · prototype

```
reflection_Schema_ref_t reflection_Schema_clone(flatbuffers_builder_t * B,reflection_Schema_table_t t)
```

[Разбор связанной реализации](symbols-0279.md#sym-278999)

<a id="sym-278973"></a>

## reflection_Type_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 69 · prototype

```
reflection_Type_create(flatbuffers_builder_t * B __reflection_Type_formal_args)
```

Реализация для этой записи пока не установлена.

<a id="sym-278974"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 70 · prototype

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_Type,reflection_Type_file_identifier,reflection_Type_type_identifier)
```

[Одноимённые определения макроса](macros.md#macro-2091)

<a id="sym-278975"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 75 · prototype

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_KeyValue,reflection_KeyValue_file_identifier,reflection_KeyValue_type_identifier)
```

[Одноимённые определения макроса](macros.md#macro-2091)

<a id="sym-278976"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 82 · prototype

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_EnumVal,reflection_EnumVal_file_identifier,reflection_EnumVal_type_identifier)
```

[Одноимённые определения макроса](macros.md#macro-2091)

<a id="sym-278977"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 89 · prototype

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_Enum,reflection_Enum_file_identifier,reflection_Enum_type_identifier)
```

[Одноимённые определения макроса](macros.md#macro-2091)

<a id="sym-278978"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 100 · prototype

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_Field,reflection_Field_file_identifier,reflection_Field_type_identifier)
```

[Одноимённые определения макроса](macros.md#macro-2091)

<a id="sym-278979"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 109 · prototype

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_Object,reflection_Object_file_identifier,reflection_Object_type_identifier)
```

[Одноимённые определения макроса](macros.md#macro-2091)

<a id="sym-278980"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 116 · prototype

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_RPCCall,reflection_RPCCall_file_identifier,reflection_RPCCall_type_identifier)
```

[Одноимённые определения макроса](macros.md#macro-2091)

<a id="sym-278981"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 121 · prototype

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_Service,reflection_Service_file_identifier,reflection_Service_type_identifier)
```

[Одноимённые определения макроса](macros.md#macro-2091)

<a id="sym-278982"></a>

## __flatbuffers_build_table_prolog

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 128 · function

```
__flatbuffers_build_table_prolog(flatbuffers_,reflection_Schema,reflection_Schema_file_identifier,reflection_Schema_type_identifier)
```

Границы Ctags · строки 128–145

```
137 Если (reflection_Type_start(B) || reflection_Type_index_add(B, v2) || reflection_Type_fixed_length_add(B, v3) || reflection_Type_base_type_add(B, v0) || reflection_Type_element_add(B, v1))
142   Возвращает 0
144 Возвращает reflection_Type_end(B)
```

<a id="sym-278983"></a>

## reflection_Type_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 147 · function

```
reflection_Type_ref_t reflection_Type_clone(flatbuffers_builder_t * B,reflection_Type_table_t t)
```

AST · строки 147–158

```
149 Вызывает __flatbuffers_memoize_begin(B, t)
150 Если (reflection_Type_start(B) || reflection_Type_index_pick(B, t) || reflection_Type_fixed_length_pick(B, t) || reflection_Type_base_type_pick(B, t) || reflection_Type_element_pick(B, t))
155   Возвращает 0
157 Вызывает __flatbuffers_memoize_end(B, t, reflection_Type_end(B))
```

<a id="sym-278984"></a>

## reflection_KeyValue_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 163 · function

```
reflection_KeyValue_create(flatbuffers_builder_t * B __reflection_KeyValue_formal_args)
```

Границы Ctags · строки 163–171

```
165 Если (reflection_KeyValue_start(B) || reflection_KeyValue_key_add(B, v0) || reflection_KeyValue_value_add(B, v1))
168   Возвращает 0
170 Возвращает reflection_KeyValue_end(B)
```

<a id="sym-278985"></a>

## reflection_KeyValue_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 173 · function

```
reflection_KeyValue_ref_t reflection_KeyValue_clone(flatbuffers_builder_t * B,reflection_KeyValue_table_t t)
```

AST · строки 173–182

```
175 Вызывает __flatbuffers_memoize_begin(B, t)
176 Если (reflection_KeyValue_start(B) || reflection_KeyValue_key_pick(B, t) || reflection_KeyValue_value_pick(B, t))
179   Возвращает 0
181 Вызывает __flatbuffers_memoize_end(B, t, reflection_KeyValue_end(B))
```

<a id="sym-278986"></a>

## reflection_EnumVal_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 190 · function

```
reflection_EnumVal_create(flatbuffers_builder_t * B __reflection_EnumVal_formal_args)
```

Границы Ctags · строки 190–201

```
192 Если (reflection_EnumVal_start(B) || reflection_EnumVal_value_add(B, v1) || reflection_EnumVal_name_add(B, v0) || reflection_EnumVal_object_add(B, v2) || reflection_EnumVal_union_type_add(B, v3) || reflection_EnumVal_documentation_add(B, v4))
198   Возвращает 0
200 Возвращает reflection_EnumVal_end(B)
```

<a id="sym-278987"></a>

## reflection_EnumVal_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 203 · function

```
reflection_EnumVal_ref_t reflection_EnumVal_clone(flatbuffers_builder_t * B,reflection_EnumVal_table_t t)
```

AST · строки 203–215

```
205 Вызывает __flatbuffers_memoize_begin(B, t)
206 Если (reflection_EnumVal_start(B) || reflection_EnumVal_value_pick(B, t) || reflection_EnumVal_name_pick(B, t) || reflection_EnumVal_object_pick(B, t) || reflection_EnumVal_union_type_pick(B, t) || reflection_EnumVal_documentation_pick(B, t))
212   Возвращает 0
214 Вызывает __flatbuffers_memoize_end(B, t, reflection_EnumVal_end(B))
```

<a id="sym-278988"></a>

## reflection_Enum_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 226 · function

```
reflection_Enum_create(flatbuffers_builder_t * B __reflection_Enum_formal_args)
```

Границы Ctags · строки 226–238

```
228 Если (reflection_Enum_start(B) || reflection_Enum_name_add(B, v0) || reflection_Enum_values_add(B, v1) || reflection_Enum_underlying_type_add(B, v3) || reflection_Enum_attributes_add(B, v4) || reflection_Enum_documentation_add(B, v5) || reflection_Enum_is_union_add(B, v2))
235   Возвращает 0
237 Возвращает reflection_Enum_end(B)
```

<a id="sym-278989"></a>

## reflection_Enum_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 240 · function

```
reflection_Enum_ref_t reflection_Enum_clone(flatbuffers_builder_t * B,reflection_Enum_table_t t)
```

AST · строки 240–253

```
242 Вызывает __flatbuffers_memoize_begin(B, t)
243 Если (reflection_Enum_start(B) || reflection_Enum_name_pick(B, t) || reflection_Enum_values_pick(B, t) || reflection_Enum_underlying_type_pick(B, t) || reflection_Enum_attributes_pick(B, t) || reflection_Enum_documentation_pick(B, t) || reflection_Enum_is_union_pick(B, t))
250   Возвращает 0
252 Вызывает __flatbuffers_memoize_end(B, t, reflection_Enum_end(B))
```

<a id="sym-278990"></a>

## reflection_Field_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 269 · function

```
reflection_Field_create(flatbuffers_builder_t * B __reflection_Field_formal_args)
```

Границы Ctags · строки 269–287

```
271 Если (reflection_Field_start(B) || reflection_Field_default_integer_add(B, v4) || reflection_Field_default_real_add(B, v5) || reflection_Field_name_add(B, v0) || reflection_Field_type_add(B, v1) || reflection_Field_attributes_add(B, v9) || reflection_Field_documentation_add(B, v10) || reflection_Field_id_add(B, v2) || reflection_Field_offset_add(B, v3) || reflection_Field_deprecated_add(B, v6) || reflection_Field_required_add(B, v7) || reflection_Field_key_add(B, v8) || reflection_Field_optional_add(B, v11))
284   Возвращает 0
286 Возвращает reflection_Field_end(B)
```

<a id="sym-278991"></a>

## reflection_Field_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 289 · function

```
reflection_Field_ref_t reflection_Field_clone(flatbuffers_builder_t * B,reflection_Field_table_t t)
```

AST · строки 289–308

```
291 Вызывает __flatbuffers_memoize_begin(B, t)
292 Если (reflection_Field_start(B) || reflection_Field_default_integer_pick(B, t) || reflection_Field_default_real_pick(B, t) || reflection_Field_name_pick(B, t) || reflection_Field_type_pick(B, t) || reflection_Field_attributes_pick(B, t) || reflection_Field_documentation_pick(B, t) || reflection_Field_id_pick(B, t) || reflection_Field_offset_pick(B, t) || reflection_Field_deprecated_pick(B, t) || reflection_Field_required_pick(B, t) || reflection_Field_key_pick(B, t) || reflection_Field_optional_pick(B, t))
305   Возвращает 0
307 Вызывает __flatbuffers_memoize_end(B, t, reflection_Field_end(B))
```

<a id="sym-278992"></a>

## reflection_Object_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 320 · function

```
reflection_Object_create(flatbuffers_builder_t * B __reflection_Object_formal_args)
```

Границы Ctags · строки 320–333

```
322 Если (reflection_Object_start(B) || reflection_Object_name_add(B, v0) || reflection_Object_fields_add(B, v1) || reflection_Object_minalign_add(B, v3) || reflection_Object_bytesize_add(B, v4) || reflection_Object_attributes_add(B, v5) || reflection_Object_documentation_add(B, v6) || reflection_Object_is_struct_add(B, v2))
330   Возвращает 0
332 Возвращает reflection_Object_end(B)
```

<a id="sym-278993"></a>

## reflection_Object_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 335 · function

```
reflection_Object_ref_t reflection_Object_clone(flatbuffers_builder_t * B,reflection_Object_table_t t)
```

AST · строки 335–349

```
337 Вызывает __flatbuffers_memoize_begin(B, t)
338 Если (reflection_Object_start(B) || reflection_Object_name_pick(B, t) || reflection_Object_fields_pick(B, t) || reflection_Object_minalign_pick(B, t) || reflection_Object_bytesize_pick(B, t) || reflection_Object_attributes_pick(B, t) || reflection_Object_documentation_pick(B, t) || reflection_Object_is_struct_pick(B, t))
346   Возвращает 0
348 Вызывает __flatbuffers_memoize_end(B, t, reflection_Object_end(B))
```

<a id="sym-278994"></a>

## reflection_RPCCall_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 358 · function

```
reflection_RPCCall_create(flatbuffers_builder_t * B __reflection_RPCCall_formal_args)
```

Границы Ctags · строки 358–369

```
360 Если (reflection_RPCCall_start(B) || reflection_RPCCall_name_add(B, v0) || reflection_RPCCall_request_add(B, v1) || reflection_RPCCall_response_add(B, v2) || reflection_RPCCall_attributes_add(B, v3) || reflection_RPCCall_documentation_add(B, v4))
366   Возвращает 0
368 Возвращает reflection_RPCCall_end(B)
```

<a id="sym-278995"></a>

## reflection_RPCCall_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 371 · function

```
reflection_RPCCall_ref_t reflection_RPCCall_clone(flatbuffers_builder_t * B,reflection_RPCCall_table_t t)
```

AST · строки 371–383

```
373 Вызывает __flatbuffers_memoize_begin(B, t)
374 Если (reflection_RPCCall_start(B) || reflection_RPCCall_name_pick(B, t) || reflection_RPCCall_request_pick(B, t) || reflection_RPCCall_response_pick(B, t) || reflection_RPCCall_attributes_pick(B, t) || reflection_RPCCall_documentation_pick(B, t))
380   Возвращает 0
382 Вызывает __flatbuffers_memoize_end(B, t, reflection_RPCCall_end(B))
```

<a id="sym-278996"></a>

## reflection_Service_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 392 · function

```
reflection_Service_create(flatbuffers_builder_t * B __reflection_Service_formal_args)
```

Границы Ctags · строки 392–402

```
394 Если (reflection_Service_start(B) || reflection_Service_name_add(B, v0) || reflection_Service_calls_add(B, v1) || reflection_Service_attributes_add(B, v2) || reflection_Service_documentation_add(B, v3))
399   Возвращает 0
401 Возвращает reflection_Service_end(B)
```

<a id="sym-278997"></a>

## reflection_Service_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 404 · function

```
reflection_Service_ref_t reflection_Service_clone(flatbuffers_builder_t * B,reflection_Service_table_t t)
```

AST · строки 404–415

```
406 Вызывает __flatbuffers_memoize_begin(B, t)
407 Если (reflection_Service_start(B) || reflection_Service_name_pick(B, t) || reflection_Service_calls_pick(B, t) || reflection_Service_attributes_pick(B, t) || reflection_Service_documentation_pick(B, t))
412   Возвращает 0
414 Вызывает __flatbuffers_memoize_end(B, t, reflection_Service_end(B))
```

<a id="sym-278998"></a>

## reflection_Schema_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 427 · function

```
reflection_Schema_create(flatbuffers_builder_t * B __reflection_Schema_formal_args)
```

Границы Ctags · строки 427–439

```
429 Если (reflection_Schema_start(B) || reflection_Schema_objects_add(B, v0) || reflection_Schema_enums_add(B, v1) || reflection_Schema_file_ident_add(B, v2) || reflection_Schema_file_ext_add(B, v3) || reflection_Schema_root_table_add(B, v4) || reflection_Schema_services_add(B, v5))
436   Возвращает 0
438 Возвращает reflection_Schema_end(B)
```

<a id="sym-278999"></a>

## reflection_Schema_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_builder.h, строка 441 · function

```
reflection_Schema_ref_t reflection_Schema_clone(flatbuffers_builder_t * B,reflection_Schema_table_t t)
```

AST · строки 441–454

```
443 Вызывает __flatbuffers_memoize_begin(B, t)
444 Если (reflection_Schema_start(B) || reflection_Schema_objects_pick(B, t) || reflection_Schema_enums_pick(B, t) || reflection_Schema_file_ident_pick(B, t) || reflection_Schema_file_ext_pick(B, t) || reflection_Schema_root_table_pick(B, t) || reflection_Schema_services_pick(B, t))
451   Возвращает 0
453 Вызывает __flatbuffers_memoize_end(B, t, reflection_Schema_end(B))
```

<a id="sym-279000"></a>

## reflection_BaseType_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/flatcc/reflection/reflection_reader.h, строка 187 · function

```
__flatbuffers_define_integer_type (reflection_BaseType,reflection_BaseType_enum_t,8)const char * reflection_BaseType_name(reflection_BaseType_enum_t value)
```

AST · строки 187–211

```
189 Выбор ветви — switch (value)
190   Ветка reflection_BaseType_None
190     Возвращает "None"
191   Ветка reflection_BaseType_UType
191     Возвращает "UType"
192   Ветка reflection_BaseType_Bool
192     Возвращает "Bool"
193   Ветка reflection_BaseType_Byte
193     Возвращает "Byte"
194   Ветка reflection_BaseType_UByte
194     Возвращает "UByte"
195   Ветка reflection_BaseType_Short
195     Возвращает "Short"
196   Ветка reflection_BaseType_UShort
196     Возвращает "UShort"
197   Ветка reflection_BaseType_Int
197     Возвращает "Int"
198   Ветка reflection_BaseType_UInt
198     Возвращает "UInt"
199   Ветка reflection_BaseType_Long
199     Возвращает "Long"
200   Ветка reflection_BaseType_ULong
200     Возвращает "ULong"
201   Ветка reflection_BaseType_Float
201     Возвращает "Float"
202   Ветка reflection_BaseType_Double
202     Возвращает "Double"
203   Ветка reflection_BaseType_String
203     Возвращает "String"
204   Ветка reflection_BaseType_Vector
204     Возвращает "Vector"
205   Ветка reflection_BaseType_Obj
205     Возвращает "Obj"
206   Ветка reflection_BaseType_Union
206     Возвращает "Union"
207   Ветка reflection_BaseType_Array
207     Возвращает "Array"
208   Ветка reflection_BaseType_MaxBaseType
208     Возвращает "MaxBaseType"
209   Ветка default
209     Возвращает ""
```

