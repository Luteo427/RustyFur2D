# Записи 535001–536000

[По модулям](README.md) · [Предыдущий том](symbols-0535.md) · [Следующий том](symbols-0537.md)

<a id="sym-535001"></a>

## OrtSyncNotificationImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 178 · prototype

```
OrtSyncNotificationImpl::ORT_API2_STATUS(WaitOnDevice,_In_ OrtSyncNotificationImpl * this_ptr,_In_ OrtSyncStream * consumer_stream)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Wait for a device to device operation to complete.

\param[in] this_ptr Pointer to the OrtSyncNotificationImpl instance.
\param[in] consumer_stream The OrtSyncStream instance that will wait on this notification to be activated.

\since Version 1.23.
```

<a id="sym-535002"></a>

## OrtSyncNotificationImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 186 · prototype

```
OrtSyncNotificationImpl::ORT_API2_STATUS(WaitOnHost,_In_ OrtSyncNotificationImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Wait for a device to host operation to complete.

\param[in] this_ptr Pointer to the OrtSyncNotificationImpl instance.

\since Version 1.23.
```

<a id="sym-535003"></a>

## OrtSyncStreamImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 207 · prototype

```
OrtSyncStreamImpl::ORT_API_T(void,Release,_In_ OrtSyncStreamImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release the OrtSyncStreamImpl instance.

This is called by ORT when the OrtSyncStreamImpl instance is no longer needed.
The implementation should release any resources held by the instance.

\param[in] this_ptr Pointer to the OrtSyncStreamImpl instance.

\since Version 1.23.
```

<a id="sym-535004"></a>

## OrtSyncStreamImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 218 · prototype

```
OrtSyncStreamImpl::ORT_API_T(void *,GetHandle,_In_ OrtSyncStreamImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the handle of the stream.

This returns the native handle for the stream. e.g. cudaStream_t for CUDA streams.

\param[in] this_ptr Pointer to the OrtSyncStreamImpl instance.
\return The handle of the stream.

\since Version 1.23.
```

<a id="sym-535005"></a>

## OrtSyncStreamImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 227 · prototype

```
OrtSyncStreamImpl::ORT_API2_STATUS(CreateNotification,_In_ OrtSyncStreamImpl * this_ptr,_Outptr_ OrtSyncNotificationImpl ** notification)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtSyncNotificationImpl for the OrtSyncStreamImpl instance.

\param[in] this_ptr Pointer to the OrtSyncStreamImpl instance
\param[out] notification The new OrtSyncNotificationImpl instance.

\since Version 1.23.
```

<a id="sym-535006"></a>

## OrtSyncStreamImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 238 · prototype

```
OrtSyncStreamImpl::ORT_API2_STATUS(Flush,_In_ OrtSyncStreamImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Flush the stream.

This is called by ORT to flush the stream, ensuring that all operations submitted to the stream are completed.

\param[in] this_ptr Pointer to the OrtSyncStreamImpl instance.

\since Version 1.23.
```

<a id="sym-535007"></a>

## OrtSyncStreamImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 249 · prototype

```
OrtSyncStreamImpl::ORT_API2_STATUS(OnSessionRunEnd,_In_ OrtSyncStreamImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Notify the stream that a session run has ended.

This is called by ORT to notify the stream that a session run has ended, allowing the stream to perform any
necessary cleanup or finalization.

\param[in] this_ptr Pointer to the OrtSyncStreamImpl instance.

\since Version 1.23.
```

<a id="sym-535008"></a>

## OrtExternalResourceImporterImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 273 · prototype

```
OrtExternalResourceImporterImpl::ORT_API_T(bool,CanImportMemory,_In_ const OrtExternalResourceImporterImpl * this_ptr,_In_ OrtExternalMemoryHandleType handle_type)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Check if the implementation can import external memory of the given handle type.

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] handle_type The type of external memory handle to check.
\return True if the handle type is supported.

\since Version 1.24.
```

<a id="sym-535009"></a>

## OrtExternalResourceImporterImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 290 · prototype

```
OrtExternalResourceImporterImpl::ORT_API2_STATUS(ImportMemory,_In_ OrtExternalResourceImporterImpl * this_ptr,_In_ const OrtExternalMemoryDescriptor * desc,_Outptr_ OrtExternalMemoryHandle ** out_handle)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Import external memory.

The EP creates a derived type of OrtExternalMemoryHandle and returns a pointer to the base.
EP is responsible for the lifetime of the handle (release via ReleaseMemory).

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] desc Descriptor containing the external memory handle and properties.
\param[out] out_handle Output parameter set to the created OrtExternalMemoryHandle (EP's derived type).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535010"></a>

## OrtExternalResourceImporterImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 304 · prototype

```
OrtExternalResourceImporterImpl::ORT_API_T(void,ReleaseMemory,_In_ OrtExternalResourceImporterImpl * this_ptr,_In_ OrtExternalMemoryHandle * handle)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release an imported external memory handle.

The EP deletes its derived type instance.

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] handle The OrtExternalMemoryHandle to release (EP casts to its derived type).

\since Version 1.24.
```

<a id="sym-535011"></a>

## OrtExternalResourceImporterImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 321 · prototype

```
OrtExternalResourceImporterImpl::ORT_API2_STATUS(CreateTensorFromMemory,_In_ OrtExternalResourceImporterImpl * this_ptr,_In_ const OrtExternalMemoryHandle * mem_handle,_In_ const OrtExternalTensorDescriptor * tensor_desc,_Outptr_ OrtValue ** out_tensor)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a tensor backed by imported external memory.

The created tensor is a view over the imported memory and does not copy data.

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] mem_handle The imported external memory handle (EP casts to its derived type).
\param[in] tensor_desc Descriptor specifying tensor element type, shape, and optional offset.
\param[out] out_tensor Output parameter set to the created OrtValue containing the tensor.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535012"></a>

## OrtExternalResourceImporterImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 337 · prototype

```
OrtExternalResourceImporterImpl::ORT_API_T(bool,CanImportSemaphore,_In_ const OrtExternalResourceImporterImpl * this_ptr,_In_ OrtExternalSemaphoreType type)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Check if the implementation can import external semaphores of the given type.

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] type The type of external semaphore to check.
\return True if the semaphore type is supported.

\since Version 1.24.
```

<a id="sym-535013"></a>

## OrtExternalResourceImporterImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 354 · prototype

```
OrtExternalResourceImporterImpl::ORT_API2_STATUS(ImportSemaphore,_In_ OrtExternalResourceImporterImpl * this_ptr,_In_ const OrtExternalSemaphoreDescriptor * desc,_Outptr_ OrtExternalSemaphoreHandle ** out_handle)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Import an external semaphore.

The EP creates a derived type of OrtExternalSemaphoreHandle and returns a pointer to the base.
EP is responsible for the lifetime of the handle (release via ReleaseSemaphore).

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] desc Descriptor containing the external semaphore handle and type.
\param[out] out_handle Output parameter set to the created OrtExternalSemaphoreHandle (EP's derived type).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535014"></a>

## OrtExternalResourceImporterImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 368 · prototype

```
OrtExternalResourceImporterImpl::ORT_API_T(void,ReleaseSemaphore,_In_ OrtExternalResourceImporterImpl * this_ptr,_In_ OrtExternalSemaphoreHandle * handle)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release an imported external semaphore handle.

The EP deletes its derived type instance.

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] handle The OrtExternalSemaphoreHandle to release (EP casts to its derived type).

\since Version 1.24.
```

<a id="sym-535015"></a>

## OrtExternalResourceImporterImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 386 · prototype

```
OrtExternalResourceImporterImpl::ORT_API2_STATUS(WaitSemaphore,_In_ OrtExternalResourceImporterImpl * this_ptr,_In_ OrtExternalSemaphoreHandle * handle,_In_ OrtSyncStream * stream,_In_ uint64_t value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Wait on an external semaphore on the EP's stream.

Inserts a wait operation into the EP's stream that blocks until the semaphore
reaches the specified value.

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] handle The imported external semaphore (EP casts to its derived type).
\param[in] stream The OrtSyncStream to wait on.
\param[in] value The fence/semaphore value to wait for.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535016"></a>

## OrtExternalResourceImporterImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 406 · prototype

```
OrtExternalResourceImporterImpl::ORT_API2_STATUS(SignalSemaphore,_In_ OrtExternalResourceImporterImpl * this_ptr,_In_ OrtExternalSemaphoreHandle * handle,_In_ OrtSyncStream * stream,_In_ uint64_t value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Signal an external semaphore from the EP's stream.

Inserts a signal operation into the EP's stream that sets the semaphore
to the specified value when reached.

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.
\param[in] handle The imported external semaphore (EP casts to its derived type).
\param[in] stream The OrtSyncStream to signal from.
\param[in] value The fence/semaphore value to signal.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535017"></a>

## OrtExternalResourceImporterImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 423 · prototype

```
OrtExternalResourceImporterImpl::ORT_API_T(void,Release,_In_ OrtExternalResourceImporterImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release the OrtExternalResourceImporterImpl instance.

This is called by ORT when the OrtExternalResourceImporterImpl instance is no longer needed.
The implementation should release any resources held by the instance.

\param[in] this_ptr Pointer to the OrtExternalResourceImporterImpl instance.

\since Version 1.24.
```

<a id="sym-535018"></a>

## OrtKernelImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 538 · prototype

```
OrtKernelImpl::ORT_API2_STATUS(Compute,_In_ OrtKernelImpl * this_ptr,_In_ OrtKernelContext * context)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Computation function called to execute the kernel on an EP.

\note Implementation of this function is required.

\param[in] this_ptr The OrtKernelImpl instance.
\param[in] context The OrtKernelContext instance that provides access to the inputs and outputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535019"></a>

## OrtKernelImpl::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 548 · prototype

```
OrtKernelImpl::ORT_API_T(void,Release,_In_ OrtKernelImpl * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Called by ORT to release the OrtKernelImpl instance and its resources.

\note Implementation of this function is required.

\param[in] this_ptr The OrtKernelImpl instance.

\since Version 1.24.
```

<a id="sym-535020"></a>

## OrtKernelImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 602 · prototype

```
OrtKernelImpl::ORT_API2_STATUS(PrePackWeight,_In_ OrtKernelImpl * this_ptr,_In_ const OrtValue * tensor,_In_ int input_index,_Inout_ OrtAllocator * allocator,_In_opt_ OrtSharedPrePackedWeightCache * prepacked_weight_cache,_Out_ bool * is_packed)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Optional function to pre-pack a constant tensor (i.e., a weight) to the kernel's preferred data layout.

For example, a Conv kernel can define this function to pack input W to the channel-last data layout
before inference.

Pre-packing can operate in three different modes: no pre-packing mode, sharing mode, and non-sharing mode.
   1) No pre-packing mode: The kernel can forgo any weight pre-packing for the given `input_index` by setting
                           `is_packed` to false and returning a successful OrtStatus. In this mode, the kernel's
                           OrtKernelImpl::SetSharedPrePackedWeight() function is not called for that specific
                           `input_index`.
   2) Sharing mode: Sharing is allowed if the `prepacked_weight_cache` argument is not NULL and the EP stores
                    weight data in CPU-accessible memory. In this case, the kernel can optionally choose
                    to share the packed weight with other kernels that use the same weight
                    (compared by content hash). To do so, the kernel must allocate the packed weight with the
                    provided `allocator`, then it stores the packed weight data into `prepacked_weight_cache`
                    via SharedPrePackedWeightCache_StoreWeightData(), sets `is_packed` to true, and returns a
                    successful OrtStatus. ORT will subsequently call OrtKernelImpl::SetSharedPrePackedWeight()
                    to provide this kernel with the actual shared weight data, whose memory location could
                    differ (i.e., if shared data was allocated by a previously processed kernel).
   3) Non-sharing mode: In non-sharing mode, the `prepacked_weight_cache` argument is ignored. In this mode,
                        the implementation allocates the packed data with the provided `allocator`, sets
                        `is_packed` to true, and returns a successful OrtStatus. The kernel is ultimately
                        responsible for releasing the packed data for the weight with `allocator`.
                        ORT may release the original (unpacked) weight, which must not be accessed in
                        OrtKernelImpl::Compute(). Note that in this mode, the kernel's
                        OrtKernelImpl::SetSharedPrePackedWeight() function is not called by ORT for that specific
                        `input_index`.

\note This function is based on the internal OpKernel::PrePack() virtual function used within ORT.

\param[in] this_ptr The OrtKernelImpl instance.
\param[in] tensor The OrtValue instance representing the constant tensor (weight). Do not cache in the kernel.
\param[in] input_index The input index of the tensor in this kernel.
\param[in] allocator Allocator for allocating the pre-packed data. Its use is required in sharing mode and
                     recommended, but not required, in the non-sharing mode. This will be an allocator set by
                     the application for the session/environment (e.g., via CreateAndRegisterAllocator[V2]
                     or RegisterAllocator), or an allocator on the OrtEpDevice (read-only or default) otherwise.
                     The allocator remains valid throughout the lifetime of the OrtKernelImpl instance.
\param[in] prepacked_weight_cache May be NULL. If not NULL, the kernel may choose to share a packed weight by
                                  first storing it in the OrtSharedPrePackedWeightCache instance and then
                                  receiving the actual shared weight data in the call to
                                  OrtKernelImpl::SetSharedPrePackedWeight(). See the above description for
                                  "sharing mode".
\param[out] is_packed Output parameter that the implementation sets to true if the kernel packed the tensor data.

\snippet{doc} snippets.dox OrtStatus Return Value

\note Implementation of this function is optional. If not implemented (set to NULL), ORT assumes the kernel
      does not pre-pack weight data (i.e., `is_packed` defaults to false).

\since Version 1.24.
```

<a id="sym-535021"></a>

## OrtKernelImpl::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 640 · prototype

```
OrtKernelImpl::ORT_API2_STATUS(SetSharedPrePackedWeight,_In_ OrtKernelImpl * this_ptr,_In_reads_ (num_buffers)const void * const * buffer_data_ptrs,_In_reads_ (num_buffers)const size_t * buffer_data_sizes,_In_ size_t num_buffers,_In_ int input_index)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Optional function that receives data for a shared pre-packed weight from ORT.

ORT calls this function after calling OrtKernelImpl::PrePackWeight for a specific `input_index` if:
  - OrtKernelImpl::PrePackWeight set the output parameter `is_packed` to true.
  - OrtKernelImpl::PrePackWeight stored weight data to share into the provided OrtSharedPrePackedWeightCache
    parameter (`prepacked_weight_cache`) via the API SharedPrePackedWeightCache_StoreWeightData.

Refer to the description of the "sharing-mode" in the documentation for OrtKernelImpl::PrePackWeight().

\note ORT will not call this function for an `input_index` that a previous call to
      OrtKernelImpl::PrePackWeight() did not elect to pre-pack and share.

\note This function is based on the internal OpKernel::UseSharedPrePackedBuffers() virtual function used
      within ORT.

\param[in] this_ptr The OrtKernelImpl instance.
\param[in] buffer_data_ptrs An array of buffer data pointers that collectively hold the pre-packed data for a
                            single shared weight. The buffers are provided in the same order and with the same
                            contents (in a potentially different memory location) as the buffers
                            passed into SharedPrePackedWeightCache_StoreWeightData() within the
                            OrtKernelImpl::PrePackWeight() call for the same `input_index`.
\param[in] buffer_data_sizes An array of buffer byte sizes, one per element in `buffer_data_ptrs`.
\param[in] num_buffers The number of buffers used to store the data for the shared pre-packed weight.
                       Specifies the number of elements in the `buffer_data_ptrs` and `buffer_data_sizes` arrays.
\param[in] input_index The input index of the tensor in this kernel. This index identifies the identity of
                       the weight.

\snippet{doc} snippets.dox OrtStatus Return Value

\note Implementation of this function is generally optional. It is only required if OrtKernelImpl::PrePack()
      elects to share pre-packed weights.

\since Version 1.24.
```

<a id="sym-535022"></a>

## OrtLoopKernelHelper::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 679 · prototype

```
OrtLoopKernelHelper::ORT_API_T(void,Release,_In_ OrtLoopKernelHelper * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Called by ORT to release the OrtLoopKernelHelper instance and its resources.

\param[in] this_ptr The OrtLoopKernelHelper instance.

\since Version 1.24.
```

<a id="sym-535023"></a>

## OrtLoopKernelHelper::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 700 · prototype

```
OrtLoopKernelHelper::ORT_API2_STATUS(ConcatOutput,_In_ OrtLoopKernelHelper * this_ptr,_In_opt_ void * stream_handle,_In_reads_ (num_per_iteration_outputs)const OrtValue * const * per_iteration_outputs,_In_ size_t num_per_iteration_outputs,_Out_writes_bytes_all_ (output_size_in_bytes)void * output,_In_ size_t output_size_in_bytes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Helper function that concatenates OrtValue instances from each loop iteration into a single
        pre-allocated output buffer.

\note Implementing this function is required for all Loop opset versions.

\param[in] this_ptr The OrtLoopKernelHelper instance.
\param[in] stream_handle Optional native stream handle that enables asynchronous operations. May be NULL.
\param[in] per_iteration_outputs Array of OrtValue instances from each iteration. All OrtValue elements have the
                                 same shape.
\param[in] num_per_iteration_outputs The number of OrtValue* elements in the `per_iteration_outputs` array.
\param[out] output The pre-allocated output buffer. Memory is allocated on the device for the EP running the
                   Loop node.
\param[in] output_size_in_bytes The size in bytes of the `output` buffer. It is guaranteed to be large enough
                                to hold the concatenated data of each element in `per_iteration_outputs`.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535024"></a>

## OrtScanKernelHelper::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 722 · prototype

```
OrtScanKernelHelper::ORT_API_T(void,Release,_In_ OrtScanKernelHelper * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Called by ORT to release the OrtScanKernelHelper instance and its resources.

\param[in] this_ptr The OrtScanKernelHelper instance.

\since Version 1.24.
```

<a id="sym-535025"></a>

## OrtScanKernelHelper::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 741 · prototype

```
OrtScanKernelHelper::ORT_API2_STATUS(Transpose,_In_ OrtScanKernelHelper * this_ptr,_In_reads_ (num_permutation_elems)const size_t * permutation,_In_ size_t num_permutation_elems,_In_ const OrtValue * input,_In_opt_ OrtSyncStream * stream,_Inout_ OrtValue * output)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Helper function that transposes an OrtValue instance during execution of a Scan kernel.

\note Called for Scan (opset >= 9) when the 'scan_input_axes' or 'scan_output_axes' attributes contain
      non-zero values. Implementing this function is required for Scan opset versions >= 9.

\param[in] this_ptr The OrtScanKernelHelper instance.
\param[in] permutation An array of integers that defines how the input tensor's axes should be permuted.
\param[in] num_permutation_elems The number of integer elements in the `permutation` array.
\param[in] input The input OrtValue tensor to transpose.
\param[in] stream An optional OrtSyncStream instance to be used for asynchronous operations. May be NULL.
\param[out] output The pre-allocated output OrtValue instance into which to store the results of the
                   transpose operation. Must not be released as it is owned by ORT.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535026"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 765 · prototype

```
OrtEpApi::ORT_API2_STATUS(CreateEpDevice,_In_ OrtEpFactory * ep_factory,_In_ const OrtHardwareDevice * hardware_device,_In_opt_ const OrtKeyValuePairs * ep_metadata,_In_opt_ const OrtKeyValuePairs * ep_options,_Out_ OrtEpDevice ** ep_device)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtEpDevice for the EP and an OrtHardwareDevice.
\param[in] ep_factory Execution provider factory that is creating the instance.
\param[in] hardware_device Hardware device that the EP can utilize.
\param[in] ep_metadata Optional OrtKeyValuePairs instance for execution provider metadata that may be used
                       during execution provider selection and passed to CreateEp.
                       ep_device will copy this instance and the user should call ReleaseKeyValuePairs.
\param[in] ep_options  Optional OrtKeyValuePairs instance for execution provider options that will be added
                       to the Session configuration options if the execution provider is selected.
                       ep_device will copy this instance and the user should call ReleaseKeyValuePairs.
\param ep_device OrtExecutionDevice that is created.

\since Version 1.22.
```

<a id="sym-535027"></a>

## OrtEpApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 771 · prototype

```
OrtEpApi::ORT_CLASS_RELEASE(EpDevice)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-535028"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 790 · prototype

```
OrtEpApi::ORT_API2_STATUS(EpGraphSupportInfo_AddNodesToFuse,_In_ OrtEpGraphSupportInfo * graph_support_info,_In_reads_ (num_nodes)const OrtNode * const * nodes,_In_ size_t num_nodes,_In_opt_ const OrtNodeFusionOptions * node_fusion_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Specify nodes that are supported by an OrtEp and should be fused into one node.

Because the nodes will be fused into one "fused node", there must not exist an unsupported node in
a path between two of the provided nodes. Otherwise, the graph will become invalid.

This function can be called multiple times. A subsequent call to this function will force the next set of
nodes to be fused into a different node.

\param[in] graph_support_info OrtEpGraphSupportInfo instance to which to add the supported nodes.
\param[in] nodes Array of nodes supported by the EP that should be fused/compiled.
\param[in] num_nodes The number of supported nodes.
\param[in] node_fusion_options Optional node fusion options. Ignored if set to NULL.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535029"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 803 · prototype

```
OrtEpApi::ORT_API2_STATUS(EpGraphSupportInfo_AddSingleNode,_In_ OrtEpGraphSupportInfo * graph_support_info,_In_ const OrtNode * node)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Specify a node that is supported by an OrtEp and should be run with a registered EP kernel.

\param[in] graph_support_info OrtEpGraphSupportInfo instance to which to add the supported node.
\param[in] node The supported OrtNode instance.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535030"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 817 · prototype

```
OrtEpApi::ORT_API_T(const char *,NodeComputeContext_NodeName,_In_ const OrtNodeComputeContext * context)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Query a OrtNodeComputeContext for the name of the node that encapsulates the compiled/fused node.

Used in OrtNodeComputeInfo::CreateComputeState().

\param[in] context The OrtNodeComputeContext instance to query.
\return The node's name.

\note Returned string is owned by ORT and valid only while OrtNodeComputeInfo::CreateComputeState() is called.

\since Version 1.23.
```

<a id="sym-535031"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 841 · prototype

```
OrtEpApi::ORT_API2_STATUS(EpDevice_AddAllocatorInfo,_In_ OrtEpDevice * ep_device,_In_ const OrtMemoryInfo * allocator_memory_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Register an allocator with the OrtEpDevice.

This allows an EP to provide OrtMemoryInfo for DEFAULT and HOST_ACCESSIBLE memory type as needed.
The registered values will be used in calls to OrtEpFactory::CreateAllocator to ensure the required allocator/s
are available for EP usage.

Multiple calls for the same entry type will replace a previous entry.

Available entries:
  - OrtDeviceAllocator with type of OrtDeviceMemoryType_DEFAULT
  - OrtDeviceAllocator with type of OrtDeviceMemoryType_HOST_ACCESSIBLE
  - OrtReadOnlyAllocator with type of OrtDeviceMemoryType_DEFAULT
    - if provided this allocator will only be used to copy initializers to the device the EP uses.
      ORT will use the OrtDeviceAllocator if not provided.

\param[in] ep_device The OrtEpDevice instance to register the OrtMemoryInfo with.
\param[in] allocator_memory_info The OrtMemoryInfo information for the allocator.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535032"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 854 · prototype

```
OrtEpApi::ORT_API_T(const OrtMemoryDevice *,MemoryInfo_GetMemoryDevice,_In_ const OrtMemoryInfo * memory_info)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the OrtMemoryDevice from an OrtMemoryInfo instance.

This is required for OrtDataTransferImpl (which implements onnxruntime::IDataTransfer) where the OrtMemoryDevice
is used in the CanCopy and CopyTensors functions.

\param[in] memory_info The OrtMemoryInfo instance to get the memory device from.
\return The OrtMemoryDevice associated with the OrtMemoryInfo instance.

\since Version 1.23.
```

<a id="sym-535033"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 863 · prototype

```
OrtEpApi::ORT_API_T(const OrtMemoryDevice *,Value_GetMemoryDevice,_In_ const OrtValue * value)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the OrtMemoryDevice from an OrtValue instance if it contains a Tensor.

\param[in] value The OrtValue instance to get the memory device from.
\return Memory device if OrtValue contains a Tensor, nullptr otherwise.

\since Version 1.23.
```

<a id="sym-535034"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 876 · prototype

```
OrtEpApi::ORT_API_T(bool,MemoryDevice_AreEqual,_In_ const OrtMemoryDevice * a,_In_ const OrtMemoryDevice * b)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Compare two OrtMemoryDevice instances for equality.

This is used to check if two memory devices are the same.
Used to implement DataTransferImpl::CanCopy.

\param[in] a The first OrtMemoryDevice instance to compare.
\param[in] b The second OrtMemoryDevice instance to compare.
\return True if the two OrtMemoryDevice instances are equal, false otherwise.

\since Version 1.23.
```

<a id="sym-535035"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 885 · prototype

```
OrtEpApi::ORT_API_T(OrtMemoryInfoDeviceType,MemoryDevice_GetDeviceType,_In_ const OrtMemoryDevice * memory_device)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the OrtMemoryInfoDeviceType value from an OrtMemoryDevice instance.

\param[in] memory_device OrtMemoryDevice instance.
\return The OrtMemoryInfoDeviceType value.

\since Version 1.23.
```

<a id="sym-535036"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 894 · prototype

```
OrtEpApi::ORT_API_T(OrtDeviceMemoryType,MemoryDevice_GetMemoryType,_In_ const OrtMemoryDevice * memory_device)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the OrtDeviceMemoryType value from an OrtMemoryDevice instance.

\param[in] memory_device OrtMemoryDevice instance.
\return The OrtDeviceMemoryType value.

\since Version 1.23.
```

<a id="sym-535037"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 907 · prototype

```
OrtEpApi::ORT_API_T(uint32_t,MemoryDevice_GetVendorId,_In_ const OrtMemoryDevice * memory_device)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the vendor ID from an OrtMemoryDevice instance.

The vendor ID is used to identify the vendor of the device, and is typically set to the PCI vendor ID.

If the device is not vendor specific (e.g. CPU memory) the vendor ID is set to 0.

\param[in] memory_device OrtMemoryDevice instance.
\return The vendor ID value.

\since Version 1.23.
```

<a id="sym-535038"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 916 · prototype

```
OrtEpApi::ORT_API_T(uint32_t,MemoryDevice_GetDeviceId,_In_ const OrtMemoryDevice * memory_device)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the device ID from an OrtMemoryDevice instance.

\param[in] memory_device OrtMemoryDevice instance.
\return The device ID.

\since Version 1.23.
```

<a id="sym-535039"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 929 · prototype

```
OrtEpApi::ORT_API_T(const OrtSyncStreamImpl *,SyncStream_GetImpl,_In_ const OrtSyncStream * stream)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the OrtSyncStreamImpl associated with an OrtSyncStream instance.

This allows an the plugin library to connect its OrtSyncStreamImpl instance with an OrtSyncStream if needed.

\param[in] stream The OrtSyncStream instance to find an OrtSyncStreamImpl for.
\return The associated OrtSyncStreamImpl if found. nullptr otherwise.

\since Version 1.23.

\remarks There should always be an OrtSyncStreamImpl associated with an OrtSyncStream instance that the EP gets.
```

<a id="sym-535040"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 938 · prototype

```
OrtEpApi::ORT_API_T(uint64_t,SyncStream_GetSyncId,_In_ const OrtSyncStream * stream)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the current sync ID for a stream.

\param[in] stream The OrtSyncStream to get the sync ID for.
\return Current sync ID.

\since Version 1.23.
```

<a id="sym-535041"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 950 · prototype

```
OrtEpApi::ORT_API_T(uint64_t,GetSyncIdForLastWaitOnSyncStream,_In_ const OrtSyncStream * producer_stream,_In_ const OrtSyncStream * consumer_stream)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the sync ID for the last time the consumer_stream waited on the producer_stream.

When two streams are synchronized, the sync id represents the event used in that synchronization.

\param[in] producer_stream The OrtSyncStream that produced the data.
\param[in] consumer_stream The OrtSyncStream that waited on the producer_stream.
\return ID for last sync. 0 if no sync has occurred between the two streams.

\since Version 1.23.
```

<a id="sym-535042"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 971 · prototype

```
OrtEpApi::ORT_API2_STATUS(CreateHardwareDevice,_In_ OrtHardwareDeviceType type,_In_ uint32_t vendor_id,_In_ uint32_t device_id,_In_ const char * vendor_name,_In_opt_ const OrtKeyValuePairs * metadata,_Out_ OrtHardwareDevice ** hardware_device)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtHardwareDevice.

\note Called within OrtEpFactory::GetSupportedDevices to create a new hardware device (e.g., virtual).

\param[in] type The hardware device type.
\param[in] vendor_id The hardware device's vendor identifier.
\param[in] device_id The hardware device's identifier.
\param[in] vendor_name The hardware device's vendor name as a null-terminated string. Copied by ORT.
\param[in] metadata Optional OrtKeyValuePairs instance for hardware device metadata that may be queried by
                    applications via OrtApi::GetEpDevices().
                    Refer to onnxruntime_ep_device_ep_metadata_keys.h for common OrtHardwareDevice metadata keys.
\param[out] hardware_device Output parameter set to the new OrtHardwareDevice instance that is created.
                            Must be release with ReleaseHardwareDevice().

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535043"></a>

## OrtEpApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 978 · prototype

```
OrtEpApi::ORT_CLASS_RELEASE(HardwareDevice)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-535044"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 992 · prototype

```
OrtEpApi::ORT_API2_STATUS(CreateKernelRegistry,_Outptr_ OrtKernelRegistry ** kernel_registry)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Creates an empty kernel registry. A kernel registry contains kernel creation information for
every operator kernel supported by an EP.

\remarks Refer to OrtEp::GetKernelRegistry, which returns an EP's kernel registry to ORT.

\param[out] kernel_registry Output parameter set to the new OrtKernelRegistry instance.
                            Must be released with OrtEpApi::ReleaseKernelRegistry.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535045"></a>

## OrtEpApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 994 · prototype

```
OrtEpApi::ORT_CLASS_RELEASE(KernelRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-535046"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1009 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelRegistry_AddKernel,_In_ OrtKernelRegistry * kernel_registry,_In_ const OrtKernelDef * kernel_def,_In_ OrtKernelCreateFunc kernel_create_func,_In_ void * kernel_create_func_state)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Adds kernel creation information for a supported operator kernel to the given kernel registry.

\remarks Refer to OrtEp::GetKernelRegistry, which returns an EP's kernel registry to ORT.

\param[in] kernel_registry The OrtKernelRegistry instance.
\param[in] kernel_def The kernel definition, which includes operator type, version, EP name, type constraints, etc.
\param[in] kernel_create_func Function that creates an instance of the operator kernel as a OrtKernelImpl instance.
\param[in] kernel_create_func_state Custom state passed to the kernel creation function. Can be null.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535047"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1022 · prototype

```
OrtEpApi::ORT_API2_STATUS(CreateKernelDefBuilder,_Outptr_ OrtKernelDefBuilder ** kernel_def_builder_out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Creates a kernel definition builder used to create instances of OrtKernelDef.

\param[out] kernel_def_builder_out Output parameter set to the new OrtKernelDefBuilder instance.
                                   Must be released with OrtEpApi::ReleaseKernelDefBuilder().

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535048"></a>

## OrtEpApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1024 · prototype

```
OrtEpApi::ORT_CLASS_RELEASE(KernelDefBuilder)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-535049"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1035 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_SetOperatorType,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_ const char * op_type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the kernel's operator type.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] op_type A null-terminated string representing the operator type.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535050"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1047 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_SetDomain,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_ const char * domain)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the kernel's domain.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] domain A null-terminated string representing the operator's domain.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535051"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1061 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_SetSinceVersion,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_ int since_version_start,_In_ int since_version_end)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the kernel's opset version range that is supported.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] since_version_start The starting opset version that is supported.
\param[in] since_version_end The ending opset version (inclusive) that is supported.
                             Can be set equal to the starting version to indicate that only one
                             version is supported.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535052"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1073 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_SetExecutionProvider,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_ const char * ep_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the name of the kernel's intended execution provider.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] ep_name A null-terminated string representing the execution provider's name.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535053"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1086 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_SetInputMemType,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_ size_t input_index,_In_ OrtMemType mem_type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the memory type for a kernel input.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] input_index The index of the input.
\param[in] mem_type The input's memory type.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535054"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1099 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_SetOutputMemType,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_ size_t output_index,_In_ OrtMemType mem_type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the memory type for a kernel output.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] output_index The index of the output.
\param[in] mem_type The output's memory type.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535055"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1114 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_AddTypeConstraint,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_ const char * arg_name,_In_reads_ (num_types)const OrtDataType * const * types,_In_ size_t num_types)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Adds type constraints for a kernel argument represented as a string (e.g., "T").

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] arg_name A null-terminated string representing the argument to constrain (e.g., "T").
\param[in] types Array of OrtDataType instances representing allowed types for the argument.
                 Must contain `num_types` elements.
\param[in] num_types The number of OrtDataType elements in the `types` array.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535056"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1133 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_AddInputOutputAliases,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_reads_ (num_io_indices)int const * input_indices,_In_reads_ (num_io_indices)int const * output_indices,_In_ size_t num_io_indices)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Adds aliases for the given input and output pairs.

\note Used for operators like Identity and Reshape to allow ORT to reuse the input buffer for the output
      without modification.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] input_indices Array of input indices. Array must contain `num_io_indices` elements.
\param[in] output_indices Array of output indices. Each output index is aliased with a corresponding
                          input index in `input_indices`. Array must contain `num_io_indices` elements.
\param[in] num_io_indices The number of input/output index pairs to alias.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535057"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1153 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_AddInputOutputMutableAliases,_In_ OrtKernelDefBuilder * kernel_def_builder,_In_reads_ (num_io_indices)int const * input_indices,_In_reads_ (num_io_indices)int const * output_indices,_In_ size_t num_io_indices)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Adds mutable aliases for the given input and output pairs.

\note Allows ORT to reuse and *modify* an input buffer (in-place) for the output buffer.
      This is also known as "MayInplace" within the ORT codebase.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[in] input_indices Array of input indices. Array must contain `num_io_indices` elements.
\param[in] output_indices Array of output indices. Each output index is aliased with a corresponding
                          input index in `input_indices`. Array must contain `num_io_indices` elements.
\param[in] num_io_indices The number of input/output index pairs to alias.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535058"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1167 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDefBuilder_Build,_In_ OrtKernelDefBuilder * kernel_def_builder,_Outptr_ OrtKernelDef ** kernel_def_out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Creates a OrtKernelDef instance from the given kernel definition builder.

\param[in] kernel_def_builder The OrtKernelDefBuilder instance.
\param[out] kernel_def_out The new OrtKernelDef instance.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535059"></a>

## OrtEpApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1170 · prototype

```
OrtEpApi::ORT_CLASS_RELEASE(KernelDef)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-535060"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1179 · prototype

```
OrtEpApi::ORT_API_T(const char *,KernelDef_GetOperatorType,_In_ const OrtKernelDef * kernel_def)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Returns the operator type from the kernel definition.

\param[in] kernel_def The OrtKernelDef instance.
\return A null-terminated string representing the operator type.

\since Version 1.24.
```

<a id="sym-535061"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1188 · prototype

```
OrtEpApi::ORT_API_T(const char *,KernelDef_GetDomain,_In_ const OrtKernelDef * kernel_def)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Returns the operator's domain from the kernel definition.

\param[in] kernel_def The OrtKernelDef instance.
\return A null-terminated string representing the operator's domain.

\since Version 1.24.
```

<a id="sym-535062"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1200 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDef_GetSinceVersion,_In_ const OrtKernelDef * kernel_def,_Out_ int * start_version,_Out_ int * end_version)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets the kernel's opset version range that is supported.

\param[in] kernel_def The OrtKernelDef instance.
\param[out] start_version Output parameter set to the starting opset version that is supported.
\param[out] end_version Output parameter set to the ending opset version (inclusive) that is supported.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535063"></a>

## OrtEpApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1210 · prototype

```
OrtEpApi::ORT_API_T(const char *,KernelDef_GetExecutionProvider,_In_ const OrtKernelDef * kernel_def)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Returns the name of the kernel's intended execution provider.

\param[in] kernel_def The OrtKernelDef instance.
\return A null-terminated string representing the name of the execution provider.

\since Version 1.24.
```

<a id="sym-535064"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1222 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDef_GetInputMemType,_In_ const OrtKernelDef * kernel_def,_In_ size_t input_index,_Out_ OrtMemType * mem_type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets the memory type for a kernel input.

\param[in] kernel_def The OrtKernelDef instance.
\param[in] input_index The index of the input.
\param[out] mem_type Output parameter set to the input's memory type.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535065"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1235 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelDef_GetOutputMemType,_In_ const OrtKernelDef * kernel_def,_In_ size_t output_index,_Out_ OrtMemType * mem_type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets the memory type for a kernel output.

\param[in] kernel_def The OrtKernelDef instance.
\param[in] output_index The index of the output.
\param[out] mem_type Output parameter set to the output's memory type.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535066"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1247 · prototype

```
OrtEpApi::ORT_API2_STATUS(GetTensorDataType,_In_ ONNXTensorElementDataType elem_type,_Outptr_ const OrtDataType ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets the OrtDataType that represents the data type for a tensor of the given element type.

\param[in] elem_type The tensor's element type.
\param[out] out Output parameter set to the OrtDataType. Owned by ORT and must not be released.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535067"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1265 · prototype

```
OrtEpApi::ORT_API2_STATUS(EpGraphSupportInfo_LookUpKernel,_In_ OrtEpGraphSupportInfo * graph_support_info,_In_ const OrtNode * node,_Outptr_result_maybenull_ const OrtKernelDef ** out_kernel_def)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets the kernel definition for a given node, if any exists for the calling execution provider.

Used within OrtEp::GetCapability() to get the registered kernel definition for the given node.
The kernel definition is set to NULL if there is no registered kernel definition for the node
and execution provider.

\param[in] graph_support_info The OrtEpGraphSupportInfo instance to query.
\param[in] node The node for which to look up a kernel definition.
\param[out] out_kernel_def Output parameter set to the OrtKernelDef or NULL.
                           Owned by ORT and must not be released.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535068"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1292 · prototype

```
OrtEpApi::ORT_API2_STATUS(SharedPrePackedWeightCache_StoreWeightData,_In_ OrtSharedPrePackedWeightCache * prepacked_weight_cache,_In_reads_ (num_buffers)void ** buffer_data_ptrs,_In_reads_ (num_buffers)size_t * buffer_data_sizes,_In_ size_t num_buffers)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets one or more data buffers that collectively hold the pre-packed data for a single shared weight.

\note Used within the implementation of OrtKernelImpl::PrePackWeight() when the kernel wants to share pre-packed
      weight data with other kernels. The buffer data MUST be allocated with the OrtAllocator provided to
      OrtKernelImpl::PrePack.

\note Ownership of weight data transfers to the OrtSharedPrePackedWeightCache instance on success.
      If this function returns an error status, the caller retains ownership of the weight data.

\note Subsequent calls with the same OrtSharedPrePackedWeightCache instance release and replace the old data.

\param[in] prepacked_weight_cache The OrtSharedPrePackedWeightCache instance.
\param[in] buffer_data_ptrs An array of buffer data pointers that collectively hold the pre-packed data for a
                            single shared weight. Note that sometimes a single weight may have multiple pre-packed
                            buffers and it is up to the kernel implementation to determine how to split the data
                            into multiple buffers (if desired).
\param[in] buffer_data_sizes An array of buffer byte sizes, one per element in `buffer_data_ptrs`.
\param[in] num_buffers The number of buffers used to store the data for the shared pre-packed weight.
                       Specifies the number of elements in the `buffer_data_ptrs` and `buffer_data_sizes` arrays.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535069"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1307 · prototype

```
OrtEpApi::ORT_API2_STATUS(KernelInfo_GetEp,_In_ const OrtKernelInfo * info,_Outptr_ const OrtEp ** ep)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the OrtEp instance to which the node is assigned from the OrtKernelInfo.

\note Used within OrtKernelImpl implementations to obtain a reference to the OrtEp.

\param[in] info The ::OrtKernelInfo instance.
\param[out] ep Output parameter set to the OrtEp instance associated with the OrtKernelInfo.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-535070"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1325 · prototype

```
OrtEpApi::ORT_API2_STATUS(DeviceEpIncompatibilityDetails_SetDetails,_Inout_ OrtDeviceEpIncompatibilityDetails * details,_In_ uint32_t reasons_bitmask,_In_ int32_t error_code,_In_opt_z_ const char * notes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set the details of an OrtDeviceEpIncompatibilityDetails instance.

Used by execution provider factories to set incompatibility details in their
GetHardwareDeviceIncompatibilityDetails implementation. ORT creates and initializes the object
before passing it to the EP, so calling this function is optional. The EP uses this function
to set incompatibility information when the device is not compatible.

\param[in,out] details The OrtDeviceEpIncompatibilityDetails instance to update.
\param[in] reasons_bitmask Bitmask of OrtDeviceEpIncompatibilityReason values. (0 = no incompatibility).
\param[in] error_code Optional EP-specific error code (0 = no error).
\param[in] notes Optional human-readable notes. Can be null.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535071"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1358 · prototype

```
OrtEpApi::ORT_API2_STATUS(CreateIfKernel,_In_ const OrtKernelInfo * kernel_info,_Outptr_ OrtKernelImpl ** kernel_out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Creates an OrtKernelImpl instance for an If operator.

Control flow operators require access to ORT session internals to orchestrate subgraph operations.
This function allows an EP to create a properly configured OrtKernelImpl with access to ORT internals that
the EP can add to its kernel registry.

An EP is required to create an OrtKernelDef that keeps input[0] ('cond') on the CPU (i.e., OrtMemTypeCPUInput)
as this input is used by CPU logic. The output should remain on the device (i.e., OrtMemTypeDefault), which is
the default setting, to avoid copying to/from CPU.

Example kernel definition (CXX API):
    Ort::KernelDef kernel_def = Ort::KernelDefBuilder()
                                    .SetDomain("").SetOperatorType("If").SetSinceVersion(21, 22)
                                    .SetExecutionProvider("MyEp")
                                    .SetInputMemType(0, OrtMemTypeCPUInput) // 'cond' on CPU
                                    .SetOutputMemType(0, OrtMemTypeDefault) // output on EP device
                                    .AddTypeConstraint("B", ...)
                                    .AddTypeConstraint("V", ...).Build();

\param[in] kernel_info The ::OrtKernelInfo instance for an If node. This function returns error ORT_FAIL
                       if the opset version specified by `kernel_info` is unsupported.
\param[out] kernel_out Output parameter set to the OrtKernelImpl instance for the If node.
                       Must be released via ::ReleaseKernelImpl, unless ownership is transferred
                       to ORT (see OrtKernelCreateFunc and ::KernelRegistry_AddKernel()).

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-535072"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1394 · prototype

```
OrtEpApi::ORT_API2_STATUS(CreateLoopKernel,_In_ const OrtKernelInfo * kernel_info,_In_ OrtLoopKernelHelper * helper,_Outptr_ OrtKernelImpl ** kernel_out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Creates an OrtKernelImpl instance for a Loop operator.

Control flow operators require access to ORT session internals to orchestrate subgraph operations.
This function allows an EP to create a properly configured OrtKernelImpl with access to ORT internals that
the EP can add to its kernel registry.

An EP is required to create an OrtKernelDef that keeps input[0] ('M') and input[1] ('cond') on the CPU
(i.e., OrtMemTypeCPUInput) as these inputs are used by CPU logic. Input[2] ('v_initial') and the output should
remain on the device (i.e., OrtMemTypeDefault), which is the default setting, to avoid copying to/from CPU.

Example kernel definition (CXX API):
    Ort::KernelDef kernel_def = Ort::KernelDefBuilder()
                                    .SetDomain("").SetOperatorType("Loop").SetSinceVersion(21, 22)
                                    .SetExecutionProvider("MyEp")
                                    .SetInputMemType(0, OrtMemTypeCPUInput) // 'M' on CPU
                                    .SetInputMemType(1, OrtMemTypeCPUInput) // 'cond' on CPU
                                    .SetInputMemType(2, OrtMemTypeDefault) // 'v_initial' on EP device
                                    .SetOutputMemType(0, OrtMemTypeDefault) // output on EP device
                                    .AddTypeConstraint("I", ...)
                                    .AddTypeConstraint("B", ...)
                                    .AddTypeConstraint("V", ...).Build();

\param[in] kernel_info The ::OrtKernelInfo instance for a Loop node. This function returns error ORT_FAIL
                       if the opset version specified by `kernel_info` is unsupported.
\param[in] helper A OrtLoopKernelHelper instance that contains helper functions that ORT calls during kernel
                  execution to operate on tensors allocated with the EP's device memory.
                  ORT will call OrtLoopKernelHelper::Release() to release the helper and its resources.
\param[out] kernel_out Output parameter set to the OrtKernelImpl instance for the Loop node.
                       Must be released via ::ReleaseKernelImpl, unless ownership is transferred
                       to ORT (see OrtKernelCreateFunc and ::KernelRegistry_AddKernel()).

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-535073"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1426 · prototype

```
OrtEpApi::ORT_API2_STATUS(CreateScanKernel,_In_ const OrtKernelInfo * kernel_info,_In_ OrtScanKernelHelper * helper,_Outptr_ OrtKernelImpl ** kernel_out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Creates an OrtKernelImpl instance for a Scan operator. Does not support opset versions older than 9.

Control flow operators require access to ORT session internals to orchestrate subgraph operations.
This function allows an EP to create a properly configured OrtKernelImpl with access to ORT internals that
the EP can add to its kernel registry.

It is recommended that an EP create an OrtKernelDef that keeps the inputs and outputs on the EP's
device (i.e., OrtMemTypeDefault), which is the default setting, to avoid copying to/from CPU.

Example kernel definition (CXX API):
    Ort::KernelDef kernel_def = Ort::KernelDefBuilder()
                                    .SetDomain("").SetOperatorType("Scan").SetSinceVersion(21, 22)
                                    .SetExecutionProvider("MyEp")
                                    .SetInputMemType(0, OrtMemTypeDefault) // input[0] on EP device
                                    .SetOutputMemType(0, OrtMemTypeDefault) // output[0] on EP device
                                    .AddTypeConstraint("V", ...).Build();

\param[in] kernel_info The ::OrtKernelInfo instance for a Scan node. This function returns error ORT_FAIL
                       if the opset version specified by `kernel_info` is unsupported.
\param[in] helper A OrtScanKernelHelper instance that contains helper functions that ORT calls during kernel
                  execution to operate on tensors allocated with the EP's device memory.
                  ORT will call OrtScanKernelHelper::Release() to release the helper and its resources.
\param[out] kernel_out Output parameter set to the OrtKernelImpl instance for the Scan node.
                       Must be released via ::ReleaseKernelImpl, unless ownership is transferred
                       to ORT (see OrtKernelCreateFunc and ::KernelRegistry_AddKernel()).

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-535074"></a>

## OrtEpApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1429 · prototype

```
OrtEpApi::ORT_CLASS_RELEASE(KernelImpl)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-535075"></a>

## OrtEpApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1446 · prototype

```
OrtEpApi::ORT_API2_STATUS(GetEnvConfigEntries,_Outptr_ OrtKeyValuePairs ** config_entries)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets a new OrtKeyValuePairs instance containing a copy of all configuration entries set on the environment.

\note An application provides environment-level configuration options for execution provider libraries by
      using keys with the prefix 'ep_factory.\\<ep_name\\>.'. Ex: the key 'ep_factory.my_ep.some_ep_key' represents
      a key named 'some_ep_key' that is meant to be consumed by an execution provider named 'my_ep'. Refer to
      the specific execution provider's documentation for valid keys and values.

\note Refer to onnxruntime_env_config_keys.h for common configuration entry keys and their supported values.

\param[out] config_entries Output parameter set to the OrtKeyValuePairs instance containing all configuration entries.
                Must be released via OrtApi::ReleaseKeyValuePairs.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-535076"></a>

## OrtEp::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1487 · prototype

```
OrtEp::ORT_API_T(const char *,GetName,_In_ const OrtEp * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the execution provider name.

The returned string should be a null-terminated, UTF-8 encoded string. ORT will copy it.

\param[in] this_ptr The OrtEp instance.
\return The execution provider name.

\since Version 1.22.
```

<a id="sym-535077"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1505 · prototype

```
OrtEp::ORT_API2_STATUS(GetCapability,_In_ OrtEp * this_ptr,_In_ const OrtGraph * graph,_Inout_ OrtEpGraphSupportInfo * graph_support_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get information about the nodes supported by the OrtEp instance.

IMPORTANT: This is not the final version of this API function. This is currently experimental but will
be stabilized by the ONNX Runtime 1.23 release.

\param[in] this_ptr The OrtEp instance.
\param[in] graph The OrtGraph instance for which to populate node support. The OrtGraph could be a nested subgraph
                 contained by a node (e.g., an If or Loop node). ONNX Runtime calls this function separately
                 for each nested subgraph.
\param[inout] graph_support_info OrtEpGraphSupportInfo instance that the implementer must fill out in order to
                                 specify the supported nodes.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535078"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1548 · prototype

```
OrtEp::ORT_API2_STATUS(Compile,_In_ OrtEp * this_ptr,_In_ const OrtGraph ** graphs,_In_ const OrtNode ** fused_nodes,_In_ size_t count,_Out_writes_all_ (count)OrtNodeComputeInfo ** node_compute_infos,_Out_writes_ (count)OrtNode ** ep_context_nodes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Compile OrtGraph instances assigned to the OrtEp. Implementer must set a OrtNodeComputeInfo instance
for each OrtGraph in order to define its computation function.

If the session is configured to generate a pre-compiled model, the execution provider must return EPContext nodes,
as OrtNode instances, that ONNX Runtime uses to create a pre-compiled model, known as an "EPContext model".
An EPContext model contains EPContext nodes. Each EPContext node encapsulates the pre-compiled binary data for a
OrtGraph compiled for a specific execution provider. For more details about the EPContext design, refer to:
 \htmlonly
 <a href="https://onnxruntime.ai/docs/execution-providers/EP-Context-Design.html">EPContext design document.</a>
 \endhtmlonly

\param[in] this_ptr The OrtEp instance.
\param[in] graphs Array of `count` OrtGraph instances to compile. Each graph contains only the nodes for
                  which the execution provider indicated support. Nested subgraphs contained by a
                  node, such as an If or Loop, have separate OrtGraph instances.
\param[in] fused_nodes Array of `count` fused nodes that will replace the compiled graphs.
                       Each fused node is an OrtNode initialized with the intended fused node name and
                       input/output information.
\param[in] count The number of OrtGraph instances to compile.
\param[out] node_compute_infos Array of `count` OrtNodeComputeInfo instances that define each OrtGraph instance's
                               computation function. The implementer allocates the OrtNodeComputeInfo instances.
                               ORT calls ReleaseNodeComputeInfos() to release multiple instances in a batch.
\param[out] ep_context_nodes Output array of `count` OrtNode instances, each representing an EPContext
                             node for a compiled OrtGraph. The execution provider must use
                             OrtModelEditorApi::CreateNode to create the OrtNode instances. ONNX Runtime takes
                             ownership of the OrtNode instances, so the execution provider must NOT call
                             OrtApi::ReleaseNode. Should be ignored if the session is not configured to generate an
                             EPContext model.

\snippet{doc} snippets.dox OrtStatus Return Value

\note Do NOT cache the provided OrtGraph instances in any of the OrtNodeComputeInfo functions because the
      graphs are only valid for the duration of the call to Compile. Any graph/node/input/output
      names that are needed by the OrtNodeComputeInfo functions must be copied and stored by the OrtEp.

\note As of version 1.24, implementation of this function is optional if the EP does not compile nodes and
      uses a kernel registry instead.

\since Version 1.23.
```

<a id="sym-535079"></a>

## OrtEp::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1564 · prototype

```
OrtEp::ORT_API_T(void,ReleaseNodeComputeInfos,_In_ OrtEp * this_ptr,OrtNodeComputeInfo ** node_compute_infos,_In_ size_t num_node_compute_infos)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release OrtNodeComputeInfo instances.

\param[in] this_ptr The OrtEp instance.
\param[inout] node_compute_infos The OrtNodeComputeInfo instances to release.
\param[in] num_node_compute_infos The number of OrtNodeComputeInfo instances.

\note As of version 1.24, implementation of this function is optional if the EP does not compile nodes and
      uses a kernel registry instead.

\since Version 1.23.
```

<a id="sym-535080"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1580 · prototype

```
OrtEp::ORT_API2_STATUS(GetPreferredDataLayout,_In_ OrtEp * this_ptr,_Out_ OrtEpDataLayout * preferred_data_layout)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the EP's preferred data layout.

\note Implementation of this function is optional.
      If not implemented, ORT will assume that this EP prefers the data layout `OrtEpDataLayout::NCHW`.

\param[in] this_ptr The OrtEp instance.
\param[out] preferred_data_layout The EP's preferred data layout.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535081"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1604 · prototype

```
OrtEp::ORT_API2_STATUS(ShouldConvertDataLayoutForOp,_In_ OrtEp * this_ptr,_In_z_ const char * domain,_In_z_ const char * op_type,_In_ OrtEpDataLayout target_data_layout,_Outptr_ int * should_convert)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Given an op with domain `domain` and type `op_type`, determine whether an associated node's data layout
        should be converted to `target_data_layout`.
        If the EP prefers a non-default data layout (see `GetPreferredDataLayout()`), this function will be called
        during layout transformation with `target_data_layout` set to the EP's preferred data layout.

\note Implementation of this function is optional.
      If an EP prefers a non-default data layout, it may implement this to customize the specific op data layout
      preferences at a finer granularity.

\param[in] this_ptr The OrtEp instance.
\param[in] domain The op domain. An empty string means the ONNX domain.
\param[in] op_type The op type.
\param[in] target_data_layout The target data layout.
\param[out] should_convert Whether the associated node's data layout should be converted to `target_data_layout`.
                           If greater than 0, convert.
                           If 0, don't convert.
                           Otherwise, if less than 0, leave the decision to ORT.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535082"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1625 · prototype

```
OrtEp::ORT_API2_STATUS(SetDynamicOptions,_In_ OrtEp * this_ptr,_In_reads_ (num_options)const char * const * option_keys,_In_reads_ (num_options)const char * const * option_values,_In_ size_t num_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set dynamic options on this EP.

Dynamic options can be set by the user at any time after session creation with `OrtApi::SetEpDynamicOptions()`.

\param[in] this_ptr The OrtEp instance.
\param[in] option_keys The dynamic option keys.
\param[in] option_values The dynamic option values.
\param[in] num_options The number of dynamic options.

\note Implementation of this function is optional.
      An EP should only implement this if it needs to handle any dynamic options.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535083"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1641 · prototype

```
OrtEp::ORT_API2_STATUS(OnRunStart,_In_ OrtEp * this_ptr,_In_ const OrtRunOptions * run_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Called by ORT to notify the EP of the start of a run.

\param[in] this_ptr The OrtEp instance.
\param[in] run_options The run options for this run.

\note Implementation of this function is optional.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535084"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1656 · prototype

```
OrtEp::ORT_API2_STATUS(OnRunEnd,_In_ OrtEp * this_ptr,_In_ const OrtRunOptions * run_options,_In_ bool sync_stream)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Called by ORT to notify the EP of the end of a run.

\param[in] this_ptr The OrtEp instance.
\param[in] run_options The run options for this run.
\param[in] sync_stream Whether any associated stream should be synchronized during this call.
                       Only applicable if there is such a stream.

\note Implementation of this function is optional.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535085"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1673 · prototype

```
OrtEp::ORT_API2_STATUS(CreateAllocator,_In_ OrtEp * this_ptr,_In_ const OrtMemoryInfo * memory_info,_Outptr_result_maybenull_ OrtAllocator ** allocator)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtAllocator for the given OrtMemoryInfo for an OrtSession.

The OrtMemoryInfo instance will match one of the values set in the OrtEpDevice using EpDevice_AddAllocatorInfo.
Any allocator specific options should be read from the session options.

If nullptr OrtEpFactory::CreateAllocator will be used.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] memory_info The OrtMemoryInfo to create the allocator for. May be nullptr.
\param[out] allocator The created OrtAllocator instance. Set to nullptr if the default CPU allocator is used.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535086"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1693 · prototype

```
OrtEp::ORT_API2_STATUS(CreateSyncStreamForDevice,_In_ OrtEp * this_ptr,_In_ const OrtMemoryDevice * memory_device,_Outptr_ OrtSyncStreamImpl ** stream)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a synchronization stream for the given memory device for an OrtSession.

This is used to create a synchronization stream for the execution provider and is used to synchronize
operations on the device during model execution.
Any stream specific options should be read from the session options.

If nullptr OrtEpFactory::CreateSyncStreamForDevice will be used.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] memory_device The OrtMemoryDevice to create the synchronization stream for.
\param[out] stream The created OrtSyncStreamImpl instance. nullptr if the execution provider is not stream aware.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535087"></a>

## OrtEp::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1712 · prototype

```
OrtEp::ORT_API_T(const char *,GetCompiledModelCompatibilityInfo,_In_ OrtEp * this_ptr,_In_ const OrtGraph * graph)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get a string with details about the EP stack used to produce a compiled model.

This function gets a compatibility information string that contains details about the execution provider
used to compile a given model. This string can later be used with ValidateCompiledModelCompatibilityInfo
to determine if a compiled model is compatible with the EP.

The returned string should be a null-terminated, UTF-8 encoded string. ORT will copy it.

\param[in] this_ptr The OrtEp instance.
\param[in] graph The OrtGraph instance for which to generate compatibility information.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535088"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1728 · prototype

```
OrtEp::ORT_API2_STATUS(GetKernelRegistry,_In_ OrtEp * this_ptr,_Outptr_result_maybenull_ const OrtKernelRegistry ** kernel_registry)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets the execution provider's kernel registry, if any.

A kernel registry contains kernel creation information for operator kernels supported by an EP.

\param[in] this_ptr The OrtEp instance.
\param[out] kernel_registry Output parameter set to the EP's kernel registry, which must remain valid throughout
                            the lifetime of the EP. Can be NULL if the EP doesn't use a kernel registry.
\snippet{doc} snippets.dox OrtStatus Return Value

\note Implementation of this function is optional. If set to NULL, ORT assumes the EP compiles nodes.

\since Version 1.24.
```

<a id="sym-535089"></a>

## OrtEp::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1743 · prototype

```
OrtEp::ORT_API2_STATUS(IsConcurrentRunSupported,_In_ OrtEp * this_ptr,_Outptr_ bool * is_supported)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets whether the execution provider supports concurrent run calls made on the session.

\param[in] this_ptr The OrtEp instance.
\param[out] is_supported Whether concurrent runs are supported.

\snippet{doc} snippets.dox OrtStatus Return Value

\note Implementation of this function is optional and it may be set to NULL.
      If not implemented, ORT assumes that concurrent runs are supported.

\since Version 1.24.
```

<a id="sym-535090"></a>

## OrtEpFactory::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1805 · prototype

```
OrtEpFactory::ORT_API_T(const char *,GetName,const OrtEpFactory * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the name of the execution provider that the factory creates.

The returned string should be a null-terminated, UTF-8 encoded string. ORT will copy it.

\param[in] this_ptr The OrtEpFactory instance.
\return The name of the execution provider the factory creates.

\since Version 1.22.
```

<a id="sym-535091"></a>

## OrtEpFactory::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1816 · prototype

```
OrtEpFactory::ORT_API_T(const char *,GetVendor,const OrtEpFactory * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the name of vendor who owns the execution provider that the factory creates.

The returned string should be a null-terminated, UTF-8 encoded string. ORT will copy it.

\param[in] this_ptr The OrtEpFactory instance.
\return vendor The vendor name of the execution provider the factory creates.

\since Version 1.22.
```

<a id="sym-535092"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1835 · prototype

```
OrtEpFactory::ORT_API2_STATUS(GetSupportedDevices,_In_ OrtEpFactory * this_ptr,_In_reads_ (num_devices)const OrtHardwareDevice * const * devices,_In_ size_t num_devices,_Inout_ OrtEpDevice ** ep_devices,_In_ size_t max_ep_devices,_Out_ size_t * num_ep_devices)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get information from the execution provider about OrtHardwareDevice support.

\param[in] this_ptr The OrtEpFactory instance.
                    Non-const as the factory is passed through to the CreateEp call via the OrtEpDevice.
\param[in] devices The OrtHardwareDevice instances that are available.
\param[in] num_devices The number of OrtHardwareDevice instances.
\param[out] ep_devices OrtEpDevice instances for each OrtHardwareDevice that the EP can use.
                       The implementation should call OrtEpApi::CreateEpDevice to create, and add the OrtEpDevice
                       instances to this pre-allocated array. ORT will take ownership of the values returned.
                       i.e. usage is `ep_devices[0] = <ptr to OrtEpDevice created with OrtEpApi::CreateEpDevice>;`
\param[in] max_ep_devices The maximum number of OrtEpDevices that can be added to ep_devices.
                          Current default is 8. This can be increased if needed.
\param[out] num_ep_devices The number of EP devices added to ep_devices.
\return true if the factory can create an execution provider that uses `device`.

\since Version 1.22.
```

<a id="sym-535093"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1866 · prototype

```
OrtEpFactory::ORT_API2_STATUS(CreateEp,_In_ OrtEpFactory * this_ptr,_In_reads_ (num_devices)const OrtHardwareDevice * const * devices,_In_reads_ (num_devices)const OrtKeyValuePairs * const * ep_metadata_pairs,_In_ size_t num_devices,_In_ const OrtSessionOptions * session_options,_In_ const OrtLogger * logger,_Outptr_ OrtEp ** ep)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Function to create an OrtEp instance for use in a Session.

 ORT will call ReleaseEp to release the instance when it is no longer needed.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] devices The OrtHardwareDevice instances that the execution provider was selected to use.
                   May be a subset of the OrtHardwareDevice instances that the execution provider's factory
                   set as supported in the call to OrtEpFactory::GetSupportedDevices.
\param[in] ep_metadata_pairs Execution provider metadata that was provided to OrtEpApi::CreateEpDevice, for each
                             device.
\param[in] num_devices The number of devices the execution provider was selected for.
\param[in] session_options The OrtSessionOptions instance that contains the configuration options for the
                           session. This will include ep_options from GetSupportedDevices as well as any
                           user provided overrides.
                           Execution provider options will have been added with a prefix of 'ep.[ep name].'.
                           The OrtSessionOptions instance will NOT be valid after this call and should not be
                           stored for later use.
\param[in] logger The OrtLogger instance for the session that the execution provider should use for logging.
\param[out] ep The OrtEp instance created by the factory.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-535094"></a>

## OrtEpFactory::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1880 · prototype

```
OrtEpFactory::ORT_API_T(void,ReleaseEp,OrtEpFactory * this_ptr,struct OrtEp * ep)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release the OrtEp instance.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] ep The OrtEp instance to release.

\since Version 1.22.
```

<a id="sym-535095"></a>

## OrtEpFactory::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1891 · prototype

```
OrtEpFactory::ORT_API_T(uint32_t,GetVendorId,const OrtEpFactory * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the vendor id who owns the execution provider that the factory creates.

This is typically the PCI vendor ID. See https://pcisig.com/membership/member-companies

\param[in] this_ptr The OrtEpFactory instance.
\return vendor_id The vendor ID of the execution provider the factory creates.

\since Version 1.23.
```

<a id="sym-535096"></a>

## OrtEpFactory::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1905 · prototype

```
OrtEpFactory::ORT_API_T(const char *,GetVersion,_In_ const OrtEpFactory * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the version of the execution provider that the factory creates.

The version string should adhere to the Semantic Versioning 2.0 specification
(https://github.com/semver/semver/blob/v2.0.0/semver.md).

The returned string should be a null-terminated, UTF-8 encoded string. ORT will copy it.

\param[in] this_ptr The OrtEpFactory instance.
\return The execution provider version string.

\since Version 1.23.
```

<a id="sym-535097"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1926 · prototype

```
OrtEpFactory::ORT_API2_STATUS(ValidateCompiledModelCompatibilityInfo,_In_ OrtEpFactory * this_ptr,_In_reads_ (num_devices)const OrtHardwareDevice * const * devices,_In_ size_t num_devices,_In_ const char * compatibility_info,_Out_ OrtCompiledModelCompatibility * model_compatibility)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Validate the compatibility of a compiled model with the execution provider factory for one or more devices.

Given a compatibility info string produced during model compilation, the EP factory should determine whether the
compiled model is compatible with the EP factory when targeting the provided hardware devices. All devices provided
must belong to the same execution provider instance that this factory creates.

The EP factory implementation should consider the set of devices (e.g., multi-adapter or multi-GPU scenarios) when
evaluating compatibility and set `model_compatibility` accordingly.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] devices Array of OrtHardwareDevice pointers that the EP would run on. All must map to this EP.
\param[in] num_devices Number of entries in `devices`.
\param[in] compatibility_info The compatibility information string produced when the model was compiled.
\param[out] model_compatibility OrtCompiledModelCompatibility value describing the compatibility of the model with the EP.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535098"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1946 · prototype

```
OrtEpFactory::ORT_API2_STATUS(CreateAllocator,_In_ OrtEpFactory * this_ptr,_In_ const OrtMemoryInfo * memory_info,_In_opt_ const OrtKeyValuePairs * allocator_options,_Outptr_result_maybenull_ OrtAllocator ** allocator)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtAllocator that can be shared across sessions for the given OrtMemoryInfo.

The factory that creates the EP is responsible for providing the allocators required by the EP.
The OrtMemoryInfo instance will match one of the values set in the OrtEpDevice using EpDevice_AddAllocatorInfo.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] memory_info The OrtMemoryInfo to create the allocator for. May be nullptr.
\param[in] allocator_options Optional key-value pairs for allocator options, can be nullptr.
\param[out] allocator The created OrtAllocator instance. Set to nullptr if the default CPU allocator is used.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535099"></a>

## OrtEpFactory::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1955 · prototype

```
OrtEpFactory::ORT_API_T(void,ReleaseAllocator,_In_ OrtEpFactory * this_ptr,_In_ OrtAllocator * allocator)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Release an OrtAllocator created by the factory.

\since Version 1.23.
```

<a id="sym-535100"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1969 · prototype

```
OrtEpFactory::ORT_API2_STATUS(CreateDataTransfer,_In_ OrtEpFactory * this_ptr,_Outptr_result_maybenull_ OrtDataTransferImpl ** data_transfer)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtDataTransferImpl instance for the factory.

This is used to create an IDataTransfer implementation that can be used to copy data between devices
that the execution provider supports.

\param[in] this_ptr The OrtEpFactory instance.
\param[out] data_transfer The created OrtDataTransferImpl instance. Set to nullptr if not required.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535101"></a>

## OrtEpFactory::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1979 · prototype

```
OrtEpFactory::ORT_API_T(bool,IsStreamAware,_In_ const OrtEpFactory * this_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Check if execution providers created by the factory are stream aware.

\param[in] this_ptr The OrtEpFactory instance.
\return True if the factory creates execution providers that are stream aware and it implements CreateSyncStreamForDevice.

\since Version 1.23.
```

<a id="sym-535102"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 1995 · prototype

```
OrtEpFactory::ORT_API2_STATUS(CreateSyncStreamForDevice,_In_ OrtEpFactory * this_ptr,_In_ const OrtMemoryDevice * memory_device,_In_opt_ const OrtKeyValuePairs * stream_options,_Outptr_ OrtSyncStreamImpl ** stream)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a synchronization stream for the given memory device.

This is used to create a synchronization stream for the memory device that can be used for operations outside of
a session.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] memory_device The OrtMemoryDevice to create the synchronization stream for.
\param[in] stream_options Options for stream creation. May be nullptr.
\param[out] stream The created OrtSyncStreamImpl instance. nullptr if the execution provider is not stream aware.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-535103"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 2020 · prototype

```
OrtEpFactory::ORT_API2_STATUS(GetHardwareDeviceIncompatibilityDetails,_In_ OrtEpFactory * this_ptr,_In_ const OrtHardwareDevice * hw,_Inout_ OrtDeviceEpIncompatibilityDetails * details)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Check for known incompatibility reasons between a hardware device and this execution provider.

This function allows an execution provider to check if a specific hardware device is compatible
with the execution provider. The EP can set specific incompatibility reasons via the
OrtDeviceEpIncompatibilityDetails parameter using OrtEpApi::DeviceEpIncompatibilityDetails_SetDetails.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] hw The hardware device to check for incompatibility.
\param[in,out] details Pre-allocated incompatibility details object created and initialized by ORT.
                       The EP can use OrtEpApi::DeviceEpIncompatibilityDetails_SetDetails to set
                       incompatibility information. If the device is compatible, the EP can
                       leave the object unchanged (it defaults to no incompatibility).

\note Implementation of this function is optional.
      If not implemented, ORT will assume the device is compatible with this EP.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535104"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 2046 · prototype

```
OrtEpFactory::ORT_API2_STATUS(CreateExternalResourceImporterForDevice,_In_ OrtEpFactory * this_ptr,_In_ const OrtEpDevice * ep_device,_Outptr_result_maybenull_ OrtExternalResourceImporterImpl ** out_importer)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtExternalResourceImporterImpl for external resource import.

This is used to create an external resource importer that enables zero-copy import of
external GPU memory (e.g., D3D12 shared resources) and synchronization primitives
(e.g., D3D12 timeline fences).

EPs that support external resource import (via CUDA, HIP, Vulkan, or D3D12 APIs) can
implement this to allow applications to share GPU resources without copies.

\param[in] this_ptr The OrtEpFactory instance.
\param[in] ep_device The OrtEpDevice to create the external resource importer for.
\param[out] out_importer The created OrtExternalResourceImporterImpl instance.
                         Set to nullptr if external resource import is not supported.

\snippet{doc} snippets.dox OrtStatus Return Value

\note Implementation of this function is optional.
      An EP factory should only implement this if it supports external resource import.
      If not implemented or not supported, return ORT_NOT_IMPLEMENTED or set out_importer to nullptr.

\since Version 1.24.
```

<a id="sym-535105"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 2059 · prototype

```
OrtEpFactory::ORT_API2_STATUS(GetNumCustomOpDomains,_In_ OrtEpFactory * this_ptr,_Out_ size_t * num_domains)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of OrtCustomOpDomains that this factory provides.

\param[in] this_ptr The OrtEpFactory instance.
\param[out] num_domains Output parameter set to the number of provided OrtCustomOpDomain instances.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535106"></a>

## OrtEpFactory::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_ep_c_api.h, строка 2106 · prototype

```
OrtEpFactory::ORT_API2_STATUS(GetCustomOpDomains,_In_ OrtEpFactory * this_ptr,_Out_writes_all_ (num_domains)OrtCustomOpDomain ** domains,_In_ size_t num_domains)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets the EP-specific OrtCustomOpDomains.

This function is used when running inference on a model that contains EP-specific custom operations.

Workflow:
1. The EP factory implements this function to supply a list of OrtCustomOpDomain instances.
2. The application either 1) calls SessionOptionsAppendExecutionProvider_V2() with an OrtEpDevice containing
   the plugin EP's factory or 2) enables auto ep selection.
3. 1) SessionOptionsAppendExecutionProvider_V2() appends the provided OrtCustomOpDomains to the
   session options or 2) ORT registers the OrtCustomOpDomains provided by the EP devices
   that could be potentially selected.

As a result, any session created from these session options will have these custom op domains registered
in ORT, ensuring that the custom ops are properly recognized and validated when the model is loaded.

Plugin EPs can provide two types of custom ops:
 1. A full OrtCustomOp with a concrete kernel implementation
   - A Plugin EP can supply an OrtCustomOp and a corresponding CustomKernel::Compute() implementation.
   - In GetCapability(), it calls EpGraphSupportInfo_AddSingleNode() to inform ORT
     that the custom node should NOT be fused or compiled. Instead, ORT should invoke
     the custom node's Compute() function at runtime.

 2. A "placeholder" OrtCustomOp with an empty kernel implementation
   - A compile-based Plugin EP can supply an OrtCustomOp whose CustomKernel::Compute()
     does nothing. The purpose is to satisfy model validation during model loading by
     registering the custom op as a valid operator in the session.
   - In GetCapability(), the EP should call EpGraphSupportInfo_AddNodesToFuse() to
     notify ORT that this custom node should be fused and compiled by the EP.
   - In Compile(), the EP executes its compiled bits to perform inference for
     the fused custom node.

Note: The OrtCustomOpDomain instances must be valid while any session is using them.
EP factory has the responsibility to release OrtCustomOpDomain instances it creates. It happens
      automatically if using the C++ Ort::CustomOpDomain class.

\param[in] this_ptr The OrtEpFactory instance.
\param[out] domains Array of `num_domains` elements pre-allocated by ORT that should be filled with
OrtCustomOpDomain instances created by the EP. The `num_domains` is the value returned by
GetNumCustomOpDomains().
\param[in] num_domains The size of the `domains` array pre-allocated by ORT.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-535107"></a>

## onnxruntime_float16::Float16Impl::ToUint16Impl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 46 · prototype

```
uint16_t onnxruntime_float16::Float16Impl::ToUint16Impl(float v)
```

[Разбор связанной реализации](symbols-0536.md#sym-535127)

Комментарий исходника

```
<summary>
Converts from float to uint16_t float16 representation
</summary>
<param name="v"></param>
<returns></returns>
```

<a id="sym-535108"></a>

## onnxruntime_float16::Float16Impl::ToFloatImpl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 52 · prototype

```
float onnxruntime_float16::Float16Impl::ToFloatImpl() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535128)

Комментарий исходника

```
<summary>
Converts float16 to float
</summary>
<returns>float representation of float16 value</returns>
```

<a id="sym-535109"></a>

## onnxruntime_float16::Float16Impl::AbsImpl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 58 · function

```
uint16_t onnxruntime_float16::Float16Impl::AbsImpl() const
```

AST · строки 58–60

```
59 Возвращает static_cast<uint16_t>(val & ~kSignMask)
```

<a id="sym-535110"></a>

## onnxruntime_float16::Float16Impl::NegateImpl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 66 · function

```
uint16_t onnxruntime_float16::Float16Impl::NegateImpl() const
```

AST · строки 66–68

```
67 Возвращает IsNaN() ? val : static_cast<uint16_t>(val ^ kSignMask)
```

<a id="sym-535111"></a>

## onnxruntime_float16::Float16Impl::Float16Impl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 85 · prototype

```
onnxruntime_float16::Float16Impl::Float16Impl()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-535112"></a>

## onnxruntime_float16::Float16Impl::IsNegative

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 91 · function

```
bool onnxruntime_float16::Float16Impl::IsNegative() const
```

AST · строки 91–93

```
92 Возвращает static_cast<int16_t>(val) < 0
```

<a id="sym-535113"></a>

## onnxruntime_float16::Float16Impl::IsNaN

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 99 · function

```
bool onnxruntime_float16::Float16Impl::IsNaN() const
```

AST · строки 99–101

```
100 Возвращает AbsImpl() > kPositiveInfinityBits
```

<a id="sym-535114"></a>

## onnxruntime_float16::Float16Impl::IsFinite

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 107 · function

```
bool onnxruntime_float16::Float16Impl::IsFinite() const
```

AST · строки 107–109

```
108 Возвращает AbsImpl() < kPositiveInfinityBits
```

<a id="sym-535115"></a>

## onnxruntime_float16::Float16Impl::IsPositiveInfinity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 115 · function

```
bool onnxruntime_float16::Float16Impl::IsPositiveInfinity() const
```

Результат определяет оператор == для левого операнда val и правого операнда kPositiveInfinityBits.

AST · строки 115–117

```
116 Возвращает val == kPositiveInfinityBits
```

<a id="sym-535116"></a>

## onnxruntime_float16::Float16Impl::IsNegativeInfinity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 123 · function

```
bool onnxruntime_float16::Float16Impl::IsNegativeInfinity() const
```

Результат определяет оператор == для левого операнда val и правого операнда kNegativeInfinityBits.

AST · строки 123–125

```
124 Возвращает val == kNegativeInfinityBits
```

<a id="sym-535117"></a>

## onnxruntime_float16::Float16Impl::IsInfinity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 131 · function

```
bool onnxruntime_float16::Float16Impl::IsInfinity() const
```

AST · строки 131–133

```
132 Возвращает AbsImpl() == kPositiveInfinityBits
```

<a id="sym-535118"></a>

## onnxruntime_float16::Float16Impl::IsNaNOrZero

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 139 · function

```
bool onnxruntime_float16::Float16Impl::IsNaNOrZero() const
```

AST · строки 139–142

```
140 Объявляет — auto abs = AbsImpl();
141 Возвращает (abs == 0 || abs > kPositiveInfinityBits)
```

<a id="sym-535119"></a>

## onnxruntime_float16::Float16Impl::IsNormal

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 148 · function

```
bool onnxruntime_float16::Float16Impl::IsNormal() const
```

AST · строки 148–153

```
149 Объявляет — auto abs = AbsImpl();
150 Возвращает (abs < kPositiveInfinityBits) // is finite && (abs != 0) // is not zero && ((abs & kBiasedExponentMask) != 0)
```

<a id="sym-535120"></a>

## onnxruntime_float16::Float16Impl::IsSubnormal

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 159 · function

```
bool onnxruntime_float16::Float16Impl::IsSubnormal() const
```

AST · строки 159–164

```
160 Объявляет — auto abs = AbsImpl();
161 Возвращает (abs < kPositiveInfinityBits) // is finite && (abs != 0) // is not zero && ((abs & kBiasedExponentMask) == 0)
```

<a id="sym-535121"></a>

## onnxruntime_float16::Float16Impl::Abs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 170 · function

```
Derived onnxruntime_float16::Float16Impl::Abs() const
```

AST · строки 170–170

```
170 Возвращает Derived::FromBits(AbsImpl())
```

<a id="sym-535122"></a>

## onnxruntime_float16::Float16Impl::Negate

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 176 · function

```
Derived onnxruntime_float16::Float16Impl::Negate() const
```

AST · строки 176–176

```
176 Возвращает Derived::FromBits(NegateImpl())
```

<a id="sym-535123"></a>

## onnxruntime_float16::Float16Impl::AreZero

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 186 · function

```
bool onnxruntime_float16::Float16Impl::AreZero(const Float16Impl & lhs,const Float16Impl & rhs)
```

AST · строки 186–188

```
187 Возвращает static_cast<uint16_t>((lhs.val | rhs.val) & ~kSignMask) == 0
```

<a id="sym-535124"></a>

## onnxruntime_float16::Float16Impl::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 190 · function

```
bool onnxruntime_float16::Float16Impl::operator ==(const Float16Impl & rhs) const
```

AST · строки 190–196

```
191 Если (IsNaN() || rhs.IsNaN())
193   Возвращает false
195 Возвращает val == rhs.val
```

<a id="sym-535125"></a>

## onnxruntime_float16::Float16Impl::operator !=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 198 · function

```
bool onnxruntime_float16::Float16Impl::operator !=(const Float16Impl & rhs) const
```

AST · строки 198–198

```
198 Возвращает !(*this == rhs)
```

<a id="sym-535126"></a>

## onnxruntime_float16::Float16Impl::operator <

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 200 · function

```
bool onnxruntime_float16::Float16Impl::operator <(const Float16Impl & rhs) const
```

AST · строки 200–214

```
201 Если (IsNaN() || rhs.IsNaN())
203   Возвращает false
206 Объявляет — const bool left_is_negative = IsNegative();
207 Если (left_is_negative != rhs.IsNegative())
211   Возвращает left_is_negative && !AreZero(*this, rhs)
213 Возвращает (val != rhs.val) && ((val < rhs.val) ^ left_is_negative)
```

<a id="sym-535127"></a>

## onnxruntime_float16::Float16Impl::ToUint16Impl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 247 · function

```
uint16_t onnxruntime_float16::Float16Impl::ToUint16Impl(float v)
```

AST · строки 247–292

```
248 Объявляет — detail::float32_bits f{};
249 Записывает в f.f значение v
251 Объявляет — constexpr detail::float32_bits f32infty = {255 << 23};
252 Объявляет — constexpr detail::float32_bits f16max = {(127 + 16) << 23};
253 Объявляет — constexpr detail::float32_bits denorm_magic = {((127 - 15) + (23 - 10) + 1) << 23};
254 Объявляет — constexpr unsigned int sign_mask = 0x80000000u;
255 Объявляет — uint16_t val = static_cast<uint16_t>(0x0u);
257 Объявляет — unsigned int sign = f.u & sign_mask;
258 Обновляет f.u операцией ^= с sign
265 Если (f.u >= f16max.u)
266   Записывает в val значение (f.u > f32infty.u) ? 0x7e00 : 0x7c00
267 Иначе
268   Если (f.u < (113 << 23))
272     Обновляет f.f операцией += с denorm_magic.f
275     Записывает в val значение static_cast<uint16_t>(f.u - denorm_magic.u)
276   Иначе
277     Объявляет — unsigned int mant_odd = (f.u >> 13) & 1;
282     Обновляет f.u операцией += с 0xc8000fffU
284     Обновляет f.u операцией += с mant_odd
286     Записывает в val значение static_cast<uint16_t>(f.u >> 13)
290 Обновляет val операцией |= с static_cast<uint16_t>(sign >> 16)
291 Возвращает val
```

<a id="sym-535128"></a>

## onnxruntime_float16::Float16Impl::ToFloatImpl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 295 · function

```
float onnxruntime_float16::Float16Impl::ToFloatImpl() const
```

AST · строки 295–323

```
296 Объявляет — constexpr detail::float32_bits magic = {113 << 23};
297 Объявляет — constexpr unsigned int shifted_exp = 0x7c00 << 13;
298 Объявляет — detail::float32_bits o{};
300 Записывает в o.u значение (val & 0x7fff) << 13
301 Объявляет — unsigned int exp = shifted_exp & o.u;
302 Обновляет o.u операцией += с (127 - 15) << 23
305 Если (exp == shifted_exp)
306   Обновляет o.u операцией += с (128 - 16) << 23
307 Иначе
307   Если (exp == 0)
308     Обновляет o.u операцией += с 1 << 23
309     Обновляет o.f операцией -= с magic.f
314 Ветка препроцессора — #if (defined _MSC_VER) && (defined _M_ARM || defined _M_ARM64 || defined _M_ARM64EC)
315   Если (IsNegative())
316     Возвращает -o.f
318   Ветка препроцессора — #else
320     Обновляет o.u операцией |= с (val & 0x8000U) << 16U
322 Возвращает o.f
```

<a id="sym-535129"></a>

## onnxruntime_float16::BFloat16Impl::ToUint16Impl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 334 · prototype

```
uint16_t onnxruntime_float16::BFloat16Impl::ToUint16Impl(float v)
```

[Разбор связанной реализации](symbols-0536.md#sym-535146)

Комментарий исходника

```
<summary>
Converts from float to uint16_t float16 representation
</summary>
<param name="v"></param>
<returns></returns>
```

<a id="sym-535130"></a>

## onnxruntime_float16::BFloat16Impl::ToFloatImpl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 340 · prototype

```
float onnxruntime_float16::BFloat16Impl::ToFloatImpl() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535148)

Комментарий исходника

```
<summary>
Converts bfloat16 to float
</summary>
<returns>float representation of bfloat16 value</returns>
```

<a id="sym-535131"></a>

## onnxruntime_float16::BFloat16Impl::AbsImpl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 346 · function

```
uint16_t onnxruntime_float16::BFloat16Impl::AbsImpl() const
```

AST · строки 346–348

```
347 Возвращает static_cast<uint16_t>(val & ~kSignMask)
```

<a id="sym-535132"></a>

## onnxruntime_float16::BFloat16Impl::NegateImpl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 354 · function

```
uint16_t onnxruntime_float16::BFloat16Impl::NegateImpl() const
```

AST · строки 354–356

```
355 Возвращает IsNaN() ? val : static_cast<uint16_t>(val ^ kSignMask)
```

<a id="sym-535133"></a>

## onnxruntime_float16::BFloat16Impl::BFloat16Impl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 374 · prototype

```
onnxruntime_float16::BFloat16Impl::BFloat16Impl()
```

Явное объявление · строки 374–374

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-535134"></a>

## onnxruntime_float16::BFloat16Impl::IsNegative

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 380 · function

```
bool onnxruntime_float16::BFloat16Impl::IsNegative() const
```

AST · строки 380–382

```
381 Возвращает static_cast<int16_t>(val) < 0
```

<a id="sym-535135"></a>

## onnxruntime_float16::BFloat16Impl::IsNaN

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 388 · function

```
bool onnxruntime_float16::BFloat16Impl::IsNaN() const
```

AST · строки 388–390

```
389 Возвращает AbsImpl() > kPositiveInfinityBits
```

<a id="sym-535136"></a>

## onnxruntime_float16::BFloat16Impl::IsFinite

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 396 · function

```
bool onnxruntime_float16::BFloat16Impl::IsFinite() const
```

AST · строки 396–398

```
397 Возвращает AbsImpl() < kPositiveInfinityBits
```

<a id="sym-535137"></a>

## onnxruntime_float16::BFloat16Impl::IsPositiveInfinity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 404 · function

```
bool onnxruntime_float16::BFloat16Impl::IsPositiveInfinity() const
```

Результат определяет оператор == для левого операнда val и правого операнда kPositiveInfinityBits.

AST · строки 404–406

```
405 Возвращает val == kPositiveInfinityBits
```

<a id="sym-535138"></a>

## onnxruntime_float16::BFloat16Impl::IsNegativeInfinity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 412 · function

```
bool onnxruntime_float16::BFloat16Impl::IsNegativeInfinity() const
```

Результат определяет оператор == для левого операнда val и правого операнда kNegativeInfinityBits.

AST · строки 412–414

```
413 Возвращает val == kNegativeInfinityBits
```

<a id="sym-535139"></a>

## onnxruntime_float16::BFloat16Impl::IsInfinity

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 420 · function

```
bool onnxruntime_float16::BFloat16Impl::IsInfinity() const
```

AST · строки 420–422

```
421 Возвращает AbsImpl() == kPositiveInfinityBits
```

<a id="sym-535140"></a>

## onnxruntime_float16::BFloat16Impl::IsNaNOrZero

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 428 · function

```
bool onnxruntime_float16::BFloat16Impl::IsNaNOrZero() const
```

AST · строки 428–431

```
429 Объявляет — auto abs = AbsImpl();
430 Возвращает (abs == 0 || abs > kPositiveInfinityBits)
```

<a id="sym-535141"></a>

## onnxruntime_float16::BFloat16Impl::IsNormal

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 437 · function

```
bool onnxruntime_float16::BFloat16Impl::IsNormal() const
```

AST · строки 437–442

```
438 Объявляет — auto abs = AbsImpl();
439 Возвращает (abs < kPositiveInfinityBits) // is finite && (abs != 0) // is not zero && ((abs & kBiasedExponentMask) != 0)
```

<a id="sym-535142"></a>

## onnxruntime_float16::BFloat16Impl::IsSubnormal

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 448 · function

```
bool onnxruntime_float16::BFloat16Impl::IsSubnormal() const
```

AST · строки 448–453

```
449 Объявляет — auto abs = AbsImpl();
450 Возвращает (abs < kPositiveInfinityBits) // is finite && (abs != 0) // is not zero && ((abs & kBiasedExponentMask) == 0)
```

<a id="sym-535143"></a>

## onnxruntime_float16::BFloat16Impl::Abs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 459 · function

```
Derived onnxruntime_float16::BFloat16Impl::Abs() const
```

AST · строки 459–459

```
459 Возвращает Derived::FromBits(AbsImpl())
```

<a id="sym-535144"></a>

## onnxruntime_float16::BFloat16Impl::Negate

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 465 · function

```
Derived onnxruntime_float16::BFloat16Impl::Negate() const
```

AST · строки 465–465

```
465 Возвращает Derived::FromBits(NegateImpl())
```

<a id="sym-535145"></a>

## onnxruntime_float16::BFloat16Impl::AreZero

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 475 · function

```
bool onnxruntime_float16::BFloat16Impl::AreZero(const BFloat16Impl & lhs,const BFloat16Impl & rhs)
```

AST · строки 475–480

```
479 Возвращает static_cast<uint16_t>((lhs.val | rhs.val) & ~kSignMask) == 0
```

<a id="sym-535146"></a>

## onnxruntime_float16::BFloat16Impl::ToUint16Impl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 484 · function

```
uint16_t onnxruntime_float16::BFloat16Impl::ToUint16Impl(float v)
```

Текст тела в диапазоне Ctags · строки 484–513

```
485 Строка реализации — uint16_t result;
486 Условие в исходнике — if (std::isnan(v)) {
487 Строка реализации — result = kPositiveQNaNBits;
488 Строка реализации — } else {
489 Строка реализации — auto get_msb_half = [](float fl) {
490 Строка реализации — uint16_t result;
491 Директива препроцессора — #ifdef __cpp_if_constexpr
492 Условие в исходнике — if constexpr (detail::endian::native == detail::endian::little) {
493 Директива препроцессора — #else
494 Условие в исходнике — if (detail::endian::native == detail::endian::little) {
495 Директива препроцессора — #endif
496 Строка реализации — std::memcpy(&result, reinterpret_cast<char*>(&fl) + sizeof(uint16_t), sizeof(uint16_t));
497 Строка реализации — } else {
498 Строка реализации — std::memcpy(&result, &fl, sizeof(uint16_t));
500 Возвращает — return result;
503 Строка реализации — uint16_t upper_bits = get_msb_half(v);
504 Строка реализации — union {
505 Строка реализации — uint32_t U32;
506 Строка реализации — float F32;
508 Строка реализации — F32 = v;
509 Строка реализации — U32 += (upper_bits & 1) + kRoundToNearest;
510 Строка реализации — result = get_msb_half(F32);
512 Возвращает — return result;
```

<a id="sym-535147"></a>

## onnxruntime_float16::BFloat16Impl::ToUint16Impl::__anonc3478da40102

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 489 · function

```
onnxruntime_float16::BFloat16Impl::ToUint16Impl::__anonc3478da40102(float fl)
```

Текст тела в диапазоне Ctags · строки 489–501

```
490 Строка реализации — uint16_t result;
491 Директива препроцессора — #ifdef __cpp_if_constexpr
492 Условие в исходнике — if constexpr (detail::endian::native == detail::endian::little) {
493 Директива препроцессора — #else
494 Условие в исходнике — if (detail::endian::native == detail::endian::little) {
495 Директива препроцессора — #endif
496 Строка реализации — std::memcpy(&result, reinterpret_cast<char*>(&fl) + sizeof(uint16_t), sizeof(uint16_t));
497 Строка реализации — } else {
498 Строка реализации — std::memcpy(&result, &fl, sizeof(uint16_t));
500 Возвращает — return result;
```

<a id="sym-535148"></a>

## onnxruntime_float16::BFloat16Impl::ToFloatImpl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_float16.h, строка 516 · function

```
float onnxruntime_float16::BFloat16Impl::ToFloatImpl() const
```

AST файла с фрагментами · строки 516–537

```
517 Если (IsNaN())
518   Возвращает std::numeric_limits<float>::quiet_NaN()
520 Объявляет — float result;
521 Объявляет — char* const first = reinterpret_cast<char*>(&result);
522 Объявляет — char* const second = first + sizeof(uint16_t);
523 Ветка препроцессора — #ifdef __cpp_if_constexpr
524   Если (detail::endian::native == detail::endian::little)
525     Операция — #else
526     Если (detail::endian::native == detail::endian::little)
527       Операция — #endif
528       Вызывает std::memset(first, 0, sizeof(uint16_t))
529       Вызывает std::memcpy(second, &val, sizeof(uint16_t))
530     Иначе
531       Вызывает std::memcpy(first, &val, sizeof(uint16_t))
532       Вызывает std::memset(second, 0, sizeof(uint16_t))
534     Возвращает result
```

<a id="sym-535149"></a>

## Ort::Custom::ArgBase::ArgBase

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 29 · function

```
Ort::Custom::ArgBase::ArgBase(OrtKernelContext * ctx,size_t indice,bool is_input)
```

AST · строки 29–31

```
31 Инициализирует — : ctx_(ctx), indice_(indice), is_input_(is_input)
31 Пустое тело функции.
```

<a id="sym-535150"></a>

## Ort::Custom::ArgBase::~ArgBase

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 32 · function

```
Ort::Custom::ArgBase::~ArgBase()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-535151"></a>

## Ort::Custom::TensorBase::TensorBase

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 45 · function

```
Ort::Custom::TensorBase::TensorBase(OrtKernelContext * ctx,size_t indice,bool is_input)
```

AST · строки 45–47

```
47 Инициализирует — : ArgBase(ctx, indice, is_input)
47 Пустое тело функции.
```

<a id="sym-535152"></a>

## Ort::Custom::TensorBase::operator bool

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 49 · function

```
Ort::Custom::TensorBase::operator bool() const
```

Возвращает результат shape_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–51

```
50 Возвращает shape_.has_value()
```

<a id="sym-535153"></a>

## Ort::Custom::TensorBase::Shape

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 53 · function

```
const std::vector<int64_t> & Ort::Custom::TensorBase::Shape() const
```

Границы Ctags · строки 53–58

```
54 Если (!shape_.has_value())
55   Вызывает ORT_CXX_API_THROW("tensor shape is not yet initialized", OrtErrorCode::ORT_RUNTIME_EXCEPTION)
57 Возвращает shape_.value()
```

<a id="sym-535154"></a>

## Ort::Custom::TensorBase::Type

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 60 · function

```
ONNXTensorElementDataType Ort::Custom::TensorBase::Type() const
```

AST · строки 60–62

```
61 Возвращает type_
```

<a id="sym-535155"></a>

## Ort::Custom::TensorBase::NumberOfElement

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 64 · function

```
int64_t Ort::Custom::TensorBase::NumberOfElement() const
```

AST · строки 64–70

```
65 Если (shape_.has_value())
66   Возвращает std::accumulate(shape_->begin(), shape_->end(), 1LL, std::multiplies<int64_t>())
67 Иначе
68   Возвращает 0
```

<a id="sym-535156"></a>

## Ort::Custom::TensorBase::Shape2Str

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 72 · function

```
std::string Ort::Custom::TensorBase::Shape2Str() const
```

AST · строки 72–83

```
73 Если (shape_.has_value())
74   Объявляет — std::string shape_str;
75   Перебор — for (const auto& dim : *shape_)
76     Вызывает shape_str.append(std::to_string(dim))
77     Вызывает shape_str.append(", ")
79   Возвращает shape_str
80 Иначе
81   Возвращает "empty"
```

<a id="sym-535157"></a>

## Ort::Custom::TensorBase::IsCpuTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 85 · function

```
bool Ort::Custom::TensorBase::IsCpuTensor() const
```

AST · строки 85–87

```
86 Возвращает strcmp("Cpu", mem_type_) == 0
```

<a id="sym-535158"></a>

## Ort::Custom::TensorBase::DataRaw

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 89 · prototype

```
const void * Ort::Custom::TensorBase::DataRaw() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-535159"></a>

## Ort::Custom::TensorBase::SizeInBytes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 90 · prototype

```
size_t Ort::Custom::TensorBase::SizeInBytes() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-535160"></a>

## Ort::Custom::Span::Assign

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 102 · function

```
void Ort::Custom::Span::Assign(const T * data,size_t size)
```

AST · строки 102–105

```
103 Записывает в data_ значение data
104 Записывает в size_ значение size
```

<a id="sym-535161"></a>

## Ort::Custom::Span::size

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 106 · function

```
size_t Ort::Custom::Span::size() const
```

AST · строки 106–106

```
106 Возвращает size_
```

<a id="sym-535162"></a>

## Ort::Custom::Span::operator []

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 107 · function

```
T Ort::Custom::Span::operator [](size_t indice) const
```

Возвращает результат индексирования data_ значением indice. Проверка допустимости индекса внутри оператора [] зависит от типа data_.

AST · строки 107–109

```
108 Возвращает data_[indice]
```

<a id="sym-535163"></a>

## Ort::Custom::Span::data

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 110 · function

```
const T * Ort::Custom::Span::data() const
```

AST · строки 110–110

```
110 Возвращает data_
```

<a id="sym-535164"></a>

## Ort::Custom::Tensor::Tensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 117 · function

```
Ort::Custom::Tensor::Tensor(OrtKernelContext * ctx,size_t indice,bool is_input)
```

AST · строки 117–126

```
117 Инициализирует — : TensorBase(ctx, indice, is_input)
118 Если (is_input_)
119   Если (indice >= ctx_.GetInputCount())
120     Вызывает ORT_CXX_API_THROW("invalid indice for Ort::Custom::Tensor", OrtErrorCode::ORT_INVALID_ARGUMENT)
122   Записывает в const_value_ значение ctx_.GetInput(indice)
123   Объявляет — auto type_shape_info = const_value_.GetTensorTypeAndShapeInfo();
124   Записывает в shape_ значение type_shape_info.GetShape()
```

<a id="sym-535165"></a>

## Ort::Custom::Tensor::Data

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 127 · function

```
const TT * Ort::Custom::Tensor::Data() const
```

AST · строки 127–129

```
128 Возвращает reinterpret_cast<const TT*>(const_value_.GetTensorRawData())
```

<a id="sym-535166"></a>

## Ort::Custom::Tensor::Allocate

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 130 · function

```
TT * Ort::Custom::Tensor::Allocate(const std::vector<int64_t> & shape)
```

AST · строки 130–137

```
131 Записывает в shape_ значение shape
132 Если (!data_)
133   Записывает в shape_ значение shape
134   Записывает в data_ значение ctx_.GetOutput(indice_, shape).template GetTensorMutableData<TT>()
136 Возвращает data_
```

<a id="sym-535167"></a>

## Ort::Custom::Tensor::GetT

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 138 · function

```
TT Ort::Custom::Tensor::GetT()
```

AST · строки 138–138

```
138 Возвращает (TT)0
```

<a id="sym-535168"></a>

## Ort::Custom::Tensor::AsSpan

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 139 · function

```
const Span<T> & Ort::Custom::Tensor::AsSpan()
```

Границы Ctags · строки 139–146

```
140 Если (!shape_.has_value() || shape_->size() != 1)
141   Вызывает ORT_CXX_API_THROW("invalid shape while trying to get a span out of Ort::Custom::Tensor", OrtErrorCode::ORT_RUNTIME_EXCEPTION)
144 Вызывает span_.Assign(Data(), static_cast<size_t>((*shape_)[0]))
145 Возвращает span_
```

<a id="sym-535169"></a>

## Ort::Custom::Tensor::AsScalar

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 147 · function

```
const T & Ort::Custom::Tensor::AsScalar()
```

Границы Ctags · строки 147–153

```
148 Если (!shape_.has_value() || shape_->size() != 1 || (*shape_)[0] != 1)
149   Вызывает ORT_CXX_API_THROW("invalid shape while trying to get a scalar from Ort::Custom::Tensor", OrtErrorCode::ORT_RUNTIME_EXCEPTION)
152 Возвращает *Data()
```

<a id="sym-535170"></a>

## Ort::Custom::Tensor::DataRaw

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 154 · function

```
const void * Ort::Custom::Tensor::DataRaw() const
```

AST · строки 154–156

```
155 Возвращает reinterpret_cast<const void*>(Data())
```

<a id="sym-535171"></a>

## Ort::Custom::Tensor::SizeInBytes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 158 · function

```
size_t Ort::Custom::Tensor::SizeInBytes() const
```

AST · строки 158–160

```
159 Возвращает sizeof(TT) * static_cast<size_t>(NumberOfElement())
```

<a id="sym-535172"></a>

## Ort::Custom::Tensor::Tensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 173 · function

```
Ort::Custom::Tensor::Tensor(OrtKernelContext * ctx,size_t indice,bool is_input)
```

AST · строки 173–201

```
173 Инициализирует — : TensorBase(ctx, indice, is_input)
174 Если (is_input_)
175   Если (indice >= ctx_.GetInputCount())
176     Вызывает ORT_CXX_API_THROW("invalid indice for Ort::Custom::Tensor", OrtErrorCode::ORT_INVALID_ARGUMENT)
178   Объявляет — auto const_value = ctx_.GetInput(indice);
179   Объявляет — auto type_shape_info = const_value.GetTensorTypeAndShapeInfo();
180   Записывает в shape_ значение type_shape_info.GetShape()
181   Объявляет — auto num_chars = const_value.GetStringTensorDataLength();
183   Объявляет — auto num_strings = static_cast<size_t>(NumberOfElement());
184   Если (num_strings)
185     Объявляет — std::vector<char> chars(num_chars + 1, '\0');
186     Объявляет — std::vector<size_t> offsets(num_strings);
187     Вызывает const_value.GetStringTensorContent(static_cast<void*>(chars.data()), num_chars, offsets.data(), offsets.size())
188     Объявляет — auto upper_bound = num_strings - 1;
189     Вызывает input_strings_.resize(num_strings)
190     Цикл — for (size_t i = upper_bound;; --i)
191       Если (i < upper_bound)
192         Записывает в chars[offsets[i + 1]] значение '\0'
194       Записывает в input_strings_[i] значение chars.data() + offsets[i]
195       Если (0 == i)
196         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-535173"></a>

## Ort::Custom::Tensor::Data

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 202 · function

```
const strings & Ort::Custom::Tensor::Data() const
```

Границы Ctags · строки 202–204

```
203 Возвращает input_strings_
```

<a id="sym-535174"></a>

## Ort::Custom::Tensor::DataRaw

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 205 · function

```
const void * Ort::Custom::Tensor::DataRaw() const
```

AST · строки 205–210

```
206 Если (input_strings_.size() != 1)
207   Вызывает ORT_CXX_API_THROW("DataRaw() only applies to string scalar", ORT_RUNTIME_EXCEPTION)
209 Возвращает reinterpret_cast<const void*>(input_strings_[0].c_str())
```

<a id="sym-535175"></a>

## Ort::Custom::Tensor::SizeInBytes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 211 · function

```
size_t Ort::Custom::Tensor::SizeInBytes() const
```

AST · строки 211–216

```
212 Если (input_strings_.size() != 1)
213   Вызывает ORT_CXX_API_THROW("SizeInBytes() only applies to string scalar", ORT_RUNTIME_EXCEPTION)
215 Возвращает input_strings_[0].size()
```

<a id="sym-535176"></a>

## Ort::Custom::Tensor::SetStringOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 217 · function

```
void Ort::Custom::Tensor::SetStringOutput(const strings & ss,const std::vector<int64_t> & dims)
```

AST · строки 217–226

```
218 Записывает в shape_ значение dims
219 Объявляет — std::vector<const char*> raw;
220 Перебор — for (const auto& s : ss)
221   Вызывает raw.push_back(s.data())
223 Объявляет — auto output = ctx_.GetOutput(indice_, dims.data(), dims.size());
225 Вызывает output.FillStringTensor(raw.data(), raw.size())
```

<a id="sym-535177"></a>

## Ort::Custom::Tensor::AsSpan

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 227 · function

```
const Span<std::string> & Ort::Custom::Tensor::AsSpan()
```

Передаёт управление ORT_CXX_API_THROW с аргументами "span for TensorT of string not implemented", OrtErrorCode::ORT_RUNTIME_EXCEPTION. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 227–229

```
228 Вызывает ORT_CXX_API_THROW("span for TensorT of string not implemented", OrtErrorCode::ORT_RUNTIME_EXCEPTION)
```

<a id="sym-535178"></a>

## Ort::Custom::Tensor::AsScalar

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 230 · function

```
const std::string & Ort::Custom::Tensor::AsScalar()
```

Границы Ctags · строки 230–236

```
231 Если (input_strings_.size() != 1)
232   Вызывает ORT_CXX_API_THROW("invalid shape while trying to get a scalar string from Ort::Custom::Tensor", OrtErrorCode::ORT_RUNTIME_EXCEPTION)
235 Возвращает input_strings_[0]
```

<a id="sym-535179"></a>

## Ort::Custom::Tensor::Tensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 248 · function

```
Ort::Custom::Tensor::Tensor(OrtKernelContext * ctx,size_t indice,bool is_input)
```

AST · строки 248–268

```
248 Инициализирует — : TensorBase(ctx, indice, is_input)
249 Если (is_input_)
250   Если (indice >= ctx_.GetInputCount())
251     Вызывает ORT_CXX_API_THROW("invalid indice for Ort::Custom::Tensor", OrtErrorCode::ORT_INVALID_ARGUMENT)
253   Объявляет — auto const_value = ctx_.GetInput(indice);
254   Объявляет — auto type_shape_info = const_value.GetTensorTypeAndShapeInfo();
255   Записывает в shape_ значение type_shape_info.GetShape()
256   Объявляет — auto num_chars = const_value.GetStringTensorDataLength();
257   Вызывает chars_.resize(num_chars + 1, '\0')
258   Объявляет — auto num_strings = static_cast<size_t>(NumberOfElement());
259   Если (num_strings)
260     Объявляет — std::vector<size_t> offsets(num_strings);
261     Вызывает const_value.GetStringTensorContent(static_cast<void*>(chars_.data()), num_chars, offsets.data(), offsets.size())
262     Вызывает offsets.push_back(num_chars)
263     Цикл — for (size_t i = 0; i < num_strings; ++i)
264       Вызывает input_string_views_.emplace_back(chars_.data() + offsets[i], offsets[i + 1] - offsets[i])
```

<a id="sym-535180"></a>

## Ort::Custom::Tensor::Data

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 269 · function

```
const string_views & Ort::Custom::Tensor::Data() const
```

Границы Ctags · строки 269–271

```
270 Возвращает input_string_views_
```

<a id="sym-535181"></a>

## Ort::Custom::Tensor::DataRaw

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 272 · function

```
const void * Ort::Custom::Tensor::DataRaw() const
```

AST · строки 272–277

```
273 Если (input_string_views_.size() != 1)
274   Вызывает ORT_CXX_API_THROW("DataRaw() only applies to string scalar", ORT_RUNTIME_EXCEPTION)
276 Возвращает reinterpret_cast<const void*>(input_string_views_[0].data())
```

<a id="sym-535182"></a>

## Ort::Custom::Tensor::SizeInBytes

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 278 · function

```
size_t Ort::Custom::Tensor::SizeInBytes() const
```

AST · строки 278–283

```
279 Если (input_string_views_.size() != 1)
280   Вызывает ORT_CXX_API_THROW("SizeInBytes() only applies to string scalar", ORT_RUNTIME_EXCEPTION)
282 Возвращает input_string_views_[0].size()
```

<a id="sym-535183"></a>

## Ort::Custom::Tensor::SetStringOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 284 · function

```
void Ort::Custom::Tensor::SetStringOutput(const strings & ss,const std::vector<int64_t> & dims)
```

AST · строки 284–293

```
285 Записывает в shape_ значение dims
286 Объявляет — std::vector<const char*> raw;
287 Перебор — for (const auto& s : ss)
288   Вызывает raw.push_back(s.data())
290 Объявляет — auto output = ctx_.GetOutput(indice_, dims.data(), dims.size());
292 Вызывает output.FillStringTensor(raw.data(), raw.size())
```

<a id="sym-535184"></a>

## Ort::Custom::Tensor::AsSpan

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 294 · function

```
const Span<std::string_view> & Ort::Custom::Tensor::AsSpan()
```

Передаёт управление ORT_CXX_API_THROW с аргументами "span for TensorT of string view not implemented", OrtErrorCode::ORT_RUNTIME_EXCEPTION. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 294–296

```
295 Вызывает ORT_CXX_API_THROW("span for TensorT of string view not implemented", OrtErrorCode::ORT_RUNTIME_EXCEPTION)
```

<a id="sym-535185"></a>

## Ort::Custom::Tensor::AsScalar

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 297 · function

```
std::string_view Ort::Custom::Tensor::AsScalar()
```

AST · строки 297–303

```
298 Если (input_string_views_.size() != 1)
299   Вызывает ORT_CXX_API_THROW("invalid shape while trying to get a scalar string view from Ort::Custom::Tensor", OrtErrorCode::ORT_RUNTIME_EXCEPTION)
302 Возвращает input_string_views_[0]
```

<a id="sym-535186"></a>

## Ort::Custom::TensorArray::TensorArray

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 314 · function

```
Ort::Custom::TensorArray::TensorArray(OrtKernelContext * ctx,size_t start_indice,bool is_input)
```

AST · строки 314–370

```
316 Инициализирует — : ArgBase(ctx, start_indice, is_input)
319 Если (is_input)
320   Объявляет — auto input_count = ctx_.GetInputCount();
321   Цикл — for (size_t ith_input = start_indice; ith_input < input_count; ++ith_input)
322     Объявляет — auto const_value = ctx_.GetInput(start_indice);
323     Объявляет — auto type_shape_info = const_value.GetTensorTypeAndShapeInfo();
324     Объявляет — auto type = type_shape_info.GetElementType();
325     Объявляет — TensorPtr tensor;
326     Выбор ветви — switch (type)
327       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_BOOL
328         Записывает в tensor значение std::make_unique<Custom::Tensor<bool>>(ctx, ith_input, true)
329         Выходит из ближайшего цикла или switch — break;
330       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT
331         Записывает в tensor значение std::make_unique<Custom::Tensor<float>>(ctx, ith_input, true)
332         Выходит из ближайшего цикла или switch — break;
333       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_DOUBLE
334         Записывает в tensor значение std::make_unique<Custom::Tensor<double>>(ctx, ith_input, true)
335         Выходит из ближайшего цикла или switch — break;
336       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UINT8
337         Записывает в tensor значение std::make_unique<Custom::Tensor<uint8_t>>(ctx, ith_input, true)
338         Выходит из ближайшего цикла или switch — break;
339       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_INT8
340         Записывает в tensor значение std::make_unique<Custom::Tensor<int8_t>>(ctx, ith_input, true)
341         Выходит из ближайшего цикла или switch — break;
342       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UINT16
343         Записывает в tensor значение std::make_unique<Custom::Tensor<uint16_t>>(ctx, ith_input, true)
344         Выходит из ближайшего цикла или switch — break;
345       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_INT16
346         Записывает в tensor значение std::make_unique<Custom::Tensor<int16_t>>(ctx, ith_input, true)
347         Выходит из ближайшего цикла или switch — break;
348       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UINT32
349         Записывает в tensor значение std::make_unique<Custom::Tensor<uint32_t>>(ctx, ith_input, true)
350         Выходит из ближайшего цикла или switch — break;
351       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_INT32
352         Записывает в tensor значение std::make_unique<Custom::Tensor<int32_t>>(ctx, ith_input, true)
353         Выходит из ближайшего цикла или switch — break;
354       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UINT64
355         Записывает в tensor значение std::make_unique<Custom::Tensor<uint64_t>>(ctx, ith_input, true)
356         Выходит из ближайшего цикла или switch — break;
357       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_INT64
358         Записывает в tensor значение std::make_unique<Custom::Tensor<int64_t>>(ctx, ith_input, true)
359         Выходит из ближайшего цикла или switch — break;
360       Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_STRING
361         Записывает в tensor значение std::make_unique<Custom::Tensor<std::string>>(ctx, ith_input, true)
362         Выходит из ближайшего цикла или switch — break;
363       Ветка default
364         Вызывает ORT_CXX_API_THROW("unknown input type", ORT_RUNTIME_EXCEPTION)
365         Выходит из ближайшего цикла или switch — break;
367     Вызывает tensors_.emplace_back(tensor.release())
```

<a id="sym-535187"></a>

## Ort::Custom::TensorArray::AllocateOutput

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 372 · function

```
T * Ort::Custom::TensorArray::AllocateOutput(size_t ith_output,const std::vector<int64_t> & shape)
```

AST · строки 372–379

```
375 Объявляет — auto tensor = std::make_unique<Tensor<T>>(ctx_.GetOrtKernelContext(), indice_ + ith_output, false);
376 Объявляет — auto raw_output = tensor.get()->Allocate(shape);
377 Вызывает tensors_.emplace_back(tensor.release())
378 Возвращает raw_output
```

<a id="sym-535188"></a>

## Ort::Custom::TensorArray::AllocateStringTensor

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 380 · function

```
Tensor<std::string> & Ort::Custom::TensorArray::AllocateStringTensor(size_t ith_output)
```

Границы Ctags · строки 380–387

```
383 Объявляет — auto tensor = std::make_unique<Tensor<std::string>>(ctx_.GetOrtKernelContext(), indice_ + ith_output, false);
384 Объявляет — Tensor<std::string>& output = *tensor;
385 Вызывает tensors_.emplace_back(tensor.release())
386 Возвращает output
```

<a id="sym-535189"></a>

## Ort::Custom::TensorArray::Size

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 388 · function

```
size_t Ort::Custom::TensorArray::Size() const
```

Возвращает результат tensors_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–390

```
389 Возвращает tensors_.size()
```

<a id="sym-535190"></a>

## Ort::Custom::TensorArray::operator []

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 391 · function

```
const TensorPtr & Ort::Custom::TensorArray::operator [](size_t ith_input) const
```

Возвращает результат tensors_.at с аргументами ith_input. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 391–394

```
393 Возвращает tensors_.at(ith_input)
```

<a id="sym-535191"></a>

## Ort::Custom::OrtLiteCustomOp::CreateTuple

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 418 · function

```
std::enable_if<sizeof...(Ts)==0,std::tuple<>>::type Ort::Custom::OrtLiteCustomOp::CreateTuple(OrtKernelContext *,ArgPtrs &,size_t,size_t,const std::string &)
```

Возвращает результат std::make_tuple без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–420

```
419 Возвращает std::make_tuple()
```

<a id="sym-535192"></a>

## Ort::Custom::OrtLiteCustomOp::CreateTuple

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 424 · function

```
std::enable_if<std::is_same<T,OrtKernelContext * >::value,std::tuple<T,Ts...>>::type Ort::Custom::OrtLiteCustomOp::CreateTuple(OrtKernelContext * context,ArgPtrs & args,size_t num_input,size_t num_output,const std::string & ep)
```

AST · строки 424–428

```
425 Объявляет — std::tuple<T> current = std::tuple<OrtKernelContext*>{context};
426 Объявляет — auto next = CreateTuple<ith_input, ith_output, Ts...>(context, args, num_input, num_output, ep);
427 Возвращает std::tuple_cat(current, next)
```

<a id="sym-535193"></a>

## Ort::Custom::OrtLiteCustomOp::CreateTuple

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 432 · function

```
std::enable_if<std::is_same<T,OrtKernelContext &>::value,std::tuple<T,Ts...>>::type Ort::Custom::OrtLiteCustomOp::CreateTuple(OrtKernelContext * context,ArgPtrs & args,size_t num_input,size_t num_output,const std::string & ep)
```

AST · строки 432–436

```
433 Объявляет — std::tuple<T> current = std::tuple<OrtKernelContext&>{*context};
434 Объявляет — auto next = CreateTuple<ith_input, ith_output, Ts...>(context, args, num_input, num_output, ep);
435 Возвращает std::tuple_cat(current, next)
```

<a id="sym-535194"></a>

## Ort::Custom::OrtLiteCustomOp::CreateTuple

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 441 · function

```
std::enable_if<std::is_same<T,const CudaContext &>::value,std::tuple<T,Ts...>>::type Ort::Custom::OrtLiteCustomOp::CreateTuple(OrtKernelContext * context,ArgPtrs & args,size_t num_input,size_t num_output,const std::string & ep)
```

AST · строки 441–447

```
442 Объявляет — thread_local CudaContext cuda_context;
443 Вызывает cuda_context.Init(*context)
444 Объявляет — std::tuple<T> current = std::tuple<const CudaContext&>{cuda_context};
445 Объявляет — auto next = CreateTuple<ith_input, ith_output, Ts...>(context, args, num_input, num_output, ep);
446 Возвращает std::tuple_cat(current, next)
```

<a id="sym-535195"></a>

## Ort::Custom::OrtLiteCustomOp::CreateTuple

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 452 · function

```
std::enable_if<std::is_same<T,const TensorArray * >::value,std::tuple<T,Ts...>>::type Ort::Custom::OrtLiteCustomOp::CreateTuple(OrtKernelContext * context,ArgPtrs & args,size_t num_input,size_t num_output,const std::string & ep)
```

AST · строки 452–457

```
453 Вызывает args.push_back(std::make_unique<TensorArray>(context, ith_input, true))
454 Объявляет — std::tuple<T> current = std::tuple<T>{reinterpret_cast<T>(args.back().get())};
455 Объявляет — auto next = CreateTuple<ith_input + 1, ith_output, Ts...>(context, args, num_input, num_output, ep);
456 Возвращает std::tuple_cat(current, next)
```

<a id="sym-535196"></a>

## Ort::Custom::OrtLiteCustomOp::CreateTuple

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 461 · function

```
std::enable_if<std::is_same<T,const TensorArray &>::value,std::tuple<T,Ts...>>::type Ort::Custom::OrtLiteCustomOp::CreateTuple(OrtKernelContext * context,ArgPtrs & args,size_t num_input,size_t num_output,const std::string & ep)
```

AST · строки 461–466

```
462 Вызывает args.push_back(std::make_unique<TensorArray>(context, ith_input, true))
463 Объявляет — std::tuple<T> current = std::tuple<T>{reinterpret_cast<T>(*args.back().get())};
464 Объявляет — auto next = CreateTuple<ith_input + 1, ith_output, Ts...>(context, args, num_input, num_output, ep);
465 Возвращает std::tuple_cat(current, next)
```

<a id="sym-535197"></a>

## Ort::Custom::OrtLiteCustomOp::CreateTuple

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 470 · function

```
std::enable_if<std::is_same<T,TensorArray * >::value,std::tuple<T,Ts...>>::type Ort::Custom::OrtLiteCustomOp::CreateTuple(OrtKernelContext * context,ArgPtrs & args,size_t num_input,size_t num_output,const std::string & ep)
```

AST · строки 470–475

```
471 Вызывает args.push_back(std::make_unique<TensorArray>(context, ith_output, false))
472 Объявляет — std::tuple<T> current = std::tuple<T>{reinterpret_cast<T>(args.back().get())};
473 Объявляет — auto next = CreateTuple<ith_input, ith_output + 1, Ts...>(context, args, num_input, num_output, ep);
474 Возвращает std::tuple_cat(current, next)
```

<a id="sym-535198"></a>

## Ort::Custom::OrtLiteCustomOp::CreateTuple

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 479 · function

```
std::enable_if<std::is_same<T,TensorArray &>::value,std::tuple<T,Ts...>>::type Ort::Custom::OrtLiteCustomOp::CreateTuple(OrtKernelContext * context,ArgPtrs & args,size_t num_input,size_t num_output,const std::string & ep)
```

AST · строки 479–484

```
480 Вызывает args.push_back(std::make_unique<TensorArray>(context, ith_output, false))
481 Объявляет — std::tuple<T> current = std::tuple<T>{reinterpret_cast<T>(*args.back().get())};
482 Объявляет — auto next = CreateTuple<ith_input, ith_output + 1, Ts...>(context, args, num_input, num_output, ep);
483 Возвращает std::tuple_cat(current, next)
```

<a id="sym-535199"></a>

## Ort::Custom::OrtLiteCustomOp::CREATE_TUPLE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 620 · function

```
bool Ort::Custom::OrtLiteCustomOp::CREATE_TUPLE(float)
```

Границы Ctags · строки 620–643

```
642 Пустое тело функции.
```

<a id="sym-535200"></a>

## Ort::Custom::OrtLiteCustomOp::ParseArgs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 647 · function

```
std::enable_if<0<=sizeof...(Ts)&& std::is_same<T,OrtKernelContext * >::value>::type Ort::Custom::OrtLiteCustomOp::ParseArgs(std::vector<ONNXTensorElementDataType> & input_types,std::vector<ONNXTensorElementDataType> & output_types)
```

AST · строки 647–649

```
648 Вызывает ParseArgs<Ts...>(input_types, output_types)
```

<a id="sym-535201"></a>

## Ort::Custom::OrtLiteCustomOp::ParseArgs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 653 · function

```
std::enable_if<0<=sizeof...(Ts)&& std::is_same<T,OrtKernelContext &>::value>::type Ort::Custom::OrtLiteCustomOp::ParseArgs(std::vector<ONNXTensorElementDataType> & input_types,std::vector<ONNXTensorElementDataType> & output_types)
```

AST · строки 653–655

```
654 Вызывает ParseArgs<Ts...>(input_types, output_types)
```

<a id="sym-535202"></a>

## Ort::Custom::OrtLiteCustomOp::ParseArgs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 660 · function

```
std::enable_if<0<=sizeof...(Ts)&& std::is_same<T,const CudaContext &>::value>::type Ort::Custom::OrtLiteCustomOp::ParseArgs(std::vector<ONNXTensorElementDataType> & input_types,std::vector<ONNXTensorElementDataType> & output_types)
```

AST · строки 660–662

```
661 Вызывает ParseArgs<Ts...>(input_types, output_types)
```

<a id="sym-535203"></a>

## Ort::Custom::OrtLiteCustomOp::ParseArgs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 667 · function

```
std::enable_if<0<=sizeof...(Ts)&& std::is_same<T,const TensorArray &>::value>::type Ort::Custom::OrtLiteCustomOp::ParseArgs(std::vector<ONNXTensorElementDataType> & input_types,std::vector<ONNXTensorElementDataType> & output_types)
```

AST · строки 667–670

```
668 Вызывает input_types.push_back(ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED)
669 Вызывает ParseArgs<Ts...>(input_types, output_types)
```

<a id="sym-535204"></a>

## Ort::Custom::OrtLiteCustomOp::ParseArgs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 674 · function

```
std::enable_if<0<=sizeof...(Ts)&& std::is_same<T,const TensorArray * >::value>::type Ort::Custom::OrtLiteCustomOp::ParseArgs(std::vector<ONNXTensorElementDataType> & input_types,std::vector<ONNXTensorElementDataType> & output_types)
```

AST · строки 674–677

```
675 Вызывает input_types.push_back(ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED)
676 Вызывает ParseArgs<Ts...>(input_types, output_types)
```

<a id="sym-535205"></a>

## Ort::Custom::OrtLiteCustomOp::ParseArgs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 681 · function

```
std::enable_if<0<=sizeof...(Ts)&& std::is_same<T,TensorArray &>::value>::type Ort::Custom::OrtLiteCustomOp::ParseArgs(std::vector<ONNXTensorElementDataType> & input_types,std::vector<ONNXTensorElementDataType> & output_types)
```

AST · строки 681–684

```
682 Вызывает output_types.push_back(ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED)
683 Вызывает ParseArgs<Ts...>(input_types, output_types)
```

<a id="sym-535206"></a>

## Ort::Custom::OrtLiteCustomOp::ParseArgs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 688 · function

```
std::enable_if<0<=sizeof...(Ts)&& std::is_same<T,TensorArray * >::value>::type Ort::Custom::OrtLiteCustomOp::ParseArgs(std::vector<ONNXTensorElementDataType> & input_types,std::vector<ONNXTensorElementDataType> & output_types)
```

AST · строки 688–691

```
689 Вызывает output_types.push_back(ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED)
690 Вызывает ParseArgs<Ts...>(input_types, output_types)
```

<a id="sym-535207"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 744 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS(bool,ONNX_TENSOR_ELEMENT_DATA_TYPE_BOOL)
```

Границы Ctags · строки 744–850

```
773 Записывает в OrtCustomOp::version значение ORT_API_VERSION
775 Записывает в OrtCustomOp::GetName значение [](const OrtCustomOp* op) { return static_cast<const OrtLiteCustomOp*>(op)->op_name_.c_str(); }
776 Записывает в OrtCustomOp::GetExecutionProviderType значение [](const OrtCustomOp* op) { return ((OrtLiteCustomOp*)op)->execution_provider_.c_str(); }
777 Записывает в OrtCustomOp::GetInputMemoryType значение [](const OrtCustomOp*, size_t) { return OrtMemTypeDefault; }
779 Записывает в OrtCustomOp::GetInputTypeCount значение [](const OrtCustomOp* op) { auto self = reinterpret_cast<const OrtLiteCustomOp*>(op); return self->input_types_.size(); }
784 Записывает в OrtCustomOp::GetInputType значение [](const OrtCustomOp* op, size_t indice) { auto self = reinterpret_cast<const OrtLiteCustomOp*>(op); return self->input_types_[indice]; }
789 Записывает в OrtCustomOp::GetOutputTypeCount значение [](const OrtCustomOp* op) { auto self = reinterpret_cast<const OrtLiteCustomOp*>(op); return self->output_types_.size(); }
794 Записывает в OrtCustomOp::GetOutputType значение [](const OrtCustomOp* op, size_t indice) { auto self = reinterpret_cast<const OrtLiteCustomOp*>(op); return self->output_types_[indice]; }
799 Записывает в OrtCustomOp::GetInputCharacteristic значение [](const OrtCustomOp* op, size_t indice) { auto self = reinterpret_cast<const OrtLiteCustomOp*>(op); return self->input_types_[indice] == ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED ? INPUT_OUTPUT_VARIADIC : INPUT_OUTPUT_OPTIONAL; }
804 Записывает в OrtCustomOp::GetOutputCharacteristic значение [](const OrtCustomOp* op, size_t indice) { auto self = reinterpret_cast<const OrtLiteCustomOp*>(op); return self->output_types_[indice] == ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED ? INPUT_OUTPUT_VARIADIC : INPUT_OUTPUT_OPTIONAL; }
809 Записывает в OrtCustomOp::GetVariadicInputMinArity значение [](const OrtCustomOp*) { return 1; }
813 Записывает в OrtCustomOp::GetVariadicInputHomogeneity значение [](const OrtCustomOp*) { return 0; }
817 Записывает в OrtCustomOp::GetVariadicOutputMinArity значение [](const OrtCustomOp*) { return 1; }
821 Записывает в OrtCustomOp::GetVariadicOutputHomogeneity значение [](const OrtCustomOp*) { return 0; }
825 Записывает в OrtCustomOp::GetVariadicInputMinArity значение [](const OrtCustomOp*) { return 0; }
826 Записывает в OrtCustomOp::GetVariadicInputHomogeneity значение [](const OrtCustomOp*) { return 0; }
827 Записывает в OrtCustomOp::GetVariadicOutputMinArity значение [](const OrtCustomOp*) { return 0; }
828 Записывает в OrtCustomOp::GetVariadicOutputHomogeneity значение [](const OrtCustomOp*) { return 0; }
830 Записывает в OrtCustomOp::CreateKernelV2 значение {}
831 Записывает в OrtCustomOp::KernelComputeV2 значение {}
832 Записывает в OrtCustomOp::KernelCompute значение {}
834 Записывает в OrtCustomOp::InferOutputShapeFn значение {}
836 Записывает в OrtCustomOp::GetStartVersion значение [](const OrtCustomOp* op) { auto self = reinterpret_cast<const OrtLiteCustomOp*>(op); return self->start_ver_; }
841 Записывает в OrtCustomOp::GetEndVersion значение [](const OrtCustomOp* op) { auto self = reinterpret_cast<const OrtLiteCustomOp*>(op); return self->end_ver_; }
846 Записывает в OrtCustomOp::GetMayInplace значение {}
847 Записывает в OrtCustomOp::ReleaseMayInplace значение {}
848 Записывает в OrtCustomOp::GetAliasMap значение {}
849 Записывает в OrtCustomOp::ReleaseAliasMap значение {}
```

<a id="sym-535208"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0102

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 775 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0102(const OrtCustomOp* op)
```

Лямбда AST · строки 775–775

```
775 Захват лямбды — []
775 Возвращает static_cast<const OrtLiteCustomOp*>(op)->op_name_.c_str()
```

<a id="sym-535209"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0202

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 776 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0202(const OrtCustomOp* op)
```

Лямбда AST · строки 776–776

```
776 Захват лямбды — []
776 Возвращает ((OrtLiteCustomOp*)op)->execution_provider_.c_str()
```

<a id="sym-535210"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0302

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 777 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0302(const OrtCustomOp*, size_t)
```

Лямбда AST · строки 777–777

```
777 Захват лямбды — []
777 Возвращает OrtMemTypeDefault
```

<a id="sym-535211"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0402

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 779 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0402(const OrtCustomOp* op)
```

Лямбда AST · строки 779–782

```
779 Захват лямбды — []
780 Объявляет — auto self = reinterpret_cast<const OrtLiteCustomOp*>(op);
781 Возвращает self->input_types_.size()
```

<a id="sym-535212"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0502

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 784 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0502(const OrtCustomOp* op, size_t indice)
```

Лямбда AST · строки 784–787

```
784 Захват лямбды — []
785 Объявляет — auto self = reinterpret_cast<const OrtLiteCustomOp*>(op);
786 Возвращает self->input_types_[indice]
```

<a id="sym-535213"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0602

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 789 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0602(const OrtCustomOp* op)
```

Лямбда AST · строки 789–792

```
789 Захват лямбды — []
790 Объявляет — auto self = reinterpret_cast<const OrtLiteCustomOp*>(op);
791 Возвращает self->output_types_.size()
```

<a id="sym-535214"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0702

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 794 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0702(const OrtCustomOp* op, size_t indice)
```

Лямбда AST · строки 794–797

```
794 Захват лямбды — []
795 Объявляет — auto self = reinterpret_cast<const OrtLiteCustomOp*>(op);
796 Возвращает self->output_types_[indice]
```

<a id="sym-535215"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0802

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 799 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0802(const OrtCustomOp* op, size_t indice)
```

Лямбда AST · строки 799–802

```
799 Захват лямбды — []
800 Объявляет — auto self = reinterpret_cast<const OrtLiteCustomOp*>(op);
801 Возвращает self->input_types_[indice] == ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED ? INPUT_OUTPUT_VARIADIC : INPUT_OUTPUT_OPTIONAL
```

<a id="sym-535216"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0902

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 804 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0902(const OrtCustomOp* op, size_t indice)
```

Лямбда AST · строки 804–807

```
804 Захват лямбды — []
805 Объявляет — auto self = reinterpret_cast<const OrtLiteCustomOp*>(op);
806 Возвращает self->output_types_[indice] == ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED ? INPUT_OUTPUT_VARIADIC : INPUT_OUTPUT_OPTIONAL
```

<a id="sym-535217"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0a02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 809 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0a02(const OrtCustomOp*)
```

Лямбда AST · строки 809–811

```
809 Захват лямбды — []
810 Возвращает 1
```

<a id="sym-535218"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0b02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 813 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0b02(const OrtCustomOp*)
```

Лямбда AST · строки 813–815

```
813 Захват лямбды — []
814 Возвращает 0
```

<a id="sym-535219"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0c02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 817 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0c02(const OrtCustomOp*)
```

Лямбда AST · строки 817–819

```
817 Захват лямбды — []
818 Возвращает 1
```

<a id="sym-535220"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0d02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 821 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0d02(const OrtCustomOp*)
```

Лямбда AST · строки 821–823

```
821 Захват лямбды — []
822 Возвращает 0
```

<a id="sym-535221"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0e02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 825 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0e02(const OrtCustomOp*)
```

Лямбда AST · строки 825–825

```
825 Захват лямбды — []
825 Возвращает 0
```

<a id="sym-535222"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0f02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 826 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed0f02(const OrtCustomOp*)
```

Лямбда AST · строки 826–826

```
826 Захват лямбды — []
826 Возвращает 0
```

<a id="sym-535223"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed1002

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 827 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed1002(const OrtCustomOp*)
```

Лямбда AST · строки 827–827

```
827 Захват лямбды — []
827 Возвращает 0
```

<a id="sym-535224"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed1102

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 828 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed1102(const OrtCustomOp*)
```

Лямбда AST · строки 828–828

```
828 Захват лямбды — []
828 Возвращает 0
```

<a id="sym-535225"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed1202

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 836 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed1202(const OrtCustomOp* op)
```

Лямбда AST · строки 836–839

```
836 Захват лямбды — []
837 Объявляет — auto self = reinterpret_cast<const OrtLiteCustomOp*>(op);
838 Возвращает self->start_ver_
```

<a id="sym-535226"></a>

## Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed1302

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 841 · function

```
Ort::Custom::OrtLiteCustomOp::PARSE_ARGS::__anonb4108eed1302(const OrtCustomOp* op)
```

Лямбда AST · строки 841–844

```
841 Захват лямбды — []
842 Объявляет — auto self = reinterpret_cast<const OrtLiteCustomOp*>(op);
843 Возвращает self->end_ver_
```

<a id="sym-535227"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 891 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc(const char * op_name,const char * execution_provider,ComputeFn compute_fn,ShapeInferFn shape_infer_fn={},int start_ver=1,int end_ver=MAX_CUSTOM_OP_END_VER)
```

AST · строки 891–929

```
896 Инициализирует — : OrtLiteCustomOp(op_name, execution_provider, shape_infer_fn, start_ver, end_ver)
897 Записывает в compute_fn_ значение reinterpret_cast<void*>(compute_fn)
898 Вызывает ParseArgs<Args...>(input_types_, output_types_)
900 Записывает в OrtCustomOp::KernelCompute значение [](void* op_kernel, OrtKernelContext* context) { auto kernel = reinterpret_cast<Kernel*>(op_kernel); std::vector<ArgPtr> args; auto t = CreateTuple<0, 0, Args...>(context, args, kernel->num_input_, kernel->num_output_, kernel->ep_); std::apply([kernel](Args const&... t_args) { kernel->compute_fn_(t_args...); }, t); }
907 Записывает в OrtCustomOp::CreateKernel значение [](const OrtCustomOp* this_, const OrtApi* ort_api, const OrtKernelInfo* info) { auto kernel = std::make_unique<Kernel>(); auto me = static_cast<const MyType*>(this_); kernel->compute_fn_ = reinterpret_cast<ComputeFn>(me->compute_fn_); Ort::ThrowOnError(ort_api->KernelInfo_GetInputCount(info, &kernel->num_input_)); Ort::ThrowOnError(ort_api->KernelInfo_GetOutputCount(info, &kernel->num_output_)); auto self = static_cast<const OrtLiteCustomFunc*>(this_); kernel->ep_ = self->execution_provider_; return reinterpret_cast<void*>(kernel.release()); }
918 Записывает в OrtCustomOp::KernelDestroy значение [](void* op_kernel) { delete reinterpret_cast<Kernel*>(op_kernel); }
922 Если (shape_infer_fn_)
923   Записывает в OrtCustomOp::InferOutputShapeFn значение [](const OrtCustomOp* op, OrtShapeInferContext* ort_ctx) -> OrtStatusPtr { auto shape_info_fn = static_cast<const MyType*>(op)->shape_infer_fn_; ShapeInferContext ctx(&GetApi(), ort_ctx); return shape_info_fn(ctx); }
```

<a id="sym-535228"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1402

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 900 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1402(void* op_kernel, OrtKernelContext* context)
```

Лямбда AST · строки 900–905

```
900 Захват лямбды — []
901 Объявляет — auto kernel = reinterpret_cast<Kernel*>(op_kernel);
902 Объявляет — std::vector<ArgPtr> args;
903 Объявляет — auto t = CreateTuple<0, 0, Args...>(context, args, kernel->num_input_, kernel->num_output_, kernel->ep_);
904 Вызывает std::apply([kernel](Args const&... t_args) { kernel->compute_fn_(t_args...); }, t)
```

<a id="sym-535229"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1402::__anonb4108eed1502

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 904 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1402::__anonb4108eed1502(Args const&... t_args)
```

Лямбда AST · строки 904–904

```
904 Захват лямбды — [kernel]
904 Вызывает kernel->compute_fn_(t_args...)
```

<a id="sym-535230"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1602

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 907 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1602(const OrtCustomOp* this_, const OrtApi* ort_api, const OrtKernelInfo* info)
```

Лямбда AST · строки 907–916

```
907 Захват лямбды — []
908 Объявляет — auto kernel = std::make_unique<Kernel>();
909 Объявляет — auto me = static_cast<const MyType*>(this_);
910 Записывает в kernel->compute_fn_ значение reinterpret_cast<ComputeFn>(me->compute_fn_)
911 Вызывает Ort::ThrowOnError(ort_api->KernelInfo_GetInputCount(info, &kernel->num_input_))
912 Вызывает Ort::ThrowOnError(ort_api->KernelInfo_GetOutputCount(info, &kernel->num_output_))
913 Объявляет — auto self = static_cast<const OrtLiteCustomFunc*>(this_);
914 Записывает в kernel->ep_ значение self->execution_provider_
915 Возвращает reinterpret_cast<void*>(kernel.release())
```

<a id="sym-535231"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1702

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 918 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1702(void* op_kernel)
```

Лямбда AST · строки 918–920

```
918 Захват лямбды — []
919 Операция — delete reinterpret_cast<Kernel*>(op_kernel)
```

<a id="sym-535232"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1802

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 923 · function

```
OrtStatusPtr Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1802(const OrtCustomOp* op, OrtShapeInferContext* ort_ctx)
```

Лямбда AST · строки 923–927

```
923 Захват лямбды — []
924 Объявляет — auto shape_info_fn = static_cast<const MyType*>(op)->shape_infer_fn_;
925 Объявляет — ShapeInferContext ctx(&GetApi(), ort_ctx);
926 Возвращает shape_info_fn(ctx)
```

<a id="sym-535233"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 931 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc(const char * op_name,const char * execution_provider,ComputeFnReturnStatus compute_fn_return_status,ShapeInferFn shape_infer_fn={},int start_ver=1,int end_ver=MAX_CUSTOM_OP_END_VER)
```

AST · строки 931–969

```
936 Инициализирует — : OrtLiteCustomOp(op_name, execution_provider, shape_infer_fn, start_ver, end_ver)
937 Записывает в compute_fn_return_status_ значение reinterpret_cast<void*>(compute_fn_return_status)
938 Вызывает ParseArgs<Args...>(input_types_, output_types_)
940 Записывает в OrtCustomOp::KernelComputeV2 значение [](void* op_kernel, OrtKernelContext* context) -> OrtStatusPtr { auto kernel = reinterpret_cast<Kernel*>(op_kernel); std::vector<ArgPtr> args; auto t = CreateTuple<0, 0, Args...>(context, args, kernel->num_input_, kernel->num_output_, kernel->ep_); return std::apply([kernel](Args const&... t_args) { Status status = kernel->compute_fn_return_status_(t_args...); return status.release(); }, t); }
947 Записывает в OrtCustomOp::CreateKernel значение [](const OrtCustomOp* this_, const OrtApi* ort_api, const OrtKernelInfo* info) { auto kernel = std::make_unique<Kernel>(); auto me = static_cast<const MyType*>(this_); kernel->compute_fn_return_status_ = reinterpret_cast<ComputeFnReturnStatus>(me->compute_fn_return_status_); Ort::ThrowOnError(ort_api->KernelInfo_GetInputCount(info, &kernel->num_input_)); Ort::ThrowOnError(ort_api->KernelInfo_GetOutputCount(info, &kernel->num_output_)); auto self = static_cast<const OrtLiteCustomFunc*>(this_); kernel->ep_ = self->execution_provider_; return reinterpret_cast<void*>(kernel.release()); }
958 Записывает в OrtCustomOp::KernelDestroy значение [](void* op_kernel) { delete reinterpret_cast<Kernel*>(op_kernel); }
962 Если (shape_infer_fn_)
963   Записывает в OrtCustomOp::InferOutputShapeFn значение [](const OrtCustomOp* op, OrtShapeInferContext* ort_ctx) -> OrtStatusPtr { auto shape_info_fn = static_cast<const MyType*>(op)->shape_infer_fn_; ShapeInferContext ctx(&GetApi(), ort_ctx); return shape_info_fn(ctx); }
```

<a id="sym-535234"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1902

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 940 · function

```
OrtStatusPtr Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1902(void* op_kernel, OrtKernelContext* context)
```

Лямбда AST · строки 940–945

```
940 Захват лямбды — []
941 Объявляет — auto kernel = reinterpret_cast<Kernel*>(op_kernel);
942 Объявляет — std::vector<ArgPtr> args;
943 Объявляет — auto t = CreateTuple<0, 0, Args...>(context, args, kernel->num_input_, kernel->num_output_, kernel->ep_);
944 Возвращает std::apply([kernel](Args const&... t_args) { Status status = kernel->compute_fn_return_status_(t_args...); return status.release(); }, t)
```

<a id="sym-535235"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1902::__anonb4108eed1a02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 944 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1902::__anonb4108eed1a02(Args const&... t_args)
```

Лямбда AST · строки 944–944

```
944 Захват лямбды — [kernel]
944 Объявляет — Status status = kernel->compute_fn_return_status_(t_args...);
944 Возвращает status.release()
```

<a id="sym-535236"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1b02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 947 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1b02(const OrtCustomOp* this_, const OrtApi* ort_api, const OrtKernelInfo* info)
```

Лямбда AST · строки 947–956

```
947 Захват лямбды — []
948 Объявляет — auto kernel = std::make_unique<Kernel>();
949 Объявляет — auto me = static_cast<const MyType*>(this_);
950 Записывает в kernel->compute_fn_return_status_ значение reinterpret_cast<ComputeFnReturnStatus>(me->compute_fn_return_status_)
951 Вызывает Ort::ThrowOnError(ort_api->KernelInfo_GetInputCount(info, &kernel->num_input_))
952 Вызывает Ort::ThrowOnError(ort_api->KernelInfo_GetOutputCount(info, &kernel->num_output_))
953 Объявляет — auto self = static_cast<const OrtLiteCustomFunc*>(this_);
954 Записывает в kernel->ep_ значение self->execution_provider_
955 Возвращает reinterpret_cast<void*>(kernel.release())
```

<a id="sym-535237"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1c02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 958 · function

```
Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1c02(void* op_kernel)
```

Лямбда AST · строки 958–960

```
958 Захват лямбды — []
959 Операция — delete reinterpret_cast<Kernel*>(op_kernel)
```

<a id="sym-535238"></a>

## Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1d02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 963 · function

```
OrtStatusPtr Ort::Custom::OrtLiteCustomFunc::OrtLiteCustomFunc::__anonb4108eed1d02(const OrtCustomOp* op, OrtShapeInferContext* ort_ctx)
```

Лямбда AST · строки 963–967

```
963 Захват лямбды — []
964 Объявляет — auto shape_info_fn = static_cast<const MyType*>(op)->shape_infer_fn_;
965 Объявляет — ShapeInferContext ctx(&GetApi(), ort_ctx);
966 Возвращает shape_info_fn(ctx)
```

<a id="sym-535239"></a>

## Ort::Custom::OrtLiteCustomStruct::OrtLiteCustomStruct

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1005 · function

```
Ort::Custom::OrtLiteCustomStruct::OrtLiteCustomStruct(const char * op_name,const char * execution_provider,int start_ver=1,int end_ver=MAX_CUSTOM_OP_END_VER)
```

AST · строки 1005–1026

```
1008 Инициализирует — : OrtLiteCustomOp(op_name, execution_provider, {}, start_ver, end_ver)
1009 Вызывает SetCompute(&CustomOp::Compute)
1011 Записывает в OrtCustomOp::CreateKernel значение [](const OrtCustomOp* this_, const OrtApi* ort_api, const OrtKernelInfo* info) { auto kernel = std::make_unique<Kernel>(); Ort::ThrowOnError(ort_api->KernelInfo_GetInputCount(info, &kernel->num_input_)); Ort::ThrowOnError(ort_api->KernelInfo_GetOutputCount(info, &kernel->num_output_)); kernel->custom_op_ = std::make_unique<CustomOp>(ort_api, info); auto self = static_cast<const OrtLiteCustomStruct*>(this_); kernel->ep_ = self->execution_provider_; return reinterpret_cast<void*>(kernel.release()); }
1021 Записывает в OrtCustomOp::KernelDestroy значение [](void* op_kernel) { delete reinterpret_cast<Kernel*>(op_kernel); }
1025 Вызывает SetShapeInfer<CustomOp>(0)
```

<a id="sym-535240"></a>

## Ort::Custom::OrtLiteCustomStruct::OrtLiteCustomStruct::__anonb4108eed1e02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1011 · function

```
Ort::Custom::OrtLiteCustomStruct::OrtLiteCustomStruct::__anonb4108eed1e02(const OrtCustomOp* this_, const OrtApi* ort_api, const OrtKernelInfo* info)
```

Лямбда AST · строки 1011–1019

```
1011 Захват лямбды — []
1012 Объявляет — auto kernel = std::make_unique<Kernel>();
1013 Вызывает Ort::ThrowOnError(ort_api->KernelInfo_GetInputCount(info, &kernel->num_input_))
1014 Вызывает Ort::ThrowOnError(ort_api->KernelInfo_GetOutputCount(info, &kernel->num_output_))
1015 Записывает в kernel->custom_op_ значение std::make_unique<CustomOp>(ort_api, info)
1016 Объявляет — auto self = static_cast<const OrtLiteCustomStruct*>(this_);
1017 Записывает в kernel->ep_ значение self->execution_provider_
1018 Возвращает reinterpret_cast<void*>(kernel.release())
```

<a id="sym-535241"></a>

## Ort::Custom::OrtLiteCustomStruct::OrtLiteCustomStruct::__anonb4108eed1f02

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1021 · function

```
Ort::Custom::OrtLiteCustomStruct::OrtLiteCustomStruct::__anonb4108eed1f02(void* op_kernel)
```

Лямбда AST · строки 1021–1023

```
1021 Захват лямбды — []
1022 Операция — delete reinterpret_cast<Kernel*>(op_kernel)
```

<a id="sym-535242"></a>

## Ort::Custom::OrtLiteCustomStruct::SetCompute

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1029 · function

```
void Ort::Custom::OrtLiteCustomStruct::SetCompute(CustomComputeFn<Args...>)
```

AST · строки 1029–1037

```
1030 Вызывает ParseArgs<Args...>(input_types_, output_types_)
1031 Записывает в OrtCustomOp::KernelCompute значение [](void* op_kernel, OrtKernelContext* context) { auto kernel = reinterpret_cast<Kernel*>(op_kernel); ArgPtrs args; auto t = CreateTuple<0, 0, Args...>(context, args, kernel->num_input_, kernel->num_output_, kernel->ep_); std::apply([kernel](Args const&... t_args) { kernel->custom_op_->Compute(t_args...); }, t); }
```

<a id="sym-535243"></a>

## Ort::Custom::OrtLiteCustomStruct::SetCompute::__anonb4108eed2002

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1031 · function

```
Ort::Custom::OrtLiteCustomStruct::SetCompute::__anonb4108eed2002(void* op_kernel, OrtKernelContext* context)
```

Лямбда AST · строки 1031–1036

```
1031 Захват лямбды — []
1032 Объявляет — auto kernel = reinterpret_cast<Kernel*>(op_kernel);
1033 Объявляет — ArgPtrs args;
1034 Объявляет — auto t = CreateTuple<0, 0, Args...>(context, args, kernel->num_input_, kernel->num_output_, kernel->ep_);
1035 Вызывает std::apply([kernel](Args const&... t_args) { kernel->custom_op_->Compute(t_args...); }, t)
```

<a id="sym-535244"></a>

## Ort::Custom::OrtLiteCustomStruct::SetCompute::__anonb4108eed2002::__anonb4108eed2102

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1035 · function

```
Ort::Custom::OrtLiteCustomStruct::SetCompute::__anonb4108eed2002::__anonb4108eed2102(Args const&... t_args)
```

Лямбда AST · строки 1035–1035

```
1035 Захват лямбды — [kernel]
1035 Вызывает kernel->custom_op_->Compute(t_args...)
```

<a id="sym-535245"></a>

## Ort::Custom::OrtLiteCustomStruct::SetCompute

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1040 · function

```
void Ort::Custom::OrtLiteCustomStruct::SetCompute(CustomComputeFnReturnStatus<Args...>)
```

AST · строки 1040–1048

```
1041 Вызывает ParseArgs<Args...>(input_types_, output_types_)
1042 Записывает в OrtCustomOp::KernelComputeV2 значение [](void* op_kernel, OrtKernelContext* context) -> OrtStatusPtr { auto kernel = reinterpret_cast<Kernel*>(op_kernel); ArgPtrs args; auto t = CreateTuple<0, 0, Args...>(context, args, kernel->num_input_, kernel->num_output_, kernel->ep_); return std::apply([kernel](Args const&... t_args) { Status status = kernel->custom_op_->Compute(t_args...); return status.release(); }, t); }
```

<a id="sym-535246"></a>

## Ort::Custom::OrtLiteCustomStruct::SetCompute::__anonb4108eed2202

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1042 · function

```
OrtStatusPtr Ort::Custom::OrtLiteCustomStruct::SetCompute::__anonb4108eed2202(void* op_kernel, OrtKernelContext* context)
```

Лямбда AST · строки 1042–1047

```
1042 Захват лямбды — []
1043 Объявляет — auto kernel = reinterpret_cast<Kernel*>(op_kernel);
1044 Объявляет — ArgPtrs args;
1045 Объявляет — auto t = CreateTuple<0, 0, Args...>(context, args, kernel->num_input_, kernel->num_output_, kernel->ep_);
1046 Возвращает std::apply([kernel](Args const&... t_args) { Status status = kernel->custom_op_->Compute(t_args...); return status.release(); }, t)
```

<a id="sym-535247"></a>

## Ort::Custom::OrtLiteCustomStruct::SetCompute::__anonb4108eed2202::__anonb4108eed2302

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1046 · function

```
Ort::Custom::OrtLiteCustomStruct::SetCompute::__anonb4108eed2202::__anonb4108eed2302(Args const&... t_args)
```

Лямбда AST · строки 1046–1046

```
1046 Захват лямбды — [kernel]
1046 Объявляет — Status status = kernel->custom_op_->Compute(t_args...);
1046 Возвращает status.release()
```

<a id="sym-535248"></a>

## Ort::Custom::OrtLiteCustomStruct::SetShapeInfer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1051 · function

```
decltype(& C::InferOutputShape) Ort::Custom::OrtLiteCustomStruct::SetShapeInfer(decltype(& C::InferOutputShape) )
```

AST · строки 1051–1057

```
1052 Записывает в OrtCustomOp::InferOutputShapeFn значение [](const OrtCustomOp*, OrtShapeInferContext* ort_ctx) -> OrtStatusPtr { ShapeInferContext ctx(&GetApi(), ort_ctx); return C::InferOutputShape(ctx); }
1056 Возвращает {}
```

<a id="sym-535249"></a>

## Ort::Custom::OrtLiteCustomStruct::SetShapeInfer::__anonb4108eed2402

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1052 · function

```
OrtStatusPtr Ort::Custom::OrtLiteCustomStruct::SetShapeInfer::__anonb4108eed2402(const OrtCustomOp*, OrtShapeInferContext* ort_ctx)
```

Лямбда AST · строки 1052–1055

```
1052 Захват лямбды — []
1053 Объявляет — ShapeInferContext ctx(&GetApi(), ort_ctx);
1054 Возвращает C::InferOutputShape(ctx)
```

<a id="sym-535250"></a>

## Ort::Custom::OrtLiteCustomStruct::SetShapeInfer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1060 · function

```
void Ort::Custom::OrtLiteCustomStruct::SetShapeInfer(...)
```

AST · строки 1060–1062

```
1061 Записывает в OrtCustomOp::InferOutputShapeFn значение {}
```

<a id="sym-535251"></a>

## Ort::Custom::CreateLiteCustomOp

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1068 · function

```
OrtLiteCustomOp * Ort::Custom::CreateLiteCustomOp(const char * op_name,const char * execution_provider,void (* custom_compute_fn)(Args...),Status (* shape_infer_fn)(ShapeInferContext &)={},int start_ver=1,int end_ver=MAX_CUSTOM_OP_END_VER)
```

AST · строки 1068–1076

```
1074 Операция — using LiteOp = OrtLiteCustomFunc<Args...>;
1075 Возвращает std::make_unique<LiteOp>(op_name, execution_provider, custom_compute_fn, shape_infer_fn, start_ver, end_ver).release()
```

<a id="sym-535252"></a>

## Ort::Custom::CreateLiteCustomOp

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1079 · function

```
OrtLiteCustomOp * Ort::Custom::CreateLiteCustomOp(const char * op_name,const char * execution_provider,Status (* custom_compute_fn_v2)(Args...),Status (* shape_infer_fn)(ShapeInferContext &)={},int start_ver=1,int end_ver=MAX_CUSTOM_OP_END_VER)
```

AST · строки 1079–1087

```
1085 Операция — using LiteOp = OrtLiteCustomFunc<Args...>;
1086 Возвращает std::make_unique<LiteOp>(op_name, execution_provider, custom_compute_fn_v2, shape_infer_fn, start_ver, end_ver).release()
```

<a id="sym-535253"></a>

## Ort::Custom::CreateLiteCustomOp

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_lite_custom_op.h, строка 1090 · function

```
OrtLiteCustomOp * Ort::Custom::CreateLiteCustomOp(const char * op_name,const char * execution_provider,int start_ver=1,int end_ver=MAX_CUSTOM_OP_END_VER)
```

AST · строки 1090–1096

```
1094 Операция — using LiteOp = OrtLiteCustomStruct<CustomOp>;
1095 Возвращает std::make_unique<LiteOp>(op_name, execution_provider, start_ver, end_ver).release()
```

<a id="sym-535254"></a>

## UFTextCrash::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/FTextCrash.h, строка 33 · prototype

```
void UFTextCrash::InitializeEnvironmentSettings()
```

[Разбор связанной реализации](symbols-0536.md#sym-535267)

<a id="sym-535255"></a>

## UFTextCrash::ExecuteClientUnitTest

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/FTextCrash.h, строка 35 · prototype

```
void UFTextCrash::ExecuteClientUnitTest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535268)

<a id="sym-535256"></a>

## UFTextCrash::NotifyProcessLog

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/FTextCrash.h, строка 37 · prototype

```
void UFTextCrash::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

[Разбор связанной реализации](symbols-0536.md#sym-535269)

<a id="sym-535257"></a>

## UNetBitsTest::ExecuteUnitTest

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/NetBitsTest.h, строка 21 · prototype

```
bool UNetBitsTest::ExecuteUnitTest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535271)

<a id="sym-535258"></a>

## UUTT61_DebugReplicateData::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/Obsolete/UTT61_DebugReplicateData.h, строка 54 · prototype

```
void UUTT61_DebugReplicateData::InitializeEnvironmentSettings()
```

[Разбор связанной реализации](symbols-0536.md#sym-535273)

<a id="sym-535259"></a>

## UUTT61_DebugReplicateData::NotifyAllowNetActor

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/Obsolete/UTT61_DebugReplicateData.h, строка 56 · prototype

```
void UUTT61_DebugReplicateData::NotifyAllowNetActor(UClass * ActorClass,bool bActorChannel,bool & bBlockActor)
```

[Разбор связанной реализации](symbols-0536.md#sym-535274)

<a id="sym-535260"></a>

## UUTT61_DebugReplicateData::NotifyNetActor

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/Obsolete/UTT61_DebugReplicateData.h, строка 58 · prototype

```
void UUTT61_DebugReplicateData::NotifyNetActor(UActorChannel * ActorChannel,AActor * Actor)
```

[Разбор связанной реализации](symbols-0536.md#sym-535275)

<a id="sym-535261"></a>

## UUTT61_DebugReplicateData::ExecuteClientUnitTest

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/Obsolete/UTT61_DebugReplicateData.h, строка 60 · prototype

```
void UUTT61_DebugReplicateData::ExecuteClientUnitTest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535276)

<a id="sym-535262"></a>

## UUTT61_DebugReplicateData::NotifyProcessLog

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Classes/UnitTests/Obsolete/UTT61_DebugReplicateData.h, строка 62 · prototype

```
void UUTT61_DebugReplicateData::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

[Разбор связанной реализации](symbols-0536.md#sym-535277)

<a id="sym-535263"></a>

## FNUTUnrealEngine::StartupModule

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/NUTUnrealEngine.cpp, строка 14 · function

```
void FNUTUnrealEngine::StartupModule()
```

AST · строки 14–21

```
16 Вызывает FNUTModuleInterface::StartupModule()
18 Вызывает FShooterGameEnvironment::Register()
19 Вызывает FQAGameEnvironment::Register()
20 Вызывает FUTEnvironment::Register()
```

<a id="sym-535264"></a>

## FNUTUnrealEngine::ShutdownModule

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/NUTUnrealEngine.cpp, строка 23 · function

```
void FNUTUnrealEngine::ShutdownModule()
```

Передаёт управление FNUTModuleInterface::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает FNUTModuleInterface::ShutdownModule()
```

<a id="sym-535265"></a>

## IMPLEMENT_MODULE

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/NUTUnrealEngine.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FNUTUnrealEngine,NUTUnrealEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-535266"></a>

## UFTextCrash::UFTextCrash

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/FTextCrash.cpp, строка 15 · function

```
UFTextCrash::UFTextCrash(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–40

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в UnitTestName значение TEXT("FTextCrash")
19 Записывает в UnitTestType значение TEXT("Exploit")
21 Записывает в UnitTestDate значение FDateTime(2014, 07, 11)
23 Вызывает UnitTestBugTrackIDs.Add(TEXT("JIRA UE-5691"))
25 Вызывает UnitTestCLs.Add(TEXT("2367048 (//depot/UE4/)"))
28 Вызывает ExpectedResult.Add(TEXT("ShooterGame"), EUnitTestVerification::VerifiedFixed)
29 Вызывает ExpectedResult.Add(TEXT("QAGame"), EUnitTestVerification::VerifiedFixed)
30 Вызывает ExpectedResult.Add(TEXT("UnrealTournament"), EUnitTestVerification::VerifiedFixed)
31 Вызывает ExpectedResult.Add(TEXT("FortniteGame"), EUnitTestVerification::VerifiedFixed)
32 Вызывает ExpectedResult.Add(TEXT("OrionGame"), EUnitTestVerification::VerifiedFixed)
34 Записывает в UnitTestTimeout значение 60
37 Вызывает SetFlags<EUnitTestFlags::LaunchServer | EUnitTestFlags::AcceptPlayerController | EUnitTestFlags::RequireNUTActor | EUnitTestFlags::ExpectServerCrash | EUnitTestFlags::ExpectDisconnect, EMinClientFlags::AcceptActors | EMinClientFlags::SendRPCs | EMinClientFlags::NotifyNetActors>()
```

<a id="sym-535267"></a>

## UFTextCrash::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/FTextCrash.cpp, строка 42 · function

```
void UFTextCrash::InitializeEnvironmentSettings()
```

AST · строки 42–46

```
44 Записывает в BaseServerURL значение UnitEnv->GetDefaultMap(UnitTestFlags)
45 Записывает в BaseServerParameters значение UnitEnv->GetDefaultServerParameters()
```

<a id="sym-535268"></a>

## UFTextCrash::ExecuteClientUnitTest

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/FTextCrash.cpp, строка 48 · function

```
void UFTextCrash::ExecuteClientUnitTest()
```

AST · строки 48–64

```
51 Если (UnitNUTActor.IsValid())
54   Объявляет — FText BlankText;
56   Вызывает UnitNUTActor->ServerReceiveText(BlankText)
62   Вызывает SendGenericExploitFailLog()
```

<a id="sym-535269"></a>

## UFTextCrash::NotifyProcessLog

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/FTextCrash.cpp, строка 67 · function

```
void UFTextCrash::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

AST · строки 67–89

```
69 Вызывает Super::NotifyProcessLog(InProcess, InLogLines)
71 Если (InProcess.HasSameObject(ServerHandle.Pin().Get()))
73   Объявляет — const TCHAR* AssertLog = TEXT("Unhandled Exception: EXCEPTION_ACCESS_VIOLATION reading address");
75   Перебор — for (auto CurLine : InLogLines)
77     Если (CurLine.Contains(AssertLog))
79       Записывает в VerificationState значение EUnitTestVerification::VerifiedNotFixed
80       Выходит из ближайшего цикла или switch — break;
82     Иначе
82       Если (CurLine.Contains(GetGenericExploitFailLog()))
84         Записывает в VerificationState значение EUnitTestVerification::VerifiedFixed
85         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-535270"></a>

## UNetBitsTest::UNetBitsTest

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/NetBitsTest.cpp, строка 13 · function

```
UNetBitsTest::UNetBitsTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–28

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в UnitTestName значение TEXT("NetBitsTest")
17 Записывает в UnitTestType значение TEXT("Test")
19 Записывает в UnitTestDate значение FDateTime(2016, 03, 19)
21 Записывает в UnitTestTimeout значение 60
23 Записывает в bWorkInProgress значение true
27 Вызывает ExpectedResult.Add(TEXT("ShooterGame"), EUnitTestVerification::VerifiedFixed)
```

<a id="sym-535271"></a>

## UNetBitsTest::ExecuteUnitTest

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/NetBitsTest.cpp, строка 30 · function

```
bool UNetBitsTest::ExecuteUnitTest()
```

AST с фрагментами · строки 30–380

```
32 Объявляет — bool bSuccess = true;
34 Объявляет — TMap<FString, bool> TestResults;
36 Объявляет — uint32 ReadValue = 0;
39 Ветка препроцессора — #if 0
42   Объявляет — FBitWriter Writer(0, true);
43   Объявляет — uint32 WriteValue = 0;
45   Вызывает Writer.SerializeInt(WriteValue, 0)
47   Вызывает TestResults.Add(TEXT("Zero range write"), Writer.GetNumBits() == 0)
52 Ветка препроцессора — #if 0
55   Объявляет — FBitWriter Writer(0, true);
56   Объявляет — uint32 WriteValue = 0;
58   Вызывает Writer.SerializeInt(WriteValue, 1)
60   Вызывает TestResults.Add(TEXT("One range write"), Writer.GetNumBits() == 1)
66 Объявляет — FBitWriter Writer(0, true);
67 Объявляет — uint32 WriteValue = 0;
69 Вызывает Writer.SerializeInt(WriteValue, 2)
71 Вызывает TestResults.Add(TEXT("Two range write"), !Writer.IsError() && Writer.GetNumBits() == 1)
74 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
76 Вызывает Reader.SerializeInt(ReadValue, 2)
78 Вызывает TestResults.Add(TEXT("Two range read"), !Reader.IsError() && ReadValue == WriteValue)
83 Объявляет — FBitWriter Writer(0, true);
84 Объявляет — uint32 WriteValue = 1;
86 Вызывает Writer.SerializeInt(WriteValue, 2)
88 Вызывает TestResults.Add(TEXT("One Value, Two range write"), !Writer.IsError() && Writer.GetNumBits() == 1)
91 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
93 Вызывает Reader.SerializeInt(ReadValue, 2)
95 Вызывает TestResults.Add(TEXT("One Value, Two range read"), !Reader.IsError() && ReadValue == WriteValue)
99 Ветка препроцессора — #if 0
102   Объявляет — FBitWriter Writer(0, true);
103   Объявляет — uint32 WriteValue = 2;
105   Вызывает Writer.SerializeInt(WriteValue, 2)
107   Вызывает TestResults.Add(TEXT("Two Value, Two range write (FAILURE)"), !Writer.IsError() && Writer.GetNumBits() == 1)
110   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
112   Вызывает Reader.SerializeInt(ReadValue, 2)
114   Вызывает TestResults.Add(TEXT("Two Value, Two range read (FAILURE)"), !Reader.IsError() && ReadValue == 1)
121 Объявляет — FBitWriter Writer(0, true);
122 Объявляет — uint32 WriteValue = 0;
124 Вызывает Writer.SerializeInt(WriteValue, 3)
126 Вызывает TestResults.Add(TEXT("Zero Value, Three range write"), !Writer.IsError() && Writer.GetNumBits() == 2)
129 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
131 Вызывает Reader.SerializeInt(ReadValue, 3)
133 Вызывает TestResults.Add(TEXT("Zero Value, Three range read"), !Reader.IsError() && ReadValue == WriteValue)
138 Объявляет — FBitWriter Writer(0, true);
139 Объявляет — uint32 WriteValue = 1;
141 Вызывает Writer.SerializeInt(WriteValue, 3)
143 Вызывает TestResults.Add(TEXT("One Value, Three range write"), !Writer.IsError() && Writer.GetNumBits() == 1)
146 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
148 Вызывает Reader.SerializeInt(ReadValue, 3)
150 Вызывает TestResults.Add(TEXT("One Value, Three range read"), !Reader.IsError() && ReadValue == WriteValue)
155 Объявляет — FBitWriter Writer(0, true);
156 Объявляет — uint32 WriteValue = 2;
158 Вызывает Writer.SerializeInt(WriteValue, 3)
160 Вызывает TestResults.Add(TEXT("Two Value, Three range write"), !Writer.IsError() && Writer.GetNumBits() == 2)
163 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
165 Вызывает Reader.SerializeInt(ReadValue, 3)
167 Вызывает TestResults.Add(TEXT("Two Value, Three range read"), !Reader.IsError() && ReadValue == WriteValue)
171 Ветка препроцессора — #if 0
174   Объявляет — FBitWriter Writer(0, true);
175   Объявляет — uint32 WriteValue = 3;
177   Вызывает Writer.SerializeInt(WriteValue, 3)
179   Вызывает TestResults.Add(TEXT("Three Value, Three range write (FAILURE)"), !Writer.IsError() && Writer.GetNumBits() == 2)
182   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
184   Вызывает Reader.SerializeInt(ReadValue, 3)
186   Вызывает TestResults.Add(TEXT("Three Value, Three range read (FAILURE)"), !Reader.IsError() && ReadValue == 2)
192 Объявляет — FBitWriter Writer(0, true);
193 Объявляет — uint32 WriteValue = 0;
195 Вызывает Writer.SerializeInt(WriteValue, 4294967295U)
197 Вызывает TestResults.Add(TEXT("Zero Value, Max uint32 range write"), !Writer.IsError() && Writer.GetNumBits() == 32)
200 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
202 Вызывает Reader.SerializeInt(ReadValue, 4294967295U)
204 Вызывает TestResults.Add(TEXT("Zero Value, Max uint32 range read"), !Reader.IsError() && ReadValue == WriteValue)
209 Объявляет — FBitWriter Writer(0, true);
210 Объявляет — uint32 WriteValue = 4294967294U;
212 Вызывает Writer.SerializeInt(WriteValue, 4294967295U)
214 Вызывает TestResults.Add(TEXT("Max uint32 Value minus 1, Max uint32 range write"), !Writer.IsError() && Writer.GetNumBits() == 32)
217 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
219 Вызывает Reader.SerializeInt(ReadValue, 4294967295U)
221 Вызывает TestResults.Add(TEXT("Max uint32 Value minus 1, Max uint32 range read"), !Reader.IsError() && ReadValue == WriteValue)
225 Ветка препроцессора — #if 0
228   Объявляет — FBitWriter Writer(0, true);
229   Объявляет — uint32 WriteValue = 4294967295U;
231   Вызывает Writer.SerializeInt(WriteValue, 4294967295U)
233   Вызывает TestResults.Add(TEXT("Max uint32 Value, Max uint32 range write (FAILURE)"), !Writer.IsError() && Writer.GetNumBits() == 32)
236   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
238   Вызывает Reader.SerializeInt(ReadValue, 4294967295U)
240   Вызывает TestResults.Add(TEXT("Max uint32 Value, Max uint32 range read (FAILURE)"), !Reader.IsError() && ReadValue == WriteValue - 1)
246 Объявляет — uint32 Padding = 0xFFFFFFFFU;
247 Объявляет — FBitWriter Writer(256, false);
249 Объявляет — const uint32 TestValues[] = { 0U, 0x43U, 0x1234U, 0x12345U, 0x7654321U, 0xFFFFFFFFU };
250 Объявляет — const size_t TestValueCount = sizeof(TestValues) / sizeof(TestValues[0]);
251 Цикл — for (uint32 BitOffset = 0; BitOffset <= 32; ++BitOffset)
253   Цикл — for (size_t TestIt = 0; TestIt != TestValueCount; ++TestIt)
255     Объявляет — uint32 TestValue = TestValues[TestIt];
256     Вызывает Writer.Reset()
257     Вызывает Writer.SerializeBits(&Padding, BitOffset)
258     Вызывает Writer.SerializeIntPacked(TestValue)
260     Объявляет — uint32 ReadPadding = 0;
261     Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
262     Вызывает Reader.SerializeBits(&ReadPadding, BitOffset)
263     Вызывает Reader.SerializeIntPacked(ReadValue)
264     Если (BitOffset == 0 || ReadValue != TestValue)
265       Вызывает TestResults.Add(FString::Printf(TEXT("SerializeIntPacked 0x%08X, got 0x%08X with bit offset %u"), TestValue, ReadValue, BitOffset), !Writer.IsError() && ReadValue == TestValue)
271 Ветка препроцессора — #if 0
273   Цикл — for (uint32 MaxValue=3; MaxValue<9; MaxValue++)
275     Цикл — for (uint32 WriteValue=0; WriteValue<MaxValue; WriteValue++)
277       Объявляет — FBitWriter Writer(0, true);
279       Вызывает Writer.SerializeInt(WriteValue, MaxValue)
281       Вызывает UNIT_LOG(, TEXT("Max: %u, Write: %u, NumBits: %u"), MaxValue, WriteValue, Writer.GetNumBits())
284       Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
286       Объявляет — uint32 ReadValue = 0;
288       Вызывает Reader.SerializeInt(ReadValue, MaxValue)
290       Если (ReadValue == WriteValue)
292         Вызывает UNIT_LOG(, TEXT("Match"))
294       Иначе
296         Вызывает UNIT_LOG(, TEXT("FAILED MATCH"))
305 Объявляет — int64 MaxBits = 0;
307 Цикл — for (uint32 WriteValue=0; WriteValue<MAX_PACKETID; WriteValue++)
309   Объявляет — FBitWriter Writer(0, true);
311   Вызывает Writer.WriteIntWrapped(WriteValue, MAX_PACKETID)
313   Если (Writer.GetNumBits() > MaxBits)
315     Записывает в MaxBits значение Writer.GetNumBits()
319 Вызывает UNIT_LOG(, TEXT("MaxBits: %lli"), MaxBits)
324 Ветка препроцессора — #if 0
326   Вызывает UNIT_LOG(, TEXT("SerializeIntMax test"))
328   Цикл — for (uint32 WriteValue=0; WriteValue<=MAX_PACKET_SIZE; WriteValue++)
330     Объявляет — FBitWriter Writer(0, true);
332     Вызывает Writer.SerializeIntMax(WriteValue, MAX_PACKET_SIZE)
334     Вызывает UNIT_LOG(, TEXT("Write: %u, NumBits: %u"), WriteValue, Writer.GetNumBits())
337     Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
339     Объявляет — uint32 ReadValue = 0;
341     Вызывает Reader.SerializeIntMax(ReadValue, MAX_PACKET_SIZE)
343     Если (ReadValue == WriteValue)
345       Вызывает UNIT_LOG(, TEXT("Match"))
347     Иначе
349       Вызывает UNIT_LOG(, TEXT("FAILED MATCH"))
363 Цикл — for (TMap<FString, bool>::TConstIterator It(TestResults); It; ++It)
365   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Test '%s' returned: %s"), *It.Key(), (It.Value() ? TEXT("Success") : TEXT("FAIL")))
367   Если (!It.Value())
369     Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
374 Если (VerificationState == EUnitTestVerification::Unverified)
376   Записывает в VerificationState значение EUnitTestVerification::VerifiedFixed
379 Возвращает bSuccess
```

<a id="sym-535272"></a>

## UUTT61_DebugReplicateData::UUTT61_DebugReplicateData

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/Obsolete/UTT61_DebugReplicateData.cpp, строка 14 · function

```
UUTT61_DebugReplicateData::UUTT61_DebugReplicateData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–48

```
15 Инициализирует — : Super(ObjectInitializer) , RepClass(FindObject<UClass>(nullptr, TEXT("/Script/GameplayDebugger.GameplayDebuggingReplicator"))) , Replicator(nullptr)
19 Записывает в UnitTestName значение TEXT("ReplicateDataCheck")
20 Записывает в UnitTestType значение TEXT("DevExploit")
23 Записывает в UnitTestDate значение FDateTime(2014, 06, 20)
26 Вызывает UnitTestBugTrackIDs.Add(TEXT("TTP #335193"))
27 Вызывает UnitTestBugTrackIDs.Add(TEXT("TTP #335195"))
29 Вызывает UnitTestBugTrackIDs.Add(TEXT("JIRA UE-4225"))
30 Вызывает UnitTestBugTrackIDs.Add(TEXT("JIRA UE-4209"))
33 Вызывает ExpectedResult.Add(TEXT("ShooterGame"), EUnitTestVerification::VerifiedFixed)
34 Вызывает ExpectedResult.Add(TEXT("QAGame"), EUnitTestVerification::VerifiedFixed)
35 Вызывает ExpectedResult.Add(TEXT("UnrealTournament"), EUnitTestVerification::VerifiedFixed)
36 Вызывает ExpectedResult.Add(TEXT("FortniteGame"), EUnitTestVerification::VerifiedFixed)
38 Записывает в UnitTestTimeout значение 60
41 Вызывает SetFlags<EUnitTestFlags::LaunchServer | EUnitTestFlags::AcceptPlayerController | EUnitTestFlags::RequirePlayerController | EUnitTestFlags::ExpectServerCrash | EUnitTestFlags::ExpectDisconnect, EMinClientFlags::AcceptActors | EMinClientFlags::NotifyNetActors | EMinClientFlags::SendRPCs>()
47 Записывает в bObsolete значение true
```

<a id="sym-535273"></a>

## UUTT61_DebugReplicateData::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/Obsolete/UTT61_DebugReplicateData.cpp, строка 50 · function

```
void UUTT61_DebugReplicateData::InitializeEnvironmentSettings()
```

AST · строки 50–54

```
52 Записывает в BaseServerURL значение UnitEnv->GetDefaultMap(UnitTestFlags)
53 Записывает в BaseServerParameters значение UnitEnv->GetDefaultServerParameters()
```

<a id="sym-535274"></a>

## UUTT61_DebugReplicateData::NotifyAllowNetActor

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/Obsolete/UTT61_DebugReplicateData.cpp, строка 56 · function

```
void UUTT61_DebugReplicateData::NotifyAllowNetActor(UClass * ActorClass,bool bActorChannel,bool & bBlockActor)
```

AST · строки 56–77

```
58 Вызывает Super::NotifyAllowNetActor(ActorClass, bActorChannel, bBlockActor)
60 Если (bBlockActor)
62   Если (RepClass != nullptr)
64     Если (ActorClass->IsChildOf(RepClass))
66       Записывает в bBlockActor значение false
69   Иначе
71     Вызывает UNIT_LOG(ELogType::StatusFailure | ELogType::StatusWarning | ELogType::StyleBold, TEXT("WARNING: Unit test broken. Could not find class 'GameplayDebuggingReplicator'."))
74     Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
```

<a id="sym-535275"></a>

## UUTT61_DebugReplicateData::NotifyNetActor

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/Obsolete/UTT61_DebugReplicateData.cpp, строка 79 · function

```
void UUTT61_DebugReplicateData::NotifyNetActor(UActorChannel * ActorChannel,AActor * Actor)
```

AST · строки 79–106

```
81 Вызывает Super::NotifyNetActor(ActorChannel, Actor)
83 Если (Replicator == nullptr)
85   Если (RepClass != nullptr)
87     Если (Actor->IsA(RepClass))
89       Записывает в Replicator значение Actor
91       Если (Replicator != nullptr)
94         Вызывает ExecuteClientUnitTest()
98   Иначе
100     Вызывает UNIT_LOG(ELogType::StatusFailure | ELogType::StatusWarning | ELogType::StyleBold, TEXT("WARNING: Unit test broken. Could not find class 'GameplayDebuggingReplicator'."))
103     Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
```

<a id="sym-535276"></a>

## UUTT61_DebugReplicateData::ExecuteClientUnitTest

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/Obsolete/UTT61_DebugReplicateData.cpp, строка 108 · function

```
void UUTT61_DebugReplicateData::ExecuteClientUnitTest()
```

AST · строки 108–159

```
111 Если (!Replicator.IsValid())
113   Объявляет — FString LogMsg = TEXT("Sending GameplayDebuggingReplicator summon command");
115   Вызывает ResetTimeout(LogMsg)
116   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
119   Объявляет — FString Cmd = TEXT("GameplayDebugger.GameplayDebuggingReplicator -ForceBeginPlay -GameplayDebuggerHack");
120   Объявляет — bool bSuccess = SendNUTControl(ENUTControlCommand::Summon, Cmd);
122   Если (!bSuccess)
124     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to send summon command - marking unit test as needing update."))
126     Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
130 Иначе
132   Объявляет — FString LogMsg = TEXT("Found replicator - executing exploit");
134   Вызывает ResetTimeout(LogMsg)
135   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
137   Операция — struct ServerReplicateMessageParms { AActor* Actor; uint32 InMessage; uint32 DataView; }
144   Объявляет — ServerReplicateMessageParms Parms;
145   Записывает в Parms.Actor значение nullptr
146   Записывает в Parms.InMessage значение 4
147   Записывает в Parms.DataView значение -1
149   Объявляет — const FName ServerRepMessageName = FName(TEXT("ServerReplicateMessage"));
151   Вызывает Replicator->ProcessEvent(Replicator->FindFunctionChecked(ServerRepMessageName), &Parms)
157   Вызывает SendGenericExploitFailLog()
```

<a id="sym-535277"></a>

## UUTT61_DebugReplicateData::NotifyProcessLog

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Private/UnitTests/Obsolete/UTT61_DebugReplicateData.cpp, строка 161 · function

```
void UUTT61_DebugReplicateData::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

AST · строки 161–183

```
163 Вызывает Super::NotifyProcessLog(InProcess, InLogLines)
165 Если (InProcess.HasSameObject(ServerHandle.Pin().Get()))
167   Объявляет — const TCHAR* AssertLog = TEXT("appError called: Assertion failed: (Index >= 0) & (Index < ArrayNum)");
169   Перебор — for (auto CurLine : InLogLines)
171     Если (CurLine.Contains(AssertLog))
173       Записывает в VerificationState значение EUnitTestVerification::VerifiedNotFixed
174       Выходит из ближайшего цикла или switch — break;
176     Иначе
176       Если (CurLine.Contains(GetGenericExploitFailLog()))
178         Записывает в VerificationState значение EUnitTestVerification::VerifiedFixed
179         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-535278"></a>

## INUTUnrealEngine::INUTUnrealEngine

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/INUTUnrealEngine.h, строка 15 · function

```
INUTUnrealEngine::INUTUnrealEngine()
```

AST · строки 15–18

```
16 Инициализирует — : FNUTModuleInterface(TEXT("NUTUnrealEngine"))
17 Пустое тело функции.
```

<a id="sym-535279"></a>

## INUTUnrealEngine::Get

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/INUTUnrealEngine.h, строка 20 · function

```
INUTUnrealEngine & INUTUnrealEngine::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::LoadModuleChecked<INUTUnrealEngine>("NUTUnrealEngine")
```

<a id="sym-535280"></a>

## INUTUnrealEngine::IsAvailable

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/INUTUnrealEngine.h, строка 25 · function

```
bool INUTUnrealEngine::IsAvailable()
```

AST · строки 25–28

```
27 Возвращает FModuleManager::Get().IsModuleLoaded("NUTUnrealEngine")
```

<a id="sym-535281"></a>

## FShooterGameEnvironment::FShooterGameEnvironment

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 20 · function

```
FShooterGameEnvironment::FShooterGameEnvironment()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-535282"></a>

## FShooterGameEnvironment::Register

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 24 · function

```
void FShooterGameEnvironment::Register()
```

AST · строки 24–27

```
26 Вызывает AddUnitTestEnvironment(TEXT("ShooterGame"), new FShooterGameEnvironment())
```

<a id="sym-535283"></a>

## FShooterGameEnvironment::GetDefaultMap

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 30 · function

```
FString FShooterGameEnvironment::GetDefaultMap(EUnitTestFlags UnitTestFlags)
```

AST · строки 30–41

```
32 Объявляет — FString ReturnVal = FUnitTestEnvironment::GetDefaultMap(UnitTestFlags);
33 Объявляет — FString CurrentGame = FApp::GetProjectName();
35 Если (CurrentGame == TEXT("ShooterGame"))
37   Записывает в ReturnVal значение TEXT("Sanctuary")
40 Возвращает ReturnVal
```

<a id="sym-535284"></a>

## FQAGameEnvironment::FQAGameEnvironment

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 50 · function

```
FQAGameEnvironment::FQAGameEnvironment()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-535285"></a>

## FQAGameEnvironment::Register

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 54 · function

```
void FQAGameEnvironment::Register()
```

AST · строки 54–57

```
56 Вызывает AddUnitTestEnvironment(TEXT("QAGame"), new FQAGameEnvironment())
```

<a id="sym-535286"></a>

## FQAGameEnvironment::GetDefaultMap

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 60 · function

```
FString FQAGameEnvironment::GetDefaultMap(EUnitTestFlags UnitTestFlags)
```

AST · строки 60–71

```
62 Объявляет — FString ReturnVal = FUnitTestEnvironment::GetDefaultMap(UnitTestFlags);
63 Объявляет — FString CurrentGame = FApp::GetProjectName();
65 Если (CurrentGame == TEXT("QAGame"))
67   Записывает в ReturnVal значение TEXT("QAEntry")
70 Возвращает ReturnVal
```

<a id="sym-535287"></a>

## FUTEnvironment::FUTEnvironment

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 82 · function

```
FUTEnvironment::FUTEnvironment()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-535288"></a>

## FUTEnvironment::Register

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 86 · function

```
void FUTEnvironment::Register()
```

AST · строки 86–89

```
88 Вызывает AddUnitTestEnvironment(TEXT("UnrealTournament"), new FUTEnvironment())
```

<a id="sym-535289"></a>

## FUTEnvironment::GetDefaultMap

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 92 · function

```
FString FUTEnvironment::GetDefaultMap(EUnitTestFlags UnitTestFlags)
```

AST · строки 92–103

```
94 Объявляет — FString ReturnVal = FUnitTestEnvironment::GetDefaultMap(UnitTestFlags);
95 Объявляет — FString CurrentGame = FApp::GetProjectName();
97 Если (CurrentGame == TEXT("UnrealTournament"))
99   Записывает в ReturnVal значение TEXT("DM-DeckTest")
102 Возвращает ReturnVal
```

<a id="sym-535290"></a>

## FUTEnvironment::GetDefaultClientConnectURL

Plugins/NetcodeUnitTest/NUTUnrealEngine/Source/NUTUnrealEngine/Public/UnrealEngineEnvironment.h, строка 105 · function

```
FString FUTEnvironment::GetDefaultClientConnectURL()
```

AST · строки 105–116

```
107 Объявляет — FString ReturnVal = FUnitTestEnvironment::GetDefaultClientConnectURL();
108 Объявляет — FString CurrentGame = FApp::GetProjectName();
110 Если (CurrentGame == TEXT("UnrealTournament"))
112   Обновляет ReturnVal операцией += с TEXT("?VersionCheck=1")
115 Возвращает ReturnVal
```

<a id="sym-535291"></a>

## UClientUnitTest::InitOnlineBeaconClass

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 164 · prototype

```
void UClientUnitTest::InitOnlineBeaconClass()
```

[Разбор связанной реализации](symbols-0536.md#sym-535559)

<a id="sym-535292"></a>

## UClientUnitTest::GetOnlineBeaconClass

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 166 · function

```
UClass * UClientUnitTest::GetOnlineBeaconClass()
```

AST · строки 166–174

```
168 Если (!OnlineBeaconClass_Private)
170   Вызывает InitOnlineBeaconClass()
173 Возвращает OnlineBeaconClass_Private
```

<a id="sym-535293"></a>

## UClientUnitTest::ExecuteClientUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 186 · prototype

```
void UClientUnitTest::ExecuteClientUnitTest()
```

Явное объявление · строки 186–186

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-535294"></a>

## UClientUnitTest::NotifyAlterMinClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 194 · prototype

```
void UClientUnitTest::NotifyAlterMinClient(FMinClientParms & Parms)
```

[Разбор связанной реализации](symbols-0536.md#sym-535560)

Комментарий исходника

```
Gives subclass UnitTest's an opportunity to alter the MinimalClient setup parameters

@param Parms		Reference to the MinimalClient parameters prior to setup/connection
```

<a id="sym-535295"></a>

## UClientUnitTest::NotifyMinClientConnected

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 199 · prototype

```
void UClientUnitTest::NotifyMinClientConnected()
```

[Разбор связанной реализации](symbols-0536.md#sym-535561)

Комментарий исходника

```
Notification from the minimal client, that it has fully connected
```

<a id="sym-535296"></a>

## UClientUnitTest::NotifyNUTControl

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 207 · function

```
void UClientUnitTest::NotifyNUTControl(ENUTControlCommand CmdType,FString Command)
```

AST · строки 207–209

```
208 Пустое тело функции.
```

<a id="sym-535297"></a>

## UClientUnitTest::NotifyControlMessage

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 217 · prototype

```
void UClientUnitTest::NotifyControlMessage(FInBunch & Bunch,uint8 MessageType)
```

[Разбор связанной реализации](symbols-0536.md#sym-535562)

Комментарий исходника

```
Override this, to receive notification of all other non-NMT_NUTControl control messages

@param Bunch			The bunch containing the control message
@param MessageType	The control message type
```

<a id="sym-535298"></a>

## UClientUnitTest::NotifyHandleClientPlayer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 225 · prototype

```
void UClientUnitTest::NotifyHandleClientPlayer(APlayerController * PC,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0536.md#sym-535563)

Комментарий исходника

```
Notification that the local net connections PlayerController has been replicated and is being setup

@param PC			The new local PlayerController
@param Connection	The connection associated with the PlayerController
```

<a id="sym-535299"></a>

## UClientUnitTest::NotifyAllowNetActor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 234 · prototype

```
void UClientUnitTest::NotifyAllowNetActor(UClass * ActorClass,bool bActorChannel,bool & bBlockActor)
```

[Разбор связанной реализации](symbols-0536.md#sym-535564)

Комментарий исходника

```
Notification triggered BEFORE a replicated actor has been created (allowing you to block creation, based on class)

@param ActorClass	The actor class that is about to be created
@param bActorChannel	Whether or not this actor is being created within an actor channel
@param bBlockActor	Whether or not to block creation of that actor (defaults to true)
```

<a id="sym-535300"></a>

## UClientUnitTest::NotifyNetActor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 242 · prototype

```
void UClientUnitTest::NotifyNetActor(UActorChannel * ActorChannel,AActor * Actor)
```

[Разбор связанной реализации](symbols-0536.md#sym-535566)

Комментарий исходника

```
Override this, to receive notification AFTER an actor channel actor has been created

@param ActorChannel	The actor channel associated with the actor
@param Actor			The actor that has just been created
```

<a id="sym-535301"></a>

## UClientUnitTest::NotifyNetworkFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 250 · prototype

```
void UClientUnitTest::NotifyNetworkFailure(ENetworkFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-0536.md#sym-535567)

Комментарий исходника

```
Triggered upon a network connection failure

@param FailureType	The reason for the net failure
@param ErrorString	More detailed error information
```

<a id="sym-535302"></a>

## UClientUnitTest::NotifyReceivedRawPacket

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 260 · function

```
void UClientUnitTest::NotifyReceivedRawPacket(void * Data,int32 & Count)
```

AST · строки 260–262

```
261 Пустое тело функции.
```

<a id="sym-535303"></a>

## UClientUnitTest::NotifySocketSendRawPacket

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 274 · function

```
void UClientUnitTest::NotifySocketSendRawPacket(void * Data,int32 Count,bool & bBlockSend)
```

AST · строки 274–276

```
275 Пустое тело функции.
```

<a id="sym-535304"></a>

## UClientUnitTest::ReceivedControlBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 284 · prototype

```
void UClientUnitTest::ReceivedControlBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535568)

Комментарий исходника

```
Bunches received on the control channel. These need to be parsed manually,
because the control channel is intentionally disrupted (otherwise it can affect the main client state)

@param Bunch			The bunch being received
```

<a id="sym-535305"></a>

## UClientUnitTest::NotifyProcessEvent

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 295 · function

```
void UClientUnitTest::NotifyProcessEvent(AActor * Actor,UFunction * Function,void * Parameters,bool & bBlockEvent)
```

AST · строки 295–297

```
296 Пустое тело функции.
```

<a id="sym-535306"></a>

## UClientUnitTest::NotifyReceiveRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 307 · prototype

```
void UClientUnitTest::NotifyReceiveRPC(AActor * Actor,UFunction * Function,void * Parameters,bool & bBlockRPC)
```

[Разбор связанной реализации](symbols-0536.md#sym-535569)

Комментарий исходника

```
Overridable in subclasses - can be used to control/block receiving of RPC's

@param Actor			The actor the RPC is being executed on
@param Function		The RPC being executed
@param Parameters	The raw unparsed parameters, being passed into the function
@param bBlockRPC		Whether or not to block the RPC from executing
```

<a id="sym-535307"></a>

## UClientUnitTest::NotifySendRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 320 · function

```
void UClientUnitTest::NotifySendRPC(AActor * Actor,UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack,UObject * SubObject,bool & bBlockSendRPC)
```

AST · строки 320–323

```
322 Пустое тело функции.
```

<a id="sym-535308"></a>

## UClientUnitTest::NotifyProcessLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 326 · prototype

```
void UClientUnitTest::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

[Разбор связанной реализации](symbols-0536.md#sym-535570)

<a id="sym-535309"></a>

## UClientUnitTest::NotifyProcessFinished

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 328 · prototype

```
void UClientUnitTest::NotifyProcessFinished(TWeakPtr<FUnitTestProcess> InProcess)
```

[Разбор связанной реализации](symbols-0536.md#sym-535572)

<a id="sym-535310"></a>

## UClientUnitTest::NotifyProcessSuspendState

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 330 · prototype

```
void UClientUnitTest::NotifyProcessSuspendState(TWeakPtr<FUnitTestProcess> InProcess,ESuspendState InSuspendState)
```

[Разбор связанной реализации](symbols-0536.md#sym-535574)

<a id="sym-535311"></a>

## UClientUnitTest::NotifySuspendRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 333 · prototype

```
void UClientUnitTest::NotifySuspendRequest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535573)

<a id="sym-535312"></a>

## UClientUnitTest::NotifyConsoleCommandRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 335 · prototype

```
bool UClientUnitTest::NotifyConsoleCommandRequest(FString CommandContext,FString Command)
```

[Разбор связанной реализации](symbols-0536.md#sym-535575)

<a id="sym-535313"></a>

## UClientUnitTest::GetCommandContextList

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 337 · prototype

```
void UClientUnitTest::GetCommandContextList(TArray<TSharedPtr<FString>> & OutList,FString & OutDefaultContext)
```

[Разбор связанной реализации](symbols-0536.md#sym-535576)

<a id="sym-535314"></a>

## UClientUnitTest::SendNUTControl

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 351 · prototype

```
bool UClientUnitTest::SendNUTControl(ENUTControlCommand CommandType,FString Command)
```

[Разбор связанной реализации](symbols-0536.md#sym-535577)

Комментарий исходника

```
Sends an NMT_NUTControl control channel message, for the server NUTActor. See NUTActor.h

@param CommandType	The type of NUTActor control channel command being sent.
@param Command		The command parameters.
@return				Whether or not the command was sent successfully.
```

<a id="sym-535315"></a>

## UClientUnitTest::SendRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 356 · prototype

```
bool UClientUnitTest::SendRPCChecked(UObject * Target,const TCHAR * FunctionName,void * Parms,int16 ParmsSize,int16 ParmsSizeCorrection=0)
```

[Разбор связанной реализации](symbols-0536.md#sym-535578)

Комментарий исходника

```
See UMinimalClient
```

<a id="sym-535316"></a>

## UClientUnitTest::SendRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 361 · prototype

```
bool UClientUnitTest::SendRPCChecked(UObject * Target,FFuncReflection & FuncRefl)
```

[Разбор связанной реализации](symbols-0536.md#sym-535579)

Комментарий исходника

```
See UMinimalClient
```

<a id="sym-535317"></a>

## UClientUnitTest::SendUnitRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 375 · function

```
bool UClientUnitTest::SendUnitRPCChecked(FString RPCName)
```

Возвращает результат SendUnitRPCChecked_Internal с аргументами this, RPCName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает SendUnitRPCChecked_Internal(this, RPCName)
```

<a id="sym-535318"></a>

## UClientUnitTest::SendUnitRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 389 · function

```
bool UClientUnitTest::SendUnitRPCChecked(FString RPCName)
```

AST · строки 389–392

```
391 Возвращает SendUnitRPCChecked_Internal(GetMutableDefault<TargetClass>(), RPCName)
```

<a id="sym-535319"></a>

## UClientUnitTest::SendUnitRPCChecked_Internal

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 398 · prototype

```
bool UClientUnitTest::SendUnitRPCChecked_Internal(UObject * Target,FString RPCName)
```

[Разбор связанной реализации](symbols-0536.md#sym-535580)

Комментарий исходника

```
Internal implementation of the above functions
```

<a id="sym-535320"></a>

## UClientUnitTest::OnRPCFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 404 · prototype

```
void UClientUnitTest::OnRPCFailure()
```

[Разбор связанной реализации](symbols-0536.md#sym-535581)

Комментарий исходника

```
Callback for when an RPC send fails on the minimal client
```

<a id="sym-535321"></a>

## UClientUnitTest::GetGenericExploitFailLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 410 · function

```
const TCHAR * UClientUnitTest::GetGenericExploitFailLog()
```

Возвращает результат TEXT с аргументами "Blank exploit fail log message". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает TEXT("Blank exploit fail log message")
```

<a id="sym-535322"></a>

## UClientUnitTest::SendGenericExploitFailLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 419 · prototype

```
void UClientUnitTest::SendGenericExploitFailLog()
```

[Разбор связанной реализации](symbols-0536.md#sym-535582)

Комментарий исходника

```
Sends a generic log message to the server, which (if successfully logged) indicates unit test failure.
This is for use with unit tests that are expecting a crash.
```

<a id="sym-535323"></a>

## UClientUnitTest::ValidateUnitFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 437 · function

```
void UClientUnitTest::ValidateUnitFlags(EUnitTestFlags RuntimeUnitFlags=EUnitTestFlags::None,EMinClientFlags RuntimeMinFlags=EMinClientFlags::None)
```

AST с фрагментами · строки 437–541

```
440 Вызывает ValidateMinFlags<CompileTimeMinFlags>(RuntimeMinFlags)
442 Операция — PRAGMA_DISABLE_SHADOW_VARIABLE_WARNINGS
445 Операция — #define FLAG_ASSERT(Condition, Message) \ { \ struct CompileTimeAssert \ { \ void NeverCalled() \ { \ constexpr EUnitTestFlags UnitTestFlags = CompileTimeUnitFlags; \ constexpr EMinClientFlags MinClientFlags = CompileTimeMinFlags; \ static_assert((CompileTimeUnitFlags == EUnitTestFlags::None && CompileTimeMinFlags == EMinClientFlags::None) \ || (Condition), Message); \ } \ }; \ \ struct RuntimeAssert \ { \ static void DoCheck(EUnitTestFlags UnitTestFlags, EMinClientFlags MinClientFlags) \ { \ UNIT_ASSERT(Condition); \ } \ }; \ \ if (RuntimeUnitFlags != EUnitTestFlags::None || RuntimeMinFlags != EMinClientFlags::None) \ { \ RuntimeAssert::DoCheck(RuntimeUnitFlags, RuntimeMinFlags); \ } \ }
474 Вызывает FLAG_ASSERT(!!(UnitTestFlags & EUnitTestFlags::LaunchServer), "Currently, unit tests don't support NOT launching/connecting to a server")
477 Вызывает FLAG_ASSERT((!(UnitTestFlags & EUnitTestFlags::AcceptPlayerController) && !(UnitTestFlags & EUnitTestFlags::RequireNUTActor)) || !!(MinClientFlags & EMinClientFlags::AcceptActors), "If you require a player/NUTActor, you need to accept actor channels")
481 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequireNUTActor) || !!(UnitTestFlags & EUnitTestFlags::AcceptPlayerController) || !!(UnitTestFlags & EUnitTestFlags::RequireBeacon), "If you require a NUTActor, you need to either accept a PlayerController or require a beacon")
485 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequirePlayerController) || !!(UnitTestFlags & EUnitTestFlags::AcceptPlayerController), "Don't require a PlayerController, if you don't accept one")
489 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequirePawn) || !!(UnitTestFlags & EUnitTestFlags::RequirePlayerController), "If you require a pawn, you must require a PlayerController")
492 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequirePawn) || !!(MinClientFlags & EMinClientFlags::NotifyProcessNetEvent), "If you require a pawn, you must enable NotifyProcessNetEvent")
495 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequirePlayerState) || !!(UnitTestFlags & EUnitTestFlags::RequirePlayerController), "If you require a PlayerState, you must require a PlayerController")
499 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequirePawn) || !!(MinClientFlags & EMinClientFlags::NotifyNetActors), "For part of pawn-setup detection, you need notification for net actors")
502 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequirePlayerState) || !!(MinClientFlags & EMinClientFlags::NotifyNetActors), "For part of PlayerState-setup detection, you need notification for net actors")
510 Вызывает FLAG_ASSERT(!(MinClientFlags & EMinClientFlags::SendRPCs) || !!(UnitTestFlags & EUnitTestFlags::AcceptPlayerController) || !!(UnitTestFlags & EUnitTestFlags::BeaconConnect), "You can't send RPC's, without accepting a player controller (netcode blocks this, without a PC); " "unless this is a beacon")
516 Объявляет — const EUnitTestFlags RejectedBeaconFlags = (EUnitTestFlags::AcceptPlayerController | EUnitTestFlags::RequirePlayerController | EUnitTestFlags::RequirePing);
519 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::BeaconConnect) || !(UnitTestFlags & RejectedBeaconFlags), "Some unit test flags are incompatible with EUnitTestFlags::BeaconConnect")
522 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::BeaconConnect) || !!(MinClientFlags & EMinClientFlags::NotifyNetActors), "If connecting to a beacon, net actor notification is required, for proper setup")
525 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequireBeacon) || !!(UnitTestFlags & EUnitTestFlags::BeaconConnect), "Don't require a beacon, if you're not connecting to a beacon")
528 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::LaunchClient) || !!(UnitTestFlags & EUnitTestFlags::LaunchServer), "Don't specify server-dependent flags, if not auto-launching a server")
531 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequireNUTActor) || !!(MinClientFlags & EMinClientFlags::NotifyNetActors), "You can't use 'RequireNUTActor', without net actor notifications")
534 Вызывает FLAG_ASSERT(!(UnitTestFlags & EUnitTestFlags::ExpectServerCrash) || !!(UnitTestFlags & EUnitTestFlags::ExpectDisconnect), "If a unit test expects a server crash, it should also expect a disconnect too " "(to avoid an invalid 'unit test needs update' result)")
538 Операция — #undef FLAG_ASSERT
540 Операция — PRAGMA_ENABLE_SHADOW_VARIABLE_WARNINGS
```

<a id="sym-535324"></a>

## UClientUnitTest::SetFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 551 · function

```
void UClientUnitTest::SetFlags()
```

AST · строки 551–557

```
553 Вызывает ValidateUnitFlags<CompileTimeUnitFlags, CompileTimeMinFlags>()
555 Записывает в UnitTestFlags значение CompileTimeUnitFlags
556 Записывает в MinClientFlags значение CompileTimeMinFlags
```

<a id="sym-535325"></a>

## UClientUnitTest::ValidateUnitTestSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 559 · prototype

```
bool UClientUnitTest::ValidateUnitTestSettings(bool bCDOCheck=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535583)

<a id="sym-535326"></a>

## UClientUnitTest::ResetTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 561 · prototype

```
void UClientUnitTest::ResetTimeout(FString ResetReason,bool bResetConnTimeout=false,uint32 MinDuration=0)
```

[Разбор связанной реализации](symbols-0536.md#sym-535587)

<a id="sym-535327"></a>

## UClientUnitTest::GetMetRequirements

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 567 · prototype

```
EUnitTestFlags UClientUnitTest::GetMetRequirements()
```

[Разбор связанной реализации](symbols-0536.md#sym-535584)

Комментарий исходника

```
Returns the requirements flags, that this unit test currently meets
```

<a id="sym-535328"></a>

## UClientUnitTest::HasAllRequirements

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 575 · prototype

```
bool UClientUnitTest::HasAllRequirements(bool bIgnoreCustom=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535585)

Комментарий исходника

```
Whether or not all 'requirements' flag conditions have been met

@param bIgnoreCustom		If true, checks all requirements other than custom requirements
@return					Whether or not all requirements are met
```

<a id="sym-535329"></a>

## UClientUnitTest::HasAllCustomRequirements

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 586 · function

```
bool UClientUnitTest::HasAllCustomRequirements()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 586–589

```
588 Возвращает false
```

<a id="sym-535330"></a>

## UClientUnitTest::GetExpectedLogTypes

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 597 · prototype

```
ELogType UClientUnitTest::GetExpectedLogTypes()
```

[Разбор связанной реализации](symbols-0536.md#sym-535586)

Комментарий исходника

```
Returns the type of log entries that this unit expects to output, for setting up log window filters
(only needs to return values which affect what tabs are shown)

@return		The log type mask, representing the type of log entries this unit test expects to output
```

<a id="sym-535331"></a>

## UClientUnitTest::ExecuteUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 600 · prototype

```
bool UClientUnitTest::ExecuteUnitTest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535588)

<a id="sym-535332"></a>

## UClientUnitTest::CleanupUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 602 · prototype

```
void UClientUnitTest::CleanupUnitTest(EUnitTestResetStage ResetStage)
```

[Разбор связанной реализации](symbols-0536.md#sym-535589)

<a id="sym-535333"></a>

## UClientUnitTest::ConnectMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 611 · prototype

```
bool UClientUnitTest::ConnectMinimalClient(const TCHAR * InNetID=nullptr)
```

[Разбор связанной реализации](symbols-0536.md#sym-535590)

Комментарий исходника

```
Connects a minimal client, to the launched/launching server

@param InNetID		The unique net id the player should use
@return				Whether or not the connection kicked off successfully
```

<a id="sym-535334"></a>

## UClientUnitTest::CleanupMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 616 · prototype

```
void UClientUnitTest::CleanupMinimalClient()
```

[Разбор связанной реализации](symbols-0536.md#sym-535591)

Комментарий исходника

```
Cleans up the minimal client
```

<a id="sym-535335"></a>

## UClientUnitTest::TriggerAutoReconnect

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 621 · prototype

```
void UClientUnitTest::TriggerAutoReconnect()
```

[Разбор связанной реализации](symbols-0536.md#sym-535592)

Комментарий исходника

```
Triggers an auto-reconnect (disconnect/reconnect) of the minimal client
```

<a id="sym-535336"></a>

## UClientUnitTest::StartUnitTestServer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 627 · prototype

```
void UClientUnitTest::StartUnitTestServer()
```

[Разбор связанной реализации](symbols-0536.md#sym-535593)

Комментарий исходника

```
Starts the server process for a particular unit test
```

<a id="sym-535337"></a>

## UClientUnitTest::ConstructServerParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 634 · prototype

```
FString UClientUnitTest::ConstructServerParameters()
```

[Разбор связанной реализации](symbols-0536.md#sym-535594)

Комментарий исходника

```
Puts together the commandline parameters the server should use, based upon the unit test settings

@return			The final server commandline
```

<a id="sym-535338"></a>

## UClientUnitTest::GetNextServerPorts

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 644 · prototype

```
void UClientUnitTest::GetNextServerPorts(int32 & OutServerPort,int32 & OutBeaconPort,bool bAdvance=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535595)

Комментарий исходника

```
Determine the next unique server ports to use - incremented to a new unique number, internally

@param OutServerPort		Outputs the next server port
@param OutBeaconPort		Outputs the next beacon port
@param bAdvance			Whether to advance the internal unique counter, for ports (to e.g. get ports for unlaunched unit tests)
```

<a id="sym-535339"></a>

## UClientUnitTest::StartUnitTestClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 654 · prototype

```
TWeakPtr<FUnitTestProcess> UClientUnitTest::StartUnitTestClient(FString ConnectIP,bool bMinimized=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535596)

Комментарий исходника

```
Starts a client process tied to the unit test, and connects to the specified server address

@param ConnectIP		The IP address the client should connect to
@param bMinimized	Starts the client with the window minimized (some unit tests need this off)
@return				Returns a pointer to the client process handling struct
```

<a id="sym-535340"></a>

## UClientUnitTest::ConstructClientParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 662 · prototype

```
FString UClientUnitTest::ConstructClientParameters(FString ConnectIP)
```

[Разбор связанной реализации](symbols-0536.md#sym-535597)

Комментарий исходника

```
Puts together the commandline parameters clients should use, based upon the unit test settings

@param ConnectIP	The IP address the client will be connecting to
@return			The final client commandline
```

<a id="sym-535341"></a>

## UClientUnitTest::PrintUnitTestProcessErrors

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 665 · prototype

```
void UClientUnitTest::PrintUnitTestProcessErrors(TSharedPtr<FUnitTestProcess> InHandle)
```

[Разбор связанной реализации](symbols-0536.md#sym-535598)

<a id="sym-535342"></a>

## UClientUnitTest::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 668 · prototype

```
void UClientUnitTest::UnitTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535599)

<a id="sym-535343"></a>

## UClientUnitTest::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 670 · prototype

```
bool UClientUnitTest::IsTickable() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535601)

<a id="sym-535344"></a>

## UClientUnitTest::LogComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 672 · prototype

```
void UClientUnitTest::LogComplete()
```

[Разбор связанной реализации](symbols-0536.md#sym-535602)

<a id="sym-535345"></a>

## UClientUnitTest::UnblockEvents

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 674 · prototype

```
void UClientUnitTest::UnblockEvents(EUnitTaskFlags ReadyEvents)
```

[Разбор связанной реализации](symbols-0536.md#sym-535603)

<a id="sym-535346"></a>

## UClientUnitTest::IsConnectionLogSource

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 676 · prototype

```
bool UClientUnitTest::IsConnectionLogSource(UNetConnection * InConnection)
```

[Разбор связанной реализации](symbols-0536.md#sym-535604)

<a id="sym-535347"></a>

## UClientUnitTest::GetUnitTestFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 685 · function

```
EUnitTestFlags UClientUnitTest::GetUnitTestFlags()
```

AST · строки 685–688

```
687 Возвращает UnitTestFlags
```

<a id="sym-535348"></a>

## UClientUnitTest::GetServerHandle

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 695 · function

```
TWeakPtr<FUnitTestProcess> UClientUnitTest::GetServerHandle()
```

AST · строки 695–698

```
697 Возвращает ServerHandle
```

<a id="sym-535349"></a>

## UClientUnitTest::GetBeaconAddress

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ClientUnitTest.h, строка 703 · function

```
FString UClientUnitTest::GetBeaconAddress() const
```

AST · строки 703–706

```
705 Возвращает BeaconAddress
```

<a id="sym-535350"></a>

## DECLARE_DELEGATE

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 83 · prototype

```
DECLARE_DELEGATE(FOnMinClientConnected)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMinClientConnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-535351"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 91 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMinClientNetworkFailure,ENetworkFailure::Type,const FString &)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMinClientNetworkFailure,ENetworkFailure::Type,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-535352"></a>

## DECLARE_DELEGATE_OneParam

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 98 · prototype

```
DECLARE_DELEGATE_OneParam(FOnMinClientReceivedControlBunch,FInBunch &)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMinClientReceivedControlBunch,FInBunch &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-535353"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 107 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMinClientReceivedRawPacket,void *,int32 &)
```

Явное объявление · строки 107–107

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMinClientReceivedRawPacket,void *,int32 &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-535354"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 116 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnMinClientRepActorSpawn,UClass *,bool,bool &)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMinClientRepActorSpawn,UClass *,bool,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-535355"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 124 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMinClientNetActor,UActorChannel *,AActor *)
```

Явное объявление · строки 124–124

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMinClientNetActor,UActorChannel *,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-535356"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 132 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnHandleClientPlayer,APlayerController *,UNetConnection *)
```

Явное объявление · строки 132–132

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHandleClientPlayer,APlayerController *,UNetConnection *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-535357"></a>

## DECLARE_DELEGATE

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 137 · prototype

```
DECLARE_DELEGATE(FOnRPCFailure)
```

Явное объявление · строки 137–137

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRPCFailure). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-535358"></a>

## FMinClientParms::FMinClientParms

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 179 · function

```
FMinClientParms::FMinClientParms()
```

AST · строки 179–189

```
180 Инициализирует — : MinClientFlags(EMinClientFlags::None) , ServerAddress() , BeaconAddress() , URLOptions() , BeaconType() , JoinUID(TEXT("Dud")) , Timeout(30) , NetDriverClass(TEXT(""))
188 Пустое тело функции.
```

<a id="sym-535359"></a>

## FMinClientParms::ValidateParms

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 195 · prototype

```
void FMinClientParms::ValidateParms()
```

[Разбор связанной реализации](symbols-0536.md#sym-535605)

Комментарий исходника

```
Verify that the parameters specified to this struct are valid
```

<a id="sym-535360"></a>

## FMinClientParms::CopyParms

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 197 · function

```
void FMinClientParms::CopyParms(FMinClientParms & Target)
```

AST · строки 197–208

```
199 Записывает в Target.MinClientFlags значение MinClientFlags
200 Записывает в Target.ServerAddress значение ServerAddress
201 Записывает в Target.BeaconAddress значение BeaconAddress
202 Записывает в Target.URLOptions значение URLOptions
203 Записывает в Target.BeaconType значение BeaconType
204 Записывает в Target.JoinUID значение JoinUID
205 Записывает в Target.AllowedClientRPCs значение AllowedClientRPCs
206 Записывает в Target.Timeout значение Timeout
207 Записывает в Target.NetDriverClass значение NetDriverClass
```

<a id="sym-535361"></a>

## FMinClientHooks::FMinClientHooks

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 261 · function

```
FMinClientHooks::FMinClientHooks()
```

AST · строки 261–278

```
262 Инициализирует — : ConnectedDel() , NetworkFailureDel() , ReceiveRPCDel() #if !UE_BUILD_SHIPPING , SendRPCDel() #endif , ReceivedControlBunchDel() , ReceivedRawPacketDel() #if !UE_BUILD_SHIPPING , LowLevelSendDel() #endif , RepActorSpawnDel() , NetActorDel() , HandleClientPlayerDel() , RPCFailureDel()
277 Пустое тело функции.
```

<a id="sym-535362"></a>

## FMinClientHooks::CopyHooks

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 281 · function

```
void FMinClientHooks::CopyHooks(FMinClientHooks & Target)
```

AST · строки 281–298

```
283 Записывает в Target.ConnectedDel значение ConnectedDel
284 Записывает в Target.NetworkFailureDel значение NetworkFailureDel
285 Записывает в Target.ReceiveRPCDel значение ReceiveRPCDel
286 Ветка препроцессора — #if !UE_BUILD_SHIPPING
287   Записывает в Target.SendRPCDel значение SendRPCDel
289 Записывает в Target.ReceivedControlBunchDel значение ReceivedControlBunchDel
290 Записывает в Target.ReceivedRawPacketDel значение ReceivedRawPacketDel
291 Ветка препроцессора — #if !UE_BUILD_SHIPPING
292   Записывает в Target.LowLevelSendDel значение LowLevelSendDel
294 Записывает в Target.RepActorSpawnDel значение RepActorSpawnDel
295 Записывает в Target.NetActorDel значение NetActorDel
296 Записывает в Target.HandleClientPlayerDel значение HandleClientPlayerDel
297 Записывает в Target.RPCFailureDel значение RPCFailureDel
```

<a id="sym-535363"></a>

## UMinimalClient::Connect

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 330 · prototype

```
bool UMinimalClient::Connect(FMinClientParms Parms,FMinClientHooks Hooks)
```

[Разбор связанной реализации](symbols-0536.md#sym-535607)

Комментарий исходника

```
Connects the minimal client to a server, with Parms specifying the server details and minimal client configuration,
and passing back the low level netcode events specified by Hooks.

@param Parms		The server parameters and minimal client configuration.
@param Hooks		The delegates for hooking low level netcode events in the minimal client.
@return			Whether or not the connection kicked off successfully.
```

<a id="sym-535364"></a>

## UMinimalClient::Cleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 335 · prototype

```
void UMinimalClient::Cleanup()
```

[Разбор связанной реализации](symbols-0536.md#sym-535608)

Комментарий исходника

```
Disconnects and cleans up the minimal client.
```

<a id="sym-535365"></a>

## UMinimalClient::CreateChannelBunchByName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 345 · prototype

```
FOutBunch * UMinimalClient::CreateChannelBunchByName(const FName & ChName,int32 ChIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0536.md#sym-535609)

Комментарий исходника

```
Creates a bunch for the specified channel, with the ability to create the channel as well
WARNING: Can return nullptr! (e.g. if the control channel is saturated)

@param ChName			Specify the type of channel the bunch will be sent on
@param ChIndex			Specify the index of the channel to send the bunch on (otherwise, picks the next free/unused channel)
@return					Returns the created bunch, or nullptr if it couldn't be created
```

<a id="sym-535366"></a>

## UMinimalClient::DiscardChannelBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 352 · prototype

```
void UMinimalClient::DiscardChannelBunch(FOutBunch * Bunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535610)

Комментарий исходника

```
Discards a created bunch, without sending it - don't use this for sent packets

@param Bunch		The bunch to discard
```

<a id="sym-535367"></a>

## UMinimalClient::SendControlBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 360 · prototype

```
bool UMinimalClient::SendControlBunch(FOutBunch * ControlChanBunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535611)

Комментарий исходника

```
Sends a bunch over the control channel

@param ControlChanBunch	The bunch to send over the control channel
@return					Whether or not the bunch was sent successfully
```

<a id="sym-535368"></a>

## UMinimalClient::SendRawBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 369 · prototype

```
bool UMinimalClient::SendRawBunch(FOutBunch & Bunch,bool bAllowPartial=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535612)

Комментарий исходника

```
Sends a raw packet bunch, directly to the NetConnection, with the option of automatically  splitting into partial bunches.

@param Bunch				The bunch to send
@param bAllowPartial		Whether to allow automatic splitting of the packet into partial packets, if it exceeds the maximum size
@return					Whether or not the bunch was sent successfully
```

<a id="sym-535369"></a>

## UMinimalClient::SendRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 384 · prototype

```
bool UMinimalClient::SendRPCChecked(UObject * Target,const TCHAR * FunctionName,void * Parms,int16 ParmsSize,int16 ParmsSizeCorrection=0)
```

[Разбор связанной реализации](symbols-0536.md#sym-535613)

Комментарий исходника

```
Sends the specified RPC for the specified actor, and verifies that the RPC was sent (triggering RPCFailureDel if not)

@param Target				The Actor or ActorComponent which will send the RPC
@param FunctionName			The name of the RPC
@param Parms					The RPC parameters (same as would be specified to ProcessEvent)
@param ParmsSize				The size of the RPC parameters, for verifying binary compatibility
@param ParmsSizeCorrection	Some parameters are compressed to a different size. Verify Parms matches, and use this to correct.
@return						Whether or not the RPC was sent successfully
```

<a id="sym-535370"></a>

## UMinimalClient::SendRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 393 · prototype

```
bool UMinimalClient::SendRPCChecked(UObject * Target,FFuncReflection & FuncRefl)
```

[Разбор связанной реализации](symbols-0536.md#sym-535614)

Комментарий исходника

```
As above, except optimized for use with reflection

@param Target	The Actor or ActorComponent which will send the RPC
@param FuncRefl	The function reflection instance, containing the function to be called and its assigned parameters.
@return			Whether or not the RPC was sent successfully
```

<a id="sym-535371"></a>

## UMinimalClient::PreSendRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 399 · prototype

```
void UMinimalClient::PreSendRPC()
```

[Разбор связанной реализации](symbols-0536.md#sym-535615)

Комментарий исходника

```
Internal function, for preparing for a checked RPC call
```

<a id="sym-535372"></a>

## UMinimalClient::PostSendRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 408 · prototype

```
bool UMinimalClient::PostSendRPC(FString RPCName,UObject * Target=nullptr)
```

[Разбор связанной реализации](symbols-0536.md#sym-535616)

Комментарий исходника

```
Internal function, for handling the aftermath of a checked RPC call

@param RPCName	The name of the RPC, for logging purposes
@param Target	The Actor or ActorComponent the RPC is being called on (optional - for internal logging/debugging)
@return			Whether or not the RPC was sent successfully
```

<a id="sym-535373"></a>

## UMinimalClient::ResetConnTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 416 · prototype

```
void UMinimalClient::ResetConnTimeout(float Duration)
```

[Разбор связанной реализации](symbols-0536.md#sym-535617)

Комментарий исходника

```
Resets the net connection timeout

@param Duration	The duration which the timeout reset should last
```

<a id="sym-535374"></a>

## UMinimalClient::GetMinClientFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 424 · function

```
EMinClientFlags UMinimalClient::GetMinClientFlags()
```

AST · строки 424–427

```
426 Возвращает MinClientFlags
```

<a id="sym-535375"></a>

## UMinimalClient::GetUnitWorld

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 432 · function

```
UWorld * UMinimalClient::GetUnitWorld()
```

AST · строки 432–435

```
434 Возвращает UnitWorld
```

<a id="sym-535376"></a>

## UMinimalClient::GetConn

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 440 · function

```
UNetConnection * UMinimalClient::GetConn()
```

Границы Ctags · строки 440–443

```
442 Возвращает UnitConn
```

<a id="sym-535377"></a>

## UMinimalClient::IsConnected

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 448 · function

```
bool UMinimalClient::IsConnected()
```

AST · строки 448–451

```
450 Возвращает bConnected
```

<a id="sym-535378"></a>

## UMinimalClient::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 457 · prototype

```
void UMinimalClient::UnitTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535618)

Комментарий исходника

```
Ticks the minimal client, through the owner unit tests UnitTick function
```

<a id="sym-535379"></a>

## UMinimalClient::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 462 · prototype

```
bool UMinimalClient::IsTickable() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535619)

Комментарий исходника

```
Whether or not the minimal client requires ticking.
```

<a id="sym-535380"></a>

## UMinimalClient::ConnectMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 471 · prototype

```
bool UMinimalClient::ConnectMinimalClient()
```

[Разбор связанной реализации](symbols-0536.md#sym-535620)

Комментарий исходника

```
Creates the minimal client state, and connects to the server

@return	Whether or not the connection was successfully kicked off
```

<a id="sym-535381"></a>

## UMinimalClient::CreateNetDriver

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 476 · prototype

```
void UMinimalClient::CreateNetDriver()
```

[Разбор связанной реализации](symbols-0536.md#sym-535622)

Комментарий исходника

```
Creates a net driver for the minimal client
```

<a id="sym-535382"></a>

## UMinimalClient::SendInitialJoin

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 481 · prototype

```
void UMinimalClient::SendInitialJoin()
```

[Разбор связанной реализации](symbols-0536.md#sym-535623)

Комментарий исходника

```
Sends the packet for triggering the initial join (usually is delayed, by the PacketHandler)
```

<a id="sym-535383"></a>

## UMinimalClient::WriteControlLogin

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 486 · prototype

```
void UMinimalClient::WriteControlLogin(FOutBunch * ControlChanBunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535624)

Комментарий исходника

```
Writes the NMT_Login message, as a part of SendInitialJoin (separated to make it overridable)
```

<a id="sym-535384"></a>

## UMinimalClient::DisconnectMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 493 · prototype

```
void UMinimalClient::DisconnectMinimalClient()
```

[Разбор связанной реализации](symbols-0536.md#sym-535625)

Комментарий исходника

```
Disconnects the minimal client - including destructing the net driver and such (tears down the whole connection)
NOTE: Based upon the HandleDisconnect function, except removing parts that are undesired (e.g. which trigger level switch)
```

<a id="sym-535385"></a>

## UMinimalClient::NotifySocketSend

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 498 · prototype

```
void UMinimalClient::NotifySocketSend(void * Data,int32 Count,bool & bBlockSend)
```

[Разбор связанной реализации](symbols-0536.md#sym-535626)

Комментарий исходника

```
See FOnLowLevelSend
```

<a id="sym-535386"></a>

## UMinimalClient::NotifyReceivedRawPacket

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 503 · prototype

```
void UMinimalClient::NotifyReceivedRawPacket(void * Data,int32 Count,bool & bBlockReceive)
```

[Разбор связанной реализации](symbols-0536.md#sym-535627)

Комментарий исходника

```
See FOnReceivedRawPacket
```

<a id="sym-535387"></a>

## UMinimalClient::NotifyReceiveRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 508 · prototype

```
void UMinimalClient::NotifyReceiveRPC(AActor * Actor,UFunction * Function,void * Parameters,bool & bBlockRPC)
```

[Разбор связанной реализации](symbols-0536.md#sym-535628)

Комментарий исходника

```
See FOnProcessNetEvent
```

<a id="sym-535388"></a>

## UMinimalClient::NotifySendRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 514 · prototype

```
void UMinimalClient::NotifySendRPC(AActor * Actor,UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack,UObject * SubObject,bool & bBlockSendRPC)
```

[Разбор связанной реализации](symbols-0536.md#sym-535629)

Комментарий исходника

```
See FOnSendRPC
```

<a id="sym-535389"></a>

## UMinimalClient::InternalNotifyNetworkFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 519 · prototype

```
void UMinimalClient::InternalNotifyNetworkFailure(UWorld * InWorld,UNetDriver * InNetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-0536.md#sym-535630)

<a id="sym-535390"></a>

## UMinimalClient::NotifyAcceptingConnection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 526 · function

```
EAcceptConnection::Type UMinimalClient::NotifyAcceptingConnection()
```

AST · строки 526–529

```
528 Возвращает EAcceptConnection::Ignore
```

<a id="sym-535391"></a>

## UMinimalClient::NotifyAcceptedConnection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 531 · function

```
void UMinimalClient::NotifyAcceptedConnection(UNetConnection * Connection)
```

AST · строки 531–533

```
532 Пустое тело функции.
```

<a id="sym-535392"></a>

## UMinimalClient::NotifyAcceptingChannel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 535 · prototype

```
bool UMinimalClient::NotifyAcceptingChannel(UChannel * Channel)
```

[Разбор связанной реализации](symbols-0536.md#sym-535631)

<a id="sym-535393"></a>

## UMinimalClient::NotifyControlMessage

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/MinimalClient.h, строка 537 · function

```
void UMinimalClient::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

AST · строки 537–539

```
538 Пустое тело функции.
```

<a id="sym-535394"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 45 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FExecuteOnServer,ANUTActor *,InNUTActor)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FExecuteOnServer,ANUTActor *,InNUTActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-535395"></a>

## ANUTActor::PostActorCreated

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 69 · prototype

```
void ANUTActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-0536.md#sym-535634)

<a id="sym-535396"></a>

## ANUTActor::GetNetConnection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 71 · prototype

```
UNetConnection * ANUTActor::GetNetConnection() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535635)

<a id="sym-535397"></a>

## ANUTActor::NotifyControlMessage

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 73 · prototype

```
bool ANUTActor::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535636)

<a id="sym-535398"></a>

## ANUTActor::NotifyPostLoadMap

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 75 · prototype

```
void ANUTActor::NotifyPostLoadMap(UWorld * LoadedWorld)
```

[Разбор связанной реализации](symbols-0536.md#sym-535637)

<a id="sym-535399"></a>

## ANUTActor::VerifyEventWatcher

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 77 · prototype

```
bool ANUTActor::VerifyEventWatcher()
```

[Разбор связанной реализации](symbols-0536.md#sym-535638)

<a id="sym-535400"></a>

## ANUTActor::HookNetDriver

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 82 · prototype

```
void ANUTActor::HookNetDriver(UNetDriver * TargetNetDriver)
```

[Разбор связанной реализации](symbols-0536.md#sym-535641)

Комментарий исходника

```
Hooks control channel messages for the specified net driver
```

<a id="sym-535401"></a>

## ANUTActor::Exec

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 89 · prototype

```
bool ANUTActor::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0536.md#sym-535642)

<a id="sym-535402"></a>

## ANUTActor::Admin

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 98 · prototype

```
void ANUTActor::Admin(FString Command)
```

[Разбор связанной реализации](symbols-0536.md#sym-535643)

Комментарий исходника

```
Executes a console command on the server

@param Command	The command to be executed
```

<a id="sym-535403"></a>

## ANUTActor::ServerAdmin

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 101 · prototype

```
void ANUTActor::ServerAdmin(const FString & Command)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 488](symbols-0536.md#sym-535643)

<a id="sym-535404"></a>

## ANUTActor::UnitSeamlessTravel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 110 · prototype

```
void ANUTActor::UnitSeamlessTravel(FString Dest=TEXT (" "))
```

[Разбор связанной реализации](symbols-0536.md#sym-535646)

Комментарий исходника

```
Triggers seamless travel

@param Dest	The travel destination
```

<a id="sym-535405"></a>

## ANUTActor::UnitTravel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 118 · prototype

```
void ANUTActor::UnitTravel(FString Dest=TEXT (" "))
```

[Разбор связанной реализации](symbols-0536.md#sym-535647)

Комментарий исходника

```
Triggers normal travel

@param Dest	The travel destination
```

<a id="sym-535406"></a>

## ANUTActor::NetFlush

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 124 · prototype

```
void ANUTActor::NetFlush()
```

[Разбор связанной реализации](symbols-0536.md#sym-535648)

Комментарий исходника

```
Flushes all pending net connection packets
```

<a id="sym-535407"></a>

## ANUTActor::Wait

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 130 · prototype

```
void ANUTActor::Wait(uint16 Seconds)
```

[Разбор связанной реализации](symbols-0536.md#sym-535649)

Комментарий исходника

```
Makes the game thread wait for the specified number of seconds
```

<a id="sym-535408"></a>

## ANUTActor::ServerClientStillAlive

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 137 · prototype

```
void ANUTActor::ServerClientStillAlive()
```

Комментарий исходника

```
Notifies the server that the client is still around
```

<a id="sym-535409"></a>

## ANUTActor::ServerReceiveText

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 145 · prototype

```
void ANUTActor::ServerReceiveText(const FText & InText)
```

Комментарий исходника

```
Test log function

@param InText	The FText passed from the client
```

<a id="sym-535410"></a>

## ANUTActor::ServerClientPing

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 152 · prototype

```
void ANUTActor::ServerClientPing()
```

Комментарий исходника

```
Send a 'ping' RPC to all clients, to make them log a ping, which unit tests then use to verify the presence of a client process
```

<a id="sym-535411"></a>

## ANUTActor::NetMulticastPing

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 160 · prototype

```
void ANUTActor::NetMulticastPing()
```

Явное объявление · строки 160–160

```
160 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticastPing_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0536.md#sym-535656)

<a id="sym-535412"></a>

## ANUTActor::ExecuteOnServer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 169 · prototype

```
void ANUTActor::ExecuteOnServer(UObject * InTargetObj,FString InTargetFunc)
```

[Разбор связанной реализации](symbols-0536.md#sym-535657)

Комментарий исходника

```
Executes the function specified in the delegate, on the server (used within unit tests)

@param InTargetObj	The object the target function is in (automatically resolve to the class default object)
@param InTargetFunc	The function to be executed
```

<a id="sym-535413"></a>

## ANUTActor::ServerExecute

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 177 · prototype

```
void ANUTActor::ServerExecute(const FString & InDelegate)
```

Комментарий исходника

```
Takes a string representing a delegate (can't replicate delegate parameters), and executes that delegate on the server

@param InDelegate	A string representing the delegate to be executed
```

<a id="sym-535414"></a>

## ANUTActor::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 180 · prototype

```
void ANUTActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0536.md#sym-535639)

<a id="sym-535415"></a>

## ANUTActor::UpdateOwner

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTActor.h, строка 185 · prototype

```
void ANUTActor::UpdateOwner()
```

[Разбор связанной реализации](symbols-0536.md#sym-535640)

Комментарий исходника

```
Update the owner for the NUTActor, if the current owner is no longer valid
```

<a id="sym-535416"></a>

## UNUTGlobals::Get

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/NUTGlobals.h, строка 30 · function

```
UNUTGlobals & UNUTGlobals::Get()
```

Границы Ctags · строки 30–43

```
32 Объявляет — const TCHAR* GlobalsInstName = TEXT("NUTGlobals_Instance");
33 Объявляет — static UNUTGlobals* GlobalsInst = FindObject<UNUTGlobals>(GetTransientPackage(), GlobalsInstName);
35 Если (GlobalsInst == nullptr)
37   Записывает в GlobalsInst значение NewObject<UNUTGlobals>(GetTransientPackage(), FName(GlobalsInstName))
39   Вызывает GlobalsInst->AddToRoot()
42 Возвращает *GlobalsInst
```

<a id="sym-535417"></a>

## UUnitTestActorChannel::ReceivedBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestActorChannel.h, строка 30 · prototype

```
void UUnitTestActorChannel::ReceivedBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535843)

<a id="sym-535418"></a>

## UUnitTestActorChannel::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestActorChannel.h, строка 32 · prototype

```
void UUnitTestActorChannel::Tick()
```

[Разбор связанной реализации](symbols-0536.md#sym-535844)

<a id="sym-535419"></a>

## UUnitTestActorChannel::NotifyActorChannelOpen

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestActorChannel.h, строка 34 · prototype

```
void UUnitTestActorChannel::NotifyActorChannelOpen(AActor * InActor,FInBunch & InBunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535845)

<a id="sym-535420"></a>

## UUnitTestChannel::Init

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestChannel.h, строка 27 · prototype

```
void UUnitTestChannel::Init(UNetConnection * InConnection,int32 InChIndex,EChannelCreateFlags CreateFlags)
```

[Разбор связанной реализации](symbols-0536.md#sym-535847)

<a id="sym-535421"></a>

## UUnitTestChannel::ReceivedBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestChannel.h, строка 29 · prototype

```
void UUnitTestChannel::ReceivedBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535848)

<a id="sym-535422"></a>

## UUnitTestChannel::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestChannel.h, строка 31 · prototype

```
void UUnitTestChannel::Tick()
```

[Разбор связанной реализации](symbols-0536.md#sym-535849)

<a id="sym-535423"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestPackageMap.h, строка 30 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnSerializeName,bool,bool &,FArchive &,FName &)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSerializeName,bool,bool &,FArchive &,FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-535424"></a>

## UUnitTestPackageMap::SerializeObject

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestPackageMap.h, строка 41 · prototype

```
bool UUnitTestPackageMap::SerializeObject(FArchive & Ar,UClass * InClass,UObject * & Obj,FNetworkGUID * OutNetGUID=nullptr)
```

[Разбор связанной реализации](symbols-0536.md#sym-535851)

<a id="sym-535425"></a>

## UUnitTestPackageMap::SerializeName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestPackageMap.h, строка 43 · prototype

```
bool UUnitTestPackageMap::SerializeName(FArchive & Ar,FName & InName)
```

[Разбор связанной реализации](symbols-0536.md#sym-535852)

<a id="sym-535426"></a>

## UUnitTestPackageMap::SerializeNewActor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/Net/UnitTestPackageMap.h, строка 45 · prototype

```
bool UUnitTestPackageMap::SerializeNewActor(FArchive & Ar,class UActorChannel * Channel,class AActor * & Actor)
```

[Разбор связанной реализации](symbols-0536.md#sym-535853)

<a id="sym-535427"></a>

## FErrorLog::FErrorLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 55 · function

```
FErrorLog::FErrorLog()
```

AST · строки 55–59

```
56 Инициализирует — : Stage(EErrorLogStage::ELS_NoError) , Line()
58 Пустое тело функции.
```

<a id="sym-535428"></a>

## FErrorLog::FErrorLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 61 · function

```
FErrorLog::FErrorLog(EErrorLogStage InStage,const FString & InLine)
```

AST · строки 61–65

```
62 Инициализирует — : Stage(InStage) , Line(InLine)
64 Пустое тело функции.
```

<a id="sym-535429"></a>

## FUnitTestProcess::FUnitTestProcess

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 121 · function

```
FUnitTestProcess::FUnitTestProcess()
```

AST · строки 121–136

```
122 Инициализирует — : ProcessHandle() , ProcessID(0) , SuspendState(ESuspendState::Active) , ProcessTag(TEXT("")) , ReadPipe(NULL) , WritePipe(NULL) , BaseLogType(ELogType::None) , LogPrefix(TEXT("")) , MainLogColor(COLOR_NONE) , SlateLogColor(FSlateColor::UseForeground()) , bStripErrorLogs(false) , ErrorLogStage(EErrorLogStage::ELS_NoError) , ErrorText()
135 Пустое тело функции.
```

<a id="sym-535430"></a>

## DECLARE_DELEGATE_OneParam

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 147 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSuspendStateChange,ESuspendState)
```

Явное объявление · строки 147–147

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSuspendStateChange,ESuspendState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-535431"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 156 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FProcessLogWatch,TWeakPtr<FUnitTestProcess>,const TArray<FString> &)
```

Явное объявление · строки 156–156

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FProcessLogWatch,TWeakPtr<FUnitTestProcess>,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-535432"></a>

## UProcessUnitTest::NotifyProcessLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 198 · prototype

```
void UProcessUnitTest::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

[Разбор связанной реализации](symbols-0536.md#sym-535866)

Комментарий исходника

```
For implementation in subclasses, for helping to verify success/fail upon completion of unit tests
NOTE: Not called again once VerificationState is set
WARNING: Be careful when iterating InLogLines in multiple different for loops, if the sequence of detected logs is important

@param InProcess		The process the log lines are from
@param InLogLines	The current log lines being received
```

<a id="sym-535433"></a>

## UProcessUnitTest::NotifySuspendRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 203 · function

```
void UProcessUnitTest::NotifySuspendRequest()
```

AST · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-535434"></a>

## UProcessUnitTest::NotifyProcessSuspendState

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 213 · prototype

```
void UProcessUnitTest::NotifyProcessSuspendState(TWeakPtr<FUnitTestProcess> InProcess,ESuspendState InSuspendState)
```

[Разбор связанной реализации](symbols-0536.md#sym-535867)

Комментарий исходника

```
Notifies when the suspend state of a process changes

@param InProcess			The process whose suspend state has changed
@param InSuspendState	The new suspend state of the process
```

<a id="sym-535435"></a>

## UProcessUnitTest::NotifyProcessFinished

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 221 · function

```
void UProcessUnitTest::NotifyProcessFinished(TWeakPtr<FUnitTestProcess> InProcess)
```

AST · строки 221–223

```
222 Пустое тело функции.
```

<a id="sym-535436"></a>

## UProcessUnitTest::StartUnitTestProcess

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 235 · prototype

```
TWeakPtr<FUnitTestProcess> UProcessUnitTest::StartUnitTestProcess(FString Path,FString InCommandline,bool bMinimized=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535869)

Комментарий исходника

```
Starts a child process, tied to the unit test

@param Path				The path to the process executable
@param InCommandline		The commandline that the child process should use
@param bMinimized		Starts the process with the window minimized
@return					Returns a pointer to the new processes handling struct
```

<a id="sym-535437"></a>

## UProcessUnitTest::StartUEUnitTestProcess

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 245 · prototype

```
TWeakPtr<FUnitTestProcess> UProcessUnitTest::StartUEUnitTestProcess(FString InCommandline,bool bMinimized=true,EBuildTargetType Type=EBuildTargetType::Game)
```

[Разбор связанной реализации](symbols-0536.md#sym-535870)

Комментарий исходника

```
Starts a child UE process, tied to the unit test

@param InCommandline		The commandline that the child process should use
@param bMinimized		Starts the process with the window minimized
@param Type				If we are not in Dev Editor mode, the Game/Server processes are separate - specify which here
@return					Returns a pointer to the new processes handling struct
```

<a id="sym-535438"></a>

## UProcessUnitTest::ShutdownUnitTestProcess

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 253 · prototype

```
void UProcessUnitTest::ShutdownUnitTestProcess(TSharedPtr<FUnitTestProcess> InHandle)
```

[Разбор связанной реализации](symbols-0536.md#sym-535871)

Комментарий исходника

```
Shuts-down/cleans-up a child process tied to the unit test

@param InHandle	The handling struct for the process
```

<a id="sym-535439"></a>

## UProcessUnitTest::PrintUnitTestProcessErrors

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 260 · prototype

```
void UProcessUnitTest::PrintUnitTestProcessErrors(TSharedPtr<FUnitTestProcess> InHandle)
```

[Разбор связанной реализации](symbols-0536.md#sym-535872)

Комментарий исходника

```
If any errors logs were detected upon ShutdownUnitTestProcess, this is called to print them out

@param InHandle	The handling struct for the process
```

<a id="sym-535440"></a>

## UProcessUnitTest::PollProcessOutput

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 265 · prototype

```
void UProcessUnitTest::PollProcessOutput()
```

[Разбор связанной реализации](symbols-0536.md#sym-535879)

Комментарий исходника

```
Processes the standard output (i.e. log output) for processes
```

<a id="sym-535441"></a>

## UProcessUnitTest::UpdateProcessStats

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 270 · prototype

```
void UProcessUnitTest::UpdateProcessStats()
```

[Разбор связанной реализации](symbols-0536.md#sym-535873)

Комментарий исходника

```
Updates (and if necessary, saves) the memory stats for processes
```

<a id="sym-535442"></a>

## UProcessUnitTest::IsBlockingProcessPresent

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 278 · prototype

```
bool UProcessUnitTest::IsBlockingProcessPresent(bool bLogIfFound=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535880)

Комментарий исходника

```
Whether or not a child process indicating a long/blocking task is running

@param bLogIfFound	Outputs a log to the unit test window, if a blocking process is found
@return				Whether or not a blocking process was found
```

<a id="sym-535443"></a>

## UProcessUnitTest::CheckOutputForError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 286 · prototype

```
void UProcessUnitTest::CheckOutputForError(TSharedPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLines)
```

[Разбор связанной реализации](symbols-0536.md#sym-535874)

Комментарий исходника

```
Checks incoming process logs, for any indication of a crash/error

@param InProcess		The process the log output originates from
@param InLines		The incoming log lines
```

<a id="sym-535444"></a>

## UProcessUnitTest::CleanupUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 290 · prototype

```
void UProcessUnitTest::CleanupUnitTest(EUnitTestResetStage ResetStage)
```

[Разбор связанной реализации](symbols-0536.md#sym-535868)

<a id="sym-535445"></a>

## UProcessUnitTest::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 293 · prototype

```
void UProcessUnitTest::UnitTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535876)

<a id="sym-535446"></a>

## UProcessUnitTest::PostUnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 295 · prototype

```
void UProcessUnitTest::PostUnitTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535877)

<a id="sym-535447"></a>

## UProcessUnitTest::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 297 · prototype

```
bool UProcessUnitTest::IsTickable() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535878)

<a id="sym-535448"></a>

## UProcessUnitTest::FinishDestroy

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 300 · prototype

```
void UProcessUnitTest::FinishDestroy()
```

[Разбор связанной реализации](symbols-0536.md#sym-535881)

<a id="sym-535449"></a>

## UProcessUnitTest::ShutdownAfterError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/ProcessUnitTest.h, строка 302 · prototype

```
void UProcessUnitTest::ShutdownAfterError()
```

[Разбор связанной реализации](symbols-0536.md#sym-535882)

<a id="sym-535450"></a>

## ENUM_CLASS_FLAGS

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 67 · prototype

```
ENUM_CLASS_FLAGS(EUnitTaskFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-535451"></a>

## GetUnitTaskPriority

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 74 · prototype

```
int32 GetUnitTaskPriority(EUnitTaskFlags InFlags)
```

[Разбор связанной реализации](symbols-0536.md#sym-535955)

Комментарий исходника

```
Returns the numeric priority for the specified UnitTask flags

@return	The priority for the specified UnitTask flags
```

<a id="sym-535452"></a>

## UUnitTask::Attach

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 111 · prototype

```
void UUnitTask::Attach(UUnitTest * InOwner)
```

[Разбор связанной реализации](symbols-0536.md#sym-535957)

Комментарий исходника

```
Attach the task to a unit test

@param InOwner	The unit test that will own this task
```

<a id="sym-535453"></a>

## UUnitTask::ValidateUnitTaskSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 116 · prototype

```
void UUnitTask::ValidateUnitTaskSettings()
```

[Разбор связанной реализации](symbols-0536.md#sym-535958)

Комментарий исходника

```
After attaching to a unit test, validate the unit task settings are compatible
```

<a id="sym-535454"></a>

## UUnitTask::StartTask

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 122 · function

```
void UUnitTask::StartTask()
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-535455"></a>

## UUnitTask::HasStarted

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 131 · function

```
bool UUnitTask::HasStarted()
```

AST · строки 131–134

```
133 Возвращает bStarted
```

<a id="sym-535456"></a>

## UUnitTask::IsTaskComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 141 · prototype

```
bool UUnitTask::IsTaskComplete()
```

Явное объявление · строки 141–141

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-535457"></a>

## UUnitTask::Cleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 146 · function

```
void UUnitTask::Cleanup()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-535458"></a>

## UUnitTask::NotifyAlterMinClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 156 · function

```
void UUnitTask::NotifyAlterMinClient(FMinClientParms & Parms)
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-535459"></a>

## UUnitTask::TriggerFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 165 · prototype

```
void UUnitTask::TriggerFailure(FString Reason)
```

[Разбор связанной реализации](symbols-0536.md#sym-535959)

Комментарий исходника

```
Triggers a failure for the UnitTask and owning UnitTest

@param Reason	The reason for the failure (output to log)
```

<a id="sym-535460"></a>

## UUnitTask::ResetTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 170 · prototype

```
void UUnitTask::ResetTimeout(FString ResetReason,bool bResetConnTimeout=false,uint32 MinDuration=0)
```

[Разбор связанной реализации](symbols-0536.md#sym-535960)

Комментарий исходника

```
See UUnitTest::ResetTimeout
```

<a id="sym-535461"></a>

## UUnitTask::GetUnitTaskFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 178 · function

```
EUnitTaskFlags UUnitTask::GetUnitTaskFlags() const
```

AST · строки 178–181

```
180 Возвращает UnitTaskFlags
```

<a id="sym-535462"></a>

## UUnitTask::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 191 · function

```
void UUnitTask::UnitTick(float DeltaTime)
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-535463"></a>

## UUnitTask::NetTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 199 · function

```
void UUnitTask::NetTick()
```

AST · строки 199–201

```
200 Пустое тело функции.
```

<a id="sym-535464"></a>

## UUnitTask::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTask.h, строка 204 · function

```
bool UUnitTask::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–207

```
206 Возвращает false
```

<a id="sym-535465"></a>

## GetUnitTestResetStageName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 69 · prototype

```
FString GetUnitTestResetStageName(EUnitTestResetStage Stage)
```

[Разбор связанной реализации](symbols-0536.md#sym-535961)

<a id="sym-535466"></a>

## FUnitStatusLog::FUnitStatusLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 89 · function

```
FUnitStatusLog::FUnitStatusLog()
```

AST · строки 89–93

```
90 Инициализирует — : LogType(ELogType::None) , LogLine(TEXT(""))
92 Пустое тело функции.
```

<a id="sym-535467"></a>

## FUnitStatusLog::FUnitStatusLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 95 · function

```
FUnitStatusLog::FUnitStatusLog(ELogType InLogType,const FString & InLogLine)
```

AST · строки 95–99

```
96 Инициализирует — : LogType(InLogType) , LogLine(InLogLine)
98 Пустое тело функции.
```

<a id="sym-535468"></a>

## UUnitTest::GetUnitTestName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 254 · function

```
FString UUnitTest::GetUnitTestName() const
```

AST · строки 254–257

```
256 Возвращает UnitTestName
```

<a id="sym-535469"></a>

## UUnitTest::GetUnitTestType

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 262 · function

```
FString UUnitTest::GetUnitTestType() const
```

AST · строки 262–265

```
264 Возвращает UnitTestType
```

<a id="sym-535470"></a>

## UUnitTest::GetUnitTestDate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 270 · function

```
FDateTime UUnitTest::GetUnitTestDate() const
```

AST · строки 270–273

```
272 Возвращает UnitTestDate
```

<a id="sym-535471"></a>

## UUnitTest::GetUnitTestTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 278 · function

```
uint32 UUnitTest::GetUnitTestTimeout() const
```

AST · строки 278–281

```
280 Возвращает UnitTestTimeout
```

<a id="sym-535472"></a>

## UUnitTest::GetExpectedResult

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 286 · function

```
EUnitTestVerification UUnitTest::GetExpectedResult()
```

AST · строки 286–302

```
288 Объявляет — EUnitTestVerification Result = EUnitTestVerification::Unverified;
290 Объявляет — FString CurGame = FApp::GetProjectName();
292 Если (ExpectedResult.Contains(CurGame))
294   Записывает в Result значение ExpectedResult[CurGame]
296 Иначе
296   Если (ExpectedResult.Contains(TEXT("NullUnitEnv")))
298     Записывает в Result значение ExpectedResult[TEXT("NullUnitEnv")]
301 Возвращает Result
```

<a id="sym-535473"></a>

## UUnitTest::GetSupportedGames

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 307 · function

```
TArray<FString> UUnitTest::GetSupportedGames()
```

AST · строки 307–314

```
309 Объявляет — TArray<FString> SupportedGames;
311 Вызывает ExpectedResult.GenerateKeyArray(SupportedGames)
313 Возвращает SupportedGames
```

<a id="sym-535474"></a>

## UUnitTest::IsFirstTimeStats

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 320 · function

```
bool UUnitTest::IsFirstTimeStats() const
```

AST · строки 320–323

```
322 Возвращает bFirstTimeStats || PeakMemoryUsage == 0
```

<a id="sym-535475"></a>

## UUnitTest::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 330 · function

```
void UUnitTest::InitializeEnvironmentSettings()
```

AST · строки 330–332

```
331 Пустое тело функции.
```

<a id="sym-535476"></a>

## UUnitTest::ValidateUnitTestSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 341 · prototype

```
bool UUnitTest::ValidateUnitTestSettings(bool bCDOCheck=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535965)

Комментарий исходника

```
Validate that the unit test settings/flags specified for this unit test, are compatible with one another,
and that the engine settings/environment, support running the unit test.

@param bCDOCheck		If true, the class default object is being validated before running - don't check class runtime variables
@return				Returns true, if all settings etc. check out
```

<a id="sym-535477"></a>

## UUnitTest::GetExpectedLogTypes

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 349 · function

```
ELogType UUnitTest::GetExpectedLogTypes()
```

AST · строки 349–352

```
351 Возвращает ELogType::Local
```

<a id="sym-535478"></a>

## UUnitTest::ResetTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 361 · function

```
void UUnitTest::ResetTimeout(FString ResetReason,bool bResetConnTimeout=false,uint32 MinDuration=0)
```

AST · строки 361–371

```
363 Объявляет — uint32 CurrentTimeout = FMath::Max(MinDuration, UnitTestTimeout);
364 Объявляет — double NewTimeoutExpire = FPlatformTime::Seconds() + (double)CurrentTimeout;
367 Записывает в TimeoutExpire значение FMath::Max(NewTimeoutExpire, TimeoutExpire)
369 Записывает в LastTimeoutReset значение FPlatformTime::Seconds()
370 Записывает в LastTimeoutResetEvent значение ResetReason
```

<a id="sym-535479"></a>

## UUnitTest::UTStartUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 373 · prototype

```
bool UUnitTest::UTStartUnitTest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535967)

<a id="sym-535480"></a>

## UUnitTest::InitializeLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 378 · prototype

```
void UUnitTest::InitializeLogs()
```

[Разбор связанной реализации](symbols-0536.md#sym-535972)

Комментарий исходника

```
Sets up the log directory and log output device instances.
```

<a id="sym-535481"></a>

## UUnitTest::IsTaskBlocking

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 386 · function

```
bool UUnitTest::IsTaskBlocking(EUnitTaskFlags InFlag)
```

AST · строки 386–402

```
388 Объявляет — bool bReturnVal = false;
390 Вызывает check((InFlag & EUnitTaskFlags::BlockMask) == InFlag)
392 Перебор — for (UUnitTask* CurTask : UnitTasks)
394   Если (!!(CurTask->GetUnitTaskFlags() & InFlag))
396     Записывает в bReturnVal значение true
397     Выходит из ближайшего цикла или switch — break;
401 Возвращает bReturnVal
```

<a id="sym-535482"></a>

## UUnitTest::UnblockEvents

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 409 · prototype

```
void UUnitTest::UnblockEvents(EUnitTaskFlags ReadyEvents)
```

[Разбор связанной реализации](symbols-0536.md#sym-535985)

Комментарий исходника

```
When events that were pending but blocked by a UnitTask, are unblocked, this function triggers them.

@param ReadyEvents	Blocked events that are ready to be unblocked/triggered
```

<a id="sym-535483"></a>

## UUnitTest::NotifyUnitTaskFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 417 · prototype

```
void UUnitTest::NotifyUnitTaskFailure(UUnitTask * InTask,FString Reason)
```

[Разбор связанной реализации](symbols-0536.md#sym-535986)

Комментарий исходника

```
Triggered when a UnitTask fails unrecoverably during execution

@param InTask	The UnitTask that failed
@param Reason	The reason for the failure
```

<a id="sym-535484"></a>

## UUnitTest::HasStarted

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 425 · function

```
bool UUnitTest::HasStarted()
```

Результат определяет оператор != для левого операнда StartTime и правого операнда 0.0.

AST · строки 425–428

```
427 Возвращает StartTime != 0.0
```

<a id="sym-535485"></a>

## UUnitTest::AddTask

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 435 · prototype

```
void UUnitTest::AddTask(UUnitTask * InTask)
```

[Разбор связанной реализации](symbols-0536.md#sym-535966)

Комментарий исходника

```
Adds a UnitTask to the unit test, during its configuration stage - to be completed before executing the unit test

@param InTask	The task to be added (must already have its flags etc. set)
```

<a id="sym-535486"></a>

## UUnitTest::ExecuteUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 443 · prototype

```
bool UUnitTest::ExecuteUnitTest()
```

Явное объявление · строки 443–443

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-535487"></a>

## UUnitTest::EndUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 454 · prototype

```
void UUnitTest::EndUnitTest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535969)

Комментарий исходника

```
Called upon completion of the unit test (may not happen during same tick), for tearing down created worlds/connections/etc.
NOTE: Should be called last, in overridden functions, as this triggers deletion of the unit test object
```

<a id="sym-535488"></a>

## UUnitTest::CleanupUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 461 · prototype

```
void UUnitTest::CleanupUnitTest(EUnitTestResetStage ResetStage=EUnitTestResetStage::None)
```

[Разбор связанной реализации](symbols-0536.md#sym-535970)

Комментарий исходника

```
Cleans up all items needing destruction, and removes the unit test from tracking, before deleting the unit test itself

@param ResetStage	If called from ResetUnitTest, restricts what is cleaned up based on the current reset stage
```

<a id="sym-535489"></a>

## UUnitTest::ResetUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 470 · prototype

```
void UUnitTest::ResetUnitTest(EUnitTestResetStage ResetStage=EUnitTestResetStage::FullReset)
```

[Разбор связанной реализации](symbols-0536.md#sym-535971)

Комментарий исходника

```
Resets the unit test to its initial state, allowing it to restart from scratch
NOTE: Must be implemented for every unit test that intends to support it, through CleanupUnitTest

@param ResetStage	If specified, only partially resets the unit test state, to allow replaying only a portion of the unit test
```

<a id="sym-535490"></a>

## UUnitTest::CanResetUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 475 · function

```
bool UUnitTest::CanResetUnitTest()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 475–478

```
477 Возвращает false
```

<a id="sym-535491"></a>

## UUnitTest::NotifyLocalLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 481 · prototype

```
void UUnitTest::NotifyLocalLog(ELogType InLogType,const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0536.md#sym-535973)

<a id="sym-535492"></a>

## UUnitTest::NotifyStatusLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 484 · prototype

```
void UUnitTest::NotifyStatusLog(ELogType InLogType,const TCHAR * Data)
```

[Разбор связанной реализации](symbols-0536.md#sym-535974)

<a id="sym-535493"></a>

## UUnitTest::IsConnectionLogSource

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 486 · prototype

```
bool UUnitTest::IsConnectionLogSource(UNetConnection * InConnection)
```

[Разбор связанной реализации](symbols-0536.md#sym-535975)

<a id="sym-535494"></a>

## UUnitTest::IsTimerLogSource

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 488 · prototype

```
bool UUnitTest::IsTimerLogSource(UObject * InTimerDelegateObject)
```

[Разбор связанной реализации](symbols-0536.md#sym-535976)

<a id="sym-535495"></a>

## UUnitTest::NotifyDeveloperModeRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 496 · prototype

```
void UUnitTest::NotifyDeveloperModeRequest(bool bInDeveloperMode)
```

[Разбор связанной реализации](symbols-0536.md#sym-535977)

Комментарий исходника

```
Notifies that there was a request to enable/disable developer mode

@param bInDeveloperMode	Whether or not developer mode is being enabled/disabled
```

<a id="sym-535496"></a>

## UUnitTest::NotifyConsoleCommandRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 506 · prototype

```
bool UUnitTest::NotifyConsoleCommandRequest(FString CommandContext,FString Command)
```

[Разбор связанной реализации](symbols-0536.md#sym-535978)

Комментарий исходника

```
Notifies that there was a request to execute a console command for the unit test, which can occur in a specific context,
e.g. for a unit test server, for a local minimal-client (within the unit test), or for a separate unit test client process

@param CommandContext	The context (local/server/client?) for the console command
@param Command			The command to be executed
@return					Whether or not the command was handled
```

<a id="sym-535497"></a>

## UUnitTest::GetCommandContextList

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 514 · prototype

```
void UUnitTest::GetCommandContextList(TArray<TSharedPtr<FString>> & OutList,FString & OutDefaultContext)
```

[Разбор связанной реализации](symbols-0536.md#sym-535979)

Комментарий исходника

```
Outputs the list of console command contexts, that this unit test supports (which can include custom contexts in subclasses)

@param OutList				Outputs the list of supported console command contexts
@param OutDefaultContext		Outputs the context which should be auto-selected/defaulted-to
```

<a id="sym-535498"></a>

## UUnitTest::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 517 · prototype

```
void UUnitTest::UnitTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535980)

<a id="sym-535499"></a>

## UUnitTest::NetTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 519 · prototype

```
void UUnitTest::NetTick()
```

[Разбор связанной реализации](symbols-0536.md#sym-535981)

<a id="sym-535500"></a>

## UUnitTest::PostUnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 521 · prototype

```
void UUnitTest::PostUnitTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535982)

<a id="sym-535501"></a>

## UUnitTest::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 523 · prototype

```
bool UUnitTest::IsTickable() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535983)

<a id="sym-535502"></a>

## UUnitTest::TickIsComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 525 · prototype

```
void UUnitTest::TickIsComplete(float DeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535984)

<a id="sym-535503"></a>

## UUnitTest::LogComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTest.h, строка 530 · prototype

```
void UUnitTest::LogComplete()
```

[Разбор связанной реализации](symbols-0536.md#sym-535987)

Комментарий исходника

```
Triggered upon unit test completion, for outputting that the unit test has completed - plus other unit test state information
```

<a id="sym-535504"></a>

## UUnitTestBase::StartUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestBase.h, строка 30 · prototype

```
bool UUnitTestBase::StartUnitTest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535963)

Комментарий исходника

```
Adds the unit test to tracking, and starts it

@return	Whether or not the unit test was started successfully
```

<a id="sym-535505"></a>

## UUnitTestBase::UTStartUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestBase.h, строка 32 · prototype

```
bool UUnitTestBase::UTStartUnitTest()
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-535506"></a>

## UUnitTestBase::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestBase.h, строка 40 · function

```
void UUnitTestBase::UnitTick(float DeltaTime)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-535507"></a>

## UUnitTestBase::NetTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestBase.h, строка 48 · function

```
void UUnitTestBase::NetTick()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-535508"></a>

## UUnitTestBase::PostUnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestBase.h, строка 57 · function

```
void UUnitTestBase::PostUnitTick(float DeltaTime)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-535509"></a>

## UUnitTestBase::TickIsComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestBase.h, строка 66 · function

```
void UUnitTestBase::TickIsComplete(float DeltaTime)
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-535510"></a>

## UUnitTestBase::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestBase.h, строка 71 · function

```
bool UUnitTestBase::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-535511"></a>

## UUnitTestCommandlet::Main

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestCommandlet.h, строка 43 · prototype

```
int32 UUnitTestCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0536.md#sym-535990)

<a id="sym-535512"></a>

## UUnitTestCommandlet::CreateCustomEngine

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestCommandlet.h, строка 45 · prototype

```
void UUnitTestCommandlet::CreateCustomEngine(const FString & Params)
```

[Разбор связанной реализации](symbols-0536.md#sym-535991)

<a id="sym-535513"></a>

## UUnitTestManager::Get

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 130 · prototype

```
UUnitTestManager * UUnitTestManager::Get()
```

[Разбор связанной реализации](symbols-0537.md#sym-536004)

Комментарий исходника

```
Static getter for the unit test manager

@return	Returns the unit test manager
```

<a id="sym-535514"></a>

## UUnitTestManager::Initialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 135 · prototype

```
void UUnitTestManager::Initialize()
```

[Разбор связанной реализации](symbols-0537.md#sym-536005)

Комментарий исходника

```
Initialize the unit test manager
```

<a id="sym-535515"></a>

## UUnitTestManager::InitializeLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 140 · prototype

```
void UUnitTestManager::InitializeLogs()
```

[Разбор связанной реализации](symbols-0537.md#sym-536007)

Комментарий исходника

```
Initialize unit test log output
```

<a id="sym-535516"></a>

## UUnitTestManager::GetBaseUnitLogDir

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 145 · function

```
const FString UUnitTestManager::GetBaseUnitLogDir()
```

AST · строки 145–148

```
147 Возвращает BaseUnitLogDir
```

<a id="sym-535517"></a>

## UUnitTestManager::QueueUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 163 · prototype

```
bool UUnitTestManager::QueueUnitTest(UClass * UnitTestClass,bool bRequeued=false)
```

[Разбор связанной реализации](symbols-0537.md#sym-536011)

Комментарий исходника

```
Queues a unit test for execution

@param UnitTestClass	The unit test class to be queued
@param bRequeued		Whether the unit test being queued, was aborted and is now being requeued
@return				Whether or not queueing was successful
```

<a id="sym-535518"></a>

## UUnitTestManager::PollUnitTestQueue

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 168 · prototype

```
void UUnitTestManager::PollUnitTestQueue()
```

[Разбор связанной реализации](symbols-0537.md#sym-536013)

Комментарий исходника

```
Checks to see if we're ready to execute any unit tests in the queue, and if so, begins execution
```

<a id="sym-535519"></a>

## UUnitTestManager::WithinUnitTestLimits

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 177 · prototype

```
bool UUnitTestManager::WithinUnitTestLimits(UClass * PendingUnitTest=NULL)
```

[Разбор связанной реализации](symbols-0537.md#sym-536015)

Комментарий исходника

```
Tests whether currently active unit tests, and optionally/additionally, a unit test about to be executed,
fall within limits/restrictions on unit test counts and memory usage

@param PendingUnitTest	Optionally specify a unit test pending execution, to estimate and factor in its resource usage
@return					Returns true if within limits, and false if not
```

<a id="sym-535520"></a>

## UUnitTestManager::IsRunningUnitTests

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 182 · function

```
bool UUnitTestManager::IsRunningUnitTests()
```

AST · строки 182–185

```
184 Возвращает ActiveUnitTests.Num() > 0 || PendingUnitTests.Num() > 0
```

<a id="sym-535521"></a>

## UUnitTestManager::NotifyUnitTestComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 194 · prototype

```
void UUnitTestManager::NotifyUnitTestComplete(UUnitTest * InUnitTest,bool bAborted)
```

[Разбор связанной реализации](symbols-0537.md#sym-536018)

Комментарий исходника

```
Notification that is triggered when a unit test completes

@param InUnitTest	The unit test that just completed
@param bAborted		Whether or not the unit test was aborted
```

<a id="sym-535522"></a>

## UUnitTestManager::NotifyUnitTestCleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 201 · prototype

```
void UUnitTestManager::NotifyUnitTestCleanup(UUnitTest * InUnitTest)
```

[Разбор связанной реализации](symbols-0537.md#sym-536019)

Комментарий исходника

```
Notification that is triggered when a unit test is cleaning up

@param InUnitTest	The unit test that is cleaning up
```

<a id="sym-535523"></a>

## UUnitTestManager::NotifyLogWindowClosed

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 208 · prototype

```
void UUnitTestManager::NotifyLogWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

[Разбор связанной реализации](symbols-0537.md#sym-536020)

Комментарий исходника

```
Notifies when a log window has closed

@param ClosedWindow	The log window that has closed
```

<a id="sym-535524"></a>

## UUnitTestManager::NotifyCloseDialogResult

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 219 · prototype

```
void UUnitTestManager::NotifyCloseDialogResult(const TSharedRef<SWindow> & DialogWindow,EAppReturnType::Type Result,bool bNoResult)
```

[Разбор связанной реализации](symbols-0537.md#sym-536022)

Комментарий исходника

```
When a log window is closed, a dialog pops up asking if the unit test should be aborted - this returns the result
NOTE: This dialog is non-modal, i.e. doesn't block the game thread - so the unit test is not guaranteed to still exist

@param DialogWindow	The dialog window the result is coming from
@param Result		The result (yes/no) for the dialog
@param bNoResult		Whether or not the result is invalid, e.g. the dialog was closed instead of a button clicked
```

<a id="sym-535525"></a>

## UUnitTestManager::NotifyCloseAllDialogResult

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 229 · prototype

```
void UUnitTestManager::NotifyCloseAllDialogResult(const TSharedRef<SWindow> & DialogWindow,EAppReturnType::Type Result,bool bNoResult)
```

[Разбор связанной реализации](symbols-0537.md#sym-536023)

Комментарий исходника

```
When the main status window is closed, a dialog pops up asking if you want to abort all running unit tests;
this returns the result

@param DialogWindow	The dialog window the result is coming from
@param Result		The result (yes/no) for the dialog
@param bNoResult		Whether or not the result is invalid, e.g. the dialog was closed instead of a button clicked
```

<a id="sym-535526"></a>

## UUnitTestManager::DumpStatus

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 237 · prototype

```
void UUnitTestManager::DumpStatus(bool bForce=false)
```

[Разбор связанной реализации](symbols-0537.md#sym-536024)

Комментарий исходника

```
Dumps status information for running/pending unit tests, to the status window and log

@param bForce	Forces a stats dump
```

<a id="sym-535527"></a>

## UUnitTestManager::PrintUnitTestResult

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 246 · prototype

```
void UUnitTestManager::PrintUnitTestResult(UUnitTest * InUnitTest,bool bFinalSummary=false,bool bUnfinished=false)
```

Комментарий исходника

```
Prints the results information for a single unit test

@param InUnitTest		The unit test to print results information for
@param bFinalSummary		Whether or not this is the final summary printout (changes the formatting slightly)
@param bUnfinished		Whether or not the unit test was aborted and could not be run
```

<a id="sym-535528"></a>

## UUnitTestManager::PrintFinalSummary

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 251 · prototype

```
void UUnitTestManager::PrintFinalSummary()
```

Комментарий исходника

```
Prints the final unit test summary, when all active/pending unit tests have completed
```

<a id="sym-535529"></a>

## UUnitTestManager::OpenUnitTestLogWindow

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 259 · prototype

```
void UUnitTestManager::OpenUnitTestLogWindow(UUnitTest * InUnitTest)
```

[Разбор связанной реализации](symbols-0537.md#sym-536030)

Комментарий исходника

```
Opens the log window, for a unit test

@param InUnitTest	The unit test associated with the log window
```

<a id="sym-535530"></a>

## UUnitTestManager::OpenStatusWindow

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 264 · prototype

```
void UUnitTestManager::OpenStatusWindow()
```

[Разбор связанной реализации](symbols-0537.md#sym-536031)

Комментарий исходника

```
Opens the status log window
```

<a id="sym-535531"></a>

## UUnitTestManager::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 271 · prototype

```
void UUnitTestManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0537.md#sym-536034)

<a id="sym-535532"></a>

## UUnitTestManager::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 274 · function

```
bool UUnitTestManager::IsTickable() const
```

AST · строки 274–278

```
277 Возвращает IsValidChecked(this) && !GIsServer && !HasAnyFlags(RF_ClassDefaultObject)
```

<a id="sym-535533"></a>

## UUnitTestManager::IsTickableWhenPaused

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 280 · function

```
bool UUnitTestManager::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 280–283

```
282 Возвращает true
```

<a id="sym-535534"></a>

## UUnitTestManager::GetStatId

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 285 · function

```
TStatId UUnitTestManager::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает TStatId()
```

<a id="sym-535535"></a>

## UUnitTestManager::Exec

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 299 · prototype

```
bool UUnitTestManager::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0537.md#sym-536035)

Комментарий исходника

```
Handles exec commands starting with 'UnitTest'

@param InWorld	The world the command was executed from
@param Cmd		The command that was executed
@param Ar		The archive log results should be sent to
@return			True if the command was handled, false if not
```

<a id="sym-535536"></a>

## UUnitTestManager::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 317 · prototype

```
void UUnitTestManager::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0537.md#sym-536039)

Комментарий исходника

```
Write text to the console

@param Data		The text to write
@param Verbosity	The log level verbosity for the message
@param Category	The log category for the message
```

<a id="sym-535537"></a>

## UUnitTestManager::SetStatusLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 327 · function

```
void UUnitTestManager::SetStatusLog(bool bInStatusLog)
```

Выполняет присваивание bStatusLog из bInStatusLog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–330

```
329 Записывает в bStatusLog значение bInStatusLog
```

<a id="sym-535538"></a>

## UUnitTestManager::SetStatusColor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 332 · function

```
void UUnitTestManager::SetStatusColor(FSlateColor InStatusColor=GetDefaultStatusColor ())
```

Выполняет присваивание StatusColor из InStatusColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 332–335

```
334 Записывает в StatusColor значение InStatusColor
```

<a id="sym-535539"></a>

## UUnitTestManager::GetDefaultStatusColor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTestManager.h, строка 337 · function

```
FSlateColor UUnitTestManager::GetDefaultStatusColor()
```

Возвращает результат FSlateColor::UseForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает FSlateColor::UseForeground()
```

<a id="sym-535540"></a>

## UIPClient::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/IPClient.h, строка 33 · prototype

```
void UIPClient::InitializeEnvironmentSettings()
```

[Разбор связанной реализации](symbols-0537.md#sym-536043)

<a id="sym-535541"></a>

## UIPClient::ExecuteClientUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/IPClient.h, строка 35 · prototype

```
void UIPClient::ExecuteClientUnitTest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536044)

<a id="sym-535542"></a>

## UIPClient::NotifyProcessLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/IPClient.h, строка 37 · prototype

```
void UIPClient::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

[Разбор связанной реализации](symbols-0537.md#sym-536045)

<a id="sym-535543"></a>

## UPackedVectorTest::ExecuteUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/PackedVectorTest.h, строка 21 · prototype

```
bool UPackedVectorTest::ExecuteUnitTest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536048)

<a id="sym-535544"></a>

## UPackedVectorTest::ExecuteFloatTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/PackedVectorTest.h, строка 23 · prototype

```
bool UPackedVectorTest::ExecuteFloatTest(TMap<FString,bool> & TestResults)
```

[Разбор связанной реализации](symbols-0537.md#sym-536049)

<a id="sym-535545"></a>

## UPackedVectorTest::ExecuteDoubleTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/PackedVectorTest.h, строка 24 · prototype

```
bool UPackedVectorTest::ExecuteDoubleTest(TMap<FString,bool> & TestResults)
```

[Разбор связанной реализации](symbols-0537.md#sym-536054)

<a id="sym-535546"></a>

## UPackedVectorTest::ExecuteWriteDoubleReadFloatTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/PackedVectorTest.h, строка 25 · prototype

```
bool UPackedVectorTest::ExecuteWriteDoubleReadFloatTest(TMap<FString,bool> & TestResults)
```

[Разбор связанной реализации](symbols-0537.md#sym-536059)

<a id="sym-535547"></a>

## UPackedVectorTest::ExecuteWriteFloatReadDoubleTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/PackedVectorTest.h, строка 26 · prototype

```
bool UPackedVectorTest::ExecuteWriteFloatReadDoubleTest(TMap<FString,bool> & TestResults)
```

Реализация для этой записи пока не установлена.

<a id="sym-535548"></a>

## UPackedVectorTest::VerifyTestResults

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/PackedVectorTest.h, строка 27 · prototype

```
void UPackedVectorTest::VerifyTestResults(const TMap<FString,bool> & TestResults)
```

[Разбор связанной реализации](symbols-0537.md#sym-536062)

<a id="sym-535549"></a>

## USteamClient::ValidateUnitTestSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/SteamClient.h, строка 25 · prototype

```
bool USteamClient::ValidateUnitTestSettings(bool bCDOCheck)
```

[Разбор связанной реализации](symbols-0537.md#sym-536064)

<a id="sym-535550"></a>

## USteamClient::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/SteamClient.h, строка 27 · prototype

```
void USteamClient::InitializeEnvironmentSettings()
```

[Разбор связанной реализации](symbols-0537.md#sym-536065)

<a id="sym-535551"></a>

## USteamClient::ConstructServerParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/SteamClient.h, строка 29 · prototype

```
FString USteamClient::ConstructServerParameters()
```

[Разбор связанной реализации](symbols-0537.md#sym-536066)

<a id="sym-535552"></a>

## USteamClient::ConnectMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/SteamClient.h, строка 31 · prototype

```
bool USteamClient::ConnectMinimalClient(const TCHAR * InNetID=nullptr)
```

[Разбор связанной реализации](symbols-0537.md#sym-536067)

<a id="sym-535553"></a>

## USteamClient::NotifyAlterMinClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/SteamClient.h, строка 33 · prototype

```
void USteamClient::NotifyAlterMinClient(FMinClientParms & Parms)
```

[Разбор связанной реализации](symbols-0537.md#sym-536068)

<a id="sym-535554"></a>

## USteamClient::NotifyProcessLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/SteamClient.h, строка 35 · prototype

```
void USteamClient::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

[Разбор связанной реализации](symbols-0537.md#sym-536069)

<a id="sym-535555"></a>

## UWebSocketClient::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/WebSocketClient.h, строка 18 · prototype

```
void UWebSocketClient::InitializeEnvironmentSettings()
```

[Разбор связанной реализации](symbols-0537.md#sym-536071)

<a id="sym-535556"></a>

## UWebSocketClient::NotifyAlterMinClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/Engine/WebSocketClient.h, строка 20 · prototype

```
void UWebSocketClient::NotifyAlterMinClient(FMinClientParms & Parms)
```

[Разбор связанной реализации](symbols-0537.md#sym-536072)

<a id="sym-535557"></a>

## UVMReflection::ExecuteUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Classes/UnitTests/VMReflection.h, строка 26 · prototype

```
bool UVMReflection::ExecuteUnitTest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536074)

<a id="sym-535558"></a>

## UClientUnitTest::UClientUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 37 · function

```
UClientUnitTest::UClientUnitTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–67

```
38 Инициализирует — : Super(ObjectInitializer) , UnitTestFlags(EUnitTestFlags::None) , MinClientFlags(EMinClientFlags::None) , MinClientClass(UMinimalClient::StaticClass()) , BaseServerURL(TEXT("")) , BaseServerParameters(TEXT("")) , BaseClientURL(TEXT("")) , BaseClientParameters(TEXT("")) , AllowedClientActors() , AllowedClientRPCs() , ServerHandle(nullptr) , ServerAddress(TEXT("")) , BeaconAddress(TEXT("")) , ClientHandle(nullptr) , bBlockingServerDelay(false) , bBlockingClientDelay(false) , bBlockingMinClientDelay(false) , NextBlockingTimeout(0.0) , MinClient(nullptr) , bTriggerredInitialConnect(false) , UnitPC(nullptr) , bUnitPawnSetup(false) , bUnitPlayerStateSetup(false) , UnitNUTActor(nullptr) , bUnitNUTActorSetup(false) , UnitBeacon(nullptr) , bReceivedPong(false) , bPendingNetworkFailure(false)
66 Пустое тело функции.
```

<a id="sym-535559"></a>

## UClientUnitTest::InitOnlineBeaconClass

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 69 · function

```
void UClientUnitTest::InitOnlineBeaconClass()
```

AST · строки 69–72

```
71 Записывает в OnlineBeaconClass_Private значение FindObject<UClass>(nullptr, TEXT("/Script/OnlineSubsystemUtils.OnlineBeaconClient"))
```

<a id="sym-535560"></a>

## UClientUnitTest::NotifyAlterMinClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 74 · function

```
void UClientUnitTest::NotifyAlterMinClient(FMinClientParms & Parms)
```

AST · строки 74–82

```
76 Объявляет — UUnitTask* CurTask = UnitTasks.Num() > 0 ? UnitTasks[0] : nullptr;
78 Если (CurTask != nullptr && !!(CurTask->GetUnitTaskFlags() & EUnitTaskFlags::AlterMinClient))
80   Вызывает CurTask->NotifyAlterMinClient(Parms)
```

<a id="sym-535561"></a>

## UClientUnitTest::NotifyMinClientConnected

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 84 · function

```
void UClientUnitTest::NotifyMinClientConnected()
```

AST · строки 84–98

```
86 Обновляет UnitTaskState операцией |= с EUnitTaskFlags::RequireMinClient
88 Если (HasAllRequirements())
90   Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (NotifyMinClientConnected)"))
91   Вызывает ExecuteClientUnitTest()
94 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePing))
96   Вызывает SendNUTControl(ENUTControlCommand::Ping, TEXT(""))
```

<a id="sym-535562"></a>

## UClientUnitTest::NotifyControlMessage

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 100 · function

```
void UClientUnitTest::NotifyControlMessage(FInBunch & Bunch,uint8 MessageType)
```

AST · строки 100–115

```
102 Если (!!(UnitTestFlags & EUnitTestFlags::DumpControlMessages))
104   Вызывает UNIT_LOG(ELogType::StatusDebug, TEXT("NotifyControlMessage: MessageType: %i (%s), Data Length: %lli (%lli), Raw Data:"), MessageType, (FNetControlMessageInfo::IsRegistered(MessageType) ? FNetControlMessageInfo::GetName(MessageType) : TEXT("UNKNOWN")), Bunch.GetBytesLeft(), Bunch.GetBitsLeft())
108   Если (!Bunch.IsError() && Bunch.GetBitsLeft() > 0)
110     Вызывает UNIT_LOG_BEGIN(this, ELogType::StatusDebug | ELogType::StyleMonospace)
111     Вызывает NUTDebug::LogHexDump(Bunch.GetDataPosChecked(), IntCastChecked<int32, int64>(Bunch.GetBytesLeft()), true, true)
112     Вызывает UNIT_LOG_END()
```

<a id="sym-535563"></a>

## UClientUnitTest::NotifyHandleClientPlayer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 117 · function

```
void UClientUnitTest::NotifyHandleClientPlayer(APlayerController * PC,UNetConnection * Connection)
```

AST · строки 117–134

```
119 Записывает в UnitPC значение PC
121 Записывает в UnitEnv->UnitTest значение this
123 Вызывает UnitEnv->HandleClientPlayer(UnitTestFlags, PC)
125 Записывает в UnitEnv->UnitTest значение nullptr
127 Вызывает ResetTimeout(TEXT("NotifyHandleClientPlayer"))
129 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePlayerController) && HasAllRequirements())
131   Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (NotifyHandleClientPlayer)"))
132   Вызывает ExecuteClientUnitTest()
```

<a id="sym-535564"></a>

## UClientUnitTest::NotifyAllowNetActor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 136 · function

```
void UClientUnitTest::NotifyAllowNetActor(UClass * ActorClass,bool bActorChannel,bool & bBlockActor)
```

AST · строки 136–182

```
138 Если (!!(UnitTestFlags & EUnitTestFlags::RequireNUTActor) && ActorClass == ANUTActor::StaticClass() && UnitNUTActor == nullptr)
140   Записывает в bBlockActor значение false
143 Если (!!(UnitTestFlags & EUnitTestFlags::AcceptPlayerController) && ActorClass->IsChildOf(APlayerController::StaticClass()) && UnitPC == nullptr)
146   Записывает в bBlockActor значение false
149 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePawn) && ActorClass->IsChildOf(ACharacter::StaticClass()) && (!UnitPC.IsValid() || UnitPC->GetCharacter() == nullptr))
152   Записывает в bBlockActor значение false
155 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePlayerState) && ActorClass->IsChildOf(APlayerState::StaticClass()) && (!UnitPC.IsValid() || UnitPC->PlayerState == nullptr))
158   Записывает в bBlockActor значение false
161 Объявляет — const UClass* OnlineBeaconClass = GetOnlineBeaconClass();
163 Вызывает check(OnlineBeaconClass != nullptr)
165 Если (!!(UnitTestFlags & EUnitTestFlags::RequireBeacon) && ActorClass->IsChildOf(OnlineBeaconClass) && UnitBeacon == nullptr)
167   Записывает в bBlockActor значение false
171 Если (bBlockActor && AllowedClientActors.Num() > 0)
173   Объявляет — const auto CheckIsChildOf = [&](const UClass* CurEntry) { return ActorClass->IsChildOf(CurEntry); };
180   Записывает в bBlockActor значение !AllowedClientActors.ContainsByPredicate(CheckIsChildOf)
```

<a id="sym-535565"></a>

## UClientUnitTest::NotifyAllowNetActor::__anonfb0971630102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 175 · function

```
UClientUnitTest::NotifyAllowNetActor::__anonfb0971630102(const UClass* CurEntry)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [&]
176 Возвращает ActorClass->IsChildOf(CurEntry)
```

<a id="sym-535566"></a>

## UClientUnitTest::NotifyNetActor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 184 · function

```
void UClientUnitTest::NotifyNetActor(UActorChannel * ActorChannel,AActor * Actor)
```

AST · строки 184–242

```
186 Если (!UnitNUTActor.IsValid())
189   Записывает в UnitNUTActor значение Cast<ANUTActor>(Actor)
191   Если (UnitNUTActor.IsValid())
194     Вызывает ResetTimeout(TEXT("NotifyNetActor - UnitNUTActor"))
198 Объявляет — const UClass* OnlineBeaconClass = GetOnlineBeaconClass();
200 Вызывает check(OnlineBeaconClass != nullptr)
202 Если (!!(UnitTestFlags & EUnitTestFlags::BeaconConnect) && !UnitBeacon.IsValid() && Actor->IsA(OnlineBeaconClass))
204   Записывает в UnitBeacon значение Actor
206   Вызывает NUTNet::HandleBeaconReplicate(UnitBeacon.Get(), MinClient->GetConn())
208   Если (!!(UnitTestFlags & EUnitTestFlags::RequireBeacon) && HasAllRequirements())
210     Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (NotifyNetActor - UnitBeacon)"))
211     Вызывает ExecuteClientUnitTest()
215 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePawn) && !bUnitPawnSetup && UnitPC.IsValid() && Cast<ACharacter>(Actor) != nullptr && UnitPC->GetCharacter() != nullptr)
218   Записывает в bUnitPawnSetup значение true
220   Вызывает ResetTimeout(TEXT("NotifyNetActor - bUnitPawnSetup"))
222   Если (HasAllRequirements())
224     Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (NotifyNetActor - bUnitPawnSetup)"))
225     Вызывает ExecuteClientUnitTest()
229 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePlayerState) && !bUnitPlayerStateSetup && UnitPC.IsValid() && Cast<APlayerState>(Actor) != nullptr && UnitPC->PlayerState != nullptr)
232   Записывает в bUnitPlayerStateSetup значение true
234   Вызывает ResetTimeout(TEXT("NotifyNetActor - bUnitPlayerStateSetup"))
236   Если (HasAllRequirements())
238     Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (NotifyNetActor - bUnitPlayerStateSetup)"))
239     Вызывает ExecuteClientUnitTest()
```

<a id="sym-535567"></a>

## UClientUnitTest::NotifyNetworkFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 244 · function

```
void UClientUnitTest::NotifyNetworkFailure(ENetworkFailure::Type FailureType,const FString & ErrorString)
```

AST · строки 244–298

```
246 Если (!!(UnitTestFlags & EUnitTestFlags::AutoReconnect))
248   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Detected minimal client disconnect when AutoReconnect is enabled. Reconnecting."))
250   Вызывает TriggerAutoReconnect()
252 Иначе
255   Если (VerificationState == EUnitTestVerification::Unverified)
257     Объявляет — FString LogMsg = FString::Printf(TEXT("Got network failure of type '%s' (%s)"), ENetworkFailure::ToString(FailureType), *ErrorString);
260     Если (!(UnitTestFlags & EUnitTestFlags::IgnoreDisconnect))
262       Если (!!(UnitTestFlags & EUnitTestFlags::ExpectDisconnect))
264         Обновляет LogMsg операцией += с TEXT(".")
266         Объявляет — ELogType CurLogType = GIsAutomationTesting ? ELogType::None : ELogType::StatusWarning;
268         Вызывает UNIT_LOG(CurLogType, TEXT("%s"), *LogMsg)
269         Вызывает UNIT_STATUS_LOG(CurLogType | ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
271         Записывает в bPendingNetworkFailure значение true
273       Иначе
275         Обновляет LogMsg операцией += с TEXT(", marking unit test as needing update.")
277         Вызывает UNIT_LOG(ELogType::StatusFailure | ELogType::StyleBold, TEXT("%s"), *LogMsg)
278         Вызывает UNIT_STATUS_LOG(ELogType::StatusFailure | ELogType::StatusVerbose | ELogType::StyleBold, TEXT("%s"), *LogMsg)
280         Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
283     Иначе
285       Обновляет LogMsg операцией += с TEXT(".")
287       Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("%s"), *LogMsg)
288       Вызывает UNIT_STATUS_LOG(ELogType::StatusWarning | ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
293   Если (VerificationState != EUnitTestVerification::Unverified)
295     Вызывает CleanupMinimalClient()
```

<a id="sym-535568"></a>

## UClientUnitTest::ReceivedControlBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 300 · function

```
void UClientUnitTest::ReceivedControlBunch(FInBunch & Bunch)
```

AST · строки 300–340

```
302 Если (!Bunch.AtEnd())
304   Объявляет — uint8 MessageType = 0;
305   Операция — Bunch << MessageType
307   Если (!Bunch.IsError())
309     Если (MessageType == NMT_NUTControl)
311       Объявляет — ENUTControlCommand CmdType;
312       Объявляет — FString Command;
314       Если (FNetControlMessage<NMT_NUTControl>::Receive(Bunch, CmdType, Command))
316         Если (!!(UnitTestFlags & EUnitTestFlags::RequirePing) && !bReceivedPong && CmdType == ENUTControlCommand::Pong)
318           Записывает в bReceivedPong значение true
320           Вызывает ResetTimeout(TEXT("ReceivedControlBunch - Ping"))
322           Если (HasAllRequirements())
324             Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (ReceivedControlBunch - Ping)"))
325             Вызывает ExecuteClientUnitTest()
328         Иначе
330           Вызывает NotifyNUTControl(CmdType, Command)
334     Иначе
336       Вызывает NotifyControlMessage(Bunch, MessageType)
```

<a id="sym-535569"></a>

## UClientUnitTest::NotifyReceiveRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 342 · function

```
void UClientUnitTest::NotifyReceiveRPC(AActor * Actor,UFunction * Function,void * Parameters,bool & bBlockRPC)
```

AST · строки 342–390

```
344 Объявляет — FString FuncName = Function->GetName();
347 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePawn) && !bUnitPawnSetup && UnitPC != nullptr)
349   Если (FuncName == TEXT("ClientRestart"))
351     Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Got ClientRestart"))
354     Вызывает Actor->UObject::ProcessEvent(Function, Parameters)
358     Если (UnitPC->GetCharacter())
360       Записывает в bUnitPawnSetup значение true
362       Вызывает ResetTimeout(TEXT("bUnitPawnSetup"))
364       Если (HasAllRequirements())
366         Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (bUnitPawnSetup)"))
367         Вызывает ExecuteClientUnitTest()
371     Иначе
373       Объявляет — FString LogMsg = TEXT("Pawn was not set, sending ServerCheckClientPossession request");
375       Вызывает ResetTimeout(LogMsg)
376       Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
378       Вызывает UnitPC->ServerCheckClientPossession()
382     Записывает в bBlockRPC значение true
385   Иначе
385     Если (FuncName == TEXT("ClientRetryClientRestart"))
387       Записывает в bBlockRPC значение false
```

<a id="sym-535570"></a>

## UClientUnitTest::NotifyProcessLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 392 · function

```
void UClientUnitTest::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

AST · строки 392–505

```
394 Вызывает Super::NotifyProcessLog(InProcess, InLogLines)
397 Объявляет — const TArray<FString>* ServerStartProgressLogs = nullptr;
398 Объявляет — const TArray<FString>* ServerReadyLogs = nullptr;
399 Объявляет — const TArray<FString>* ServerTimeoutResetLogs = nullptr;
400 Объявляет — const TArray<FString>* ClientTimeoutResetLogs = nullptr;
402 Вызывает UnitEnv->GetServerProgressLogs(ServerStartProgressLogs, ServerReadyLogs, ServerTimeoutResetLogs)
403 Вызывает UnitEnv->GetClientProgressLogs(ClientTimeoutResetLogs)
406 Объявляет — FString MatchedLine;
408 Объявляет — const auto SearchInLogLine = [&](const FString& ProgressLine) { bool bFound = false; for (auto CurLine : InLogLines) { if (CurLine.Contains(ProgressLine)) { MatchedLine = CurLine; bFound = true; break; } } return bFound; };
428 Если (ServerHandle.IsValid() && InProcess.HasSameObject(ServerHandle.Pin().Get()))
432   Если (!!(UnitTestFlags & EUnitTestFlags::LaunchServer))
434     Объявляет — UNetConnection* UnitConn = (MinClient != nullptr ? MinClient->GetConn() : nullptr);
436     Если (!bTriggerredInitialConnect && (UnitConn == nullptr || UnitConn->GetConnectionState() == EConnectionState::USOCK_Pending))
438       Если (ServerReadyLogs->ContainsByPredicate(SearchInLogLine))
440         Обновляет UnitTaskState операцией |= с EUnitTaskFlags::RequireServer
443         Если (UnitConn == nullptr)
445           Объявляет — FString LogMsg = TEXT("Detected successful server startup, launching minimal client.");
446           Объявляет — bool bBlockingProcess = IsBlockingProcessPresent(true);
447           Объявляет — bool bBlockingTask = IsTaskBlocking(EUnitTaskFlags::BlockMinClient);
449           Если (bBlockingProcess)
451             Записывает в LogMsg значение TEXT("Detected successful server startup, delaying minimal client due to blocking process.")
453             Записывает в bBlockingMinClientDelay значение true
455           Иначе
455             Если (bBlockingTask)
457               Записывает в LogMsg значение TEXT("Detected successful server startup, delaying minimal client due to blocking task.")
460           Если (bBlockingTask)
462             Обновляет UnitTaskState операцией |= с EUnitTaskFlags::BlockMinClient
465           Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
466           Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
468           Если (!bBlockingProcess && !bBlockingTask)
470             Вызывает ConnectMinimalClient()
474         Вызывает ResetTimeout(FString(TEXT("ServerReady: ")) + MatchedLine)
476       Иначе
476         Если (ServerStartProgressLogs->ContainsByPredicate(SearchInLogLine))
478           Вызывает ResetTimeout(FString(TEXT("ServerStartProgress: ")) + MatchedLine)
482     Если (ServerTimeoutResetLogs->Num() > 0)
484       Если (ServerTimeoutResetLogs->ContainsByPredicate(SearchInLogLine))
486         Вызывает ResetTimeout(FString(TEXT("ServerTimeoutReset: ")) + MatchedLine, true, 60)
492 Если (!!(UnitTestFlags & EUnitTestFlags::LaunchClient) && ClientHandle.IsValid() && InProcess.HasSameObject(ClientHandle.Pin().Get()))
494   Если (ClientTimeoutResetLogs->Num() > 0)
496     Если (ClientTimeoutResetLogs->ContainsByPredicate(SearchInLogLine))
498       Вызывает ResetTimeout(FString(TEXT("ClientTimeoutReset: ")) + MatchedLine, true, 60)
```

<a id="sym-535571"></a>

## UClientUnitTest::NotifyProcessLog::__anonfb0971630202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 410 · function

```
UClientUnitTest::NotifyProcessLog::__anonfb0971630202(const FString& ProgressLine)
```

Лямбда AST · строки 410–425

```
409 Захват лямбды — [&]
411 Объявляет — bool bFound = false;
413 Перебор — for (auto CurLine : InLogLines)
415   Если (CurLine.Contains(ProgressLine))
417     Записывает в MatchedLine значение CurLine
418     Записывает в bFound значение true
420     Выходит из ближайшего цикла или switch — break;
424 Возвращает bFound
```

<a id="sym-535572"></a>

## UClientUnitTest::NotifyProcessFinished

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 507 · function

```
void UClientUnitTest::NotifyProcessFinished(TWeakPtr<FUnitTestProcess> InProcess)
```

AST · строки 507–570

```
509 Вызывает Super::NotifyProcessFinished(InProcess)
511 Если (InProcess.IsValid())
513   Объявляет — bool bServerFinished = false;
514   Объявляет — bool bClientFinished = false;
516   Если (ServerHandle.IsValid() && ServerHandle.HasSameObject(InProcess.Pin().Get()))
518     Записывает в bServerFinished значение true
520   Иначе
520     Если (ClientHandle.IsValid() && ClientHandle.HasSameObject(InProcess.Pin().Get()))
522       Записывает в bClientFinished значение true
525   Если (bServerFinished || bClientFinished)
527     Объявляет — bool bProcessError = false;
528     Объявляет — FString UpdateMsg;
531     Если (bServerFinished)
533       Объявляет — FString LogMsg = TEXT("Server process has finished, cleaning up minimal client.");
535       Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
536       Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
540       Вызывает CleanupMinimalClient()
544       Если (!(UnitTestFlags & EUnitTestFlags::IgnoreServerCrash) && VerificationState == EUnitTestVerification::Unverified)
546         Записывает в UpdateMsg значение TEXT("Unexpected server exit, marking unit test as needing update.")
547         Записывает в bProcessError значение true
552     Если (bClientFinished && !(UnitTestFlags & EUnitTestFlags::IgnoreClientCrash) && VerificationState == EUnitTestVerification::Unverified)
555       Записывает в UpdateMsg значение TEXT("Unexpected client exit, marking unit test as needing update.")
556       Записывает в bProcessError значение true
561     Если (bProcessError)
563       Вызывает UNIT_LOG(ELogType::StatusFailure | ELogType::StyleBold, TEXT("%s"), *UpdateMsg)
564       Вызывает UNIT_STATUS_LOG(ELogType::StatusFailure | ELogType::StatusVerbose | ELogType::StyleBold, TEXT("%s"), *UpdateMsg)
566       Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
```

<a id="sym-535573"></a>

## UClientUnitTest::NotifySuspendRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 572 · function

```
void UClientUnitTest::NotifySuspendRequest()
```

AST с фрагментами · строки 572–627

```
574 Ветка препроцессора — #if PLATFORM_WINDOWS
575   Объявляет — TSharedPtr<FUnitTestProcess> CurProcess = (ServerHandle.IsValid() ? ServerHandle.Pin() : nullptr);
577   Если (CurProcess.IsValid())
580     Если (CurProcess->SuspendState == ESuspendState::Active)
582       Если (SendNUTControl(ENUTControlCommand::SuspendProcess, TEXT("")))
584         Вызывает NotifyProcessSuspendState(ServerHandle, ESuspendState::Suspended)
586         Вызывает UNIT_LOG(, TEXT("Sent suspend request to server (may take time to execute, if server is still starting)."))
588       Иначе
590         Вызывает UNIT_LOG(, TEXT("Failed to send suspend request to server"))
594     Иначе
594       Если (CurProcess->SuspendState == ESuspendState::Suspended)
597         Объявляет — FString ResumePipeName = FString::Printf(TEXT("%s%i"), NUT_SUSPEND_PIPE, CurProcess->ProcessID);
598         Объявляет — FPlatformNamedPipe ResumePipe;
600         Если (ResumePipe.Create(ResumePipeName, false, false))
602           Если (ResumePipe.IsReadyForRW())
604             Объявляет — int32 ResumeVal = 1;
605             Вызывает ResumePipe.WriteInt32(ResumeVal)
607             Вызывает UNIT_LOG(, TEXT("Sent resume request to server."))
609             Вызывает NotifyProcessSuspendState(ServerHandle, ESuspendState::Active)
611           Иначе
613             Вызывает UNIT_LOG(, TEXT("WARNING: Resume pipe not ready for read/write (server still starting?)."))
616           Вызывает ResumePipe.Destroy()
618         Иначе
620           Вызывает UNIT_LOG(, TEXT("Failed to create named pipe, for sending resume request (server still starting?)."))
624   Ветка препроцессора — #else
625     Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Suspend/Resume is only supported in Windows."))
```

<a id="sym-535574"></a>

## UClientUnitTest::NotifyProcessSuspendState

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 629 · function

```
void UClientUnitTest::NotifyProcessSuspendState(TWeakPtr<FUnitTestProcess> InProcess,ESuspendState InSuspendState)
```

AST · строки 629–637

```
631 Вызывает Super::NotifyProcessSuspendState(InProcess, InSuspendState)
633 Если (InProcess == ServerHandle)
635   Вызывает OnSuspendStateChange.ExecuteIfBound(InSuspendState)
```

<a id="sym-535575"></a>

## UClientUnitTest::NotifyConsoleCommandRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 640 · function

```
bool UClientUnitTest::NotifyConsoleCommandRequest(FString CommandContext,FString Command)
```

AST · строки 640–682

```
642 Объявляет — bool bHandled = Super::NotifyConsoleCommandRequest(CommandContext, Command);
644 Если (!bHandled)
646   Если (CommandContext == TEXT("Local"))
648     Вызывает UNIT_LOG_BEGIN(this, ELogType::OriginConsole)
649     Записывает в bHandled значение GEngine->Exec((MinClient != nullptr ? MinClient->GetUnitWorld() : nullptr), *Command, *GLog)
650     Вызывает UNIT_LOG_END()
652   Иначе
652     Если (CommandContext == TEXT("Server"))
662       Если (SendNUTControl(ENUTControlCommand::Command_NoResult, Command))
664         Вызывает UNIT_LOG(ELogType::OriginConsole, TEXT("Sent command '%s' to server."), *Command)
666         Записывает в bHandled значение true
668       Иначе
670         Вызывает UNIT_LOG(ELogType::OriginConsole, TEXT("Failed to send console command '%s' to server."), *Command)
673     Иначе
673       Если (CommandContext == TEXT("Client"))
677         Вызывает UNIT_LOG(ELogType::OriginConsole, TEXT("Client console commands not yet implemented"))
681 Возвращает bHandled
```

<a id="sym-535576"></a>

## UClientUnitTest::GetCommandContextList

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 684 · function

```
void UClientUnitTest::GetCommandContextList(TArray<TSharedPtr<FString>> & OutList,FString & OutDefaultContext)
```

AST · строки 684–701

```
686 Вызывает Super::GetCommandContextList(OutList, OutDefaultContext)
688 Вызывает OutList.Add(MakeShareable(new FString(TEXT("Local"))))
690 Если (!!(UnitTestFlags & EUnitTestFlags::LaunchServer))
692   Вызывает OutList.Add(MakeShareable(new FString(TEXT("Server"))))
695 Если (!!(UnitTestFlags & EUnitTestFlags::LaunchClient))
697   Вызывает OutList.Add(MakeShareable(new FString(TEXT("Client"))))
700 Записывает в OutDefaultContext значение TEXT("Local")
```

<a id="sym-535577"></a>

## UClientUnitTest::SendNUTControl

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 704 · function

```
bool UClientUnitTest::SendNUTControl(ENUTControlCommand CommandType,FString Command)
```

AST · строки 704–733

```
706 Объявляет — bool bSuccess = false;
708 Если (MinClient != nullptr)
710   Объявляет — FOutBunch* ControlChanBunch = MinClient->CreateChannelBunchByName(NAME_Control, 0);
712   Если (ControlChanBunch != nullptr)
714     Объявляет — uint8 ControlMsg = NMT_NUTControl;
715     Объявляет — ENUTControlCommand CmdType = CommandType;
717     Операция — *ControlChanBunch << ControlMsg
718     Операция — *ControlChanBunch << CmdType
719     Операция — *ControlChanBunch << Command
721     Записывает в bSuccess значение MinClient->SendControlBunch(ControlChanBunch)
723   Иначе
725     Объявляет — FString LogMsg = TEXT("Failed to create control channel bunch.");
727     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("%s"), *LogMsg)
728     Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
732 Возвращает bSuccess
```

<a id="sym-535578"></a>

## UClientUnitTest::SendRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 735 · function

```
bool UClientUnitTest::SendRPCChecked(UObject * Target,const TCHAR * FunctionName,void * Parms,int16 ParmsSize,int16 ParmsSizeCorrection)
```

Возвращает результат MinClient->SendRPCChecked с аргументами Target, FunctionName, Parms, ParmsSize, ParmsSizeCorrection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–739

```
738 Возвращает MinClient->SendRPCChecked(Target, FunctionName, Parms, ParmsSize, ParmsSizeCorrection)
```

<a id="sym-535579"></a>

## UClientUnitTest::SendRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 741 · function

```
bool UClientUnitTest::SendRPCChecked(UObject * Target,FFuncReflection & FuncRefl)
```

Возвращает результат MinClient->SendRPCChecked с аргументами Target, FuncRefl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает MinClient->SendRPCChecked(Target, FuncRefl)
```

<a id="sym-535580"></a>

## UClientUnitTest::SendUnitRPCChecked_Internal

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 746 · function

```
bool UClientUnitTest::SendUnitRPCChecked_Internal(UObject * Target,FString RPCName)
```

AST · строки 746–767

```
748 Объявляет — bool bSuccess = false;
750 Вызывает MinClient->PreSendRPC()
752 Если (UnitNUTActor.IsValid())
754   Вызывает UnitNUTActor->ExecuteOnServer(Target, RPCName)
756 Иначе
758   Объявляет — const TCHAR* LogMsg = TEXT("SendUnitRPCChecked: UnitNUTActor not set.");
760   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("%s"), LogMsg)
761   Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), LogMsg)
764 Записывает в bSuccess значение MinClient->PostSendRPC(RPCName, UnitNUTActor.Get())
766 Возвращает bSuccess
```

<a id="sym-535581"></a>

## UClientUnitTest::OnRPCFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 769 · function

```
void UClientUnitTest::OnRPCFailure()
```

Выполняет присваивание VerificationState из EUnitTestVerification::VerifiedNeedsUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 769–772

```
771 Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
```

<a id="sym-535582"></a>

## UClientUnitTest::SendGenericExploitFailLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 774 · function

```
void UClientUnitTest::SendGenericExploitFailLog()
```

AST · строки 774–777

```
776 Вызывает SendNUTControl(ENUTControlCommand::Command_NoResult, GetGenericExploitFailLog())
```

<a id="sym-535583"></a>

## UClientUnitTest::ValidateUnitTestSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 779 · function

```
bool UClientUnitTest::ValidateUnitTestSettings(bool bCDOCheck)
```

AST · строки 779–828

```
781 Объявляет — bool bSuccess = Super::ValidateUnitTestSettings();
783 Вызывает ValidateUnitFlags(UnitTestFlags, MinClientFlags)
789 Вызывает UNIT_ASSERT(!(UnitTestFlags & EUnitTestFlags::LaunchServer) || BaseServerURL.Len() > 0)
792 Вызывает UNIT_ASSERT(!(UnitTestFlags & EUnitTestFlags::LaunchClient) || BaseClientParameters.Len() > 0)
796 Вызывает UNIT_ASSERT(AllowedClientActors.Num() == 0 || !!(MinClientFlags & EMinClientFlags::AcceptActors))
798 Ветка препроцессора — #if UE_BUILD_SHIPPING
800   Если (!!(UnitTestFlags & EUnitTestFlags::NotifyProcessEvent) || !(MinClientFlags & EMinClientFlags::NotifyProcessNetEvent))
802     Вызывает UNIT_LOG(ELogType::StatusFailure | ELogType::StyleBold, TEXT("Unit tests run in shipping mode, can't hook ProcessEvent."))
804     Записывает в bSuccess значение false
810 Вызывает UNIT_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequirePing) || FMath::IsPowerOfTwo((uint32)(UnitTestFlags & EUnitTestFlags::RequirementsMask)))
814 Вызывает UNIT_ASSERT(!(UnitTestFlags & EUnitTestFlags::RequirePawn) || ( GetDefault<APlayerController>()->FindFunction(FName(TEXT("ClientRestart"))) != nullptr && GetDefault<APlayerController>()->FindFunction(FName(TEXT("ClientRetryClientRestart"))) != nullptr))
819 Вызывает UNIT_ASSERT(!(UnitTestFlags & EUnitTestFlags::BeaconConnect) || ServerBeaconType.Len() > 0)
823 Вызывает UNIT_ASSERT(bWorkInProgress || !(UnitTestFlags & (EUnitTestFlags::IgnoreServerCrash | EUnitTestFlags::IgnoreClientCrash | EUnitTestFlags::IgnoreDisconnect)))
827 Возвращает bSuccess
```

<a id="sym-535584"></a>

## UClientUnitTest::GetMetRequirements

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 830 · function

```
EUnitTestFlags UClientUnitTest::GetMetRequirements()
```

AST · строки 830–872

```
832 Объявляет — EUnitTestFlags ReturnVal = EUnitTestFlags::None;
834 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePlayerController) && UnitPC != nullptr)
836   Обновляет ReturnVal операцией |= с EUnitTestFlags::RequirePlayerController
839 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePawn) && UnitPC != nullptr && UnitPC->GetCharacter() != nullptr && bUnitPawnSetup)
841   Обновляет ReturnVal операцией |= с EUnitTestFlags::RequirePawn
844 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePlayerState) && UnitPC != nullptr && UnitPC->PlayerState != nullptr && bUnitPlayerStateSetup)
847   Обновляет ReturnVal операцией |= с EUnitTestFlags::RequirePlayerState
850 Если (!!(UnitTestFlags & EUnitTestFlags::RequirePing) && bReceivedPong)
852   Обновляет ReturnVal операцией |= с EUnitTestFlags::RequirePing
855 Если (!!(UnitTestFlags & EUnitTestFlags::RequireNUTActor) && UnitNUTActor.IsValid() && bUnitNUTActorSetup)
857   Обновляет ReturnVal операцией |= с EUnitTestFlags::RequireNUTActor
860 Если (!!(UnitTestFlags & EUnitTestFlags::RequireBeacon) && UnitBeacon.IsValid())
862   Обновляет ReturnVal операцией |= с EUnitTestFlags::RequireBeacon
866 Если (!!(UnitTestFlags & EUnitTestFlags::RequireCustom) && HasAllCustomRequirements())
868   Обновляет ReturnVal операцией |= с EUnitTestFlags::RequireCustom
871 Возвращает ReturnVal
```

<a id="sym-535585"></a>

## UClientUnitTest::HasAllRequirements

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 874 · function

```
bool UClientUnitTest::HasAllRequirements(bool bIgnoreCustom)
```

AST · строки 874–897

```
876 Объявляет — bool bReturnVal = true;
879 Если (MinClient == nullptr || !MinClient->IsConnected())
881   Записывает в bReturnVal значение false
884 Объявляет — EUnitTestFlags RequiredFlags = (UnitTestFlags & EUnitTestFlags::RequirementsMask);
886 Если (bIgnoreCustom)
888   Обновляет RequiredFlags операцией &= с ~EUnitTestFlags::RequireCustom
891 Если ((RequiredFlags & GetMetRequirements()) != RequiredFlags)
893   Записывает в bReturnVal значение false
896 Возвращает bReturnVal
```

<a id="sym-535586"></a>

## UClientUnitTest::GetExpectedLogTypes

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 899 · function

```
ELogType UClientUnitTest::GetExpectedLogTypes()
```

AST · строки 899–924

```
901 Объявляет — ELogType ReturnVal = Super::GetExpectedLogTypes();
903 Если (!!(UnitTestFlags & EUnitTestFlags::LaunchServer))
905   Обновляет ReturnVal операцией |= с ELogType::Server
908 Если (!!(UnitTestFlags & EUnitTestFlags::LaunchClient))
910   Обновляет ReturnVal операцией |= с ELogType::Client
913 Если (!!(UnitTestFlags & EUnitTestFlags::DumpControlMessages))
915   Обновляет ReturnVal операцией |= с ELogType::StatusDebug
918 Если (!!(MinClientFlags & (EMinClientFlags::DumpReceivedRaw | EMinClientFlags::DumpSendRaw)))
920   Обновляет ReturnVal операцией |= с ELogType::StatusDebug
923 Возвращает ReturnVal
```

<a id="sym-535587"></a>

## UClientUnitTest::ResetTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 926 · function

```
void UClientUnitTest::ResetTimeout(FString ResetReason,bool bResetConnTimeout,uint32 MinDuration)
```

AST · строки 926–942

```
929 Если (!!(UnitTestFlags & EUnitTestFlags::ExpectServerCrash) && (ResetReason.Contains("ExecuteClientUnitTest") || ResetReason.Contains("Detected crash.")))
932   Записывает в MinDuration значение FMath::Max<uint32>(MinDuration, 120)
933   Записывает в bResetConnTimeout значение true
936 Вызывает Super::ResetTimeout(ResetReason, bResetConnTimeout, MinDuration)
938 Если (bResetConnTimeout && MinClient != nullptr)
940   Вызывает MinClient->ResetConnTimeout((float)(FMath::Max(MinDuration, UnitTestTimeout)))
```

<a id="sym-535588"></a>

## UClientUnitTest::ExecuteUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 945 · function

```
bool UClientUnitTest::ExecuteUnitTest()
```

AST · строки 945–1003

```
947 Объявляет — bool bSuccess = ValidateUnitTestSettings();
949 Если (bSuccess)
951   Если (!!(UnitTestFlags & EUnitTestFlags::LaunchServer))
953     Объявляет — bool bBlockingProcess = IsBlockingProcessPresent(true);
955     Если (bBlockingProcess)
957       Объявляет — FString LogMsg = TEXT("Delaying server startup due to blocking process");
959       Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
960       Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
962       Записывает в bBlockingServerDelay значение true
964     Иначе
966       Вызывает StartUnitTestServer()
969     Если (!!(UnitTestFlags & EUnitTestFlags::LaunchClient))
971       Если (bBlockingProcess)
973         Объявляет — FString LogMsg = TEXT("Delaying client startup due to blocking process");
975         Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
976         Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
978         Записывает в bBlockingClientDelay значение true
980       Иначе
983         Записывает в ClientHandle значение StartUnitTestClient(ServerAddress)
988   Иначе
990     Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (ExecuteUnitTest - No server)"))
991     Вызывает ExecuteClientUnitTest()
994 Иначе
996   Объявляет — FString LogMsg = TEXT("Failed to validate unit test settings/environment");
998   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("%s"), *LogMsg)
999   Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
1002 Возвращает bSuccess
```

<a id="sym-535589"></a>

## UClientUnitTest::CleanupUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1005 · function

```
void UClientUnitTest::CleanupUnitTest(EUnitTestResetStage ResetStage)
```

AST · строки 1005–1038

```
1007 Если (ResetStage <= EUnitTestResetStage::ResetConnection)
1009   Если (MinClient != nullptr)
1011     Вызывает FProcessEventHook::Get().RemoveEventHook(MinClient->GetUnitWorld())
1014   Вызывает CleanupMinimalClient()
1017 Если (ResetStage != EUnitTestResetStage::None)
1019   Если (ResetStage <= EUnitTestResetStage::FullReset)
1021     Вызывает ServerHandle.Reset()
1022     Записывает в ServerAddress значение TEXT("")
1023     Записывает в BeaconAddress значение TEXT("")
1024     Вызывает ClientHandle.Reset()
1025     Записывает в bBlockingServerDelay значение false
1026     Записывает в bBlockingClientDelay значение false
1027     Записывает в bTriggerredInitialConnect значение false
1030   Если (ResetStage <= EUnitTestResetStage::ResetConnection)
1032     Записывает в bBlockingMinClientDelay значение false
1033     Записывает в NextBlockingTimeout значение 0.0
1037 Вызывает Super::CleanupUnitTest(ResetStage)
```

<a id="sym-535590"></a>

## UClientUnitTest::ConnectMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1040 · function

```
bool UClientUnitTest::ConnectMinimalClient(const TCHAR * InNetID)
```

AST · строки 1040–1129

```
1042 Объявляет — bool bSuccess = false;
1043 Объявляет — FMinClientHooks Hooks;
1045 Вызывает check(MinClient == nullptr)
1047 Записывает в Hooks.ConnectedDel значение FOnMinClientConnected::CreateUObject(this, &UClientUnitTest::NotifyMinClientConnected)
1048 Записывает в Hooks.NetworkFailureDel значение FOnMinClientNetworkFailure::CreateUObject(this, &UClientUnitTest::NotifyNetworkFailure)
1049 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1050   Записывает в Hooks.SendRPCDel значение FOnSendRPC::CreateUObject(this, &UClientUnitTest::NotifySendRPC)
1052 Записывает в Hooks.ReceivedControlBunchDel значение FOnMinClientReceivedControlBunch::CreateUObject(this, &UClientUnitTest::ReceivedControlBunch)
1053 Записывает в Hooks.RepActorSpawnDel значение FOnMinClientRepActorSpawn::CreateUObject(this, &UClientUnitTest::NotifyAllowNetActor)
1054 Записывает в Hooks.HandleClientPlayerDel значение FOnHandleClientPlayer::CreateUObject(this, &UClientUnitTest::NotifyHandleClientPlayer)
1056 Если (!!(UnitTestFlags & EUnitTestFlags::CaptureReceivedRaw))
1058   Записывает в Hooks.ReceivedRawPacketDel значение FOnMinClientReceivedRawPacket::CreateUObject(this, &UClientUnitTest::NotifyReceivedRawPacket)
1061 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1062   Вызывает Hooks.LowLevelSendDel.BindUObject(this, &UClientUnitTest::NotifySocketSendRawPacket)
1066 Объявляет — EMinClientFlags CurMinClientFlags = FromUnitTestFlags(UnitTestFlags) | MinClientFlags;
1068 Если (!!(CurMinClientFlags & EMinClientFlags::NotifyNetActors))
1070   Вызывает Hooks.NetActorDel.BindUObject(this, &UClientUnitTest::NotifyNetActor)
1074 Вызывает Hooks.ReceiveRPCDel.BindUObject(this, &UClientUnitTest::NotifyReceiveRPC)
1075 Вызывает Hooks.RPCFailureDel.BindUObject(this, &UClientUnitTest::OnRPCFailure)
1078 Объявляет — FMinClientParms Parms;
1080 Записывает в Parms.MinClientFlags значение CurMinClientFlags
1081 Записывает в Parms.ServerAddress значение ServerAddress
1082 Записывает в Parms.BeaconAddress значение BeaconAddress
1083 Записывает в Parms.BeaconType значение ServerBeaconType
1084 Записывает в Parms.Timeout значение UnitTestTimeout
1086 Записывает в Parms.AllowedClientRPCs значение AllowedClientRPCs
1088 Вызывает NotifyAlterMinClient(Parms)
1090 Если (InNetID != nullptr)
1092   Записывает в Parms.JoinUID значение InNetID
1095 Записывает в MinClient значение NewObject<UMinimalClient>(GetTransientPackage(), MinClientClass)
1097 Вызывает MinClient->SetInterface(this)
1099 Записывает в bSuccess значение MinClient->Connect(Parms, Hooks)
1101 Если (bSuccess)
1103   Если (!!(UnitTestFlags & EUnitTestFlags::NotifyProcessEvent))
1105     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1106       Вызывает FProcessEventHook::Get().AddEventHook(MinClient->GetUnitWorld(), FOnProcessNetEvent::CreateUObject(this, &UClientUnitTest::NotifyProcessEvent))
1108       Ветка препроцессора — #else
1109         Объявляет — FString LogMsg = TEXT("Require ProcessEvent hook, but current build configuration does not support it.");
1111         Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("%s"), *LogMsg)
1112         Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
1114         Записывает в bSuccess значение false
1118   Записывает в bTriggerredInitialConnect значение true
1120 Иначе
1122   Объявляет — FString LogMsg = TEXT("Failed to connect minimal client.");
1124   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("%s"), *LogMsg)
1125   Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
1128 Возвращает bSuccess
```

<a id="sym-535591"></a>

## UClientUnitTest::CleanupMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1131 · function

```
void UClientUnitTest::CleanupMinimalClient()
```

AST · строки 1131–1147

```
1133 Если (MinClient != nullptr)
1135   Вызывает MinClient->Cleanup()
1136   Записывает в MinClient значение nullptr
1139 Записывает в UnitPC значение nullptr
1140 Записывает в bUnitPawnSetup значение false
1141 Записывает в bUnitPlayerStateSetup значение false
1142 Записывает в UnitNUTActor значение nullptr
1143 Записывает в bUnitNUTActorSetup значение false
1144 Записывает в UnitBeacon значение nullptr
1145 Записывает в bReceivedPong значение false
1146 Записывает в bPendingNetworkFailure значение false
```

<a id="sym-535592"></a>

## UClientUnitTest::TriggerAutoReconnect

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1149 · function

```
void UClientUnitTest::TriggerAutoReconnect()
```

AST с фрагментами · строки 1149–1155

```
1151 Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Performing Auto-Reconnect."))
1153 Вызывает CleanupMinimalClient()
1154 Вызывает ConnectMinimalClient()
```

<a id="sym-535593"></a>

## UClientUnitTest::StartUnitTestServer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1158 · function

```
void UClientUnitTest::StartUnitTestServer()
```

AST · строки 1158–1223

```
1160 Если (!ServerHandle.IsValid())
1162   Объявляет — FString LogMsg = TEXT("Unit test launching a server");
1164   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
1165   Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
1168   Объявляет — int32 ServerPort = 0;
1169   Объявляет — int32 ServerBeaconPort = 0;
1171   Вызывает GetNextServerPorts(ServerPort, ServerBeaconPort)
1175   Объявляет — FString ServerParameters = ConstructServerParameters() + FString::Printf(TEXT(" -Port=%i"), ServerPort);
1177   Если (!!(UnitTestFlags & EUnitTestFlags::BeaconConnect))
1179     Обновляет ServerParameters операцией += с FString::Printf(TEXT(" -BeaconPort=%i -NUTMonitorBeacon"), ServerBeaconPort)
1182   Записывает в ServerHandle значение StartUEUnitTestProcess(ServerParameters, true, EBuildTargetType::Server)
1184   Если (ServerHandle.IsValid())
1186     Записывает в ServerAddress значение FString::Printf(TEXT("127.0.0.1:%i"), ServerPort)
1188     Если (!!(UnitTestFlags & EUnitTestFlags::BeaconConnect))
1190       Записывает в BeaconAddress значение FString::Printf(TEXT("127.0.0.1:%i"), ServerBeaconPort)
1192     Иначе
1194       Объявляет — int32 FoundBeaconPort = 0;
1197       Если (FParse::Value(*ServerParameters, TEXT("BeaconPort="), FoundBeaconPort) && FoundBeaconPort != 0)
1199         Записывает в BeaconAddress значение FString::Printf(TEXT("127.0.0.1:%i"), FoundBeaconPort)
1203     Объявляет — TSharedPtr<FUnitTestProcess> CurHandle = ServerHandle.Pin();
1205     Записывает в CurHandle->ProcessTag значение FString::Printf(TEXT("UE_Server_%i"), CurHandle->ProcessID)
1206     Записывает в CurHandle->BaseLogType значение ELogType::Server
1207     Записывает в CurHandle->LogPrefix значение TEXT("[SERVER]")
1208     Записывает в CurHandle->MainLogColor значение COLOR_CYAN
1209     Записывает в CurHandle->SlateLogColor значение FLinearColor(0.f, 1.f, 1.f)
1213     Если (GIsAutomationTesting && !!(UnitTestFlags & EUnitTestFlags::ExpectServerCrash))
1215       Записывает в CurHandle->bStripErrorLogs значение true
1219 Иначе
1221   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("ERROR: Server process already started."))
```

<a id="sym-535594"></a>

## UClientUnitTest::ConstructServerParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1225 · function

```
FString UClientUnitTest::ConstructServerParameters()
```

AST · строки 1225–1262

```
1228 Объявляет — FString GameLogDir = FPaths::ProjectLogDir();
1229 Объявляет — FString ServerLogParam;
1231 Если (!UnitLogDir.IsEmpty() && UnitLogDir.StartsWith(GameLogDir))
1233   Записывает в ServerLogParam значение TEXT(" -Log=") + UnitLogDir.Mid(GameLogDir.Len()) + TEXT("UnitTestServer.log")
1235 Иначе
1237   Записывает в ServerLogParam значение TEXT(" -Log=UnitTestServer.log")
1244 Объявляет — FString Parameters = FPaths::GetProjectFilePath() + TEXT(" ") + BaseServerURL + TEXT("?bIsLanMatch") + TEXT(" -server ") + BaseServerParameters + ServerLogParam + TEXT(" -stdout -FullStdOutLogOutput -ddc=noshared -unattended -CrashForUAT -UseAutoReporter -NUTServer");
1250 Операция — ;
1256 Если (FParse::Param(FCommandLine::Get(), TEXT("ForceLogFlush")))
1258   Обновляет Parameters операцией += с TEXT(" -ForceLogFlush")
1261 Возвращает Parameters
```

<a id="sym-535595"></a>

## UClientUnitTest::GetNextServerPorts

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1264 · function

```
void UClientUnitTest::GetNextServerPorts(int32 & OutServerPort,int32 & OutBeaconPort,bool bAdvance)
```

AST · строки 1264–1281

```
1267 Объявляет — int32 DefaultPort = 0;
1268 Вызывает GConfig->GetInt(TEXT("URL"), TEXT("Port"), DefaultPort, GEngineIni)
1271 Объявляет — int32& ServerPortOffset = UNUTGlobals::Get().ServerPortOffset;
1272 Объявляет — int32 CurPortOffset = ServerPortOffset + 10;
1274 Если (bAdvance)
1276   Записывает в ServerPortOffset значение CurPortOffset
1279 Записывает в OutServerPort значение DefaultPort + 50 + CurPortOffset
1280 Записывает в OutBeaconPort значение OutServerPort + 5
```

<a id="sym-535596"></a>

## UClientUnitTest::StartUnitTestClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1283 · function

```
TWeakPtr<FUnitTestProcess> UClientUnitTest::StartUnitTestClient(FString ConnectIP,bool bMinimized)
```

AST · строки 1283–1309

```
1285 Объявляет — TWeakPtr<FUnitTestProcess> ReturnVal = nullptr;
1287 Объявляет — FString LogMsg = TEXT("Unit test launching a client");
1289 Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
1290 Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
1292 Объявляет — FString ClientParameters = ConstructClientParameters(ConnectIP);
1294 Записывает в ReturnVal значение StartUEUnitTestProcess(ClientParameters, bMinimized)
1296 Если (ReturnVal.IsValid())
1298   Объявляет — auto CurHandle = ReturnVal.Pin();
1301   Записывает в CurHandle->ProcessTag значение FString::Printf(TEXT("UE_Client_%i"), CurHandle->ProcessID)
1302   Записывает в CurHandle->BaseLogType значение ELogType::Client
1303   Записывает в CurHandle->LogPrefix значение TEXT("[CLIENT]")
1304   Записывает в CurHandle->MainLogColor значение COLOR_GREEN
1305   Записывает в CurHandle->SlateLogColor значение FLinearColor(0.f, 1.f, 0.f)
1308 Возвращает ReturnVal
```

<a id="sym-535597"></a>

## UClientUnitTest::ConstructClientParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1311 · function

```
FString UClientUnitTest::ConstructClientParameters(FString ConnectIP)
```

AST · строки 1311–1343

```
1314 Объявляет — FString GameLogDir = FPaths::ProjectLogDir();
1315 Объявляет — FString ClientLogParam;
1317 Если (!UnitLogDir.IsEmpty() && UnitLogDir.StartsWith(GameLogDir))
1319   Записывает в ClientLogParam значение TEXT(" -Log=") + UnitLogDir.Mid(GameLogDir.Len()) + TEXT("UnitTestClient.log")
1321 Иначе
1323   Записывает в ClientLogParam значение TEXT(" -Log=UnitTestClient.log")
1329 Объявляет — FString Parameters = FPaths::GetProjectFilePath() + TEXT(" ") + ConnectIP + BaseClientURL + TEXT(" -game ") + BaseClientParameters + ClientLogParam + TEXT(" -stdout -AllowStdOutLogVerbosity -ddc=noshared -nosplash -unattended") + TEXT(" -CrashForUAT -nosound -UseAutoReporter");
1337 Если (FParse::Param(FCommandLine::Get(), TEXT("ForceLogFlush")))
1339   Обновляет Parameters операцией += с TEXT(" -ForceLogFlush")
1342 Возвращает Parameters
```

<a id="sym-535598"></a>

## UClientUnitTest::PrintUnitTestProcessErrors

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1345 · function

```
void UClientUnitTest::PrintUnitTestProcessErrors(TSharedPtr<FUnitTestProcess> InHandle)
```

AST · строки 1345–1361

```
1348 Если (!(UnitTestFlags & EUnitTestFlags::ExpectServerCrash) && ServerHandle.IsValid() && InHandle == ServerHandle.Pin())
1350   Объявляет — FString LogMsg = TEXT("WARNING: Got server crash, but unit test not marked as expecting a server crash.");
1352   Вызывает STATUS_SET_COLOR(FLinearColor(1.0, 1.0, 0.0))
1354   Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("%s"), *LogMsg)
1355   Вызывает UNIT_STATUS_LOG(ELogType::StatusWarning, TEXT("%s"), *LogMsg)
1357   Вызывает STATUS_RESET_COLOR()
1360 Вызывает Super::PrintUnitTestProcessErrors(InHandle)
```

<a id="sym-535599"></a>

## UClientUnitTest::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1363 · function

```
void UClientUnitTest::UnitTick(float DeltaTime)
```

AST · строки 1363–1448

```
1365 Если (bBlockingServerDelay || bBlockingClientDelay || bBlockingMinClientDelay)
1367   Объявляет — bool bBlockingProcess = IsBlockingProcessPresent();
1369   Если (!bBlockingProcess)
1371     Вызывает ResetTimeout(TEXT("Blocking Process Reset"), true, 60)
1373     Объявляет — auto IsWaitingOnTimeout = [&]() { return NextBlockingTimeout > FPlatformTime::Seconds(); };
1379     Если (bBlockingServerDelay && !IsWaitingOnTimeout())
1381       Вызывает StartUnitTestServer()
1383       Записывает в bBlockingServerDelay значение false
1384       Записывает в NextBlockingTimeout значение FPlatformTime::Seconds() + 10.0
1387     Если (bBlockingClientDelay && !IsWaitingOnTimeout())
1389       Записывает в ClientHandle значение StartUnitTestClient(ServerAddress)
1391       Записывает в bBlockingClientDelay значение false
1392       Записывает в NextBlockingTimeout значение FPlatformTime::Seconds() + 10.0
1395     Если (bBlockingMinClientDelay && !IsWaitingOnTimeout())
1397       Если (!IsTaskBlocking(EUnitTaskFlags::BlockMinClient))
1399         Вызывает ConnectMinimalClient()
1402       Записывает в bBlockingMinClientDelay значение false
1403       Записывает в NextBlockingTimeout значение FPlatformTime::Seconds() + 10.0
1408 Если (MinClient != nullptr)
1410   Если (MinClient->IsTickable())
1412     Вызывает MinClient->UnitTick(DeltaTime)
1416   Если (bDeveloperMode)
1418     Вызывает MinClient->ResetConnTimeout(120.f)
1422 Если (!!(UnitTestFlags & EUnitTestFlags::RequireNUTActor) && !bUnitNUTActorSetup && UnitNUTActor.IsValid() && (!!(UnitTestFlags & EUnitTestFlags::RequireBeacon) || UnitNUTActor->GetOwner() != nullptr))
1425   Записывает в bUnitNUTActorSetup значение true
1427   Если (HasAllRequirements())
1429     Вызывает ResetTimeout(TEXT("ExecuteClientUnitTest (bUnitNUTActorSetup)"))
1430     Вызывает ExecuteClientUnitTest()
1434 Вызывает Super::UnitTick(DeltaTime)
1437 Если (VerificationState == EUnitTestVerification::Unverified && bPendingNetworkFailure)
1439   Объявляет — const TCHAR* LogMsg = TEXT("Handling pending disconnect, marking unit test as needing update.");
1441   Вызывает UNIT_LOG(ELogType::StatusFailure | ELogType::StyleBold, TEXT("%s"), LogMsg)
1442   Вызывает UNIT_STATUS_LOG(ELogType::StatusFailure | ELogType::StatusVerbose | ELogType::StyleBold, TEXT("%s"), LogMsg)
1444   Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
1446   Записывает в bPendingNetworkFailure значение false
```

<a id="sym-535600"></a>

## UClientUnitTest::UnitTick::__anonfb0971630302

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1375 · function

```
UClientUnitTest::UnitTick::__anonfb0971630302()
```

Лямбда AST · строки 1375–1377

```
1374 Захват лямбды — [&]
1376 Возвращает NextBlockingTimeout > FPlatformTime::Seconds()
```

<a id="sym-535601"></a>

## UClientUnitTest::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1450 · function

```
bool UClientUnitTest::IsTickable() const
```

AST · строки 1450–1458

```
1452 Объявляет — bool bReturnVal = Super::IsTickable();
1454 Записывает в bReturnVal значение bReturnVal || bDeveloperMode || bBlockingServerDelay || bBlockingClientDelay || bBlockingMinClientDelay || (MinClient != nullptr && MinClient->IsTickable()) || bPendingNetworkFailure
1457 Возвращает bReturnVal
```

<a id="sym-535602"></a>

## UClientUnitTest::LogComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1460 · function

```
void UClientUnitTest::LogComplete()
```

AST · строки 1460–1489

```
1462 Вызывает Super::LogComplete()
1464 Если (!HasAllRequirements())
1466   Объявляет — EUnitTestFlags UnmetRequirements = EUnitTestFlags::RequirementsMask & UnitTestFlags & ~(GetMetRequirements());
1467   Объявляет — EUnitTestFlags CurRequirement = (EUnitTestFlags)1;
1468   Объявляет — FString UnmetStr;
1470   Цикл с условием — while (UnmetRequirements != EUnitTestFlags::None)
1472     Если (!!(CurRequirement & UnmetRequirements))
1474       Если (UnmetStr != TEXT(""))
1476         Обновляет UnmetStr операцией += с TEXT(", ")
1479       Обновляет UnmetStr операцией += с GetUnitTestFlagName(CurRequirement)
1481       Обновляет UnmetRequirements операцией &= с ~CurRequirement
1484     Записывает в CurRequirement значение (EUnitTestFlags)((uint32)CurRequirement << 1)
1487   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to meet unit test requirements: %s"), *UnmetStr)
```

<a id="sym-535603"></a>

## UClientUnitTest::UnblockEvents

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1491 · function

```
void UClientUnitTest::UnblockEvents(EUnitTaskFlags ReadyEvents)
```

AST · строки 1491–1502

```
1493 Вызывает Super::UnblockEvents(ReadyEvents)
1495 Если (!!(ReadyEvents & EUnitTaskFlags::BlockMinClient))
1497   Если (!bBlockingMinClientDelay)
1499     Вызывает ConnectMinimalClient()
```

<a id="sym-535604"></a>

## UClientUnitTest::IsConnectionLogSource

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ClientUnitTest.cpp, строка 1504 · function

```
bool UClientUnitTest::IsConnectionLogSource(UNetConnection * InConnection)
```

AST · строки 1504–1514

```
1506 Объявляет — bool bReturnVal = Super::IsConnectionLogSource(InConnection);
1508 Если (!bReturnVal && MinClient != nullptr && MinClient->GetConn() == InConnection)
1510   Записывает в bReturnVal значение true
1513 Возвращает bReturnVal
```

<a id="sym-535605"></a>

## FMinClientParms::ValidateParms

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 27 · function

```
void FMinClientParms::ValidateParms()
```

AST · строки 27–41

```
29 Вызывает ValidateMinFlags(MinClientFlags)
35 Вызывает UNIT_ASSERT(!(MinClientFlags & EMinClientFlags::AcceptRPCs) || AllowedClientRPCs.Num() == 0)
37 Ветка препроцессора — #if UE_BUILD_SHIPPING
39   Вызывает UNIT_ASSERT(!!(MinClientFlags & EMinClientFlags::AcceptActors))
```

<a id="sym-535606"></a>

## UMinimalClient::UMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 48 · function

```
UMinimalClient::UMinimalClient(const FObjectInitializer & ObjectInitializor)
```

AST · строки 48–61

```
49 Инициализирует — : Super(ObjectInitializor) , FProtMinClientParms() , FProtMinClientHooks() , FUnitLogRedirect() , bConnected(false) , UnitWorld(nullptr) , UnitNetDriver(nullptr) , UnitConn(nullptr) , PendingNetActorChans() , bSentBunch(false) , InternalNotifyNetworkFailureDelegateHandle()
60 Пустое тело функции.
```

<a id="sym-535607"></a>

## UMinimalClient::Connect

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 63 · function

```
bool UMinimalClient::Connect(FMinClientParms Parms,FMinClientHooks Hooks)
```

AST · строки 63–117

```
65 Объявляет — bool bSuccess = false;
68 Вызывает check(Hooks.ConnectedDel.IsBound())
69 Вызывает check(MinClientFlags == EMinClientFlags::None && !ConnectedDel.IsBound())
71 Вызывает Parms.ValidateParms()
73 Вызывает Parms.CopyParms(*this)
74 Вызывает Hooks.CopyHooks(*this)
76 Если (UnitWorld == nullptr)
79   Записывает в UnitWorld значение NUTNet::CreateUnitTestWorld()
82 Если (UnitWorld != nullptr)
84   Если (ConnectMinimalClient())
86     Если (GEngine != nullptr)
88       Записывает в InternalNotifyNetworkFailureDelegateHandle значение GEngine->OnNetworkFailure().AddUObject(this, &UMinimalClient::InternalNotifyNetworkFailure)
92     Если (!(MinClientFlags & EMinClientFlags::AcceptRPCs) || !!(MinClientFlags & EMinClientFlags::NotifyProcessNetEvent))
94       Вызывает FProcessEventHook::Get().AddRPCHook(UnitWorld, FOnProcessNetEvent::CreateUObject(this, &UMinimalClient::NotifyReceiveRPC))
98     Записывает в bSuccess значение true
100   Иначе
102     Объявляет — FString LogMsg = TEXT("Failed to create minimal client connection");
104     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("%s"), *LogMsg)
105     Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
108 Иначе
110   Объявляет — FString LogMsg = TEXT("Failed to create unit test world");
112   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("%s"), *LogMsg)
113   Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
116 Возвращает bSuccess
```

<a id="sym-535608"></a>

## UMinimalClient::Cleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 119 · function

```
void UMinimalClient::Cleanup()
```

AST · строки 119–151

```
121 Если (UnitConn != nullptr)
123   Вызывает UnitConn->Close()
126 Вызывает DisconnectMinimalClient()
128 Если (UnitNetDriver != nullptr)
130   Записывает в UnitNetDriver->Notify значение nullptr
133 Записывает в UnitNetDriver значение nullptr
134 Записывает в UnitConn значение nullptr
136 Вызывает PendingNetActorChans.Empty()
138 Если (GEngine != nullptr)
140   Вызывает GEngine->OnNetworkFailure().Remove(InternalNotifyNetworkFailureDelegateHandle)
144 Если (UnitWorld != nullptr)
146   Вызывает FProcessEventHook::Get().RemoveRPCHook(UnitWorld)
148   Вызывает NUTNet::MarkUnitTestWorldForCleanup(UnitWorld)
149   Записывает в UnitWorld значение nullptr
```

<a id="sym-535609"></a>

## UMinimalClient::CreateChannelBunchByName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 153 · function

```
FOutBunch * UMinimalClient::CreateChannelBunchByName(const FName & ChName,int32 ChIndex)
```

AST · строки 153–208

```
155 Объявляет — FOutBunch* ReturnVal = nullptr;
156 Объявляет — UChannel* ControlChan = UnitConn != nullptr ? UnitConn->Channels[0] : nullptr;
158 Если (ControlChan != nullptr)
160   Если (ChIndex == INDEX_NONE)
162     Цикл — for (ChIndex=0; ChIndex < UnitConn->Channels.Num(); ChIndex++)
164       Если (UnitConn->Channels[ChIndex] == nullptr)
166         Выходит из ближайшего цикла или switch — break;
170     Вызывает check(UnitConn->Channels[ChIndex] == nullptr)
174   Записывает в UnitConn->QueuedBits значение -(MAX_PACKET_SIZE * 8)
176   Если (ControlChan != nullptr && ControlChan->IsNetReady())
178     Объявляет — int32 BunchSequence = ++UnitConn->OutReliable[ChIndex];
180     Записывает в ReturnVal значение new FOutBunch(ControlChan, false)
182     Записывает в ReturnVal->Next значение nullptr
183     Записывает в ReturnVal->Time значение 0.0
184     Записывает в ReturnVal->ReceivedAck значение false
185     Записывает в ReturnVal->PacketId значение 0
186     Записывает в ReturnVal->Channel значение nullptr
187     Записывает в ReturnVal->ChIndex значение ChIndex
188     Записывает в ReturnVal->ChName значение ChName
189     Записывает в ReturnVal->bReliable значение 1
190     Записывает в ReturnVal->ChSequence значение BunchSequence
193     Если (UnitConn->Channels[ChIndex] == nullptr)
195       Записывает в ReturnVal->bOpen значение 1
197     Иначе
197       Если (UnitConn->Channels[ChIndex]->OpenPacketId.First == INDEX_NONE)
199         Записывает в ReturnVal->bOpen значение 1
201         Записывает в UnitConn->Channels[ChIndex]->OpenPacketId.First значение BunchSequence
202         Записывает в UnitConn->Channels[ChIndex]->OpenPacketId.Last значение BunchSequence
207 Возвращает ReturnVal
```

<a id="sym-535610"></a>

## UMinimalClient::DiscardChannelBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 210 · function

```
void UMinimalClient::DiscardChannelBunch(FOutBunch * Bunch)
```

AST · строки 210–216

```
212 Если (UnitConn != nullptr && Bunch != nullptr)
214   Операция — --UnitConn->OutReliable[Bunch->ChIndex]
```

<a id="sym-535611"></a>

## UMinimalClient::SendControlBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 219 · function

```
bool UMinimalClient::SendControlBunch(FOutBunch * ControlChanBunch)
```

AST · строки 219–231

```
221 Объявляет — bool bSuccess = false;
223 Если (ControlChanBunch != nullptr && UnitConn != nullptr)
225   Вызывает check(ControlChanBunch->ChIndex == 0)
227   Записывает в bSuccess значение SendRawBunch(*ControlChanBunch)
227   Операция — ;
230 Возвращает bSuccess
```

<a id="sym-535612"></a>

## UMinimalClient::SendRawBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 233 · function

```
bool UMinimalClient::SendRawBunch(FOutBunch & Bunch,bool bAllowPartial)
```

AST с фрагментами · строки 233–352

```
235 Объявляет — bool bSuccess = false;
237 Если (UnitConn != nullptr)
239   Объявляет — TArray<FOutBunch*> SendBunches;
240   Объявляет — const int32 MAX_SINGLE_BUNCH_SIZE_BITS = UnitConn->GetMaxSingleBunchSizeBits();
241   Объявляет — int64 BunchNumBits = Bunch.GetNumBits();
243   Если (bAllowPartial && BunchNumBits > MAX_SINGLE_BUNCH_SIZE_BITS)
245     Объявляет — const int32 MAX_SINGLE_BUNCH_SIZE_BYTES = MAX_SINGLE_BUNCH_SIZE_BITS / 8;
246     Объявляет — const int32 MAX_PARTIAL_BUNCH_SIZE_BITS = MAX_SINGLE_BUNCH_SIZE_BYTES * 8;
247     Объявляет — int64 NumSerializedBits = 0;
250     Вызывает DiscardChannelBunch(&Bunch)
252     Цикл с условием — while (NumSerializedBits < BunchNumBits)
254       Объявляет — FOutBunch* NewBunch = CreateChannelBunchByName(Bunch.ChName, Bunch.ChIndex);
255       Объявляет — int64 NewNumBits = FMath::Min(BunchNumBits - NumSerializedBits, MAX_PARTIAL_BUNCH_SIZE_BITS);
257       Вызывает NewBunch->SerializeBits(Bunch.GetData() + (NumSerializedBits >> 3), NewNumBits)
258       Обновляет NumSerializedBits операцией += с NewNumBits
261       Записывает в NewBunch->bReliable значение Bunch.bReliable
262       Записывает в NewBunch->bOpen значение Bunch.bOpen
263       Записывает в NewBunch->bClose значение Bunch.bClose
264       Записывает в NewBunch->CloseReason значение Bunch.CloseReason
265       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewBunch->bIsReplicationPaused = Bunch.bIsReplicationPaused;
267       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NewBunch->ChIndex = Bunch.ChIndex;
269       Записывает в NewBunch->ChName значение Bunch.ChName
271       Если (!NewBunch->bHasPackageMapExports)
273         Обновляет NewBunch->bHasMustBeMappedGUIDs операцией |= с Bunch.bHasMustBeMappedGUIDs
276       Записывает в NewBunch->bPartial значение 1
277       Записывает в NewBunch->bPartialInitial значение SendBunches.Num() == 0
278       Записывает в NewBunch->bPartialFinal значение NumSerializedBits >= BunchNumBits
279       Обновляет NewBunch->bOpen операцией &= с SendBunches.Num() == 0
280       Записывает в NewBunch->bClose значение Bunch.bClose && NumSerializedBits >= BunchNumBits
283       Вызывает SendBunches.Add(NewBunch)
284       Вызывает NewBunch->SetDebugString(FString::Printf(TEXT("Partial[%d]: %s"), SendBunches.Num(), *Bunch.GetDebugString()))
287     Вызывает UNIT_LOG(, TEXT("SendRawBunch: Split oversized bunch (%lli bits) into '%i' partial packets."), BunchNumBits, SendBunches.Num())
290   Иначе
292     Вызывает SendBunches.Add(&Bunch)
295   Объявляет — FOutBunch* FirstBunch = SendBunches[0];
296   Объявляет — int32 ChIdx = FirstBunch->ChIndex;
297   Объявляет — bool bAddToOutRec = FirstBunch->bReliable && UnitConn->Channels[ChIdx] != nullptr;
299   Цикл — for (int32 BunchIdx = 0; BunchIdx < SendBunches.Num(); BunchIdx++)
301     Объявляет — FOutBunch* CurBunch = SendBunches[BunchIdx];
303     Вызывает UnitConn->SendRawBunch(*CurBunch, SendBunches.Num() == 1)
305     Если (BunchIdx > 0 && bAddToOutRec)
307       Записывает в SendBunches[BunchIdx-1]->Next значение CurBunch
310     Записывает в bSuccess значение true
315   Если (bAddToOutRec)
317     Объявляет — UChannel* CurChan = UnitConn->Channels[ChIdx];
318     Объявляет — FOutBunch*& OutRec = CurChan->OutRec;
320     Если (OutRec == nullptr)
322       Записывает в OutRec значение FirstBunch
324     Иначе
326       Цикл — for (FOutBunch* CurOut=OutRec; CurOut!=nullptr; CurOut=CurOut->Next)
328         Если (CurOut->Next == nullptr)
330           Записывает в CurOut->Next значение FirstBunch
331           Выходит из ближайшего цикла или switch — break;
336     Обновляет CurChan->NumOutRec операцией += с SendBunches.Num()
339   Ветка препроцессора — #if 1
340     Операция — else { check(false); }
351 Возвращает bSuccess
```

<a id="sym-535613"></a>

## UMinimalClient::SendRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 354 · function

```
bool UMinimalClient::SendRPCChecked(UObject * Target,const TCHAR * FunctionName,void * Parms,int16 ParmsSize,int16 ParmsSizeCorrection)
```

AST · строки 354–403

```
357 Объявляет — bool bSuccess = false;
358 Объявляет — UFunction* TargetFunc = Target->FindFunction(FName(FunctionName));
360 Вызывает PreSendRPC()
362 Если (TargetFunc != nullptr)
364   Объявляет — FString FuncParms = NUTUtilRefl::FunctionParmsToString(TargetFunc, Parms);
366   Если (TargetFunc->ParmsSize == ParmsSize + ParmsSizeCorrection)
368     Вызывает Target->ProcessEvent(TargetFunc, Parms)
371     Ветка препроцессора — #if 0
372       Если (UnitConn != nullptr)
374         Если (UnitConn->IsNetReady())
376           Вызывает Target->ProcessEvent(TargetFunc, Parms)
378         Иначе
380           Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to send RPC '%s', network saturated (QueuedBits: %i, SendBuffer.Num: %i)."), FunctionName, UnitConn->QueuedBits, UnitConn->SendBuffer.GetNumBits())
383           Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("     '%s' parameters: %s"), FunctionName, *FuncParms)
388   Иначе
390     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to send RPC '%s', mismatched parameters: '%i' vs '%i' (%i - %i)."), FunctionName, TargetFunc->ParmsSize, ParmsSize + ParmsSizeCorrection, ParmsSize, -ParmsSizeCorrection)
392     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("     '%s' parameters: %s"), FunctionName, *FuncParms)
395 Иначе
397   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to send RPC, could not find RPC: %s"), FunctionName)
400 Записывает в bSuccess значение PostSendRPC(FunctionName, Target)
402 Возвращает bSuccess
```

<a id="sym-535614"></a>

## UMinimalClient::SendRPCChecked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 405 · function

```
bool UMinimalClient::SendRPCChecked(UObject * Target,FFuncReflection & FuncRefl)
```

AST · строки 405–419

```
407 Объявляет — bool bSuccess = false;
409 Если (FuncRefl.IsValid())
411   Записывает в bSuccess значение SendRPCChecked(Target, *FuncRefl.Function->GetName(), FuncRefl.GetParms(), FuncRefl.Function->ParmsSize)
413 Иначе
415   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to send RPC '%s', function reflection failed."), FuncRefl.FunctionName)
418 Возвращает bSuccess
```

<a id="sym-535615"></a>

## UMinimalClient::PreSendRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 421 · function

```
void UMinimalClient::PreSendRPC()
```

AST · строки 421–436

```
424 Вызывает check(RPCFailureDel.IsBound())
427 Вызывает check(!!(MinClientFlags & EMinClientFlags::SendRPCs))
430 Если (UnitConn != nullptr)
432   Вызывает UnitConn->FlushNet()
435 Записывает в bSentBunch значение false
```

<a id="sym-535616"></a>

## UMinimalClient::PostSendRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 438 · function

```
bool UMinimalClient::PostSendRPC(FString RPCName,UObject * Target)
```

AST · строки 438–562

```
440 Объявляет — bool bSuccess = false;
441 Объявляет — UActorComponent* TargetComponent = Cast<UActorComponent>(Target);
442 Объявляет — AActor* TargetActor = (TargetComponent != nullptr ? TargetComponent->GetOwner() : Cast<AActor>(Target));
443 Объявляет — UChannel* TargetChan = nullptr;
445 Если (UnitConn != nullptr)
447   Записывает в TargetChan значение UnitConn->FindActorChannelRef(TargetActor)
449   Вызывает UnitConn->FlushNet()
452   Если (TargetChan != nullptr)
454     Записывает в TargetChan->NumOutRec значение 0
459 Если (!bSentBunch)
461   Объявляет — FString LogMsg = FString::Printf(TEXT("Failed to send RPC '%s', unit test needs update."), *RPCName);
465   Если (TargetActor != nullptr)
467     Объявляет — FString LogAppend = TEXT("");
468     Объявляет — UWorld* TargetWorld = TargetActor->GetWorld();
470     Если (IsGarbageCollecting())
472       Обновляет LogAppend операцией += с TEXT(", IsGarbageCollecting() returned TRUE")
475     Если (TargetWorld == nullptr)
477       Обновляет LogAppend операцией += с TEXT(", TargetWorld == nullptr")
479     Иначе
479       Если (!TargetWorld->AreActorsInitialized() && !GAllowActorScriptExecutionInEditor)
481         Обновляет LogAppend операцией += с TEXT(", AreActorsInitialized() returned FALSE")
484     Если (!IsValid(TargetActor))
486       Обновляет LogAppend операцией += с TEXT(", IsValid() returned FALSE")
489     Объявляет — UFunction* TargetFunc = RPCName.StartsWith(TEXT("UnitTestServer_")) ? TargetActor->FindFunction(FName(TEXT("ServerExecute"))) : TargetActor->FindFunction(FName(*RPCName));
493     Если (TargetFunc == nullptr)
495       Обновляет LogAppend операцией += с TEXT(", TargetFunc == nullptr")
497     Иначе
499       Объявляет — int32 Callspace = TargetActor->GetFunctionCallspace(TargetFunc, nullptr);
501       Если (!(Callspace & FunctionCallspace::Remote))
503         Обновляет LogAppend операцией += с FString::Printf(TEXT(", GetFunctionCallspace() returned non-remote, value: %i (%s)"), Callspace, FunctionCallspace::ToString((FunctionCallspace::Type)Callspace))
508     Если (TargetActor->GetNetDriver() == nullptr)
510       Объявляет — FName TargetNetDriver = TargetActor->GetNetDriverName();
512       Обновляет LogAppend операцией += с FString::Printf(TEXT(", GetNetDriver() returned nullptr - NetDriverName: %s"), *TargetNetDriver.ToString())
515       Если (TargetNetDriver == NAME_GameNetDriver && TargetWorld != nullptr && TargetWorld->GetNetDriver() == nullptr)
517         Обновляет LogAppend операцией += с FString::Printf(TEXT(", TargetWorld->GetNetDriver() returned nullptr - World: %s"), *TargetWorld->GetFullName())
522     Объявляет — UNetConnection* TargetConn = TargetActor->GetNetConnection();
524     Если (TargetConn == nullptr)
526       Обновляет LogAppend операцией += с TEXT(", GetNetConnection() returned nullptr")
528     Иначе
528       Если (!TargetConn->IsNetReady())
530         Обновляет LogAppend операцией += с TEXT(", IsNetReady() returned FALSE (NOTE: This should not block reliable packets!)")
533     Если (TargetChan == nullptr)
535       Обновляет LogAppend операцией += с TEXT(", TargetChan == nullptr")
537     Иначе
537       Если (TargetChan->OpenPacketId.First == INDEX_NONE)
539         Обновляет LogAppend операцией += с TEXT(", Channel not open")
543     Если (LogAppend.Len() > 0)
545       Обновляет LogMsg операцией += с FString::Printf(TEXT(" (%s)"), *LogAppend.Mid(2))
549   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("%s"), *LogMsg)
550   Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
552   Вызывает RPCFailureDel.Execute()
554   Записывает в bSuccess значение false
556 Иначе
558   Записывает в bSuccess значение true
561 Возвращает bSuccess
```

<a id="sym-535617"></a>

## UMinimalClient::ResetConnTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 564 · function

```
void UMinimalClient::ResetConnTimeout(float Duration)
```

AST · строки 564–577

```
566 Объявляет — UNetDriver* UnitDriver = (UnitConn != nullptr ? ToRawPtr(UnitConn->Driver) : nullptr);
568 Если (UnitDriver != nullptr && UnitConn->GetConnectionState() != USOCK_Closed)
573   Объявляет — const double NewLastReceiveTime = UnitDriver->GetElapsedTime() + Duration;
575   Записывает в UnitConn->LastReceiveTime значение FMath::Max(NewLastReceiveTime, UnitConn->LastReceiveTime)
```

<a id="sym-535618"></a>

## UMinimalClient::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 579 · function

```
void UMinimalClient::UnitTick(float DeltaTimm)
```

AST · строки 579–594

```
581 Если (!!(MinClientFlags & EMinClientFlags::NotifyNetActors) && PendingNetActorChans.Num() > 0 && UnitConn != nullptr)
583   Цикл — for (int32 i=PendingNetActorChans.Num()-1; i>=0; i--)
585     Объявляет — UActorChannel* CurChan = Cast<UActorChannel>(UnitConn->Channels[PendingNetActorChans[i]]);
587     Если (CurChan != nullptr && CurChan->Actor != nullptr)
589       Вызывает NetActorDel.ExecuteIfBound(CurChan, CurChan->Actor)
590       Вызывает PendingNetActorChans.RemoveAt(i)
```

<a id="sym-535619"></a>

## UMinimalClient::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 596 · function

```
bool UMinimalClient::IsTickable() const
```

AST · строки 596–599

```
598 Возвращает (!!(MinClientFlags & EMinClientFlags::NotifyNetActors) && PendingNetActorChans.Num() > 0)
```

<a id="sym-535620"></a>

## UMinimalClient::ConnectMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 601 · function

```
bool UMinimalClient::ConnectMinimalClient()
```

AST · строки 601–722

```
603 Объявляет — bool bSuccess = false;
605 Вызывает check(UnitWorld != nullptr)
607 Вызывает CreateNetDriver()
609 Если (UnitNetDriver != nullptr)
612   Записывает в UnitNetDriver->ChannelDefinitionMap[NAME_Control].ChannelClass значение UUnitTestChannel::StaticClass()
613   Записывает в UnitNetDriver->ChannelDefinitionMap[NAME_Actor].ChannelClass значение UUnitTestActorChannel::StaticClass()
617   Записывает в UnitNetDriver->InitialConnectTimeout значение FMath::Max(UnitNetDriver->InitialConnectTimeout, (float)Timeout)
618   Записывает в UnitNetDriver->ConnectionTimeout значение FMath::Max(UnitNetDriver->ConnectionTimeout, (float)Timeout)
620   Ветка препроцессора — #if !UE_BUILD_SHIPPING
621     Если (!(MinClientFlags & EMinClientFlags::SendRPCs) || !!(MinClientFlags & EMinClientFlags::DumpSendRPC))
623       Вызывает UnitNetDriver->SendRPCDel.BindUObject(this, &UMinimalClient::NotifySendRPC)
626     Если (!EnumHasAnyFlags(MinClientFlags, EMinClientFlags::AcceptRepNotifies))
628       Вызывает UnitNetDriver->SkipRepNotifiesDel.BindLambda( []() { return true; })
636   Объявляет — bool bBeaconConnect = !!(MinClientFlags & EMinClientFlags::BeaconConnect);
637   Объявляет — FString ConnectAddress = (bBeaconConnect ? BeaconAddress : ServerAddress) + URLOptions;
638   Объявляет — FURL DefaultURL;
639   Объявляет — FURL TravelURL(&DefaultURL, *ConnectAddress, TRAVEL_Absolute);
640   Объявляет — FString ConnectionError;
641   Объявляет — UClass* NetConnClass = UnitNetDriver->NetConnectionClass;
642   Объявляет — UNetConnection* DefConn = NetConnClass != nullptr ? Cast<UNetConnection>(NetConnClass->GetDefaultObject()) : nullptr;
644   Записывает в bSuccess значение DefConn != nullptr
646   Если (bSuccess)
649     Объявляет — TSubclassOf<UPackageMap> OldClass = DefConn->PackageMapClass;
650     Объявляет — FProperty* OldPostConstructLink = NetConnClass->PostConstructLink;
651     Объявляет — FProperty* PackageMapProp = FindFieldChecked<FProperty>(NetConnClass, TEXT("PackageMapClass"));
654     Вызывает check(PackageMapProp != nullptr && PackageMapProp->PostConstructLinkNext == nullptr)
656     Записывает в PackageMapProp->PostConstructLinkNext значение NetConnClass->PostConstructLink
657     Записывает в NetConnClass->PostConstructLink значение PackageMapProp
658     Записывает в DefConn->PackageMapClass значение UUnitTestPackageMap::StaticClass()
660     Записывает в bSuccess значение UnitNetDriver->InitConnect(this, TravelURL, ConnectionError)
662     Записывает в DefConn->PackageMapClass значение OldClass
663     Записывает в NetConnClass->PostConstructLink значение OldPostConstructLink
664     Записывает в PackageMapProp->PostConstructLinkNext значение nullptr
666   Иначе
668     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to replace PackageMapClass, minimal client connection failed."))
671   Если (bSuccess)
673     Записывает в UnitConn значение UnitNetDriver->ServerConnection
675     Вызывает check(UnitConn != nullptr)
676     Вызывает check(UnitConn->PackageMapClass == UUnitTestPackageMap::StaticClass())
678     Объявляет — UUnitTestPackageMap* PackageMap = CastChecked<UUnitTestPackageMap>(UnitConn->PackageMap);
680     Записывает в PackageMap->MinClient значение this
682     Объявляет — FString LogMsg = FString::Printf(TEXT("Successfully created minimal client connection to IP '%s'"), *ConnectAddress);
684     Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
685     Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
688     Ветка препроцессора — #if !UE_BUILD_SHIPPING
689       Записывает в UnitConn->ReceivedRawPacketDel значение FOnReceivedRawPacket::CreateUObject(this, &UMinimalClient::NotifyReceivedRawPacket)
690       Записывает в UnitConn->LowLevelSendDel значение FOnLowLevelSend::CreateUObject(this, &UMinimalClient::NotifySocketSend)
694     Записывает в UnitConn->QueuedBits значение -(MAX_PACKET_SIZE * 8)
696     Объявляет — UUnitTestChannel* UnitControlChan = CastChecked<UUnitTestChannel>(UnitConn->Channels[0]);
698     Записывает в UnitControlChan->MinClient значение this
700     Если (UnitConn->Handler.IsValid())
702       Вызывает UnitConn->Handler->BeginHandshaking( FPacketHandlerHandshakeComplete::CreateUObject(this, &UMinimalClient::SendInitialJoin))
705     Иначе
707       Вызывает SendInitialJoin()
710   Иначе
712     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to kickoff connect to IP '%s', error: %s"), *ConnectAddress, *ConnectionError)
716 Иначе
718   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to create an instance of the unit test net driver"))
721 Возвращает bSuccess
```

<a id="sym-535621"></a>

## UMinimalClient::ConnectMinimalClient::__anon69e839ca0102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 630 · function

```
UMinimalClient::ConnectMinimalClient::__anon69e839ca0102()
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — []
631 Возвращает true
```

<a id="sym-535622"></a>

## UMinimalClient::CreateNetDriver

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 724 · function

```
void UMinimalClient::CreateNetDriver()
```

AST с фрагментами · строки 724–810

```
726 Вызывает check(UnitNetDriver == nullptr)
728 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
730 Если (GameEngine != nullptr && UnitWorld != nullptr)
732   Объявляет — int32& UnitTestNetDriverCount = UNUTGlobals::Get().UnitTestNetDriverCount;
735   Объявляет — bool bFoundDef = false;
736   Объявляет — FString DriverClassName = (NetDriverClass.Len() > 0 ? *NetDriverClass : TEXT("/Script/OnlineSubsystemUtils.IpNetDriver"));
737   Объявляет — int32 ClassLoc = DriverClassName.Find(TEXT("."));
738   Объявляет — FName UnitDefName = *(FString(TEXT("UnitTestNetDriver_")) + DriverClassName.Mid(ClassLoc+1));
740   Цикл — for (int32 i=0; i<GameEngine->NetDriverDefinitions.Num(); i++)
742     Если (GameEngine->NetDriverDefinitions[i].DefName == UnitDefName)
744       Записывает в bFoundDef значение true
745       Выходит из ближайшего цикла или switch — break;
749   Если (!bFoundDef)
751     Объявляет — FNetDriverDefinition NewDriverEntry;
753     Записывает в NewDriverEntry.DefName значение UnitDefName
754     Записывает в NewDriverEntry.DriverClassName значение (NetDriverClass.Len() > 0 ? *NetDriverClass : TEXT("/Script/OnlineSubsystemUtils.IpNetDriver"))
758     Записывает в NewDriverEntry.DriverClassNameFallback значение NewDriverEntry.DriverClassName
760     Вызывает GameEngine->NetDriverDefinitions.Add(NewDriverEntry)
764   Объявляет — FName NewDriverName = *FString::Printf(TEXT("UnitTestNetDriver_%i"), UnitTestNetDriverCount++);
767   Если (GameEngine->CreateNamedNetDriver(UnitWorld, NewDriverName, UnitDefName))
769     Записывает в UnitNetDriver значение GameEngine->FindNamedNetDriver(UnitWorld, NewDriverName)
773   Если (UnitNetDriver != nullptr)
775     Вызывает UnitNetDriver->SetWorld(UnitWorld)
776     Вызывает UnitWorld->SetNetDriver(UnitNetDriver)
778     Вызывает UnitNetDriver->InitConnectionClass()
781     Объявляет — FLevelCollection* Collection = (FLevelCollection*)UnitWorld->GetActiveLevelCollection();
784     Если (Collection != nullptr)
786       Вызывает Collection->SetNetDriver(UnitNetDriver)
788     Иначе
790       Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("CreateNetDriver: No LevelCollection found for created world, may block replication."))
794     Вызывает UNIT_LOG(, TEXT("CreateNetDriver: Created named net driver: %s, NetDriverName: %s, for World: %s"), *UnitNetDriver->GetFullName(), *UnitNetDriver->NetDriverName.ToString(), *UnitWorld->GetFullName())
797   Иначе
799     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("CreateNetDriver: CreateNamedNetDriver failed"))
802 Иначе
802   Если (GameEngine == nullptr)
804     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("CreateNetDriver: GameEngine is nullptr"))
806   Иначе
808     Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("CreateNetDriver: UnitWorld is nullptr"))
```

<a id="sym-535623"></a>

## UMinimalClient::SendInitialJoin

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 812 · function

```
void UMinimalClient::SendInitialJoin()
```

AST · строки 812–904

```
815 Если (UnitConn != nullptr)
817   Вызывает UnitConn->FlushNet()
820 Объявляет — FOutBunch* ControlChanBunch = CreateChannelBunchByName(NAME_Control, 0);
822 Если (ControlChanBunch != nullptr)
825   Объявляет — uint8 IsLittleEndian = uint8(PLATFORM_LITTLE_ENDIAN);
828   Объявляет — uint8 MessageType = NMT_Hello;
831   Вызывает ControlChanBunch->SetAllowResize(true)
833   Операция — *ControlChanBunch << MessageType
834   Операция — *ControlChanBunch << IsLittleEndian
836   Объявляет — uint32 LocalNetworkVersion = FNetworkVersion::GetLocalNetworkVersion();
837   Операция — *ControlChanBunch << LocalNetworkVersion
839   Объявляет — FString EncryptionToken = TEXT("");
841   Операция — *ControlChanBunch << EncryptionToken
843   Объявляет — EEngineNetworkRuntimeFeatures LocalNetworkFeatures = EEngineNetworkRuntimeFeatures::None;
844   Если (UNetDriver* NetDriver = UnitNetDriver.Get())
846     Записывает в LocalNetworkFeatures значение NetDriver->GetNetworkRuntimeFeatures()
848   Операция — *ControlChanBunch << LocalNetworkFeatures
850   Объявляет — bool bSkipControlJoin = !!(MinClientFlags & EMinClientFlags::SkipControlJoin);
851   Объявляет — bool bBeaconConnect = !!(MinClientFlags & EMinClientFlags::BeaconConnect);
853   Если (bBeaconConnect)
855     Если (!bSkipControlJoin)
857       Записывает в MessageType значение NMT_BeaconJoin
858       Операция — *ControlChanBunch << MessageType
859       Операция — *ControlChanBunch << BeaconType
861       Объявляет — uint8 EncType = 0;
863       Операция — *ControlChanBunch << EncType
864       Операция — *ControlChanBunch << JoinUID
868       Записывает в MessageType значение NMT_BeaconNetGUIDAck
869       Операция — *ControlChanBunch << MessageType
870       Операция — *ControlChanBunch << BeaconType
873   Иначе
876     Вызывает WriteControlLogin(ControlChanBunch)
879     Если (!bSkipControlJoin)
881       Записывает в MessageType значение NMT_Join
882       Операция — *ControlChanBunch << MessageType
886   Вызывает SendRawBunch(*ControlChanBunch, true)
889   Если (UnitConn != nullptr)
891     Вызывает UnitConn->FlushNet()
896   Записывает в bConnected значение true
898   Вызывает ConnectedDel.ExecuteIfBound()
900 Иначе
902   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to kickoff connection, could not create control channel bunch."))
```

<a id="sym-535624"></a>

## UMinimalClient::WriteControlLogin

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 906 · function

```
void UMinimalClient::WriteControlLogin(FOutBunch * ControlChanBunch)
```

AST с фрагментами · строки 906–928

```
908 Объявляет — uint8 MessageType = NMT_Login;
909 Объявляет — FString BlankStr = TEXT("");
910 Объявляет — FString OnlinePlatformName = TEXT("Dud");
911 Объявляет — uint8 EncType = 0;
917 Объявляет — FString ConnectURL = UUnitTest::UnitEnv->GetDefaultClientConnectURL() + URLOptions;
919 Вызывает UNIT_LOG(, TEXT("Sending NMT_Login with parameters: ClientResponse: %s, ConnectURL: %s, UID: %s, OnlinePlatformName: %s"), *BlankStr, *ConnectURL, *JoinUID, *OnlinePlatformName)
922 Операция — *ControlChanBunch << MessageType
923 Операция — *ControlChanBunch << BlankStr
924 Операция — *ControlChanBunch << ConnectURL
925 Операция — *ControlChanBunch << EncType
926 Операция — *ControlChanBunch << JoinUID
927 Операция — *ControlChanBunch << OnlinePlatformName
```

<a id="sym-535625"></a>

## UMinimalClient::DisconnectMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 930 · function

```
void UMinimalClient::DisconnectMinimalClient()
```

AST · строки 930–936

```
932 Если (UnitWorld != nullptr && UnitNetDriver != nullptr)
934   Вызывает GEngine->DestroyNamedNetDriver(UnitWorld, UnitNetDriver->NetDriverName)
```

<a id="sym-535626"></a>

## UMinimalClient::NotifySocketSend

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 938 · function

```
void UMinimalClient::NotifySocketSend(void * Data,int32 Count,bool & bBlockSend)
```

AST · строки 938–954

```
940 Если (!!(MinClientFlags & EMinClientFlags::DumpSendRaw))
942   Вызывает UNIT_LOG(ELogType::StatusDebug, TEXT("NotifySocketSend: Packet dump:"))
944   Вызывает UNIT_LOG_BEGIN(this, ELogType::StatusDebug | ELogType::StyleMonospace)
945   Вызывает NUTDebug::LogHexDump((const uint8*)Data, Count, true, true)
946   Вызывает UNIT_LOG_END()
949 Ветка препроцессора — #if !UE_BUILD_SHIPPING
950   Вызывает LowLevelSendDel.ExecuteIfBound(Data, Count, bBlockSend)
953 Записывает в bSentBunch значение !bBlockSend
```

<a id="sym-535627"></a>

## UMinimalClient::NotifyReceivedRawPacket

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 956 · function

```
void UMinimalClient::NotifyReceivedRawPacket(void * Data,int32 Count,bool & bBlockReceive)
```

AST · строки 956–997

```
958 Ветка препроцессора — #if !UE_BUILD_SHIPPING
960   Если (UnitConn != nullptr)
962     Записывает в GActiveReceiveUnitConnection значение UnitConn
964     Вызывает ReceivedRawPacketDel.ExecuteIfBound(Data, Count)
966     Если (!!(MinClientFlags & EMinClientFlags::DumpReceivedRaw))
968       Вызывает UNIT_LOG(ELogType::StatusDebug, TEXT("NotifyReceivedRawPacket: Packet dump:"))
970       Вызывает UNIT_LOG_BEGIN(this, ELogType::StatusDebug | ELogType::StyleMonospace)
971       Вызывает NUTDebug::LogHexDump((const uint8*)Data, Count, true, true)
972       Вызывает UNIT_LOG_END()
978     Объявляет — FOnReceivedRawPacket TempDel = UnitConn->ReceivedRawPacketDel;
980     Вызывает UnitConn->ReceivedRawPacketDel.Unbind()
982     Вызывает UnitConn->UNetConnection::ReceivedRawPacket(Data, Count)
985     Если (UnitConn != nullptr)
987       Записывает в UnitConn->ReceivedRawPacketDel значение TempDel
991     Записывает в GActiveReceiveUnitConnection значение nullptr
994     Записывает в bBlockReceive значение true
```

<a id="sym-535628"></a>

## UMinimalClient::NotifyReceiveRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 999 · function

```
void UMinimalClient::NotifyReceiveRPC(AActor * Actor,UFunction * Function,void * Parameters,bool & bBlockRPC)
```

AST с фрагментами · строки 999–1045

```
1001 Вызывает UNIT_EVENT_BEGIN(this)
1004 Если (!(MinClientFlags & EMinClientFlags::AcceptRPCs))
1006   Записывает в bBlockRPC значение true
1010 Вызывает ReceiveRPCDel.ExecuteIfBound(Actor, Function, Parameters, bBlockRPC)
1012 Объявляет — FString FuncName = Function->GetName();
1014 Если (bBlockRPC && AllowedClientRPCs.Contains(FuncName))
1016   Записывает в bBlockRPC значение false
1019 Если (bBlockRPC)
1021   Объявляет — FString FuncParms = NUTUtilRefl::FunctionParmsToString(Function, Parameters);
1023   Вызывает UNIT_LOG(, TEXT("Blocking receive RPC '%s' for actor '%s'"), *FuncName, *Actor->GetFullName())
1025   Если (FuncParms.Len() > 0)
1027     Вызывает UNIT_LOG(, TEXT("     '%s' parameters: %s"), *FuncName, *FuncParms)
1032 Если (!!(MinClientFlags & EMinClientFlags::DumpReceivedRPC) && !bBlockRPC)
1034   Объявляет — FString FuncParms = NUTUtilRefl::FunctionParmsToString(Function, Parameters);
1036   Вызывает UNIT_LOG(ELogType::StatusDebug, TEXT("Received RPC '%s' for actor '%s'"), *FuncName, *Actor->GetFullName())
1038   Если (FuncParms.Len() > 0)
1040     Вызывает UNIT_LOG(, TEXT("     '%s' parameters: %s"), *FuncName, *FuncParms)
1044 Операция — UNIT_EVENT_END
```

<a id="sym-535629"></a>

## UMinimalClient::NotifySendRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 1047 · function

```
void UMinimalClient::NotifySendRPC(AActor * Actor,UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack,UObject * SubObject,bool & bBlockSendRPC)
```

AST с фрагментами · строки 1047–1073

```
1050 Записывает в bBlockSendRPC значение !(MinClientFlags & EMinClientFlags::SendRPCs)
1052 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1054   Вызывает SendRPCDel.ExecuteIfBound(Actor, Function, Parameters, OutParms, Stack, SubObject, bBlockSendRPC)
1057 Если (!bBlockSendRPC)
1059   Если (!!(MinClientFlags & EMinClientFlags::DumpSendRPC))
1061     Вызывает UNIT_LOG(ELogType::StatusDebug, TEXT("Send RPC '%s' for actor '%s' (SubObject '%s')"), *Function->GetName(), *Actor->GetFullName(), (SubObject != NULL ? *SubObject->GetFullName() : TEXT("nullptr")))
1065 Иначе
1067   Если (!(MinClientFlags & EMinClientFlags::SendRPCs))
1069     Вызывает UNIT_LOG(, TEXT("Blocking send RPC '%s' in actor '%s' (SubObject '%s')"), *Function->GetName(), *Actor->GetFullName(), (SubObject != NULL ? *SubObject->GetFullName() : TEXT("nullptr")))
```

<a id="sym-535630"></a>

## UMinimalClient::InternalNotifyNetworkFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 1075 · function

```
void UMinimalClient::InternalNotifyNetworkFailure(UWorld * InWorld,UNetDriver * InNetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

AST · строки 1075–1086

```
1078 Если (InNetDriver == (UNetDriver*)UnitNetDriver)
1080   Вызывает UNIT_EVENT_BEGIN(this)
1082   Вызывает NetworkFailureDel.ExecuteIfBound(FailureType, ErrorString)
1084   Операция — UNIT_EVENT_END
```

<a id="sym-535631"></a>

## UMinimalClient::NotifyAcceptingChannel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/MinimalClient.cpp, строка 1088 · function

```
bool UMinimalClient::NotifyAcceptingChannel(UChannel * Channel)
```

AST · строки 1088–1110

```
1090 Объявляет — bool bAccepted = false;
1092 Если (Channel->ChName == NAME_Actor)
1094   Объявляет — UUnitTestActorChannel* ActorChan = Cast<UUnitTestActorChannel>(Channel);
1096   Если (ActorChan != nullptr)
1098     Записывает в ActorChan->MinClient значение this
1101   Записывает в bAccepted значение !!(MinClientFlags & EMinClientFlags::AcceptActors)
1103   Если (bAccepted && !!(MinClientFlags & EMinClientFlags::NotifyNetActors))
1105     Вызывает PendingNetActorChans.Add(Channel->ChIndex)
1109 Возвращает bAccepted
```

<a id="sym-535632"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 25 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(NUTControl)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-535633"></a>

## ANUTActor::ANUTActor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 28 · function

```
ANUTActor::ANUTActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–40

```
29 Инициализирует — : Super(ObjectInitializer) , BeaconDriverName(NAME_None) , LastAliveTime(0.f) , bMonitorForBeacon(false)
34 Записывает в PrimaryActorTick.bCanEverTick значение true
36 Записывает в bReplicates значение true
37 Записывает в bAlwaysRelevant значение true
38 Вызывает SetReplicatingMovement(false)
39 Вызывает SetNetUpdateFrequency(1)
```

<a id="sym-535634"></a>

## ANUTActor::PostActorCreated

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 42 · function

```
void ANUTActor::PostActorCreated()
```

AST · строки 42–58

```
44 Вызывает Super::PostActorCreated()
47 Объявляет — UWorld* CurWorld = GetWorld();
49 Если (CurWorld != NULL)
51   Вызывает HookNetDriver(NUTUtil::GetActiveNetDriver(CurWorld))
54 Если (FParse::Param(FCommandLine::Get(), TEXT("NUTMonitorBeacon")))
56   Записывает в bMonitorForBeacon значение true
```

<a id="sym-535635"></a>

## ANUTActor::GetNetConnection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 60 · function

```
UNetConnection * ANUTActor::GetNetConnection() const
```

AST · строки 60–83

```
62 Объявляет — UNetConnection* ReturnVal = Super::GetNetConnection();
65 Если (ReturnVal == NULL)
67   Объявляет — UNetDriver* NetDriver = GetNetDriver();
68   Объявляет — UNetConnection* ServerConn = (NetDriver != NULL ? ToRawPtr(NetDriver->ServerConnection) : NULL);
70   Если (ServerConn != NULL)
72     Записывает в ReturnVal значение ServerConn
76   Иначе
76     Если (NetDriver != NULL && NetDriver->NetDriverName == BeaconDriverName && NetDriver->ClientConnections.Num() > 0)
78       Записывает в ReturnVal значение NetDriver->ClientConnections[0]
82 Возвращает ReturnVal
```

<a id="sym-535636"></a>

## ANUTActor::NotifyControlMessage

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 85 · function

```
bool ANUTActor::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

AST · строки 85–290

```
87 Объявляет — bool bHandledMessage = false;
89 Если (MessageType == NMT_NUTControl)
92   Если (Cast<APlayerController>(GetOwner()) == NULL)
94     Вызывает UpdateOwner()
97   Объявляет — ENUTControlCommand CmdType;
98   Объявляет — FString Command;
100   Если (FNetControlMessage<NMT_NUTControl>::Receive(Bunch, CmdType, Command))
103     Если (CmdType == ENUTControlCommand::Command_NoResult || CmdType == ENUTControlCommand::Command_SendResult)
105       Вызывает UE_LOGF(LogUnitTest, Log, "NMT_NUTControl: Executing command: %ls", *Command)
107       Объявляет — FStringOutputDevice CmdResult;
108       Вызывает CmdResult.SetAutoEmitLineTerminator(true)
110       Объявляет — bool bCmdSuccess = false;
112       Записывает в bCmdSuccess значение GEngine->Exec(GetWorld(), *Command, CmdResult)
114       Вызывает UE_LOGF(LogUnitTest, Log, "NMT_NUTControl: Command result: %ls", *CmdResult)
117       Объявляет — bool bSendResult = CmdType == ENUTControlCommand::Command_SendResult;
119       Если (bSendResult)
121         Объявляет — ENUTControlCommand ReturnCmdType = (bCmdSuccess ? ENUTControlCommand::CommandResult_Success : ENUTControlCommand::CommandResult_Failed);
124         Вызывает FNetControlMessage<NMT_NUTControl>::Send(Connection, ReturnCmdType, CmdResult)
128     Иначе
128       Если (CmdType == ENUTControlCommand::CommandResult_Failed || CmdType == ENUTControlCommand::CommandResult_Success)
130         Объявляет — bool bCmdSuccess = CmdType == ENUTControlCommand::CommandResult_Success;
132         Если (bCmdSuccess)
134           Вызывает UE_LOGF(LogUnitTest, Log, "NMT_NUTControl: Got command result:")
135           Вызывает UE_LOGF(LogUnitTest, Log, "%ls", *Command)
137         Иначе
139           Вызывает UE_LOGF(LogUnitTest, Log, "NMT_NUTControl: Failed to execute command")
143       Иначе
143         Если (CmdType == ENUTControlCommand::Ping)
145           Объявляет — ENUTControlCommand TempCmdType = ENUTControlCommand::Pong;
146           Объявляет — FString Dud;
148           Вызывает FNetControlMessage<NMT_NUTControl>::Send(Connection, TempCmdType, Dud)
151         Иначе
151           Если (CmdType == ENUTControlCommand::Pong)
153             Вызывает UNIT_ASSERT(false)
156           Иначе
156             Если (CmdType == ENUTControlCommand::WatchEvent)
159               Записывает в UNUTGlobals::Get().EventWatcher значение Connection
162               Если (Command == TEXT("SeamlessTravelEnd"))
164                 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddStatic(&ANUTActor::NotifyPostLoadMap)
168             Иначе
168               Если (CmdType == ENUTControlCommand::NotifyEvent)
170                 Вызывает UNIT_ASSERT(false)
173               Иначе
173                 Если (CmdType == ENUTControlCommand::Summon)
175                   Объявляет — const TCHAR* Cmd = *Command;
176                   Объявляет — FString SpawnClassName = FParse::Token(Cmd, false);
177                   Объявляет — bool bForceBeginPlay = FParse::Param(Cmd, TEXT("ForceBeginPlay"));
180                   Объявляет — bool bGameplayDebuggerHack = FParse::Param(Cmd, TEXT("GameplayDebuggerHack"));
182                   Объявляет — UClass* SpawnClass = FindObject<UClass>(NULL, *SpawnClassName);
184                   Если (SpawnClass != nullptr)
186                     Объявляет — FActorSpawnParameters SpawnParms;
187                     Записывает в SpawnParms.Owner значение GetOwner()
189                     Объявляет — AActor* NewActor = GetWorld()->SpawnActor<AActor>(SpawnClass, SpawnParms);
191                     Если (NewActor != nullptr)
193                       Вызывает UE_LOGF(LogUnitTest, Log, "Successfully summoned actor of class '%ls'", *SpawnClassName)
195                       Если (bForceBeginPlay && !NewActor->HasActorBegunPlay())
197                         Вызывает UE_LOGF(LogUnitTest, Log, "Forcing call to 'BeginPlay' on newly spawned actor.")
199                         Вызывает NewActor->DispatchBeginPlay()
202                       Если (bGameplayDebuggerHack)
205                         Объявляет — FObjectProperty* LocalPlayerOwnerProp = FindFProperty<FObjectProperty>(NewActor->GetClass(), TEXT("LocalPlayerOwner"));
208                         Если (LocalPlayerOwnerProp != NULL)
210                           Вызывает LocalPlayerOwnerProp->SetObjectPropertyValue( LocalPlayerOwnerProp->ContainerPtrToValuePtr<UObject*>(NewActor), GetOwner())
213                         Иначе
215                           Вызывает UE_LOGF(LogUnitTest, Log, "WARNING: Failed to find 'LocalPlayerOwner'. Unit test broken.")
219                         Вызывает NewActor->SetActorTickEnabled(false)
222                     Иначе
224                       Вызывает UE_LOGF(LogUnitTest, Log, "SpawnActor failed for class '%ls'", *Command)
227                   Иначе
229                     Вызывает UE_LOGF(LogUnitTest, Log, "Could not find actor class '%ls'", *Command)
233                 Иначе
233                   Если (CmdType == ENUTControlCommand::SuspendProcess)
235                     Ветка препроцессора — #if PLATFORM_WINDOWS
236                       Вызывает UE_LOGF(LogUnitTest, Log, "Suspend start.")
240                       Объявляет — FString ResumePipeName = FString::Printf(TEXT("%s%u"), NUT_SUSPEND_PIPE, FPlatformProcess::GetCurrentProcessId());
241                       Объявляет — FPlatformNamedPipe ResumePipe;
242                       Объявляет — bool bPipeCreated = ResumePipe.Create(ResumePipeName, true, false);
244                       Если (bPipeCreated)
246                         Если (!ResumePipe.OpenConnection())
248                           Вызывает UE_LOGF(LogUnitTest, Log, "WARNING: Failed to open pipe connection.")
251                       Иначе
253                         Вызывает UE_LOGF(LogUnitTest, Log, "WARNING: Failed to create resume pipe.")
259                       Цикл с условием — while (true)
261                         Если (bPipeCreated && ResumePipe.IsReadyForRW())
263                           Объявляет — int32 ResumeVal = 0;
265                           Если (ResumePipe.ReadInt32(ResumeVal) && !!ResumeVal)
267                             Вызывает UE_LOGF(LogUnitTest, Log, "Got resume request.")
268                             Выходит из ближайшего цикла или switch — break;
273                         Вызывает FPlatformProcess::Sleep(1.0f)
277                       Вызывает ResumePipe.Destroy()
279                       Вызывает UE_LOGF(LogUnitTest, Log, "Suspend end.")
280                       Ветка препроцессора — #else
281                         Вызывает UE_LOGF(LogUnitTest, Log, "Suspend/Resume is only supported in Windows.")
286   Записывает в bHandledMessage значение true
289 Возвращает bHandledMessage
```

<a id="sym-535637"></a>

## ANUTActor::NotifyPostLoadMap

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 292 · function

```
void ANUTActor::NotifyPostLoadMap(UWorld * LoadedWorld)
```

AST · строки 292–301

```
294 Если (VerifyEventWatcher())
296   Объявляет — ENUTControlCommand CmdType = ENUTControlCommand::NotifyEvent;
297   Объявляет — FString Command = TEXT("NotifySeamlessTravelEnd");
299   Вызывает FNetControlMessage<NMT_NUTControl>::Send(UNUTGlobals::Get().EventWatcher, CmdType, Command)
```

<a id="sym-535638"></a>

## ANUTActor::VerifyEventWatcher

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 304 · function

```
bool ANUTActor::VerifyEventWatcher()
```

AST · строки 304–326

```
306 Объявляет — bool bVerified = false;
307 Объявляет — TObjectPtr<UNetConnection>& EventWatcher = UNUTGlobals::Get().EventWatcher;
309 Если (EventWatcher)
311   Объявляет — UWorld* CurWorld = NUTUtil::GetPrimaryWorld();
312   Объявляет — UNetDriver* CurDriver = (CurWorld != nullptr ? NUTUtil::GetActiveNetDriver(CurWorld) : nullptr);
314   Если (CurDriver != nullptr && CurDriver->ClientConnections.Contains(EventWatcher))
316     Записывает в bVerified значение true
318   Иначе
320     Записывает в EventWatcher значение nullptr
321     Записывает в bVerified значение false
325 Возвращает bVerified
```

<a id="sym-535639"></a>

## ANUTActor::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 328 · function

```
void ANUTActor::Tick(float DeltaSeconds)
```

AST · строки 328–398

```
330 Вызывает Super::Tick(DeltaSeconds)
332 Объявляет — UWorld* CurWorld = GetWorld();
334 Если (CurWorld != nullptr)
336   Объявляет — ENetMode CurNetMode = GEngine != nullptr ? GEngine->GetNetMode(CurWorld) : NM_Standalone;
337   Объявляет — bool bClientTimedOut = CurNetMode != NM_Standalone && (CurWorld->RealTimeSeconds - LastAliveTime) > (CurNetMode == NM_Client ? 5.0f : 10.0f);
341   Если (CurNetMode == NM_Client && bClientTimedOut)
343     Вызывает ServerClientStillAlive()
344     Записывает в LastAliveTime значение CurWorld->RealTimeSeconds
348   Если (Cast<APlayerController>(GetOwner()) == nullptr || bClientTimedOut)
350     Вызывает UpdateOwner()
355   Если (bMonitorForBeacon)
358     Объявляет — UNetDriver* BeaconDriver = nullptr;
360     Объявляет — FWorldContext* CurContext = GEngine->GetWorldContextFromWorld(CurWorld);
362     Если (CurContext != nullptr)
364       Перебор — for (const FNamedNetDriver& CurDriverRef : CurContext->ActiveNetDrivers)
366         Если (CurDriverRef.NetDriverDef->DefName == NAME_BeaconDriver)
368           Записывает в BeaconDriver значение CurDriverRef.NetDriver
369           Выходит из ближайшего цикла или switch — break;
375     Если (BeaconDriver != nullptr && BeaconDriver->ClientConnections.Num() > 0)
377       Вызывает HookNetDriver(BeaconDriver)
379       Вызывает UE_LOGF(LogUnitTest, Log, "Hooked beacon net driver")
383       Вызывает SetReplicates(false)
385       Записывает в BeaconDriverName значение BeaconDriver->NetDriverName
386       Записывает в NetDriverName значение BeaconDriverName
388       Вызывает SetReplicates(true)
392       Вызывает NetMulticastPing()
394       Записывает в bMonitorForBeacon значение false
```

<a id="sym-535640"></a>

## ANUTActor::UpdateOwner

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 400 · function

```
void ANUTActor::UpdateOwner()
```

AST · строки 400–444

```
402 Объявляет — UWorld* CurWorld = GetWorld();
403 Объявляет — ENetMode CurNetMode = GEngine != NULL ? GEngine->GetNetMode(CurWorld) : NM_Standalone;
404 Объявляет — AGameStateBase* GameState = CurWorld->GetGameState();
406 Если (GameState != NULL && GEngine != NULL && CurNetMode != NM_Client)
410   Если (CurNetMode == NM_ListenServer || CurNetMode == NM_Standalone)
412     Цикл — for (FLocalPlayerIterator It(GEngine, CurWorld); It; ++It)
414       Если (It->PlayerController != NULL)
417         Записывает в LastAliveTime значение CurWorld->RealTimeSeconds
419         Вызывает SetOwner(It->PlayerController)
420         Выходит из ближайшего цикла или switch — break;
425   Цикл — for (int i=0; i<GameState->PlayerArray.Num(); i++)
427     Объявляет — APlayerController* PC = Cast<APlayerController>(GameState->PlayerArray[i] != NULL ? GameState->PlayerArray[i]->GetOwner() : NULL);
430     Если (PC != NULL && PC != GetOwner() && Cast<UNetConnection>(PC->Player) != NULL)
432       Вызывает UE_LOGF(LogUnitTest, Log, "Setting NUTActor owner to: %ls (%ls)", *PC->GetName(), *GameState->PlayerArray[i]->GetPlayerName())
436       Записывает в LastAliveTime значение CurWorld->RealTimeSeconds
438       Вызывает SetOwner(PC)
440       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-535641"></a>

## ANUTActor::HookNetDriver

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 446 · function

```
void ANUTActor::HookNetDriver(UNetDriver * TargetNetDriver)
```

AST · строки 446–468

```
448 Если (TargetNetDriver != NULL)
450   Объявляет — FNetworkNotifyHook* NewNotify = new FNetworkNotifyHook(TargetNetDriver->Notify);
451   Записывает в TargetNetDriver->Notify значение NewNotify
453   Вызывает NewNotify->NotifyControlMessageDelegate.BindUObject(this, &ANUTActor::NotifyControlMessage)
457   Объявляет — int32 CustomTimeout = 0;
459   Если (FParse::Value(FCommandLine::Get(), TEXT("NUTConnectionTimeout="), CustomTimeout))
461     Вызывает UE_LOGF(LogUnitTest, Log, "Setting %ls InitialConnectTimeout/ConnectionTimeout to '%i'", *TargetNetDriver->GetFullName(), CustomTimeout)
464     Записывает в TargetNetDriver->InitialConnectTimeout значение static_cast<float>(CustomTimeout)
465     Записывает в TargetNetDriver->ConnectionTimeout значение static_cast<float>(CustomTimeout)
```

<a id="sym-535642"></a>

## ANUTActor::Exec

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 470 · function

```
bool ANUTActor::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 470–481

```
472 Объявляет — bool bReturnVal = false;
475 Если (GetClass()->GetDefaultObject() != this)
477   Записывает в bReturnVal значение ProcessConsoleExec(Cmd, Ar, NULL)
480 Возвращает bReturnVal
```

<a id="sym-535643"></a>

## ANUTActor::Admin

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 484 · function

```
void ANUTActor::Admin(FString Command)
```

AST · строки 484–490

```
486 Если (!Command.IsEmpty())
488   Вызывает ServerAdmin(Command)
```

<a id="sym-535644"></a>

## ANUTActor::ServerAdmin_Validate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 492 · function

```
bool ANUTActor::ServerAdmin_Validate(const FString & Command)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 492–495

```
494 Возвращает true
```

<a id="sym-535645"></a>

## ANUTActor::ServerAdmin_Implementation

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 497 · function

```
void ANUTActor::ServerAdmin_Implementation(const FString & Command)
```

AST · строки 497–502

```
499 Вызывает UE_LOGF(LogUnitTest, Log, "Executing command: %ls", *Command)
501 Вызывает GEngine->Exec(GetWorld(), *Command)
```

<a id="sym-535646"></a>

## ANUTActor::UnitSeamlessTravel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 505 · function

```
void ANUTActor::UnitSeamlessTravel(FString Dest)
```

AST · строки 505–527

```
507 Объявляет — AGameMode* GameMode = (GetWorld() != NULL ? GetWorld()->GetAuthGameMode<AGameMode>() : NULL);
509 Если (GameMode != NULL)
511   Вызывает UE_LOGF(LogUnitTest, Log, "Executing seamless travel")
513   Объявляет — bool bOldUseSeamlessTravel = GameMode->bUseSeamlessTravel;
514   Записывает в GameMode->bUseSeamlessTravel значение true
516   Если (Dest.TrimStartAndEnd().IsEmpty())
518     Вызывает GetWorld()->ServerTravel(TEXT("?restart"))
520   Иначе
522     Вызывает GetWorld()->ServerTravel(Dest)
525   Записывает в GameMode->bUseSeamlessTravel значение bOldUseSeamlessTravel
```

<a id="sym-535647"></a>

## ANUTActor::UnitTravel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 529 · function

```
void ANUTActor::UnitTravel(FString Dest)
```

AST · строки 529–551

```
531 Объявляет — AGameMode* GameMode = (GetWorld() != NULL ? GetWorld()->GetAuthGameMode<AGameMode>() : NULL);
533 Если (GameMode != NULL)
535   Вызывает UE_LOGF(LogUnitTest, Log, "Executing normal travel")
537   Объявляет — bool bOldUseSeamlessTravel = GameMode->bUseSeamlessTravel;
538   Записывает в GameMode->bUseSeamlessTravel значение false
540   Если (Dest.TrimStartAndEnd().IsEmpty())
542     Вызывает GetWorld()->ServerTravel(TEXT("?restart"))
544   Иначе
546     Вызывает GetWorld()->ServerTravel(Dest)
549   Записывает в GameMode->bUseSeamlessTravel значение bOldUseSeamlessTravel
```

<a id="sym-535648"></a>

## ANUTActor::NetFlush

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 553 · function

```
void ANUTActor::NetFlush()
```

AST · строки 553–576

```
555 Объявляет — UNetDriver* CurNetDriver = GetNetDriver();
557 Если (CurNetDriver != nullptr)
559   Объявляет — UNetConnection* ServerConn = CurNetDriver->ServerConnection;
561   Если (ServerConn != nullptr)
563     Вызывает UE_LOGF(LogUnitTest, Log, "Flushing ServerConnection")
564     Вызывает ServerConn->FlushNet()
566   Иначе
568     Вызывает UE_LOGF(LogUnitTest, Log, "Flushing ClientConnections")
570     Перебор — for (UNetConnection* CurConn : CurNetDriver->ClientConnections)
572       Вызывает CurConn->FlushNet()
```

<a id="sym-535649"></a>

## ANUTActor::Wait

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 577 · function

```
void ANUTActor::Wait(uint16 Seconds)
```

AST · строки 577–589

```
579 Если (Seconds > 0)
581   Вызывает UE_LOGF(LogUnitTest, Log, "Sleeping for '%i' seconds", Seconds)
583   Вызывает FPlatformProcess::Sleep(Seconds)
585 Иначе
587   Вызывает UE_LOGF(LogUnitTest, Log, "Bad 'Wait' command value '%i'", Seconds)
```

<a id="sym-535650"></a>

## ANUTActor::ServerClientStillAlive_Validate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 592 · function

```
bool ANUTActor::ServerClientStillAlive_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 592–595

```
594 Возвращает true
```

<a id="sym-535651"></a>

## ANUTActor::ServerClientStillAlive_Implementation

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 597 · function

```
void ANUTActor::ServerClientStillAlive_Implementation()
```

AST · строки 597–600

```
599 Записывает в LastAliveTime значение GetWorld()->RealTimeSeconds
```

<a id="sym-535652"></a>

## ANUTActor::ServerReceiveText_Validate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 602 · function

```
bool ANUTActor::ServerReceiveText_Validate(const FText & InText)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 602–605

```
604 Возвращает true
```

<a id="sym-535653"></a>

## ANUTActor::ServerReceiveText_Implementation

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 607 · function

```
void ANUTActor::ServerReceiveText_Implementation(const FText & InText)
```

AST · строки 607–610

```
609 Вызывает UE_LOGF(LogUnitTest, Log, "ServerReceiveText: InText: %ls", *InText.ToString())
```

<a id="sym-535654"></a>

## ANUTActor::ServerClientPing_Validate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 612 · function

```
bool ANUTActor::ServerClientPing_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 612–615

```
614 Возвращает true
```

<a id="sym-535655"></a>

## ANUTActor::ServerClientPing_Implementation

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 617 · function

```
void ANUTActor::ServerClientPing_Implementation()
```

AST · строки 617–651

```
620 Объявляет — bool bNotLoaded = false;
622 Объявляет — UWorld* CurWorld = GetWorld();
623 Объявляет — UNetDriver* CurNetDriver = (CurWorld != nullptr ? NUTUtil::GetActiveNetDriver(CurWorld) : nullptr);
625 Если (CurNetDriver != nullptr)
627   Перебор — for (UNetConnection* CurConn : CurNetDriver->ClientConnections)
630     Записывает в bNotLoaded значение !(CurConn->GetClientWorldPackageName() == CurWorld->GetOutermost()->GetFName() && CurConn->ClientHasInitializedLevel(GetLevel()))
634     Если (CurConn->OwningActor == nullptr)
636       Записывает в bNotLoaded значение true
640     Если (bNotLoaded)
642       Выходит из ближайшего цикла или switch — break;
647 Если (!bNotLoaded)
649   Вызывает NetMulticastPing()
```

<a id="sym-535656"></a>

## ANUTActor::NetMulticastPing_Implementation

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 653 · function

```
void ANUTActor::NetMulticastPing_Implementation()
```

AST · строки 653–661

```
655 Объявляет — UWorld* CurWorld = GetWorld();
657 Если (CurWorld->GetNetMode() == NM_Client && !NUTNet::IsUnitTestWorld(CurWorld))
659   Вызывает UE_LOGF(LogUnitTest, Log, "Unit Test Client Ping.")
```

<a id="sym-535657"></a>

## ANUTActor::ExecuteOnServer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 663 · function

```
void ANUTActor::ExecuteOnServer(UObject * InTargetObj,FString InTargetFunc)
```

AST · строки 663–712

```
665 Если (InTargetObj != nullptr && InTargetFunc.Len() > 0)
668   Объявляет — FName TargetFuncName = *InTargetFunc;
669   Объявляет — UFunction* TargetFuncObj = InTargetObj->FindFunction(TargetFuncName);
671   Если (FString(TargetFuncName.ToString()).StartsWith(TEXT("UnitTestServer_"), ESearchCase::CaseSensitive))
673     Если (TargetFuncObj != nullptr)
675       Если (TargetFuncObj->HasAnyFunctionFlags(FUNC_Static))
677         Объявляет — UObject* TargetObjCDO = (InTargetObj->HasAnyFlags(EObjectFlags::RF_ClassDefaultObject) ? InTargetObj : InTargetObj->GetClass()->GetDefaultObject());
684         Вызывает TempDelegate.BindUFunction(TargetObjCDO, TargetFuncName)
686         Объявляет — FDelegateProperty* DelProp = FindFProperty<FDelegateProperty>(GetClass(), TEXT("TempDelegate"));
688         Объявляет — FString DelString;
689         Вызывает DelProp->ExportTextItem_InContainer(DelString, this, nullptr, this, 0, nullptr)
691         Вызывает ServerExecute(DelString)
693       Иначе
695         Вызывает UE_LOGF(LogUnitTest, Log, "ExecuteOnServer: Only static functions can be passed to the server.")
698     Иначе
700       Вызывает UE_LOGF(LogUnitTest, Log, "ExecuteOnServer: Could not locate InTarget function.")
703   Иначе
705     Вызывает UE_LOGF(LogUnitTest, Log, "ExecuteOnServer: Target functions must be prefixed 'UnitTestServer_FuncName'")
708 Иначе
710   Вызывает UE_LOGF(LogUnitTest, Log, "ExecuteOnServer: Target not specified")
```

<a id="sym-535658"></a>

## ANUTActor::ServerExecute_Validate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 714 · function

```
bool ANUTActor::ServerExecute_Validate(const FString & InDelegate)
```

AST · строки 714–717

```
716 Возвращает InDelegate.Len() > 0
```

<a id="sym-535659"></a>

## ANUTActor::ServerExecute_Implementation

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTActor.cpp, строка 719 · function

```
void ANUTActor::ServerExecute_Implementation(const FString & InDelegate)
```

AST · строки 719–740

```
722 Объявляет — FDelegateProperty* DelProp = FindFProperty<FDelegateProperty>(GetClass(), TEXT("TempDelegate"));
724 Объявляет — const TCHAR* InDelText = *InDelegate;
726 Вызывает TempDelegate.Unbind()
727 Вызывает DelProp->ImportText_InContainer(InDelText, this, NULL, 0)
729 Если (TempDelegate.IsBound())
731   Вызывает UE_LOGF(LogUnitTest, Log, "Executing serverside unit test function '%ls::%ls'", *TempDelegate.GetUObject()->GetClass()->GetName(), *TempDelegate.GetFunctionName().ToString())
734   Вызывает TempDelegate.Execute(this)
736 Иначе
738   Вызывает UE_LOGF(LogUnitTest, Log, "ServerExecute: Failed to find function '%ls'", InDelText)
```

<a id="sym-535660"></a>

## FromUnitTestFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTEnum.cpp, строка 9 · function

```
EMinClientFlags FromUnitTestFlags(EUnitTestFlags Flags)
```

AST · строки 9–20

```
11 Объявляет — EMinClientFlags ReturnFlags = EMinClientFlags::None;
13 Операция — #define CHECK_FLAG(x) ReturnFlags |= !!(Flags & EUnitTestFlags::x) ? EMinClientFlags::x : EMinClientFlags::None
15 Вызывает CHECK_FLAG(BeaconConnect)
17 Операция — #undef CHECK_FLAG
19 Возвращает ReturnFlags
```

<a id="sym-535661"></a>

## GetUnitTestFlagName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTEnum.cpp, строка 27 · function

```
FString GetUnitTestFlagName(EUnitTestFlags Flag)
```

AST · строки 27–67

```
29 Операция — #define EUTF_CASE(x) case EUnitTestFlags::x : return TEXT(#x)
31 Выбор ветви — switch (Flag)
33   Вызывает EUTF_CASE(None)
34   Вызывает EUTF_CASE(LaunchServer)
35   Вызывает EUTF_CASE(LaunchClient)
36   Вызывает EUTF_CASE(AcceptPlayerController)
37   Вызывает EUTF_CASE(BeaconConnect)
38   Вызывает EUTF_CASE(RequirePlayerController)
39   Вызывает EUTF_CASE(RequirePawn)
40   Вызывает EUTF_CASE(RequirePlayerState)
41   Вызывает EUTF_CASE(RequirePing)
42   Вызывает EUTF_CASE(RequireNUTActor)
43   Вызывает EUTF_CASE(RequireBeacon)
44   Вызывает EUTF_CASE(RequireCustom)
45   Вызывает EUTF_CASE(ExpectServerCrash)
46   Вызывает EUTF_CASE(ExpectDisconnect)
47   Вызывает EUTF_CASE(IgnoreServerCrash)
48   Вызывает EUTF_CASE(IgnoreClientCrash)
49   Вызывает EUTF_CASE(IgnoreDisconnect)
50   Вызывает EUTF_CASE(NotifyProcessEvent)
51   Вызывает EUTF_CASE(CaptureReceivedRaw)
52   Вызывает EUTF_CASE(DumpControlMessages)
55   Ветка default
56     Если (FMath::IsPowerOfTwo((uint32)Flag))
58       Возвращает FString::Printf(TEXT("Unknown 0x%08X"), (uint32)Flag)
60     Иначе
62       Возвращает FString::Printf(TEXT("Bad/Multiple flags 0x%08X"), (uint32) Flag)
66 Операция — #undef EUTF_CASE
```

<a id="sym-535662"></a>

## UNUTGlobals::UNUTGlobals

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTGlobals.cpp, строка 10 · function

```
UNUTGlobals::UNUTGlobals(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–19

```
11 Инициализирует — : Super(ObjectInitializer) , EventWatcher(nullptr) , ServerPortOffset(0) , UnitTestNetDriverCount(0) , DumpRPCMatches() , UnitTestModules() , UnloadedModules()
18 Пустое тело функции.
```

<a id="sym-535663"></a>

## FAssertHookDevice::AddAssertHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 23 · function

```
void FAssertHookDevice::AddAssertHook(FString Assert)
```

AST · строки 23–34

```
26 Если (GError != &GAssertHook)
28   Вызывает GAssertHook.HookDevice(GError)
30   Записывает в GError значение &GAssertHook
33 Вызывает GAssertHook.DisabledAsserts.Add(Assert)
```

<a id="sym-535664"></a>

## NUTUtil::GetUnitTestClassDefList

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 41 · function

```
void NUTUtil::GetUnitTestClassDefList(TArray<UUnitTest * > & OutUnitTestClassDefaults)
```

AST · строки 41–55

```
43 Цикл — for (TObjectIterator<UClass> It; It; ++It)
45   Если (It->IsChildOf(UUnitTest::StaticClass()) && !It->HasAnyClassFlags(CLASS_Abstract))
47     Объявляет — UUnitTest* CurDefault = Cast<UUnitTest>(It->GetDefaultObject());
49     Если (CurDefault != nullptr)
51       Вызывает OutUnitTestClassDefaults.Add(CurDefault)
```

<a id="sym-535665"></a>

## NUTUtil::SortUnitTestClassDefList

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 57 · function

```
void NUTUtil::SortUnitTestClassDefList(TArray<UUnitTest * > & InUnitTestClassDefaults)
```

AST с фрагментами · строки 57–109

```
60 Операция — struct FUnitTestDateSort { FORCEINLINE bool operator()(const UUnitTest& A, const UUnitTest& B) const { return (A.GetUnitTestDate() < B.GetUnitTestDate()); } }
68 Операция — struct FUnitTestTypeDateSort { FUnitTestTypeDateSort(TArray<FString>& InTypeOrder) : TypeOrder(InTypeOrder) { } FORCEINLINE bool operator()(const UUnitTest& A, const UUnitTest& B) const { bool bReturnVal = false; if (TypeOrder.IndexOfByKey(A.GetUnitTestType()) < TypeOrder.IndexOfByKey(B.GetUnitTestType())) { bReturnVal = true; } else if (TypeOrder.IndexOfByKey(A.GetUnitTestType()) == TypeOrder.IndexOfByKey(B.GetUnitTestType()) && A.GetUnitTestDate() < B.GetUnitTestDate()) { bReturnVal = true; } return bReturnVal; } /** The order with which the prioritize types */ TArray<FString> TypeOrder; }
98 Объявляет — TArray<FString> ListTypes;
100 Вызывает InUnitTestClassDefaults.Sort(FUnitTestDateSort())
102 Цикл — for (int i=0; i<InUnitTestClassDefaults.Num(); i++)
104   Вызывает ListTypes.AddUnique(InUnitTestClassDefaults[i]->GetUnitTestType())
108 Вызывает InUnitTestClassDefaults.Sort(FUnitTestTypeDateSort(ListTypes))
```

<a id="sym-535666"></a>

## NUTUtil::SortUnitTestClassDefList::FUnitTestDateSort::operator ()

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 62 · function

```
bool NUTUtil::SortUnitTestClassDefList::FUnitTestDateSort::operator ()(const UUnitTest & A,const UUnitTest & B) const
```

AST · строки 62–65

```
64 Возвращает (A.GetUnitTestDate() < B.GetUnitTestDate())
```

<a id="sym-535667"></a>

## NUTUtil::SortUnitTestClassDefList::FUnitTestTypeDateSort::FUnitTestTypeDateSort

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 70 · function

```
NUTUtil::SortUnitTestClassDefList::FUnitTestTypeDateSort::FUnitTestTypeDateSort(TArray<FString> & InTypeOrder)
```

AST · строки 70–73

```
71 Инициализирует — : TypeOrder(InTypeOrder)
72 Пустое тело функции.
```

<a id="sym-535668"></a>

## NUTUtil::SortUnitTestClassDefList::FUnitTestTypeDateSort::operator ()

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 75 · function

```
bool NUTUtil::SortUnitTestClassDefList::FUnitTestTypeDateSort::operator ()(const UUnitTest & A,const UUnitTest & B) const
```

AST · строки 75–90

```
77 Объявляет — bool bReturnVal = false;
79 Если (TypeOrder.IndexOfByKey(A.GetUnitTestType()) < TypeOrder.IndexOfByKey(B.GetUnitTestType()))
81   Записывает в bReturnVal значение true
83 Иначе
83   Если (TypeOrder.IndexOfByKey(A.GetUnitTestType()) == TypeOrder.IndexOfByKey(B.GetUnitTestType()) && A.GetUnitTestDate() < B.GetUnitTestDate())
86     Записывает в bReturnVal значение true
89 Возвращает bReturnVal
```

<a id="sym-535669"></a>

## NUTUtil::ParseEnum

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 111 · function

```
bool NUTUtil::ParseEnum(const TCHAR * Stream,const TCHAR * Match,const TCHAR * EnumName,uint64 & Value)
```

AST · строки 111–175

```
113 Объявляет — bool bReturnVal = false;
114 Объявляет — FString StrValue;
116 Если (FParse::Value(Stream, Match, StrValue) && StrValue.Len() > 0)
118   Объявляет — UEnum* EnumObj = UClass::TryFindTypeSlow<UEnum>(EnumName);
120   Если (EnumObj != nullptr)
122     Объявляет — int32 EnumCount = EnumObj->NumEnums();
123     Объявляет — FString Prefix = (EnumCount > 1 ? EnumObj->GetNameStringByIndex(0) : TEXT(""));
125     Цикл — for (int32 i=1; i<EnumCount && Prefix.Len() > 0; i++)
127       Объявляет — FString CurEnum = EnumObj->GetNameStringByIndex(i);
128       Объявляет — int32 PrefixIdx = 0;
130       Цикл с условием — while (PrefixIdx < Prefix.Len() && PrefixIdx < CurEnum.Len() && Prefix[PrefixIdx] == CurEnum[PrefixIdx])
132         Операция — PrefixIdx++
135       Вызывает Prefix.LeftInline(PrefixIdx)
139     Если (Prefix.Len() > 0)
141       Объявляет — int32 UnderscoreIdx = Prefix.Find(TEXT("_"), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
143       Если (UnderscoreIdx != INDEX_NONE)
145         Вызывает Prefix.LeftInline(UnderscoreIdx+1)
147       Иначе
149         Вызывает Prefix.Reset()
152       Если (Prefix.Len() > 0 && !StrValue.StartsWith(Prefix))
154         Записывает в StrValue значение Prefix + StrValue
159     Цикл — for (int32 i=0; i<EnumCount; i++)
161       Объявляет — FString CurEnum = EnumObj->GetNameStringByIndex(i);
163       Если (CurEnum == StrValue)
165         Записывает в Value значение EnumObj->GetValueByIndex(i)
166         Записывает в bReturnVal значение true
168         Выходит из ближайшего цикла или switch — break;
174 Возвращает bReturnVal
```

<a id="sym-535670"></a>

## NUTUtil::SpecialLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 177 · function

```
void NUTUtil::SpecialLog(FOutputDeviceFile * Ar,const TCHAR * SpecialCategory,const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 177–214

```
180 Объявляет — bool bOldEmitTerminator = Ar->GetAutoEmitLineTerminator();
181 Объявляет — bool bOldSuppressEvent = Ar->GetSuppressEventTag();
183 Вызывает Ar->SetAutoEmitLineTerminator(false)
186 Объявляет — FString SerializeStr = SpecialCategory;
188 Если (!bOldSuppressEvent)
190   Если (Category != NAME_None)
192     Обновляет SerializeStr операцией += с Category.ToString() + TEXT(":")
195   Если (Verbosity != ELogVerbosity::Log)
197     Обновляет SerializeStr операцией += с ToString(Verbosity)
198     Обновляет SerializeStr операцией += с TEXT(": ")
200   Иначе
200     Если (Category != NAME_None)
202       Обновляет SerializeStr операцией += с TEXT(" ")
206 Вызывает Ar->Serialize(*SerializeStr, ELogVerbosity::Log, NAME_None)
208 Вызывает Ar->SetAutoEmitLineTerminator(bOldEmitTerminator)
209 Вызывает Ar->SetSuppressEventTag(true)
211 Вызывает Ar->Serialize(Data, Verbosity, Category)
213 Вызывает Ar->SetSuppressEventTag(bOldSuppressEvent)
```

<a id="sym-535671"></a>

## NUTUtil::GetPackageModule

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtil.cpp, строка 216 · function

```
FString NUTUtil::GetPackageModule(UPackage * Package,bool bVerifyModule)
```

AST · строки 216–235

```
218 Объявляет — FString ReturnVal = TEXT("");
220 Если (Package != nullptr)
222   Записывает в ReturnVal значение Package->GetName()
224   Объявляет — int32 SlashIdx = ReturnVal.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
226   Записывает в ReturnVal значение (SlashIdx != INDEX_NONE ? ReturnVal.Mid(SlashIdx+1) : TEXT(""))
228   Если (bVerifyModule && FModuleManager::Get().GetModule(*ReturnVal) == nullptr)
230     Записывает в ReturnVal значение TEXT("")
234 Возвращает ReturnVal
```

<a id="sym-535672"></a>

## GGlobalExec

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 32 · function

```
bool GGlobalExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 32–35

```
34 Возвращает GEngine != nullptr ? GEngine->Exec(InWorld, Cmd, Ar) : false
```

<a id="sym-535673"></a>

## FScopedLog::InternalConstruct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 42 · function

```
void FScopedLog::InternalConstruct(const TArray<FString> & InLogCategories,UClientUnitTest * InUnitTest,bool bInRemoteLogging)
```

AST · строки 42–108

```
44 Записывает в LogCategories значение InLogCategories
45 Записывает в UnitTest значение InUnitTest
46 Записывает в bRemoteLogging значение bInRemoteLogging
49 Объявляет — UMinimalClient* MinClient = (UnitTest != nullptr ? UnitTest->MinClient.Get() : nullptr);
50 Объявляет — UNetConnection* UnitConn = (MinClient != nullptr ? MinClient->GetConn() : nullptr);
53 Если (bRemoteLogging)
55   Вызывает UNIT_ASSERT(UnitTest != nullptr)
56   Вызывает UNIT_ASSERT(UnitConn != nullptr)
60 Если (UnitConn != nullptr)
62   Вызывает UnitConn->FlushNet()
66 Объявляет — const TCHAR* TargetVerbosity = bSuppressLogging ? TEXT("None") : TEXT("All");
69 Если (bRemoteLogging && MinClient != nullptr)
71   Объявляет — FOutBunch* ControlChanBunch = MinClient->CreateChannelBunchByName(NAME_Control, 0);
73   Если (ControlChanBunch != nullptr)
75     Объявляет — uint8 ControlMsg = NMT_NUTControl;
76     Объявляет — ENUTControlCommand ControlCmd = ENUTControlCommand::Command_NoResult;
77     Объявляет — FString Cmd = TEXT("");
79     Перебор — for (const FString& CurCategory : LogCategories)
81       Записывает в Cmd значение TEXT("Log ") + CurCategory + TEXT(" ") + TargetVerbosity
83       Операция — *ControlChanBunch << ControlMsg
84       Операция — *ControlChanBunch << ControlCmd
85       Операция — *ControlChanBunch << Cmd
88     Вызывает MinClient->SendControlBunch(ControlChanBunch)
92     Вызывает UnitConn->FlushNet()
98 Объявляет — FString Cmd = TEXT("");
99 Объявляет — UWorld* UnitWorld = (MinClient != nullptr ? MinClient->GetUnitWorld() : nullptr);
100 Объявляет — FOutputDeviceNull NullAr;
102 Перебор — for (FString CurCategory : LogCategories)
104   Записывает в Cmd значение TEXT("Log ") + CurCategory + TEXT(" ") + TargetVerbosity
106   Вызывает GEngine->Exec(UnitWorld, *Cmd, NullAr)
```

<a id="sym-535674"></a>

## FScopedLog::~FScopedLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 110 · function

```
FScopedLog::~FScopedLog()
```

AST · строки 110–159

```
112 Объявляет — UMinimalClient* MinClient = (UnitTest != nullptr ? UnitTest->MinClient.Get() : nullptr);
113 Объявляет — UNetConnection* UnitConn = (MinClient != nullptr ? MinClient->GetConn() : nullptr);
116 Если (UnitConn != nullptr)
118   Вызывает UnitConn->FlushNet()
123 Объявляет — FString Cmd = TEXT("");
124 Объявляет — UWorld* UnitWorld = (MinClient != nullptr ? MinClient->GetUnitWorld() : nullptr);
125 Объявляет — FOutputDeviceNull NullAr;
127 Цикл — for (int32 i=LogCategories.Num()-1; i>=0; i--)
129   Записывает в Cmd значение TEXT("Log ") + LogCategories[i] + TEXT(" Default")
131   Вызывает GEngine->Exec(UnitWorld, *Cmd, NullAr)
136 Если (bRemoteLogging && MinClient != nullptr)
138   Объявляет — FOutBunch* ControlChanBunch = MinClient->CreateChannelBunchByName(NAME_Control, 0);
140   Если (ControlChanBunch != nullptr)
142     Объявляет — uint8 ControlMsg = NMT_NUTControl;
143     Объявляет — ENUTControlCommand ControlCmd = ENUTControlCommand::Command_NoResult;
145     Цикл — for (int32 i=LogCategories.Num()-1; i>=0; i--)
147       Записывает в Cmd значение TEXT("Log ") + LogCategories[i] + TEXT(" Default")
149       Операция — *ControlChanBunch << ControlMsg
150       Операция — *ControlChanBunch << ControlCmd
151       Операция — *ControlChanBunch << Cmd
154     Вызывает MinClient->SendControlBunch(ControlChanBunch)
156     Вызывает UnitConn->FlushNet()
```

<a id="sym-535675"></a>

## FNUTStackTrace::FNUTStackTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 217 · function

```
FNUTStackTrace::FNUTStackTrace(FString InTraceName)
```

AST · строки 217–222

```
218 Инициализирует — : TraceName(InTraceName) , Tracker()
221 Вызывает Tracker.ResetTracking()
```

<a id="sym-535676"></a>

## FNUTStackTrace::~FNUTStackTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 224 · function

```
FNUTStackTrace::~FNUTStackTrace()
```

Передаёт управление Tracker.ResetTracking без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает Tracker.ResetTracking()
```

<a id="sym-535677"></a>

## FNUTStackTrace::Enable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 228 · function

```
void FNUTStackTrace::Enable()
```

AST · строки 228–234

```
230 Если (!IsTrackingEnabled())
232   Вызывает Tracker.ToggleTracking()
```

<a id="sym-535678"></a>

## FNUTStackTrace::Disable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 236 · function

```
void FNUTStackTrace::Disable()
```

AST · строки 236–242

```
238 Если (IsTrackingEnabled())
240   Вызывает Tracker.ToggleTracking()
```

<a id="sym-535679"></a>

## FNUTStackTrace::AddTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 244 · function

```
void FNUTStackTrace::AddTrace(bool bLogAdd)
```

AST · строки 244–255

```
246 Если (IsTrackingEnabled())
248   Если (bLogAdd)
250     Вызывает UE_LOGF(LogUnitTest, Log, "Adding stack trace for TraceName '%ls'.", *TraceName)
253   Вызывает Tracker.CaptureStackTrace(TRACE_IGNORE_DEPTH + IgnoreDepthOffset)
```

<a id="sym-535680"></a>

## FNUTStackTrace::Dump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 257 · function

```
void FNUTStackTrace::Dump(bool bKeepTraceHistory)
```

AST · строки 257–267

```
259 Вызывает UE_LOGF(LogUnitTest, Log, "Dumping tracked stack traces for TraceName '%ls':", *TraceName)
261 Вызывает Tracker.DumpStackTraces(0, *GLog)
263 Если (!bKeepTraceHistory)
265   Вызывает Tracker.ResetTracking()
```

<a id="sym-535681"></a>

## FStackTraceManager::FStackTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 274 · function

```
FStackTraceManager::FStackTraceManager()
```

AST · строки 274–277

```
275 Инициализирует — : Traces()
276 Пустое тело функции.
```

<a id="sym-535682"></a>

## FStackTraceManager::~FStackTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 279 · function

```
FStackTraceManager::~FStackTraceManager()
```

AST · строки 279–292

```
281 Цикл — for (TMap<FString, FNUTStackTrace*>::TConstIterator It=Traces.CreateConstIterator(); It; ++It)
283   Объявляет — FNUTStackTrace* Trace = It->Value;
285   Если (Trace != nullptr)
287     Операция — delete Trace
291 Вызывает Traces.Empty()
```

<a id="sym-535683"></a>

## FStackTraceManager::Enable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 294 · function

```
void FStackTraceManager::Enable(FString TraceName)
```

AST · строки 294–299

```
296 Объявляет — FNUTStackTrace* Trace = GetOrCreateTrace(TraceName);
298 Вызывает Trace->Enable()
```

<a id="sym-535684"></a>

## FStackTraceManager::Disable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 301 · function

```
void FStackTraceManager::Disable(FString TraceName)
```

AST · строки 301–313

```
303 Объявляет — FNUTStackTrace* Trace = GetTrace(TraceName);
305 Если (Trace != nullptr)
307   Вызывает Trace->Disable()
309 Иначе
311   Вызывает UE_LOGF(LogUnitTest, Log, "Trace disable: No trace tracking found for TraceName '%ls'.", *TraceName)
```

<a id="sym-535685"></a>

## FStackTraceManager::AddTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 315 · function

```
void FStackTraceManager::AddTrace(FString TraceName,bool bLogAdd,bool bDump,bool bStartDisabled)
```

AST · строки 315–341

```
317 Объявляет — bool bIsNewTrace = false;
318 Объявляет — FNUTStackTrace* Trace = GetOrCreateTrace(TraceName, &bIsNewTrace);
320 Если (bIsNewTrace)
322   Если (bStartDisabled)
324     Вызывает Trace->Disable()
326   Иначе
328     Вызывает Trace->Enable()
332 Если (Trace->IsTrackingEnabled())
334   Вызывает Trace->AddTrace(bLogAdd)
336   Если (bDump)
338     Вызывает Trace->Dump(true)
```

<a id="sym-535686"></a>

## FStackTraceManager::Dump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 343 · function

```
void FStackTraceManager::Dump(FString TraceName,bool bKeepTraceHistory,bool bKeepTracking)
```

AST · строки 343–361

```
345 Объявляет — FNUTStackTrace* Trace = GetTrace(TraceName);
347 Если (Trace != nullptr)
349   Вызывает Trace->Dump(bKeepTraceHistory)
351   Если (!bKeepTracking)
353     Операция — delete Trace
354     Вызывает Traces.FindAndRemoveChecked(TraceName)
357 Иначе
359   Вызывает UE_LOGF(LogUnitTest, Log, "No trace tracking found for TraceName '%ls'.", *TraceName)
```

<a id="sym-535687"></a>

## FStackTraceManager::Clear

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 363 · function

```
void FStackTraceManager::Clear(FString TraceName)
```

AST · строки 363–376

```
365 Объявляет — FNUTStackTrace* Trace = GetTrace(TraceName);
367 Если (Trace != nullptr)
369   Операция — delete Trace
370   Вызывает Traces.FindAndRemoveChecked(TraceName)
372 Иначе
374   Вызывает UE_LOGF(LogUnitTest, Log, "No trace tracking found for TraceName '%ls'.", *TraceName)
```

<a id="sym-535688"></a>

## FStackTraceManager::DumpAll

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 378 · function

```
void FStackTraceManager::DumpAll(bool bKeepTraceHistory,bool bKeepTracking)
```

AST · строки 378–397

```
380 Вызывает UE_LOGF(LogUnitTest, Log, "Dumping all tracked stack traces:")
382 Цикл — for (TMap<FString, FNUTStackTrace*>::TIterator It=Traces.CreateIterator(); It; ++It)
384   Объявляет — FNUTStackTrace* Trace = It->Value;
386   Если (Trace != nullptr)
388     Вызывает Trace->Dump(bKeepTraceHistory)
390     Если (!bKeepTracking)
392       Операция — delete Trace
393       Вызывает It.RemoveCurrent()
```

<a id="sym-535689"></a>

## FStackTraceManager::TraceAndDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 399 · function

```
void FStackTraceManager::TraceAndDump(FString TraceName)
```

AST · строки 399–413

```
401 Объявляет — FNUTStackTrace* Trace = GetTrace(TraceName);
403 Если (Trace == nullptr || Trace->IsTrackingEnabled())
405   Вызывает UE_LOGF(LogUnitTest, Log, "Dumping once-off stack trace for TraceName '%ls':", *TraceName)
407   Объявляет — FStackTracker TempTracker(nullptr, nullptr, nullptr, true);
409   Вызывает TempTracker.CaptureStackTrace(TRACE_IGNORE_DEPTH + IgnoreDepthOffset)
410   Вызывает TempTracker.DumpStackTraces(0, *GLog)
411   Вызывает TempTracker.ResetTracking()
```

<a id="sym-535690"></a>

## UE::NUT::FScopedIncrementTraceIgnoreDepth::FScopedIncrementTraceIgnoreDepth

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 423 · function

```
UE::NUT::FScopedIncrementTraceIgnoreDepth::FScopedIncrementTraceIgnoreDepth(FStackTraceManager * InManager,int32 InIgnoreIncrement)
```

AST · строки 423–436

```
424 Инициализирует — : Manager(InManager) , IgnoreIncrement(InIgnoreIncrement)
427 Если (Manager != nullptr)
429   Обновляет Manager->IgnoreDepthOffset операцией += с IgnoreIncrement
431   Цикл — for (TMap<FString, FNUTStackTrace*>::TConstIterator It(Manager->Traces); It; ++It)
433     Обновляет It.Value()->IgnoreDepthOffset операцией += с IgnoreIncrement
```

<a id="sym-535691"></a>

## UE::NUT::FScopedIncrementTraceIgnoreDepth::~FScopedIncrementTraceIgnoreDepth

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 438 · function

```
UE::NUT::FScopedIncrementTraceIgnoreDepth::~FScopedIncrementTraceIgnoreDepth()
```

AST · строки 438–449

```
440 Если (Manager != nullptr)
442   Обновляет Manager->IgnoreDepthOffset операцией -= с IgnoreIncrement
444   Цикл — for (TMap<FString, FNUTStackTrace*>::TConstIterator It(Manager->Traces); It; ++It)
446     Обновляет It.Value()->IgnoreDepthOffset операцией -= с IgnoreIncrement
```

<a id="sym-535692"></a>

## UE::NUT::FLogHookManager::~FLogHookManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 456 · function

```
UE::NUT::FLogHookManager::~FLogHookManager()
```

Передаёт управление DisableLogHook без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает DisableLogHook()
```

<a id="sym-535693"></a>

## UE::NUT::FLogHookManager::AddLogHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 461 · function

```
FLogHookID UE::NUT::FLogHookManager::AddLogHook(FLogHook && InHookFunc,FString InMatchStr,ELogHookType InHookType)
```

AST · строки 461–473

```
463 Объявляет — FLogHookID HookID = NextHookID++;
465 Если (LogHooks.Num() == 0)
467   Вызывает EnableLogHook()
470 Вызывает LogHooks.Add(FLogHookEntry{MoveTemp(InHookFunc), InMatchStr, InHookType, HookID})
472 Возвращает HookID
```

<a id="sym-535694"></a>

## UE::NUT::FLogHookManager::RemoveLogHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 475 · function

```
void UE::NUT::FLogHookManager::RemoveLogHook(FLogHookID InHookID)
```

AST · строки 475–489

```
477 Цикл — for (int32 i=0; i<LogHooks.Num(); i++)
479   Если (LogHooks[i].HookID == InHookID)
481     Вызывает LogHooks.RemoveAt(InHookID)
485 Если (LogHooks.Num() == 0)
487   Вызывает DisableLogHook()
```

<a id="sym-535695"></a>

## UE::NUT::FLogHookManager::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 491 · function

```
void UE::NUT::FLogHookManager::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 491–515

```
493 Если (!bWithinLogSerialize)
495   Объявляет — TGuardValue<bool> SerializeGuard(bWithinLogSerialize, true);
497   Перебор — for (const FLogHookEntry& CurEntry : LogHooks)
499     Если (CurEntry.HookType == ELogHookType::Full)
501       Если (CurEntry.LogMatch == Data)
503         Вызывает CurEntry.HookFunc(Data, Verbosity, Category)
506     Иначе
508       Если (FCString::Stristr(Data, *CurEntry.LogMatch) != nullptr)
510         Вызывает CurEntry.HookFunc(Data, Verbosity, Category)
```

<a id="sym-535696"></a>

## UE::NUT::FLogHookManager::EnableLogHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 517 · function

```
void UE::NUT::FLogHookManager::EnableLogHook()
```

AST · строки 517–523

```
519 Если (!GLog->IsRedirectingTo(this))
521   Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-535697"></a>

## UE::NUT::FLogHookManager::DisableLogHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 525 · function

```
void UE::NUT::FLogHookManager::DisableLogHook()
```

AST · строки 525–531

```
527 Если (GLog != nullptr)
529   Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-535698"></a>

## UE::NUT::FLogTraceManager::~FLogTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 538 · function

```
UE::NUT::FLogTraceManager::~FLogTraceManager()
```

Передаёт управление ClearHooks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает ClearHooks()
```

<a id="sym-535699"></a>

## UE::NUT::FLogTraceManager::AddLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 543 · function

```
void UE::NUT::FLogTraceManager::AddLogTrace(FString LogLine,ELogTraceFlags TraceFlags)
```

AST · строки 543–604

```
545 Объявляет — using namespace UE::NUT;
547 Объявляет — const bool bPartial = EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Partial);
549 Если (!bPartial && !EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Full))
551   Вызывает UE_LOGF(LogUnitTest, Warning, "AddLogTrace: Should specify either ELogTraceFlags::Full or ELogTraceFlags::Partial. Enabling 'Full'.")
553   Обновляет TraceFlags операцией |= с ELogTraceFlags::Full
555 Иначе
555   Если (bPartial && EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Full))
557     Вызывает UE_LOGF(LogUnitTest, Warning, "AddLogTrace: Specified both ELogTraceFlags::Full and ELogTraceFlags::Partial. Defaulting to 'Partial'.")
559     Обновляет TraceFlags операцией &= с ~ELogTraceFlags::Full
562 Объявляет — const bool bDumpTrace = EnumHasAnyFlags(TraceFlags, ELogTraceFlags::DumpTrace);
563 Объявляет — const bool bDebugTrace = EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Debug);
565 Вызывает UE_LOGF(LogUnitTest, Log, "Adding %lslog trace for line: %ls (DumpTrace: %i, Debug: %i)", (bPartial ? TEXT("partial ") : TEXT("")), ToCStr(LogLine), (int32)bDumpTrace, (int32)bDebugTrace)
569 Если (GLogHookManager != nullptr)
571   Объявляет — FLogHook HookFunc = [LogLine, TraceFlags](const TCHAR* Data, ELogVerbosity::Type Verbosity, const class FName& Category) { FScopedIncrementTraceIgnoreDepth ScopedTraceIgnore(GTraceManager, 2); if (EnumHasAnyFlags(TraceFlags, ELogTraceFlags::DumpTrace)) { GTraceManager->TraceAndDump(LogLine); } else { GTraceManager->AddTrace(LogLine); } if (EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Debug)) { // Careful - you're about to crash unless you hit 'Continue' before you hit 'Stop Debugging' UE_DEBUG_BREAK(); } };
591   Объявляет — FLogHookID HookID = GLogHookManager->AddLogHook(MoveTemp(HookFunc), LogLine, (bPartial ? ELogHookType::Partial : ELogHookType::Full));
593   Вызывает HookIDs.Add(HookID)
595   Если (!HookMap.Contains(LogLine))
597     Вызывает HookMap.Add(LogLine, HookID)
600 Иначе
602   Вызывает UE_LOGF(LogUnitTest, Warning, "Error adding log trace, GLogHookManager is not set.")
```

<a id="sym-535700"></a>

## UE::NUT::FLogTraceManager::AddLogTrace::__anonaf7afce00102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 572 · function

```
UE::NUT::FLogTraceManager::AddLogTrace::__anonaf7afce00102(const TCHAR* Data, ELogVerbosity::Type Verbosity, const class FName& Category)
```

Лямбда AST · строки 572–589

```
571 Захват лямбды — [LogLine, TraceFlags]
573 Объявляет — FScopedIncrementTraceIgnoreDepth ScopedTraceIgnore(GTraceManager, 2);
575 Если (EnumHasAnyFlags(TraceFlags, ELogTraceFlags::DumpTrace))
577   Вызывает GTraceManager->TraceAndDump(LogLine)
579 Иначе
581   Вызывает GTraceManager->AddTrace(LogLine)
584 Если (EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Debug))
587   Вызывает UE_DEBUG_BREAK()
```

<a id="sym-535701"></a>

## UE::NUT::FLogTraceManager::ClearLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 606 · function

```
void UE::NUT::FLogTraceManager::ClearLogTrace(FString LogLine,bool bDump)
```

AST · строки 606–626

```
608 Вызывает UE_LOGF(LogUnitTest, Log, "Clearing log trace for line: %ls", ToCStr(LogLine))
610 Объявляет — FLogHookID HookID = INDEX_NONE;
612 Если (HookMap.RemoveAndCopyValue(LogLine, HookID))
614   Вызывает HookIDs.Remove(HookID)
615   Вызывает GLogHookManager->RemoveLogHook(HookID)
617   Если (bDump)
619     Вызывает GTraceManager->Dump(LogLine, false, false)
621   Иначе
623     Вызывает GTraceManager->Clear(LogLine)
```

<a id="sym-535702"></a>

## UE::NUT::FLogTraceManager::ClearAll

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 628 · function

```
void UE::NUT::FLogTraceManager::ClearAll(bool bDump)
```

AST · строки 628–650

```
630 Вызывает UE_LOGF(LogUnitTest, Log, "Clearing all log traces.")
632 Если (bDump)
634   Цикл — for (TMap<FString, FLogHookID>::TConstIterator It(HookMap); It; ++It)
636     Объявляет — const FString& CurLogLine = It.Key();
638     Если (GTraceManager->ContainsTrace(CurLogLine))
640       Вызывает GTraceManager->Dump(CurLogLine, false, false)
642     Иначе
644       Вызывает UE_LOGF(LogUnitTest, Log, "No stack traces for log trace: %ls", ToCStr(CurLogLine))
649 Вызывает ClearHooks()
```

<a id="sym-535703"></a>

## UE::NUT::FLogTraceManager::ClearHooks

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 652 · function

```
void UE::NUT::FLogTraceManager::ClearHooks()
```

AST · строки 652–664

```
654 Если (GLogHookManager != nullptr)
656   Перебор — for (FLogHookID HookID : HookIDs)
658     Вызывает GLogHookManager->RemoveLogHook(HookID)
662 Вызывает HookIDs.Empty()
663 Вызывает HookMap.Empty()
```

<a id="sym-535704"></a>

## UE::NUT::FLogCommandManager::~FLogCommandManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 671 · function

```
UE::NUT::FLogCommandManager::~FLogCommandManager()
```

Передаёт управление ClearHooks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает ClearHooks()
```

<a id="sym-535705"></a>

## UE::NUT::FLogCommandManager::AddLogCommand

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 676 · function

```
void UE::NUT::FLogCommandManager::AddLogCommand(FString LogLine,FString Command)
```

AST · строки 676–699

```
678 Если (GLogHookManager != nullptr)
680   Вызывает UE_LOGF(LogUnitTest, Log, "Adding log command '%ls' for line: %ls", ToCStr(Command), ToCStr(LogLine))
682   Объявляет — FLogHook HookFunc = [Command](const TCHAR* Data, ELogVerbosity::Type Verbosity, const class FName& Category) { GEngine->Exec(NUTUtil::GetPrimaryWorld(), *Command); };
687   Объявляет — FLogCommandEntry NewEntry;
689   Записывает в NewEntry.LogLine значение LogLine
690   Записывает в NewEntry.Command значение Command
691   Записывает в NewEntry.HookID значение GLogHookManager->AddLogHook(MoveTemp(HookFunc), LogLine)
693   Вызывает LogCommands.Add(MoveTemp(NewEntry))
695 Иначе
697   Вызывает UE_LOGF(LogUnitTest, Warning, "Error adding log command, GLogHookManager is not set.")
```

<a id="sym-535706"></a>

## UE::NUT::FLogCommandManager::AddLogCommand::__anonaf7afce00202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 683 · function

```
UE::NUT::FLogCommandManager::AddLogCommand::__anonaf7afce00202(const TCHAR* Data, ELogVerbosity::Type Verbosity, const class FName& Category)
```

Лямбда AST · строки 683–685

```
682 Захват лямбды — [Command]
684 Вызывает GEngine->Exec(NUTUtil::GetPrimaryWorld(), *Command)
```

<a id="sym-535707"></a>

## UE::NUT::FLogCommandManager::RemoveByLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 701 · function

```
void UE::NUT::FLogCommandManager::RemoveByLog(FString LogLine)
```

AST · строки 701–719

```
703 Цикл — for (int32 i=0; i<LogCommands.Num(); i++)
705   Объявляет — const FLogCommandEntry& CurEntry = LogCommands[i];
707   Если (CurEntry.LogLine == LogLine)
709     Если (GLogHookManager != nullptr)
711       Вызывает GLogHookManager->RemoveLogHook(CurEntry.HookID)
714     Вызывает LogCommands.RemoveAt(i)
716     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-535708"></a>

## UE::NUT::FLogCommandManager::RemoveByCommand

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 721 · function

```
void UE::NUT::FLogCommandManager::RemoveByCommand(FString Command)
```

AST · строки 721–739

```
723 Цикл — for (int32 i=0; i<LogCommands.Num(); i++)
725   Объявляет — const FLogCommandEntry& CurEntry = LogCommands[i];
727   Если (CurEntry.Command == Command)
729     Если (GLogHookManager != nullptr)
731       Вызывает GLogHookManager->RemoveLogHook(CurEntry.HookID)
734     Вызывает LogCommands.RemoveAt(i)
736     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-535709"></a>

## UE::NUT::FLogCommandManager::ClearHooks

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 741 · function

```
void UE::NUT::FLogCommandManager::ClearHooks()
```

AST · строки 741–752

```
743 Если (GLogHookManager != nullptr)
745   Перебор — for (const FLogCommandEntry& CurEntry : LogCommands)
747     Вызывает GLogHookManager->RemoveLogHook(CurEntry.HookID)
751 Вызывает LogCommands.Empty()
```

<a id="sym-535710"></a>

## FLogStackTraceManager::~FLogStackTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 762 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLogStackTraceManager::~FLogStackTraceManager()
```

AST · строки 762–768

```
764 Если (GLog != nullptr)
766   Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-535711"></a>

## FLogStackTraceManager::AddLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 770 · function

```
void FLogStackTraceManager::AddLogTrace(FString LogLine,ELogTraceFlags TraceFlags)
```

AST · строки 770–825

```
772 Объявляет — const bool bPartial = EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Partial);
774 Если (!bPartial && !EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Full))
776   Вызывает UE_LOGF(LogUnitTest, Warning, "AddLogTrace: Should specify either ELogTraceFlags::Full or ELogTraceFlags::Partial. Enabling 'Full'.")
778   Обновляет TraceFlags операцией |= с ELogTraceFlags::Full
780 Иначе
780   Если (bPartial && EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Full))
782     Вызывает UE_LOGF(LogUnitTest, Warning, "AddLogTrace: Specified both ELogTraceFlags::Full and ELogTraceFlags::Partial. Defaulting to 'Partial'.")
784     Обновляет TraceFlags операцией &= с ~ELogTraceFlags::Full
787 Объявляет — const bool bDumpTrace = EnumHasAnyFlags(TraceFlags, ELogTraceFlags::DumpTrace);
788 Объявляет — const bool bDebugTrace = EnumHasAnyFlags(TraceFlags, ELogTraceFlags::Debug);
790 Вызывает UE_LOGF(LogUnitTest, Log, "Adding %lslog trace for line: %ls (DumpTrace: %i, Debug: %i)", (bPartial ? TEXT("partial ") : TEXT("")), *LogLine, (int32)bDumpTrace, (int32)bDebugTrace)
794 Если (!GLog->IsRedirectingTo(this))
796   Вызывает GLog->AddOutputDevice(this)
799 Объявляет — FLogTraceEntry CurEntry;
801 Записывает в CurEntry.LogLine значение LogLine
802 Записывает в CurEntry.TraceFlags значение TraceFlags
805 Объявляет — auto MatchLogLine = [&](const FLogTraceEntry& InEntry) { return InEntry.LogLine == LogLine; };
811 Если (bPartial)
813   Если (!PartialMatches.ContainsByPredicate(MatchLogLine))
815     Вызывает PartialMatches.Add(CurEntry)
818 Иначе
820   Если (!ExactMatches.ContainsByPredicate(MatchLogLine))
822     Вызывает ExactMatches.Add(CurEntry)
```

<a id="sym-535712"></a>

## FLogStackTraceManager::AddLogTrace::__anonaf7afce00302

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 807 · function

```
FLogStackTraceManager::AddLogTrace::__anonaf7afce00302(const FLogTraceEntry& InEntry)
```

Лямбда AST · строки 807–809

```
806 Захват лямбды — [&]
808 Возвращает InEntry.LogLine == LogLine
```

<a id="sym-535713"></a>

## FLogStackTraceManager::ClearLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 827 · function

```
void FLogStackTraceManager::ClearLogTrace(FString LogLine,bool bDump)
```

AST · строки 827–867

```
829 Вызывает UE_LOGF(LogUnitTest, Log, "Clearing log trace for line: %ls", *LogLine)
831 Объявляет — auto MatchLogLine = [&](const FLogTraceEntry& CurEntry) { return CurEntry.LogLine == LogLine; };
837 Объявляет — int32 ExactIdx = ExactMatches.IndexOfByPredicate(MatchLogLine);
838 Объявляет — int32 PartialIdx = PartialMatches.IndexOfByPredicate(MatchLogLine);
840 Если (ExactIdx != INDEX_NONE)
842   Вызывает ExactMatches.RemoveAt(ExactIdx)
845 Если (PartialIdx != INDEX_NONE)
847   Вызывает PartialMatches.RemoveAt(PartialIdx)
851 Если (PartialIdx != INDEX_NONE || ExactIdx != INDEX_NONE)
853   Если (bDump)
855     Вызывает GTraceManager->Dump(LogLine, false, false)
857   Иначе
859     Вызывает GTraceManager->Clear(LogLine)
863 Если (PartialMatches.Num() == 0 && ExactMatches.Num() == 0)
865   Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-535714"></a>

## FLogStackTraceManager::ClearLogTrace::__anonaf7afce00402

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 833 · function

```
FLogStackTraceManager::ClearLogTrace::__anonaf7afce00402(const FLogTraceEntry& CurEntry)
```

Лямбда AST · строки 833–835

```
832 Захват лямбды — [&]
834 Возвращает CurEntry.LogLine == LogLine
```

<a id="sym-535715"></a>

## FLogStackTraceManager::ClearAll

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 869 · function

```
void FLogStackTraceManager::ClearAll(bool bDump)
```

AST · строки 869–904

```
871 Вызывает UE_LOGF(LogUnitTest, Log, "Clearing all log traces.")
873 Если (bDump)
875   Перебор — for (const FLogTraceEntry& CurEntry : ExactMatches)
877     Если (GTraceManager->ContainsTrace(CurEntry.LogLine))
879       Вызывает GTraceManager->Dump(CurEntry.LogLine, false, false)
881     Иначе
883       Вызывает UE_LOGF(LogUnitTest, Log, "No stack traces for log trace: %ls", *CurEntry.LogLine)
887   Перебор — for (auto CurEntry : PartialMatches)
889     Если (GTraceManager->ContainsTrace(CurEntry.LogLine))
891       Вызывает GTraceManager->Dump(CurEntry.LogLine, false, false)
893     Иначе
895       Вызывает UE_LOGF(LogUnitTest, Log, "No stack traces for (partial) log trace: %ls", *CurEntry.LogLine)
900 Вызывает ExactMatches.Empty()
901 Вызывает PartialMatches.Empty()
903 Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-535716"></a>

## FLogStackTraceManager::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 906 · function

```
void FLogStackTraceManager::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 906–950

```
908 Объявляет — static bool bWithinLogTrace = false;
910 Если (!bWithinLogTrace)
912   Объявляет — auto CheckCurEntry = [](const FLogTraceEntry& CurEntry) { bWithinLogTrace = true; if (EnumHasAnyFlags(CurEntry.TraceFlags, ELogTraceFlags::DumpTrace)) { GTraceManager->TraceAndDump(CurEntry.LogLine); } else { GTraceManager->AddTrace(CurEntry.LogLine); } if (EnumHasAnyFlags(CurEntry.TraceFlags, ELogTraceFlags::Debug)) { // Careful - you're about to crash unless you hit 'Continue' before you hit 'Stop Debugging' UE_DEBUG_BREAK(); } bWithinLogTrace = false; };
934   Перебор — for (const FLogTraceEntry& CurEntry : ExactMatches)
936     Если (CurEntry.LogLine == Data)
938       Вызывает CheckCurEntry(CurEntry)
942   Перебор — for (const FLogTraceEntry& CurEntry : PartialMatches)
944     Если (FCString::Stristr(Data, *CurEntry.LogLine) != nullptr)
946       Вызывает CheckCurEntry(CurEntry)
```

<a id="sym-535717"></a>

## FLogStackTraceManager::Serialize::__anonaf7afce00502

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 913 · function

```
FLogStackTraceManager::Serialize::__anonaf7afce00502(const FLogTraceEntry& CurEntry)
```

Лямбда AST · строки 913–932

```
912 Захват лямбды — []
914 Записывает в bWithinLogTrace значение true
916 Если (EnumHasAnyFlags(CurEntry.TraceFlags, ELogTraceFlags::DumpTrace))
918   Вызывает GTraceManager->TraceAndDump(CurEntry.LogLine)
920 Иначе
922   Вызывает GTraceManager->AddTrace(CurEntry.LogLine)
925 Если (EnumHasAnyFlags(CurEntry.TraceFlags, ELogTraceFlags::Debug))
928   Вызывает UE_DEBUG_BREAK()
931 Записывает в bWithinLogTrace значение false
```

<a id="sym-535718"></a>

## NUTDebug::HexDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 959 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString NUTDebug::HexDump(const TArray<uint8> & InBytes,bool bDumpASCII,bool bDumpOffset)
```

AST с фрагментами · строки 959–1060

```
961 Объявляет — FString ReturnValue;
963 Если (bDumpOffset)
966   Обновляет ReturnValue операцией += с TEXT("Offset  ")
969   Обновляет ReturnValue операцией += с TEXT("  ")
972   Обновляет ReturnValue операцией += с TEXT("00 01 02 03  04 05 06 07  08 09 0A 0B  0C 0D 0E 0F")
974   Обновляет ReturnValue операцией += с LINE_TERMINATOR LINE_TERMINATOR
977 Цикл — for (int32 ByteRow=0; ByteRow<((InBytes.Num()-1) / 16)+1; ByteRow++)
979   Объявляет — FString HexRowStr;
980   Объявляет — FString ASCIIRowStr;
982   Цикл — for (int32 ByteColumn=0; ByteColumn<16; ByteColumn++)
984     Объявляет — int32 ByteElement = (ByteRow*16) + ByteColumn;
985     Объявляет — uint8 CurByte = (ByteElement < InBytes.Num() ? InBytes[ByteElement] : 0);
987     Если (ByteElement < InBytes.Num())
989       Обновляет HexRowStr операцией += с FString::Printf(TEXT("%02X"), CurByte)
992       Если (bDumpASCII)
994         Если (CurByte >= 0x20 && CurByte <= 0x7E)
996           Объявляет — TCHAR CurChar[2];
998           Записывает в CurChar[0] значение CurByte
999           Записывает в CurChar[1] значение 0
1001           Обновляет ASCIIRowStr операцией += с CurChar
1003         Иначе
1005           Обновляет ASCIIRowStr операцией += с TEXT(".")
1009     Иначе
1011       Обновляет HexRowStr операцией += с TEXT("  ")
1013       Если (bDumpASCII)
1015         Обновляет ASCIIRowStr операцией += с TEXT(" ")
1021     Если (ByteColumn < 15)
1023       Если (ByteColumn > 0 && ((ByteColumn + 1) % 4) == 0)
1025         Обновляет HexRowStr операцией += с TEXT("  ")
1027       Иначе
1029         Обновляет HexRowStr операцией += с TEXT(" ")
1036   Если (bDumpOffset)
1038     Обновляет ReturnValue операцией += с FString::Printf(TEXT("%08X"), ByteRow*16)
1041     Обновляет ReturnValue операцией += с TEXT("  ")
1045   Обновляет ReturnValue операцией += с HexRowStr
1048   Если (bDumpASCII)
1051     Обновляет ReturnValue операцией += с TEXT("  ")
1053     Обновляет ReturnValue операцией += с ASCIIRowStr
1056   Обновляет ReturnValue операцией += с LINE_TERMINATOR
1059 Возвращает ReturnValue
```

<a id="sym-535719"></a>

## NUTDebug::BitDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilDebug.cpp, строка 1062 · function

```
FString NUTDebug::BitDump(const TArray<uint8> & InBytes,bool bDumpOffset,bool bLSBFirst)
```

AST с фрагментами · строки 1062–1139

```
1064 Объявляет — FString ReturnValue;
1066 Если (bDumpOffset)
1069   Обновляет ReturnValue операцией += с TEXT("Offset  ")
1072   Обновляет ReturnValue операцией += с TEXT("  ")
1075   Обновляет ReturnValue операцией += с TEXT("      00       01       02       03        04       05       06       07")
1077   Обновляет ReturnValue операцией += с LINE_TERMINATOR LINE_TERMINATOR
1080 Цикл — for (int32 ByteRow=0; ByteRow<((InBytes.Num()-1) / 8)+1; ByteRow++)
1082   Объявляет — FString BitRowStr;
1084   Цикл — for (int32 ByteColumn=0; ByteColumn<8; ByteColumn++)
1086     Объявляет — int32 ByteElement = (ByteRow*8) + ByteColumn;
1087     Объявляет — uint8 CurByte = (ByteElement < InBytes.Num() ? InBytes[ByteElement] : 0);
1089     Если (ByteElement < InBytes.Num())
1091       Если (bLSBFirst)
1093         Обновляет BitRowStr операцией += с FString::Printf(TEXT("%u%u%u%u%u%u%u%u"), !!(CurByte & 0x01), !!(CurByte & 0x02), !!(CurByte & 0x04), !!(CurByte & 0x08), !!(CurByte & 0x10), !!(CurByte & 0x20), !!(CurByte & 0x40), !!(CurByte & 0x80))
1097       Иначе
1099         Обновляет BitRowStr операцией += с FString::Printf(TEXT("%u%u%u%u%u%u%u%u"), !!(CurByte & 0x80), !!(CurByte & 0x40), !!(CurByte & 0x20), !!(CurByte & 0x10), !!(CurByte & 0x08), !!(CurByte & 0x04), !!(CurByte & 0x02), !!(CurByte & 0x01))
1104     Иначе
1106       Обновляет BitRowStr операцией += с TEXT("  ")
1111     Если (ByteColumn < 7)
1113       Если (ByteColumn > 0 && ((ByteColumn + 1) % 4) == 0)
1115         Обновляет BitRowStr операцией += с TEXT("  ")
1117       Иначе
1119         Обновляет BitRowStr операцией += с TEXT(" ")
1126   Если (bDumpOffset)
1128     Обновляет ReturnValue операцией += с FString::Printf(TEXT("%08X"), ByteRow*8)
1131     Обновляет ReturnValue операцией += с TEXT("  ")
1135   Обновляет ReturnValue операцией += с BitRowStr + LINE_TERMINATOR
1138 Возвращает ReturnValue
```

<a id="sym-535720"></a>

## FFrameProfiler::Start

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilProfiler.cpp, строка 15 · function

```
void FFrameProfiler::Start()
```

AST · строки 15–26

```
17 Если (!bActive)
19   Записывает в bActive значение true
20   Вызывает StatsPrimaryEnableAdd()
22   Объявляет — const FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
24   Записывает в OnNewFrameDelegateHandle значение Stats.NewFrameDelegate.AddRaw(this, &FFrameProfiler::OnNewFrame)
```

<a id="sym-535721"></a>

## FFrameProfiler::Stop

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilProfiler.cpp, строка 28 · function

```
void FFrameProfiler::Stop()
```

AST · строки 28–43

```
30 Если (bActive)
32   Объявляет — const FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
34   Вызывает Stats.NewFrameDelegate.Remove(OnNewFrameDelegateHandle)
36   Вызывает StatsPrimaryEnableSubtract()
37   Записывает в bActive значение false
41   Операция — delete this
```

<a id="sym-535722"></a>

## FFrameProfiler::OnNewFrame

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilProfiler.cpp, строка 45 · function

```
void FFrameProfiler::OnNewFrame(int64 Frame)
```

AST · строки 45–103

```
47 Объявляет — const FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
48 Объявляет — TArray<FStatMessage> const& StatHistory = Stats.GetCondensedHistory(Frame);
50 Объявляет — TArray<FStatMessage> TargetStats = StatHistory.FilterByPredicate( [&](const FStatMessage& CurElement) { return CurElement.NameAndInfo.GetShortName() == TargetEvent; });
57 Объявляет — int64 TotalFrameTime = 0;
59 Если (TargetStats.Num() > 0)
61   Записывает в TotalFrameTime значение Stats.GetFastThreadFrameTime(Frame, EThreadType::Game)
65 Если (TotalFrameTime > 0)
68   Объявляет — int64 TotalDuration = 0;
70   Цикл — for (int i=0; i<TargetStats.Num(); i++)
72     Объявляет — FStatMessage& CurMsg = TargetStats[i];
75     Вызывает check(CurMsg.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
77     Обновляет TotalDuration операцией += с CurMsg.GetValue_Duration()
81   Объявляет — float FramePercent = (float)((TotalDuration * 10000) / TotalFrameTime) * 0.01f;
83   Ветка препроцессора — #if 0
84     Вызывает UE_LOGF(LogUnitTest, Log, "Targeted stat found: Duration: %u, FrameTime: %f", TotalDuration, FramePercent)
88     Вызывает UE_LOGF(LogUnitTest, Log, "TotalFrametime: %llu, Duration: %u", TotalFrameTime, TotalDuration)
92   Если ((FramePercent - (float)FramePercentThreshold) > 0.f)
95     Вызывает UE_LOGF(LogUnitTest, Log, "Detected event '%ls' breaching FramePercentThreshold (%u).", *TargetEvent.ToString(), FramePercentThreshold)
98     Вызывает Stop()
```

<a id="sym-535723"></a>

## FFrameProfiler::OnNewFrame::__anonb40b0b1c0102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilProfiler.cpp, строка 52 · function

```
FFrameProfiler::OnNewFrame::__anonb40b0b1c0102(const FStatMessage& CurElement)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [&]
53 Возвращает CurElement.NameAndInfo.GetShortName() == TargetEvent
```

<a id="sym-535724"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 34 · function

```
FVMReflection::FVMReflection()
```

AST · строки 34–48

```
35 Инициализирует — : BaseAddress(nullptr) , FieldAddress(nullptr) , bVerifiedFieldType(false) , bSkipFieldVerification(false) , bSetArrayElement(false) , bNextActionMustBeCast(false) , bIsError(false) , NextActionError() , bOutError(nullptr) , History() , OutHistoryPtr(nullptr) , WarnLevel(EVMRefWarning::Warn)
47 Пустое тело функции.
```

<a id="sym-535725"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 50 · function

```
FVMReflection::FVMReflection(UObject * InBaseObject,EVMRefWarning InWarnLevel)
```

AST · строки 50–67

```
51 Инициализирует — : FVMReflection()
53 Записывает в WarnLevel значение InWarnLevel
55 Если (InBaseObject != nullptr)
57   Записывает в BaseAddress значение InBaseObject
58   Записывает в FieldInstance значение InBaseObject->GetClass()
60 Иначе
62   Записывает в BaseAddress значение nullptr
63   Записывает в FieldInstance значение FFieldVariant()
65   Вызывает SetError(TEXT("Bad InBaseObject in constructor"))
```

<a id="sym-535726"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 69 · function

```
FVMReflection::FVMReflection(FStructOnScope & InStruct,EVMRefWarning InWarnLevel)
```

AST · строки 69–88

```
70 Инициализирует — : FVMReflection()
72 Записывает в WarnLevel значение InWarnLevel
74 Объявляет — const UStruct* TargetStruct = (InStruct.IsValid() ? InStruct.GetStruct() : nullptr);
76 Если (TargetStruct != nullptr)
78   Записывает в BaseAddress значение InStruct.GetStructMemory()
79   Записывает в FieldInstance значение const_cast<UStruct*>(TargetStruct)
81 Иначе
83   Записывает в BaseAddress значение nullptr
84   Записывает в FieldInstance значение FFieldVariant()
86   Вызывает SetError(TEXT("Bad TargetStruct in constructor"))
```

<a id="sym-535727"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 90 · function

```
FVMReflection::FVMReflection(const FVMReflection & ToCopy)
```

AST · строки 90–105

```
91 Инициализирует — : BaseAddress(ToCopy.BaseAddress) , FieldInstance(ToCopy.FieldInstance) , FieldAddress(ToCopy.FieldAddress) , bVerifiedFieldType(ToCopy.bVerifiedFieldType) , bSkipFieldVerification(ToCopy.bSkipFieldVerification) , bSetArrayElement(ToCopy.bSetArrayElement) , bNextActionMustBeCast(ToCopy.bNextActionMustBeCast) , bIsError(ToCopy.bIsError) , NextActionError(ToCopy.NextActionError) , bOutError(NULL) , History() , OutHistoryPtr(nullptr) , WarnLevel(EVMRefWarning::Warn)
104 Пустое тело функции.
```

<a id="sym-535728"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 107 · function

```
FVMReflection::FVMReflection(FFuncReflection & InFuncRefl,EVMRefWarning InWarnLevel)
```

AST · строки 107–111

```
108 Инициализирует — : FVMReflection(InFuncRefl.ParmsRefl)
110 Записывает в WarnLevel значение InWarnLevel
```

<a id="sym-535729"></a>

## FVMReflection::operator =

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 113 · function

```
FVMReflection & FVMReflection::operator =(const FVMReflection & ToCopy)
```

Границы Ctags · строки 113–117

```
115 Вызывает UNIT_ASSERT(FString(TEXT("This should never be called.")) == TEXT(""))
116 Возвращает *this
```

<a id="sym-535730"></a>

## FVMReflection::operator ->*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 119 · function

```
FVMReflection & FVMReflection::operator ->*(FString PropertyName)
```

Границы Ctags · строки 119–263

```
121 Объявляет — FString CurOperation = FString::Printf(TEXT("->*\"%s\""), *PropertyName);
123 Вызывает NotifyOperator(CurOperation)
124 Вызывает AddHistory(CurOperation)
126 Если (!bIsError && FieldInstance.IsValid())
136   Если (FieldInstance.IsA(UClass::StaticClass()))
138     Объявляет — const UClass* ClassInstance = Cast<UClass>(FieldInstance.ToUObject());
139     Объявляет — FProperty* FoundProperty = FindFProperty<FProperty>(ClassInstance, *PropertyName);
141     Если (FoundProperty != nullptr)
143       Записывает в FieldInstance значение FoundProperty
144       Вызывает SetFieldAddress(FoundProperty->ContainerPtrToValuePtr<void>(BaseAddress))
146     Иначе
148       Объявляет — FString Error = FString::Printf(TEXT("Property '%s' not found in class '%s'"), *PropertyName, (ClassInstance != nullptr ? *ClassInstance->GetFullName() : TEXT("nullptr")));
151       Вызывает SetError(Error)
155   Иначе
155     Если (FieldInstance.IsA(UStruct::StaticClass()))
157       Если (!IsPropertyArray() || (bVerifiedFieldType && bSetArrayElement))
159         Объявляет — const UStruct* InnerStruct = Cast<UStruct>(FieldInstance.ToUObject());
160         Объявляет — FProperty* FoundProperty = (InnerStruct != nullptr ? FindFProperty<FProperty>(InnerStruct, *PropertyName) : nullptr);
162         Если (FoundProperty != nullptr)
164           Записывает в FieldInstance значение FoundProperty
165           Вызывает SetFieldAddress(FoundProperty->ContainerPtrToValuePtr<void>(BaseAddress))
167         Иначе
169           Объявляет — FString Error = FString::Printf(TEXT("Property '%s' not found in struct '%s'"), *PropertyName, (InnerStruct != nullptr ? *InnerStruct->GetFullName() : TEXT("nullptr")));
172           Вызывает SetError(Error)
175       Иначе
175         Если (!bVerifiedFieldType)
177           Вызывает SetError(TEXT("Can't access struct array without verifying array type."))
179         Иначе
181           Вызывает SetError(TEXT("Can't access struct array without selecting element."))
195   Объявляет — static const TArray<FFieldClass*> SupportedTypes = TArrayBuilder<FFieldClass*>() //.Add(UClass::StaticClass()) .Add(FByteProperty::StaticClass()) .Add(FEnumProperty::StaticClass()) .Add(FUInt16Property::StaticClass()) .Add(FUInt32Property::StaticClass()) .Add(FUInt64Property::StaticClass()) .Add(FInt8Property::StaticClass()) .Add(FInt16Property::StaticClass()) .Add(FIntProperty::StaticClass()) .Add(FInt64Property::StaticClass()) .Add(FFloatProperty::StaticClass()) .Add(FDoubleProperty::StaticClass()) .Add(FBoolProperty::StaticClass()) .Add(FNameProperty::StaticClass()) .Add(FStrProperty::StaticClass()) .Add(FTextProperty::StaticClass()) .Add(FArrayProperty::StaticClass());
214   Объявляет — auto IsSupportedType = [&](const FFieldClass* InClass) { return SupportedTypes.ContainsByPredicate( [&](FFieldClass* CurEntry) { return InClass->IsChildOf(CurEntry); }); };
227   Если (IsPropertyObject())
229     Вызывает ProcessObjectProperty()
233   Иначе
233     Если (FieldInstance.IsA(FStructProperty::StaticClass()))
235       Вызывает ProcessStructProperty()
237     Иначе
239       Объявляет — FString UnsupportedFieldClassName;
240       Если (FieldInstance.ToUObject() && !FieldInstance.ToUObject()->IsA(UClass::StaticClass()))
242         Записывает в UnsupportedFieldClassName значение FieldInstance.ToUObject()->GetClass()->GetFullName()
244       Иначе
244         Если (FieldInstance.ToField() && !IsSupportedType(FieldInstance.ToField()->GetClass()))
246           Записывает в UnsupportedFieldClassName значение FieldInstance.ToField()->GetClass()->GetName()
248       Если (!UnsupportedFieldClassName.IsEmpty())
250         Объявляет — FString Error = FString::Printf(TEXT("Support for field type '%s' has not been implemented."), *UnsupportedFieldClassName);
253         Вызывает SetError(Error)
257 Иначе
257   Если (!bIsError && !FieldInstance.IsValid())
259     Вызывает SetError(TEXT("FieldInstance is nullptr"))
262 Возвращает *this
```

<a id="sym-535731"></a>

## FVMReflection::operator ->*::__anon4c0c4ec40102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 216 · function

```
FVMReflection::operator ->*::__anon4c0c4ec40102(const FFieldClass* InClass)
```

Лямбда AST · строки 216–222

```
215 Захват лямбды — [&]
217 Возвращает SupportedTypes.ContainsByPredicate( [&](FFieldClass* CurEntry) { return InClass->IsChildOf(CurEntry); })
```

<a id="sym-535732"></a>

## FVMReflection::operator ->*::__anon4c0c4ec40102::__anon4c0c4ec40202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 219 · function

```
FVMReflection::operator ->*::__anon4c0c4ec40102::__anon4c0c4ec40202(FFieldClass* CurEntry)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [&]
220 Возвращает InClass->IsChildOf(CurEntry)
```

<a id="sym-535733"></a>

## FVMReflection::operator []

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 265 · function

```
FVMReflection & FVMReflection::operator [](int32 ArrayElement)
```

Границы Ctags · строки 265–345

```
267 Объявляет — FString CurOperation = FString::Printf(TEXT("[%i]"), ArrayElement);
269 Вызывает NotifyOperator(CurOperation)
270 Вызывает AddHistory(CurOperation)
272 Объявляет — const FProperty* FieldProp = CastField<FProperty>(FieldInstance.ToField());
273 Объявляет — const FArrayProperty* ArrayProp = CastField<FArrayProperty>(FieldInstance.ToField());
275 Если (!bIsError && FieldProp != nullptr && FieldAddress != nullptr && !bSetArrayElement)
278   Если (FieldProp->ArrayDim > 1)
280     Если (ArrayElement >= 0 && ArrayElement < FieldProp->ArrayDim)
282       Вызывает SetFieldAddress(FieldProp->ContainerPtrToValuePtr<void>(BaseAddress, ArrayElement), true)
284     Иначе
286       Вызывает SetError(FString::Printf(TEXT("Tried to access array element '%i' of '%i'."), ArrayElement, FieldProp->ArrayDim))
290   Иначе
290     Если (ArrayProp != nullptr)
292       Объявляет — FScriptArrayHelper DynArray(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(BaseAddress));
294       Если (ArrayElement >= 0 && ArrayElement < DynArray.Num())
297         Записывает в FieldInstance значение ArrayProp->Inner
299         Вызывает SetFieldAddress(DynArray.GetRawPtr(ArrayElement), true)
301       Иначе
303         Вызывает SetError(FString::Printf(TEXT("Tried to access array element '%i' of '%i'."), ArrayElement, FieldProp->ArrayDim))
306     Иначе
308       Вызывает SetError(FString::Printf(TEXT("Property '%s' is not an array."), *FieldProp->GetName()))
314   Если (IsPropertyObject())
316     Вызывает ProcessObjectProperty()
319   Иначе
319     Если (FieldInstance.IsA(FStructProperty::StaticClass()))
321       Вызывает ProcessStructProperty()
324 Иначе
324   Если (!bIsError)
326     Если (!FieldInstance.IsValid())
328       Вызывает SetError(TEXT("FieldInstance is nullptr."))
330     Иначе
330       Если (FieldProp == nullptr)
332         Вызывает SetError(FString::Printf(TEXT("Field '%s' is not a property."), *FieldInstance.GetName()))
334       Иначе
334         Если (FieldAddress == nullptr)
336           Вызывает SetError(TEXT("FieldAddress is nullptr (should already be pointing to base property address)."))
338         Иначе
340           Вызывает SetError(TEXT("Array element was already set."))
344 Возвращает *this
```

<a id="sym-535734"></a>

## FVMReflection::operator []

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 347 · function

```
FVMReflection & FVMReflection::operator [](const ANSICHAR * InFieldType)
```

Границы Ctags с фрагментами · строки 347–556

```
349 Объявляет — FString ExpectedFieldType = ANSI_TO_TCHAR(InFieldType);
350 Объявляет — FString CurOperation = FString::Printf(TEXT("[\"%s\"]"), *ExpectedFieldType);
352 Вызывает NotifyOperator(CurOperation)
353 Вызывает AddHistory(CurOperation)
355 Объявляет — FProperty* FieldProp = CastField<FProperty>(FieldInstance.ToField());
356 Объявляет — FArrayProperty* ArrayProp = CastField<FArrayProperty>(FieldProp);
357 Объявляет — UStruct* StructField = Cast<UStruct>(FieldInstance.ToUObject());
359 Если (!bIsError && FieldInstance.IsValid() && FieldAddress != nullptr && !bVerifiedFieldType)
361   Объявляет — FFieldVariant ActualFieldType;
362   Объявляет — FString ActualFieldTypeStr = TEXT("");
363   Объявляет — const TCHAR* CheckType = TEXT("");
366   Если (FieldProp != nullptr && FieldProp->ArrayDim > 1)
368     Записывает в ActualFieldType значение FieldProp
369     Записывает в CheckType значение TEXT("array")
372   Иначе
372     Если (ArrayProp != nullptr)
374       Записывает в ActualFieldType значение ArrayProp->Inner
375       Записывает в CheckType значение TEXT("array")
378     Иначе
378       Если (StructField != nullptr)
380         Записывает в ActualFieldType значение StructField
381         Записывает в CheckType значение TEXT("struct")
383       Иначе
385         Вызывает SetError(FString::Printf(TEXT("Property '%s' is not a %s."), *FieldInstance.GetName(), CheckType))
389   Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(ActualFieldType.ToField());
391   Если (StructProp != nullptr)
393     Записывает в ActualFieldType значение StructProp->Struct
394     Записывает в CheckType значение TEXT("struct array")
398   Если (ActualFieldType.IsValid())
400     Объявляет — bool bTypeValid = false;
402     Записывает в ActualFieldTypeStr значение ActualFieldType.GetClassName()
405     Операция — #define FIELD_TYPE_CHECK_FIRST(TypeString, TypeProperty) \ if (ExpectedFieldType == TypeString) \ { \ if (ActualFieldType.IsA(TypeProperty::StaticClass())) \ { \ bTypeValid = true; \ } \ }
414     Операция — #define FIELD_TYPE_CHECK(TypeString, TypeProperty) else FIELD_TYPE_CHECK_FIRST(TypeString, TypeProperty)
416     Вызывает FIELD_TYPE_CHECK_FIRST(TEXT("bool"), FBoolProperty)
417     Вызывает FIELD_TYPE_CHECK(TEXT("FName"), FNameProperty)
418     Вызывает FIELD_TYPE_CHECK(TEXT("uint8"), FByteProperty)
419     Вызывает FIELD_TYPE_CHECK(TEXT("double"), FDoubleProperty)
420     Вызывает FIELD_TYPE_CHECK(TEXT("float"), FFloatProperty)
421     Вызывает FIELD_TYPE_CHECK(TEXT("int16"), FInt16Property)
422     Вызывает FIELD_TYPE_CHECK(TEXT("int64"), FInt64Property)
423     Вызывает FIELD_TYPE_CHECK(TEXT("int8"), FInt8Property)
424     Вызывает FIELD_TYPE_CHECK(TEXT("int32"), FIntProperty)
425     Вызывает FIELD_TYPE_CHECK(TEXT("uint16"), FUInt16Property)
426     Вызывает FIELD_TYPE_CHECK(TEXT("uint32"), FUInt32Property)
427     Вызывает FIELD_TYPE_CHECK(TEXT("uint64"), FUInt64Property)
428     Вызывает FIELD_TYPE_CHECK(TEXT("FString"), FStrProperty)
429     Вызывает FIELD_TYPE_CHECK(TEXT("FText"), FTextProperty)
430     Ветка препроцессора — #if UENUM_REFL
431       Объявляет — else if (ActualFieldType.IsA(FEnumProperty::StaticClass()))
433       Объявляет — FProperty* UnderlyingActualFieldType = CastField<FEnumProperty>(ActualFieldType.ToField())->GetUnderlyingProperty();
434       Если (ExpectedFieldType == "uint8" && UnderlyingActualFieldType->IsA<FByteProperty>())
436         Записывает в bTypeValid значение true
438       Иначе
438         Если (ExpectedFieldType == "int16" && UnderlyingActualFieldType->IsA<FInt16Property>())
440           Записывает в bTypeValid значение true
442         Иначе
442           Если (ExpectedFieldType == "int64" && UnderlyingActualFieldType->IsA<FInt64Property>())
444             Записывает в bTypeValid значение true
446           Иначе
446             Если (ExpectedFieldType == "int8" && UnderlyingActualFieldType->IsA<FInt8Property>())
448               Записывает в bTypeValid значение true
450             Иначе
450               Если (ExpectedFieldType == "int32" && UnderlyingActualFieldType->IsA<FIntProperty>())
452                 Записывает в bTypeValid значение true
454               Иначе
454                 Если (ExpectedFieldType == "uint16" && UnderlyingActualFieldType->IsA<FUInt16Property>())
456                   Записывает в bTypeValid значение true
458                 Иначе
458                   Если (ExpectedFieldType == "uint32" && UnderlyingActualFieldType->IsA<FUInt32Property>())
460                     Записывает в bTypeValid значение true
462                   Иначе
462                     Если (ExpectedFieldType == "uint64" && UnderlyingActualFieldType->IsA<FUInt64Property>())
464                       Записывает в bTypeValid значение true
466                     Иначе
468                       Вызывает SetError(FString::Printf(TEXT("Tried to verify %s as being of type '%s', but it has underlying type '%s' instead."), CheckType, *ExpectedFieldType, *UnderlyingActualFieldType->GetClass()->GetName()))
474     Объявляет — else if (ExpectedFieldType.Len() > 2 && (ExpectedFieldType.Left(1) == TEXT("U") || ExpectedFieldType.Left(1) == TEXT("A")) && ExpectedFieldType.Right(1) == TEXT("*"))
478     Объявляет — FObjectPropertyBase* ObjProp = CastField<FObjectPropertyBase>(ActualFieldType.ToField());
480     Если (ObjProp != nullptr)
482       Объявляет — FString ClassName = ExpectedFieldType.Mid(1, ExpectedFieldType.Len()-2);
484       Записывает в ActualFieldTypeStr значение ObjProp->PropertyClass->GetName()
486       Если (ActualFieldTypeStr == ClassName)
488         Записывает в bTypeValid значение true
490       Иначе
492         Вызывает SetError(FString::Printf(TEXT("Expected object %s of type '%s', but got %s of type '%s%s*'"), CheckType, *ExpectedFieldType, CheckType, *ActualFieldTypeStr, *ClassName))
498     Объявляет — else if (ExpectedFieldType.Len() > 1 && ExpectedFieldType.Left(1) == TEXT("F"))
500     Объявляет — const UStruct* StructRef = Cast<UStruct>(ActualFieldType.ToUObject());
502     Если (StructRef != nullptr)
504       Объявляет — FString ClassName = ExpectedFieldType.Mid(1);
506       Записывает в ActualFieldTypeStr значение StructRef->GetName()
508       Если (ActualFieldTypeStr == ClassName)
510         Записывает в bTypeValid значение true
512       Иначе
514         Вызывает SetError(FString::Printf(TEXT("Expected %s of type '%s', but got %s of type 'F%s'"), CheckType, *ExpectedFieldType, CheckType, *ActualFieldTypeStr))
520     Операция — #undef FIELD_TYPE_CHECK
521     Операция — #undef FIELD_TYPE_CHECK_FIRST
524     Если (bTypeValid)
526       Записывает в bVerifiedFieldType значение true
528     Иначе
530       Вызывает SetError(FString::Printf(TEXT("Tried to verify %s as being of type '%s', but it is of type '%s' instead."), CheckType, *ExpectedFieldType, *ActualFieldTypeStr))
534   Иначе
536     Вызывает SetError(FString::Printf(TEXT("Could not determine inner %s type."), CheckType))
539 Иначе
539   Если (!bIsError)
541     Если (!FieldInstance.IsValid())
543       Вызывает SetError(TEXT("FieldInstance is nullptr."))
545     Иначе
545       Если (FieldAddress == nullptr)
547         Вызывает SetError(TEXT("FieldAddress is nullptr (should already be pointing to base property address)."))
549       Иначе
551         Вызывает SetError(TEXT("Field type already verified."))
555 Возвращает *this
```

<a id="sym-535735"></a>

## FVMReflection::ProcessObjectProperty

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 558 · function

```
void FVMReflection::ProcessObjectProperty()
```

AST · строки 558–620

```
560 Если (!IsPropertyArray() || (bVerifiedFieldType && bSetArrayElement))
562   Если (FieldInstance.IsA(FObjectProperty::StaticClass()))
564     Объявляет — UObject* PropValue = *(UObject**)FieldAddress;
566     Если (PropValue != nullptr)
568       Записывает в BaseAddress значение PropValue
569       Записывает в FieldInstance значение PropValue->GetClass()
571     Иначе
573       Записывает в bNextActionMustBeCast значение true
574       Записывает в NextActionError значение FString::Printf(TEXT("FObjectProperty '%s' was nullptr."), *FieldInstance.GetFullName())
577   Иначе
577     Если (FieldInstance.IsA(FWeakObjectProperty::StaticClass()))
579       Объявляет — FWeakObjectPtr& PtrValue = *(FWeakObjectPtr*)FieldAddress;
581       Если (PtrValue.IsValid())
583         Объявляет — UObject* PropValue = PtrValue.Get();
585         Записывает в BaseAddress значение PropValue
586         Записывает в FieldInstance значение PropValue->GetClass()
588       Иначе
590         Записывает в bNextActionMustBeCast значение true
591         Записывает в NextActionError значение FString::Printf(TEXT("FWeakObjectProperty '%s' was Invalid."), *FieldInstance.GetFullName())
594     Иначе
594       Если (FieldInstance.IsA(FSoftObjectProperty::StaticClass()))
596         Объявляет — FSoftObjectPtr& PtrValue = *(FSoftObjectPtr*)FieldAddress;
598         Если (PtrValue.IsValid())
600           Объявляет — UObject* PropValue = PtrValue.Get();
602           Записывает в BaseAddress значение PropValue
603           Записывает в FieldInstance значение PropValue->GetClass()
605         Иначе
607           Записывает в bNextActionMustBeCast значение true
608           Записывает в NextActionError значение FString::Printf(TEXT("FSoftObjectProperty '%s' was Invalid."), *FieldInstance.GetFullName())
611       Иначе
613         Объявляет — FString Error = FString::Printf( TEXT("ProcessObjectProperty called with field '%s' of type '%s', instead of type 'FObjectProperty'"), *FieldInstance.GetName(), *FieldInstance.GetClassName());
617         Вызывает SetError(Error)
```

<a id="sym-535736"></a>

## FVMReflection::ProcessStructProperty

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 622 · function

```
void FVMReflection::ProcessStructProperty()
```

AST · строки 622–646

```
624 Если (!IsPropertyArray() || (bVerifiedFieldType && bSetArrayElement))
626   Объявляет — FStructProperty* StructProp = FieldInstance.Get<FStructProperty>();
628   Если (StructProp != nullptr && FieldAddress != nullptr)
630     Записывает в BaseAddress значение FieldAddress
631     Записывает в FieldInstance значение StructProp->Struct
633   Иначе
633     Если (FieldAddress == nullptr)
635       Вызывает SetError(TEXT("ProcessStructProperty called with FieldAddress == nullptr"))
637     Иначе
639       Записывает в bNextActionMustBeCast значение true
641       Записывает в NextActionError значение FString::Printf( TEXT("ProcessStructProperty called with field '%s' of type '%s', instead of type 'FStructProperty'"), *FieldInstance.GetName(), *FieldInstance.GetClassName())
```

<a id="sym-535737"></a>

## FVMReflection::GetWritableCast

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 650 · function

```
InType * FVMReflection::GetWritableCast(const TCHAR * InTypeStr,bool bDoingUpCast)
```

AST с фрагментами · строки 650–696

```
652 Объявляет — InType* ReturnVal = nullptr;
654 Вызывает AddCastHistory(FString::Printf(TEXT("(%s*)"), InTypeStr))
656 Если (CanCastProperty())
658   Если (FieldInstance.IsA(InTypeClass::StaticClass()))
660     Записывает в ReturnVal значение (InType*)FieldAddress
662   Ветка препроцессора — #if UENUM_REFL
663     Объявляет — else if (FieldInstance.IsA<FEnumProperty>() && FieldInstance.Get<FEnumProperty>()->GetUnderlyingProperty()->IsA(InTypeClass::StaticClass()))
665     Записывает в ReturnVal значение (InType*)FieldAddress
668   Объявляет — else if (!bDoingUpCast)
670   Объявляет — FString Error = FString::Printf(TEXT("Tried to cast type '%s' to type '%s'."), *FieldInstance.GetClassName(), *InTypeClass::StaticClass()->GetName());
673   Вызывает SetCastError(Error)
676 Иначе
678   Если (IsPropertyArray() && (!bVerifiedFieldType || !bSetArrayElement))
680     Если (!bVerifiedFieldType)
682       Вызывает SetCastError(TEXT("Can't cast array property, verification type not set."))
684     Иначе
686       Вызывает SetCastError(TEXT("Can't cast array property, element not set."))
689   Иначе
691     Вызывает SetCastError(TEXT("Can't cast property."))
695 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535738"></a>

## FVMReflection::GetNumericTypeCast

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 699 · function

```
InType FVMReflection::GetNumericTypeCast(const TCHAR * InTypeStr,const TArray<FFieldClass * > & SupportedUpCasts)
```

AST с фрагментами · строки 699–829

```
701 Объявляет — InType ReturnVal = 0;
702 Объявляет — InType* ValuePtr = GetWritableCast<InType, InTypeClass>(InTypeStr, (SupportedUpCasts.Num() > 0));
704 Вызывает AddCastHistory(FString::Printf(TEXT("(%s)"), InTypeStr))
706 Если (ValuePtr != nullptr)
708   Записывает в ReturnVal значение *ValuePtr
711 Иначе
711   Если (CanCastProperty())
713     Операция — #define NUMERIC_UPCAST_FIRST(CastType, CastTypeClass) \ if (FieldInstance.IsA(CastTypeClass::StaticClass())) \ { \ if (SupportedUpCasts.Contains(CastTypeClass::StaticClass())) \ { \ ReturnVal = (InType)(GetTypeCast<CastType>(InTypeStr)); \ } \ else \ { \ FString Error = FString::Printf(TEXT("Type '%s' does not support upcasting to type '%s'."), \ *FieldInstance.GetClassName(), *InTypeClass::StaticClass()->GetName()); \ SetCastError(Error); \ } \ }
728     Операция — #define NUMERIC_UPCAST(CastType, CastTypeClass) else NUMERIC_UPCAST_FIRST(CastType, CastTypeClass)
731     Вызывает NUMERIC_UPCAST_FIRST(uint8, FByteProperty)
732     Вызывает NUMERIC_UPCAST(uint16, FUInt16Property)
733     Вызывает NUMERIC_UPCAST(uint32, FUInt32Property)
734     Вызывает NUMERIC_UPCAST(int8, FInt8Property)
735     Вызывает NUMERIC_UPCAST(int16, FInt16Property)
736     Вызывает NUMERIC_UPCAST(int32, FIntProperty)
737     Фрагмент с неоднозначным синтаксисом — NUMERIC_UPCAST(float, FFloatProperty)
738     Ветка препроцессора — #if UENUM_REFL
739       Объявляет — else if (FieldInstance.IsA(FEnumProperty::StaticClass()))
741       Объявляет — FEnumProperty* EnumFieldInstance = FieldInstance.Get<FEnumProperty>();
742       Объявляет — FNumericProperty* UnderlyingProp = EnumFieldInstance->GetUnderlyingProperty();
743       Объявляет — const FFieldClass* UnderlyingPropClass = UnderlyingProp->GetClass();
745       Если (SupportedUpCasts.Contains(UnderlyingPropClass))
747         Если (UnderlyingPropClass == FByteProperty::StaticClass())
749           Записывает в ReturnVal значение (InType)(GetTypeCast<uint8>(InTypeStr))
751         Иначе
751           Если (UnderlyingPropClass == FUInt16Property::StaticClass())
753             Записывает в ReturnVal значение (InType)(GetTypeCast<uint16>(InTypeStr))
755           Иначе
755             Если (UnderlyingPropClass == FUInt32Property::StaticClass())
757               Записывает в ReturnVal значение (InType)(GetTypeCast<uint32>(InTypeStr))
759             Иначе
759               Если (UnderlyingPropClass == FUInt64Property::StaticClass())
761                 Записывает в ReturnVal значение (InType)(GetTypeCast<uint64>(InTypeStr))
763               Иначе
763                 Если (UnderlyingPropClass == FInt8Property::StaticClass())
765                   Записывает в ReturnVal значение (InType)(GetTypeCast<int8>(InTypeStr))
767                 Иначе
767                   Если (UnderlyingPropClass == FInt16Property::StaticClass())
769                     Записывает в ReturnVal значение (InType)(GetTypeCast<int16>(InTypeStr))
771                   Иначе
771                     Если (UnderlyingPropClass == FIntProperty::StaticClass())
773                       Записывает в ReturnVal значение (InType)(GetTypeCast<int32>(InTypeStr))
775                     Иначе
775                       Если (UnderlyingPropClass == FInt64Property::StaticClass())
777                         Записывает в ReturnVal значение (InType)(GetTypeCast<int64>(InTypeStr))
779                       Иначе
781                         Объявляет — FString Error = FString::Printf( TEXT("Enum property with underlying type '%s' does not support upcasting to type '%s'."), *UnderlyingPropClass->GetName(), *InTypeClass::StaticClass()->GetName());
785                         Вызывает SetCastError(Error)
788       Иначе
790         Объявляет — FString Error = FString::Printf(TEXT("Type '%s' does not support upcasting to type '%s'."), *FieldInstance.GetClassName(), *InTypeClass::StaticClass()->GetName());
792         Вызывает SetCastError(Error)
796     Операция — else { FString Error = FString::Printf(TEXT("No upcast possible from type '%s' to type '%s'."), *FieldInstance.GetClassName(), *InTypeClass::StaticClass()->GetName())
801     Вызывает SetCastError(Error)
806 Операция — #undef NUMERIC_UPCAST
807 Операция — #undef NUMERIC_UPCAST_FIRST
```

<a id="sym-535739"></a>

## FVMReflection::GetTypeCast

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 832 · function

```
InType FVMReflection::GetTypeCast(const TCHAR * InTypeStr)
```

AST · строки 832–849

```
834 Объявляет — InType ReturnVal = 0;
835 Объявляет — InType* ValuePtr = (InType*)(*this);
837 Вызывает AddCastHistory(FString::Printf(TEXT("(%s)"), InTypeStr))
839 Если (ValuePtr != NULL)
841   Записывает в ReturnVal значение *ValuePtr
843 Иначе
845   Вызывает SetCastError(TEXT("Failed to get writable cast result."))
848 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535740"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 893 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(uint8,FByteProperty)
```

[Одноимённые определения макроса](macros.md#macro-661)

Комментарий исходника

```
Implement numeric pointer casts
```

<a id="sym-535741"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 894 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(uint16,FUInt16Property)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535742"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 895 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(uint32,FUInt32Property)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535743"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 896 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(uint64,FUInt64Property)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535744"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 897 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(int8,FInt8Property)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535745"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 898 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(int16,FInt16Property)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535746"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 899 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(int32,FIntProperty)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535747"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 900 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(int64,FInt64Property)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535748"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 901 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(float,FFloatProperty)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535749"></a>

## IMPLEMENT_NUMERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 902 · prototype

```
IMPLEMENT_NUMERIC_POINTER_CAST(double,FDoubleProperty)
```

[Одноимённые определения макроса](macros.md#macro-661)

<a id="sym-535750"></a>

## IMPLEMENT_NUMERIC_CAST_BASIC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 906 · prototype

```
IMPLEMENT_NUMERIC_CAST_BASIC(uint8,FByteProperty)
```

[Одноимённые определения макроса](macros.md#macro-660)

Комментарий исходника

```
Implement readonly numeric casts
```

<a id="sym-535751"></a>

## IMPLEMENT_NUMERIC_CAST_BASIC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 920 · prototype

```
IMPLEMENT_NUMERIC_CAST_BASIC(int8,FInt8Property)
```

[Одноимённые определения макроса](macros.md#macro-660)

<a id="sym-535752"></a>

## IMPLEMENT_NUMERIC_CAST_BASIC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 934 · prototype

```
IMPLEMENT_NUMERIC_CAST_BASIC(float,FFloatProperty)
```

[Одноимённые определения макроса](macros.md#macro-660)

<a id="sym-535753"></a>

## IMPLEMENT_GENERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 941 · prototype

```
IMPLEMENT_GENERIC_POINTER_CAST(FName,FNameProperty)
```

[Одноимённые определения макроса](macros.md#macro-644)

Комментарий исходника

```
Implement generic pointer casts
```

<a id="sym-535754"></a>

## IMPLEMENT_GENERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 942 · prototype

```
IMPLEMENT_GENERIC_POINTER_CAST(FString,FStrProperty)
```

[Одноимённые определения макроса](macros.md#macro-644)

<a id="sym-535755"></a>

## IMPLEMENT_GENERIC_POINTER_CAST

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 943 · prototype

```
IMPLEMENT_GENERIC_POINTER_CAST(FText,FTextProperty)
```

[Одноимённые определения макроса](macros.md#macro-644)

<a id="sym-535756"></a>

## FVMReflection::operator bool

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 946 · function

```
FVMReflection::operator bool()
```

Границы Ctags · строки 946–973

```
948 Объявляет — bool bReturnVal = false;
949 Объявляет — FBoolProperty* BoolProp = FieldInstance.Get<FBoolProperty>();
951 Вызывает AddCastHistory(TEXT("(bool)"))
953 Если (CanCastProperty())
955   Если (BoolProp != nullptr)
957     Записывает в bReturnVal значение BoolProp->GetPropertyValue(FieldAddress)
959   Иначе
961     Объявляет — FString Error = FString::Printf(TEXT("FieldInstance is of type '%s', not 'FBoolProperty'."), *FieldInstance.GetClassName());
964     Вызывает SetCastError(Error)
967 Иначе
969   Вызывает SetCastError(TEXT("Can't cast property."))
972 Вызывает CAST_RETURN(bReturnVal)
```

<a id="sym-535757"></a>

## FVMReflection::operator FName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 975 · function

```
FVMReflection::operator FName()
```

Границы Ctags · строки 975–992

```
977 Объявляет — FName ReturnVal = NAME_None;
978 Объявляет — FName* ValuePtr = (FName*)(*this);
980 Вызывает AddCastHistory(TEXT("(FName)"))
982 Если (ValuePtr != NULL)
984   Записывает в ReturnVal значение *ValuePtr
986 Иначе
988   Вызывает SetCastError(TEXT("Failed to get writable cast result."))
991 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535758"></a>

## FVMReflection::operator FString

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 994 · function

```
FVMReflection::operator FString()
```

Границы Ctags · строки 994–1033

```
996 Объявляет — FString ReturnVal = TEXT("");
998 Если (const FEnumProperty* EnumProp = FieldInstance.Get<FEnumProperty>())
1000   Объявляет — UEnum* TargetEnum = EnumProp->GetEnum();
1001   Объявляет — uint8 EnumValue = (uint8)(*this);
1003   Вызывает AddCastHistory(TEXT("(FString)"))
1005   Записывает в ReturnVal значение TargetEnum->GetNameStringByValue(EnumValue)
1007 Иначе
1007   Если (const FByteProperty* ByteProp = FieldInstance.Get<FByteProperty>())
1009     Объявляет — UEnum* TargetEnum = ByteProp->Enum;
1010     Объявляет — uint8 EnumValue = (uint8)(*this);
1012     Вызывает AddCastHistory(TEXT("(FString)"))
1014     Записывает в ReturnVal значение TargetEnum->GetNameStringByValue(EnumValue)
1016   Иначе
1018     Объявляет — FString* ValuePtr = (FString*)(*this);
1020     Вызывает AddCastHistory(TEXT("(FString)"))
1022     Если (ValuePtr != nullptr)
1024       Записывает в ReturnVal значение *ValuePtr
1026     Иначе
1028       Вызывает SetCastError(TEXT("Failed to get writable cast result."))
1032 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535759"></a>

## FVMReflection::operator FText

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1035 · function

```
FVMReflection::operator FText()
```

Границы Ctags · строки 1035–1052

```
1037 Объявляет — FText ReturnVal = FText::GetEmpty();
1038 Объявляет — FText* ValuePtr = (FText*)(*this);
1040 Вызывает AddCastHistory(TEXT("(FText)"))
1042 Если (ValuePtr != NULL)
1044   Записывает в ReturnVal значение *ValuePtr
1046 Иначе
1048   Вызывает SetCastError(TEXT("Failed to get writable cast result."))
1051 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535760"></a>

## FVMReflection::operator UObject**

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1054 · function

```
FVMReflection::operator UObject**()
```

Границы Ctags · строки 1054–1077

```
1056 Объявляет — UObject** ReturnVal = nullptr;
1058 Вызывает AddCastHistory(TEXT("(UObject**)"))
1060 Если (CanCastObject<FObjectProperty>())
1062   Если (FieldAddress != nullptr)
1064     Записывает в ReturnVal значение (UObject**)FieldAddress
1066   Иначе
1068     Вызывает SetCastError(TEXT("FieldAddress is NULL"))
1071 Иначе
1073   Вызывает SetCastError(TEXT("Can't cast object."))
1076 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535761"></a>

## FVMReflection::operator UObject*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1079 · function

```
FVMReflection::operator UObject*()
```

Границы Ctags · строки 1079–1095

```
1081 Объявляет — UObject* ReturnVal = nullptr;
1083 Вызывает AddCastHistory(TEXT("(UObject*)"))
1085 Если (CanCastObject<FObjectProperty>())
1087   Записывает в ReturnVal значение (UObject*)BaseAddress
1089 Иначе
1091   Вызывает SetCastError(TEXT("Can't cast object"))
1094 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535762"></a>

## FVMReflection::operator FSoftObjectPtr*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1097 · function

```
FVMReflection::operator FSoftObjectPtr*()
```

Границы Ctags · строки 1097–1113

```
1099 Объявляет — FSoftObjectPtr* ReturnVal = nullptr;
1101 Вызывает AddCastHistory(TEXT("(FSoftObjectPtr*)"))
1103 Если (CanCastObject<FSoftObjectProperty>())
1105   Записывает в ReturnVal значение (FSoftObjectPtr*)FieldAddress
1107 Иначе
1109   Вызывает SetCastError(TEXT("Can't cast FSoftObjectPtr"))
1112 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535763"></a>

## FVMReflection::operator FScriptArray*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1115 · function

```
FVMReflection::operator FScriptArray*()
```

Границы Ctags · строки 1115–1146

```
1117 Объявляет — FScriptArray* ReturnVal = NULL;
1119 Вызывает AddCastHistory(TEXT("(FScriptArray*)"))
1121 Если (CanCastArray())
1123   Если (FieldAddress != NULL)
1125     Записывает в ReturnVal значение (FScriptArray*)FieldAddress
1127   Иначе
1129     Вызывает SetCastError(TEXT("FieldAddress is NULL"))
1132 Иначе
1132   Если (!bVerifiedFieldType)
1134     Вызывает SetCastError(TEXT("Can't cast to array, without specifying an array type for verification."))
1136   Иначе
1136     Если (bSetArrayElement)
1138       Вызывает SetCastError(TEXT("Can't cast to array, after selecting an array element"))
1140     Иначе
1142       Вызывает SetCastError(TEXT("Can't cast array."))
1145 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535764"></a>

## FVMReflection::operator TSharedPtr<FScriptArrayHelper>

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1148 · function

```
FVMReflection::operator TSharedPtr<FScriptArrayHelper>()
```

Границы Ctags · строки 1148–1165

```
1150 Объявляет — TSharedPtr<FScriptArrayHelper> ReturnVal = nullptr;
1151 Объявляет — FScriptArray* ScriptArray = (FScriptArray*)(*this);
1153 Вызывает AddCastHistory(TEXT("(TSharedPtr<FScriptArrayHelper>)"))
1155 Если (ScriptArray != NULL)
1157   Записывает в ReturnVal значение MakeShareable(new FScriptArrayHelper(FieldInstance.Get<FArrayProperty>(), ScriptArray))
1159 Иначе
1161   Вызывает SetCastError(TEXT("Failed to get script array result."))
1164 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535765"></a>

## FVMReflection::operator void*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1167 · function

```
FVMReflection::operator void*()
```

Границы Ctags · строки 1167–1192

```
1169 Объявляет — void* ReturnVal = NULL;
1171 Если (CanCastStruct())
1173   Если (FieldAddress != NULL)
1175     Записывает в ReturnVal значение FieldAddress
1177   Иначе
1179     Вызывает SetError(TEXT("FieldAddress is NULL"))
1182 Иначе
1182   Если (!bVerifiedFieldType)
1184     Вызывает SetCastError(TEXT("Can't cast to struct, without specifying a struct type for verification."))
1186   Иначе
1188     Вызывает SetCastError(TEXT("Can't cast struct."))
1191 Вызывает CAST_RETURN(ReturnVal)
```

<a id="sym-535766"></a>

## FVMReflection::operator =

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1194 · function

```
FVMReflection & FVMReflection::operator =(bool Value)
```

Границы Ctags · строки 1194–1220

```
1196 Объявляет — FBoolProperty* BoolProp = FieldInstance.Get<FBoolProperty>();
1198 Вызывает AddHistory(Value ? TEXT(" = true") : TEXT(" = false"))
1200 Если (CanCastProperty())
1202   Если (BoolProp != nullptr)
1204     Вызывает BoolProp->SetPropertyValue(FieldAddress, Value)
1206   Иначе
1208     Объявляет — FString Error = FString::Printf(TEXT("FieldInstance is of type '%s', not 'FBoolProperty'."), *FieldInstance.GetClassName());
1211     Вызывает SetError(Error)
1214 Иначе
1216   Вызывает SetError(TEXT("Can't cast property."))
1219 Возвращает *this
```

<a id="sym-535767"></a>

## FVMReflection::operator =

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1222 · function

```
FVMReflection & FVMReflection::operator =(UObject * Value)
```

Границы Ctags · строки 1222–1232

```
1224 Объявляет — UObject** ObjRef = (UObject**)(*this);
1226 Если (ObjRef != nullptr)
1228   Записывает в *ObjRef значение Value
1231 Возвращает *this
```

<a id="sym-535768"></a>

## FVMReflection::operator =

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1234 · function

```
FVMReflection & FVMReflection::operator =(TCHAR * Value)
```

Границы Ctags · строки 1234–1294

```
1236 Если (FEnumProperty* EnumProp = FieldInstance.Get<FEnumProperty>())
1238   Объявляет — UEnum* TargetEnum = EnumProp->GetEnum();
1239   Объявляет — int64 EnumIdx = (int64)TargetEnum->GetIndexByName(Value);
1241   Если (EnumIdx != INDEX_NONE)
1243     Вызывает EnumProp->GetUnderlyingProperty()->SetIntPropertyValue(FieldAddress, EnumIdx)
1245   Иначе
1247     Вызывает SetError(FString::Printf(TEXT("Name '%s' is not a valid name within enum '%s'."), Value, *TargetEnum->GetName()))
1250 Иначе
1250   Если (FByteProperty* ByteProp = FieldInstance.Get<FByteProperty>())
1252     Объявляет — UEnum* TargetEnum = ByteProp->Enum;
1253     Объявляет — int8 EnumIdx = (int8)TargetEnum->GetIndexByName(Value);
1255     Если (EnumIdx != INDEX_NONE)
1257       Записывает в *(uint8*)FieldAddress значение EnumIdx
1259     Иначе
1261       Вызывает SetError(FString::Printf(TEXT("Name '%s' is not a valid name within enum '%s'."), Value, *TargetEnum->GetName()))
1264   Иначе
1264     Если (FSoftObjectProperty* SoftObjProp = FieldInstance.Get<FSoftObjectProperty>())
1266       Объявляет — FSoftObjectPtr* SoftObjPtr = (FSoftObjectPtr*)(*this);
1268       Если (SoftObjPtr != nullptr)
1270         Записывает в *SoftObjPtr значение FSoftObjectPath(Value)
1273     Иначе
1273       Если (FNameProperty* NameProp = FieldInstance.Get<FNameProperty>())
1275         Объявляет — FName* TargetName = (FName*)(*this);
1277         Если (TargetName != nullptr)
1279           Записывает в *TargetName значение Value
1283       Иначе
1285         Объявляет — FString* VarRef = (FString*)(*this);
1287         Если (VarRef != nullptr)
1289           Записывает в *VarRef значение Value
1293 Возвращает *this
```

<a id="sym-535769"></a>

## FVMReflection::GetValueAsString

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1296 · function

```
TValueOrError<FString,FString> FVMReflection::GetValueAsString()
```

AST · строки 1296–1363

```
1298 Объявляет — TValueOrError<FString, FString> ReturnVal = MakeError(FString(TEXT("")));
1300 Если (CanCastObject<FObjectProperty>())
1302   Записывает в ReturnVal значение MakeValue(FString(BaseAddress != nullptr ? ((UObject*)BaseAddress)->GetFullName() : TEXT("nullptr")))
1307 Иначе
1307   Если (CanCastStruct())
1309     Объявляет — const UScriptStruct* Struct = Cast<UScriptStruct>(FieldInstance.ToUObject());
1310     Объявляет — UObject* Obj = (UObject*)BaseAddress;
1312     Если (Struct != nullptr && Obj != nullptr)
1314       Объявляет — FString Result;
1316       Вызывает Struct->ExportText(Result, FieldAddress, FieldAddress, Obj, PPF_None, nullptr)
1318       Записывает в ReturnVal значение MakeValue(Result)
1320     Иначе
1320       Если (Cast<UStruct>(FieldInstance.ToUObject()) != nullptr && Obj != nullptr)
1322         Записывает в ReturnVal значение MakeError(FString::Printf(TEXT("(Got UStruct type '%s' when expecting UScriptStruct, need to add support)"), *FieldInstance.GetClassName()))
1325       Иначе
1327         Записывает в ReturnVal значение MakeValue(FString(TEXT("(nullptr)")))
1330   Иначе
1330     Если (CanCastProperty() || CanCastArray())
1334       Объявляет — FProperty* Prop = FieldInstance.Get<FProperty>();
1335       Объявляет — UObject* Obj = (UObject*)BaseAddress;
1337       Если (Prop != nullptr && Obj != nullptr)
1339         Объявляет — FString Result;
1341         Вызывает Prop->ExportTextItem_Direct(Result, FieldAddress, FieldAddress, Obj, PPF_None)
1343         Записывает в ReturnVal значение MakeValue(Result)
1345       Иначе
1347         Если (CastField<FArrayProperty>(Prop) != nullptr)
1349           Записывает в ReturnVal значение MakeValue(FString(TEXT("(nullptr)")))
1351         Иначе
1353           Записывает в ReturnVal значение MakeValue(FString(TEXT("nullptr")))
1357     Иначе
1359       Записывает в ReturnVal значение MakeError(FString(TEXT("ReflErr: Can't convert value to string")))
1362 Возвращает ReturnVal
```

<a id="sym-535770"></a>

## FVMReflection::operator ,

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1366 · function

```
FVMReflection & FVMReflection::operator ,(bool * bErrorPointer)
```

Границы Ctags · строки 1366–1376

```
1368 Записывает в bOutError значение bErrorPointer
1370 Если (bOutError != NULL)
1372   Записывает в *bOutError значение bIsError
1375 Возвращает *this
```

<a id="sym-535771"></a>

## FVMReflection::operator ,

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1378 · function

```
FVMReflection & FVMReflection::operator ,(FString * OutHistory)
```

Границы Ctags · строки 1378–1393

```
1380 Записывает в OutHistoryPtr значение OutHistory
1382 Если (OutHistoryPtr != NULL)
1384   Записывает в *OutHistoryPtr значение TEXT("")
1386   Перебор — for (auto CurString : History)
1388     Обновляет *OutHistoryPtr операцией += с CurString
1392 Возвращает *this
```

<a id="sym-535772"></a>

## FVMReflection::DebugDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1396 · function

```
void FVMReflection::DebugDump()
```

AST · строки 1396–1430

```
1398 Вызывает UE_LOGF(LogUnitTest, Log, "FVMReflection Dump:")
1400 Вызывает UE_LOGF(LogUnitTest, Log, "     - BaseAddress: %ls", (BaseAddress != NULL ? TEXT("Valid") : TEXT("NULL")))
1402 Вызывает UE_LOGF(LogUnitTest, Log, "     - FieldInstance: %ls", (FieldInstance.IsValid() ? *FieldInstance.GetFullName() : TEXT("NULL")))
1404 Вызывает UE_LOGF(LogUnitTest, Log, "     - FieldAddress: %ls", (FieldAddress != NULL ? TEXT("Valid") : TEXT("NULL")))
1405 Вызывает UE_LOGF(LogUnitTest, Log, "     - bVerifiedFieldType: %i", (int32)bVerifiedFieldType)
1406 Вызывает UE_LOGF(LogUnitTest, Log, "     - bSkipFieldVerification: %i", (int32)bSkipFieldVerification)
1407 Вызывает UE_LOGF(LogUnitTest, Log, "     - bSetArrayElement: %i", (int32)bSetArrayElement)
1409 Вызывает UE_LOGF(LogUnitTest, Log, "     - bNextActionMustBeCast: %i", (int32)!!bNextActionMustBeCast)
1410 Вызывает UE_LOGF(LogUnitTest, Log, "     - NextActionError: %ls", *NextActionError)
1412 Вызывает UE_LOGF(LogUnitTest, Log, "     - bIsError: %i", (int32)!!bIsError)
1413 Вызывает UE_LOGF(LogUnitTest, Log, "     - bOutError: %ls", (bOutError != NULL ? TEXT("Valid") : TEXT("NULL")))
1415 Объявляет — FString FullHistory = TEXT("");
1417 Перебор — for (auto CurEntry : History)
1419   Обновляет FullHistory операцией += с CurEntry
1422 Вызывает UE_LOGF(LogUnitTest, Log, "     - History: %ls", *FullHistory)
1423 Вызывает UE_LOGF(LogUnitTest, Log, "     - OutHistoryPtr: %ls", (OutHistoryPtr != NULL ? TEXT("Valid") : TEXT("NULL")))
1425 Вызывает UE_LOGF(LogUnitTest, Log, "     - WarnLevel: %i (%ls)", (int32)WarnLevel, (WarnLevel == EVMRefWarning::Warn ? TEXT("Warn") : TEXT("NoWarn")))
1429 Записывает в bIsError значение true
```

<a id="sym-535773"></a>

## FVMReflection::SetFieldAddress

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1433 · function

```
void FVMReflection::SetFieldAddress(void * InFieldAddress,bool bSettingArrayElement)
```

AST · строки 1433–1451

```
1435 Объявляет — bool bWasAtArrayElement = bSetArrayElement && !bSettingArrayElement;
1437 Записывает в FieldAddress значение InFieldAddress
1438 Записывает в bSetArrayElement значение bSettingArrayElement
1441 Если (bWasAtArrayElement && !bVerifiedFieldType)
1443   Вызывает SetError(TEXT("Array type was not specified for verification."))
1447 Если (!bSettingArrayElement)
1449   Записывает в bVerifiedFieldType значение bSkipFieldVerification
```

<a id="sym-535774"></a>

## FVMReflection::SetError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1454 · function

```
void FVMReflection::SetError(FString InError,bool bCastError)
```

AST · строки 1454–1503

```
1456 Если (!bIsError)
1458   Записывает в bIsError значение true
1460   Если (bOutError != NULL)
1462     Записывает в *bOutError значение bIsError
1465   Если (InError.Len() > 0)
1467     Объявляет — FString HistoryStr = FString::Printf(TEXT(" (ReflErr: %s)"), *InError);
1469     Если (bCastError)
1472       Вызывает History.Insert(HistoryStr, 1)
1474     Иначе
1476       Вызывает History.Add(HistoryStr)
1480   Если (OutHistoryPtr != NULL)
1482     Записывает в *OutHistoryPtr значение TEXT("")
1484     Перебор — for (auto CurStr : History)
1486       Обновляет *OutHistoryPtr операцией += с CurStr
1491   Если (WarnLevel == EVMRefWarning::Warn)
1493     Объявляет — FString CurHistory;
1495     Перебор — for (auto CurString : History)
1497       Обновляет CurHistory операцией += с CurString
1500     Вызывает UE_LOGF(LogUnitTest, Log, "Reflection Err: History dump: %ls", *CurHistory)
```

<a id="sym-535775"></a>

## NUTUtilRefl::FunctionParmsToString

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflection.cpp, строка 1510 · function

```
FString NUTUtilRefl::FunctionParmsToString(UFunction * InFunction,void * Parms)
```

AST · строки 1510–1531

```
1512 Объявляет — FString ReturnVal = TEXT("");
1514 Цикл — for (TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & (CPF_Parm|CPF_ReturnParm)) == CPF_Parm; ++It)
1516   Объявляет — FString CurPropText;
1519   Вызывает It->ExportTextItem_Direct(CurPropText, It->ContainerPtrToValuePtr<void>(Parms), nullptr, nullptr, PPF_IncludeTransient | PPF_DuplicateForPIE)
1522   Если (ReturnVal.Len() > 0)
1524     Обновляет ReturnVal операцией += с TEXT(", ")
1527   Обновляет ReturnVal операцией += с It->GetName() + TEXT(" = ") + CurPropText
1530 Возвращает ReturnVal
```

<a id="sym-535776"></a>

## FReflArraySubOp::FReflArraySubOp

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 43 · function

```
FReflArraySubOp::FReflArraySubOp(int32 InElementIndex)
```

AST · строки 43–46

```
44 Инициализирует — : ElementIndex(InElementIndex)
45 Пустое тело функции.
```

<a id="sym-535777"></a>

## FIdentifier::FIdentifier

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 57 · function

```
FIdentifier::FIdentifier(FString InIdentifierName)
```

AST · строки 57–60

```
58 Инициализирует — : IdentifierName(InIdentifierName)
59 Пустое тело функции.
```

<a id="sym-535778"></a>

## FVMReflectionParser::FVMReflectionParser

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 96 · function

```
FVMReflectionParser::FVMReflectionParser()
```

AST с фрагментами · строки 96–230

```
98 Вызывает TokenDefinitions.IgnoreWhitespace()
102 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) { FTokenStream& Stream = Consumer.GetStream(); TOptional<FStringToken> Token = ParseIdentifier(Stream); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), FIdentifier(Token.GetValue().GetString())); } return TOptional<FExpressionError>(); })
117 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) { TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol('.'); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), FReflDotOp()); } return TOptional<FExpressionError>(); })
130 Ветка препроцессора — #if 0
132   Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) { FTokenStream& Stream = Consumer.GetStream(); TOptional<FStringToken> Token = ParseArraySubscript(Stream); if (Token.IsSet()) { int32 ElementIndex = FCString::Atoi(*Token.GetValue().GetString()); Consumer.Add(Token.GetValue(), FReflArraySubOp(ElementIndex)); } return TOptional<FExpressionError>(); })
149 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) { TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol('('); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), FFuncStart()); } return TOptional<FExpressionError>(); })
162 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) { TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol(')'); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), FFuncEnd()); } return TOptional<FExpressionError>(); })
175 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) { TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol(','); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), FFuncParamSeparator()); } return TOptional<FExpressionError>(); })
188 Вызывает Grammar.DefineGrouping<FFuncStart, FFuncEnd>()
189 Вызывает Grammar.DefineBinaryOperator<FReflDotOp>(2, EAssociativity::LeftToRight)
193 Объявляет — auto ExecDotOp = [](FIdentifier B, const FContextPointer* Context) -> FExpressionResult { FReflEvaluationContext* RealContext = (Context != nullptr ? Context->Context : nullptr); if (RealContext != nullptr) { FVMReflection& Refl = *(RealContext->Refl); Refl->*(B.IdentifierName); if (Refl.IsError()) { return MakeError(FText::FromString(FString::Printf(TEXT("Reflection error. History: %s"), *Refl.GetHistory()))); } } else { return MakeError(FText::FromString(TEXT("Invalid Context."))); } // Always return a blank identifier return MakeValue(FIdentifier(TEXT("BlankDotOpReturn"))); };
218 Вызывает OpJumpTable.MapBinary<FReflDotOp>( [ExecDotOp](FIdentifier A, FIdentifier B, const FContextPointer* Context) -> FExpressionResult { return ExecDotOp(B, Context); })
225 Вызывает OpJumpTable.MapBinary<FReflDotOp>( [ExecDotOp](FFuncEnd A, FIdentifier B, const FContextPointer* Context) -> FExpressionResult { return ExecDotOp(B, Context); })
```

<a id="sym-535779"></a>

## FVMReflectionParser::FVMReflectionParser::__anona6c8f4910102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 103 · function

```
FVMReflectionParser::FVMReflectionParser::__anona6c8f4910102(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 103–114

```
102 Захват лямбды — []
104 Объявляет — FTokenStream& Stream = Consumer.GetStream();
106 Объявляет — TOptional<FStringToken> Token = ParseIdentifier(Stream);
108 Если (Token.IsSet())
110   Вызывает Consumer.Add(Token.GetValue(), FIdentifier(Token.GetValue().GetString()))
113 Возвращает TOptional<FExpressionError>()
```

<a id="sym-535780"></a>

## FVMReflectionParser::FVMReflectionParser::__anona6c8f4910202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 118 · function

```
FVMReflectionParser::FVMReflectionParser::__anona6c8f4910202(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 118–127

```
117 Захват лямбды — []
119 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol('.');
121 Если (Token.IsSet())
123   Вызывает Consumer.Add(Token.GetValue(), FReflDotOp())
126 Возвращает TOptional<FExpressionError>()
```

<a id="sym-535781"></a>

## FVMReflectionParser::FVMReflectionParser::__anona6c8f4910302

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 150 · function

```
FVMReflectionParser::FVMReflectionParser::__anona6c8f4910302(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 150–159

```
149 Захват лямбды — []
151 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol('(');
153 Если (Token.IsSet())
155   Вызывает Consumer.Add(Token.GetValue(), FFuncStart())
158 Возвращает TOptional<FExpressionError>()
```

<a id="sym-535782"></a>

## FVMReflectionParser::FVMReflectionParser::__anona6c8f4910402

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 163 · function

```
FVMReflectionParser::FVMReflectionParser::__anona6c8f4910402(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 163–172

```
162 Захват лямбды — []
164 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol(')');
166 Если (Token.IsSet())
168   Вызывает Consumer.Add(Token.GetValue(), FFuncEnd())
171 Возвращает TOptional<FExpressionError>()
```

<a id="sym-535783"></a>

## FVMReflectionParser::FVMReflectionParser::__anona6c8f4910502

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 176 · function

```
FVMReflectionParser::FVMReflectionParser::__anona6c8f4910502(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 176–185

```
175 Захват лямбды — []
177 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol(',');
179 Если (Token.IsSet())
181   Вызывает Consumer.Add(Token.GetValue(), FFuncParamSeparator())
184 Возвращает TOptional<FExpressionError>()
```

<a id="sym-535784"></a>

## FVMReflectionParser::FVMReflectionParser::__anona6c8f4910602

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 194 · function

```
FExpressionResult FVMReflectionParser::FVMReflectionParser::__anona6c8f4910602(FIdentifier B, const FContextPointer* Context)
```

Лямбда AST с фрагментами · строки 194–216

```
193 Захват лямбды — []
195 Объявляет — FReflEvaluationContext* RealContext = (Context != nullptr ? Context->Context : nullptr);
197 Если (RealContext != nullptr)
199   Объявляет — FVMReflection& Refl = *(RealContext->Refl);
201   Операция — Refl->*(B.IdentifierName)
203   Если (Refl.IsError())
205     Возвращает MakeError(FText::FromString(FString::Printf(TEXT("Reflection error. History: %s"), *Refl.GetHistory())))
209 Иначе
211   Возвращает MakeError(FText::FromString(TEXT("Invalid Context.")))
215 Возвращает MakeValue(FIdentifier(TEXT("BlankDotOpReturn")))
```

<a id="sym-535785"></a>

## FVMReflectionParser::FVMReflectionParser::__anona6c8f4910702

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 220 · function

```
FExpressionResult FVMReflectionParser::FVMReflectionParser::__anona6c8f4910702(FIdentifier A, FIdentifier B, const FContextPointer* Context)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [ExecDotOp]
221 Возвращает ExecDotOp(B, Context)
```

<a id="sym-535786"></a>

## FVMReflectionParser::FVMReflectionParser::__anona6c8f4910802

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 227 · function

```
FExpressionResult FVMReflectionParser::FVMReflectionParser::__anona6c8f4910802(FFuncEnd A, FIdentifier B, const FContextPointer* Context)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [ExecDotOp]
228 Возвращает ExecDotOp(B, Context)
```

<a id="sym-535787"></a>

## FVMReflectionParser::Evaluate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 232 · function

```
TValueOrError<TSharedPtr<FVMReflection>,FExpressionError> FVMReflectionParser::Evaluate(const TCHAR * InExpression,UObject * InTargetObj) const
```

AST с фрагментами · строки 232–450

```
235 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> LexResult = ExpressionParser::Lex(InExpression, TokenDefinitions);
237 Если (!LexResult.IsValid())
239   Возвращает MakeError(LexResult.StealError())
243 Объявляет — TArray<FExpressionToken> Tokens = LexResult.StealValue();
244 Объявляет — FReflEvaluationContext Context;
246 Если (Tokens.Num() > 0)
248   Объявляет — FStringToken TokenContext = Tokens[0].Context;
249   Объявляет — const FExpressionNode& FirstNode = Tokens[0].Node;
250   Объявляет — const FIdentifier* FirstIdentifier = Tokens[0].Node.Cast<FIdentifier>();
252   Если (FirstIdentifier != nullptr)
255     Если (InTargetObj == nullptr)
260       Объявляет — FString Keyword = FirstIdentifier->IdentifierName;
262       Если (Keyword == TEXT("GEngine"))
264         Записывает в Context.Refl значение MakeShareable(new FVMReflection(GEngine))
266       Иначе
266         Если (Keyword == TEXT("Find") || Keyword == TEXT("FindObj") || Keyword == TEXT("FindObject"))
268           Объявляет — bool bParseSuccess = false;
269           Объявляет — FString ObjStr = TEXT("");
270           Объявляет — FString ClassStr;
271           Объявляет — int32 FindTokenCount = 1;
273           Если (Tokens.Num() >= 4)
275             Операция — enum class EFuncParseStage { StartBracket, ObjName, ParamSeparator, ClassName, EndBracket }
284             Объявляет — EFuncParseStage Stage = EFuncParseStage::StartBracket;
286             Записывает в bParseSuccess значение true
288             Цикл — for (int32 TokenIdx=1; TokenIdx<Tokens.Num() && bParseSuccess; TokenIdx++, FindTokenCount++)
290               Объявляет — FExpressionNode& CurNode = Tokens[TokenIdx].Node;
292               Если (Stage == EFuncParseStage::StartBracket)
294                 Записывает в bParseSuccess значение CurNode.Cast<FFuncStart>() != nullptr
295                 Записывает в Stage значение EFuncParseStage::ObjName
297               Иначе
297                 Если (Stage == EFuncParseStage::ObjName)
299                   Объявляет — const FIdentifier* ObjIdentifier = CurNode.Cast<FIdentifier>();
302                   Если (ObjIdentifier == nullptr && CurNode.Cast<FFuncParamSeparator>() != nullptr)
304                     Записывает в bParseSuccess значение true
305                     Записывает в Stage значение EFuncParseStage::ClassName
307                   Иначе
309                     Записывает в ObjStr значение (ObjIdentifier != nullptr ? ObjIdentifier->IdentifierName : TEXT(""))
310                     Записывает в bParseSuccess значение ObjIdentifier != nullptr
311                     Записывает в Stage значение EFuncParseStage::ParamSeparator
314                 Иначе
314                   Если (Stage == EFuncParseStage::ParamSeparator)
317                     Если (CurNode.Cast<FFuncEnd>() != nullptr)
319                       Выходит из ближайшего цикла или switch — break;
322                     Записывает в bParseSuccess значение CurNode.Cast<FFuncParamSeparator>() != nullptr
323                     Записывает в Stage значение EFuncParseStage::ClassName
325                   Иначе
325                     Если (Stage == EFuncParseStage::ClassName)
327                       Объявляет — const FIdentifier* ClassIdentifier = CurNode.Cast<FIdentifier>();
329                       Записывает в ClassStr значение (ClassIdentifier != nullptr ? ClassIdentifier->IdentifierName : TEXT(""))
330                       Записывает в bParseSuccess значение ClassIdentifier != nullptr
331                       Записывает в Stage значение EFuncParseStage::EndBracket
333                     Иначе
335                       Записывает в bParseSuccess значение CurNode.Cast<FFuncEnd>() != nullptr
337                       Выходит из ближайшего цикла или switch — break;
352           Если (bParseSuccess)
355             Вызывает Tokens.RemoveAt(0, FindTokenCount)
357             Объявляет — UClass* FindClass = ClassStr.Len() > 0 ? UClass::TryFindTypeSlow<UClass>(ClassStr) : UObject::StaticClass();
358             Объявляет — UObject* BestMatch = nullptr;
360             Если (FindClass != nullptr)
362               Объявляет — const EObjectFlags ExcludeFlags = EObjectFlags::RF_ClassDefaultObject | EObjectFlags::RF_ArchetypeObject;
364               Цикл — for (FThreadSafeObjectIterator It(FindClass, false, ExcludeFlags); It; ++It)
366                 Объявляет — FString CurName = It->GetName();
368                 Если (CurName == ObjStr || ObjStr.Len() == 0)
370                   Записывает в BestMatch значение *It
371                   Выходит из ближайшего цикла или switch — break;
373                 Иначе
373                   Если (CurName.Contains(ObjStr))
375                     Если (BestMatch == nullptr || CurName.Find(ObjStr) < BestMatch->GetName().Find(ObjStr))
377                       Записывает в BestMatch значение *It
383             Если (BestMatch != nullptr)
385               Записывает в Context.Refl значение MakeShareable(new FVMReflection(BestMatch))
387             Иначе
389               Возвращает MakeError(FExpressionError(FText::FromString( FString::Printf(TEXT("Failed to find object matching name '%s' of class '%s'."), *ObjStr, *ClassStr))))
394           Иначе
396             Возвращает MakeError(FExpressionError(FText::FromString(TEXT("Failed to parse Find keyword. ") TEXT("Syntax: Find(ObjName) or Find(ObjName, ClassName)"))))
400         Иначе
402           Возвращает MakeError(FExpressionError(FText::FromString(FString(TEXT("Unrecognized keyword: ")) + Keyword)))
407     Иначе
409       Записывает в Context.Refl значение MakeShareable(new FVMReflection(InTargetObj))
411       Вызывает Tokens.Insert(FExpressionToken(FStringToken(), FIdentifier(TEXT("DudIdentifier"))), 0)
412       Вызывает Tokens.Insert(FExpressionToken(FStringToken(), FReflDotOp()), 1)
415   Иначе
417     Возвращает MakeError(FExpressionError(FText::FromString(TEXT("First parameter must be an identifier (variable/etc. name)."))))
422 Объявляет — TValueOrError<TArray<FCompiledToken>, FExpressionError> CompileResult = ExpressionParser::Compile(MoveTemp(Tokens), Grammar);
424 Если (!CompileResult.IsValid())
426   Возвращает MakeError(CompileResult.StealError())
429 Если (!Context.Refl.IsValid())
431   Возвращает MakeError(FExpressionError(FText::FromString(TEXT("Failed to initialize reflection helper."))))
436 Вызывает Context.Refl->DisableFieldVerification()
438 Объявляет — FContextPointer ContextPointer(&Context);
439 Объявляет — TValueOrError<FExpressionNode, FExpressionError> Result = ExpressionParser::Evaluate(CompileResult.GetValue(), OpJumpTable, &ContextPointer);
442 Если (Result.IsValid())
444   Возвращает MakeValue(Context.Refl)
446 Иначе
448   Возвращает MakeError(Result.GetError())
```

<a id="sym-535788"></a>

## FVMReflectionParser::EvaluateString

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 452 · function

```
TValueOrError<FString,FExpressionError> FVMReflectionParser::EvaluateString(const TCHAR * InExpression,UObject * InTargetObj) const
```

AST · строки 452–488

```
455 Объявляет — TValueOrError<TSharedPtr<FVMReflection>, FExpressionError> Result = Evaluate(InExpression, InTargetObj);
457 Если (Result.IsValid())
459   Объявляет — FVMReflection* Refl = Result.GetValue().Get();
461   Если (Refl != nullptr && !Refl->IsError())
463     Объявляет — TValueOrError<FString, FString> ReflResult = Refl->GetValueAsString();
465     Если (ReflResult.IsValid())
467       Возвращает MakeValue(ReflResult.GetValue())
469     Иначе
471       Возвращает MakeError(FExpressionError(FText::FromString(ReflResult.GetError())))
474   Иначе
474     Если (Refl == nullptr)
476       Возвращает MakeError(FExpressionError(FText::FromString(TEXT("Bad reflection pointer."))))
478     Иначе
480       Возвращает MakeError(FExpressionError(FText::FromString(FString::Printf(TEXT("Reflection error. History: %s"), *Refl->GetHistory()))))
484 Иначе
486   Возвращает MakeError(Result.GetError())
```

<a id="sym-535789"></a>

## FVMReflectionParser::ParseIdentifier

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 490 · function

```
TOptional<FStringToken> FVMReflectionParser::ParseIdentifier(const FTokenStream & InStream,FStringToken * Accumulate)
```

AST · строки 490–531

```
492 Объявляет — bool bFirstChar = true;
494 Возвращает InStream.ParseToken([&](TCHAR InChar) { EParseState ReturnVal = EParseState::Cancel; if (FChar::IsDigit(InChar)) { // First char can't be a number (C++ standard)
				if (bFirstChar)
				{
					ReturnVal = EParseState::Cancel;
				}
				else
				{
					ReturnVal = EParseState::Continue;
				}
			}
			else if (FChar::IsAlpha(InChar) || InChar == '_')
			{
				ReturnVal = EParseState::Continue;
			}
			// @todo #JohnB: Unfortunately, it is hard to differentiate identifier strings from other things,
			//					which may share some of the same characters in the future.
			//					So you are just going to have to reserve all of a-z,A-Z,_ for identifiers,
			//					and not cancel when an odd character is encountered, unless we're parsing the first character. else if (!bFirstChar) { ReturnVal = EParseState::StopBefore; } else { ReturnVal = EParseState::Cancel; } bFirstChar = false; return ReturnVal; }, Accumulate)
```

<a id="sym-535790"></a>

## FVMReflectionParser::ParseIdentifier::__anona6c8f4910902

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 495 · function

```
FVMReflectionParser::ParseIdentifier::__anona6c8f4910902(TCHAR InChar)
```

Лямбда AST · строки 495–530

```
494 Захват лямбды — [&]
496 Объявляет — EParseState ReturnVal = EParseState::Cancel;
498 Если (FChar::IsDigit(InChar))
501   Если (bFirstChar)
503     Записывает в ReturnVal значение EParseState::Cancel
505   Иначе
507     Записывает в ReturnVal значение EParseState::Continue
510 Иначе
510   Если (FChar::IsAlpha(InChar) || InChar == '_')
512     Записывает в ReturnVal значение EParseState::Continue
518   Иначе
518     Если (!bFirstChar)
520       Записывает в ReturnVal значение EParseState::StopBefore
522     Иначе
524       Записывает в ReturnVal значение EParseState::Cancel
527 Записывает в bFirstChar значение false
529 Возвращает ReturnVal
```

<a id="sym-535791"></a>

## FVMReflectionParser::ParseArraySubscript

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 533 · function

```
TOptional<FStringToken> FVMReflectionParser::ParseArraySubscript(const FTokenStream & InStream,FStringToken * Accumulate)
```

AST · строки 533–582

```
537 Операция — enum class EArrayState { AS_SubEntry, AS_ElementIndex, AS_SubEnd }
544 Объявляет — EArrayState State;
546 Возвращает InStream.ParseToken([&](TCHAR InChar) { if (State == EArrayState::AS_SubEntry) { if (InChar == '[') { State = EArrayState::AS_ElementIndex; return EParseState::Continue; } else { return EParseState::Cancel; } } else if (State == EArrayState::AS_ElementIndex) { // @todo #JohnB: Perhaps just delay implementation of this operator, and get the rest of the easier things working, // and return to this when the meat of the feature is functional? // @todo #JohnB: Need to support identifier parsing here for Vars, not just raw numbers // (think this will be complicated...possibly very complicated) // UPDATE: Yea, I think you will need to review how operators are implemented, // as your implementation is diverging from this (I think) // @todo #JohnB: IMPORTANT: Maybe the array subscript should be treated as a grouping instead? } else // if (State == EArrayState::AS_SubEnd) { // @todo #JohnB } // @todo #JohnB: Remove, used to get rid of compiler error temporarily return EParseState::Cancel; }, Accumulate)
```

<a id="sym-535792"></a>

## FVMReflectionParser::ParseArraySubscript::__anona6c8f4910a02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 547 · function

```
FVMReflectionParser::ParseArraySubscript::__anona6c8f4910a02(TCHAR InChar)
```

Лямбда AST · строки 547–581

```
546 Захват лямбды — [&]
548 Если (State == EArrayState::AS_SubEntry)
550   Если (InChar == '[')
552     Записывает в State значение EArrayState::AS_ElementIndex
554     Возвращает EParseState::Continue
556   Иначе
558     Возвращает EParseState::Cancel
561 Иначе
561   Если (State == EArrayState::AS_ElementIndex)
573   Иначе
579 Возвращает EParseState::Cancel
```

<a id="sym-535793"></a>

## FVMReflectionParser::TestConstruct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 605 · function

```
void FVMReflectionParser::TestConstruct()
```

AST · строки 605–687

```
607 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) { TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol('$'); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), FLeftAssociativityOp()); } return TOptional<FExpressionError>(); })
619 Вызывает TokenDefinitions.DefineToken([](FExpressionTokenConsumer& Consumer) { TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol('~'); if (Token.IsSet()) { Consumer.Add(Token.GetValue(), FRightAssociativityOp()); } return TOptional<FExpressionError>(); })
631 Вызывает Grammar.DefineBinaryOperator<FLeftAssociativityOp>(1000, EAssociativity::LeftToRight)
632 Вызывает Grammar.DefineBinaryOperator<FRightAssociativityOp>(1001, EAssociativity::RightToLeft)
635 Вызывает TestOpJumpTable.MapBinary<FLeftAssociativityOp>( [](FIdentifier A, FIdentifier B, const FTestResultPointer* Context) -> FExpressionResult { FTestResult* RealContext = (Context != nullptr ? Context->Result : nullptr); if (RealContext != nullptr) { FString& ResultStr = RealContext->ResultStr; if (ResultStr.Len() == 0) { ResultStr += A.IdentifierName; } ResultStr += B.IdentifierName; } else { return MakeError(FText::FromString(TEXT("Invalid Context."))); } // Always return a blank identifier return MakeValue(FIdentifier(TEXT("BlankDotOpReturn"))); })
660 Вызывает TestOpJumpTable.MapBinary<FRightAssociativityOp>( [](FIdentifier A, FIdentifier B, const FTestResultPointer* Context) -> FExpressionResult { FTestResult* RealContext = (Context != nullptr ? Context->Result : nullptr); if (RealContext != nullptr) { FString& ResultStr = RealContext->ResultStr; if (ResultStr.Len() == 0) { ResultStr += A.IdentifierName; ResultStr += B.IdentifierName; } else { ResultStr += A.IdentifierName; } } else { return MakeError(FText::FromString(TEXT("Invalid Context."))); } // Always return a blank identifier return MakeValue(FIdentifier(TEXT("BlankDotOpReturn"))); })
```

<a id="sym-535794"></a>

## FVMReflectionParser::TestConstruct::__anona6c8f4910b02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 608 · function

```
FVMReflectionParser::TestConstruct::__anona6c8f4910b02(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 608–617

```
607 Захват лямбды — []
609 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol('$');
611 Если (Token.IsSet())
613   Вызывает Consumer.Add(Token.GetValue(), FLeftAssociativityOp())
616 Возвращает TOptional<FExpressionError>()
```

<a id="sym-535795"></a>

## FVMReflectionParser::TestConstruct::__anona6c8f4910c02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 620 · function

```
FVMReflectionParser::TestConstruct::__anona6c8f4910c02(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 620–629

```
619 Захват лямбды — []
621 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseSymbol('~');
623 Если (Token.IsSet())
625   Вызывает Consumer.Add(Token.GetValue(), FRightAssociativityOp())
628 Возвращает TOptional<FExpressionError>()
```

<a id="sym-535796"></a>

## FVMReflectionParser::TestConstruct::__anona6c8f4910d02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 637 · function

```
FExpressionResult FVMReflectionParser::TestConstruct::__anona6c8f4910d02(FIdentifier A, FIdentifier B, const FTestResultPointer* Context)
```

Лямбда AST · строки 637–658

```
636 Захват лямбды — []
638 Объявляет — FTestResult* RealContext = (Context != nullptr ? Context->Result : nullptr);
640 Если (RealContext != nullptr)
642   Объявляет — FString& ResultStr = RealContext->ResultStr;
644   Если (ResultStr.Len() == 0)
646     Обновляет ResultStr операцией += с A.IdentifierName
649   Обновляет ResultStr операцией += с B.IdentifierName
651 Иначе
653   Возвращает MakeError(FText::FromString(TEXT("Invalid Context.")))
657 Возвращает MakeValue(FIdentifier(TEXT("BlankDotOpReturn")))
```

<a id="sym-535797"></a>

## FVMReflectionParser::TestConstruct::__anona6c8f4910e02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 662 · function

```
FExpressionResult FVMReflectionParser::TestConstruct::__anona6c8f4910e02(FIdentifier A, FIdentifier B, const FTestResultPointer* Context)
```

Лямбда AST · строки 662–686

```
661 Захват лямбды — []
663 Объявляет — FTestResult* RealContext = (Context != nullptr ? Context->Result : nullptr);
665 Если (RealContext != nullptr)
667   Объявляет — FString& ResultStr = RealContext->ResultStr;
669   Если (ResultStr.Len() == 0)
671     Обновляет ResultStr операцией += с A.IdentifierName
672     Обновляет ResultStr операцией += с B.IdentifierName
674   Иначе
676     Обновляет ResultStr операцией += с A.IdentifierName
679 Иначе
681   Возвращает MakeError(FText::FromString(TEXT("Invalid Context.")))
685 Возвращает MakeValue(FIdentifier(TEXT("BlankDotOpReturn")))
```

<a id="sym-535798"></a>

## FVMReflectionParser::TestEvaluate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 689 · function

```
TValueOrError<FString,FExpressionError> FVMReflectionParser::TestEvaluate(const TCHAR * InExpression) const
```

AST · строки 689–705

```
691 Объявляет — FTestResult TestResult;
692 Объявляет — FTestResultPointer TestResultPointer(&TestResult);
694 Объявляет — TValueOrError<FExpressionNode, FExpressionError> Result = ExpressionParser::Evaluate(InExpression, TokenDefinitions, Grammar, TestOpJumpTable, &TestResultPointer);
697 Если (Result.IsValid())
699   Возвращает MakeValue(TestResult.ResultStr)
701 Иначе
703   Возвращает MakeError(Result.GetError())
```

<a id="sym-535799"></a>

## TestExpression

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 707 · function

```
bool TestExpression(FAutomationTestBase * Test,const TCHAR * Expression,const TCHAR * Expected)
```

AST · строки 707–728

```
709 Объявляет — FVMReflectionParser Parser;
711 Вызывает Parser.TestConstruct()
713 Объявляет — TValueOrError<FString, FExpressionError> Result = Parser.TestEvaluate(Expression);
715 Если (!Result.IsValid())
717   Вызывает Test->AddError(Result.GetError().Text.ToString())
718   Возвращает false
721 Если (Result.GetValue() != Expected)
723   Вызывает Test->AddError(FString::Printf(TEXT("'%s' evaluation results: %s != %s"), Expression, *Result.GetValue(), Expected))
724   Возвращает false
727 Возвращает true
```

<a id="sym-535800"></a>

## FLTRAssociativtyExpressionsTest::RunTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 733 · function

```
bool FLTRAssociativtyExpressionsTest::RunTest(const FString & Parameters)
```

AST · строки 733–739

```
735 Вызывает TestTrue(TEXT("Expression with LeftToRight associativity did not evaluate left to right."), TestExpression(this, TEXT("A $ B $ C $ D $ E"), TEXT("ABCDE")))
738 Возвращает true
```

<a id="sym-535801"></a>

## FRTLAssociativtyExpressionsTest::RunTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NUTUtilReflectionParser.cpp, строка 744 · function

```
bool FRTLAssociativtyExpressionsTest::RunTest(const FString & Parameters)
```

AST · строки 744–750

```
746 Вызывает TestTrue(TEXT("Expression with RightToLeft associativity did not evaluate right to left."), TestExpression(this, TEXT("A ~ B ~ C ~ D ~ E"), TEXT("DECBA")))
749 Возвращает true
```

<a id="sym-535802"></a>

## IMPLEMENT_GET_PRIVATE_VAR

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 21 · prototype

```
IMPLEMENT_GET_PRIVATE_VAR(FRepLayout,Cmds,TArray<FRepLayoutCmd>)
```

[Одноимённые определения макроса](macros.md#macro-646)

Комментарий исходника

```
Enable access to FRepLayout.Cmds
```

<a id="sym-535803"></a>

## IMPLEMENT_FIELD

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 24 · prototype

```
IMPLEMENT_FIELD(FNetPropertyHook)
```

[Одноимённые определения макроса](macros.md#macro-641)

<a id="sym-535804"></a>

## FProcessEventHook::AddRPCHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 41 · function

```
void FProcessEventHook::AddRPCHook(UWorld * InWorld,FOnProcessNetEvent InHook)
```

AST · строки 41–45

```
43 Вызывает PreAddHook()
44 Вызывает NetEventHooks.Add(InWorld, InHook)
```

<a id="sym-535805"></a>

## FProcessEventHook::RemoveRPCHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 47 · function

```
void FProcessEventHook::RemoveRPCHook(UWorld * InWorld)
```

AST · строки 47–51

```
49 Вызывает NetEventHooks.Remove(InWorld)
50 Вызывает PostRemoveHook()
```

<a id="sym-535806"></a>

## FProcessEventHook::AddEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 53 · function

```
void FProcessEventHook::AddEventHook(UWorld * InWorld,FOnProcessNetEvent InHook)
```

AST · строки 53–57

```
55 Вызывает PreAddHook()
56 Вызывает EventHooks.Add(InWorld, InHook)
```

<a id="sym-535807"></a>

## FProcessEventHook::RemoveEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 59 · function

```
void FProcessEventHook::RemoveEventHook(UWorld * InWorld)
```

AST · строки 59–63

```
61 Вызывает EventHooks.Remove(InWorld)
62 Вызывает PostRemoveHook()
```

<a id="sym-535808"></a>

## FProcessEventHook::AddGlobalRPCHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 65 · function

```
FDelegateHandle FProcessEventHook::AddGlobalRPCHook(FOnProcessNetEvent InHook)
```

AST · строки 65–71

```
67 Вызывает PreAddHook()
68 Вызывает GlobalNetEventHooks.Add(InHook)
70 Возвращает GlobalNetEventHooks.Last().GetHandle()
```

<a id="sym-535809"></a>

## FProcessEventHook::RemoveGlobalRPCHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 73 · function

```
void FProcessEventHook::RemoveGlobalRPCHook(FDelegateHandle InHandle)
```

AST · строки 73–83

```
75 Объявляет — int32 Idx = GlobalNetEventHooks.IndexOfByPredicate( [&InHandle](const FOnProcessNetEvent& CurEntry) { return CurEntry.GetHandle() == InHandle; });
81 Вызывает GlobalNetEventHooks.RemoveAt(Idx)
82 Вызывает PostRemoveHook()
```

<a id="sym-535810"></a>

## FProcessEventHook::RemoveGlobalRPCHook::__anon51d871960102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 77 · function

```
FProcessEventHook::RemoveGlobalRPCHook::__anon51d871960102(const FOnProcessNetEvent& CurEntry)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&InHandle]
78 Возвращает CurEntry.GetHandle() == InHandle
```

<a id="sym-535811"></a>

## FProcessEventHook::AddGlobalEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 85 · function

```
FDelegateHandle FProcessEventHook::AddGlobalEventHook(FOnProcessNetEvent InHook)
```

AST · строки 85–91

```
87 Вызывает PreAddHook()
88 Вызывает GlobalEventHooks.Add(InHook)
90 Возвращает GlobalEventHooks.Last().GetHandle()
```

<a id="sym-535812"></a>

## FProcessEventHook::RemoveGlobalEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 93 · function

```
void FProcessEventHook::RemoveGlobalEventHook(FDelegateHandle InHandle)
```

AST · строки 93–103

```
95 Объявляет — int32 Idx = GlobalEventHooks.IndexOfByPredicate( [&InHandle](const FOnProcessNetEvent& CurEntry) { return CurEntry.GetHandle() == InHandle; });
101 Вызывает GlobalEventHooks.RemoveAt(Idx)
102 Вызывает PostRemoveHook()
```

<a id="sym-535813"></a>

## FProcessEventHook::RemoveGlobalEventHook::__anon51d871960202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 97 · function

```
FProcessEventHook::RemoveGlobalEventHook::__anon51d871960202(const FOnProcessNetEvent& CurEntry)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [&InHandle]
98 Возвращает CurEntry.GetHandle() == InHandle
```

<a id="sym-535814"></a>

## FProcessEventHook::PreAddHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 105 · function

```
void FProcessEventHook::PreAddHook()
```

AST · строки 105–115

```
107 Ветка препроцессора — #if !UE_BUILD_SHIPPING
108   Если (NetEventHooks.Num() == 0 && EventHooks.Num() == 0)
110     Вызывает AActor::ProcessEventDelegate.BindRaw(this, &FProcessEventHook::HandleProcessEvent)
112   Ветка препроцессора — #else
113     Вызывает check(false)
```

<a id="sym-535815"></a>

## FProcessEventHook::PostRemoveHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 117 · function

```
void FProcessEventHook::PostRemoveHook()
```

AST · строки 117–127

```
119 Ветка препроцессора — #if !UE_BUILD_SHIPPING
120   Если (NetEventHooks.Num() == 0 && EventHooks.Num() == 0)
122     Вызывает AActor::ProcessEventDelegate.Unbind()
124   Ветка препроцессора — #else
125     Вызывает check(false)
```

<a id="sym-535816"></a>

## FProcessEventHook::HandleProcessEvent

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 129 · function

```
bool FProcessEventHook::HandleProcessEvent(AActor * Actor,UFunction * Function,void * Parameters)
```

AST · строки 129–162

```
131 Объявляет — bool bBlockEvent = false;
133 Если (Actor != nullptr && Function != nullptr)
135   Объявляет — bool bNetClientRPC = !!(Function->FunctionFlags & FUNC_Net) && !!(Function->FunctionFlags & FUNC_NetClient);
136   Объявляет — bool bValidEvent = (bNetClientRPC && NetEventHooks.Num() > 0) || EventHooks.Num() > 0;
138   Если (bValidEvent)
140     Объявляет — UWorld* CurWorld = Actor->GetWorld();
142     Если (CurWorld != nullptr)
144       Объявляет — FOnProcessNetEvent* Hook = (bNetClientRPC ? NetEventHooks.Find(CurWorld) : EventHooks.Find(CurWorld));
146       Если (Hook != nullptr)
148         Вызывает Hook->Execute(Actor, Function, Parameters, bBlockEvent)
153   Объявляет — bool bNetServerRPC = !!(Function->FunctionFlags & FUNC_Net) && !!(Function->FunctionFlags & FUNC_NetServer);
155   Перебор — for (const FOnProcessNetEvent& Hook : (bNetClientRPC || bNetServerRPC ? GlobalNetEventHooks : GlobalEventHooks))
157     Вызывает Hook.Execute(Actor, Function, Parameters, bBlockEvent)
161 Возвращает bBlockEvent
```

<a id="sym-535817"></a>

## FNetworkNotifyHook::NotifyAcceptingConnection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 169 · function

```
EAcceptConnection::Type FNetworkNotifyHook::NotifyAcceptingConnection()
```

AST · строки 169–185

```
171 Объявляет — EAcceptConnection::Type ReturnVal = EAcceptConnection::Ignore;
173 Если (NotifyAcceptingConnectionDelegate.IsBound())
175   Записывает в ReturnVal значение NotifyAcceptingConnectionDelegate.Execute()
179 Если (HookedNotify != NULL)
181   Записывает в ReturnVal значение HookedNotify->NotifyAcceptingConnection()
184 Возвращает ReturnVal
```

<a id="sym-535818"></a>

## FNetworkNotifyHook::NotifyAcceptedConnection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 187 · function

```
void FNetworkNotifyHook::NotifyAcceptedConnection(UNetConnection * Connection)
```

AST · строки 187–195

```
189 Вызывает NotifyAcceptedConnectionDelegate.ExecuteIfBound(Connection)
191 Если (HookedNotify != NULL)
193   Вызывает HookedNotify->NotifyAcceptedConnection(Connection)
```

<a id="sym-535819"></a>

## FNetworkNotifyHook::NotifyAcceptingChannel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 197 · function

```
bool FNetworkNotifyHook::NotifyAcceptingChannel(UChannel * Channel)
```

AST · строки 197–213

```
199 Объявляет — bool bReturnVal = false;
201 Если (NotifyAcceptingChannelDelegate.IsBound())
203   Записывает в bReturnVal значение NotifyAcceptingChannelDelegate.Execute(Channel)
207 Если (HookedNotify != NULL)
209   Записывает в bReturnVal значение HookedNotify->NotifyAcceptingChannel(Channel)
212 Возвращает bReturnVal
```

<a id="sym-535820"></a>

## FNetworkNotifyHook::NotifyControlMessage

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 215 · function

```
void FNetworkNotifyHook::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

AST · строки 215–229

```
217 Объявляет — bool bHandled = false;
219 Если (NotifyControlMessageDelegate.IsBound())
221   Записывает в bHandled значение NotifyControlMessageDelegate.Execute(Connection, MessageType, Bunch)
225 Если (!bHandled && HookedNotify != NULL)
227   Вызывает HookedNotify->NotifyControlMessage(Connection, MessageType, Bunch)
```

<a id="sym-535821"></a>

## FWorldTickHook::FInternalGCObject::AddReferencedObjects

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 236 · function

```
void FWorldTickHook::FInternalGCObject::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Owner->AttachedWorld. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 236–239

```
238 Вызывает Collector.AddReferencedObject(Owner->AttachedWorld)
```

<a id="sym-535822"></a>

## FWorldTickHook::FInternalGCObject::GetReferencerName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 241 · function

```
FString FWorldTickHook::FInternalGCObject::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FWorldTickHook::FInternalGCObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–244

```
243 Возвращает TEXT("FWorldTickHook::FInternalGCObject")
```

<a id="sym-535823"></a>

## FWorldTickHook::Init

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 246 · function

```
void FWorldTickHook::Init()
```

AST · строки 246–253

```
248 Если (AttachedWorld != nullptr)
250   Записывает в TickDispatchDelegateHandle значение AttachedWorld->OnTickDispatch().AddRaw(this, &FWorldTickHook::TickDispatch)
251   Записывает в PostTickFlushDelegateHandle значение AttachedWorld->OnPostTickFlush().AddRaw(this, &FWorldTickHook::PostTickFlush)
```

<a id="sym-535824"></a>

## FWorldTickHook::Cleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 255 · function

```
void FWorldTickHook::Cleanup()
```

AST · строки 255–264

```
257 Если (AttachedWorld != nullptr)
259   Вызывает AttachedWorld->OnPostTickFlush().Remove(PostTickFlushDelegateHandle)
260   Вызывает AttachedWorld->OnTickDispatch().Remove(TickDispatchDelegateHandle)
263 Записывает в AttachedWorld значение nullptr
```

<a id="sym-535825"></a>

## FWorldTickHook::TickDispatch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 266 · function

```
void FWorldTickHook::TickDispatch(float DeltaTime)
```

Выполняет присваивание GActiveLogWorld из AttachedWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в GActiveLogWorld значение AttachedWorld
```

<a id="sym-535826"></a>

## FWorldTickHook::PostTickFlush

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 271 · function

```
void FWorldTickHook::PostTickFlush()
```

Выполняет присваивание GActiveLogWorld из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–274

```
273 Записывает в GActiveLogWorld значение nullptr
```

<a id="sym-535827"></a>

## FScopedNetObjectReplace::FScopedNetObjectReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 281 · function

```
FScopedNetObjectReplace::FScopedNetObjectReplace(UClientUnitTest * InUnitTest,UObject * InObjToReplace,UObject * InObjReplacement)
```

AST · строки 281–306

```
282 Инициализирует — : UnitTest(InUnitTest) , ObjToReplace(InObjToReplace)
285 Объявляет — UNetConnection* UnitConn = (UnitTest != nullptr && UnitTest->MinClient != nullptr ? UnitTest->MinClient->GetConn() : nullptr);
287 Если (UnitConn != nullptr)
289   Объявляет — UUnitTestPackageMap* PackageMap = Cast<UUnitTestPackageMap>(UnitConn->PackageMap);
291   Если (PackageMap != nullptr)
293     Вызывает check(!PackageMap->ReplaceObjects.Contains(ObjToReplace))
295     Вызывает PackageMap->ReplaceObjects.Add(ObjToReplace, InObjReplacement)
297   Иначе
299     Вызывает check(false)
302 Иначе
304   Вызывает check(false)
```

<a id="sym-535828"></a>

## FScopedNetObjectReplace::~FScopedNetObjectReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 308 · function

```
FScopedNetObjectReplace::~FScopedNetObjectReplace()
```

AST · строки 308–331

```
310 Объявляет — UNetConnection* UnitConn = (UnitTest != nullptr && UnitTest->MinClient != nullptr ? UnitTest->MinClient->GetConn() : nullptr);
312 Если (UnitConn != nullptr)
314   Объявляет — UUnitTestPackageMap* PackageMap = Cast<UUnitTestPackageMap>(UnitConn->PackageMap);
316   Если (PackageMap != nullptr)
318     Вызывает check(PackageMap->ReplaceObjects.Contains(ObjToReplace))
320     Вызывает PackageMap->ReplaceObjects.Remove(ObjToReplace)
322   Иначе
324     Вызывает check(false)
327 Иначе
329   Вызывает check(false)
```

<a id="sym-535829"></a>

## FScopedNetNameReplace::FScopedNetNameReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 337 · function

```
FScopedNetNameReplace::FScopedNetNameReplace(UMinimalClient * InMinClient,const FOnSerializeName::FDelegate & InDelegate)
```

AST · строки 337–348

```
338 Инициализирует — : MinClient(InMinClient) , Handle()
341 Объявляет — UNetConnection* UnitConn = (MinClient != nullptr ? MinClient->GetConn() : nullptr);
342 Объявляет — UUnitTestPackageMap* PackageMap = (UnitConn != nullptr ? Cast<UUnitTestPackageMap>(UnitConn->PackageMap) : nullptr);
344 Если (PackageMap != nullptr)
346   Записывает в Handle значение PackageMap->OnSerializeName.Add(InDelegate)
```

<a id="sym-535830"></a>

## __anon51d871960302

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 353 · function

```
__anon51d871960302(bool bPreSerialize, bool& bSerializedName, FArchive&Ar, FName& InName)
```

Лямбда AST · строки 353–365

```
352 Захват лямбды — [InNameToReplace, InNameReplacement]
354 Если (InName == InNameToReplace)
356   Если (Ar.IsSaving() && bPreSerialize)
358     Записывает в InName значение InNameReplacement
360   Иначе
360     Если (Ar.IsLoading() && !bPreSerialize)
362       Записывает в InName значение InNameReplacement
```

<a id="sym-535831"></a>

## FScopedNetNameReplace::FScopedNetNameReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 350 · function

```
FScopedNetNameReplace::FScopedNetNameReplace(UMinimalClient * InMinClient,FName InNameToReplace,FName InNameReplacement)
```

AST · строки 350–367

```
351 Инициализирует — : FScopedNetNameReplace(InMinClient, FOnSerializeName::FDelegate::CreateLambda( [InNameToReplace, InNameReplacement](bool bPreSerialize, bool& bSerializedName, FArchive&Ar, FName& InName) { if (InName == InNameToReplace) { if (Ar.IsSaving() && bPreSerialize) { InName = InNameReplacement; } else if (Ar.IsLoading() && !bPreSerialize) { InName = InNameReplacement; } } }))
366 Пустое тело функции.
```

<a id="sym-535832"></a>

## FScopedNetNameReplace::~FScopedNetNameReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 369 · function

```
FScopedNetNameReplace::~FScopedNetNameReplace()
```

AST · строки 369–381

```
371 Если (Handle.IsValid())
373   Объявляет — UNetConnection* UnitConn = (MinClient != nullptr ? MinClient->GetConn() : nullptr);
374   Объявляет — UUnitTestPackageMap* PackageMap = (UnitConn != nullptr ? Cast<UUnitTestPackageMap>(UnitConn->PackageMap) : nullptr);
376   Если (PackageMap != nullptr)
378     Вызывает PackageMap->OnSerializeName.Remove(Handle)
```

<a id="sym-535833"></a>

## FScopedRPCParamReplace::FScopedRPCParamReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 387 · function

```
FScopedRPCParamReplace::FScopedRPCParamReplace(UMinimalClient * InMinClient,UFunction * InTargetRPC,FString InParamName,const FOnNetSerializeItem & InSerializeHook)
```

AST · строки 387–426

```
389 Инициализирует — : ParamRepCmd(nullptr) , OriginalParam(nullptr)
392 Объявляет — TSharedPtr<FRepLayout> FuncRepLayout;
394 Если (UNetConnection* UnitConn = (InMinClient != nullptr ? InMinClient->GetConn() : nullptr))
396   Если (UNetDriver* NetDriver = UnitConn->GetDriver())
398     Записывает в FuncRepLayout значение NetDriver->GetFunctionRepLayout(InTargetRPC)
402 Если (FuncRepLayout.IsValid())
404   Объявляет — TArray<FRepLayoutCmd>& Cmds = GET_PRIVATE(FRepLayout, FuncRepLayout.Get(), Cmds);
406   Перебор — for (FRepLayoutCmd& CurCmd : Cmds)
408     Если (FProperty* CurProp = CurCmd.Property)
410       Если (CurProp->GetName() == InParamName)
412         Записывает в ParamRepCmd значение &CurCmd
413         Записывает в OriginalParam значение CurProp
415         Объявляет — FNetPropertyHook* HookParam = GetMutableDefault<FNetPropertyHook>();
417         Записывает в HookParam->SerializeHook значение InSerializeHook
419         Записывает в ParamRepCmd->Property значение HookParam
421         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-535834"></a>

## FScopedRPCParamReplace::~FScopedRPCParamReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 429 · function

```
FScopedRPCParamReplace::~FScopedRPCParamReplace()
```

AST · строки 429–440

```
431 Вызывает GetMutableDefault<FNetPropertyHook>()->SerializeHook.Unbind()
433 Если (ParamRepCmd != nullptr)
435   Записывает в ParamRepCmd->Property значение OriginalParam
438 Записывает в ParamRepCmd значение nullptr
439 Записывает в OriginalParam значение nullptr
```

<a id="sym-535835"></a>

## FNetPropertyHook::NetSerializeItem

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 446 · function

```
bool FNetPropertyHook::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 446–456

```
448 Объявляет — bool bReturnVal = false;
450 Если (SerializeHook.IsBound())
452   Записывает в bReturnVal значение SerializeHook.Execute(Ar, Map, Data, MetaData)
455 Возвращает bReturnVal
```

<a id="sym-535836"></a>

## NUTNet::HandleBeaconReplicate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 463 · function

```
void NUTNet::HandleBeaconReplicate(AActor * InBeacon,UNetConnection * InConnection)
```

AST с фрагментами · строки 463–470

```
467 Вызывает InBeacon->SetNetDriverName(InConnection->Driver->NetDriverName)
469 Фрагмент с неоднозначным синтаксисом — FVMReflection(InBeacon)->
469 Записывает в *"BeaconConnection" значение InConnection
```

<a id="sym-535837"></a>

## NUTNet::CreateUnitTestWorld

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 473 · function

```
UWorld * NUTNet::CreateUnitTestWorld(bool bHookTick)
```

AST · строки 473–538

```
475 Объявляет — UWorld* ReturnVal = NULL;
479 Ветка препроцессора — #ifndef PRIVATE_GIsRunningCommandlet
480   Объявляет — bool bIsCommandlet = PRIVATE_GIsRunningCommandlet;
482   Записывает в PRIVATE_GIsRunningCommandlet значение false
485 Записывает в ReturnVal значение UWorld::CreateWorld(EWorldType::None, false)
487 Ветка препроцессора — #ifndef PRIVATE_GIsRunningCommandlet
488   Записывает в PRIVATE_GIsRunningCommandlet значение bIsCommandlet
492 Если (ReturnVal != NULL)
494   Вызывает UnitTestWorlds.Add(ReturnVal)
497   Если (bHookTick)
499     Объявляет — FWorldTickHook* TickHook = new FWorldTickHook(ReturnVal);
501     Вызывает ActiveTickHooks.Add(TickHook)
503     Вызывает TickHook->Init()
508   Вызывает ReturnVal->SetBegunPlay(true)
511   Записывает в ReturnVal->bActorsInitialized значение true
515   Если (!GIsEditor)
517     Объявляет — AWorldSettings* CurSettings = ReturnVal->GetWorldSettings();
519     Если (CurSettings != NULL)
521       Объявляет — ULocalPlayer* PrimLocPlayer = GEngine->GetFirstGamePlayer(NUTUtil::GetPrimaryWorld());
522       Объявляет — APlayerController* PrimPC = (PrimLocPlayer != NULL ? ToRawPtr(PrimLocPlayer->PlayerController) : NULL);
523       Объявляет — APlayerState* PrimState = (PrimPC != NULL ? ToRawPtr(PrimPC->PlayerState) : NULL);
525       Если (PrimState != NULL)
527         Вызывает CurSettings->SetPauserPlayerState(PrimState)
533   Объявляет — FWorldContext& CurContext = GEngine->CreateNewWorldContext(EWorldType::None);
534   Вызывает CurContext.SetCurrentWorld(ReturnVal)
537 Возвращает ReturnVal
```

<a id="sym-535838"></a>

## NUTNet::MarkUnitTestWorldForCleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 540 · function

```
void NUTNet::MarkUnitTestWorldForCleanup(UWorld * CleanupWorld,bool bImmediate)
```

AST · строки 540–553

```
542 Вызывает UnitTestWorlds.Remove(CleanupWorld)
543 Вызывает PendingUnitWorldCleanup.Add(CleanupWorld)
545 Если (!bImmediate)
547   Вызывает GEngine->DeferredCommands.AddUnique(TEXT("CleanupUnitTestWorlds"))
549 Иначе
551   Вызывает CleanupUnitTestWorlds()
```

<a id="sym-535839"></a>

## NUTNet::CleanupUnitTestWorlds

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 555 · function

```
void NUTNet::CleanupUnitTestWorlds()
```

AST · строки 555–604

```
557 Цикл — for (auto CleanupIt=PendingUnitWorldCleanup.CreateIterator(); CleanupIt; ++CleanupIt)
559   Объявляет — UWorld* CurWorld = *CleanupIt;
562   Цикл — for (TActorIterator<AActor> ActorIt(CurWorld); ActorIt; ++ActorIt)
564     Перебор — for (UActorComponent* CurComp : ActorIt->GetComponents())
566       Если (CurComp->HasBegunPlay())
569         Объявляет — bool bBeginDestroyed = CurComp->HasAnyFlags(RF_BeginDestroyed);
571         Вызывает CurComp->SetFlags(RF_BeginDestroyed)
573         Вызывает CurComp->UActorComponent::EndPlay(EEndPlayReason::Quit)
575         Если (!bBeginDestroyed)
577           Вызывает CurComp->ClearFlags(RF_BeginDestroyed)
584   Объявляет — int32 TickHookIdx = ActiveTickHooks.IndexOfByPredicate( [&CurWorld](const FWorldTickHook* CurTickHook) { return CurTickHook != NULL && CurTickHook->AttachedWorld == CurWorld; });
590   Если (TickHookIdx != INDEX_NONE)
592     Вызывает ActiveTickHooks.RemoveAt(TickHookIdx)
595   Вызывает GEngine->DestroyWorldContext(CurWorld)
596   Вызывает CurWorld->DestroyWorld(false)
599 Вызывает PendingUnitWorldCleanup.Empty()
603 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
```

<a id="sym-535840"></a>

## NUTNet::CleanupUnitTestWorlds::__anon51d871960402

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 586 · function

```
NUTNet::CleanupUnitTestWorlds::__anon51d871960402(const FWorldTickHook* CurTickHook)
```

Лямбда AST · строки 586–588

```
585 Захват лямбды — [&CurWorld]
587 Возвращает CurTickHook != NULL && CurTickHook->AttachedWorld == CurWorld
```

<a id="sym-535841"></a>

## NUTNet::IsUnitTestWorld

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/NUTUtilNet.cpp, строка 606 · function

```
bool NUTNet::IsUnitTestWorld(UWorld * InWorld)
```

Возвращает результат UnitTestWorlds.Contains с аргументами InWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает UnitTestWorlds.Contains(InWorld)
```

<a id="sym-535842"></a>

## UUnitTestActorChannel::UUnitTestActorChannel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestActorChannel.cpp, строка 16 · function

```
UUnitTestActorChannel::UUnitTestActorChannel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–23

```
17 Инициализирует — : Super(ObjectInitializer) , MinClient(nullptr)
20 Ветка препроцессора — #if !UE_BUILD_SHIPPING
21   Записывает в bBlockChannelFailure значение true
```

<a id="sym-535843"></a>

## UUnitTestActorChannel::ReceivedBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestActorChannel.cpp, строка 25 · function

```
void UUnitTestActorChannel::ReceivedBunch(FInBunch & Bunch)
```

AST · строки 25–36

```
28 Если (Actor == nullptr)
30   Записывает в GIsInitializingActorChan значение true
33 Вызывает Super::ReceivedBunch(Bunch)
35 Записывает в GIsInitializingActorChan значение false
```

<a id="sym-535844"></a>

## UUnitTestActorChannel::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestActorChannel.cpp, строка 38 · function

```
void UUnitTestActorChannel::Tick()
```

AST · строки 38–53

```
40 Объявляет — UNetConnection* OldReceiveUnitConn = GActiveReceiveUnitConnection;
43 Если (Actor == nullptr && QueuedBunches.Num() > 0)
45   Записывает в GIsInitializingActorChan значение true
46   Записывает в GActiveReceiveUnitConnection значение Connection
49 Вызывает Super::Tick()
51 Записывает в GActiveReceiveUnitConnection значение OldReceiveUnitConn
52 Записывает в GIsInitializingActorChan значение false
```

<a id="sym-535845"></a>

## UUnitTestActorChannel::NotifyActorChannelOpen

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestActorChannel.cpp, строка 55 · function

```
void UUnitTestActorChannel::NotifyActorChannelOpen(AActor * InActor,FInBunch & InBunch)
```

AST · строки 55–94

```
57 Объявляет — APlayerController* PC = Cast<APlayerController>(InActor);
59 Вызывает InActor->SetNetDriverName(Connection->Driver->NetDriverName)
62 Если (PC != nullptr)
64   Объявляет — uint8 NetPlayerIndex = 0;
66   Операция — InBunch << NetPlayerIndex
69   Вызывает check(NetPlayerIndex == 0)
71   Если (NetPlayerIndex == 0 && Connection->Driver != nullptr && Connection == Connection->Driver->ServerConnection)
74     Вызывает PC->SetRole(ROLE_AutonomousProxy)
75     Записывает в PC->NetConnection значение Connection
77     Записывает в Connection->PlayerController значение PC
78     Записывает в Connection->OwningActor значение PC
80     Если (PC->Player == nullptr)
82       Записывает в PC->Player значение NewObject<ULocalPlayer>(GEngine, GEngine->LocalPlayerClass)
85     Вызывает check(MinClient != nullptr)
87     Вызывает MinClient->HandleClientPlayerDel.ExecuteIfBound(PC, Connection)
90 Иначе
92   Вызывает Super::NotifyActorChannelOpen(InActor, InBunch)
```

<a id="sym-535846"></a>

## UUnitTestChannel::UUnitTestChannel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestChannel.cpp, строка 14 · function

```
UUnitTestChannel::UUnitTestChannel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer) , MinClient(nullptr) , bVerifyOpen(false)
19 Записывает в ChName значение NAME_None
```

<a id="sym-535847"></a>

## UUnitTestChannel::Init

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestChannel.cpp, строка 22 · function

```
void UUnitTestChannel::Init(UNetConnection * InConnection,int32 InChIndex,EChannelCreateFlags CreateFlags)
```

AST · строки 22–36

```
25 Если (ChName == NAME_None)
27   Если (InChIndex != 0)
29     Вызывает UE_LOGF(LogUnitTest, Warning, "Unit test channel type was NAME_None, for non-control channel")
32   Записывает в ChName значение NAME_Control
35 Вызывает Super::Init(InConnection, InChIndex, CreateFlags)
```

<a id="sym-535848"></a>

## UUnitTestChannel::ReceivedBunch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestChannel.cpp, строка 38 · function

```
void UUnitTestChannel::ReceivedBunch(FInBunch & Bunch)
```

AST · строки 38–44

```
40 Если (MinClient != nullptr)
42   Вызывает MinClient->ReceivedControlBunchDel.ExecuteIfBound(Bunch)
```

<a id="sym-535849"></a>

## UUnitTestChannel::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestChannel.cpp, строка 46 · function

```
void UUnitTestChannel::Tick()
```

AST · строки 46–84

```
48 Вызывает Super::Tick()
52 Если (!OpenAcked)
54   Объявляет — int32 Count = 0;
56   Цикл — for (FOutBunch* Out=OutRec; Out; Out=Out->Next)
58     Если (!Out->ReceivedAck)
60       Операция — Count++
64   Если (Count > 8)
66     Завершает вызов без значения
69   Цикл — for (FOutBunch* Out=OutRec; Out; Out=Out->Next)
71     Если (!Out->ReceivedAck)
73       Объявляет — const double Wait = Connection->Driver->GetElapsedTime() - Out->Time;
75       Если (Wait > 1.0)
77         Вызывает UE_LOGF(LogUnitTest, Log, "UnitTestChannel %i ack timeout); resending %i...", ChIndex, Out->ChSequence)
79         Вызывает Connection->SendRawBunch(*Out, 0)
```

<a id="sym-535850"></a>

## UUnitTestPackageMap::UUnitTestPackageMap

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestPackageMap.cpp, строка 14 · function

```
UUnitTestPackageMap::UUnitTestPackageMap(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer) , bWithinSerializeNewActor(false) , bPendingArchetypeSpawn(false) , ReplaceObjects() , OnSerializeName()
20 Пустое тело функции.
```

<a id="sym-535851"></a>

## UUnitTestPackageMap::SerializeObject

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestPackageMap.cpp, строка 23 · function

```
bool UUnitTestPackageMap::SerializeObject(FArchive & Ar,UClass * InClass,UObject * & Obj,FNetworkGUID * OutNetGUID)
```

AST · строки 23–82

```
25 Объявляет — bool bReturnVal = false;
27 Если (Ar.IsSaving())
29   Объявляет — UObject** ObjReplacement = ReplaceObjects.Find(Obj);
32   Объявляет — UObject* SaveObj = (ObjReplacement != nullptr ? *ObjReplacement : Obj);
34   Записывает в bReturnVal значение Super::SerializeObject(Ar, InClass, SaveObj, OutNetGUID)
36 Иначе
38   Записывает в bReturnVal значение Super::SerializeObject(Ar, InClass, Obj, OutNetGUID)
40   Если (Ar.IsLoading())
42     Объявляет — UObject** ObjReplacement = ReplaceObjects.Find(Obj);
44     Записывает в Obj значение (ObjReplacement != nullptr ? *ObjReplacement : Obj)
48 Если (bWithinSerializeNewActor)
53   Если (InClass == AActor::StaticClass() && Obj == nullptr)
55     Записывает в bPendingArchetypeSpawn значение true
59   Иначе
59     Если ((GIsInitializingActorChan || bPendingArchetypeSpawn) && InClass == UObject::StaticClass() && Obj != nullptr)
61       Объявляет — bool bBlockActor = true;
63       Вызывает check(MinClient != nullptr)
65       Вызывает MinClient->RepActorSpawnDel.ExecuteIfBound(Obj->GetClass(), GIsInitializingActorChan, bBlockActor)
67       Если (bBlockActor)
69         Вызывает UE_LOGF(LogUnitTest, Log, "Blocking replication/spawning of actor on client (add to NotifyAllowNetActor if required).")
72         Вызывает UE_LOGF(LogUnitTest, Log, "     ActorChannel: %ls, Class: %ls, Archetype: %ls", (GIsInitializingActorChan ? TEXT("true") : TEXT("false")), *Obj->GetClass()->GetFullName(), *Obj->GetFullName())
76         Записывает в Obj значение nullptr
81 Возвращает bReturnVal
```

<a id="sym-535852"></a>

## UUnitTestPackageMap::SerializeName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestPackageMap.cpp, строка 84 · function

```
bool UUnitTestPackageMap::SerializeName(FArchive & Ar,FName & InName)
```

AST · строки 84–99

```
86 Объявляет — bool bSerialized = false;
87 Объявляет — FName SaveName = InName;
89 Вызывает OnSerializeName.Broadcast(true, bSerialized, Ar, (Ar.IsSaving() ? SaveName : InName))
91 Если (!bSerialized)
93   Вызывает Super::SerializeName(Ar, (Ar.IsSaving() ? SaveName : InName))
96 Вызывает OnSerializeName.Broadcast(false, bSerialized, Ar, (Ar.IsSaving() ? SaveName : InName))
98 Возвращает true
```

<a id="sym-535853"></a>

## UUnitTestPackageMap::SerializeNewActor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Net/UnitTestPackageMap.cpp, строка 101 · function

```
bool UUnitTestPackageMap::SerializeNewActor(FArchive & Ar,class UActorChannel * Channel,class AActor * & Actor)
```

AST · строки 101–127

```
103 Объявляет — bool bReturnVal = false;
105 Записывает в bWithinSerializeNewActor значение true
106 Записывает в bPendingArchetypeSpawn значение false
110 Объявляет — FScopedLogSuppress Suppress(TEXT("LogNetPackageMap"));
112 Записывает в bReturnVal значение Super::SerializeNewActor(Ar, Channel, Actor)
115 Записывает в bPendingArchetypeSpawn значение false
116 Записывает в bWithinSerializeNewActor значение false
121 Если (GIsInitializingActorChan)
123   Записывает в bReturnVal значение false
126 Возвращает bReturnVal
```

<a id="sym-535854"></a>

## DEFINE_LOG_CATEGORY

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogUnitTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-535855"></a>

## DEFINE_LOG_CATEGORY

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(NetCodeTestNone)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-535856"></a>

## FNetcodeUnitTest::StartupModule

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 55 · function

```
void FNetcodeUnitTest::StartupModule()
```

AST · строки 55–125

```
57 Объявляет — using namespace UE::NUT;
59 Вызывает FNUTModuleInterface::StartupModule()
61 Объявляет — static bool bSetDelegate = false;
63 Если (!bSetDelegate && FParse::Param(FCommandLine::Get(), TEXT("NUTServer")))
65   Записывает в OnWorldCreatedDelegate значение FWorldDelegates::FWorldInitializationEvent::FDelegate::CreateStatic( &FNetcodeUnitTest::OnWorldCreated)
68   Записывает в OnWorldCreatedDelegateHandle значение FWorldDelegates::OnPreWorldInitialization.Add(OnWorldCreatedDelegate)
70   Записывает в bSetDelegate значение true
73 Вызывает FLogWidgetCommands::Register()
74 Вызывает FUnitTestEnvironment::Register()
86 Объявляет — FString MatchesStr;
88 Если (FParse::Param(FCommandLine::Get(), TEXT("DumpRPCs")) || FParse::Value(FCommandLine::Get(), TEXT("DumpRPCs="), MatchesStr))
90   Если (MatchesStr.Len() > 0)
92     Вызывает MatchesStr.ParseIntoArray(UNUTGlobals::Get().DumpRPCMatches, TEXT(","))
95   Записывает в DumpRPCsHandle значение FProcessEventHook::Get().AddGlobalRPCHook(FOnProcessNetEvent::CreateStatic(&FNetcodeUnitTest::DumpRPC))
99 Объявляет — FString TraceStr;
101 Если (FParse::Value(FCommandLine::Get(), TEXT("LogTrace="), TraceStr) && TraceStr.Len() > 0)
103   Вызывает GLogTrace->AddLogTrace(TraceStr, ELogTraceFlags::Partial | ELogTraceFlags::DumpTrace)
106 Если (FParse::Value(FCommandLine::Get(), TEXT("LogDebug="), TraceStr) && TraceStr.Len() > 0)
108   Вызывает GLogTrace->AddLogTrace(TraceStr, ELogTraceFlags::Partial | ELogTraceFlags::Debug)
111 Если (FParse::Value(FCommandLine::Get(), TEXT("LogCommand="), TraceStr) && TraceStr.Len() > 0)
113   Объявляет — FString LogLine;
114   Объявляет — FString Command;
116   Если (TraceStr.Split(TEXT("="), &LogLine, &Command))
118     Вызывает GLogCommandManager->AddLogCommand(LogLine, Command)
120   Иначе
122     Вызывает UE_LOGF(LogUnitTest, Warning, "LogCommand commandline parameter requires the format: -LogCommand=\"LogLine=Command\"")
```

<a id="sym-535857"></a>

## FNetcodeUnitTest::ShutdownModule

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 130 · function

```
void FNetcodeUnitTest::ShutdownModule()
```

AST с фрагментами · строки 130–185

```
132 Объявляет — using namespace UE::NUT;
135 Записывает в GUnitTestManager значение nullptr
137 Если (GTraceManager != nullptr)
139   Операция — delete GTraceManager
141   Записывает в GTraceManager значение nullptr
144 Если (GLogHookManager != nullptr)
146   Операция — delete GLogHookManager
148   Записывает в GLogHookManager значение nullptr
151 Если (GLogTrace != nullptr)
153   Операция — delete GLogTrace
155   Записывает в GLogTrace значение nullptr
158 Если (GLogCommandManager != nullptr)
160   Операция — delete GLogCommandManager
162   Записывает в GLogCommandManager значение nullptr
165 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GLogTraceManager != nullptr)
168 Операция — delete GLogTraceManager
170 Записывает в GLogTraceManager значение nullptr
172 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FLogWidgetCommands::Unregister();
176 Вызывает FUnitTestEnvironment::Unregister()
178 Если (DumpRPCsHandle.IsValid())
180   Вызывает FProcessEventHook::Get().RemoveGlobalRPCHook(DumpRPCsHandle)
181   Вызывает DumpRPCsHandle.Reset()
184 Вызывает FNUTModuleInterface::ShutdownModule()
```

<a id="sym-535858"></a>

## FNetcodeUnitTest::OnWorldCreated

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 191 · function

```
void FNetcodeUnitTest::OnWorldCreated(UWorld * UnrealWorld,const UWorld::InitializationValues IVS)
```

AST · строки 191–212

```
194 Если (GEngine != nullptr)
196   Объявляет — bool bNUTActorPresent = GEngine->RuntimeServerActors.ContainsByPredicate( [](const FString& CurServerActor) { return CurServerActor == TEXT("/Script/NetcodeUnitTest.NUTActor"); });
202   Если (!bNUTActorPresent)
204     Вызывает UE_LOGF(LogUnitTest, Log, "NUTActor not present in RuntimeServerActors - adding this")
206     Вызывает GEngine->RuntimeServerActors.Add(TEXT("/Script/NetcodeUnitTest.NUTActor"))
211 Вызывает FWorldDelegates::OnPreWorldInitialization.Remove(OnWorldCreatedDelegateHandle)
```

<a id="sym-535859"></a>

## FNetcodeUnitTest::OnWorldCreated::__anone1bd07660102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 198 · function

```
FNetcodeUnitTest::OnWorldCreated::__anone1bd07660102(const FString& CurServerActor)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — []
199 Возвращает CurServerActor == TEXT("/Script/NetcodeUnitTest.NUTActor")
```

<a id="sym-535860"></a>

## FNetcodeUnitTest::DumpRPC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 215 · function

```
void FNetcodeUnitTest::DumpRPC(AActor * Actor,UFunction * Function,void * Parameters,bool & bBlockRPC)
```

AST · строки 215–237

```
217 Объявляет — TArray<FString>& DumpRPCMatches = UNUTGlobals::Get().DumpRPCMatches;
218 Объявляет — FString FuncName = Function->GetName();
220 Объявляет — bool bContainsMatch = DumpRPCMatches.Num() == 0 || DumpRPCMatches.ContainsByPredicate( [&FuncName](FString& CurEntry) { return FuncName.Contains(CurEntry); });
226 Если (bContainsMatch)
228   Объявляет — FString FuncParms = NUTUtilRefl::FunctionParmsToString(Function, Parameters);
230   Вызывает UE_LOGF(LogUnitTest, Log, "Received RPC '%ls' for actor '%ls'", *FuncName, *Actor->GetFullName())
232   Если (FuncParms.Len() > 0)
234     Вызывает UE_LOGF(LogUnitTest, Log, "     '%ls' parameters: %ls", *FuncName, *FuncParms)
```

<a id="sym-535861"></a>

## FNetcodeUnitTest::DumpRPC::__anone1bd07660202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 222 · function

```
FNetcodeUnitTest::DumpRPC::__anone1bd07660202(FString& CurEntry)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [&FuncName]
223 Возвращает FuncName.Contains(CurEntry)
```

<a id="sym-535862"></a>

## IMPLEMENT_MODULE

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 248 · prototype

```
IMPLEMENT_MODULE(FNetcodeUnitTest,NetcodeUnitTest)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-535863"></a>

## FNUTModuleInterface::StartupModule

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 254 · function

```
void FNUTModuleInterface::StartupModule()
```

AST · строки 254–266

```
256 Вызывает check(ModuleName != nullptr)
259 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("NetcodeUnitTest"))
262 Объявляет — UNUTGlobals& NUTGlobals = UNUTGlobals::Get();
264 Вызывает NUTGlobals.UnitTestModules.AddUnique(ModuleName)
265 Вызывает NUTGlobals.UnloadedModules.Remove(ModuleName)
```

<a id="sym-535864"></a>

## FNUTModuleInterface::ShutdownModule

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/NetcodeUnitTest.cpp, строка 268 · function

```
void FNUTModuleInterface::ShutdownModule()
```

AST · строки 268–279

```
270 Если (UObjectInitialized())
272   Объявляет — UNUTGlobals& NUTGlobals = UNUTGlobals::Get();
274   Если (NUTGlobals.IsValidLowLevel())
276     Вызывает NUTGlobals.UnloadedModules.AddUnique(ModuleName)
```

<a id="sym-535865"></a>

## UProcessUnitTest::UProcessUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 21 · function

```
UProcessUnitTest::UProcessUnitTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–28

```
22 Инициализирует — : Super(ObjectInitializer) , ActiveProcesses() , LastBlockingProcessCheck(0) , OnSuspendStateChange() , ProcessLogWatches()
27 Пустое тело функции.
```

<a id="sym-535866"></a>

## UProcessUnitTest::NotifyProcessLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 30 · function

```
void UProcessUnitTest::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

AST · строки 30–40

```
32 Цикл — for (int32 i=0; i<ProcessLogWatches.Num(); i++)
34   Если (ProcessLogWatches[i].Execute(InProcess, InLogLines))
36     Вызывает ProcessLogWatches.RemoveAt(i)
37     Операция — i--
```

<a id="sym-535867"></a>

## UProcessUnitTest::NotifyProcessSuspendState

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 42 · function

```
void UProcessUnitTest::NotifyProcessSuspendState(TWeakPtr<FUnitTestProcess> InProcess,ESuspendState InSuspendState)
```

AST · строки 42–48

```
44 Если (InProcess.IsValid())
46   Записывает в InProcess.Pin()->SuspendState значение InSuspendState
```

<a id="sym-535868"></a>

## UProcessUnitTest::CleanupUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 51 · function

```
void UProcessUnitTest::CleanupUnitTest(EUnitTestResetStage ResetStage)
```

AST · строки 51–73

```
53 Если (ResetStage <= EUnitTestResetStage::FullReset)
55   Цикл — for (int32 i=ActiveProcesses.Num()-1; i>=0; i--)
57     Если (ActiveProcesses[i].IsValid())
59       Вызывает ShutdownUnitTestProcess(ActiveProcesses[i])
64 Если (ResetStage != EUnitTestResetStage::None)
66   Если (ResetStage <= EUnitTestResetStage::FullReset)
68     Вызывает ProcessLogWatches.Empty()
72 Вызывает Super::CleanupUnitTest(ResetStage)
```

<a id="sym-535869"></a>

## UProcessUnitTest::StartUnitTestProcess

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 75 · function

```
TWeakPtr<FUnitTestProcess> UProcessUnitTest::StartUnitTestProcess(FString Path,FString InCommandline,bool bMinimized)
```

AST · строки 75–99

```
77 Объявляет — TSharedPtr<FUnitTestProcess> ReturnVal = MakeShareable(new FUnitTestProcess());
79 Вызывает verify(FPlatformProcess::CreatePipe(ReturnVal->ReadPipe, ReturnVal->WritePipe))
81 Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Starting process '%s' with parameters: %s"), *Path, *InCommandline)
83 Записывает в ReturnVal->ProcessHandle значение FPlatformProcess::CreateProc(*Path, *InCommandline, true, bMinimized, false, &ReturnVal->ProcessID, 0, NULL, ReturnVal->WritePipe)
86 Если (ReturnVal->ProcessHandle.IsValid())
88   Записывает в ReturnVal->ProcessTag значение FString::Printf(TEXT("Process_%i"), ReturnVal->ProcessID)
89   Записывает в ReturnVal->LogPrefix значение FString::Printf(TEXT("[PROC%i]"), ReturnVal->ProcessID)
91   Вызывает ActiveProcesses.Add(ReturnVal)
93 Иначе
95   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Failed to start process: %s (%s)"), *Path, *InCommandline)
98 Возвращает ReturnVal
```

<a id="sym-535870"></a>

## UProcessUnitTest::StartUEUnitTestProcess

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 101 · function

```
TWeakPtr<FUnitTestProcess> UProcessUnitTest::StartUEUnitTestProcess(FString InCommandline,bool bMinimized,EBuildTargetType Type)
```

AST с фрагментами · строки 101–136

```
104 Объявляет — TWeakPtr<FUnitTestProcess> ReturnVal = nullptr;
105 Объявляет — FString TargetExecutable = FApp::GetName();
107 Ветка препроцессора — #if UE_BUILD_DEVELOPMENT && !WITH_EDITOR
109   Если (Type == EBuildTargetType::Server)
111     Записывает в TargetExecutable значение TargetExecutable.Replace(TEXT("Game"), TEXT("Server"))
113     Вызывает UNIT_LOG(, TEXT("Targeting server process '%s'. If this fails, make sure you compiled Development Server and cooked it in UnrealFrontend."), *TargetExecutable)
117   Объявляет — FString GamePath = FPaths::Combine(FPlatformMisc::ProjectDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory(), TargetExecutable);
118   Ветка препроцессора — #else
119     Объявляет — FString GamePath = FPlatformProcess::GenerateApplicationPath(TargetExecutable, FApp::GetBuildConfiguration());
122 Записывает в ReturnVal значение StartUnitTestProcess(GamePath, InCommandline, bMinimized)
124 Если (ReturnVal.IsValid())
126   Объявляет — auto CurHandle = ReturnVal.Pin();
128   Если (CurHandle->ProcessHandle.IsValid())
130     Записывает в CurHandle->ProcessTag значение FString::Printf(TEXT("UE_%i"), CurHandle->ProcessID)
131     Записывает в CurHandle->LogPrefix значение FString::Printf(TEXT("[UE%i]"), CurHandle->ProcessID)
135 Возвращает ReturnVal
```

<a id="sym-535871"></a>

## UProcessUnitTest::ShutdownUnitTestProcess

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 138 · function

```
void UProcessUnitTest::ShutdownUnitTestProcess(TSharedPtr<FUnitTestProcess> InHandle)
```

AST · строки 138–166

```
140 Если (InHandle->ProcessHandle.IsValid())
142   Объявляет — FString LogMsg = FString::Printf(TEXT("Shutting down process '%s'."), *InHandle->ProcessTag);
144   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
145   Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
150   Вызывает FPlatformProcess::TerminateProc(InHandle->ProcessHandle)
152   Вызывает FPlatformProcess::CloseProc(InHandle->ProcessHandle)
155 Вызывает FPlatformProcess::ClosePipe(InHandle->ReadPipe, InHandle->WritePipe)
156 Записывает в InHandle->ReadPipe значение NULL
157 Записывает в InHandle->WritePipe значение NULL
159 Вызывает ActiveProcesses.Remove(InHandle)
162 Если (InHandle->ErrorLogStage != EErrorLogStage::ELS_NoError && InHandle->ErrorText.Num() > 0)
164   Вызывает PrintUnitTestProcessErrors(InHandle)
```

<a id="sym-535872"></a>

## UProcessUnitTest::PrintUnitTestProcessErrors

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 168 · function

```
void UProcessUnitTest::PrintUnitTestProcessErrors(TSharedPtr<FUnitTestProcess> InHandle)
```

AST · строки 168–217

```
170 Объявляет — FString LogMsg = FString::Printf(TEXT("Detected a crash in process '%s':"), *InHandle->ProcessTag);
172 Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
173 Вызывает UNIT_STATUS_LOG(ELogType::StatusImportant, TEXT("%s (click 'Advanced Summary' for more detail)"), *LogMsg)
176 Объявляет — uint32 CallstackCount = 0;
178 Перебор — for (auto CurErrorLine : InHandle->ErrorText)
180   Объявляет — ELogType CurLogType = ELogType::None;
182   Если (CurErrorLine.Stage == EErrorLogStage::ELS_ErrorStart)
184     Записывает в CurLogType значение ELogType::StatusAdvanced
186   Иначе
186     Если (CurErrorLine.Stage == EErrorLogStage::ELS_ErrorDesc)
188       Записывает в CurLogType значение ELogType::StatusImportant | ELogType::StatusAdvanced | ELogType::StyleBold
190     Иначе
190       Если (CurErrorLine.Stage == EErrorLogStage::ELS_ErrorCallstack)
192         Записывает в CurLogType значение ELogType::StatusAdvanced
195         Если (CallstackCount < 5)
197           Обновляет CurLogType операцией |= с ELogType::StatusImportant
200         Операция — CallstackCount++
202       Иначе
202         Если (CurErrorLine.Stage == EErrorLogStage::ELS_ErrorExit)
204           Переходит к следующей итерации — continue;
206         Иначе
209           Вызывает UNIT_ASSERT(false)
213   Вызывает UNIT_LOG(CurLogType | ELogType::StatusImportant, TEXT("%s"), *CurErrorLine.Line)
215   Вызывает UNIT_STATUS_LOG(CurLogType, TEXT("%s"), *CurErrorLine.Line)
```

<a id="sym-535873"></a>

## UProcessUnitTest::UpdateProcessStats

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 219 · function

```
void UProcessUnitTest::UpdateProcessStats()
```

AST · строки 219–265

```
221 Объявляет — SIZE_T TotalProcessMemoryUsage = 0;
223 Перебор — for (auto CurHandle : ActiveProcesses)
226   Если (CurHandle.IsValid() && CurHandle->ProcessID != 0)
228     Объявляет — SIZE_T ProcessMemUsage = 0;
230     Если (FPlatformProcess::GetApplicationMemoryUsage(CurHandle->ProcessID, &ProcessMemUsage) && ProcessMemUsage != 0)
232       Обновляет TotalProcessMemoryUsage операцией += с ProcessMemUsage
237 Если (TotalProcessMemoryUsage > 0)
239   Записывает в CurrentMemoryUsage значение TotalProcessMemoryUsage
241   Объявляет — float RunningTime = (float)(FPlatformTime::Seconds() - StartTime);
244   Если (CurrentMemoryUsage > PeakMemoryUsage)
246     Если (PeakMemoryUsage == 0)
248       Записывает в bFirstTimeStats значение true
251     Записывает в PeakMemoryUsage значение CurrentMemoryUsage
254     Записывает в TimeToPeakMem значение RunningTime
256     Вызывает SaveConfig()
259   Иначе
259     Если (RunningTime < TimeToPeakMem && (CurrentMemoryUsage * 100) >= (PeakMemoryUsage * 90))
261       Записывает в TimeToPeakMem значение RunningTime
262       Вызывает SaveConfig()
```

<a id="sym-535874"></a>

## UProcessUnitTest::CheckOutputForError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 267 · function

```
void UProcessUnitTest::CheckOutputForError(TSharedPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLines)
```

AST · строки 267–344

```
270 Если (InProcess->ProcessTag.StartsWith(TEXT("UE_")))
273   Объявляет — static const TArray<FString> ErrorStartLogs = TArrayBuilder<FString>() .Add(FString(TEXT("Windows GetLastError: "))) .Add(FString(TEXT("=== Critical error: ===")));
278   Перебор — for (FString CurLine : InLines)
281     Объявляет — const auto CheckForErrorLog = [&CurLine](const FString& ErrorLine) { return CurLine.Contains(ErrorLine); };
288     Если (InProcess->ErrorLogStage == EErrorLogStage::ELS_NoError)
290       Если (ErrorStartLogs.ContainsByPredicate(CheckForErrorLog))
292         Записывает в InProcess->ErrorLogStage значение EErrorLogStage::ELS_ErrorStart
296         Вызывает ResetTimeout(TEXT("Detected crash."), true, 120)
301     Если (InProcess->ErrorLogStage != EErrorLogStage::ELS_NoError)
306       Объявляет — const FRegexPattern CallstackPattern(TEXT("\\s[\\(|\\{]0x[0-9,a-f]+[\\)|\\}] \\+ [0-9]+ bytes"));
310       Объявляет — const FRegexPattern AltCallstackPattern(TEXT("^[a-z,A-Z,0-9,\\-,_]+\\.[exe|dll]"));
314       Если (InProcess->ErrorLogStage == EErrorLogStage::ELS_ErrorStart && !ErrorStartLogs.ContainsByPredicate(CheckForErrorLog))
317         Записывает в InProcess->ErrorLogStage значение EErrorLogStage::ELS_ErrorDesc
321       Если (InProcess->ErrorLogStage == EErrorLogStage::ELS_ErrorDesc || InProcess->ErrorLogStage == EErrorLogStage::ELS_ErrorCallstack)
324         Объявляет — FRegexMatcher CallstackMatcher(CallstackPattern, CurLine);
325         Объявляет — FRegexMatcher AltCallstackMatcher(AltCallstackPattern, CurLine);
327         Если (CallstackMatcher.FindNext() || AltCallstackMatcher.FindNext())
329           Записывает в InProcess->ErrorLogStage значение EErrorLogStage::ELS_ErrorCallstack
331         Иначе
331           Если (InProcess->ErrorLogStage == EErrorLogStage::ELS_ErrorCallstack)
333             Записывает в InProcess->ErrorLogStage значение EErrorLogStage::ELS_ErrorExit
340       Вызывает InProcess->ErrorText.Add(FErrorLog(InProcess->ErrorLogStage, CurLine))
```

<a id="sym-535875"></a>

## UProcessUnitTest::CheckOutputForError::__anoneb7bc1830102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 283 · function

```
UProcessUnitTest::CheckOutputForError::__anoneb7bc1830102(const FString& ErrorLine)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [&CurLine]
284 Возвращает CurLine.Contains(ErrorLine)
```

<a id="sym-535876"></a>

## UProcessUnitTest::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 346 · function

```
void UProcessUnitTest::UnitTick(float DeltaTime)
```

AST · строки 346–363

```
348 Вызывает Super::UnitTick(DeltaTime)
351 Если ((FPlatformTime::Seconds() - LastBlockingProcessCheck) > 5.0 && IsBlockingProcessPresent(true))
353   Вызывает ResetTimeout(TEXT("Blocking Child Process"), true, 60)
355   Записывает в LastBlockingProcessCheck значение FPlatformTime::Seconds()
359 Вызывает PollProcessOutput()
362 Вызывает UpdateProcessStats()
```

<a id="sym-535877"></a>

## UProcessUnitTest::PostUnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 365 · function

```
void UProcessUnitTest::PostUnitTick(float DeltaTime)
```

AST · строки 365–403

```
367 Вызывает Super::PostUnitTick(DeltaTime)
369 Объявляет — TArray<TSharedPtr<FUnitTestProcess>> HandlesPendingShutdown;
371 Перебор — for (auto CurHandle : ActiveProcesses)
373   Если (CurHandle.IsValid() && !FPlatformProcess::IsProcRunning(CurHandle->ProcessHandle))
375     Объявляет — FString LogMsg = FString::Printf(TEXT("Process '%s' has finished."), *CurHandle->ProcessTag);
377     Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *LogMsg)
378     Вызывает UNIT_STATUS_LOG(ELogType::StatusVerbose, TEXT("%s"), *LogMsg)
380     Вызывает HandlesPendingShutdown.Add(CurHandle)
384 Перебор — for (auto CurProcHandle : HandlesPendingShutdown)
386   Вызывает NotifyProcessFinished(CurProcHandle)
391 Если (HandlesPendingShutdown.Num() > 0)
393   Перебор — for (auto CurHandle : HandlesPendingShutdown)
395     Если (CurHandle.IsValid())
397       Вызывает ShutdownUnitTestProcess(CurHandle)
401   Вызывает HandlesPendingShutdown.Empty()
```

<a id="sym-535878"></a>

## UProcessUnitTest::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 405 · function

```
bool UProcessUnitTest::IsTickable() const
```

AST · строки 405–412

```
407 Объявляет — bool bReturnVal = Super::IsTickable();
409 Записывает в bReturnVal значение bReturnVal || ActiveProcesses.Num() > 0
411 Возвращает bReturnVal
```

<a id="sym-535879"></a>

## UProcessUnitTest::PollProcessOutput

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 415 · function

```
void UProcessUnitTest::PollProcessOutput()
```

AST · строки 415–650

```
417 Объявляет — static bool bCheckedForceLogFlush = false;
418 Объявляет — static bool bForceLogFlush = false;
420 Если (!bCheckedForceLogFlush)
422   Записывает в bForceLogFlush значение FParse::Param(FCommandLine::Get(), TEXT("ForceLogFlush"))
424   Записывает в bCheckedForceLogFlush значение true
427 Объявляет — TMap<TSharedPtr<FUnitTestProcess>, FString> PendingLogDumps;
428 Объявляет — TMap<TSharedPtr<FUnitTestProcess>, FString> CompleteLogDumps;
430 Перебор — for (TSharedPtr<FUnitTestProcess> CurHandle : ActiveProcesses)
432   Вызывает PendingLogDumps.Add(CurHandle)
435 Цикл с условием — while (PendingLogDumps.Num() > 0)
438   Цикл — for (TMap<TSharedPtr<FUnitTestProcess>, FString>::TIterator It=PendingLogDumps.CreateIterator(); It; ++It)
440     Объявляет — TSharedPtr<FUnitTestProcess> CurHandle = It.Key();
441     Объявляет — FString& CurValue = It.Value();
443     Если (CurHandle.IsValid())
445       Объявляет — bool bProcessedPipeRead = false;
448       Цикл с условием — while (true)
450         Объявляет — FString CurStdOut = FPlatformProcess::ReadPipe(CurHandle->ReadPipe);
452         Если (CurStdOut.Len() > 0)
454           Обновляет CurValue операцией += с CurStdOut
455           Записывает в bProcessedPipeRead значение true
457         Иначе
459           Выходит из ближайшего цикла или switch — break;
466       Если (!bProcessedPipeRead || CurValue.Len() < 2048)
468         Если (CurValue.Len() > 0)
470           Вызывает CompleteLogDumps.Add(CurHandle, CurValue)
473         Вызывает It.RemoveCurrent()
478   Объявляет — double PostPipeTime = FPlatformTime::Seconds();
481   Цикл — for (TMap<TSharedPtr<FUnitTestProcess>, FString>::TConstIterator It=CompleteLogDumps.CreateConstIterator(); It; ++It)
483     Объявляет — TSharedPtr<FUnitTestProcess> CurHandle = It.Key();
484     Объявляет — const FString& CurValue = It.Value();
486     Если (CurHandle.IsValid() && CurValue.Len() > 0)
488       Объявляет — bool bStripErrorLogs = CurHandle->bStripErrorLogs;
491       Объявляет — bool bPartialRead = !CurValue.StartsWith(FString(LINE_TERMINATOR));
492       Объявляет — FString PartialLog = FString::Printf(TEXT("--MISSING ENDLINE - PARTIAL PIPE READ (First 32 chars: %s)--"), *CurValue.Left(32));
498       Ветка препроцессора — #if 1
499         Записывает в bPartialRead значение !CurValue.EndsWith(FString(LINE_TERMINATOR))
503       Объявляет — TArray<FString> LogLines;
506       Вызывает CurValue.ParseIntoArray(LogLines, LINE_TERMINATOR, true)
510       Объявляет — ELogTimes::Type bPreviousPrintLogTimes = GPrintLogTimes;
511       Записывает в GPrintLogTimes значение ELogTimes::None
513       Вызывает SET_WARN_COLOR(CurHandle->MainLogColor)
516       Операция — UNIT_EVENT_CLEAR
519       Объявляет — bool bOldPrintLogCategory = GPrintLogCategory;
520       Записывает в GPrintLogCategory значение false
522       Если (bPartialRead)
524         Вызывает UE_LOGF(NetCodeTestNone, Log, "%ls", *PartialLog)
527       Цикл — for (int LineIdx=0; LineIdx<LogLines.Num(); LineIdx++)
529         Объявляет — FString& CurLine = LogLines[LineIdx];
531         Если (bStripErrorLogs)
533           Объявляет — static const TArray<FString> ErrorStrs = TArrayBuilder<FString>() .Add(TEXT("Error: ")) .Add(TEXT("begin: stack for UAT"));
538           Перебор — for (const FString& CurError : ErrorStrs)
540             Если (CurLine.Contains(CurError))
542               Записывает в CurLine значение CurLine.Replace(*CurError, TEXT(""))
547         Вызывает UE_LOGF(NetCodeTestNone, Log, "%ls%ls", *CurHandle->LogPrefix, *CurLine)
550       Записывает в GPrintLogCategory значение bOldPrintLogCategory
553       Если (UnitLog.IsValid())
555         Если (bPartialRead)
557           Вызывает UnitLog->Serialize(*PartialLog, ELogVerbosity::Log, NAME_None)
560         Цикл — for (int LineIdx=0; LineIdx<LogLines.Num(); LineIdx++)
562           Вызывает NUTUtil::SpecialLog(UnitLog.Get(), *CurHandle->LogPrefix, *(LogLines[LineIdx]), ELogVerbosity::Log, NAME_None)
567       Операция — UNIT_EVENT_RESTORE
569       Вызывает CLEAR_WARN_COLOR()
571       Записывает в GPrintLogTimes значение bPreviousPrintLogTimes
575       Если (LogWindow.IsValid())
577         Объявляет — TSharedPtr<SLogWidget>& LogWidget = LogWindow->LogWidget;
579         Если (LogWidget.IsValid())
581           Если (bPartialRead)
583             Вызывает LogWidget->AddLine(CurHandle->BaseLogType, MakeShareable(new FString(PartialLog)), CurHandle->SlateLogColor)
587           Цикл — for (int LineIdx=0; LineIdx<LogLines.Num(); LineIdx++)
589             Объявляет — FString LogLine = CurHandle->LogPrefix + LogLines[LineIdx];
591             Вызывает LogWidget->AddLine(CurHandle->BaseLogType, MakeShareable(new FString(LogLine)), CurHandle->SlateLogColor)
598       Если (VerificationState == EUnitTestVerification::Unverified)
600         Вызывает NotifyProcessLog(CurHandle, LogLines)
605       Вызывает CheckOutputForError(CurHandle, LogLines)
609   Вызывает CompleteLogDumps.Empty()
613   Если (PendingLogDumps.Num() > 0)
616     Объявляет — static double LastPipeCounterReset = 0.0;
617     Объявляет — static double PipeCounter = 0;
618     Объявляет — const double PipeDelay = 0.1;
619     Объявляет — const double MaxPipeDelay = 5.0;
621     Объявляет — double CurTime = FPlatformTime::Seconds();
623     Если ((CurTime - LastPipeCounterReset) - 60.0 >= 0)
625       Записывает в LastPipeCounterReset значение CurTime
626       Записывает в PipeCounter значение 0.0
630     Объявляет — double CurPipeDelay = PipeDelay - (CurTime - PostPipeTime);
632     Если ((float)CurPipeDelay > 0.f)
634       Если (MaxPipeDelay - PipeCounter > 0.0)
636         Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(CurPipeDelay))
638         Обновляет PipeCounter операцией += с CurPipeDelay
641       Иначе
641         Если (!bForceLogFlush)
645           Вызывает FPlatformProcess::SleepNoStats(0.0f)
```

<a id="sym-535880"></a>

## UProcessUnitTest::IsBlockingProcessPresent

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 652 · function

```
bool UProcessUnitTest::IsBlockingProcessPresent(bool bLogIfFound)
```

AST · строки 652–749

```
654 Объявляет — bool bReturnVal = false;
655 Объявляет — const TArray<FString>* BlockingProcesses = NULL;
657 Вызывает UnitEnv->GetProgressBlockingProcesses(BlockingProcesses)
661 Объявляет — TMap<uint32, uint32> ProcMap;
664 Объявляет — FPlatformProcess::FProcEnumerator ProcIt;
666 Цикл с условием — while (ProcIt.MoveNext())
668   Объявляет — auto CurProc = ProcIt.GetCurrent();
669   Вызывает ProcMap.Add(CurProc.GetPID(), CurProc.GetParentPID())
674 Объявляет — TArray<uint32> ChildProcs;
675 Вызывает ChildProcs.Add(FPlatformProcess::GetCurrentProcessId())
677 Цикл — for (int32 i=0; i<ChildProcs.Num(); i++)
679   Объявляет — uint32 SearchParentId = ChildProcs[i];
681   Цикл — for (TMap<uint32, uint32>::TConstIterator It(ProcMap); It; ++It)
683     Если (It.Value() == SearchParentId)
685       Вызывает ChildProcs.AddUnique(It.Key())
692 Объявляет — TArray<FString> BlockingProcNames;
695 Объявляет — FPlatformProcess::FProcEnumerator ProcIt;
697 Цикл с условием — while (ProcIt.MoveNext())
699   Объявляет — auto CurProc = ProcIt.GetCurrent();
701   Если (ChildProcs.Contains(CurProc.GetPID()))
703     Объявляет — FString CurProcName = CurProc.GetName();
704     Объявляет — int32 Delim = CurProcName.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
706     Если (Delim != INDEX_NONE)
708       Записывает в CurProcName значение CurProcName.Left(Delim)
711     Если (BlockingProcesses->Contains(CurProcName))
713       Записывает в bReturnVal значение true
714       Вызывает BlockingProcNames.AddUnique(CurProcName)
720 Если (bLogIfFound && bReturnVal)
722   Объявляет — FString ProcString;
724   Перебор — for (auto CurProc : BlockingProcNames)
726     Если (ProcString.Len() != 0)
728       Обновляет ProcString операцией += с TEXT(", ")
731     Обновляет ProcString операцией += с CurProc
734   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Detected blocking child process '%s'."), *ProcString)
738   Если (BlockingProcNames.Contains(TEXT("ShaderCompileWorker")))
740     Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Recommend generating shaders separately before running unit tests, to avoid bugs and unit test failure."))
743     Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("One way to do this (takes a long time), is through: UnrealEditor-Cmd YourGame -run=DerivedDataCache -fill"))
748 Возвращает bReturnVal
```

<a id="sym-535881"></a>

## UProcessUnitTest::FinishDestroy

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 751 · function

```
void UProcessUnitTest::FinishDestroy()
```

AST · строки 751–763

```
753 Вызывает Super::FinishDestroy()
756 Цикл — for (int32 i=ActiveProcesses.Num()-1; i>=0; i--)
758   Если (ActiveProcesses[i].IsValid())
760     Вызывает ShutdownUnitTestProcess(ActiveProcesses[i])
```

<a id="sym-535882"></a>

## UProcessUnitTest::ShutdownAfterError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/ProcessUnitTest.cpp, строка 765 · function

```
void UProcessUnitTest::ShutdownAfterError()
```

AST · строки 765–777

```
767 Вызывает Super::ShutdownAfterError()
770 Цикл — for (int32 i=ActiveProcesses.Num()-1; i>=0; i--)
772   Если (ActiveProcesses[i].IsValid())
774     Вызывает ShutdownUnitTestProcess(ActiveProcesses[i])
```

<a id="sym-535883"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Tests/AllUnitTestsTest.cpp, строка 22 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND(FNUTWaitForUnitTests)
```

[Одноимённые определения макроса](macros.md#macro-415)

<a id="sym-535884"></a>

## FNUTWaitForUnitTests::Update

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Tests/AllUnitTestsTest.cpp, строка 24 · function

```
bool FNUTWaitForUnitTests::Update()
```

AST · строки 24–27

```
26 Возвращает GUnitTestManager == NULL || !GUnitTestManager->IsRunningUnitTests()
```

<a id="sym-535885"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Tests/AllUnitTestsTest.cpp, строка 35 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FAutomationConsoleCommand,FString,Command)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
FAutomationConsoleCommand

@todo #JohnBRefactor: AutomationTestCommon.h already implements this, but is private
```

<a id="sym-535886"></a>

## FAutomationConsoleCommand::Update

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Tests/AllUnitTestsTest.cpp, строка 37 · function

```
bool FAutomationConsoleCommand::Update()
```

AST · строки 37–45

```
39 Если (GEngine != NULL)
41   Вызывает GEngine->Exec(NULL, *Command)
44 Возвращает true
```

<a id="sym-535887"></a>

## FAllUnitTestsTest::GetTests

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Tests/AllUnitTestsTest.cpp, строка 54 · function

```
void FAllUnitTestsTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 54–85

```
57 Вызывает OutBeautifiedNames.Add(TEXT("All Unit Tests (fast)"))
58 Вызывает OutTestCommands.Add(TEXT("all"))
62 Объявляет — TArray<UUnitTest*> UnitTestClassDefaults;
64 Вызывает NUTUtil::GetUnitTestClassDefList(UnitTestClassDefaults)
67 Вызывает NUTUtil::SortUnitTestClassDefList(UnitTestClassDefaults)
70 Перебор — for (auto CurDef : UnitTestClassDefaults)
72   Объявляет — FString CurType = CurDef->GetUnitTestType();
74   Если (!CurType.IsEmpty())
76     Вызывает OutBeautifiedNames.Add(FString::Printf(TEXT("%s.%s"), *CurType, *CurDef->GetUnitTestName()))
78   Иначе
80     Вызывает OutBeautifiedNames.Add(CurDef->GetUnitTestName())
83   Вызывает OutTestCommands.Add(CurDef->GetUnitTestName())
```

<a id="sym-535888"></a>

## FAllUnitTestsTest::RunTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/Tests/AllUnitTestsTest.cpp, строка 87 · function

```
bool FAllUnitTestsTest::RunTest(const FString & Parameters)
```

AST · строки 87–93

```
89 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAutomationConsoleCommand(FString::Printf(TEXT("UnitTest %s"), *Parameters)))
90 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FNUTWaitForUnitTests())
92 Возвращает true
```

<a id="sym-535889"></a>

## FLogWidgetCommands::RegisterCommands

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/LogWidgetCommands.cpp, строка 7 · function

```
void FLogWidgetCommands::RegisterCommands()
```

AST · строки 7–14

```
9 Вызывает UI_COMMAND(CopyLogLines, "Copy", "Copies the selected log lines to the clipboard", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
12 Вызывает UI_COMMAND(FindLogText, "Find", "Find text within the current log window tab", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
```

<a id="sym-535890"></a>

## FLogWindowManager::~FLogWindowManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/LogWindowManager.cpp, строка 16 · function

```
FLogWindowManager::~FLogWindowManager()
```

AST · строки 16–36

```
19 Цикл — for (int i=0; i<GridSpaces.Num(); i++)
21   Объявляет — FLogGridEntry* CurEntry = &GridSpaces[i];
23   Если (CurEntry->LogWindow.IsValid())
25     Вызывает CurEntry->LogWindow->MultiOnWindowClosed.Remove(OnWindowClosedDelegateHandles.FindRef(CurEntry->LogWindow.Get()))
29 Цикл — for (int i=0; i<OverflowWindows.Num(); i++)
31   Если (OverflowWindows[i].IsValid())
33     Вызывает OverflowWindows[i]->MultiOnWindowClosed.Remove(OnWindowClosedDelegateHandles.FindRef(OverflowWindows[i].Get()))
```

<a id="sym-535891"></a>

## FLogWindowManager::Initialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/LogWindowManager.cpp, строка 38 · function

```
void FLogWindowManager::Initialize(int InLogWidth,int InLogHeight)
```

AST · строки 38–87

```
40 Если (!bInitialized)
42   Записывает в bInitialized значение true
43   Записывает в LogWidth значение InLogWidth
44   Записывает в LogHeight значение InLogHeight
46   Объявляет — FDisplayMetrics DispMetrics;
47   Вызывает FSlateApplication::Get().GetDisplayMetrics(DispMetrics)
51   Объявляет — FPlatformRect WorkAreaRect = DispMetrics.PrimaryDisplayWorkAreaRect;
54   Объявляет — int HorizontalCount = FMath::FloorToInt(static_cast<float>((WorkAreaRect.Right - WorkAreaRect.Left) / LogWidth));
55   Объявляет — int VerticalCount = FMath::FloorToInt(static_cast<float>((WorkAreaRect.Bottom - WorkAreaRect.Top) / LogHeight));
58   Цикл — for (int VIdx = 0; VIdx<VerticalCount; VIdx++)
60     Цикл — for (int HIdx = 0; HIdx<HorizontalCount; HIdx++)
62       Объявляет — FLogGridEntry CurEntry;
65       Объявляет — int VerticalOffset = LogHeight * VIdx;
66       Объявляет — int HorizontalOffset = LogWidth * HIdx;
68       Записывает в CurEntry.Top значение static_cast<float>(WorkAreaRect.Top + VerticalOffset)
69       Записывает в CurEntry.Bottom значение static_cast<float>(WorkAreaRect.Top + VerticalOffset + LogHeight)
70       Записывает в CurEntry.Left значение static_cast<float>(WorkAreaRect.Left + HorizontalOffset)
71       Записывает в CurEntry.Right значение static_cast<float>(WorkAreaRect.Left + HorizontalOffset + LogWidth)
73       Вызывает GridSpaces.Add(CurEntry)
79   Ветка препроцессора — #if 0
80     Цикл — for (int i = 0; i<GridSpaces.Num(); i++)
82       Вызывает UE_LOGF(LogUnitTest, Log, "Grid entry '%i': Top: %f, Bottom: %f, Left: %f, Right: %f", i, GridSpaces[i].Top, GridSpaces[i].Bottom, GridSpaces[i].Left, GridSpaces[i].Right)
```

<a id="sym-535892"></a>

## FLogWindowManager::CreateLogWindow

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/LogWindowManager.cpp, строка 89 · function

```
TSharedPtr<SLogWindow> FLogWindowManager::CreateLogWindow(FString Title,ELogType ExpectedFilters,bool bStatusWindow)
```

AST · строки 89–149

```
91 Объявляет — TSharedPtr<SLogWindow> ReturnVal = nullptr;
94 Объявляет — int FreeGridPos = FindFreeGridPos();
95 Объявляет — bool bMinimizeWindow = false;
99 Если (FreeGridPos != INDEX_NONE)
101   Записывает в LastLogWindowPos значение FreeGridPos
102   Объявляет — FLogGridEntry& CurEntry = GridSpaces[FreeGridPos];
104   Записывает в ReturnVal значение SNew(SLogWindow, Title, CurEntry.Left, CurEntry.Top, static_cast<float>(LogWidth), static_cast<float>(LogHeight)) .bStatusWindow(bStatusWindow) .ExpectedFilters(ExpectedFilters)
109   Записывает в CurEntry.LogWindow значение ReturnVal
112 Иначе
114   Вызывает UNIT_ASSERT(GridSpaces.Num() > 0)
117   Объявляет — FLogGridEntry& OverflowLoc = GridSpaces[0];
119   Записывает в ReturnVal значение SNew(SLogWindow, Title, OverflowLoc.Left, OverflowLoc.Top, static_cast<float>(LogWidth), static_cast<float>(LogHeight)) .bStatusWindow(bStatusWindow) .ExpectedFilters(ExpectedFilters)
124   Записывает в bMinimizeWindow значение true
126   Вызывает OverflowWindows.Add(ReturnVal)
130 Если (ReturnVal.IsValid())
132   Вызывает OnWindowClosedDelegateHandles.Add(ReturnVal.Get(), ReturnVal->MultiOnWindowClosed.AddRaw(this, &FLogWindowManager::OnWindowClosed))
135   Вызывает FSlateApplication::Get().AddWindow(ReturnVal.ToSharedRef())
137   Если (bMinimizeWindow)
139     Вызывает ReturnVal->Minimize()
142   Иначе
144     Вызывает ReturnVal->FlashWindow()
148 Возвращает ReturnVal
```

<a id="sym-535893"></a>

## FLogWindowManager::OnWindowClosed

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/LogWindowManager.cpp, строка 151 · function

```
void FLogWindowManager::OnWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

AST · строки 151–216

```
153 Объявляет — TSharedPtr<SLogWindow> ClosedPtr = StaticCastSharedRef<SLogWindow>(ClosedWindow);
155 Если (ClosedPtr.IsValid())
158   Объявляет — int FreeGridPos = INDEX_NONE;
160   Цикл — for (int i=0; i<GridSpaces.Num(); i++)
162     Если (GridSpaces[i].LogWindow == ClosedPtr)
164       Записывает в FreeGridPos значение i
165       Записывает в GridSpaces[i].LogWindow значение nullptr
167       Выходит из ближайшего цикла или switch — break;
172   Вызывает OverflowWindows.Remove(ClosedPtr)
176   Если (FreeGridPos != INDEX_NONE && OverflowWindows.Num() > 0)
181     Объявляет — int OverflowIdx = INDEX_NONE;
183     Цикл — for (int i=0; i<OverflowWindows.Num(); i++)
185       Если (!OverflowWindows[i]->bHasMoved)
187         Записывает в OverflowIdx значение i
188         Выходит из ближайшего цикла или switch — break;
194     Если (OverflowIdx != INDEX_NONE)
196       Объявляет — FLogGridEntry& CurEntry = GridSpaces[FreeGridPos];
198       Записывает в CurEntry.LogWindow значение OverflowWindows[OverflowIdx]
199       Вызывает OverflowWindows.RemoveAt(OverflowIdx)
201       Вызывает CurEntry.LogWindow->BringToFront()
202       Вызывает CurEntry.LogWindow->MoveWindowTo(FVector2D(CurEntry.Left, CurEntry.Top))
205       Вызывает CurEntry.LogWindow->FlashWindow()
211   Если (GUnitTestManager != nullptr)
213     Вызывает GUnitTestManager->NotifyLogWindowClosed(ClosedWindow)
```

<a id="sym-535894"></a>

## FLogWindowManager::FindFreeGridPos

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/LogWindowManager.cpp, строка 218 · function

```
int FLogWindowManager::FindFreeGridPos()
```

AST · строки 218–240

```
220 Объявляет — int ReturnVal = INDEX_NONE;
222 Цикл — for (int i=0; i<GridSpaces.Num(); i++)
224   Объявляет — int CurIdx = LastLogWindowPos + i + 1;
227   Если (CurIdx >= GridSpaces.Num())
229     Обновляет CurIdx операцией -= с GridSpaces.Num()
232   Если (!GridSpaces[CurIdx].LogWindow.IsValid())
234     Записывает в ReturnVal значение CurIdx
235     Выходит из ближайшего цикла или switch — break;
239 Возвращает ReturnVal
```

<a id="sym-535895"></a>

## SLogChoiceDialog::SLATE_BEGIN_ARGS

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 22 · function

```
SLogChoiceDialog::SLATE_BEGIN_ARGS(SLogChoiceDialog)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-535896"></a>

## SLogChoiceDialog::SLATE_ATTRIBUTE

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 25 · function

```
SLogChoiceDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

Границы Ctags с фрагментами · строки 25–149

```
35 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
36 Вызывает ParentWindow->SetWidgetToFocusOnActivate(SharedThis(this))
37 Записывает в Response значение EAppReturnType::Cancel
39 Объявляет — FSlateFontInfo MessageFont( FCoreStyle::Get().GetFontStyle("StandardDialog.LargeFont"));
40 Записывает в MyMessage значение InArgs._Message
42 Объявляет — TSharedPtr<SUniformGridPanel> ButtonBox;
44 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .MaxHeight(550) .Padding(12.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(STextBlock) .Text(MyMessage) .Font(MessageFont) .WrapTextAt(InArgs._WrapMessageAt) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(12.f, 2.f) [ SAssignNew(ButtonBox, SUniformGridPanel) .SlotPadding(FCoreStyle::Get().GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FCoreStyle::Get().GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FCoreStyle::Get().GetFloat("StandardDialog.MinDesiredSlotHeight")) ] ] ]
83 Объявляет — int32 SlotIndex = 0;
85 Операция — #define ADD_SLOT(Button) \ ButtonBox->AddSlot(SlotIndex++, 0) \ [ \ SNew(SButton) \ .Text(EAppReturnTypeToText(EAppReturnType::Button)) \ .OnClicked(this, &SLogChoiceDialog::HandleButtonClicked, EAppReturnType::Button) \ .ContentPadding(FCoreStyle::Get().GetMargin("StandardDialog.ContentPadding")) \ .HAlign(HAlign_Center) \ ];
95 Выбор ветви — switch (InArgs._MessageType.Get())
97   Ветка EAppMsgType::Ok
98     Вызывает ADD_SLOT(Ok)
101   Ветка EAppMsgType::YesNo
102     Вызывает ADD_SLOT(Yes)
103     Вызывает ADD_SLOT(No)
106   Ветка EAppMsgType::OkCancel
107     Вызывает ADD_SLOT(Ok)
108     Вызывает ADD_SLOT(Cancel)
111   Ветка EAppMsgType::YesNoCancel
112     Вызывает ADD_SLOT(Yes)
113     Вызывает ADD_SLOT(No)
114     Вызывает ADD_SLOT(Cancel)
117   Ветка EAppMsgType::CancelRetryContinue
118     Вызывает ADD_SLOT(Cancel)
119     Вызывает ADD_SLOT(Retry)
120     Вызывает ADD_SLOT(Continue)
123   Ветка EAppMsgType::YesNoYesAllNoAll
124     Вызывает ADD_SLOT(Yes)
125     Вызывает ADD_SLOT(No)
126     Вызывает ADD_SLOT(YesAll)
127     Вызывает ADD_SLOT(NoAll)
130   Ветка EAppMsgType::YesNoYesAllNoAllCancel
131     Вызывает ADD_SLOT(Yes)
132     Вызывает ADD_SLOT(No)
133     Вызывает ADD_SLOT(YesAll)
134     Вызывает ADD_SLOT(NoAll)
135     Вызывает ADD_SLOT(Cancel)
138   Ветка EAppMsgType::YesNoYesAll
139     Вызывает ADD_SLOT(Yes)
140     Вызывает ADD_SLOT(No)
141     Вызывает ADD_SLOT(YesAll)
144   Ветка default
145     Вызывает UE_LOGF(LogUnitTest, Fatal, "Invalid Message Type")
148 Операция — #undef ADD_SLOT
```

<a id="sym-535897"></a>

## SLogChoiceDialog::GetResponse

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 153 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION EAppReturnType::Type SLogChoiceDialog::GetResponse()
```

AST · строки 153–156

```
155 Возвращает Response
```

<a id="sym-535898"></a>

## SLogChoiceDialog::OnKeyDown

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 158 · function

```
FReply SLogChoiceDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 158–168

```
161 Если (InKeyEvent.GetKey() == EKeys::Escape)
163   Возвращает HandleButtonClicked(EAppReturnType::Cancel)
167 Возвращает FReply::Unhandled()
```

<a id="sym-535899"></a>

## SLogChoiceDialog::OnWindowClosed

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 170 · function

```
void SLogChoiceDialog::OnWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

AST · строки 170–176

```
172 Объявляет — FOnLogDialogResult CachedCallback = ResultCallback;
173 Вызывает ResultCallback.Unbind()
175 Вызывает CachedCallback.ExecuteIfBound(ParentWindow.ToSharedRef(), Response, true)
```

<a id="sym-535900"></a>

## SLogChoiceDialog::SupportsKeyboardFocus

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 179 · function

```
bool SLogChoiceDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–182

```
181 Возвращает true
```

<a id="sym-535901"></a>

## SLogChoiceDialog::EAppReturnTypeToText

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 185 · function

```
FText SLogChoiceDialog::EAppReturnTypeToText(EAppReturnType::Type ReturnType)
```

AST · строки 185–216

```
187 Выбор ветви — switch(ReturnType)
189   Ветка EAppReturnType::No
190     Возвращает LOCTEXT("EAppReturnTypeNo", "No")
192   Ветка EAppReturnType::Yes
193     Возвращает LOCTEXT("EAppReturnTypeYes", "Yes")
195   Ветка EAppReturnType::YesAll
196     Возвращает LOCTEXT("EAppReturnTypeYesAll", "Yes All")
198   Ветка EAppReturnType::NoAll
199     Возвращает LOCTEXT("EAppReturnTypeNoAll", "No All")
201   Ветка EAppReturnType::Cancel
202     Возвращает LOCTEXT("EAppReturnTypeCancel", "Cancel")
204   Ветка EAppReturnType::Ok
205     Возвращает LOCTEXT("EAppReturnTypeOk", "OK")
207   Ветка EAppReturnType::Retry
208     Возвращает LOCTEXT("EAppReturnTypeRetry", "Retry")
210   Ветка EAppReturnType::Continue
211     Возвращает LOCTEXT("EAppReturnTypeContinue", "Continue")
213   Ветка default
214     Возвращает LOCTEXT("MissingType", "MISSING RETURN TYPE")
```

<a id="sym-535902"></a>

## SLogChoiceDialog::HandleButtonClicked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 220 · function

```
FReply SLogChoiceDialog::HandleButtonClicked(EAppReturnType::Type InResponse)
```

AST · строки 220–232

```
222 Записывает в Response значение InResponse
224 Объявляет — FOnLogDialogResult CachedCallback = ResultCallback;
225 Вызывает ResultCallback.Unbind()
227 Вызывает CachedCallback.ExecuteIfBound(ParentWindow.ToSharedRef(), Response, false)
229 Вызывает ParentWindow->RequestDestroyWindow()
231 Возвращает FReply::Handled()
```

<a id="sym-535903"></a>

## CreateLogDialogWindow

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 246 · function

```
void CreateLogDialogWindow(TSharedPtr<SWindow> & OutWindow,TSharedPtr<SLogChoiceDialog> & OutDialog,EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle,FOnLogDialogResult ResultCallback=nullptr)
```

AST · строки 246–266

```
250 Записывает в OutWindow значение SNew(SWindow) .Title(InTitle) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false).SupportsMaximize(false)
256 Записывает в OutDialog значение SNew(SLogChoiceDialog) .ParentWindow(OutWindow) .Message(InMessage) .WrapMessageAt(512.0f) .MessageType(InMessageType)
262 Записывает в OutDialog->ResultCallback значение ResultCallback
264 Вызывает OutWindow->SetContent(OutDialog.ToSharedRef())
265 Вызывает OutWindow->SetOnWindowClosed(FOnWindowClosed::CreateSP(OutDialog.Get(), &SLogChoiceDialog::OnWindowClosed))
```

<a id="sym-535904"></a>

## OpenLogDialog_NonModal

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogDialog.cpp, строка 268 · function

```
TSharedRef<SWindow> OpenLogDialog_NonModal(EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle,FOnLogDialogResult ResultCallback)
```

AST · строки 268–279

```
271 Объявляет — TSharedPtr<SWindow> MsgWindow = nullptr;
272 Объявляет — TSharedPtr<SLogChoiceDialog> MsgDialog = nullptr;
274 Вызывает CreateLogDialogWindow(MsgWindow, MsgDialog, InMessageType, InMessage, InTitle, ResultCallback)
276 Вызывает FSlateApplication::Get().AddWindow(MsgWindow.ToSharedRef())
278 Возвращает MsgWindow.ToSharedRef()
```

<a id="sym-535905"></a>

## IMPLEMENT_GET_PRIVATE_VAR

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 25 · prototype

```
IMPLEMENT_GET_PRIVATE_VAR(SEditableTextBox,EditableText,TSharedPtr<SEditableText>)
```

[Одноимённые определения макроса](macros.md#macro-646)

Комментарий исходника

```
Enable access to the private SEditableTextBox.EditableText variable, using the GET_PRIVATE macro
```

<a id="sym-535906"></a>

## IMPLEMENT_GET_PRIVATE_VAR

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 28 · prototype

```
IMPLEMENT_GET_PRIVATE_VAR(SButton,Style,const FButtonStyle *)
```

[Одноимённые определения макроса](macros.md#macro-646)

Комментарий исходника

```
Enable access to SButton.Style
```

<a id="sym-535907"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 43 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnTestWidget,const TSharedRef<SWidget> &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnTestWidget,const TSharedRef<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-535908"></a>

## SearchForWidgets

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 55 · function

```
bool SearchForWidgets(TArray<TSharedRef<SWidget>> & OutMatches,TSharedRef<SWidget> InWidget,FOnTestWidget InTester,bool bMultiMatch=true)
```

AST · строки 55–85

```
58 Объявляет — bool bFoundWidget = false;
60 Если (InTester.Execute(InWidget))
62   Вызывает OutMatches.Add(InWidget)
63   Записывает в bFoundWidget значение true
66 Если (bMultiMatch || !bFoundWidget)
68   Объявляет — FChildren* ChildWidgets = InWidget->GetChildren();
69   Объявляет — int32 ChildCount = ChildWidgets->Num();
71   Цикл — for (int32 i=0; i<ChildCount; i++)
73     Объявляет — TSharedRef<SWidget> CurChild = ChildWidgets->GetChildAt(i);
75     Записывает в bFoundWidget значение SearchForWidgets(OutMatches, CurChild, InTester, bMultiMatch) || bFoundWidget
77     Если (!bMultiMatch && bFoundWidget)
79       Выходит из ближайшего цикла или switch — break;
84 Возвращает bFoundWidget
```

<a id="sym-535909"></a>

## SearchForWidget

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 94 · function

```
TSharedRef<SWidget> SearchForWidget(TSharedRef<SWidget> InWidget,FOnTestWidget InTester)
```

AST · строки 94–105

```
96 Объявляет — TSharedRef<SWidget> ReturnVal = SNullWidget::NullWidget;
97 Объявляет — TArray<TSharedRef<SWidget>> Match;
99 Если (SearchForWidgets(Match, InWidget, InTester, false))
101   Записывает в ReturnVal значение Match[0]
104 Возвращает ReturnVal
```

<a id="sym-535910"></a>

## SLockedTab::OnDragDetected

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 112 · function

```
FReply SLockedTab::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FReply::Handled()
```

<a id="sym-535911"></a>

## SLogWidget::Construct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 123 · function

```
void SLogWidget::Construct(const FArguments & Args)
```

AST с фрагментами · строки 123–515

```
125 Записывает в LogWidgetCommands значение MakeShareable(new FUICommandList)
128 Объявляет — const FLogWidgetCommands& Commands = FLogWidgetCommands::Get();
130 Вызывает LogWidgetCommands->MapAction(Commands.CopyLogLines, FExecuteAction::CreateRaw(this, &SLogWidget::OnCopy), FCanExecuteAction::CreateRaw(this, &SLogWidget::CanCopy))
133 Вызывает LogWidgetCommands->MapAction(Commands.FindLogText, FExecuteAction::CreateRaw(this, &SLogWidget::OnFind), FCanExecuteAction::CreateRaw(this, &SLogWidget::CanFind))
138 Объявляет — TSharedRef<FTabManager::FLayout> LogTabLayout = InitializeTabLayout(Args);
142 Объявляет — TArray<TSharedPtr<SWidget>> AutoCloseWidgets;
143 Объявляет — TArray<TSharedPtr<SWidget>> AutoScrollWidgets;
144 Объявляет — TArray<TSharedPtr<SWidget>> DeveloperWidgets;
147 Объявляет — auto ArrayAddNew = [] (TArray<TSharedPtr<SWidget>>& InArray) -> TSharedPtr<SWidget>& { int NewIndex = InArray.Add(NULL); return InArray[NewIndex]; };
156 Объявляет — auto ConditionalSlot = [] (bool bCondition, SHorizontalBox::FSlot::FSlotArguments& InSlot) -> SHorizontalBox::FSlot::FSlotArguments& { if (!bCondition) { InSlot.AttachWidget(SNullWidget::NullWidget); } return InSlot; };
169 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Fill) .Padding(2.0f, 2.0f) [ /** * Log list filter tabs */ LogTabManager->RestoreFrom(LogTabLayout, TSharedPtr<SWindow>()).ToSharedRef() ] +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .Padding(2.0f, 2.0f) .AutoHeight() [ SNew(SHorizontalBox) /** * Search button */ +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SButton) .ToolTipText(FText::FromString(TEXT("Open the find bar for the current tab."))) .OnClicked_Lambda( [&]() { OnFind(); return FReply::Handled(); }) [ SNew(SImage) .Image(&FCoreStyle::Get().GetWidgetStyle<FSearchBoxStyle>("SearchBox").GlassImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] /** * Suspend/Resume button */ +ConditionalSlot(!Args._bStatusWidget, SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SButton) .ToolTipText(FText::FromString( TEXT("Suspend/resume the server process, so that a debugger can be manually attached."))) .OnClicked_Lambda( [&]() { OnSuspendClicked.ExecuteIfBound(); return FReply::Handled(); }) .Content() [ SAssignNew(SuspendButtonText, STextBlock) .Text(FText::FromString(FString(TEXT("SUSPEND")))) ] ] ) +ConditionalSlot(!Args._bStatusWidget, SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SSpacer) ] ) /** * AutoClose checkbox */ +ConditionalSlot(!Args._bStatusWidget, SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SAssignNew(ArrayAddNew(AutoCloseWidgets), STextBlock) .Text(FText::FromString(FString(TEXT("AutoClose:")))) ] ) +ConditionalSlot(!Args._bStatusWidget, SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SAssignNew(ArrayAddNew(AutoCloseWidgets), SCheckBox) .IsChecked((bAutoClose ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)) .OnCheckStateChanged_Lambda( [&](ECheckBoxState NewAutoCloseState) { bAutoClose = (NewAutoCloseState == ECheckBoxState::Checked); }) ] ) +ConditionalSlot(!Args._bStatusWidget, SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SSpacer) ] ) /** * AutoScroll checkbox */ +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SAssignNew(ArrayAddNew(AutoScrollWidgets), STextBlock) .Text(FText::FromString(FString(TEXT("AutoScroll:")))) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SAssignNew(ArrayAddNew(AutoScrollWidgets), SCheckBox) // Disable the checkbox, if the current tab doesn't support autoscrolling
						.IsEnabled_Lambda(
							[&]()
							{
								return CanAutoScroll(GetActiveTabInfo().ToSharedRef());
							})
						.IsChecked(ECheckBoxState::Checked)
						.OnCheckStateChanged_Lambda(
							[&](ECheckBoxState NewAutoScrollState)
							{
								bAutoScroll = (NewAutoScrollState == ECheckBoxState::Checked);

								// Scroll to the end, if autoscroll was just re-enabled
								if (bAutoScroll)
								{
									for (auto CurTabInfo : LogTabs)
									{
										if (CanAutoScroll(CurTabInfo))
										{
											ScrollToEnd(CurTabInfo);
										}
									}
								}
							})
					]


				/**
				 * Developer checkbox
				 */
				+ConditionalSlot(!Args._bStatusWidget,
					SHorizontalBox::Slot()
					.HAlign(HAlign_Left)
					.VAlign(VAlign_Center)
					.Padding(2.0f, 0.0f)
					.AutoWidth()
					[
						SNew(SSpacer)
					]
				)
				+ConditionalSlot(!Args._bStatusWidget,
					SHorizontalBox::Slot()
					.HAlign(HAlign_Left)
					.VAlign(VAlign_Center)
					.Padding(2.0f, 0.0f)
					.AutoWidth()
					[
						SAssignNew(ArrayAddNew(DeveloperWidgets), STextBlock)
						.Text(FText::FromString(FString(TEXT("Developer:"))))
					]
				)
				+ConditionalSlot(!Args._bStatusWidget,
					SHorizontalBox::Slot()
					.HAlign(HAlign_Left)
					.VAlign(VAlign_Center)
					.Padding(2.0f, 0.0f)
					.AutoWidth()
					[
						SAssignNew(ArrayAddNew(DeveloperWidgets), SCheckBox)
						.IsChecked(ECheckBoxState::Unchecked)
						.OnCheckStateChanged_Lambda(
							[&](ECheckBoxState NewDeveloperState)
							{
								OnDeveloperClicked.ExecuteIfBound(NewDeveloperState == ECheckBoxState::Checked);
							})
					]
				)


				/**
				 * Console command context selector
				 */
				+SHorizontalBox::Slot()
					.HAlign(HAlign_Left)
					.VAlign(VAlign_Center)
					.Padding(2.0f, 0.0f)
					.AutoWidth()
					[
						SNew(SSpacer)
						.Size(FVector2D(16.f, 0.f))
					]
				+ConditionalSlot(!Args._bStatusWidget,
					SHorizontalBox::Slot()
					.HAlign(HAlign_Left)
					.VAlign(VAlign_Center)
					.Padding(2.0f, 0.0f)
					.AutoWidth()
					[
						SAssignNew(ConsoleComboBox, SComboBox<TSharedPtr<FString>>)
						.OptionsSource(&ConsoleContextList)
						.ToolTipText(FText::FromString(FString(TEXT("Select the context for executing console commands."))))
						.OnGenerateWidget_Lambda(
								[](TSharedPtr<FString> Item)
								{
									FString ItemStr = *Item;
									FString ToolTipStr = TEXT("");

									if (ItemStr == TEXT("Global"))
									{
										ToolTipStr = TEXT("Execute the command outside the context of any unit test world.");
									}
									else if (ItemStr == TEXT("Local"))
									{
										ToolTipStr = TEXT("Execute the command on the local-client/unit-test.");
									}
									else if (ItemStr == TEXT("Server"))
									{
										ToolTipStr = TEXT("Execute the command on the game server associated with this unit test.");
									}
									else if (ItemStr == TEXT("Client"))
									{
										// @todo #JohnBFeatureUI: Update when implemented
										ToolTipStr = TEXT("(Not yet implemented) ") 
														TEXT("Execute the command on the client associated with this unit test.");
									}

									// @todo #JohnB: Custom context hints?

									return	SNew(STextBlock)
											.Text(FText::FromString(ItemStr))
											.ToolTipText(FText::FromString(ToolTipStr));
								}
							)
							[
								SNew(STextBlock)
								.Text_Lambda(
									[&]()
									{
										TSharedPtr<FString> Selection = ConsoleComboBox->GetSelectedItem();

										return FText::FromString(Selection.IsValid() ? *Selection : DefaultConsoleContext);
									}
								)
							]
					]
				)

				/**
				 * Console command edit box
				 */
				 // @todo #JohnBFeatureUI: Borrow the auto-complete from SOutputLog's version of log windows +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SAssignNew(ConsoleTextBox, SEditableTextBox) .HintText(FText::FromString(TEXT("Console"))) .ToolTipText(FText::FromString(TEXT("Executes a console command within the specified context."))) .ClearKeyboardFocusOnCommit(false) .OnTextCommitted_Lambda( [&](const FText& InText, ETextCommit::Type InCommitType) { if (OnConsoleCommand.IsBound()) { FString Command = InText.ToString(); if (InCommitType == ETextCommit::OnEnter && Command.Len() > 0) { TSharedPtr<FString> ComboSelection = (ConsoleComboBox.IsValid() ? ConsoleComboBox->GetSelectedItem() : NULL); FString CommandContext = (ComboSelection.IsValid() ? *ComboSelection : DefaultConsoleContext); bool bSuccess = OnConsoleCommand.Execute(CommandContext, Command); // If the command executed successfully, wipe the text if (bSuccess) { ConsoleTextBox->SetText(FText()); } // Otherwise, do 'select-all' on the text (user can still amend mistakes, or wipe by typing) else { // ConsoleTextBox->SelectAllText(); (GET_PRIVATE(SEditableTextBox, ConsoleTextBox, EditableText))->SelectAllText(); } } } }) ] ] ]
498 Перебор — for (auto CurWidget : AutoCloseWidgets)
500   Вызывает CurWidget->SetToolTipText( FText::FromString(TEXT("Whether or not to automatically close this window, when the unit test completes.")))
504 Перебор — for (auto CurWidget : AutoScrollWidgets)
506   Вызывает CurWidget->SetToolTipText( FText::FromString(TEXT("Whether or not to automatically scroll to the bottom, as new log entries arrive.")))
510 Перебор — for (auto CurWidget : DeveloperWidgets)
512   Вызывает CurWidget->SetToolTipText( FText::FromString(TEXT("Whether or not to use developer mode (keeps the unit test and any server/client from closing.)")))
```

<a id="sym-535912"></a>

## SLogWidget::Construct::__anone643d5ca0102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 149 · function

```
TSharedPtr<SWidget> & SLogWidget::Construct::__anone643d5ca0102(TArray<TSharedPtr<SWidget>>& InArray)
```

Лямбда AST · строки 149–152

```
148 Захват лямбды — []
150 Объявляет — int NewIndex = InArray.Add(NULL);
151 Возвращает InArray[NewIndex]
```

<a id="sym-535913"></a>

## SLogWidget::Construct::__anone643d5ca0202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 158 · function

```
SHorizontalBox::FSlot::FSlotArguments & SLogWidget::Construct::__anone643d5ca0202(bool bCondition, SHorizontalBox::FSlot::FSlotArguments& InSlot)
```

Лямбда AST · строки 158–165

```
157 Захват лямбды — []
159 Если (!bCondition)
161   Вызывает InSlot.AttachWidget(SNullWidget::NullWidget)
164 Возвращает InSlot
```

<a id="sym-535914"></a>

## SLogWidget::Construct::__anone643d5ca0302

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 201 · function

```
SLogWidget::Construct::__anone643d5ca0302()
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — [&]
202 Вызывает OnFind()
203 Возвращает FReply::Handled()
```

<a id="sym-535915"></a>

## SLogWidget::Construct::__anone643d5ca0402

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 227 · function

```
SLogWidget::Construct::__anone643d5ca0402()
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [&]
228 Вызывает OnSuspendClicked.ExecuteIfBound()
229 Возвращает FReply::Handled()
```

<a id="sym-535916"></a>

## SLogWidget::Construct::__anone643d5ca0502

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 275 · function

```
SLogWidget::Construct::__anone643d5ca0502(ECheckBoxState NewAutoCloseState)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [&]
276 Записывает в bAutoClose значение (NewAutoCloseState == ECheckBoxState::Checked)
```

<a id="sym-535917"></a>

## SLogWidget::Construct::__anone643d5ca0602

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 314 · function

```
SLogWidget::Construct::__anone643d5ca0602()
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — [&]
315 Возвращает CanAutoScroll(GetActiveTabInfo().ToSharedRef())
```

<a id="sym-535918"></a>

## SLogWidget::Construct::__anone643d5ca0702

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 320 · function

```
SLogWidget::Construct::__anone643d5ca0702(ECheckBoxState NewAutoScrollState)
```

Лямбда AST · строки 320–334

```
319 Захват лямбды — [&]
321 Записывает в bAutoScroll значение (NewAutoScrollState == ECheckBoxState::Checked)
324 Если (bAutoScroll)
326   Перебор — for (auto CurTabInfo : LogTabs)
328     Если (CanAutoScroll(CurTabInfo))
330       Вызывает ScrollToEnd(CurTabInfo)
```

<a id="sym-535919"></a>

## SLogWidget::Construct::__anone643d5ca0802

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 373 · function

```
SLogWidget::Construct::__anone643d5ca0802(ECheckBoxState NewDeveloperState)
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — [&]
374 Вызывает OnDeveloperClicked.ExecuteIfBound(NewDeveloperState == ECheckBoxState::Checked)
```

<a id="sym-535920"></a>

## SLogWidget::Construct::__anone643d5ca0902

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 404 · function

```
SLogWidget::Construct::__anone643d5ca0902(TSharedPtr<FString> Item)
```

Лямбда AST с фрагментами · строки 404–432

```
403 Захват лямбды — []
405 Объявляет — FString ItemStr = *Item;
406 Объявляет — FString ToolTipStr = TEXT("");
408 Если (ItemStr == TEXT("Global"))
410   Записывает в ToolTipStr значение TEXT("Execute the command outside the context of any unit test world.")
412 Иначе
412   Если (ItemStr == TEXT("Local"))
414     Записывает в ToolTipStr значение TEXT("Execute the command on the local-client/unit-test.")
416   Иначе
416     Если (ItemStr == TEXT("Server"))
418       Записывает в ToolTipStr значение TEXT("Execute the command on the game server associated with this unit test.")
420     Иначе
420       Если (ItemStr == TEXT("Client"))
423         Записывает в ToolTipStr значение TEXT("(Not yet implemented) ")
424         Вызывает TEXT("Execute the command on the client associated with this unit test.")
429 Возвращает SNew(STextBlock) .Text(FText::FromString(ItemStr)) .ToolTipText(FText::FromString(ToolTipStr))
```

<a id="sym-535921"></a>

## SLogWidget::Construct::__anone643d5ca0a02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 438 · function

```
SLogWidget::Construct::__anone643d5ca0a02()
```

Лямбда AST · строки 438–442

```
437 Захват лямбды — [&]
439 Объявляет — TSharedPtr<FString> Selection = ConsoleComboBox->GetSelectedItem();
441 Возвращает FText::FromString(Selection.IsValid() ? *Selection : DefaultConsoleContext)
```

<a id="sym-535922"></a>

## SLogWidget::Construct::__anone643d5ca0b02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 463 · function

```
SLogWidget::Construct::__anone643d5ca0b02(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 463–490

```
462 Захват лямбды — [&]
464 Если (OnConsoleCommand.IsBound())
466   Объявляет — FString Command = InText.ToString();
468   Если (InCommitType == ETextCommit::OnEnter && Command.Len() > 0)
470     Объявляет — TSharedPtr<FString> ComboSelection = (ConsoleComboBox.IsValid() ? ConsoleComboBox->GetSelectedItem() : NULL);
473     Объявляет — FString CommandContext = (ComboSelection.IsValid() ? *ComboSelection : DefaultConsoleContext);
475     Объявляет — bool bSuccess = OnConsoleCommand.Execute(CommandContext, Command);
478     Если (bSuccess)
480       Вызывает ConsoleTextBox->SetText(FText())
483     Иначе
486       Вызывает (GET_PRIVATE(SEditableTextBox, ConsoleTextBox, EditableText))->SelectAllText()
```

<a id="sym-535923"></a>

## SLogWidget::InitializeTabLayout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 517 · function

```
TSharedRef<FTabManager::FLayout> SLogWidget::InitializeTabLayout(const FArguments & Args)
```

AST · строки 517–595

```
520 Вызывает LogTabs.Add(MakeShareable(new FLogTabInfo(TEXT("Summary"), TEXT("Filter for the most notable log entries."), ELogType::StatusImportant, 10)))
523 Если (Args._bStatusWidget)
525   Вызывает LogTabs.Add(MakeShareable(new FLogTabInfo(TEXT("Advanced Summary"), TEXT("Filter for the most notable log entries, with extra/advanced information."), ELogType::StatusImportant | ELogType::StatusVerbose | ELogType::StatusAdvanced, 20)))
530 Вызывает LogTabs.Add(MakeShareable(new FLogTabInfo(TEXT("All"), TEXT("No filters - all log output it shown."), ELogType::All, 30)))
533 Если (!Args._bStatusWidget)
535   Вызывает LogTabs.Add(MakeShareable(new FLogTabInfo(TEXT("Local"), TEXT("Filter for locally-sourced log entries (i.e. no sub-process logs)."), ELogType::Local)))
538   Если (!!(Args._ExpectedFilters & ELogType::Server))
540     Вызывает LogTabs.Add(MakeShareable(new FLogTabInfo(TEXT("Server"), TEXT("Filter for the server process log entries."), ELogType::Server)))
544   Если (!!(Args._ExpectedFilters & ELogType::Client))
546     Вызывает LogTabs.Add(MakeShareable(new FLogTabInfo(TEXT("Client"), TEXT("Filter for the client process log entries."), ELogType::Client)))
552   Объявляет — bool bOpenDebugTab = ((Args._ExpectedFilters & ELogType::StatusDebug) == ELogType::StatusDebug);
554   Вызывает LogTabs.Add(MakeShareable(new FLogTabInfo(TEXT("Debug"), TEXT("Filter for debug log entries."), ELogType::StatusDebug, 5, bOpenDebugTab)))
558 Вызывает LogTabs.Add(MakeShareable(new FLogTabInfo(TEXT("Console"), TEXT("Filter for local console command results."), ELogType::OriginConsole, 5, false)))
563 Объявляет — TSharedRef<SDockTab> DudTab = SNew(SLockedTab);
564 Записывает в LogTabManager значение FGlobalTabmanager::Get()->NewTabManager(DudTab)
568 Объявляет — const TSharedRef<FTabManager::FStack> LogTabStack = FTabManager::NewStack();
570 Перебор — for (auto CurTabInfo : LogTabs)
572   Вызывает LogTabManager->RegisterTabSpawner(CurTabInfo->TabIdName, FOnSpawnTab::CreateRaw(this, &SLogWidget::SpawnLogTab))
574   Вызывает LogTabStack->AddTab(CurTabInfo->TabIdName, (CurTabInfo->bTabOpen ? ETabState::OpenedTab : ETabState::ClosedTab))
578 Вызывает LogTabStack->SetForegroundTab(LogTabs[0]->TabIdName)
582 Объявляет — TSharedRef<FTabManager::FLayout> LogTabLayout = FTabManager::NewLayout("NetcodeUnitTestLogTabLayout") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( LogTabStack ) );
594 Возвращает LogTabLayout
```

<a id="sym-535924"></a>

## SLogWidget::SpawnLogTab

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 597 · function

```
TSharedRef<SDockTab> SLogWidget::SpawnLogTab(const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 597–1006

```
599 Объявляет — FName CurTabName = InSpawnTabArgs.GetTabId().TabType;
601 Объявляет — TSharedRef<FLogTabInfo> CurTabInfo = *LogTabs.FindByPredicate( [&CurTabName](const TSharedRef<FLogTabInfo>& CurElement) { return CurElement->TabIdName == CurTabName; });
607 Объявляет — auto ArrayAddNew = [] (TArray<TSharedPtr<SWidget>>& InArray) -> TSharedPtr<SWidget>& { int NewIndex = InArray.Add(NULL); return InArray[NewIndex]; };
615 Объявляет — const FDockTabStyle* const TabStyle = &FCoreStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab");
616 Объявляет — const FButtonStyle* const CloseButtonStyle = &TabStyle->CloseButtonStyle;
618 Объявляет — TSharedRef<SDockTab> ReturnVal = SNew(SLockedTab) .TabRole(ETabRole::MajorTab) .Label(FText::FromString(CurTabInfo->Label)) // For tabs, must specify a ToolTip parameter - can't use ToolTipText, as the internal tab code ignores it (a bug)
			.ToolTip(
				SNew(SToolTip)
				.Text(FText::FromString(CurTabInfo->ToolTip))
			)
			// Can't close these tabs .OnCanCloseTab_Lambda( []() { return false; } ) .TabWellContentLeft() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(FString(TEXT("Filter:")))) .ToolTipText(FText::FromString(FString(TEXT("The type of filtering to be applied to log output.")))) ] ] [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Top) [ /** * Log list view */ SAssignNew(CurTabInfo->LogListView, SListView<TSharedRef<FLogLine>>) .ListItemsSource(&CurTabInfo->TabLogLines) .OnGenerateRow_Lambda( [](TSharedRef<FLogLine> Item, const TSharedRef<STableViewBase>& OwnerTable) { ELogType CurLogType = Item->LogType; // Various types of special font formatting const int32 FontSize = 9; FSlateFontInfo RenderFont = FCoreStyle::GetDefaultFontStyle("Regular", FontSize); if (!!(CurLogType & ELogType::StyleMonospace)) { RenderFont = FCoreStyle::GetDefaultFontStyle("Mono", FontSize); } else if (!!(CurLogType & ELogType::StyleBold) && !!(CurLogType & ELogType::StyleItalic)) { RenderFont = FCoreStyle::GetDefaultFontStyle("BoldCondensedItalic", FontSize); } else if (!!(CurLogType & ELogType::StyleBold)) { RenderFont = FCoreStyle::GetDefaultFontStyle("Bold", FontSize); } else if (!!(CurLogType & ELogType::StyleItalic)) { RenderFont = FCoreStyle::GetDefaultFontStyle("Italic", FontSize); } FString RenderText = *Item->LogLine; // Pseudo-underline; just adds newline, and then underlines with lots of ---- if (!!(CurLogType & ELogType::StyleUnderline) && RenderText.Len() > 0) { const TCHAR* TextToUnderline = *RenderText; const TCHAR* UnderlineEnd = TextToUnderline + RenderText.Len()-1; uint32 TotalLen = RenderText.Len(); // Only underline up to the last alphanumeric character while (UnderlineEnd > TextToUnderline && !FChar::IsAlnum(*UnderlineEnd)) { UnderlineEnd--; TotalLen--; } const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); FVector2f UnderlineDim = FontMeasure->Measure(TextToUnderline, 0, TotalLen, RenderFont); FVector2f BaseDim = FontMeasure->Measure(TEXT("-"), RenderFont); int32 UnderlineCharCount = FMath::FloorToInt(UnderlineDim.X / BaseDim.X); if (UnderlineCharCount > 0) { RenderText += FString(TEXT("\r\n")) + FString::ChrN(UnderlineCharCount, '-'); } } return SNew(SMultiSelectTableRow<TSharedRef<FString>>, OwnerTable) .Content() [ SNew(STextBlock) .Text(FText::FromString(RenderText)) .HighlightText(Item->LogHighlight.Len() > 0 ? FText::FromString(Item->LogHighlight) : TAttribute<FText>()) .HighlightColor(FLinearColor(0.f, 1.f, 0.f, 0.25f)) .Font(RenderFont) .ColorAndOpacity(Item->LogColor) .ToolTip( SNew(SToolTip) [ // Apart from Text/Font, this is a copy-paste from SToolTip SNew(STextBlock) .Text(FText::FromString(RenderText)) .Font(RenderFont) .ColorAndOpacity(FSlateColor::UseForeground()) .WrapTextAt_Static(&SToolTip::GetToolTipWrapWidth) ] ) ]; }) .OnContextMenuOpening_Lambda( [&]() { FMenuBuilder MenuBuilder(true, LogWidgetCommands); MenuBuilder.AddMenuEntry(FLogWidgetCommands::Get().CopyLogLines); MenuBuilder.AddMenuEntry(FLogWidgetCommands::Get().FindLogText); return MenuBuilder.MakeWidget(); }) ] +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .Padding(0.0f, 2.0f) .AutoHeight() [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(ArrayAddNew(CurTabInfo->FindWidgets), SBorder) .Visibility(EVisibility::Collapsed) .Padding(TabStyle->TabPadding) .BorderImage(&TabStyle->ForegroundBrush) ] +SOverlay::Slot() [ SNew(SHorizontalBox) // IMPORTANT: Do NOT use SSearchBox, as getting the style to use left-side buttons, can't be done inline
							//				(runtime tweaks or duplicating styles in general, appears to be completely impractical)

							/**
							 * 'Close Find Bar' 'x' button
							 */
							+SHorizontalBox::Slot()
								.HAlign(HAlign_Left)
								.VAlign(VAlign_Center)
								.Padding(2.0f, 0.0f)
								.AutoWidth()
								[
									SAssignNew(ArrayAddNew(CurTabInfo->FindWidgets), SButton)
									.Visibility(EVisibility::Collapsed)
									.ToolTipText(FText::FromString(TEXT("Close the find bar.")))
									.ButtonStyle(CloseButtonStyle)
									.ContentPadding(0.0f)
									.OnClicked_Lambda(
										[&]()
										{
											TSharedPtr<FLogTabInfo> ActiveTab = GetActiveTabInfo();

											for (TSharedPtr<SWidget>& CurWidget : ActiveTab->FindWidgets)
											{
												CurWidget->SetVisibility(EVisibility::Collapsed);
											}

											if (bAutoScroll)
											{
												ScrollToEnd(ActiveTab.ToSharedRef());
											}

											if (ActiveTab->bHighlightFind)
											{
												UpdateFindHighlight(ActiveTab, false);
											}
											else
											{
												ActiveTab->LogListView->RequestListRefresh();
											}

											return FReply::Handled();
										})
									[
										SNew(SSpacer)
										.Size(CloseButtonStyle->Normal.ImageSize)
									]
								]

							/**
							 * 'Find' label */ +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SAssignNew(ArrayAddNew(CurTabInfo->FindWidgets), STextBlock) .Visibility(EVisibility::Collapsed) .Text(FText::FromString(TEXT("Find:"))) ] /** * Find previous button */ +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SAssignNew(ArrayAddNew(CurTabInfo->FindWidgets), SButton) .Visibility(EVisibility::Collapsed) .ToolTipText(FText::FromString(TEXT("Find the previous occurrence of the specified text."))) .Text(FText::FromString(TEXT("Prev"))) .OnClicked_Lambda( [&]() { auto ActiveTabInfo = GetActiveTabInfo(); ScrollToText(ActiveTabInfo.ToSharedRef(), ActiveTabInfo->FindBox->GetText().ToString(), true); return FReply::Handled(); }) ] /** * Find Next button */ +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SAssignNew(ArrayAddNew(CurTabInfo->FindWidgets), SButton) .Visibility(EVisibility::Collapsed) .ToolTipText(FText::FromString(TEXT("Find the next occurrence of the specified text."))) .Text(FText::FromString(TEXT("Next"))) .OnClicked_Lambda( [&]() { auto ActiveTabInfo = GetActiveTabInfo(); ScrollToText(ActiveTabInfo.ToSharedRef(), ActiveTabInfo->FindBox->GetText().ToString()); return FReply::Handled(); }) ] /** * Highlight checkbox */ +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.f, 2.f) .AutoWidth() [ SAssignNew(ArrayAddNew(CurTabInfo->FindWidgets), STextBlock) .Visibility(EVisibility::Collapsed) .Text(FText::FromString(FString(TEXT("Highlight:")))) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.f, 2.f) .AutoWidth() [ SAssignNew(ArrayAddNew(CurTabInfo->FindWidgets), SCheckBox) .Visibility(EVisibility::Collapsed) .IsChecked((CurTabInfo->bHighlightFind ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)) .OnCheckStateChanged_Lambda( [&](ECheckBoxState NewHighlightState) { TSharedPtr<FLogTabInfo> ActiveTab = GetActiveTabInfo(); bool bHighlight = (NewHighlightState == ECheckBoxState::Checked); ActiveTab->bHighlightFind = bHighlight; UpdateFindHighlight(ActiveTab, bHighlight, ActiveTab->LastFind); }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SAssignNew(ArrayAddNew(CurTabInfo->FindWidgets), SSpacer) .Visibility(EVisibility::Collapsed) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SOverlay) /** * Find edit box */ +SOverlay::Slot() [ SAssignNew(CurTabInfo->FindBox, SEditableTextBox) .Visibility(EVisibility::Collapsed) .HintText(FText::FromString(TEXT("Find"))) .ToolTipText(FText::FromString(TEXT("Finds the specified text, within the current log tab."))) .ClearKeyboardFocusOnCommit(false) .OnTextCommitted_Lambda( [&](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter) { auto ActiveTabInfo = GetActiveTabInfo(); ScrollToText(ActiveTabInfo.ToSharedRef(), InText.ToString(), ActiveTabInfo->bLastFindWasUp); } }) ] /** * Find error label */ +SOverlay::Slot() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f, 2.f) .AutoWidth() [ SAssignNew(CurTabInfo->FindErrorLabel, SBorder) .Visibility(EVisibility::Collapsed) .Padding(TabStyle->TabPadding) .BorderImage(&TabStyle->ForegroundBrush) .BorderBackgroundColor(FLinearColor(1.f, 1.f, 1.f, 1.f)) [ SAssignNew(CurTabInfo->FindErrorText, STextBlock) .ColorAndOpacity(FLinearColor(1.f, 0.5f, 0.f, 1.f)) ] ] ] ] ] ] ];
974 Вызывает CurTabInfo->FindWidgets.Add(CurTabInfo->FindBox)
975 Вызывает CurTabInfo->FindWidgets.Add(CurTabInfo->FindErrorLabel)
976 Вызывает CurTabInfo->FindWidgets.Add(CurTabInfo->FindErrorText)
977 Записывает в CurTabInfo->TabWidget значение ReturnVal
980 Объявляет — TSharedRef<SWidget> CloseButton = SearchForWidget(ReturnVal, FOnTestWidget::CreateLambda ( [&ReturnVal](const TSharedRef<SWidget>& InWidget) { bool bFound = false; if (InWidget->GetType() == FName(TEXT("SButton"))) { TSharedRef<SButton> CurButton = StaticCastSharedRef<SButton>(InWidget); const FButtonStyle* ButtonStyle = GET_PRIVATE(SButton, CurButton, Style); const FDockTabStyle& CurTabStyle = CALL_PROTECTED(SDockTab, ReturnVal, GetCurrentStyle)(); bFound = ButtonStyle == &CurTabStyle.CloseButtonStyle; } return bFound; } ));
1000 Если (CloseButton != SNullWidget::NullWidget)
1002   Вызывает StaticCastSharedRef<SButton>(CloseButton)->SetVisibility(EVisibility::Hidden)
1005 Возвращает ReturnVal
```

<a id="sym-535925"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca0c02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 603 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca0c02(const TSharedRef<FLogTabInfo>& CurElement)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [&CurTabName]
604 Возвращает CurElement->TabIdName == CurTabName
```

<a id="sym-535926"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca0d02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 609 · function

```
TSharedPtr<SWidget> & SLogWidget::SpawnLogTab::__anone643d5ca0d02(TArray<TSharedPtr<SWidget>>& InArray)
```

Лямбда AST · строки 609–612

```
608 Захват лямбды — []
610 Объявляет — int NewIndex = InArray.Add(NULL);
611 Возвращает InArray[NewIndex]
```

<a id="sym-535927"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca0e02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 629 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca0e02()
```

Лямбда AST · строки 629–631

```
628 Захват лямбды — []
630 Возвращает false
```

<a id="sym-535928"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca0f02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 656 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca0f02(TSharedRef<FLogLine> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 656–733

```
655 Захват лямбды — []
657 Объявляет — ELogType CurLogType = Item->LogType;
660 Объявляет — const int32 FontSize = 9;
661 Объявляет — FSlateFontInfo RenderFont = FCoreStyle::GetDefaultFontStyle("Regular", FontSize);
662 Если (!!(CurLogType & ELogType::StyleMonospace))
664   Записывает в RenderFont значение FCoreStyle::GetDefaultFontStyle("Mono", FontSize)
666 Иначе
666   Если (!!(CurLogType & ELogType::StyleBold) && !!(CurLogType & ELogType::StyleItalic))
668     Записывает в RenderFont значение FCoreStyle::GetDefaultFontStyle("BoldCondensedItalic", FontSize)
670   Иначе
670     Если (!!(CurLogType & ELogType::StyleBold))
672       Записывает в RenderFont значение FCoreStyle::GetDefaultFontStyle("Bold", FontSize)
674     Иначе
674       Если (!!(CurLogType & ELogType::StyleItalic))
676         Записывает в RenderFont значение FCoreStyle::GetDefaultFontStyle("Italic", FontSize)
679 Объявляет — FString RenderText = *Item->LogLine;
682 Если (!!(CurLogType & ELogType::StyleUnderline) && RenderText.Len() > 0)
684   Объявляет — const TCHAR* TextToUnderline = *RenderText;
685   Объявляет — const TCHAR* UnderlineEnd = TextToUnderline + RenderText.Len()-1;
686   Объявляет — uint32 TotalLen = RenderText.Len();
689   Цикл с условием — while (UnderlineEnd > TextToUnderline && !FChar::IsAlnum(*UnderlineEnd))
691     Операция — UnderlineEnd--
692     Операция — TotalLen--
696   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
699   Объявляет — FVector2f UnderlineDim = FontMeasure->Measure(TextToUnderline, 0, TotalLen, RenderFont);
700   Объявляет — FVector2f BaseDim = FontMeasure->Measure(TEXT("-"), RenderFont);
702   Объявляет — int32 UnderlineCharCount = FMath::FloorToInt(UnderlineDim.X / BaseDim.X);
704   Если (UnderlineCharCount > 0)
706     Обновляет RenderText операцией += с FString(TEXT("\r\n")) + FString::ChrN(UnderlineCharCount, '-')
710 Возвращает SNew(SMultiSelectTableRow<TSharedRef<FString>>, OwnerTable) .Content() [ SNew(STextBlock) .Text(FText::FromString(RenderText)) .HighlightText(Item->LogHighlight.Len() > 0 ? FText::FromString(Item->LogHighlight) : TAttribute<FText>()) .HighlightColor(FLinearColor(0.f, 1.f, 0.f, 0.25f)) .Font(RenderFont) .ColorAndOpacity(Item->LogColor) .ToolTip( SNew(SToolTip) [ // Apart from Text/Font, this is a copy-paste from SToolTip SNew(STextBlock) .Text(FText::FromString(RenderText)) .Font(RenderFont) .ColorAndOpacity(FSlateColor::UseForeground()) .WrapTextAt_Static(&SToolTip::GetToolTipWrapWidth) ] ) ]
```

<a id="sym-535929"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca1002

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 736 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca1002()
```

Лямбда AST · строки 736–743

```
735 Захват лямбды — [&]
737 Объявляет — FMenuBuilder MenuBuilder(true, LogWidgetCommands);
739 Вызывает MenuBuilder.AddMenuEntry(FLogWidgetCommands::Get().CopyLogLines)
740 Вызывает MenuBuilder.AddMenuEntry(FLogWidgetCommands::Get().FindLogText)
742 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-535930"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca1102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 781 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca1102()
```

Лямбда AST · строки 781–804

```
780 Захват лямбды — [&]
782 Объявляет — TSharedPtr<FLogTabInfo> ActiveTab = GetActiveTabInfo();
784 Перебор — for (TSharedPtr<SWidget>& CurWidget : ActiveTab->FindWidgets)
786   Вызывает CurWidget->SetVisibility(EVisibility::Collapsed)
789 Если (bAutoScroll)
791   Вызывает ScrollToEnd(ActiveTab.ToSharedRef())
794 Если (ActiveTab->bHighlightFind)
796   Вызывает UpdateFindHighlight(ActiveTab, false)
798 Иначе
800   Вызывает ActiveTab->LogListView->RequestListRefresh()
803 Возвращает FReply::Handled()
```

<a id="sym-535931"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca1202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 840 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca1202()
```

Лямбда AST · строки 840–846

```
839 Захват лямбды — [&]
841 Объявляет — auto ActiveTabInfo = GetActiveTabInfo();
842 Вызывает ScrollToText(ActiveTabInfo.ToSharedRef(), ActiveTabInfo->FindBox->GetText().ToString(), true)
845 Возвращает FReply::Handled()
```

<a id="sym-535932"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca1302

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 864 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca1302()
```

Лямбда AST · строки 864–869

```
863 Захват лямбды — [&]
865 Объявляет — auto ActiveTabInfo = GetActiveTabInfo();
866 Вызывает ScrollToText(ActiveTabInfo.ToSharedRef(), ActiveTabInfo->FindBox->GetText().ToString())
868 Возвращает FReply::Handled()
```

<a id="sym-535933"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca1402

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 896 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca1402(ECheckBoxState NewHighlightState)
```

Лямбда AST · строки 896–903

```
895 Захват лямбды — [&]
897 Объявляет — TSharedPtr<FLogTabInfo> ActiveTab = GetActiveTabInfo();
898 Объявляет — bool bHighlight = (NewHighlightState == ECheckBoxState::Checked);
900 Записывает в ActiveTab->bHighlightFind значение bHighlight
902 Вызывает UpdateFindHighlight(ActiveTab, bHighlight, ActiveTab->LastFind)
```

<a id="sym-535934"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca1502

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 935 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca1502(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 935–942

```
934 Захват лямбды — [&]
936 Если (InCommitType == ETextCommit::OnEnter)
938   Объявляет — auto ActiveTabInfo = GetActiveTabInfo();
939   Вызывает ScrollToText(ActiveTabInfo.ToSharedRef(), InText.ToString(), ActiveTabInfo->bLastFindWasUp)
```

<a id="sym-535935"></a>

## SLogWidget::SpawnLogTab::__anone643d5ca1602

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 983 · function

```
SLogWidget::SpawnLogTab::__anone643d5ca1602(const TSharedRef<SWidget>& InWidget)
```

Лямбда AST · строки 983–996

```
982 Захват лямбды — [&ReturnVal]
984 Объявляет — bool bFound = false;
986 Если (InWidget->GetType() == FName(TEXT("SButton")))
988   Объявляет — TSharedRef<SButton> CurButton = StaticCastSharedRef<SButton>(InWidget);
989   Объявляет — const FButtonStyle* ButtonStyle = GET_PRIVATE(SButton, CurButton, Style);
990   Объявляет — const FDockTabStyle& CurTabStyle = CALL_PROTECTED(SDockTab, ReturnVal, GetCurrentStyle)();
992   Записывает в bFound значение ButtonStyle == &CurTabStyle.CloseButtonStyle
995 Возвращает bFound
```

<a id="sym-535936"></a>

## SLogWidget::GetActiveTabInfo

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1008 · function

```
TSharedPtr<FLogTabInfo> SLogWidget::GetActiveTabInfo() const
```

AST · строки 1008–1024

```
1010 Объявляет — TSharedPtr<FLogTabInfo> ReturnVal = NULL;
1012 Перебор — for (auto CurTabInfo : LogTabs)
1014   Объявляет — TSharedPtr<SDockTab> CurTab = CurTabInfo->TabWidget.Pin();
1016   Если (CurTab.IsValid() && CurTab->IsForeground())
1018     Записывает в ReturnVal значение CurTabInfo
1019     Выходит из ближайшего цикла или switch — break;
1023 Возвращает ReturnVal
```

<a id="sym-535937"></a>

## SLogWidget::AddLine

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1027 · function

```
void SLogWidget::AddLine(ELogType InLogType,TSharedRef<FString> LogLine,FSlateColor LogColor,bool bTakeTabFocus)
```

AST · строки 1027–1101

```
1030 Объявляет — TSharedRef<FLogLine> CurLogEntry = MakeShareable(new FLogLine(InLogType, LogLine, LogColor));
1033 Вызывает LogLines.Add(CurLogEntry)
1035 Объявляет — TSharedPtr<FLogTabInfo> ActiveTab = GetActiveTabInfo();
1037 Объявляет — auto MatchesTabFilter = [&](const TSharedPtr<FLogTabInfo>& InTab) { return InTab->Filter == ELogType::All || !!(InTab->Filter & InLogType); };
1043 Объявляет — bool bLineInTabFocus = ActiveTab.IsValid() && MatchesTabFilter(ActiveTab);
1044 Объявляет — TSharedPtr<FLogTabInfo> FocusTab = nullptr;
1047 Перебор — for (TSharedRef<FLogTabInfo>& CurTabInfo : LogTabs)
1049   Если (MatchesTabFilter(CurTabInfo))
1052     Если (!CurTabInfo->bTabOpen && LogTabManager.IsValid())
1054       Вызывает LogTabManager->TryInvokeTab(CurTabInfo->TabIdName)
1057       Вызывает LogTabManager->TryInvokeTab(ActiveTab->TabIdName)
1059       Записывает в CurTabInfo->bTabOpen значение true
1063     Если (bTakeTabFocus && !bLineInTabFocus)
1065       Если (CurTabInfo != ActiveTab && (!FocusTab.IsValid() || CurTabInfo->Priority < FocusTab->Priority))
1067         Записывает в FocusTab значение CurTabInfo
1072     Вызывает CurTabInfo->TabLogLines.Add(CurLogEntry)
1075     Объявляет — auto CurLogListView = CurTabInfo->LogListView;
1077     Если (bAutoScroll && CanAutoScroll(CurTabInfo))
1079       Вызывает CurLogListView->RequestScrollIntoView(CurLogEntry)
1082     Объявляет — FString HighlightFindStr = (CurTabInfo->bHighlightFind && CurTabInfo->FindBox->GetVisibility() != EVisibility::Collapsed) ? CurTabInfo->LastFind : TEXT("");
1085     Если (HighlightFindStr.Len() > 0 && LogLine->Contains(HighlightFindStr))
1087       Вызывает UpdateFindHighlight(CurTabInfo, true, CurTabInfo->LastFind)
1089     Иначе
1091       Вызывает CurLogListView->RequestListRefresh()
1097 Если (FocusTab.IsValid() && LogTabManager.IsValid())
1099   Вызывает LogTabManager->TryInvokeTab(FocusTab->TabIdName)
```

<a id="sym-535938"></a>

## SLogWidget::AddLine::__anone643d5ca1702

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1039 · function

```
SLogWidget::AddLine::__anone643d5ca1702(const TSharedPtr<FLogTabInfo>& InTab)
```

Лямбда AST · строки 1039–1041

```
1038 Захват лямбды — [&]
1040 Возвращает InTab->Filter == ELogType::All || !!(InTab->Filter & InLogType)
```

<a id="sym-535939"></a>

## SLogWidget::OnSuspendStateChanged

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1104 · function

```
void SLogWidget::OnSuspendStateChanged(ESuspendState InSuspendState)
```

AST · строки 1104–1117

```
1106 Если (SuspendButtonText.IsValid())
1108   Если (InSuspendState == ESuspendState::Active)
1110     Вызывает SuspendButtonText->SetText(NSLOCTEXT("SLogWidget", "SUSPEND", "SUSPEND"))
1112   Иначе
1112     Если (InSuspendState == ESuspendState::Suspended)
1114       Вызывает SuspendButtonText->SetText(NSLOCTEXT("SLogWidget", "RESUME", "RESUME"))
```

<a id="sym-535940"></a>

## SLogWidget::OnKeyDown

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1119 · function

```
FReply SLogWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1119–1130

```
1121 Объявляет — FReply ReturnVal = FReply::Unhandled();
1124 Если (LogWidgetCommands.IsValid() && LogWidgetCommands->ProcessCommandBindings(InKeyEvent))
1126   Записывает в ReturnVal значение FReply::Handled()
1129 Возвращает ReturnVal
```

<a id="sym-535941"></a>

## SLogWidget::OnCopy

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1132 · function

```
void SLogWidget::OnCopy()
```

AST · строки 1132–1165

```
1134 Объявляет — TSharedPtr<FLogTabInfo> ActiveTabInfo = GetActiveTabInfo();
1136 Если (ActiveTabInfo.IsValid())
1138   Объявляет — TArray<TSharedRef<FLogLine>> SelectedLines = ActiveTabInfo->LogListView->GetSelectedItems();
1140   Если (SelectedLines.Num())
1143     Вызывает SelectedLines.Sort( [&ActiveTabInfo](const TSharedRef<FLogLine>& A, const TSharedRef<FLogLine>& B) { return ActiveTabInfo->TabLogLines.IndexOfByKey(A) < ActiveTabInfo->TabLogLines.IndexOfByKey(B); })
1150     Объявляет — FString CopiedLines;
1152     Цикл — for (int i=0; i<SelectedLines.Num(); i++)
1154       Обновляет CopiedLines операцией += с SelectedLines[i]->LogLine.Get()
1156       Если (i < SelectedLines.Num()-1)
1158         Обновляет CopiedLines операцией += с LINE_TERMINATOR
1162     Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopiedLines)
```

<a id="sym-535942"></a>

## SLogWidget::OnCopy::__anone643d5ca1802

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1145 · function

```
SLogWidget::OnCopy::__anone643d5ca1802(const TSharedRef<FLogLine>& A, const TSharedRef<FLogLine>& B)
```

Лямбда AST · строки 1145–1147

```
1144 Захват лямбды — [&ActiveTabInfo]
1146 Возвращает ActiveTabInfo->TabLogLines.IndexOfByKey(A) < ActiveTabInfo->TabLogLines.IndexOfByKey(B)
```

<a id="sym-535943"></a>

## SLogWidget::CanCopy

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1167 · function

```
bool SLogWidget::CanCopy() const
```

AST · строки 1167–1179

```
1169 Объявляет — bool bReturnVal = false;
1171 Объявляет — TSharedPtr<FLogTabInfo> ActiveTabInfo = GetActiveTabInfo();
1173 Если (ActiveTabInfo.IsValid() && ActiveTabInfo->LogListView.IsValid() && ActiveTabInfo->LogListView->GetNumItemsSelected() > 0)
1175   Записывает в bReturnVal значение true
1178 Возвращает bReturnVal
```

<a id="sym-535944"></a>

## SLogWidget::OnFind

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1181 · function

```
void SLogWidget::OnFind()
```

AST · строки 1181–1211

```
1183 Объявляет — TSharedPtr<FLogTabInfo> ActiveTabInfo = GetActiveTabInfo();
1185 Если (ActiveTabInfo.IsValid())
1188   Перебор — for (auto CurFindWidget : ActiveTabInfo->FindWidgets)
1190     Если (CurFindWidget.IsValid())
1192       Вызывает CurFindWidget->SetVisibility(EVisibility::Visible)
1197   Если (ActiveTabInfo->FindErrorLabel->GetVisibility() != EVisibility::Collapsed)
1199     Вызывает ActiveTabInfo->FindErrorLabel->SetVisibility(EVisibility::Collapsed)
1202   Объявляет — FString HighlightFindStr = ActiveTabInfo->bHighlightFind ? ActiveTabInfo->LastFind : TEXT("");
1204   Если (HighlightFindStr.Len() > 0)
1206     Вызывает UpdateFindHighlight(ActiveTabInfo, true, ActiveTabInfo->LastFind)
1209   Вызывает FSlateApplication::Get().SetKeyboardFocus(ActiveTabInfo->FindBox)
```

<a id="sym-535945"></a>

## SLogWidget::CanFind

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1213 · function

```
bool SLogWidget::CanFind() const
```

AST · строки 1213–1220

```
1215 Объявляет — bool bReturnVal = false;
1217 Записывает в bReturnVal значение GetActiveTabInfo().IsValid()
1219 Возвращает bReturnVal
```

<a id="sym-535946"></a>

## SLogWidget::ScrollToEnd

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1222 · function

```
void SLogWidget::ScrollToEnd(TSharedRef<FLogTabInfo> InTab)
```

AST · строки 1222–1232

```
1224 Объявляет — auto CurLogListView = InTab->LogListView;
1225 Объявляет — auto& CurTabLogLines = InTab->TabLogLines;
1227 Если (CurLogListView.IsValid() && CurTabLogLines.Num() > 0)
1229   Вызывает CurLogListView->RequestScrollIntoView(CurTabLogLines[CurTabLogLines.Num()-1])
1230   Вызывает CurLogListView->RequestListRefresh()
```

<a id="sym-535947"></a>

## SLogWidget::ScrollToText

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1234 · function

```
void SLogWidget::ScrollToText(TSharedRef<FLogTabInfo> InTab,FString FindText,bool bSearchUp)
```

AST · строки 1234–1335

```
1236 Объявляет — auto CurLogListView = InTab->LogListView;
1237 Объявляет — auto& CurTabLogLines = InTab->TabLogLines;
1239 Записывает в InTab->LastFind значение FindText
1241 Если (CurLogListView.IsValid() && CurTabLogLines.Num() > 0)
1243   Объявляет — int32 FindStartIdx = INDEX_NONE;
1244   Объявляет — TArray<TSharedRef<FLogLine>> SelectedLines = CurLogListView->GetSelectedItems();
1246   Если (SelectedLines.Num() > 0)
1248     Записывает в FindStartIdx значение CurTabLogLines.IndexOfByKey(SelectedLines[0])
1250   Иначе
1250     Если (bSearchUp)
1252       Записывает в FindStartIdx значение CurTabLogLines.Num()-1
1254     Иначе
1256       Записывает в FindStartIdx значение 0
1260   Объявляет — int32 SearchDir = (bSearchUp ? -1 : 1);
1261   Объявляет — int32 FoundIdx = INDEX_NONE;
1262   Объявляет — bool bSearchWrapped = false;
1264   Цикл — for (int32 i=FindStartIdx + SearchDir; true; i += SearchDir)
1267     Если (i < 0 || i >= CurTabLogLines.Num())
1269       Записывает в i значение (bSearchUp ? CurTabLogLines.Num()-1 : 0)
1270       Записывает в bSearchWrapped значение true
1274     Если (i == FindStartIdx)
1276       Выходит из ближайшего цикла или switch — break;
1279     Если (CurTabLogLines[i]->LogLine->Contains(FindText))
1281       Записывает в FoundIdx значение i
1282       Выходит из ближайшего цикла или switch — break;
1286   Если (FoundIdx != INDEX_NONE)
1288     Вызывает CurLogListView->SetSelection(CurTabLogLines[FoundIdx], ESelectInfo::OnKeyPress)
1289     Вызывает CurLogListView->RequestScrollIntoView(CurTabLogLines[FoundIdx])
1291     Если (!InTab->bHighlightFind)
1293       Вызывает CurLogListView->RequestListRefresh()
1297   Если (InTab->bHighlightFind)
1299     Вызывает UpdateFindHighlight(InTab, true, FindText)
1304   Объявляет — TSharedPtr<SBorder> ErrorLabel = InTab->FindErrorLabel;
1306   Если (FoundIdx == INDEX_NONE || bSearchWrapped)
1308     Объявляет — TSharedPtr<STextBlock> ErrorText = InTab->FindErrorText;
1310     Если (FoundIdx == INDEX_NONE)
1312       Вызывает ErrorText->SetText(FText::FromString(TEXT("Failed to find text.")))
1314     Иначе
1314       Если (bSearchUp)
1316         Вызывает ErrorText->SetText(FText::FromString(TEXT("Searched past top of list. Starting again from bottom.")))
1318       Иначе
1320         Вызывает ErrorText->SetText(FText::FromString(TEXT("Searched past bottom of list. Starting again from top.")))
1323     Вызывает ErrorLabel->SetBorderBackgroundColor(FLinearColor(1.f, 1.f, 1.f, 1.f))
1324     Вызывает ErrorLabel->SetColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f))
1325     Вызывает ErrorLabel->SetVisibility(EVisibility::HitTestInvisible)
1328   Иначе
1330     Вызывает ErrorLabel->SetVisibility(EVisibility::Collapsed)
1333   Записывает в InTab->bLastFindWasUp значение bSearchUp
```

<a id="sym-535948"></a>

## SLogWidget::CanAutoScroll

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1337 · function

```
bool SLogWidget::CanAutoScroll(TSharedPtr<FLogTabInfo> InTab)
```

AST · строки 1337–1351

```
1339 Объявляет — bool bReturnVal = true;
1341 Если (InTab.IsValid())
1344   Если (InTab->FindBox.IsValid() && InTab->FindBox->GetVisibility() != EVisibility::Collapsed)
1346     Записывает в bReturnVal значение false
1350 Возвращает bReturnVal
```

<a id="sym-535949"></a>

## SLogWidget::UpdateFindHighlight

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1353 · function

```
void SLogWidget::UpdateFindHighlight(TSharedPtr<FLogTabInfo> InTab,bool bHighlight,FString HighlightText)
```

AST · строки 1353–1379

```
1355 Если (!bHighlight || HighlightText.Len() == 0)
1357   Перебор — for (TSharedRef<FLogLine>& CurLine : InTab->TabLogLines)
1359     Вызывает CurLine->LogHighlight.Empty()
1362 Иначе
1364   Перебор — for (TSharedRef<FLogLine>& CurLine : InTab->TabLogLines)
1366     Если (CurLine->LogLine->Contains(HighlightText))
1368       Записывает в CurLine->LogHighlight значение HighlightText
1370     Иначе
1372       Вызывает CurLine->LogHighlight.Empty()
1377 Вызывает InTab->LogListView->RebuildList()
1378 Вызывает InTab->LogListView->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-535950"></a>

## SLogWidget::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWidget.cpp, строка 1381 · function

```
void SLogWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1381–1409

```
1383 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1385 Объявляет — TSharedPtr<FLogTabInfo> CurActiveTab = GetActiveTabInfo();
1387 Если (CurActiveTab.IsValid())
1389   Объявляет — TSharedPtr<SBorder> ActiveFindLabel = CurActiveTab->FindErrorLabel;
1391   Если (ActiveFindLabel.IsValid() && ActiveFindLabel->GetVisibility() != EVisibility::Collapsed)
1393     Объявляет — const float FadeDuration = 2.f;
1394     Объявляет — FLinearColor CurColor = CALL_PROTECTED(SBorder, ActiveFindLabel, GetBorderBackgroundColor)().GetSpecifiedColor();
1396     Обновляет CurColor.A операцией -= с (InDeltaTime / FadeDuration)
1398     Если (CurColor.A > 0.1f)
1400       Вызывает ActiveFindLabel->SetBorderBackgroundColor(CurColor)
1401       Вызывает ActiveFindLabel->SetColorAndOpacity(CurColor)
1403     Иначе
1405       Вызывает ActiveFindLabel->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-535951"></a>

## SLogWindow::Construct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWindow.cpp, строка 6 · function

```
void SLogWindow::Construct(const FArguments & InArgs,FString InTitle,float WindowPosX,float WindowPosY,float WindowWidth,float WindowHeight)
```

AST · строки 6–28

```
9 Вызывает SWindow::Construct(SWindow::FArguments() .ClientSize(FVector2D(WindowWidth, WindowHeight)) .ScreenPosition(FVector2D(WindowPosX, WindowPosY)) .Title(FText::FromString(InTitle)) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::None) [ SAssignNew(LogWidget, SLogWidget) .bStatusWidget(InArgs._bStatusWindow) .ExpectedFilters(InArgs._ExpectedFilters) ])
22 Объявляет — FVector2D OversizeSize = GetWindowSizeFromClientSize(FVector2D(WindowWidth, WindowHeight));
24 Вызывает Resize(FVector2D(WindowWidth - (OversizeSize.X - WindowWidth), WindowHeight - (OversizeSize.Y - WindowHeight)))
26 Вызывает SetOnWindowClosed(FOnWindowClosed::CreateSP(this, &SLogWindow::NotifyWindowClosed))
27 Вызывает SetOnWindowMoved(FOnWindowMoved::CreateSP(this, &SLogWindow::NotifyWindowMoved))
```

<a id="sym-535952"></a>

## SLogWindow::NotifyWindowClosed

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWindow.cpp, строка 30 · function

```
void SLogWindow::NotifyWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

Передаёт управление MultiOnWindowClosed.Broadcast с аргументами ClosedWindow. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает MultiOnWindowClosed.Broadcast(ClosedWindow)
```

<a id="sym-535953"></a>

## SLogWindow::NotifyWindowMoved

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UI/SLogWindow.cpp, строка 35 · function

```
void SLogWindow::NotifyWindowMoved(const TSharedRef<SWindow> & MovedWindow)
```

AST · строки 35–42

```
38 Если (bHasEverBeenShown)
40   Записывает в bHasMoved значение true
```

<a id="sym-535954"></a>

## FUnitLogInterface::GetUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitLogging.cpp, строка 24 · function

```
UUnitTest * FUnitLogInterface::GetUnitTest()
```

AST · строки 24–38

```
26 Объявляет — UUnitTest* ReturnVal = nullptr;
28 Перебор — for (UUnitTest* CurUnitTest : UUnitTestManager::Get()->ActiveUnitTests)
30   Если (CurUnitTest == this)
32     Записывает в ReturnVal значение CurUnitTest
33     Выходит из ближайшего цикла или switch — break;
37 Возвращает ReturnVal
```

<a id="sym-535955"></a>

## GetUnitTaskPriority

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTask.cpp, строка 12 · function

```
int32 GetUnitTaskPriority(EUnitTaskFlags InFlags)
```

AST · строки 12–49

```
14 Объявляет — int32 ReturnVal = 0;
16 Операция — static_assert(EUnitTaskFlags::PriorityMask_Six == EUnitTaskFlags::PriorityMask_MAX, "Missing an EUnitTaskFlags entry.");
18 Если (!!(InFlags & EUnitTaskFlags::PriorityMask_Six))
20   Записывает в ReturnVal значение 6
22 Иначе
22   Если (!!(InFlags & EUnitTaskFlags::PriorityMask_Five))
24     Записывает в ReturnVal значение 5
26   Иначе
26     Если (!!(InFlags & EUnitTaskFlags::PriorityMask_Four))
28       Записывает в ReturnVal значение 4
30     Иначе
30       Если (!!(InFlags & EUnitTaskFlags::PriorityMask_Three))
32         Записывает в ReturnVal значение 3
34       Иначе
34         Если (!!(InFlags & EUnitTaskFlags::PriorityMask_Two))
36           Записывает в ReturnVal значение 2
38         Иначе
38           Если (InFlags == EUnitTaskFlags::PriorityMask_One)
40             Записывает в ReturnVal значение 1
42           Иначе
45             Вызывает check(false)
48 Возвращает ReturnVal
```

<a id="sym-535956"></a>

## UUnitTask::UUnitTask

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTask.cpp, строка 56 · function

```
UUnitTask::UUnitTask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 56–63

```
57 Инициализирует — : Super(ObjectInitializer) , FUnitLogRedirect() , UnitTaskFlags(EUnitTaskFlags::None) , Owner(nullptr) , bStarted(false)
62 Пустое тело функции.
```

<a id="sym-535957"></a>

## UUnitTask::Attach

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTask.cpp, строка 65 · function

```
void UUnitTask::Attach(UUnitTest * InOwner)
```

AST · строки 65–74

```
67 Вызывает check(Owner == nullptr)
69 Записывает в Owner значение InOwner
71 Вызывает SetInterface(Owner)
73 Вызывает ValidateUnitTaskSettings()
```

<a id="sym-535958"></a>

## UUnitTask::ValidateUnitTaskSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTask.cpp, строка 76 · function

```
void UUnitTask::ValidateUnitTaskSettings()
```

AST · строки 76–109

```
81 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::BlockUnitTest) || !(UnitTaskFlags & EUnitTaskFlags::RequireServer))
84 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::BlockUnitTest) || !(UnitTaskFlags & EUnitTaskFlags::RequireMinClient))
87 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::BlockUnitTest) || !(UnitTaskFlags & EUnitTaskFlags::BlockMinClient))
90 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::RequireServer) || Cast<UClientUnitTest>(Owner) != nullptr)
93 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::RequireMinClient) || Cast<UClientUnitTest>(Owner) != nullptr)
96 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::BlockMinClient) || Cast<UClientUnitTest>(Owner) != nullptr)
99 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::RequireMinClient) || !(UnitTaskFlags & EUnitTaskFlags::BlockMinClient))
102 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::AlterMinClient) || !(UnitTaskFlags & EUnitTaskFlags::RequireMinClient))
105 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::AlterMinClient) || !(UnitTaskFlags & EUnitTaskFlags::BlockUnitTest))
108 Вызывает UNIT_ASSERT(!(UnitTaskFlags & EUnitTaskFlags::AlterMinClient) || !(UnitTaskFlags & EUnitTaskFlags::BlockMinClient))
```

<a id="sym-535959"></a>

## UUnitTask::TriggerFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTask.cpp, строка 112 · function

```
void UUnitTask::TriggerFailure(FString Reason)
```

AST · строки 112–117

```
114 Вызывает check(Owner != nullptr)
116 Вызывает Owner->NotifyUnitTaskFailure(this, Reason)
```

<a id="sym-535960"></a>

## UUnitTask::ResetTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTask.cpp, строка 119 · function

```
void UUnitTask::ResetTimeout(FString ResetReason,bool bResetConnTimeout,uint32 MinDuration)
```

AST · строки 119–125

```
121 Если (Owner != nullptr)
123   Вызывает Owner->ResetTimeout(ResetReason, bResetConnTimeout, MinDuration)
```

<a id="sym-535961"></a>

## GetUnitTestResetStageName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 28 · function

```
FString GetUnitTestResetStageName(EUnitTestResetStage Stage)
```

AST · строки 28–44

```
30 Операция — #define EUTRS_CASE(x) case EUnitTestResetStage::x : return TEXT(#x)
32 Выбор ветви — switch(Stage)
34   Вызывает EUTRS_CASE(None)
35   Вызывает EUTRS_CASE(FullReset)
36   Вызывает EUTRS_CASE(ResetConnection)
37   Вызывает EUTRS_CASE(ResetExecute)
39   Ветка default
40     Возвращает FString::Printf(TEXT("Unknown: %i"), (uint32)Stage)
43 Операция — #undef EUTRS_CASE
```

<a id="sym-535962"></a>

## UUnitTestBase::UUnitTestBase

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 51 · function

```
UUnitTestBase::UUnitTestBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–55

```
52 Инициализирует — : Super(ObjectInitializer) , FUnitLogInterface()
54 Пустое тело функции.
```

<a id="sym-535963"></a>

## UUnitTestBase::StartUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 57 · function

```
bool UUnitTestBase::StartUnitTest()
```

AST · строки 57–68

```
59 Объявляет — bool bReturnVal = false;
61 Вызывает UNIT_EVENT_BEGIN(this)
63 Записывает в bReturnVal значение UTStartUnitTest()
65 Операция — UNIT_EVENT_END
67 Возвращает bReturnVal
```

<a id="sym-535964"></a>

## UUnitTest::UUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 75 · function

```
UUnitTest::UUnitTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 75–109

```
76 Инициализирует — : Super(ObjectInitializer) , UnitTestName() , UnitTestType() , UnitTestDate(FDateTime::MinValue()) , UnitTestBugTrackIDs() , UnitTestCLs() , bWorkInProgress(false) , bUnreliable(false) , bObsolete(false) , ExpectedResult() , UnitTestTimeout(0) , PeakMemoryUsage(0) , TimeToPeakMem(0.0f) , LastExecutionTime(0.0f) , LastNetTick(0.0) , CurrentMemoryUsage(0) , StartTime(0.0) , TimeoutExpire(0.0) , LastTimeoutReset(0.0) , LastTimeoutResetEvent() , bDeveloperMode(false) , bFirstTimeStats(false) , UnitTasks() , UnitTaskState(EUnitTaskFlags::None) , bCompleted(false) , VerificationState(EUnitTestVerification::Unverified) , bVerificationLogged(false) , bAborted(false) , LogWindow() , StatusLogSummary() , UnitLog() , UnitLogDir()
108 Пустое тело функции.
```

<a id="sym-535965"></a>

## UUnitTest::ValidateUnitTestSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 111 · function

```
bool UUnitTest::ValidateUnitTestSettings(bool bCDOCheck)
```

AST · строки 111–136

```
113 Объявляет — bool bSuccess = true;
116 Вызывает UNIT_ASSERT(ExpectedResult.Num() > 0)
119 Объявляет — TArray<EUnitTestVerification> ExpectedResultList;
121 Вызывает ExpectedResult.GenerateValueArray(ExpectedResultList)
124 Вызывает UNIT_ASSERT(!ExpectedResultList.Contains(EUnitTestVerification::VerifiedUnreliable) || bUnreliable)
129 Вызывает UNIT_ASSERT(!ExpectedResultList.Contains(EUnitTestVerification::VerifiedNeedsUpdate))
133 Вызывает UNIT_ASSERT(UnitTestTimeout > 0)
135 Возвращает bSuccess
```

<a id="sym-535966"></a>

## UUnitTest::AddTask

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 138 · function

```
void UUnitTest::AddTask(UUnitTask * InTask)
```

AST · строки 138–159

```
140 Вызывает check(!HasStarted())
142 Объявляет — int32 InsertIdx = 0;
143 Объявляет — int32 CurPriority = GetUnitTaskPriority(InTask->GetUnitTaskFlags());
146 Цикл — for (int32 CurIdx = UnitTasks.Num()-1; CurIdx >= 0; CurIdx--)
148   Если (CurPriority >= GetUnitTaskPriority(UnitTasks[CurIdx]->GetUnitTaskFlags()))
150     Записывает в InsertIdx значение CurIdx + 1
151     Выходит из ближайшего цикла или switch — break;
155 Вызывает UnitTasks.InsertUninitialized(InsertIdx)
156 Записывает в UnitTasks[InsertIdx] значение InTask
158 Вызывает InTask->Attach(this)
```

<a id="sym-535967"></a>

## UUnitTest::UTStartUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 161 · function

```
bool UUnitTest::UTStartUnitTest()
```

AST с фрагментами · строки 161–207

```
163 Объявляет — bool bSuccess = false;
165 Вызывает InitializeLogs()
167 Записывает в StartTime значение FPlatformTime::Seconds()
169 Если (bWorkInProgress)
171   Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("WARNING: Unit test marked as 'work in progress', not included in automated tests."))
174 Если (bObsolete)
176   Вызывает UNIT_LOG(ELogType::StatusError, TEXT("Unit test marked as 'obsolete', and will most likely fail."))
179 Если (UnitEnv != nullptr)
181   Записывает в UnitTestTimeout значение FMath::Max(UnitTestTimeout, UnitEnv->GetDefaultUnitTestTimeout())
184 Объявляет — bool bBlocked = IsTaskBlocking(EUnitTaskFlags::BlockUnitTest);
186 Если (bBlocked)
188   Записывает в bSuccess значение true
190   Обновляет UnitTaskState операцией |= с EUnitTaskFlags::BlockUnitTest
192 Иначе
194   Записывает в bSuccess значение ExecuteUnitTest()
196   Если (bSuccess)
198     Вызывает ResetTimeout(TEXT("StartUnitTest"))
200   Иначе
202     Вызывает CleanupUnitTest()
206 Возвращает bSuccess
```

<a id="sym-535968"></a>

## UUnitTest::AbortUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 209 · function

```
void UUnitTest::AbortUnitTest()
```

AST · строки 209–216

```
211 Записывает в bAborted значение true
213 Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("Aborting unit test execution"))
215 Вызывает EndUnitTest()
```

<a id="sym-535969"></a>

## UUnitTest::EndUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 218 · function

```
void UUnitTest::EndUnitTest()
```

AST · строки 218–245

```
220 Если (!bAborted)
223   Записывает в LastExecutionTime значение (float)(FPlatformTime::Seconds() - StartTime)
224   Вызывает SaveConfig()
226   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Execution time: %f seconds"), LastExecutionTime)
230 Если (bAborted && IsFirstTimeStats())
232   Записывает в PeakMemoryUsage значение 0
234   Вызывает SaveConfig()
238 Вызывает CleanupUnitTest()
239 Записывает в bCompleted значение true
241 Если (GUnitTestManager != nullptr)
243   Вызывает GUnitTestManager->NotifyUnitTestComplete(this, bAborted)
```

<a id="sym-535970"></a>

## UUnitTest::CleanupUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 247 · function

```
void UUnitTest::CleanupUnitTest(EUnitTestResetStage ResetStage)
```

AST · строки 247–286

```
249 Если (ResetStage <= EUnitTestResetStage::FullReset)
251   Перебор — for (UUnitTask* CurTask : UnitTasks)
253     Вызывает CurTask->Cleanup()
256   Вызывает UnitTasks.Empty()
261 Если (ResetStage == EUnitTestResetStage::None)
263   Если (GUnitTestManager != nullptr)
265     Вызывает GUnitTestManager->NotifyUnitTestCleanup(this)
267   Иначе
270     Вызывает MarkAsGarbage()
273 Иначе
275   Записывает в TimeoutExpire значение 0.0
276   Записывает в LastTimeoutReset значение 0.0
277   Записывает в LastTimeoutResetEvent значение TEXT("")
279   Записывает в UnitTaskState значение EUnitTaskFlags::None
281   Записывает в bCompleted значение false
282   Записывает в VerificationState значение EUnitTestVerification::Unverified
283   Записывает в bVerificationLogged значение false
284   Записывает в bAborted значение false
```

<a id="sym-535971"></a>

## UUnitTest::ResetUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 288 · function

```
void UUnitTest::ResetUnitTest(EUnitTestResetStage ResetStage)
```

AST с фрагментами · строки 288–310

```
290 Вызывает check(ResetStage != EUnitTestResetStage::None)
292 Если (CanResetUnitTest())
294   Если (ResetStage > EUnitTestResetStage::FullReset)
296     Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("Resetting unit test to stage '%s'."), *GetUnitTestResetStageName(ResetStage))
298   Иначе
300     Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("Resetting unit test."))
304   Вызывает CleanupUnitTest(ResetStage)
306 Иначе
308   Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("Unit test does not support resetting."))
```

<a id="sym-535972"></a>

## UUnitTest::InitializeLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 312 · function

```
void UUnitTest::InitializeLogs()
```

AST · строки 312–336

```
314 Если (UnitLogDir.IsEmpty())
316   Записывает в UnitLogDir значение UUnitTestManager::Get()->GetBaseUnitLogDir() + GetUnitTestName()
318   Если (FPaths::DirectoryExists(UnitLogDir))
320     Объявляет — uint32 UnitTestNameCount = 1;
322     Цикл — for (; FPaths::DirectoryExists(UnitLogDir + FString::Printf(TEXT("_%i"), UnitTestNameCount)); UnitTestNameCount++)
324       Вызывает UNIT_ASSERT(UnitTestNameCount < 16384)
327     Обновляет UnitLogDir операцией += с FString::Printf(TEXT("_%i"), UnitTestNameCount)
330   Обновляет UnitLogDir операцией += с TEXT("/")
332   Вызывает IFileManager::Get().MakeDirectory(*UnitLogDir)
334   Записывает в UnitLog значение MakeUnique<FOutputDeviceFile>(*(UnitLogDir + GetUnitTestName() + TEXT(".log")))
```

<a id="sym-535973"></a>

## UUnitTest::NotifyLocalLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 338 · function

```
void UUnitTest::NotifyLocalLog(ELogType InLogType,const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 338–407

```
340 Если (LogWindow.IsValid())
342   Объявляет — TSharedPtr<SLogWidget>& LogWidget = LogWindow->LogWidget;
344   Объявляет — ELogType LogOrigin = (InLogType & ELogType::OriginMask);
346   Если (LogOrigin != ELogType::None && !(LogOrigin & ELogType::OriginVoid))
348     Если (UnitLog.IsValid() && Verbosity != ELogVerbosity::SetColor)
350       Если (!!(LogOrigin & ELogType::OriginNet))
352         Вызывает NUTUtil::SpecialLog(UnitLog.Get(), TEXT("[NET]"), Data, Verbosity, Category)
354       Иначе
356         Вызывает UnitLog->Serialize(Data, Verbosity, Category)
360     Если (LogWidget.IsValid())
362       Если (Verbosity == ELogVerbosity::SetColor)
366       Иначе
368         Объявляет — FString LogLine = FOutputDeviceHelper::FormatLogLine(Verbosity, Category, Data, GPrintLogTimes);
369         Объявляет — FSlateColor CurLogColor = FSlateColor::UseForeground();
372         Если (!!(LogOrigin & ELogType::OriginUnitTest))
374           Если (LogColor.IsColorSpecified())
376             Записывает в CurLogColor значение LogColor
378           Иначе
380             Записывает в CurLogColor значение FLinearColor(0.25f, 0.25f, 0.25f)
385         Если (!!(LogOrigin & ELogType::OriginNet))
387           Записывает в LogLine значение FString(TEXT("[NET]")) + LogLine
391         Если (Verbosity == ELogVerbosity::Error)
393           Записывает в CurLogColor значение FLinearColor(1.f, 0.f, 0.f)
395         Иначе
395           Если (Verbosity == ELogVerbosity::Warning)
397             Записывает в CurLogColor значение FLinearColor(1.f, 1.f, 0.f)
400         Объявляет — bool bRequestFocus = !!(LogOrigin & ELogType::FocusMask);
402         Вызывает LogWidget->AddLine(InLogType, MakeShareable(new FString(LogLine)), CurLogColor, bRequestFocus)
```

<a id="sym-535974"></a>

## UUnitTest::NotifyStatusLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 409 · function

```
void UUnitTest::NotifyStatusLog(ELogType InLogType,const TCHAR * Data)
```

AST · строки 409–412

```
411 Вызывает StatusLogSummary.Add(MakeShareable(new FUnitStatusLog(InLogType, FString(Data))))
```

<a id="sym-535975"></a>

## UUnitTest::IsConnectionLogSource

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 414 · function

```
bool UUnitTest::IsConnectionLogSource(UNetConnection * InConnection)
```

AST · строки 414–428

```
416 Объявляет — bool bReturnVal = false;
418 Перебор — for (UUnitTask* CurTask : UnitTasks)
420   Если (CurTask->IsConnectionLogSource(InConnection))
422     Записывает в bReturnVal значение true
423     Выходит из ближайшего цикла или switch — break;
427 Возвращает bReturnVal
```

<a id="sym-535976"></a>

## UUnitTest::IsTimerLogSource

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 430 · function

```
bool UUnitTest::IsTimerLogSource(UObject * InTimerDelegateObject)
```

AST · строки 430–444

```
432 Объявляет — bool bReturnVal = false;
434 Перебор — for (UUnitTask* CurTask : UnitTasks)
436   Если (CurTask->IsTimerLogSource(InTimerDelegateObject))
438     Записывает в bReturnVal значение true
439     Выходит из ближайшего цикла или switch — break;
443 Возвращает bReturnVal
```

<a id="sym-535977"></a>

## UUnitTest::NotifyDeveloperModeRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 446 · function

```
void UUnitTest::NotifyDeveloperModeRequest(bool bInDeveloperMode)
```

Выполняет присваивание bDeveloperMode из bInDeveloperMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 446–449

```
448 Записывает в bDeveloperMode значение bInDeveloperMode
```

<a id="sym-535978"></a>

## UUnitTest::NotifyConsoleCommandRequest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 451 · function

```
bool UUnitTest::NotifyConsoleCommandRequest(FString CommandContext,FString Command)
```

AST · строки 451–477

```
453 Объявляет — bool bHandled = false;
454 Объявляет — static TArray<FString> BadCmds = TArrayBuilder<FString>() .Add("exit");
458 Если (BadCmds.Contains(Command))
460   Записывает в bHandled значение true
462   Вызывает UNIT_LOG(ELogType::OriginConsole, TEXT("Can't execute command '%s', it's in the 'bad commands' list (i.e. probably crashes)"), *Command)
466 Если (!bHandled)
468   Если (CommandContext == TEXT("Global"))
470     Вызывает UNIT_LOG_BEGIN(this, ELogType::OriginConsole)
471     Записывает в bHandled значение GEngine->Exec(nullptr, *Command, *GLog)
472     Вызывает UNIT_LOG_END()
476 Возвращает bHandled
```

<a id="sym-535979"></a>

## UUnitTest::GetCommandContextList

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 479 · function

```
void UUnitTest::GetCommandContextList(TArray<TSharedPtr<FString>> & OutList,FString & OutDefaultContext)
```

AST · строки 479–484

```
481 Вызывает OutList.Add(MakeShareable(new FString(TEXT("Global"))))
483 Записывает в OutDefaultContext значение TEXT("Global")
```

<a id="sym-535980"></a>

## UUnitTest::UnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 486 · function

```
void UUnitTest::UnitTick(float DeltaTime)
```

AST · строки 486–556

```
488 Если (UnitTasks.Num() > 0)
490   Объявляет — UUnitTask* CurTask = UnitTasks[0];
493   Если (CurTask->HasStarted() && CurTask->IsTaskComplete())
495     Объявляет — FString Msg = FString::Printf(TEXT("UnitTask '%s' has completed."), *CurTask->GetName());
497     Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *Msg)
499     Вызывает ResetTimeout(Msg)
501     Вызывает CurTask->Cleanup()
502     Вызывает UnitTasks.RemoveAt(0)
504     Записывает в CurTask значение (UnitTasks.Num() > 0 ? UnitTasks[0] : nullptr)
509   Объявляет — EUnitTaskFlags PendingEvents = UnitTaskState & EUnitTaskFlags::BlockMask;
511   Если (PendingEvents != EUnitTaskFlags::None)
514     Объявляет — EUnitTaskFlags BlockedEvents = EUnitTaskFlags::None;
516     Перебор — for (UUnitTask* BlockTask : UnitTasks)
518       Обновляет BlockedEvents операцией |= с (BlockTask->GetUnitTaskFlags() & PendingEvents)
521     Объявляет — EUnitTaskFlags ReadyEvents = PendingEvents ^ BlockedEvents;
523     Обновляет UnitTaskState операцией &= с ~ReadyEvents
525     Вызывает UnblockEvents(ReadyEvents)
530   Если (CurTask != nullptr)
532     Объявляет — EUnitTaskFlags CurTaskRequirements = CurTask->GetUnitTaskFlags() & EUnitTaskFlags::RequirementsMask;
533     Объявляет — EUnitTaskFlags MetRequirements = UnitTaskState & EUnitTaskFlags::RequirementsMask;
535     Если ((MetRequirements & CurTaskRequirements) == CurTaskRequirements)
537       Если (!CurTask->HasStarted())
539         Объявляет — FString Msg = FString::Printf(TEXT("Starting UnitTask: '%s'."), *CurTask->GetName());
541         Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *Msg)
543         Вызывает ResetTimeout(Msg)
545         Записывает в CurTask->bStarted значение true
546         Вызывает CurTask->StartTask()
549       Если (CurTask->IsTickable())
551         Вызывает CurTask->UnitTick(DeltaTime)
```

<a id="sym-535981"></a>

## UUnitTest::NetTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 558 · function

```
void UUnitTest::NetTick()
```

AST · строки 558–569

```
560 Если (UnitTasks.Num() > 0)
562   Объявляет — UUnitTask* CurTask = UnitTasks[0];
564   Если (CurTask->HasStarted() && CurTask->IsTickable())
566     Вызывает CurTask->NetTick()
```

<a id="sym-535982"></a>

## UUnitTest::PostUnitTick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 571 · function

```
void UUnitTest::PostUnitTick(float DeltaTime)
```

AST · строки 571–595

```
573 Если (!bDeveloperMode && LastTimeoutReset != 0.0 && TimeoutExpire != 0.0)
575   Объявляет — double TimeSinceLastReset = FPlatformTime::Seconds() - LastTimeoutReset;
577   Если ((FPlatformTime::Seconds() - TimeoutExpire) > 0.0)
579     Объявляет — FString UpdateMsg = FString::Printf(TEXT("Unit test timed out after '%f' seconds - marking unit test as needing update."), TimeSinceLastReset);
582     Вызывает UNIT_LOG(ELogType::StatusFailure | ELogType::StyleBold, TEXT("%s"), *UpdateMsg)
583     Вызывает UNIT_STATUS_LOG(ELogType::StatusFailure | ELogType::StatusVerbose | ELogType::StyleBold, TEXT("%s"), *UpdateMsg)
586     Записывает в UpdateMsg значение FString::Printf(TEXT("Last event to reset the timeout timer: '%s'"), *LastTimeoutResetEvent)
588     Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("%s"), *UpdateMsg)
589     Вызывает UNIT_STATUS_LOG(ELogType::StatusImportant | ELogType::StatusVerbose, TEXT("%s"), *UpdateMsg)
592     Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
```

<a id="sym-535983"></a>

## UUnitTest::IsTickable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 597 · function

```
bool UUnitTest::IsTickable() const
```

AST · строки 597–600

```
599 Возвращает UnitTasks.Num() > 0 || (LastTimeoutReset != 0.0 && TimeoutExpire != 0.0)
```

<a id="sym-535984"></a>

## UUnitTest::TickIsComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 602 · function

```
void UUnitTest::TickIsComplete(float DeltaTime)
```

AST · строки 602–619

```
605 Если (!bCompleted && VerificationState != EUnitTestVerification::Unverified)
607   Если (!bVerificationLogged)
609     Вызывает LogComplete()
611     Записывает в bVerificationLogged значение true
614   Если (!bDeveloperMode)
616     Вызывает EndUnitTest()
```

<a id="sym-535985"></a>

## UUnitTest::UnblockEvents

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 621 · function

```
void UUnitTest::UnblockEvents(EUnitTaskFlags ReadyEvents)
```

AST · строки 621–636

```
623 Если (!!(ReadyEvents & EUnitTaskFlags::BlockUnitTest))
625   Объявляет — bool bSuccess = ExecuteUnitTest();
627   Если (bSuccess)
629     Вызывает ResetTimeout(TEXT("StartUnitTest (Post-UnitTask-Block)"))
631   Иначе
633     Вызывает CleanupUnitTest()
```

<a id="sym-535986"></a>

## UUnitTest::NotifyUnitTaskFailure

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 638 · function

```
void UUnitTest::NotifyUnitTaskFailure(UUnitTask * InTask,FString Reason)
```

AST · строки 638–643

```
640 Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("UnitTask '%s' failed execution - reason: %s"), *InTask->GetName(), *Reason)
642 Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
```

<a id="sym-535987"></a>

## UUnitTest::LogComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTest.cpp, строка 645 · function

```
void UUnitTest::LogComplete()
```

AST · строки 645–668

```
647 Если (VerificationState == EUnitTestVerification::VerifiedNotFixed)
649   Вызывает UNIT_LOG(ELogType::StatusFailure, TEXT("Unit test verified as NOT FIXED"))
651 Иначе
651   Если (VerificationState == EUnitTestVerification::VerifiedFixed)
653     Вызывает UNIT_LOG(ELogType::StatusSuccess, TEXT("Unit test verified as FIXED"))
655   Иначе
655     Если (VerificationState == EUnitTestVerification::VerifiedUnreliable)
657       Вызывает UNIT_LOG(ELogType::StatusWarning, TEXT("Unit test verified as UNRELIABLE"))
659     Иначе
659       Если (VerificationState == EUnitTestVerification::VerifiedNeedsUpdate)
661         Вызывает UNIT_LOG(ELogType::StatusWarning | ELogType::StyleBold, TEXT("Unit test NEEDS UPDATE"))
663       Иначе
666         Вызывает UNIT_ASSERT(false)
```

<a id="sym-535988"></a>

## IMPLEMENT_GET_PRIVATE_VAR

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestCommandlet.cpp, строка 37 · prototype

```
IMPLEMENT_GET_PRIVATE_VAR(UGameEngine,GameInstance,decltype(UGameEngine::GameInstance) )
```

[Одноимённые определения макроса](macros.md#macro-646)

Комментарий исходника

```
Enable access to the private UGameEngine.GameInstance value, using the GET_PRIVATE macro
```

<a id="sym-535989"></a>

## UUnitTestCommandlet::UUnitTestCommandlet

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestCommandlet.cpp, строка 49 · function

```
UUnitTestCommandlet::UUnitTestCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–61

```
50 Инициализирует — : Super(ObjectInitializer)
53 Записывает в IsClient значение false
55 Записывает в IsServer значение false
56 Записывает в IsEditor значение false
58 Записывает в LogToConsole значение true
59 Записывает в ShowErrorCount значение true
60 Записывает в ShowProgress значение true
```

<a id="sym-535990"></a>

## UUnitTestCommandlet::Main

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestCommandlet.cpp, строка 63 · function

```
int32 UUnitTestCommandlet::Main(const FString & Params)
```

AST · строки 63–202

```
67 Ветка препроцессора — #if IS_MONOLITHIC
68   Вызывает UE_LOGF(LogUnitTest, Log, "NetcodeUnitTest commandlet not currently supported in static/monolithic builds. " "You must disable the externs in SlateOpenGLExtensions.cpp to hack-unblock monolithic builds.")
71   Ветка препроцессора — #else
75     Если (FModuleManager::Get().ModuleExists(TEXT("XMPP")))
77       Вызывает FModuleManager::Get().LoadModule(TEXT("XMPP"))
80     Вызывает FModuleManager::Get().LoadModule(TEXT("HTTP"))
81     Вызывает FModuleManager::Get().LoadModule(TEXT("OnlineSubsystem"))
82     Вызывает FModuleManager::Get().LoadModule(TEXT("OnlineSubsystemUtils"))
84     Если (!IsEngineExitRequested())
86       Записывает в GIsRunning значение true
88       Объявляет — TSharedPtr<SViewport> SlateViewport;
89       Объявляет — TSharedPtr<FSceneViewport> SlateViewportInterface;
92       Если (GEngine->GameViewport == nullptr)
94         Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
96         Если (GameEngine != nullptr)
100           Объявляет — UGameInstance* GameInstance = GET_PRIVATE(UGameEngine, GameEngine, GameInstance);
101           Объявляет — UGameViewportClient* NewViewport = NewObject<UGameViewportClient>(GameEngine);
102           Объявляет — FWorldContext* CurContext = GameInstance->GetWorldContext();
104           Записывает в GameEngine->GameViewport значение NewViewport
105           Вызывает NewViewport->Init(*CurContext, GameInstance)
107           Записывает в SlateViewportInterface значение FSceneViewport::Create(NewViewport, SAssignNew(SlateViewport, SViewport))
110           Записывает в CurContext->GameViewport значение NewViewport
116       Записывает в GIsClient значение true
119       Записывает в PRIVATE_GAllowCommandletRendering значение true
123       Объявляет — UWorld* UnitTestWorld = NUTNet::CreateUnitTestWorld(false);
126       Объявляет — const TCHAR* ParamsRef = *Params;
127       Объявляет — FString UnitTestParam = TEXT("");
128       Объявляет — FString UnitCmd = TEXT("UnitTest ");
131       Если (FParse::Value(ParamsRef, TEXT("UnitTest="), UnitTestParam))
133         Обновляет UnitCmd операцией += с UnitTestParam
135       Иначе
137         Обновляет UnitCmd операцией += с TEXT("all")
140       Вызывает GEngine->Exec(UnitTestWorld, *UnitCmd)
144       Цикл с условием — while (GIsRunning && !IsEngineExitRequested())
146         Вызывает CommandletHelpers::TickEngine(UnitTestWorld)
148         Вызывает FPlatformProcess::Sleep(0)
154         Если (GUnitTestManager == nullptr || !GUnitTestManager->IsRunningUnitTests())
156           Если (bConfirmedExit || FApp::IsUnattended())
159             Если (GUnitTestManager == nullptr || !GUnitTestManager->StatusWindow.IsValid())
161               Вызывает FPlatformMisc::RequestExit(false)
164           Иначе
164             Если (!ConfirmDialog.IsValid())
166               Объявляет — FText CompleteMsg = FText::FromString(TEXT("Unit test commandlet complete."));
167               Объявляет — FText CompleteTitle = FText::FromString(TEXT("Unit tests complete"));
169               Объявляет — FOnLogDialogResult DialogCallback = FOnLogDialogResult::CreateLambda( [&](const TSharedRef<SWindow>& DialogWindow, EAppReturnType::Type Result, bool bNoResult) { if (DialogWindow == ConfirmDialog) { bConfirmedExit = true; } });
178               Записывает в ConfirmDialog значение OpenLogDialog_NonModal(EAppMsgType::Ok, CompleteMsg, CompleteTitle, DialogCallback)
183               Если (GUnitTestManager != nullptr && GUnitTestManager->AbortAllDialog.IsValid())
185                 Вызывает GUnitTestManager->AbortAllDialog->RequestDestroyWindow()
187                 Вызывает GUnitTestManager->AbortAllDialog.Reset()
194       Вызывает NUTNet::MarkUnitTestWorldForCleanup(UnitTestWorld, true)
197       Записывает в GIsRunning значение false
201 Возвращает (GWarn->GetNumErrors() == 0 ? 0 : 1)
```

<a id="sym-535991"></a>

## UUnitTestCommandlet::CreateCustomEngine

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestCommandlet.cpp, строка 204 · function

```
void UUnitTestCommandlet::CreateCustomEngine(const FString & Params)
```

AST · строки 204–210

```
207 Ветка препроцессора — #if !IS_MONOLITHIC
208   Вызывает FSlateApplication::InitializeAsStandaloneApplication(GetStandardStandaloneRenderer())
```

<a id="sym-535992"></a>

## FUnitTestEnvironment::AddUnitTestEnvironment

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 16 · function

```
void FUnitTestEnvironment::AddUnitTestEnvironment(FString Game,FUnitTestEnvironment * Env)
```

AST · строки 16–33

```
20 Если (UnitTestEnvironments.Find(Game) == nullptr)
22   Вызывает UnitTestEnvironments.Add(Game, Env)
24   Если (Game == FApp::GetProjectName())
26     Записывает в UUnitTest::UnitEnv значение Env
28   Иначе
28     Если (Game == TEXT("NullUnitEnv"))
30       Записывает в UUnitTest::NullUnitEnv значение Env
```

<a id="sym-535993"></a>

## FUnitTestEnvironment::GetDefaultMap

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 35 · function

```
FString FUnitTestEnvironment::GetDefaultMap(EUnitTestFlags UnitTestFlags)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("")
```

<a id="sym-535994"></a>

## FUnitTestEnvironment::GetDefaultServerParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 40 · function

```
FString FUnitTestEnvironment::GetDefaultServerParameters(FString InLogCmds,FString InExecCmds)
```

AST · строки 40–105

```
42 Объявляет — FString ReturnVal = TEXT("");
43 Объявляет — FString CmdLineServerParms;
44 Объявляет — FString FullLogCmds = InLogCmds;
45 Объявляет — FString FullExecCmds = InExecCmds;
47 Если (NUTUtil::ParseValue(FCommandLine::Get(), TEXT("UnitTestServerParms="), CmdLineServerParms))
53   Объявляет — auto ParseCmds = [&](const TCHAR* CmdsParm, FString& OutFullCmds) { FString Cmds; if (FParse::Value(*CmdLineServerParms, CmdsParm, Cmds, false)) { if (OutFullCmds.Len() > 0) { OutFullCmds += TEXT(","); } OutFullCmds += Cmds.TrimQuotes(); // Now remove the original *Cmds entry FString SearchStr = FString::Printf(TEXT("%s\"%s\""), CmdsParm, *Cmds.TrimQuotes()); CmdLineServerParms = CmdLineServerParms.Replace(*SearchStr, TEXT(""), ESearchCase::IgnoreCase); } };
77   Вызывает ParseCmds(TEXT("-LogCmds="), FullLogCmds)
78   Вызывает ParseCmds(TEXT("-ExecCmds="), FullExecCmds)
81   Обновляет ReturnVal операцией += с TEXT(" ")
82   Обновляет ReturnVal операцией += с CmdLineServerParms
85 Вызывает SetupDefaultServerParameters(ReturnVal, FullLogCmds, FullExecCmds)
87 Если (FullLogCmds.Len() > 0)
89   Обновляет ReturnVal операцией += с FString::Printf(TEXT(" -LogCmds=\"%s\""), *FullLogCmds)
92 Если (FullExecCmds.Len() > 0)
94   Обновляет ReturnVal операцией += с FString::Printf(TEXT(" -ExecCmds=\"%s\""), *FullExecCmds)
99 Обновляет ReturnVal операцией += с TEXT(" -ini:Engine:[DevOptions.Shaders]:bAllowAsynchronousShaderCompiling=False")
102 Обновляет ReturnVal операцией += с TEXT(" -NoSteam")
104 Возвращает ReturnVal
```

<a id="sym-535995"></a>

## FUnitTestEnvironment::GetDefaultServerParameters::__anonb51d4ad90102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 55 · function

```
FUnitTestEnvironment::GetDefaultServerParameters::__anonb51d4ad90102(const TCHAR* CmdsParm, FString& OutFullCmds)
```

Лямбда AST · строки 55–72

```
54 Захват лямбды — [&]
56 Объявляет — FString Cmds;
58 Если (FParse::Value(*CmdLineServerParms, CmdsParm, Cmds, false))
60   Если (OutFullCmds.Len() > 0)
62     Обновляет OutFullCmds операцией += с TEXT(",")
65   Обновляет OutFullCmds операцией += с Cmds.TrimQuotes()
68   Объявляет — FString SearchStr = FString::Printf(TEXT("%s\"%s\""), CmdsParm, *Cmds.TrimQuotes());
70   Записывает в CmdLineServerParms значение CmdLineServerParms.Replace(*SearchStr, TEXT(""), ESearchCase::IgnoreCase)
```

<a id="sym-535996"></a>

## FUnitTestEnvironment::GetDefaultClientParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 107 · function

```
FString FUnitTestEnvironment::GetDefaultClientParameters()
```

AST · строки 107–138

```
109 Объявляет — FString ReturnVal = TEXT("");
110 Объявляет — FString CmdLineClientParms;
112 Объявляет — bool bDebugClient = FParse::Param(FCommandLine::Get(), TEXT("UnitTestClientDebug"));
114 Если (!bDebugClient)
116   Записывает в ReturnVal значение TEXT("-nullrhi -windowed -resx=640 -resy=480")
118 Иначе
120   Записывает в ReturnVal значение TEXT("-windowed -resx=1024 -resy=768")
125 Если (NUTUtil::ParseValue(FCommandLine::Get(), TEXT("UnitTestClientParms="), CmdLineClientParms))
127   Обновляет ReturnVal операцией += с TEXT(" ")
128   Обновляет ReturnVal операцией += с CmdLineClientParms
133 Обновляет ReturnVal операцией += с TEXT(" -ini:Engine:[DevOptions.Shaders]:bAllowAsynchronousShaderCompiling=False")
135 Вызывает SetupDefaultClientParameters(ReturnVal)
137 Возвращает ReturnVal
```

<a id="sym-535997"></a>

## FUnitTestEnvironment::GetDefaultClientConnectURL

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 140 · function

```
FString FUnitTestEnvironment::GetDefaultClientConnectURL()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает TEXT("")
```

<a id="sym-535998"></a>

## FUnitTestEnvironment::GetServerProgressLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 145 · function

```
void FUnitTestEnvironment::GetServerProgressLogs(const TArray<FString> * & OutStartProgressLogs,const TArray<FString> * & OutReadyLogs,const TArray<FString> * & OutTimeoutResetLogs)
```

AST · строки 145–178

```
148 Объявляет — static TArray<FString> StartProgressLogs;
149 Объявляет — static TArray<FString> ReadyLogs;
150 Объявляет — static TArray<FString> TimeoutResetLogs;
151 Объявляет — static bool bSetupLogs = false;
153 Если (!bSetupLogs)
156   Вызывает StartProgressLogs.Add(TEXT("LogLoad: LoadMap: "))
157   Вызывает StartProgressLogs.Add(TEXT("LogUnitTest: NUTActor not present in RuntimeServerActors - adding this"))
158   Вызывает StartProgressLogs.Add(TEXT("LogNet: Spawning: /Script/NetcodeUnitTest.NUTActor"))
161   Вызывает ReadyLogs.Add(TEXT("LogWorld: Bringing up level for play took: "))
164   Вызывает TimeoutResetLogs.Add(TEXT("LogStaticMesh: Building static mesh "))
165   Вызывает TimeoutResetLogs.Add(TEXT("LogMaterial: Missing cached shader map for material "))
166   Вызывает TimeoutResetLogs.Add(TEXT("LogTexture:Display: Building textures: "))
167   Вызывает TimeoutResetLogs.Add(TEXT("Dumping tracked stack traces for TraceName '"))
168   Вызывает TimeoutResetLogs.Add(TEXT("Dumping once-off stack trace for TraceName '"))
170   Вызывает InitializeServerProgressLogs(StartProgressLogs, ReadyLogs, TimeoutResetLogs)
172   Записывает в bSetupLogs значение true
175 Записывает в OutStartProgressLogs значение &StartProgressLogs
176 Записывает в OutReadyLogs значение &ReadyLogs
177 Записывает в OutTimeoutResetLogs значение &TimeoutResetLogs
```

<a id="sym-535999"></a>

## FUnitTestEnvironment::GetClientProgressLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 180 · function

```
void FUnitTestEnvironment::GetClientProgressLogs(const TArray<FString> * & OutTimeoutResetLogs)
```

AST · строки 180–200

```
182 Объявляет — static TArray<FString> TimeoutResetLogs;
183 Объявляет — static bool bSetupLogs = false;
187 Если (!bSetupLogs)
190   Вызывает TimeoutResetLogs.Add(TEXT("LogStaticMesh: Building static mesh "))
191   Вызывает TimeoutResetLogs.Add(TEXT("LogMaterial: Missing cached shader map for material "))
192   Вызывает TimeoutResetLogs.Add(TEXT("LogTexture:Display: Building textures: "))
194   Вызывает InitializeClientProgressLogs(TimeoutResetLogs)
196   Записывает в bSetupLogs значение true
199 Записывает в OutTimeoutResetLogs значение &TimeoutResetLogs
```

<a id="sym-536000"></a>

## FUnitTestEnvironment::GetProgressBlockingProcesses

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestEnvironment.cpp, строка 202 · function

```
void FUnitTestEnvironment::GetProgressBlockingProcesses(const TArray<FString> * & OutBlockingProcesses)
```

AST · строки 202–217

```
204 Объявляет — static TArray<FString> BlockingProcesses;
205 Объявляет — static bool bSetupLogs = false;
207 Если (!bSetupLogs)
209   Вызывает BlockingProcesses.Add(TEXT("ShaderCompileWorker"))
211   Вызывает InitializeProgressBlockingProcesses(BlockingProcesses)
213   Записывает в bSetupLogs значение true
216 Записывает в OutBlockingProcesses значение &BlockingProcesses
```

