# Записи 1846001–1847000

[По модулям](README.md) · [Предыдущий том](symbols-1846.md) · [Следующий том](symbols-1848.md)

<a id="sym-1846001"></a>

## NvAPI_D3D12_CaptureUAVInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14591 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CaptureUAVInfo(__in ID3D12Device * pDevice,__out NVAPI_UAV_INFO * pUAVInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846002"></a>

## NvAPI_D3D11_GetResourceGPUVirtualAddressEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 14613 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_GetResourceGPUVirtualAddressEx(__in ID3D11Device * pDevice,__inout NV_GET_GPU_VIRTUAL_ADDRESS * pParams)
```

Комментарий исходника

```
! SUPPORTED OS:  Windows 10
!
Experimental API for internal use. DO NOT USE!
```

<a id="sym-1846003"></a>

## NvAPI_D3D11_EnumerateMetaCommands

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15208 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_EnumerateMetaCommands(__in ID3D11Device * pDevice,__inout NvU32 * pNumMetaCommands,__out_ecount_opt (* pNumMetaCommands)NVAPI_META_COMMAND_DESC * pDescs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846004"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15314 · function

```
DECLARE_INTERFACE_(ID3D11NvMetaCommand_V1,IUnknown)
```

Границы Ctags с фрагментами · строки 15314–15328

```
15316 Объявляет — BEGIN_INTERFACE // *** IUnknown methods *** STDMETHOD(QueryInterface)(THIS_ REFIID riid, void **ppv) PURE;
15320 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,AddRef)(THIS)
15320 Операция — PURE
15321 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,Release)(THIS)
15321 Операция — PURE
15325 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRequiredParameterResourceSize)(THIS_ NV_META_COMMAND_RESOURCE_TYPE ResourceType, NvU64 *SizeInBytes) const
15325 Операция — PURE
15327 Операция — END_INTERFACE
```

<a id="sym-1846005"></a>

## NvAPI_D3D11_CreateMetaCommand

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15334 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateMetaCommand(__in ID3D11Device * pDevice,__in REFGUID CommandId,__in_bcount (CreationParametersDataSize)const void * pCreationParametersData,__in NvU32 CreationParametersDataSize,__out ID3D11NvMetaCommand ** ppMetaCommand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846006"></a>

## NvAPI_D3D11_InitializeMetaCommand

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15366 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_InitializeMetaCommand(__in ID3D11DeviceContext * pDeviceContext,__in ID3D11NvMetaCommand * pMetaCommand,__in_bcount (InitializationParametersDataSize)const void * pInitializationParametersData,__in NvU32 InitializationParametersDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846007"></a>

## NvAPI_D3D11_ExecuteMetaCommand

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15397 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_ExecuteMetaCommand(__in ID3D11DeviceContext * pDeviceContext,__in ID3D11NvMetaCommand * pMetaCommand,__in_bcount (ExecutionParametersDataSize)const void * pExecutionParametersData,__in NvU32 ExecutionParametersDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846008"></a>

## NvAPI_D3D12_EnumerateMetaCommands

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15431 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_EnumerateMetaCommands(__in ID3D12Device * pDevice,__inout NvU32 * pNumMetaCommands,__out_ecount_opt (* pNumMetaCommands)NVAPI_META_COMMAND_DESC * pDescs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846009"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15527 · function

```
DECLARE_INTERFACE_(ID3D12NvMetaCommand_V1,IUnknown)
```

Границы Ctags с фрагментами · строки 15527–15541

```
15529 Объявляет — BEGIN_INTERFACE // *** IUnknown methods *** STDMETHOD(QueryInterface)(THIS_ REFIID riid, void **ppv) PURE;
15533 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,AddRef)(THIS)
15533 Операция — PURE
15534 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,Release)(THIS)
15534 Операция — PURE
15538 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRequiredParameterResourceSize)(THIS_ NV_META_COMMAND_RESOURCE_TYPE ResourceType, NvU64 *SizeInBytes) const
15538 Операция — PURE
15540 Операция — END_INTERFACE
```

<a id="sym-1846010"></a>

## NvAPI_D3D12_CreateMetaCommand

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15547 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateMetaCommand(__in ID3D12Device * pDevice,__in REFGUID CommandId,__in NvU32 NodeMask,__in_bcount (CreationParametersDataSize)const void * pCreationParametersData,__in NvU32 CreationParametersDataSize,__out ID3D12NvMetaCommand ** ppMetaCommand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846011"></a>

## NvAPI_D3D12_InitializeMetaCommand

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15580 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_InitializeMetaCommand(__in ID3D12GraphicsCommandList * pCommandlist,__in ID3D12NvMetaCommand * pMetaCommand,__in_bcount (InitializationParametersDataSize)const void * pInitializationParametersData,__in NvU32 InitializationParametersDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846012"></a>

## NvAPI_D3D12_ExecuteMetaCommand

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15611 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_ExecuteMetaCommand(__in ID3D12GraphicsCommandList * pCommandlist,__in ID3D12NvMetaCommand * pMetaCommand,__in_bcount (ExecutionParametersDataSize)const void * pExecutionParametersData,__in NvU32 ExecutionParametersDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846013"></a>

## NvAPI_D3D12_CreateCommittedResource

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15677 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCommittedResource(__in ID3D12Device * pDevice,__in const D3D12_HEAP_PROPERTIES * pHeapProperties,__in D3D12_HEAP_FLAGS HeapFlags,__in const D3D12_RESOURCE_DESC * pDesc,__in D3D12_RESOURCE_STATES InitialState,__in const D3D12_CLEAR_VALUE * pOptimizedClearValue,__in const NV_RESOURCE_PARAMS * pNVResourceParams,__in REFIID riid,__out_opt void ** ppvResource,__out_opt bool * pSupported)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846014"></a>

## NvAPI_D3D12_GetCopyableFootprints

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15724 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetCopyableFootprints(__in ID3D12Device * pDevice,__in const D3D12_RESOURCE_DESC * pResourceDesc,__in const NV_RESOURCE_PARAMS * pNVResourceParams,__in UINT FirstSubresource,__in UINT NumSubresources,__in UINT64 BaseOffset,__out_ecount_opt (NumSubresources)D3D12_PLACED_SUBRESOURCE_FOOTPRINT * pLayouts,__out_ecount_opt (NumSubresources)UINT * pNumRows,__out_ecount_opt (NumSubresources)UINT64 * pRowSizeInBytes,__out_opt UINT64 * pTotalBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846015"></a>

## NvAPI_D3D12_CopyTextureRegion

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15767 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CopyTextureRegion(__in ID3D12GraphicsCommandList * pCommandList,__in const D3D12_TEXTURE_COPY_LOCATION * pDst,__in UINT DstX,__in UINT DstY,__in UINT DstZ,__in const D3D12_TEXTURE_COPY_LOCATION * pSrc,__in_opt const D3D12_BOX * pSrcBox)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846016"></a>

## NvAPI_D3D12_IsNvShaderExtnOpCodeSupported

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15803 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_IsNvShaderExtnOpCodeSupported(__in ID3D12Device * pDevice,__in NvU32 opCode,__out bool * pSupported)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_IsNvShaderExtnOpCodeSupported

!   DESCRIPTION: This function checks if a nv HLSL shader extension opcode is
!                supported on current hardware. List of opcodes is in nvShaderExtnEnums.h
!                To use Nvidia HLSL extensions the application must include nvHLSLExtns.h
!                in the hlsl shader code. See nvHLSLExtns.h for more details on supported opcodes.
!
! \since Release: 364
!
! SUPPORTED OS:  Windows 10
!
!
! \param [in]        pDev         The device on which to query for support
! \param [in]        opCode       the opcode to check
! \param [out]       pSupported   true if supported, false otherwise
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
! \retval ::         NVAPI_OK if the call succeeded
!
! \ingroup dx
```

<a id="sym-1846017"></a>

## NvAPI_D3D12_GetOptimalThreadCountForMesh

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15831 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetOptimalThreadCountForMesh(__in ID3D12Device * pDevice,__out NvU32 * pThreadCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_GetOptimalThreadCountForMesh

!   DESCRIPTION: This function returns optimal thread count for mesh and task aka amplification shaders if Meshlets supported
!                Otherwise returns 0.
!
!
! \since Release: 510
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]        pDevice       The device on which to query thread count
! \param [out]       pThreadCount  optimal thread count if Meshlets supported, 0 otherwise
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
! \retval ::         NVAPI_OK if the call succeeded
!
! \ingroup dx
```

<a id="sym-1846018"></a>

## NvAPI_D3D_IsGSyncCapable

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15856 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_IsGSyncCapable(__in IUnknown * pDeviceOrContext,__in NVDX_ObjectHandle primarySurface,__out BOOL * pIsGsyncCapable)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_D3D_IsGSyncCapable
!   DESCRIPTION: This API gets G-Sync capability for the given device context.
!                This is only reliable after the first present call has completed.
! \param [in]    pDeviceOrContext    The D3D9, D3D10, D3D11 device, or D3D11 device context
! \param [in]    NVDX_ObjectHandle   The handle of primary surface
! \param [out]   pIsGsyncCapable     if G-Sync can be enabled, *pIsGsyncCapable is true.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! RETURN STATUS: This API can return any of the error codes enumerated in #NvAPI_Status.
!                If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846019"></a>

## NvAPI_D3D_IsGSyncActive

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15881 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_IsGSyncActive(__in IUnknown * pDeviceOrContext,__in NVDX_ObjectHandle primarySurface,__out BOOL * pIsGsyncActive)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_D3D_IsGSyncActive
!   DESCRIPTION: This API get the G-Sync state for the given device context.
!                This is only reliable after the first present call has completed.
!                As it is a bit time consuming, It should not be called per frame.
! \param [in]    pDeviceOrContext    The D3D9, D3D10, D3D11 device, or D3D11 device context
! \param [in]    NVDX_ObjectHandle   The handle of primary surface
! \param [out]   pIsGsyncActive      if G-Sync is active, *pisGsyncActive is true.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! RETURN STATUS: This API can return any of the error codes enumerated in #NvAPI_Status.
!                If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846020"></a>

## NvAPI_D3D12_SetFlipConfig

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15949 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetFlipConfig(__in IUnknown * pCommandQueue,__in UINT vidpnSrcID,__inout NV_FLIP_CONFIG * pFlipConfig)
```

Комментарий исходника

```

!
! FUNCTION NAME: NvAPI_D3D12_SetFlipConfig
!   DESCRIPTION: This API configures flip metering for frame pacing control. When enabled, the display
!                driver will equally space the flips for all frames within a batch, helping to achieve
!                smoother frame delivery. The batch size and timing parameters are specified via the
!                \ref NV_FLIP_CONFIG structure. This function must be called right before the first
!                Present() of each batch of frames.
!
! \since Release: 570
! \param [in]     pCommandQueue    The D3D12 command queue associated with the swap chain
! \param [in]     vidpnSrcID       The VidPN source ID for the target display
! \param [in,out] pFlipConfig      Pointer to \ref NV_FLIP_CONFIG structure. On return, flipConfigFeedbackMask
!                                  contains feedback from the driver.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! RETURN STATUS: This API can return any of the error codes enumerated in #NvAPI_Status.
!                If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval        NVAPI_INVALID_ARGUMENT   nFramesPerBatch exceeds NVAPI_MAX_FRAMES_PER_FLIP_BATCH
!
! \ingroup dx
```

<a id="sym-1846021"></a>

## NvAPI_D3D1x_DisableShaderDiskCache

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 15970 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_DisableShaderDiskCache(IUnknown * pDevice)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_DisableShaderDiskCache

! DESCRIPTION: Disables driver managed caching of shader compilations to disk
!
! \param [in]    pDevice               Device to disabled the shader disk cache on
!
!
! \retval ::NVAPI_OK                   Shader disk cache was disabled
! \retval ::NVAPI_ERROR                The operation failed.
! \retval ::NVAPI_INVALID_ARGUMENT     Argument passed in is invalid.
! \ingroup dx
```

<a id="sym-1846022"></a>

## NvAPI_D3D11_MultiGPU_GetCaps

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16038 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_MultiGPU_GetCaps(__inout PNV_MULTIGPU_CAPS pMultiGPUCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846023"></a>

## NvAPI_D3D11_MultiGPU_Init

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16056 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_MultiGPU_Init(__in bool bEnable)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_MultiGPU_Init

! DESCRIPTION: Request to enable/disable multi GPU extension. Also if enabled automatically disables auto stereo.
!
! \param [in]    bEnable               if true enables the extension for all subsequently created devices. Otherwise disables it
! \retval ::NVAPI_OK                   Call succeeded.
! \retval ::NVAPI_ERROR                Call failed.
! \ingroup dx
```

<a id="sym-1846024"></a>

## DECLARE_INTERFACE

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16105 · function

```
DECLARE_INTERFACE(ID3D11MultiGPUDevice_V1)
```

AST с фрагментами · строки 16105–16206

```
16108 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void,Destroy)(THIS)
16108 Операция — PURE
16109 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT,SetGPUMask)(THIS_ __in UINT GPUMask)
16109 Операция — PURE
16110 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,CopySubresourceRegion)(THIS_ __in ID3D11DeviceContext *pContext, __in ID3D11Resource *pDstResource, __in UINT DstSubresource, __in UINT DstGPUIndex, __in UINT DstX, __in UINT DstY, __in UINT DstZ, __in ID3D11Resource *pSrcResource, __in UINT SrcSubresource, __in UINT SrcGPUIndex, __in const D3D11_BOX *pSrcBox, __in UINT ExtendedFlags = 0)
16113 Операция — PURE
16114 Ветка препроцессора — #if defined(__d3d11_1_h__)
16115   Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,CopySubresourceRegion1)(THIS_ __in ID3D11DeviceContext1 *pContext1, __in ID3D11Resource *pDstResource, __in UINT DstSubresource, __in UINT DstGPUIndex, __in UINT DstX, __in UINT DstY, __in UINT DstZ, __in ID3D11Resource *pSrcResource, __in UINT SrcSubresource, __in UINT SrcGPUIndex, __in const D3D11_BOX *pSrcBox, __in UINT CopyFlags, __in UINT ExtendedFlags = 0 )
16118   Операция — PURE
16119   Ветка препроцессора — #else
16120     Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,CopySubresourceRegion1)(THIS_ __in void *pContext1, __in ID3D11Resource *pDstResource, __in UINT DstSubresource, __in UINT DstGPUIndex, __in UINT DstX, __in UINT DstY, __in UINT DstZ, __in ID3D11Resource *pSrcResource, __in UINT SrcSubresource, __in UINT SrcGPUIndex, __in const D3D11_BOX *pSrcBox, __in UINT CopyFlags, __in UINT ExtendedFlags = 0 )
16123     Операция — PURE
16125 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateSubresource)(THIS_ __in ID3D11DeviceContext *pContext,__in ID3D11Resource *pDstResource, __in UINT DstSubresource, __in UINT DstGPUIndex, __in const D3D11_BOX *pDstBox, __in const void *pSrcData, __in UINT SrcRowPitch, __in UINT SrcDepthPitch)
16126 Операция — PURE
16127 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,VSSetConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers, __in UINT *const pFirstConstant = NULL, __in UINT *const pNumConstants = NULL)
16129 Операция — PURE
16130 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,PSSetConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers, __in UINT *const pFirstConstant = NULL, __in UINT *const pNumConstants = NULL)
16132 Операция — PURE
16133 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,GSSetConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers, __in UINT *const pFirstConstant = NULL, __in UINT *const pNumConstants = NULL)
16135 Операция — PURE
16136 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,DSSetConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers, __in UINT *const pFirstConstant = NULL, __in UINT *const pNumConstants = NULL)
16138 Операция — PURE
16139 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,HSSetConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers, __in UINT *const pFirstConstant = NULL, __in UINT *const pNumConstants = NULL)
16141 Операция — PURE
16142 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,CSSetConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers, __in UINT *const pFirstConstant = NULL, __in UINT *const pNumConstants = NULL)
16144 Операция — PURE
16145 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,SetViewports)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask, __in UINT NumViewports, __in const D3D11_VIEWPORT *pViewports)
16146 Операция — PURE
16147 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,SetScissorRects)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask, __in UINT NumRects, __in const D3D11_RECT *pRects)
16148 Операция — PURE
16149 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(HRESULT,GetData)(THIS_ __in ID3D11DeviceContext *pContext, __in ID3D11Asynchronous *pAsync, __in UINT GPUIndex, __out void *pData, __in UINT DataSize, __in UINT GetDataFlags)
16150 Операция — PURE
16151 Ветка препроцессора — #if defined(__d3d11_2_h__)
16152   Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateTiles)(THIS_ __in ID3D11DeviceContext2 *pContext2, __in ID3D11Resource *pDestTiledResource, __in UINT GPUMask, __in const D3D11_TILED_RESOURCE_COORDINATE *pDestTileRegionStartCoordinate, __in const D3D11_TILE_REGION_SIZE *pDestTileRegionSize, __in const void *pSourceTileData, __in UINT Flags)
16155   Операция — PURE
16156   Ветка препроцессора — #else
16157     Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateTiles)(THIS_ __in void *pContext2, __in ID3D11Resource *pDestTiledResource, __in UINT GPUMask, __in const void *pDestTileRegionStartCoordinate, __in const void *pDestTileRegionSize, __in const void *pSourceTileData, __in UINT Flags)
16160     Операция — PURE
16163 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,CreateFences)(THIS_ __in UINT count, __out void **ppFences)
16163 Операция — PURE
16164 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,SetFence)(THIS_ __in UINT GPUIndex, __in void *hFence, __in UINT64 value)
16164 Операция — PURE
16165 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,WaitForFence)(THIS_ __in UINT GPUIMask, __in void *hFence, __in UINT64 value)
16165 Операция — PURE
16166 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,FreeFences)(THIS_ __in UINT count, __in void **ppFences)
16166 Операция — PURE
16167 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,PresentCompositingConfig )(THIS_ __in IUnknown *pSwapChain, __in UINT GPUMask, __in const D3D11_RECT *pRects, __in UINT flags)
16168 Операция — PURE
16172 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,SetContextGPUMask)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT GPUMask)
16172 Операция — PURE
16173 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,GetVideoBridgeStatus)(THIS_ __in IUnknown *pSwapChain, __in UINT* pVideoBridgeStatus)
16173 Операция — PURE
16177 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,CreateMultiGPUConstantBuffer)(THIS_ __in const D3D11_BUFFER_DESC *pDesc, __in_opt const D3D11_SUBRESOURCE_DATA **ppInitialData, __out ID3D11Buffer **ppBuffer)
16177 Операция — PURE
16178 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,ReleaseMultiGPUConstantBuffer)(THIS_ __in ID3D11Buffer *pBuffer)
16178 Операция — PURE
16191 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,VSSetMGPUConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers)
16192 Операция — PURE
16193 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,PSSetMGPUConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers)
16194 Операция — PURE
16195 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,GSSetMGPUConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers)
16196 Операция — PURE
16197 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,DSSetMGPUConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers)
16198 Операция — PURE
16199 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,HSSetMGPUConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers)
16200 Операция — PURE
16201 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,CSSetMGPUConstantBuffers)(THIS_ __in ID3D11DeviceContext *pContext, __in UINT StartSlot, __in UINT NumBuffers, __in ID3D11Buffer *const *ppConstantBuffers)
16202 Операция — PURE
16204 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateConstantBuffer)(__in ID3D11DeviceContext *pContext, __in ID3D11Buffer *pBuffer, __in const void *pSrcData, __in_opt UINT GPUMask = 0)
16204 Операция — PURE
```

<a id="sym-1846025"></a>

## NvAPI_D3D11_CreateMultiGPUDevice

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16240 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateMultiGPUDevice(__in ID3D11Device * pDevice,__in ULONG version,__out ULONG * currentVersion,__out ID3D11MultiGPUDevice ** ppD3D11MultiGPUDevice,__in UINT maxGpus=ALL_GPUS)
```

Комментарий исходника

```
! \ingroup dx
```

<a id="sym-1846026"></a>

## NvAPI_D3D_QuerySinglePassStereoSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16292 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_QuerySinglePassStereoSupport(__in IUnknown * pDevice,__inout NV_QUERY_SINGLE_PASS_STEREO_SUPPORT_PARAMS * pQuerySinglePassStereoSupportedParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_QuerySinglePassStereoSupport

!   DESCRIPTION: Queries the support of Single Pass Stereo feature on current setup and returns appropriate boolean value.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     pDevice                                 The ID3D11Device to use.
! \param [inout]  pSinglePassStereoSupportedParams        Stores value of whether Single Pass Stereo is supported on current setup or not.
!
! \retval  NVAPI_OK                           Call succeeded.
! \retval  NVAPI_ERROR                        Call failed.
! \retval  NVAPI_INVALID_ARGUMENT             One or more arguments are invalid.
!
! \ingroup dx
```

<a id="sym-1846027"></a>

## NvAPI_D3D_SetSinglePassStereoMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16323 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetSinglePassStereoMode(__in IUnknown * pDevOrContext,__in NvU32 numViews,__in NvU32 renderTargetIndexOffset,__in NvU8 independentViewportMaskEnable)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_SetSinglePassStereoMode

!   DESCRIPTION: Set the Single Pass Stereo state
!
! \note   Note that this is an asynchronous function and returns NVAPI_OK if all arguments are valid.
!         Returned value NVAPI_OK does not reflect that Single Pass Stereo is supported or is set in hardware.
!         One must call NvAPI_D3D_QuerySinglePassStereoSupport() to confirm that the current setup
!         supports Single Pass Stereo before calling this set-function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  pDevOrContext                  The ID3D11Device or ID3D11DeviceContext to use.
! \param [in]  numViews                       Number of views to render.
! \param [in]  renderTargetIndexOffset        Offset between render targets of the different views.
! \param [in]  independentViewportMaskEnable  Is the independent viewport mask enabled.
!
! \retval  NVAPI_OK                           Call succeeded.
! \retval  NVAPI_ERROR                        Call failed.
! \retval  NVAPI_INVALID_ARGUMENT             One or more arguments are invalid.
!
! \ingroup dx
```

<a id="sym-1846028"></a>

## NvAPI_D3D12_QuerySinglePassStereoSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16347 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_QuerySinglePassStereoSupport(__in ID3D12Device * pDevice,__inout NV_QUERY_SINGLE_PASS_STEREO_SUPPORT_PARAMS * pQuerySinglePassStereoSupportedParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846029"></a>

## NvAPI_D3D12_SetSinglePassStereoMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16380 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetSinglePassStereoMode(__in ID3D12GraphicsCommandList * pCommandList,__in NvU32 numViews,__in NvU32 renderTargetIndexOffset,__in NvU8 independentViewportMaskEnable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846030"></a>

## NvAPI_D3D_QueryMultiViewSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16427 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_QueryMultiViewSupport(__in IUnknown * pDevice,__inout NV_QUERY_MULTIVIEW_SUPPORT_PARAMS * pQueryMultiViewSupportedParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_QueryMultiViewSupport

!   DESCRIPTION: Queries the support of MultiView feature on current setup and returns appropriate boolean value.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since          Release: 410
!
! \param [in]     pDevice                                 The ID3D11Device to use.
! \param [inout]  pMultiViewSupportedParams               Stores value of whether MultiView is supported on current setup or not.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!         (none)
!
! \ingroup dx
```

<a id="sym-1846031"></a>

## NvAPI_D3D_SetMultiViewMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16474 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetMultiViewMode(__in IUnknown * pDevOrContext,__in NV_MULTIVIEW_PARAMS * pMultiViewParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_SetMultiViewMode

!   DESCRIPTION: Set the MultiView state
!
! \note   Note that this is an asynchronous function and returns NVAPI_OK if all arguments are valid.
!         Returned value NVAPI_OK does not reflect that MultiView is supported or is set in hardware.
!         One must call NvAPI_D3D_QueryMultiViewSupport() to confirm that the current setup
!         supports MultiView before calling this set-function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since          Release: 410
!
! \param [in]  pDevOrContext                      The ID3D11Device or ID3D11DeviceContext to use.
! \param [in]  pMultiViewParams                   MultiView Params
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!         (none)
!
! \ingroup dx
```

<a id="sym-1846032"></a>

## NvAPI_D3D_QueryModifiedWSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16511 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_QueryModifiedWSupport(__in IUnknown * pDev,__inout NV_QUERY_MODIFIED_W_SUPPORT_PARAMS * pQueryModifiedWSupportedParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_QueryModifiedWSupport

!   DESCRIPTION: Queries the support of Modified W feature on current setup and returns appropriate boolean value.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     pDevice                             The ID3D11Device to use.
! \param [inout]  pQueryModifiedWSupportedParams      Stores value of whether Modified W is supported on current setup or not.
!
! \retval  NVAPI_OK                           Call succeeded.
! \retval  NVAPI_ERROR                        Call failed.
! \retval  NVAPI_INVALID_ARGUMENT             One or more arguments are invalid.
!
! \ingroup dx
```

<a id="sym-1846033"></a>

## NvAPI_D3D_SetModifiedWMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16567 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetModifiedWMode(__in IUnknown * pDevOrContext,__in NV_MODIFIED_W_PARAMS * psModifiedWParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_SetModifiedWMode

!   DESCRIPTION: Set the Modified W state and A,B coefficients for HW support
!
! \note   Note that this is an asynchronous function and returns NVAPI_OK if all arguments are valid.
!         Returned value NVAPI_OK does not reflect that Modified-W is supported or is set in hardware.
!         One must call NvAPI_D3D_QueryModifiedWSupport() to confirm that the current setup
!         supports Modified-W before calling this set-function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  pDevOrContext                  The ID3D11Device or ID3D11DeviceContext to use.
! \param [in]  psModifiedWParams              Modified W parameters.
!
! \retval  NVAPI_OK                           Call succeeded.
! \retval  NVAPI_ERROR                        Call failed.
! \retval  NVAPI_INVALID_ARGUMENT             One or more arguments are invalid.
!
! \ingroup dx
```

<a id="sym-1846034"></a>

## NvAPI_D3D12_QueryModifiedWSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16591 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_QueryModifiedWSupport(__in ID3D12Device * pDevice,__inout NV_QUERY_MODIFIED_W_SUPPORT_PARAMS * pQueryModifiedWSupportedParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846035"></a>

## NvAPI_D3D12_SetModifiedWMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16622 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetModifiedWMode(__in ID3D12GraphicsCommandList * pCommandList,__in NV_MODIFIED_W_PARAMS * pModifiedWParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846036"></a>

## DECLARE_INTERFACE

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16632 · function

```
DECLARE_INTERFACE(ID3DLateLatchObject_V1)
```

AST с фрагментами · строки 16632–16641

```
16634 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT,Release) (THIS)
16634 Операция — PURE
16635 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,Latch) (THIS_ __in IUnknown* pContext = NULL)
16635 Операция — PURE
16636 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11Buffer*,GetD3D11Buffer) (THIS_ __in UINT index = 0)
16636 Операция — PURE
16637 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT,GetBufferCount) (THIS)
16637 Операция — PURE
16638 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateData) (THIS_ __in void **ppData)
16638 Операция — PURE
16639 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateData) (THIS_ __in void *pData, __in size_t offset, __in size_t size, __in UINT index = 0)
16640 Операция — PURE
```

<a id="sym-1846037"></a>

## NvAPI_D3D_CreateLateLatchObject

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16681 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_CreateLateLatchObject(__in IUnknown * pDevice,__inout NV_D3D_LATELATCH_OBJECT_DESC * pLateLatchObjectDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846038"></a>

## NvAPI_D3D_QueryLateLatchSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16719 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_QueryLateLatchSupport(__in IUnknown * pDevice,__inout NV_QUERY_LATELATCH_SUPPORT_PARAMS * pQueryLateLatchSupportParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_QueryLateLatchSupport

!   DESCRIPTION: Queries the support of DX11 Late Latch feature on current setup.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 384
!
! \param [in]     pDevice                             Current ID3D11Device.
! \param [inout]  pQueryLateLatchSupportParams        Stores value of whether Late Latch is supported on current setup or not.
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846039"></a>

## NvAPI_D3D_RegisterDevice

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16743 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_RegisterDevice(__in IUnknown * pDev)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_RegisterDevice

!   DESCRIPTION: Tells NvAPI about a D3D device. This must be called prior to using any DX1x
!                deferred-context calls.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  pDev                           The ID3D10Device or ID3D11Device to use.
!
! RETURN STATUS:     This API can return any of the error codes enumerated in #NvAPI_Status.
!                    If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846040"></a>

## NvAPI_D3D11_MultiDrawInstancedIndirect

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16776 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_MultiDrawInstancedIndirect(__in ID3D11DeviceContext * pDevContext11,__in NvU32 drawCount,__in ID3D11Buffer * pBuffer,__in NvU32 alignedByteOffsetForArgs,__in NvU32 alignedByteStrideForArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846041"></a>

## NvAPI_D3D11_MultiDrawIndexedInstancedIndirect

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16812 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_MultiDrawIndexedInstancedIndirect(__in ID3D11DeviceContext * pDevContext11,__in NvU32 drawCount,__in ID3D11Buffer * pBuffer,__in NvU32 alignedByteOffsetForArgs,__in NvU32 alignedByteStrideForArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846042"></a>

## NvAPI_D3D_ImplicitSLIControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16845 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_ImplicitSLIControl(__in IMPLICIT_SLI_CONTROL implicitSLIControl)
```

Комментарий исходника

```
! \ingroup dx
```

<a id="sym-1846043"></a>

## NvAPI_D3D12_GetNeedsAppFPBlendClamping

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16873 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetNeedsAppFPBlendClamping(__in ID3D12Device * pDevice,__out bool * pAppClampNeeded)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846044"></a>

## NvAPI_D3D12_UseDriverHeapPriorities

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16901 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_UseDriverHeapPriorities(__in ID3D12Device * pDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846045"></a>

## NvAPI_D3D12_Mosaic_GetCompanionAllocations

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16943 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_Mosaic_GetCompanionAllocations(__inout NV_D3D12_MOSAIC_GETCOMPANIONALLOCATIONS * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846046"></a>

## NvAPI_D3D12_Mosaic_GetViewportAndGpuPartitions

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 16985 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_Mosaic_GetViewportAndGpuPartitions(__inout NV_D3D12_MOSAIC_GETVIEWPORTANDGPUPARTITIONS * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846047"></a>

## NvAPI_D3D1x_GetGraphicsCapabilities

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17045 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_GetGraphicsCapabilities(__in IUnknown * pDevice,__in NvU32 structVersion,__inout NV_D3D1x_GRAPHICS_CAPS * pGraphicsCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846048"></a>

## NvAPI_D3D12_GetGraphicsCapabilities

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17096 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetGraphicsCapabilities(__in IUnknown * pDevice,__in NvU32 structVersion,__inout NV_D3D12_GRAPHICS_CAPS * pGraphicsCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846049"></a>

## NvAPI_D3D11_RSSetExclusiveScissorRects

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17156 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_RSSetExclusiveScissorRects(__in IUnknown * pContext,__in NV_D3D11_EXCLUSIVE_SCISSOR_RECTS_DESC * pExclusiveScissorRectsDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846050"></a>

## NvAPI_D3D11_RSSetViewportsPixelShadingRates

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17235 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_RSSetViewportsPixelShadingRates(__in IUnknown * pContext,__in NV_D3D11_VIEWPORTS_SHADING_RATE_DESC * pShadingRateDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846051"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17278 · function

```
DECLARE_INTERFACE_(ID3D11NvShadingRateResourceView_V1,ID3D11View)
```

Границы Ctags с фрагментами · строки 17278–17296

```
17280 Объявляет — BEGIN_INTERFACE // *** IUnknown methods *** STDMETHOD(QueryInterface)(THIS_ REFIID riid, void **ppv) PURE;
17284 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,AddRef)(THIS)
17284 Операция — PURE
17285 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,Release)(THIS)
17285 Операция — PURE
17289 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void,GetResource)(THIS_ _Outptr_ ID3D11Resource **ppResource)
17289 Операция — PURE
17293 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ NV_D3D11_SHADING_RATE_RESOURCE_VIEW_DESC* pDesc)
17293 Операция — PURE
17295 Операция — END_INTERFACE
```

<a id="sym-1846052"></a>

## NvAPI_D3D11_CreateShadingRateResourceView

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17329 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateShadingRateResourceView(__in ID3D11Device * pDevice,__in ID3D11Resource * pShadingRateResource,__in NV_D3D11_SHADING_RATE_RESOURCE_VIEW_DESC * pShadingRateResourceViewDesc,__out ID3D11NvShadingRateResourceView ** ppShadingRateResourceView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846053"></a>

## NvAPI_D3D11_RSSetShadingRateResourceView

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17362 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_RSSetShadingRateResourceView(__in IUnknown * pContext,__in ID3D11NvShadingRateResourceView * pShadingRateResourceView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846054"></a>

## NvAPI_D3D11_RSGetPixelShadingRateSampleOrder

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17453 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_RSGetPixelShadingRateSampleOrder(__in IUnknown * pContext,__out NV_PIXEL_SHADING_RATE_SAMPLE_ORDER_TABLE * pSampleOrderTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846055"></a>

## NvAPI_D3D11_RSSetPixelShadingRateSampleOrder

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17482 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_RSSetPixelShadingRateSampleOrder(__in IUnknown * pContext,__in NV_PIXEL_SHADING_RATE_SAMPLE_ORDER_TABLE * pSampleOrderTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846056"></a>

## DECLARE_INTERFACE

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17634 · function

```
DECLARE_INTERFACE(ID3DNvVRSHelper_V1)
```

AST с фрагментами · строки 17634–17658

```
17636 Объявляет — BEGIN_INTERFACE STDMETHOD_(ULONG,AddRef)(THIS) PURE;
17639 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,Release)(THIS)
17639 Операция — PURE
17642 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,LatchGaze)(THIS_ IUnknown* pContext, NV_VRS_HELPER_LATCH_GAZE_PARAMS* pLatchGazeParams)
17642 Операция — PURE
17645 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,Enable)(THIS_ IUnknown* pContext, NV_VRS_HELPER_ENABLE_PARAMS* pEnableParams)
17645 Операция — PURE
17648 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,Disable)(THIS_ IUnknown* pContext, NV_VRS_HELPER_DISABLE_PARAMS* pDisableParams)
17648 Операция — PURE
17652 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,GetShadingRateResource)(THIS_ IUnknown* pContext, NV_VRS_HELPER_GET_SHADING_RATE_RESOURCE_PARAMS *pGetShadingRateResourceParams)
17652 Операция — PURE
17655 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,PurgeInternalShadingRateResources)(THIS_ IUnknown* pContext, NV_VRS_HELPER_PURGE_INTERNAL_RESOURCES_PARAMS* pPurgeParams)
17655 Операция — PURE
17657 Операция — END_INTERFACE
```

<a id="sym-1846057"></a>

## NvAPI_D3D_InitializeVRSHelper

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17701 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_InitializeVRSHelper(__in IUnknown * pDevice,__inout NV_VRS_HELPER_INIT_PARAMS * pInitializeVRSHelperParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846058"></a>

## DECLARE_INTERFACE

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17756 · function

```
DECLARE_INTERFACE(ID3DNvGazeHandler_V2)
```

AST с фрагментами · строки 17756–17768

```
17758 Объявляет — BEGIN_INTERFACE STDMETHOD_(ULONG,AddRef)(THIS) PURE;
17761 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,Release)(THIS)
17761 Операция — PURE
17764 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateGazeData)(THIS_ IUnknown* pContext, NV_FOVEATED_RENDERING_UPDATE_GAZE_DATA_PARAMS* pUpdateGazeDataParams)
17764 Операция — PURE
17767 Операция — END_INTERFACE
```

<a id="sym-1846059"></a>

## DECLARE_INTERFACE

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17773 · function

```
DECLARE_INTERFACE(ID3DNvGazeHandler_V1)
```

AST с фрагментами · строки 17773–17784

```
17775 Объявляет — BEGIN_INTERFACE STDMETHOD_(ULONG,AddRef)(THIS) PURE;
17778 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG,Release)(THIS)
17778 Операция — PURE
17781 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateGazeData)(THIS_ IUnknown* pContext, NV_FOVEATED_RENDERING_UPDATE_GAZE_DATA_PARAMS* pUpdateGazeDataParams)
17781 Операция — PURE
17783 Операция — END_INTERFACE
```

<a id="sym-1846060"></a>

## NvAPI_D3D_InitializeNvGazeHandler

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 17868 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_InitializeNvGazeHandler(__in IUnknown * pDevice,__inout NV_GAZE_HANDLER_INIT_PARAMS * pInitializeNvGazeHandlerParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846061"></a>

## DECLARE_INTERFACE

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18140 · function

```
DECLARE_INTERFACE(ID3DNvSMPAssist_V1)
```

AST с фрагментами · строки 18140–18158

```
18144 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,Disable)(THIS_ __in IUnknown *pDevContext, __in const NV_SMP_ASSIST_DISABLE_PARAMS *psSMPAssistDisableParams)
18144 Операция — PURE
18147 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,Enable)(THIS_ __in IUnknown *pDevContext, __in const NV_SMP_ASSIST_ENABLE_PARAMS *psSMPAssistEnableParams)
18147 Операция — PURE
18150 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,GetConstants)(THIS_ __inout NV_SMP_ASSIST_GET_CONSTANTS *psSMPAssistGetConstants)
18150 Операция — PURE
18153 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,SetupProjections)(THIS_ __in IUnknown *pDevice, __in const NV_SMP_ASSIST_SETUP_PARAMS *psSMPAssistSetupParams)
18153 Операция — PURE
18156 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(NvAPI_Status,UpdateInstancedStereoData)(THIS_ __in IUnknown *pDevice, __in const NV_SMP_ASSIST_UPDATE_INSTANCEDSTEREO_DATA_PARAMS *psSMPAssistInstancedStereoParams)
18156 Операция — PURE
```

<a id="sym-1846062"></a>

## NvAPI_D3D_InitializeSMPAssist

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18201 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_InitializeSMPAssist(__in IUnknown * pDevice,__inout NV_SMP_ASSIST_INITIALIZE_PARAMS * pSMPAssistInitParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_InitializeSMPAssist

! DESCRIPTION: Initialize SMP Assist extension. Take the SMPAssist(MRS/LMS) params from the application.
!              Provide the application with a interface pointer for future use.
!
! \since Release: 396
! \param [in]       pDevice                   Pointer to IUnknown (Currently supports ID3D11Device)
! \param [inout]    pSMPAssistInitParams      SMP Assist initialization params
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_OK                          Call succeeded.
! \retval ::NVAPI_ERROR                       Call failed.
! \retval ::NVAPI_INVALID_ARGUMENT            One of the required input arguments was NULL
! \ingroup dx
```

<a id="sym-1846063"></a>

## NvAPI_D3D_QuerySMPAssistSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18241 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_QuerySMPAssistSupport(__in IUnknown * pDev,__inout NV_QUERY_SMP_ASSIST_SUPPORT_PARAMS * pQuerySMPAssistSupportParams)
```

Комментарий исходника

```
! SUPPORTED OS:  Windows 10 and higher
!
! \ingroup dx


FUNCTION NAME: NvAPI_D3D_QuerySMPAssistSupport

! DESCRIPTION: Query SMP assist extension support.
!
! \since Release: 396
! \param [in]     pDev                                Pointer to IUnknown (Currently supports ID3D11Device)
! \param [out]    pQuerySMPAssistSupportParams        Pointer to a structure returning requested SMP assist support
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
! \retval ::NVAPI_NOT_SUPPORTED                       Requested SMP assist is not supported.
! \retval ::NVAPI_OK                                  Call succeeded. Check value of pQuerySMPAssistSupportParams->bSMPAssistSupported
! \retval ::NVAPI_INVALID_POINTER                     pDev or pQuerySMPAssistSupportParams was a NULL pointer
! \ingroup dx
```

<a id="sym-1846064"></a>

## NvAPI_D3D_GetSleepStatus

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18296 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_GetSleepStatus(__in IUnknown * pDev,__in NV_GET_SLEEP_STATUS_PARAMS * pGetSleepStatusParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_GetSleepStatus

!   DESCRIPTION: This function can be used to get the latest sleep status:
!   bLowLatencyMode indicates whether low latency mode is currently
!   enabled in the driver.
!   Note that it may not always reflect the previously requested sleep mode,
!   as the feature may not be available on the platform, or the setting has
!   been overridden by the control panel, for example.
!   bFsVrr indicates fullscreen GSYNC or GSYNC Compatible mode. It is valid
!   only when the application is in the foreground.
!   bCplVsyncOn indicates Control Panel VSYNC ON override.
!
! \since Release: 455
! \param [in] pDev                          The target device.
! \param [in] pGetSleepStatusParams         Sleep status params.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846065"></a>

## NvAPI_D3D_SetSleepMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18353 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetSleepMode(__in IUnknown * pDev,__in NV_SET_SLEEP_MODE_PARAMS * pSetSleepModeParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_SetSleepMode

!   DESCRIPTION: This function can be used to update sleep mode dynamically.
!   The settings are not dependent to each other, meaning low latency mode
!   can be enabled/disabled regardless of whether minimum interval is set or
!   not. The former is to intelligently lower latency without impacting frame
!   rate. The later is to limit frame rate (e.g. minimumIntervalUs = 10000
!   limits frame rate to 100 FPS). They work well separately and/or together.
!   Note that minimumIntervalUs usage is not limited to lowering latency, so
!   feel free to use it to limit frame rate for menu, cut scenes, etc.
!   Note that low latency mode can be enabled, and/or minimum interval can
!   be set, even without using NvAPI_D3D_Sleep(). However, without it, the
!   sleep to achieve these features would happen at a less optimal point,
!   resulting in higher overall latency.
!   The bLowLatencyBoost will request the GPU run at max clocks even in
!   scenarios where it is idle most of the frame and would normally try
!   to save power.  This can decrease latency in CPU-limited scenarios.
!   While this function can be called as often as needed, it is not
!   necessary nor recommended to call this too frequently (e.g. every frame),
!   as the settings persist for the target device.
!
! \since Release: 455
! \param [in] pDev                          The target device.
! \param [in] pSetSleepModeParams           Sleep mode params.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846066"></a>

## NvAPI_D3D_Sleep

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18384 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_Sleep(__in IUnknown * pDev)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_Sleep

!   DESCRIPTION: It is recommended to call this function at the very start of
!   each frame (e.g. before input sampling). If there is a need to sleep,
!   due to frame rate limit and/or low latency features, for example,
!   this call provides an entry point for the driver to sleep at the most
!   optimal spot to achieve the lowest latency.
!   It is recommended to call this function even when low latency mode is
!   disabled and minimum interval is 0. Other features, such as Maximum Frame
!   Rate setting, could be enabled in the control panel to benefit from this.
!   It is OK to start (or stop) using this function at any time. However,
!   when using this function, it must be called exactly once on each frame.
!   If this function is not called, after several frames, the driver would
!   fallback to sleep at its less optimal spot.
!
! \since Release: 455
! \param [in] pDev                          The target device.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846067"></a>

## NvAPI_D3D_SetReflexSync

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18429 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetReflexSync(__in IUnknown * pDev,__in NV_SET_REFLEX_SYNC_PARAMS * pSetReflexSyncParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_SetReflexSync

!   DESCRIPTION: This function can be used to enable/disable Reflex Sync,
!   and to pass in essential data for the Reflex Sync operation.
!
! \since Release: 530
! \param [in] pDev                          The target device.
! \param [in] pSetReflexSyncParams          Reflex Sync params.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846068"></a>

## NvAPI_D3D_GetLatency

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18494 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_GetLatency(__in IUnknown * pDev,__out NV_LATENCY_RESULT_PARAMS * pGetLatencyParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_GetLatency

!   DESCRIPTION: Get a latency report including the timestamps of the
!   application latency markers set with NvAPI_D3D_SetLatencyMarker as well
!   as driver, OS queue and graphics hardware times.  Requires calling
!   NvAPI_D3D_SetLatencyMarker with incrementing frameID for valid results.
!   Rendering for at least 90 frames is recommended to properly fill out the
!   structure.  The newest completed frame is at the end (element 63) and
!   is preceeded by older frames.  If not enough frames are valid then all
!   frames are returned with all zeroes.
!
! \since Release: 455
! \param [in] pDev                          The target device
! \param [in] pGetLatencyParams             The latency result structure.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846069"></a>

## NvAPI_D3D_SetLatencyMarker

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18565 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetLatencyMarker(__in IUnknown * pDev,__in NV_LATENCY_MARKER_PARAMS * pSetLatencyMarkerParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_SetLatencyMarker

!   DESCRIPTION: Set a latency marker to be tracked by the
!   NvAPI_D3D_GetLatency function. SIMULATION_START must be the first marker
!   sent in a frame, after the previous frame's Sleep call (if used).
!   INPUT_SAMPLE may be sent to record the moment user input was sampled and
!   should come between SIMULATION_START and SIMULATION_END.
!   RENDERSUBMIT_START should come before any Direct3D calls are made for
!   the given frame and RENDERSUBMIT_END should come before calling Present.
!   PRESENT_START and END should wrap the Present call to inform the driver
!   of a present block done by the OS before the driver receives the Present.
!   TRIGGER_FLASH tells the driver to render its flash indicator for latency
!   testing, typically driven by a mouse click.
!   The frameID can start at an abitrary moment in the application lifetime
!   but must strictly increment from that point forward for consistent results.
!
! \since Release: 455
! \param [in] pDev                          Pointer to the target device
! \param [in] pSetLatencyMarkerParams       Pointer to the latency marker structure
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846070"></a>

## NvAPI_D3D12_SetAsyncFrameMarker

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18604 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetAsyncFrameMarker(__in ID3D12CommandQueue * pCommandQueue,__in NV_ASYNC_FRAME_MARKER_PARAMS * pSetAsyncFrameMarkerParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_SetAsyncFrameMarker

!   DESCRIPTION: Set an async frame marker for present and out-of-band render tracking.
!
! \since Release: 520
! \param [in] pCommandQueue               Pointer to the D3D12CommandQueue
! \param [in] pSetAsyncFrameMarkerParams  Pointer to the async frame marker structure
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846071"></a>

## NvAPI_D3D11_SetAsyncFrameMarker

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18625 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_SetAsyncFrameMarker(__in IUnknown * pDevice,__in NV_ASYNC_FRAME_MARKER_PARAMS * pSetAsyncFrameMarkerParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_SetAsyncFrameMarker

!   DESCRIPTION: Set an async frame marker for present and out-of-band render tracking.
!
! \since Release: 565
! \param [in] pDevice                     Pointer to the target device
! \param [in] pSetAsyncFrameMarkerParams  Pointer to the async frame marker structure
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846072"></a>

## NvAPI_D3D12_NotifyOutOfBandCommandQueue

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18660 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_NotifyOutOfBandCommandQueue(__in ID3D12CommandQueue * pCommandQueue,__in NV_OUT_OF_BAND_CQ_TYPE cqType)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_NotifyOutOfBandCommandQueue

!   DESCRIPTION: Notifies the driver that this command queue runs out of band
!                from the application's frame cadence.
!
! \since Release: 520
! \param [in] pCommandQueue   The D3D12CommandQueue
! \param [in] cqType          The type of out of band command queue
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846073"></a>

## NvAPI_D3D12_SetCreateCommandQueueLowLatencyHint

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18681 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetCreateCommandQueueLowLatencyHint(__in ID3D12Device * pDevice)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_SetCreateCommandQueueLowLatencyHint

!   DESCRIPTION: Reserved call.
!
! \since Release: 530
! \param [in] pDevice         The creating device
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846074"></a>

## NvAPI_D3D12_CreateCubinComputeShaderExV2

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18706 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCubinComputeShaderExV2(__inout NVAPI_D3D12_CREATE_CUBIN_SHADER_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846075"></a>

## NvAPI_D3D12_CreateCubinComputeShader

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18711 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCubinComputeShader(__in ID3D12Device * pDevice,__in const void * pCubin,__in NvU32 size,__in NvU32 blockX,__in NvU32 blockY,__in NvU32 blockZ,__out NVDX_ObjectHandle * phShader)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846076"></a>

## NvAPI_D3D12_CreateCubinComputeShaderEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18722 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCubinComputeShaderEx(__in ID3D12Device * pDevice,__in const void * pCubin,__in NvU32 size,__in NvU32 blockX,__in NvU32 blockY,__in NvU32 blockZ,__in NvU32 dynSharedMemBytes,__in const char * pShaderName,__out NVDX_ObjectHandle * phShader)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846077"></a>

## NvAPI_D3D12_CreateCubinComputeShaderWithName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18735 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCubinComputeShaderWithName(__in ID3D12Device * pDevice,__in const void * pCubin,__in NvU32 size,__in NvU32 blockX,__in NvU32 blockY,__in NvU32 blockZ,__in const char * pShaderName,__out NVDX_ObjectHandle * phShader)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846078"></a>

## NvAPI_D3D12_LaunchCubinShader

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18747 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_LaunchCubinShader(__in ID3D12GraphicsCommandList * pCommandList,__in NVDX_ObjectHandle hShader,__in NvU32 gridX,__in NvU32 gridY,__in NvU32 gridZ,__in const void * pParams,__in NvU32 paramSize)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846079"></a>

## NvAPI_D3D12_DestroyCubinComputeShader

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18758 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_DestroyCubinComputeShader(__in ID3D12Device * pDevice,__in NVDX_ObjectHandle hShader)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846080"></a>

## NvAPI_D3D12_GetCudaMergedTextureSamplerObject

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18779 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetCudaMergedTextureSamplerObject(__inout NVAPI_D3D12_GET_CUDA_MERGED_TEXTURE_SAMPLER_OBJECT_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846081"></a>

## NvAPI_D3D12_GetCudaIndependentDescriptorObject

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18802 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetCudaIndependentDescriptorObject(__inout NVAPI_D3D12_GET_CUDA_INDEPENDENT_DESCRIPTOR_OBJECT_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846082"></a>

## NvAPI_D3D12_GetCudaTextureObject

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18807 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetCudaTextureObject(__in ID3D12Device * pDevice,__in D3D12_CPU_DESCRIPTOR_HANDLE texDesc,__in D3D12_CPU_DESCRIPTOR_HANDLE smpDesc,__out NvU32 * pTextureHandle)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846083"></a>

## NvAPI_D3D12_GetCudaSurfaceObject

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18815 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetCudaSurfaceObject(__in ID3D12Device * pDevice,__in D3D12_CPU_DESCRIPTOR_HANDLE uavDesc,__out NvU32 * pSurfaceHandle)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846084"></a>

## NvAPI_D3D12_IsFatbinPTXSupported

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18822 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_IsFatbinPTXSupported(__in ID3D12Device * pDevice,__out bool * pSupported)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846085"></a>

## NvAPI_D3D12_CreateCuModule

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18828 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCuModule(__in ID3D12Device * pDevice,__in const void * pBlob,__in NvU32 size,__out NVDX_ObjectHandle * phModule)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846086"></a>

## NvAPI_D3D12_EnumFunctionsInModule

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18836 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_EnumFunctionsInModule(__in ID3D12Device * pDevice,__in NVDX_ObjectHandle hModule,__inout NvU32 * pArraySize,__out const char ** const pFunctionNames)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846087"></a>

## NvAPI_D3D12_CreateCuFunction

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18844 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCuFunction(__in ID3D12Device * pDevice,__in NVDX_ObjectHandle hModule,__in const char * pName,__out NVDX_ObjectHandle * phFunction)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846088"></a>

## NvAPI_D3D12_LaunchCuKernelChain

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18870 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_LaunchCuKernelChain(__in ID3D12GraphicsCommandList * pCommandList,__in const NVAPI_CU_KERNEL_LAUNCH_PARAMS * pKernels,__in NvU32 numKernels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846089"></a>

## NvAPI_D3D12_LaunchCuKernelChainEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18891 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_LaunchCuKernelChainEx(__in ID3D12GraphicsCommandList * pCommandList,__in const NVAPI_CU_KERNEL_LAUNCH_PARAMS_EX * pKernels,__in NvU32 numKernels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846090"></a>

## NvAPI_D3D12_DestroyCuModule

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18899 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_DestroyCuModule(__in ID3D12Device * pDevice,__in NVDX_ObjectHandle hModule)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846091"></a>

## NvAPI_D3D12_DestroyCuFunction

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18905 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_DestroyCuFunction(__in ID3D12Device * pDevice,__in NVDX_ObjectHandle hFunction)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846092"></a>

## NvAPI_D3D11_CreateCubinComputeShaderExV2

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18931 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateCubinComputeShaderExV2(__inout NVAPI_D3D11_CREATE_CUBIN_SHADER_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846093"></a>

## NvAPI_D3D11_CreateCubinComputeShader

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18940 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateCubinComputeShader(__in ID3D11Device * pDevice,__in const void * pCubin,__in NvU32 size,__in NvU32 blockX,__in NvU32 blockY,__in NvU32 blockZ,__out NVDX_ObjectHandle * phShader)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846094"></a>

## NvAPI_D3D11_CreateCubinComputeShaderEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18951 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateCubinComputeShaderEx(__in ID3D11Device * pDevice,__in const void * pCubin,__in NvU32 size,__in NvU32 blockX,__in NvU32 blockY,__in NvU32 blockZ,__in NvU32 dynSharedMemBytes,__in const char * pShaderName,__out NVDX_ObjectHandle * phShader)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846095"></a>

## NvAPI_D3D11_CreateCubinComputeShaderWithName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18964 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateCubinComputeShaderWithName(__in ID3D11Device * pDevice,__in const void * pCubin,__in NvU32 size,__in NvU32 blockX,__in NvU32 blockY,__in NvU32 blockZ,__in const char * pShaderName,__out NVDX_ObjectHandle * phShader)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846096"></a>

## NvAPI_D3D11_LaunchCubinShader

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18977 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_LaunchCubinShader(__in ID3D11DeviceContext * pDeviceContext,__in NVDX_ObjectHandle hShader,__in NvU32 gridX,__in NvU32 gridY,__in NvU32 gridZ,__in const void * pParams,__in NvU32 paramSize,__in const NVDX_ObjectHandle * pReadResources,__in NvU32 numReadResources,__in const NVDX_ObjectHandle * pWriteResources,__in NvU32 numWriteResources)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846097"></a>

## NvAPI_D3D11_DestroyCubinComputeShader

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18992 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_DestroyCubinComputeShader(__in ID3D11Device * pDevice,__in NVDX_ObjectHandle hShader)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846098"></a>

## NvAPI_D3D11_IsFatbinPTXSupported

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 18998 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_IsFatbinPTXSupported(__in ID3D11Device * pDevice,__out bool * pSupported)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846099"></a>

## NvAPI_D3D11_GetCudaIndependentViewObject

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19046 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_GetCudaIndependentViewObject(__inout NVAPI_D3D11_GET_CUDA_INDEPENDENT_VIEW_OBJECT_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846100"></a>

## NvAPI_D3D11_GetCudaMergedTextureSamplerObject

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19065 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_GetCudaMergedTextureSamplerObject(__inout NVAPI_D3D11_GET_CUDA_MERGED_TEXTURE_SAMPLER_OBJECT_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846101"></a>

## NvAPI_D3D11_CreateUnorderedAccessView

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19071 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateUnorderedAccessView(__in ID3D11Device * pDevice,__in ID3D11Resource * pResource,__in const D3D11_UNORDERED_ACCESS_VIEW_DESC * pDesc,__out ID3D11UnorderedAccessView ** ppUAV,__out NvU32 * pDriverHandle)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846102"></a>

## NvAPI_D3D11_CreateShaderResourceView

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19080 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateShaderResourceView(__in ID3D11Device * pDevice,__in ID3D11Resource * pResource,__in const D3D11_SHADER_RESOURCE_VIEW_DESC * pDesc,__out ID3D11ShaderResourceView ** ppSRV,__out NvU32 * pDriverHandle)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846103"></a>

## NvAPI_D3D11_CreateSamplerState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19089 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateSamplerState(__in ID3D11Device * pDevice,__in const D3D11_SAMPLER_DESC * pSamplerDesc,__out ID3D11SamplerState ** ppSamplerState,__out NvU32 * pDriverHandle)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846104"></a>

## NvAPI_D3D11_GetCudaTextureObject

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19097 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_GetCudaTextureObject(__in ID3D11Device * pDevice,__in NvU32 srvDriverHandle,__in NvU32 samplerDriverHandle,__out NvU32 * pCudaTextureHandle)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846105"></a>

## NvAPI_D3D11_GetResourceGPUVirtualAddress

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19105 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_GetResourceGPUVirtualAddress(__in ID3D11Device * pDevice,__in const NVDX_ObjectHandle hResource,__out NvU64 * pGpuVA)
```

Комментарий исходника

```
Experimental API for internal use. DO NOT USE!
! SUPPORTED OS:  Windows 10 and higher
!
```

<a id="sym-1846106"></a>

## NvAPI_D3D12_GetRaytracingCaps

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19228 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetRaytracingCaps(__in ID3D12Device * pDevice,__in NVAPI_D3D12_RAYTRACING_CAPS_TYPE type,__out void * pData,__in size_t dataSize)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_GetRaytracingCaps

! DESCRIPTION: Query raytracing capabilities of a device.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 520
!
! \param [in]     pDevice     Pointer to the device on which raytracing caps should be queried from.
! \param [in]     type        Raytracing caps type requested. (ex: NVAPI_D3D12_RAYTRACING_CAPS_TYPE_THREAD_REORDERING)
! \param [out]    pData       Pointer to memory that receives caps. (ex: NVAPI_D3D12_RAYTRACING_THREAD_REORDERING_CAPS*)
! \param [in]     dataSize    Size in bytes to return to pData. Must match the size of the caps data requested. (ex: sizeof(NVAPI_D3D12_RAYTRACING_THREAD_REORDERING_CAPS))
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as an argument
! \retval ::NVAPI_INVALID_ARGUMENT     At least one of the arguments are invalid
! \retval ::NVAPI_ERROR                Error occurred
! \ingroup dx
```

<a id="sym-1846107"></a>

## NvAPI_D3D12_EnableRaytracingValidation

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19272 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_EnableRaytracingValidation(__in ID3D12Device5 * pDevice,__in NVAPI_D3D12_RAYTRACING_VALIDATION_FLAGS flags)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_EnableRaytracingValidation

! DESCRIPTION: Enable raytracing validation for a device.
!              This function must be called before any other raytracing-related function
!              is invoked on the device. Raytracing validation can only be enabled when
!              the NV_ALLOW_RAYTRACING_VALIDATION envvar is set to 1.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 545
!
! \param [in]     pDevice             Pointer to the device on which raytracing validation should be enabled.
! \param [in]     flags               Raytracing validation flags.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as device argument
! \retval ::NVAPI_INVALID_ARGUMENT     An unsupported flag was specified
! \retval ::NVAPI_INVALID_CALL         The call was made too late (other raytracing-related calls have already been made)
! \retval ::NVAPI_ACCESS_DENIED        Validation is not allowed by envvar
! \ingroup dx
```

<a id="sym-1846108"></a>

## NvAPI_D3D12_RegisterRaytracingValidationMessageCallback

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19323 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_RegisterRaytracingValidationMessageCallback(__in ID3D12Device5 * pDevice,__in NVAPI_D3D12_RAYTRACING_VALIDATION_MESSAGE_CALLBACK pfnMessageCallback,__in_opt void * pUserData,__out void ** pHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_RegisterRaytracingValidationMessageCallback

! DESCRIPTION: Register a message callback for raytracing validation messages.
!              The provided callback may be invoked by the driver using any thread at any time until the callback is unregistered.
!              It is invalid to register/unregister callbacks from within the callback.
!              It is invalid to create or destroy objects for the device or record commands onto command lists from within the callback.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 545
!
! \param [in]     pDevice             Pointer to the device from which to obtain raytracing validation messages.
! \param [in]     pfnMessageCallback  Callback used to report validation messages.
! \param [in]     pUserData           [optional] User data to pass as argument to message callback.
! \param [out]    pHandle             Handle that may be used to unregister the callback.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as an argument
! \ingroup dx
```

<a id="sym-1846109"></a>

## NvAPI_D3D12_UnregisterRaytracingValidationMessageCallback

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19354 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_UnregisterRaytracingValidationMessageCallback(__in ID3D12Device5 * pDevice,__in void * handle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_UnregisterRaytracingValidationMessageCallback

! DESCRIPTION: Unregister a previously registered message callback for raytracing validation messages.
!              The provided callback will not be invoked once the unregister call has returned.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 545
!
! \param [in]     pDevice             Pointer to the device from which to stop obtaining raytracing validation messages.
! \param [in]     handle              Handle to which callback should be unregistered, obtained at registration.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as device argument
! \retval ::NVAPI_INVALID_ARGUMENT     Callback handle not recognized
! \ingroup dx
```

<a id="sym-1846110"></a>

## NvAPI_D3D12_FlushRaytracingValidationMessages

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19383 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_FlushRaytracingValidationMessages(__in ID3D12Device5 * pDevice)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_FlushRaytracingValidationMessages

! DESCRIPTION: Flush any validation messages that have not yet been reported.
!              This guarantees that any validation messages for work which is known to be complete on the GPU
!              at the time of the call are reported to registered callbacks.
!              This operation is lightweight if the flushed device does not have raytracing validation enabled.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 545
!
! \param [in]     pDevice     Pointer to the device on which raytracing validation messages should be flushed.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as device argument
! \ingroup dx
```

<a id="sym-1846111"></a>

## NvAPI_D3D12_GetRaytracingDisplacementMicromapArrayPrebuildInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19508 · prototype

```
NvAPI_D3D12_GetRaytracingDisplacementMicromapArrayPrebuildInfo(__in ID3D12Device5 * pDevice,__inout NVAPI_GET_RAYTRACING_DISPLACEMENT_MICROMAP_ARRAY_PREBUILD_INFO_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846112"></a>

## NvAPI_D3D12_GetRaytracingOpacityMicromapArrayPrebuildInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19629 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetRaytracingOpacityMicromapArrayPrebuildInfo(__in ID3D12Device5 * pDevice,__inout NVAPI_GET_RAYTRACING_OPACITY_MICROMAP_ARRAY_PREBUILD_INFO_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_GetRaytracingOpacityMicromapArrayPrebuildInfo

! DESCRIPTION: Query conservative memory requirements for building an OMM (Opacity Micromap) Array.
!              The returned size is conservative for OMM Array builds containing
!              a lower or equal number of entries for each resolution and format combination.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 520
!
! \param [in]     pDevice                      Device on which the OMM Array will be built.
! \param [in,out] pParams                      Wrapper around the inputs and outputs of the function.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846113"></a>

## NvAPI_D3D12_SetCreatePipelineStateOptions

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19687 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_SetCreatePipelineStateOptions(__in ID3D12Device5 * pDevice,__in const NVAPI_D3D12_SET_CREATE_PIPELINE_STATE_OPTIONS_PARAMS * pState)
```

Комментарий исходника

```
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846114"></a>

## NvAPI_D3D12_CheckDriverMatchingIdentifierEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 19747 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CheckDriverMatchingIdentifierEx(__in ID3D12Device5 * pDevice,__inout NVAPI_CHECK_DRIVER_MATCHING_IDENTIFIER_EX_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_CheckDriverMatchingIdentifierEx

! DESCRIPTION: This function is an extension of <tt>ID3D12Device5::CheckDriverMatchingIdentifier()</tt> with additional serialized data types.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 520
!
! \param [in]     pDevice                      Device on which the data will be deserialized.
! \param [in,out] pParams                      Wrapper around the inputs and outputs of the function.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846115"></a>

## NvAPI_D3D12_GetRaytracingAccelerationStructurePrebuildInfoEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20058 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetRaytracingAccelerationStructurePrebuildInfoEx(__in ID3D12Device5 * pDevice,__inout NVAPI_GET_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO_EX_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_GetRaytracingAccelerationStructurePrebuildInfoEx

! DESCRIPTION: This function is an extension of <tt>ID3D12Device5::GetRaytracingAccelerationStructurePrebuildInfo()</tt> with additional input types.
!
! \note Only supported on GPUs capable of DXR.
!       Some of the flags and fields have further restrictions, in which case their description will include a note with more details.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 520
!
! \param [in]     pDevice                      Device on which the acceleration structure will be built.
! \param [in,out] pParams                      Wrapper around the inputs and outputs of the function.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846116"></a>

## NvAPI_D3D12_BuildRaytracingOpacityMicromapArray

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20153 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_BuildRaytracingOpacityMicromapArray(__in ID3D12GraphicsCommandList4 * pCommandList,__in NVAPI_BUILD_RAYTRACING_OPACITY_MICROMAP_ARRAY_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_BuildRaytracingOpacityMicromapArray

! DESCRIPTION: Construct OMM Array for a collection of OMMs on the GPU.
!              The CPU-side input buffers are not referenced after this call.
!              The GPU-side input resources are not referenced after the build has concluded after <tt>ExecuteCommandList()</tt>.
!              Additionally, the application may optionally output postbuild information immediately after the build.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 520
!
! \param [in] pCommandList                     Command list on which the command will execute.
! \param [in] pParams                          Wrapper around the inputs and outputs of the function.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval NVAPI_INVALID_COMBINATION            <tt>pParams->pPostbuildInfoDescs</tt> was set to \c NULL while <tt>pParams->numPostbuildInfoDescs</tt> is non zero.
!
! \ingroup dx
```

<a id="sym-1846117"></a>

## NvAPI_D3D12_RelocateRaytracingOpacityMicromapArray

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20193 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_RelocateRaytracingOpacityMicromapArray(__in ID3D12GraphicsCommandList4 * pCommandList,__in const NVAPI_RELOCATE_RAYTRACING_OPACITY_MICROMAP_ARRAY_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_RelocateRaytracingOpacityMicromapArray

! DESCRIPTION: Makes the OMM Array usable at its current location in memory.
!              An OMM Array that has been copied to a new location must be relocated using this function before it may be attached to any BLAS.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 520
!
! \param [in] pCommandList                     Command list on which the command will execute.
! \param [in] pParams                          Wrapper around the inputs and outputs of the function.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846118"></a>

## NvAPI_D3D12_BuildRaytracingDisplacementMicromapArray

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20290 · prototype

```
NvAPI_D3D12_BuildRaytracingDisplacementMicromapArray(__in ID3D12GraphicsCommandList4 * pCommandList,__in NVAPI_BUILD_RAYTRACING_DISPLACEMENT_MICROMAP_ARRAY_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846119"></a>

## NvAPI_D3D12_RelocateRaytracingDisplacementMicromapArray

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20332 · prototype

```
NvAPI_D3D12_RelocateRaytracingDisplacementMicromapArray(__in ID3D12GraphicsCommandList4 * pCommandList,__in const NVAPI_RELOCATE_RAYTRACING_DISPLACEMENT_MICROMAP_ARRAY_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846120"></a>

## NvAPI_D3D12_EmitRaytracingDisplacementMicromapArrayPostbuildInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20375 · prototype

```
NvAPI_D3D12_EmitRaytracingDisplacementMicromapArrayPostbuildInfo(__in ID3D12GraphicsCommandList4 * pCommandList,__in const NVAPI_EMIT_RAYTRACING_DISPLACEMENT_MICROMAP_ARRAY_POSTBUILD_INFO_PARAMS * pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846121"></a>

## NvAPI_D3D12_EmitRaytracingOpacityMicromapArrayPostbuildInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20416 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_EmitRaytracingOpacityMicromapArrayPostbuildInfo(__in ID3D12GraphicsCommandList4 * pCommandList,__in const NVAPI_EMIT_RAYTRACING_OPACITY_MICROMAP_ARRAY_POSTBUILD_INFO_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_EmitRaytracingOpacityMicromapArrayPostbuildInfo

! DESCRIPTION: Emits information about one or more OMM Arrays, only available after the OMM Array constructions have finished.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 520
!
! \param [in] pCommandList                     Command list on which the command will execute.
! \param [in] pParams                          Wrapper around the inputs and outputs of the function.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \ingroup dx
```

<a id="sym-1846122"></a>

## NvAPI_D3D12_BuildRaytracingAccelerationStructureEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20478 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_BuildRaytracingAccelerationStructureEx(__in ID3D12GraphicsCommandList4 * pCommandList,__in const NVAPI_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_EX_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_BuildRaytracingAccelerationStructureEx

! DESCRIPTION: Perform an acceleration structure build on the GPU.
!              Also optionally output postbuild information immediately after the build.
!              This function is an extension of <tt>ID3D12GraphicsCommandList4::BuildRaytracingAccelerationStructure()</tt> with additional serialized data types.
!
! \note Only supported on GPUs capable of DXR.
!       Some of the flags and fields have further restrictions, in which case their description will include a note with more details.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 520
!
! \param [in] pCommandList                     Command list on which the command will execute.
! \param [in] pParams                          Wrapper around the inputs and outputs of the function.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval NVAPI_INVALID_COMBINATION            <tt>pParams->pPostbuildInfoDescs</tt> was set to \c NULL while <tt>pParams->numPostbuildInfoDescs</tt> is non zero.
!
! \ingroup dx
```

<a id="sym-1846123"></a>

## NvAPI_D3D12_QueryWorkstationFeatureProperties

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20610 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_QueryWorkstationFeatureProperties(__in ID3D12Device * pDevice,__inout NVAPI_D3D12_WORKSTATION_FEATURE_PROPERTIES_PARAMS * pWorkstationFeatureProperties)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_QueryWorkstationFeatureProperties

!   DESCRIPTION: This API returns information about the properties of specific workstation features on the specified device.
!
! \since Release: 530
!
! \param [in]     pDevice                         The ID3D12Device device which is queried for feature properties
! \param [inout]  pWorkstationFeatureProperties   Pointer to a structure containing workstation feature query information.
!
! \return ::NVAPI_OK                     the call succeeded
! \return ::NVAPI_ERROR                  the call failed
! \return ::NVAPI_NO_IMPLEMENTATION      the API is not implemented
! \return ::NVAPI_INVALID_POINTER        an invalid pointer was passed as an argument
! \retval ::NVAPI_API_NOT_INITIALIZED    NvAPI not initialized
!
! SUPPORTED OS:  Windows 10 and higher
!
! \ingroup dx
```

<a id="sym-1846124"></a>

## NvAPI_D3D12_CreateCommittedRDMABuffer

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20645 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_CreateCommittedRDMABuffer(__in ID3D12Device * pDevice,__in NvU64 size,__in NvU32 heapCreationNodeMask,__in NvU32 heapVisibleNodeMask,__in REFIID riidResource,__out void ** ppvResource,__out void ** ppRDMAAddress)
```

Комментарий исходника

```
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.
!
! \endcode
! \ingroup dx
```

<a id="sym-1846125"></a>

## NvAPI_D3D12_ConvertCooperativeVectorMatrix

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20766 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_ConvertCooperativeVectorMatrix(__in ID3D12Device * pDevice,__in ID3D12GraphicsCommandList * pCommandList,__in NVAPI_CONVERT_COOPERATIVE_VECTOR_MATRIX_DESC const * const pDesc)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_ConvertCooperativeVectorMatrix

!   DESCRIPTION: Queries the size of a cooperative vector matrix or converts a matrix to another layout and type. Performs a single conversion using descriptor pointed to by pDesc.
!                For multiple conversions in a single API call, use NvAPI_D3D12_ConvertCooperativeVectorMatrixMultiple.
!                If both the source (src) and destination (dst) allocations reside on the host, the conversion is run on the host.
!                Conversely, if both allocations are on the device, the conversion is run on the device.
!                Note that conversions between host and device allocations (and vice versa) are not supported.
!                If pDstData is `NULL`, then the number of bytes required to store the converted matrix is returned in pDstSize.
!                Otherwise, pDstSize must point to a variable set by the user to the number of bytes in pDstData, and on return the
!                variable is overwritten with the number of bytes actually written to pDstData.
!                pSrcData can be `NULL` when pDstData is `NULL`. If pDstSize is less than the number of bytes required to store the
!                converted matrix, no bytes will be written, and NVAPI_INSUFFICIENT_BUFFER will be returned instead of NVAPI_OK, to indicate that not enough space was provided.
!                The size of the destination is only a function of the destination layout information, and does not depend on the source layout information.
!                If srcLayout is row-major or column-major, then srcStride should be greater than the length of a row/column, and a multiple of the element size.
!                If dstLayout is row-major or column-major, then dstStride should be greater than the length of a row/column, and a multiple of the element size.
!                If srcComponentType is not a supported MatrixInterpretation value as reported by NvAPI_D3D12_GetPhysicalDeviceCooperativeVectorProperties() then srcComponentType should be `NVAPI_COOPERATIVE_VECTOR_COMPONENT_TYPE_FLOAT32`.
!                If dstComponentType is not a supported MatrixInterpretation value as reported by NvAPI_D3D12_GetPhysicalDeviceCooperativeVectorProperties() then dstComponentType should be `NVAPI_COOPERATIVE_VECTOR_COMPONENT_TYPE_FLOAT32`.
!                If srcComponentType and dstComponentType are not equal, then one should be `NVAPI_COOPERATIVE_VECTOR_COMPONENT_TYPE_FLOAT32`  or `NVAPI_COOPERATIVE_VECTOR_COMPONENT_TYPE_FLOAT16` and the other should be a lower-precision floating-point type.
!                If dstComponentType is `NVAPI_COOPERATIVE_VECTOR_COMPONENT_TYPE_FLOAT_E4M3` or `NVAPI_COOPERATIVE_VECTOR_COMPONENT_TYPE_FLOAT_E5M2`, then dstLayout should be `NVAPI_COOPERATIVE_VECTOR_MATRIX_LAYOUT_INFERENCING_OPTIMAL` or `NVAPI_COOPERATIVE_VECTOR_MATRIX_LAYOUT_TRAINING_OPTIMAL`.
!
! \since Release: 570
! SUPPORTED OS:  Windows 10 and higher
!
! \param [in] pDevice       Pointer to the ID3D12Device created by application.
! \param [in] pCommandList  Pointer to ID3D12GraphicsCommandList for device side conversion. Ignored if host side conversion is desired.
! \param [in] pDesc         Pointer to NVAPI_CONVERT_COOPERATIVE_VECTOR_MATRIX_DESC created by app
!
! \retval NVAPI_OK                          Conversion done succesfully.
! \retval NVAPI_API_NOT_INITIALIZED         NvAPI was not yet initialized.
! \retval NVAPI_INVALID_POINTER             pDevice and/or pDesc is NULL.
! \retval NVAPI_INVALID_COMBINATION         Either src and dst data are both not on CPU/GPU or both are on GPU but pCommandList is NULL.
! \retval NVAPI_INSUFFICIENT_BUFFER         Destination size passed was not enough for the conversion result.
! \retval NVAPI_INCOMPATIBLE_STRUCT_VERSION Incompatible structure version of pDesc.
! \retval NVAPI_ERROR                       Generic error.
! \retval NVAPI_OUT_OF_MEMORY               Internal allocation failed.
!
! \ingroup dx
```

<a id="sym-1846126"></a>

## NvAPI_D3D12_ConvertCooperativeVectorMatrixMultiple

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20799 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_ConvertCooperativeVectorMatrixMultiple(__in ID3D12Device * pDevice,__in ID3D12GraphicsCommandList * pCommandList,__in NVAPI_CONVERT_COOPERATIVE_VECTOR_MATRIX_DESC const * const pDesc,__in NvU32 descCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_ConvertCooperativeVectorMatrixMultiple

!   DESCRIPTION: Queries the size of a cooperative vector matrix or converts a matrix to another layout and type.
!                Can perform multiple conversions in a single API call. The number of descriptors pointed to by pDesc is specified using descCount.
!                Function returns error if any of the conversions fail and does not process further conversions.
!                Behavior is same as NvAPI_D3D12_ConvertCooperativeVectorMatrix if descCount is equal to 1.
!                If both the source (src) and destination (dst) allocations reside on the host, the conversion is run on the host.
!                See NvAPI_D3D12_ConvertCooperativeVectorMatrix documentation for valid usage.
!
! \since Release: 570
! SUPPORTED OS:  Windows 10 and higher
!
! \param [in] pDevice       Pointer to the ID3D12Device created by application.
! \param [in] pCommandList  Pointer to ID3D12GraphicsCommandList for device side conversion. Ignored if host side conversion is desired.
! \param [in] pDesc         Pointer to NVAPI_CONVERT_COOPERATIVE_VECTOR_MATRIX_DESC created by app.
! \param [in] desCount      Specifies the count of NVAPI_CONVERT_COOPERATIVE_VECTOR_MATRIX_DESC descriptors pointed to by pDesc. Must be greater than 0.
!
! \retval NVAPI_OK                          Conversion done succesfully.
! \retval NVAPI_API_NOT_INITIALIZED         NvAPI was not yet initialized.
! \retval NVAPI_INVALID_POINTER             pDevice and/or pDesc is NULL.
! \retval NVAPI_INVALID_ARGUMENT            descCount is 0.
! \retval NVAPI_INVALID_COMBINATION         Either src and dst data are both not on CPU/GPU or both are on GPU but pCommandList is NULL.
! \retval NVAPI_INSUFFICIENT_BUFFER         Destination size passed was not enough for the conversion result.
! \retval NVAPI_INCOMPATIBLE_STRUCT_VERSION Incompatible structure version of pDesc.
! \retval NVAPI_ERROR                       Generic error.
! \retval NVAPI_OUT_OF_MEMORY               Internal allocation failed.
!
! \ingroup dx
```

<a id="sym-1846127"></a>

## NvAPI_D3D12_GetPhysicalDeviceCooperativeVectorProperties

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 20847 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetPhysicalDeviceCooperativeVectorProperties(__in ID3D12Device * pDevice,__inout NvU32 * pPropertyCount,__inout NVAPI_COOPERATIVE_VECTOR_PROPERTIES * pProperties)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_GetPhysicalDeviceCooperativeVectorProperties

!   DESCRIPTION: Enumerates supported cooperative vector types combinations.
!                If pProperties is `NULL`, then the number of cooperative vector properties available is returned in pPropertyCount.
!                Otherwise, pPropertyCount must point to a variable set by the user to the number of elements in the pProperties array,
!                and on return the variable is overwritten with the number of structures actually written to pProperties.
!                If pPropertyCount is less than the number of cooperative vector properties available, at most pPropertyCount structures will be
!                written, and status will be NVAPI_INSUFFICIENT_BUFFER to indicate that not all the available cooperative vector properties were returned.
!
! \since Release: 570
! SUPPORTED OS:  Windows 10 and higher
!
! \param [in]    pDevice       Pointer to the ID3D12Device created by application.
! \param [inout] propertyCount Number of cooperative vector properties available or queried
! \param [inout] pProperties   Is either `NULL` or a pointer to an array of NVAPI_COOPERATIVE_VECTOR_PROPERTIES structures.
!
! \retval NVAPI_OK                          Properties returned succesfully
! \retval NVAPI_API_NOT_INITIALIZED         NvAPI was not yet initialized.
! \retval NVAPI_INSUFFICIENT_BUFFER         Not an error but all supported properties could not be written into as propertyCount was insufficient.
! \retval NVAPI_INVALID_POINTER             pDevice is NULL.
! \retval NVAPI_ERROR                       Generic error.
! \retval NVAPI_OUT_OF_MEMORY               Internal allocation failed.
!
! \ingroup dx
```

<a id="sym-1846128"></a>

## NvAPI_D3D12_GetRaytracingMultiIndirectClusterOperationRequirementsInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21040 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetRaytracingMultiIndirectClusterOperationRequirementsInfo(__in ID3D12Device5 * pDevice,__inout const NVAPI_GET_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_REQUIREMENTS_INFO_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_GetRaytracingMultiIndirectClusterOperationRequirementsInfo

! DESCRIPTION: Function call used to determine the memory requirements for a future call to NvAPI_D3D12_RaytracingExecuteMultiIndirectClusterOperation
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 560
!
! \param [in]     pDevice              The D3D device that owns the command list the future call to NvAPI_D3D12_RaytracingExecuteMultiIndirectClusterOperation will be made from
! \param [in]     pParams              API parameters
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as pDevice, pParams, pParams->pInput
!                                      or pParams->pInfo argument
! \retval ::NVAPI_INVALID_ARGUMENT     The pParams->pInfo parameter was set in an invalid way
! \ingroup dx
```

<a id="sym-1846129"></a>

## NvAPI_D3D12_RaytracingExecuteMultiIndirectClusterOperation

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21204 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_RaytracingExecuteMultiIndirectClusterOperation(__in ID3D12GraphicsCommandList4 * pCommandList,__in const NVAPI_RAYTRACING_EXECUTE_MULTI_INDIRECT_CLUSTER_OPERATION_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_RaytracingExecuteMultiIndirectClusterOperation

! DESCRIPTION: Execute a multi indirect cluster operation
!              The CPU-side input buffers are not referenced after this call.
!              The GPU-side input resources are not referenced after the build has concluded after <tt>ExecuteCommandList()</tt>.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 560
!
! \param [in]     pCommandList         DX command list
! \param [in]     pParams              API parameters
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as command list, pParams or a required field within the pParams argument
! \retval ::NVAPI_INVALID_ARGUMENT     The pParams parameter was set in an invalid way
! \ingroup dx
```

<a id="sym-1846130"></a>

## NvAPI_D3D12_GetRaytracingPartitionedTlasIndirectPrebuildInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21275 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_GetRaytracingPartitionedTlasIndirectPrebuildInfo(__in ID3D12Device5 * pDevice,__inout const NVAPI_GET_BUILD_RAYTRACING_PARTITIONED_TLAS_INDIRECT_PREBUILD_INFO_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_GetRaytracingPartitionedTlasIndirectPrebuildInfo

! DESCRIPTION: Function call used to determine the memory requirements for a Partitioned TLAS
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 560
!
! \param [in]     pDevice              The D3D device that will own the Partitioned TLAS
! \param [in,out] pParams              API parameters
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as device or pParams argument
! \retval ::NVAPI_INVALID_ARGUMENT     The pParams parameter was set in an invalid way
! \ingroup dx
```

<a id="sym-1846131"></a>

## NvAPI_D3D12_BuildRaytracingPartitionedTlasIndirect

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21406 · prototype

```
NVAPI_INTERFACE NvAPI_D3D12_BuildRaytracingPartitionedTlasIndirect(__in ID3D12GraphicsCommandList4 * pCommandList,__in const NVAPI_BUILD_RAYTRACING_PARTITIONED_TLAS_INDIRECT_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D12_BuildRaytracingPartitionedTlasIndirect

! DESCRIPTION: Builds a Partitioned TLAS
!              The CPU-side input buffers are not referenced after this call.
!              The GPU-side input resources are not referenced after the build has concluded after <tt>ExecuteCommandList()</tt>.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 560
!
! \param [in]     pCommandList         DX command list
! \param [in]     pParams              API parameters
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API, they are listed below.
!
! \retval ::NVAPI_OK                   Completed request
! \retval ::NVAPI_INVALID_POINTER      A null pointer was passed as command list or pParams argument
! \retval ::NVAPI_INVALID_ARGUMENT     The pParams parameter was set in an invalid way
! \ingroup dx
```

<a id="sym-1846132"></a>

## NvAPI_NGX_GetNGXOverrideState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21503 · prototype

```
NVAPI_INTERFACE NvAPI_NGX_GetNGXOverrideState(__inout NV_NGX_DLSS_OVERRIDE_GET_STATE_PARAMS * pGetOverrideStateParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_NGX_GetNGXOverrideState

! DESCRIPTION: This API returns the current state of NGX Override for a given process.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \since Release: 570
!
! \param [inout]   pGetOverrideStateParams  //!< [inout] Sets listening version and PID returns state flags for active features
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846133"></a>

## NvAPI_NGX_SetNGXOverrideState

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21536 · prototype

```
NVAPI_INTERFACE NvAPI_NGX_SetNGXOverrideState(__in NV_NGX_DLSS_OVERRIDE_SET_STATE_PARAMS * pSetOverrideStateParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_NGX_SetNGXOverrideState

! DESCRIPTION: This API sets the state of NGX Override from a filtered process.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \since Release: 570
!
! \param [in]   pSetOverrideStateParams  //!< [in] Sets the override state using a preselected PID
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846134"></a>

## NvAPI_NGX_OpenSession

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21631 · prototype

```
NVAPI_INTERFACE NvAPI_NGX_OpenSession(__inout NV_NGX_SESSION_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_NGX_OpenSession

! DESCRIPTION: Opens an NGX session for MMF-based IPC.
!              Allocates an internal session struct, opens/maps the shared MMF,
!              and locates the PID slot. Returns an opaque handle the caller must
!              pass to all subsequent Set/Get calls.
!              If processIdentifier is 0, the session is DRS-only (no MMF mapping).
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \since Release: 615
!
! \param [inout] pParams  //!< [inout] Session params; processIdentifier in, hSession out
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          NVAPI_FILE_NOT_FOUND if the MMF does not exist.
!
! \ingroup dx
```

<a id="sym-1846135"></a>

## NvAPI_NGX_CloseSession

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21654 · prototype

```
NVAPI_INTERFACE NvAPI_NGX_CloseSession(__inout NV_NGX_SESSION_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_NGX_CloseSession

! DESCRIPTION: Closes an NGX session previously opened with
!              NvAPI_NGX_OpenSession. Unmaps the MMF view, closes the
!              handle, frees the internal session struct, and zeroes hSession.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \since Release: 615
!
! \param [inout] pParams  //!< [inout] Session params; hSession in (zeroed on return)
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846136"></a>

## NvAPI_NGX_SetRuntimeParams

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21697 · prototype

```
NVAPI_INTERFACE NvAPI_NGX_SetRuntimeParams(__in NV_NGX_SET_RUNTIME_PARAMS * pSetParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_NGX_SetRuntimeParams

! DESCRIPTION: This API sets NGX runtime parameters (slider values, mode toggles)
!              for a given session. If the session has an active MMF mapping,
!              values are written to the inbound MMF region.
!              If persist is true, values are also written to DRS for persistence.
!              Persisted DRS values are QWORD settings: bool keys must be 0 or 1,
!              and float keys are fixed-point values packed with NV_NGX_PACK_FP.
!              If bClear is 1 on an entry, the key is erased (MMF validMask bit
!              cleared, DRS setting deleted if persist is true). value is ignored
!              when bClear is 1.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \since Release: 615
!
! \param [in]   pSetParams  //!< [in] Runtime parameters including session handle and key/value array
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846137"></a>

## NvAPI_NGX_GetRuntimeParams

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21739 · prototype

```
NVAPI_INTERFACE NvAPI_NGX_GetRuntimeParams(__inout NV_NGX_GET_RUNTIME_PARAMS * pGetParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_NGX_GetRuntimeParams

! DESCRIPTION: This API reads NGX runtime parameters for a given session.
!              If persist is true, values are read from DRS (persisted settings).
!              DRS-backed values are decoded from QWORD settings using the same
!              bool and fixed-point contract as NvAPI_NGX_SetRuntimeParams.
!              If persist is false, values are read from the MMF inbound region.
!              Caller allocates the key/value array with desired keys; NVAPI fills
!              .value and .bIsSet per key. bIsSet is 1 if the key was previously
!              written via NvAPI_NGX_SetRuntimeParams, 0 otherwise. bClear is always 0 on output.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
!
! \since Release: 615
!
! \param [inout] pGetParams  //!< [inout] Runtime parameters including session handle and key/value array
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846138"></a>

## INvAPI_DirectD3D12GraphicsCommandList::IsValid

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21754 · prototype

```
bool INvAPI_DirectD3D12GraphicsCommandList::IsValid() const
```

Явное объявление · строки 21754–21754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1846139"></a>

## INvAPI_DirectD3D12GraphicsCommandList::GetID3D12GraphicsCommandList

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21755 · prototype

```
ID3D12GraphicsCommandList * INvAPI_DirectD3D12GraphicsCommandList::GetID3D12GraphicsCommandList() const
```

Явное объявление · строки 21755–21755

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1846140"></a>

## INvAPI_DirectD3D12GraphicsCommandList::DispatchGraphics

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21757 · prototype

```
void INvAPI_DirectD3D12GraphicsCommandList::DispatchGraphics(NvU32 numDispatches)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846141"></a>

## INvAPI_DirectD3D12GraphicsCommandList::SetMarker

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21758 · prototype

```
void INvAPI_DirectD3D12GraphicsCommandList::SetMarker(void * pMarkerData,NvU32 markerSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846142"></a>

## NvAPI_DirectD3D12GraphicsCommandList_Create

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21777 · prototype

```
NVAPI_INTERFACE NvAPI_DirectD3D12GraphicsCommandList_Create(__in ID3D12GraphicsCommandList * pDXD3D12GraphicsCommandList,__out INvAPI_DirectD3D12GraphicsCommandList ** ppReturnD3D12GraphicsCommandList)
```

Комментарий исходника

```


NVAPI DIRECT FUNCTION NAME: NvAPI_DirectD3D12GraphicsCommandList_Create

!   DESCRIPTION: Create the NvAPI_DirectD3D12GraphicsCommandList handle.
!                This function must be called after ID3D12Device::CreateCommandList.
!
! \param [in]         pDXD3D12GraphicsCommandList             The ID3D12GraphicsCommandList
! \param [out]        ppReturnD3D12GraphicsCommandList        The corresponding NvAPI_DirectD3D12GraphicsCommandList handle
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846143"></a>

## NvAPI_DirectD3D12GraphicsCommandList_Release

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21794 · prototype

```
NVAPI_INTERFACE NvAPI_DirectD3D12GraphicsCommandList_Release(__in INvAPI_DirectD3D12GraphicsCommandList * pD3D12GraphicsCommandList)
```

Комментарий исходника

```


NVAPI DIRECT FUNCTION NAME: NvAPI_DirectD3D12GraphicsCommandList_Release

!   DESCRIPTION: release the NvAPI_DirectD3D12GraphicsCommandList handle.
!
! \param [in]         pD3D12GraphicsCommandList               The NvAPI_DirectD3D12GraphicsCommandList handle to release
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846144"></a>

## NvAPI_DirectD3D12GraphicsCommandList_Reset

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 21813 · prototype

```
NVAPI_INTERFACE NvAPI_DirectD3D12GraphicsCommandList_Reset(__in INvAPI_DirectD3D12GraphicsCommandList * pD3D12GraphicsCommandList)
```

Комментарий исходника

```


NVAPI DIRECT FUNCTION NAME: NvAPI_DirectD3D12GraphicsCommandList_Reset

!   DESCRIPTION: reset the NvAPI_DirectD3D12GraphicsCommandList handle.
!                This function must be called after ID3D12GraphicsCommandList::Reset() and before any other NvAPI_Direct
!                function calls such as dispatchGraphics() etc.
!
! \param [in]         pD3D12GraphicsCommandList               The NvAPI_DirectD3D12GraphicsCommandList handle to reset
! SUPPORTED OS:  Windows 10 and higher
!
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup dx
```

<a id="sym-1846145"></a>

## NvAPI_VIO_GetCapabilities

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22777 · prototype

```
NvAPI_VIO_GetCapabilities(NvVioHandle hVioHandle,NVVIOCAPS * pAdapterCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846146"></a>

## NvAPI_VIO_Open

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22803 · prototype

```
NvAPI_VIO_Open(NvVioHandle hVioHandle,NvU32 vioClass,NVVIOOWNERTYPE ownerType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846147"></a>

## NvAPI_VIO_Close

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22827 · prototype

```
NvAPI_VIO_Close(NvVioHandle hVioHandle,NvU32 bRelease)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846148"></a>

## NvAPI_VIO_Status

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22847 · prototype

```
NvAPI_VIO_Status(NvVioHandle hVioHandle,NVVIOSTATUS * pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846149"></a>

## NvAPI_VIO_SyncFormatDetect

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22869 · prototype

```
NvAPI_VIO_SyncFormatDetect(NvVioHandle hVioHandle,NvU32 * pWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846150"></a>

## NvAPI_VIO_GetConfig

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22889 · prototype

```
NvAPI_VIO_GetConfig(NvVioHandle hVioHandle,NVVIOCONFIG * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846151"></a>

## NvAPI_VIO_SetConfig

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22910 · prototype

```
NvAPI_VIO_SetConfig(NvVioHandle hVioHandle,const NVVIOCONFIG * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846152"></a>

## NvAPI_VIO_SetCSC

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22931 · prototype

```
NvAPI_VIO_SetCSC(NvVioHandle hVioHandle,NVVIOCOLORCONVERSION * pCSC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846153"></a>

## NvAPI_VIO_GetCSC

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22951 · prototype

```
NvAPI_VIO_GetCSC(NvVioHandle hVioHandle,NVVIOCOLORCONVERSION * pCSC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846154"></a>

## NvAPI_VIO_SetGamma

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22971 · prototype

```
NvAPI_VIO_SetGamma(NvVioHandle hVioHandle,NVVIOGAMMACORRECTION * pGamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846155"></a>

## NvAPI_VIO_GetGamma

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 22992 · prototype

```
NvAPI_VIO_GetGamma(NvVioHandle hVioHandle,NVVIOGAMMACORRECTION * pGamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846156"></a>

## NvAPI_VIO_SetSyncDelay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23012 · prototype

```
NvAPI_VIO_SetSyncDelay(NvVioHandle hVioHandle,const NVVIOSYNCDELAY * pSyncDelay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846157"></a>

## NvAPI_VIO_GetSyncDelay

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23033 · prototype

```
NvAPI_VIO_GetSyncDelay(NvVioHandle hVioHandle,NVVIOSYNCDELAY * pSyncDelay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846158"></a>

## NvAPI_VIO_GetPCIInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23089 · prototype

```
NvAPI_VIO_GetPCIInfo(__in NvVioHandle hVioHandle,__inout NVVIOPCIINFO * pVioPCIInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846159"></a>

## NvAPI_VIO_IsRunning

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23109 · prototype

```
NvAPI_VIO_IsRunning(NvVioHandle hVioHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846160"></a>

## NvAPI_VIO_Start

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23129 · prototype

```
NvAPI_VIO_Start(NvVioHandle hVioHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846161"></a>

## NvAPI_VIO_Stop

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23149 · prototype

```
NvAPI_VIO_Stop(NvVioHandle hVioHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846162"></a>

## NvAPI_VIO_IsFrameLockModeCompatible

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23172 · prototype

```
NvAPI_VIO_IsFrameLockModeCompatible(NvVioHandle hVioHandle,NvU32 srcEnumIndex,NvU32 destEnumIndex,NvU32 * pbCompatible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846163"></a>

## NvAPI_VIO_EnumDevices

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23197 · prototype

```
NvAPI_VIO_EnumDevices(NvVioHandle hVioHandle[NVAPI_MAX_VIO_DEVICES],NvU32 * vioDeviceCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846164"></a>

## NvAPI_VIO_QueryTopology

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23218 · prototype

```
NvAPI_VIO_QueryTopology(NV_VIO_TOPOLOGY * pNvVIOTopology)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846165"></a>

## NvAPI_VIO_EnumSignalFormats

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23240 · prototype

```
NvAPI_VIO_EnumSignalFormats(NvVioHandle hVioHandle,NvU32 enumIndex,NVVIOSIGNALFORMATDETAIL * pSignalFormatDetail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846166"></a>

## NvAPI_VIO_EnumDataFormats

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23263 · prototype

```
NvAPI_VIO_EnumDataFormats(NvVioHandle hVioHandle,NvU32 enumIndex,NVVIODATAFORMATDETAIL * pDataFormatDetail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846167"></a>

## NvAPI_Stereo_CreateConfigurationProfileRegistryKey

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23330 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_CreateConfigurationProfileRegistryKey(NV_STEREO_REGISTRY_PROFILE_TYPE registryProfileType)
```

Комментарий исходника

```
! \ingroup stereoapi
```

<a id="sym-1846168"></a>

## NvAPI_Stereo_DeleteConfigurationProfileRegistryKey

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23364 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_DeleteConfigurationProfileRegistryKey(NV_STEREO_REGISTRY_PROFILE_TYPE registryProfileType)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_DeleteConfigurationProfileRegistryKey

! DESCRIPTION:   Removes configuration registry key for current application.
!
!                If an application already has a configuration profile prior to this function call,
!                the function attempts to remove the application's configuration profile registry key from the registry.
!                If there is no configuration profile registry key prior to the function call,
!                the function does nothing and does not report an error.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]   registryProfileType   Type of profile that the application wants to delete. This should be one of the symbolic
!                                     constants defined in ::NV_STEREO_REGISTRY_PROFILE_TYPE. Any other value will cause the function
!                                     to do nothing and return ::NV_STEREO_REGISTRY_PROFILE_TYPE_NOT_SUPPORTED.
!
! \retval ::NVAPI_OK                                           Key does not exist in the registry any more.
! \retval ::NVAPI_STEREO_REGISTRY_PROFILE_TYPE_NOT_SUPPORTED   This profile type is not supported.
! \retval ::NVAPI_STEREO_REGISTRY_ACCESS_FAILED                Access to registry failed.
! \retval ::NVAPI_API_NOT_INTIALIZED                           NVAPI is not initialized.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED                       Stereo part of NVAPI is not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846169"></a>

## NvAPI_Stereo_SetConfigurationProfileValue

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23413 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetConfigurationProfileValue(NV_STEREO_REGISTRY_PROFILE_TYPE registryProfileType,NV_STEREO_REGISTRY_ID valueRegistryID,void * pValue)
```

Комментарий исходника

```
! \ingroup stereoapi
```

<a id="sym-1846170"></a>

## NvAPI_Stereo_DeleteConfigurationProfileValue

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23445 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_DeleteConfigurationProfileValue(NV_STEREO_REGISTRY_PROFILE_TYPE registryProfileType,NV_STEREO_REGISTRY_ID valueRegistryID)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_DeleteConfigurationProfileValue

! DESCRIPTION:   This API removes the given value from the application's configuration profile registry key.
!                If there is no such value, the function does nothing and does not report an error.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     registryProfileType   The type of profile the application wants to access. It should be one of the
!                                       symbolic constants defined in ::NV_STEREO_REGISTRY_PROFILE_TYPE. Any other value will
!                                       cause function to do nothing and return ::NV_STEREO_REGISTRY_PROFILE_TYPE_NOT_SUPPORTED.
! \param [in]     valueRegistryID       ID of the value that is being deleted. It should be one of the symbolic constants defined in
!                                       ::NV_STEREO_REGISTRY_PROFILE_TYPE. Any other value will cause function to do nothing and return
!                                       ::NVAPI_STEREO_REGISTRY_VALUE_NOT_SUPPORTED.
!
! \retval ::NVAPI_OK                                           Value does not exist in registry any more.
! \retval ::NVAPI_STEREO_REGISTRY_PROFILE_TYPE_NOT_SUPPORTED   This profile type is not supported.
! \retval ::NVAPI_STEREO_REGISTRY_VALUE_NOT_SUPPORTED          This value is not supported.
! \retval ::NVAPI_STEREO_REGISTRY_ACCESS_FAILED                Access to registry failed.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED                       Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846171"></a>

## NvAPI_Stereo_GetStereoSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23498 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_GetStereoSupport(__in NvMonitorHandle hMonitor,__out NVAPI_STEREO_CAPS * pCaps)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_GetStereoSupport

! DESCRIPTION:  This API checks what kind of stereo support is currently supported on a particular display.
!               If the the display is prohibited from showing stereo (e.g. secondary in a multi-mon setup), we will
!               return 0 for all stereo modes (full screen exclusive, automatic windowed, persistent windowed).
!               Otherwise, we will check which stereo mode is supported. On 120Hz display, this will be what
!               the user chooses in control panel. On HDMI 1.4 display, persistent windowed mode is always assumed to be
!               supported. Note that this function does not check if the CURRENT RESOLUTION/REFRESH RATE can support
!               stereo. For HDMI 1.4, it is the app's responsibility to change the resolution/refresh rate to one that is
!               3D compatible. For 120Hz, the driver will ALWAYS force 120Hz anyway.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 304
!
! \param [in]     hMonitor handle to monitor that app is going to run on
! \param [out]    pCaps    Address where the result of the inquiry will be placed.
!                          *pCaps is defined in NVAPI_STEREO_CAPS.
! \return       This API can return any of the following error codes enumerated in #NvAPI_Status
! \retval ::NVAPI_OK
!
! \ingroup stereoapi
```

<a id="sym-1846172"></a>

## NvAPI_Stereo_DecreaseSeparation

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23531 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_DecreaseSeparation(StereoHandle stereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_DecreaseSeparation

! DESCRIPTION:   This API decreases separation for the given device interface (just like the Ctrl+F3 hotkey).
!
! WHEN TO USE:   After the stereo handle for device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]   stereoHandle  Stereo handle that corresponds to the device interface.
!
! \retval ::NVAPI_OK - Decrease of separation percentage was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE - Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED - NVAPI not initialized.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED - Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR - Something is wrong (generic error).
!
! \ingroup stereoapi
```

<a id="sym-1846173"></a>

## NvAPI_Stereo_IncreaseSeparation

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23557 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_IncreaseSeparation(StereoHandle stereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_IncreaseSeparation

! DESCRIPTION:   This API increases separation for the given device interface (just like the Ctrl+F4 hotkey).
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]    stereoHandle  Stereo handle that corresponds to the device interface.
!
! \retval ::NVAPI_OK                               Increase of separation percentage was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE  Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED               NVAPI not initialized.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED           Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR                            Something is wrong (generic error).
!
! \ingroup stereoapi
```

<a id="sym-1846174"></a>

## NvAPI_Stereo_DecreaseConvergence

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23585 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_DecreaseConvergence(StereoHandle stereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_DecreaseConvergence

! DESCRIPTION:   This API decreases convergence for the given device interface (just like the Ctrl+F5 hotkey).
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle  Stereo handle that corresponds to the device interface.
!
! \retval ::NVAPI_OK - Decrease of convergence was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE - Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED - NVAPI not initialized.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED - Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR - Something is wrong (generic error).
!
! \ingroup stereoapi
```

<a id="sym-1846175"></a>

## NvAPI_Stereo_IncreaseConvergence

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23611 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_IncreaseConvergence(StereoHandle stereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_IncreaseConvergence

! DESCRIPTION:   This API increases convergence for given the device interface (just like the Ctrl+F5 hotkey).
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]    stereoHandle  Stereo handle that corresponds to the device interface.
!
! \retval ::NVAPI_OK                               Increase of convergence was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE  Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED           Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846176"></a>

## NvAPI_Stereo_GetFrustumAdjustMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23649 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_GetFrustumAdjustMode(StereoHandle stereoHandle,NV_FRUSTUM_ADJUST_MODE * pFrustumAdjustMode)
```

Комментарий исходника

```
! \ingroup stereoapi
```

<a id="sym-1846177"></a>

## NvAPI_Stereo_SetFrustumAdjustMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23682 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetFrustumAdjustMode(StereoHandle stereoHandle,NV_FRUSTUM_ADJUST_MODE newFrustumAdjustModeValue)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_SetFrustumAdjustMode

! DESCRIPTION:   This API sets the current frustum adjust mode value.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle                Stereo handle that corresponds to the device interface.
! \param [in]     newFrustumAdjustModeValue   New value for frustum adjust mode. It should be one of the symbolic constants defined in
!                                             ::NV_FRUSTUM_ADJUST_MODE. Any other value will cause function to do nothing and return
!                                             ::NVAPI_STEREO_FRUSTUM_ADJUST_MODE_NOT_SUPPORTED.
!
! \retval ::NVAPI_OK                                         Retrieval of frustum adjust mode was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE            Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED                     Stereo part of NVAPI not initialized.
! \retval ::NVAPI_STEREO_FRUSTUM_ADJUST_MODE_NOT_SUPPORTED   Given frustum adjust mode is not supported.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846178"></a>

## NvAPI_Stereo_CaptureJpegImage

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23711 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_CaptureJpegImage(StereoHandle stereoHandle,NvU32 quality)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_CaptureJpegImage

! DESCRIPTION:   This API captures the current stereo image in JPEG stereo format with the given quality.
!                Only the last capture call per flip will be effective.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle  Stereo handle that corresponds to the device interface.
! \param [in]     quality        Quality of the JPEG image to be captured. Integer value betweeen 0 and 100.
!
! \retval ::NVAPI_OK                              Image captured.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED
! \retval ::NVAPI_STEREO_PARAMETER_OUT_OF_RANGE   Given quality is out of [0..100] range.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846179"></a>

## NvAPI_Stereo_InitActivation

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23749 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_InitActivation(__in StereoHandle hStereoHandle,__in NVAPI_STEREO_INIT_ACTIVATION_FLAGS flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846180"></a>

## NvAPI_Stereo_Trigger_Activation

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23774 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_Trigger_Activation(__in StereoHandle hStereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_Trigger_Activation

! DESCRIPTION:   This API allows an application to trigger creation of a stereo desktop,
!				   in case the creation was stopped on application launch.
!
! SUPPORTED OS:  Windows 10 and higher
!
! \since Release: 302
!
! \param [in]   stereoHandle   Stereo handle that corresponds to the device interface.
!
! \return This API can return any of the error codes enumerated in #NvAPI_Status.
!         If there are return error codes with specific meaning for this API,
!         they are listed below.
! \retval ::NVAPI_STEREO_INIT_ACTIVATION_NOT_DONE - Stereo InitActivation not called.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED - Stereo part of NVAPI not initialized.
!
! \ingroup stereoapi
```

<a id="sym-1846181"></a>

## NvAPI_Stereo_CapturePngImage

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23800 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_CapturePngImage(StereoHandle stereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_CapturePngImage

! DESCRIPTION:   This API captures the current stereo image in PNG stereo format.
!                Only the last capture call per flip will be effective.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle  Stereo handle corresponding to the device interface.
!
! \retval ::NVAPI_OK                               Image captured.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE  Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED           Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846182"></a>

## NvAPI_Stereo_ReverseStereoBlitControl

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23850 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_ReverseStereoBlitControl(StereoHandle hStereoHandle,NvU8 TurnOn)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_ReverseStereoBlitControl

! DESCRIPTION:   This API turns on/off reverse stereo blit.
!
! HOW TO USE:    Use after the stereo handle for the device interface is created via successfull call to the appropriate
!                NvAPI_Stereo_CreateHandleFrom() function.
!                After reversed stereo blit control is turned on, blits from the stereo surface will
!                produce the right-eye image in the left side of the destination surface and the left-eye
!                image in the right side of the destination surface.
!
!                In DirectX 9, the destination surface must be created as the render target, and StretchRect must be used.
!                Conditions:
!                - DstWidth == 2*SrcWidth
!                - DstHeight == SrcHeight
!                - Src surface is the stereo surface.
!                - SrcRect must be {0,0,SrcWidth,SrcHeight}
!                - DstRect must be {0,0,DstWidth,DstHeight}
!
!                In DirectX 10, ResourceCopyRegion must be used.
!                Conditions:
!                - DstWidth == 2*SrcWidth
!                - DstHeight == SrcHeight
!                - dstX == 0,
!                - dstY == 0,
!                - dstZ == 0,
!                - SrcBox: left=top=front==0; right==SrcWidth; bottom==SrcHeight; back==1;
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [in]    stereoHandle  Stereo handle corresponding to the device interface.
! \param [in]    TurnOn         != 0 : Turns on \n
!                               == 0 : Turns off
!
!
! \retval ::NVAPI_OK                                Retrieval of frustum adjust mode was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE   Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED            Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846183"></a>

## NvAPI_Stereo_SetNotificationMessage

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23895 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetNotificationMessage(StereoHandle hStereoHandle,NvU64 hWnd,NvU64 messageID)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_SetNotificationMessage

! DESCRIPTION:   This API is a Setup notification message that the stereo driver uses to notify the application
!                when the user changes the stereo driver state.
!
!                When the user changes the stereo state (Activated or Deactivated, separation or conversion)
!                the stereo driver posts a defined message with the following parameters:
!
!                lParam  is the current conversion. (Actual conversion is *(float*)&lParam )
!
!                wParam == MAKEWPARAM(l, h) where
!                - l == 0 if stereo is deactivated
!                - l == 1 if stereo is deactivated
!                - h is the current separation. (Actual separation is float(h*100.f/0xFFFF)
!
!                Call this API with NULL hWnd to prohibit notification.
!
! WHEN TO USE:   Use after the stereo handle for device interface is created via successful call to appropriate
!                NvAPI_Stereo_CreateHandleFrom() function.
!
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
!
! \param [in]     stereoHandle  Stereo handle corresponding to the device interface.
! \param [in]     hWnd          Window HWND that will be notified when the user changes the stereo driver state.
!                               Actual HWND must be cast to an NvU64.
! \param [in]     messageID     MessageID of the message that will be posted to hWnd
!
! \retval ::NVAPI_OK                                Notification set.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE   Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED            Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846184"></a>

## NvAPI_D3D1x_CreateSwapChain

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23952 · prototype

```
NVAPI_INTERFACE NvAPI_D3D1x_CreateSwapChain(StereoHandle hStereoHandle,DXGI_SWAP_CHAIN_DESC * pDesc,IDXGISwapChain ** ppSwapChain,NV_STEREO_SWAPCHAIN_MODE mode)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D1x_CreateSwapChain

! DESCRIPTION: This API allows the user to create a mono or a stereo swap chain.
!
!          NOTE: NvAPI_D3D1x_CreateSwapChain is a wrapper of the method IDXGIFactory::CreateSwapChain which
!                additionally notifies the D3D driver of the mode in which stereo mode the swap chain is to be
!                created.
!
! \since Release: 285
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     hStereoHandle      Stereo handle that corresponds to the device interface.
!                                   A pointer to the device that will write 2D images to the swap chain.
! \param [in]     pDesc             A pointer to the swap-chain description (DXGI_SWAP_CHAIN_DESC). This parameter cannot be NULL.
! \param [out]    ppSwapChain       A pointer to the swap chain created.
! \param [in]     mode              The stereo mode fot the swap chain.
!                                   NVAPI_STEREO_SWAPCHAIN_DEFAULT
!                                   NVAPI_STEREO_SWAPCHAIN_STEREO
!                                   NVAPI_STEREO_SWAPCHAIN_MONO
!
! \retval ::NVAPI_OK                 The swap chain was created successfully.
! \retval ::NVAPI_ERROR              The operation failed.
!
! \ingroup stereoapi
```

<a id="sym-1846185"></a>

## NvAPI_D3D9_CreateSwapChain

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 23989 · prototype

```
NVAPI_INTERFACE NvAPI_D3D9_CreateSwapChain(StereoHandle hStereoHandle,D3DPRESENT_PARAMETERS * pPresentationParameters,IDirect3DSwapChain9 ** ppSwapChain,NV_STEREO_SWAPCHAIN_MODE mode)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D9_CreateSwapChain

! DESCRIPTION: This API allows the user to create a mono or a stereo swap chain.
!
!          NOTE: NvAPI_D3D9_CreateSwapChain is a wrapper of the method IDirect3DDevice9::CreateAdditionalSwapChain which
!                additionally notifies the D3D driver if the swap chain creation mode must be stereo or mono.
!
!
! \since Release: 285
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      hStereoHandle            Stereo handle that corresponds to the device interface.
! \param [in, out] pPresentationParameters  A pointer to the swap-chain description (DXGI). This parameter cannot be NULL.
! \param [out]     ppSwapChain              A pointer to the swap chain created.
! \param [in]      mode                     The stereo mode for the swap chain.
!                                           NVAPI_STEREO_SWAPCHAIN_DEFAULT
!                                           NVAPI_STEREO_SWAPCHAIN_STEREO
!                                           NVAPI_STEREO_SWAPCHAIN_MONO
!
! \retval ::NVAPI_OK                        The swap chain creation was successful
! \retval ::NVAPI_ERROR                     The operation failed.
!
!\ingroup stereoapi
```

<a id="sym-1846186"></a>

## NvAPI_Vulkan_InitLowLatencyDevice

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24025 · prototype

```
NvAPI_Vulkan_InitLowLatencyDevice(__in HANDLE vkDevice,__out HANDLE * signalSemaphoreHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846187"></a>

## NvAPI_Vulkan_DestroyLowLatencyDevice

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24052 · prototype

```
NvAPI_Vulkan_DestroyLowLatencyDevice(__in HANDLE vkDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846188"></a>

## NvAPI_Vulkan_GetSleepStatus

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24100 · prototype

```
NvAPI_Vulkan_GetSleepStatus(__in HANDLE vkDevice,__inout NV_VULKAN_GET_SLEEP_STATUS_PARAMS * pGetSleepStatusParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846189"></a>

## NvAPI_Vulkan_SetSleepMode

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24163 · prototype

```
NvAPI_Vulkan_SetSleepMode(__in HANDLE vkDevice,__in NV_VULKAN_SET_SLEEP_MODE_PARAMS * pSetSleepModeParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846190"></a>

## NvAPI_Vulkan_Sleep

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24201 · prototype

```
NvAPI_Vulkan_Sleep(__in HANDLE vkDevice,__in NvU64 signalValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846191"></a>

## NvAPI_Vulkan_GetLatency

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24266 · prototype

```
NvAPI_Vulkan_GetLatency(__in HANDLE vkDevice,__inout NV_VULKAN_LATENCY_RESULT_PARAMS * pGetLatencyParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846192"></a>

## NvAPI_Vulkan_SetLatencyMarker

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24343 · prototype

```
NvAPI_Vulkan_SetLatencyMarker(__in HANDLE vkDevice,__in NV_VULKAN_LATENCY_MARKER_PARAMS * pSetLatencyMarkerParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846193"></a>

## NvAPI_Vulkan_NotifyOutOfBandVkQueue

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24380 · prototype

```
NvAPI_Vulkan_NotifyOutOfBandVkQueue(__in HANDLE vkDevice,__in HANDLE queueHandle,__in NV_VULKAN_OUT_OF_BAND_QUEUE_TYPE queueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846194"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24390 · prototype

```
NV_DECLARE_HANDLE(NvDRSSessionHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846195"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24391 · prototype

```
NV_DECLARE_HANDLE(NvDRSProfileHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846196"></a>

## NvAPI_DRS_CreateSession

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24614 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_CreateSession(NvDRSSessionHandle * phSession)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_CreateSession

!   DESCRIPTION: This API allocates memory and initializes the session.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [out]  *phSession Return pointer to the session handle.
!
! \retval ::NVAPI_OK SUCCESS
! \retval ::NVAPI_ERROR: For miscellaneous errors.
```

<a id="sym-1846197"></a>

## NvAPI_DRS_DestroySession

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24632 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_DestroySession(NvDRSSessionHandle hSession)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_DestroySession

!   DESCRIPTION: This API frees the allocation: cleanup of NvDrsSession.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in] hSession Input to the session handle.
!
! \retval ::NVAPI_OK SUCCESS
! \retval ::NVAPI_ERROR For miscellaneous errors.
```

<a id="sym-1846198"></a>

## NvAPI_DRS_LoadSettings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24649 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_LoadSettings(NvDRSSessionHandle hSession)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_LoadSettings

!   DESCRIPTION: This API loads and parses the settings data.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in] hSession  Input to the session handle.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
```

<a id="sym-1846199"></a>

## NvAPI_DRS_SaveSettings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24667 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_SaveSettings(NvDRSSessionHandle hSession)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_SaveSettings

!   DESCRIPTION: This API saves the settings data to the system.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in] hSession  Input to the session handle.
!
! \retval ::NVAPI_OK    SUCCESS
! \retval ::NVAPI_ERROR For miscellaneous errors.
```

<a id="sym-1846200"></a>

## NvAPI_DRS_LoadSettingsFromFile

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24685 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_LoadSettingsFromFile(NvDRSSessionHandle hSession,NvAPI_UnicodeString fileName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_LoadSettingsFromFile

!   DESCRIPTION: This API loads settings from the given file path.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession Input to the session handle
! \param [in]  fileName Binary File Name/Path
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
```

<a id="sym-1846201"></a>

## NvAPI_DRS_SaveSettingsToFile

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24703 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_SaveSettingsToFile(NvDRSSessionHandle hSession,NvAPI_UnicodeString fileName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_SaveSettingsToFile

!   DESCRIPTION: This API saves settings to the given file path.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession  Input to the session handle.
! \param [in]  fileName  Binary File Name/Path
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
```

<a id="sym-1846202"></a>

## NvAPI_DRS_CreateProfile

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24727 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_CreateProfile(NvDRSSessionHandle hSession,NVDRS_PROFILE * pProfileInfo,NvDRSProfileHandle * phProfile)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_CreateProfile

!   DESCRIPTION: This API creates an empty profile.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession        Input to the session handle.
! \param [in]  *pProfileInfo   Input pointer to NVDRS_PROFILE.
! \param [in]  *phProfile      Returns pointer to profile handle.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846203"></a>

## NvAPI_DRS_DeleteProfile

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24746 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_DeleteProfile(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_DeleteProfile

!   DESCRIPTION: This API deletes a profile or sets it back to a predefined value.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in] hSession  Input to the session handle.
! \param [in] hProfile  Input profile handle.
!
! \retval ::NVAPI_OK     SUCCESS if the profile is found
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846204"></a>

## NvAPI_DRS_SetCurrentGlobalProfile

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24765 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_SetCurrentGlobalProfile(NvDRSSessionHandle hSession,NvAPI_UnicodeString wszGlobalProfileName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_SetCurrentGlobalProfile

!   DESCRIPTION: This API sets the current global profile in the driver.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in] hSession                Input to the session handle.
! \param [in] wszGlobalProfileName    Input current Global profile name.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846205"></a>

## NvAPI_DRS_GetCurrentGlobalProfile

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24785 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_GetCurrentGlobalProfile(NvDRSSessionHandle hSession,NvDRSProfileHandle * phProfile)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_GetCurrentGlobalProfile

!   DESCRIPTION: This API returns the handle to the current global profile.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   hSession     Input to the session handle.
! \param [out]  *phProfile   Returns current Global profile handle.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846206"></a>

## NvAPI_DRS_GetProfileInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24805 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_GetProfileInfo(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NVDRS_PROFILE * pProfileInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_GetProfileInfo

!   DESCRIPTION: This API gets information about the given profile. User needs to specify the name of the Profile.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession       Input to the session handle.
! \param [in]  hProfile       Input profile handle.
! \param [out] *pProfileInfo  Return the profile info.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846207"></a>

## NvAPI_DRS_SetProfileInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24827 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_SetProfileInfo(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NVDRS_PROFILE * pProfileInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_SetProfileInfo

!   DESCRIPTION: Specifies flags for a given profile. Currently only the NVDRS_GPU_SUPPORT is
!                used to update the profile. Neither the name, number of settings or applications
!                or other profile information can be changed with this function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession       Input to the session handle.
! \param [in]  hProfile       Input profile handle.
! \param [in]  *pProfileInfo  Input the new profile info.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846208"></a>

## NvAPI_DRS_FindProfileByName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24849 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_FindProfileByName(NvDRSSessionHandle hSession,NvAPI_UnicodeString profileName,NvDRSProfileHandle * phProfile)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_FindProfileByName

!   DESCRIPTION: This API finds a profile in the current session.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   hSession      Input to the session handle.
! \param [in]   profileName   Input profileName.
! \param [out]  phProfile     Input profile handle.
!
! \retval ::NVAPI_OK                SUCCESS if the profile is found
! \retval ::NVAPI_PROFILE_NOT_FOUND if profile is not found
! \retval ::NVAPI_ERROR             For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846209"></a>

## NvAPI_DRS_EnumProfiles

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24870 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_EnumProfiles(NvDRSSessionHandle hSession,NvU32 index,NvDRSProfileHandle * phProfile)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_EnumProfiles

!   DESCRIPTION: This API enumerates through all the profiles in the session.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   hSession        Input to the session handle.
! \param [in]   index           Input the index for enumeration.
! \param [out]  *phProfile      Returns profile handle.
!
!   RETURN STATUS: NVAPI_OK: SUCCESS if the profile is found
!                  NVAPI_ERROR: For miscellaneous errors.
!                  NVAPI_END_ENUMERATION: index exceeds the total number of available Profiles in DB.
!
! \ingroup drsapi
```

<a id="sym-1846210"></a>

## NvAPI_DRS_GetNumProfiles

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24890 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_GetNumProfiles(NvDRSSessionHandle hSession,NvU32 * numProfiles)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_GetNumProfiles

!   DESCRIPTION: This API obtains the number of profiles in the current session object.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession       Input to the session handle.
! \param out]  *numProfiles   Returns count of profiles in the current hSession.
!
! \retval ::NVAPI_OK                  SUCCESS
! \retval ::NVAPI_API_NOT_INTIALIZED  Failed to initialize.
! \retval ::NVAPI_INVALID_ARGUMENT    Invalid Arguments.
!
! \ingroup drsapi
```

<a id="sym-1846211"></a>

## NvAPI_DRS_CreateApplication

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24911 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_CreateApplication(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NVDRS_APPLICATION * pApplication)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_CreateApplication

!   DESCRIPTION: This API adds an executable name to a profile.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession       Input to the session handle.
! \param [in]  hProfile       Input profile handle.
! \param [in]  *pApplication  Input NVDRS_APPLICATION struct with the executable name to be added.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! Note: The recommendation is to provide absolute path of the application in appName field of NVDRS_APPLICATION
! \ingroup drsapi
```

<a id="sym-1846212"></a>

## NvAPI_DRS_DeleteApplicationEx

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24934 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_DeleteApplicationEx(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NVDRS_APPLICATION * pApp)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_DeleteApplicationEx

!   DESCRIPTION: This API removes an executable from a profile.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   hSession  - Input to the session handle.
! \param [in]   hProfile  - Input profile handle.
! \param [in]   *pApp     - Input all the information about the application to be removed.
!
! \retval ::NVAPI_OK  SUCCESS
! \retval ::NVAPI_ERROR For miscellaneous errors.
! \retval ::NVAPI_EXECUTABLE_PATH_IS_AMBIGUOUS If the path provided could refer to two different executables,
!                                              this error will be returned.
!
! \ingroup drsapi
```

<a id="sym-1846213"></a>

## NvAPI_DRS_DeleteApplication

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24957 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_DeleteApplication(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NvAPI_UnicodeString appName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_DeleteApplication

!   DESCRIPTION: This API removes an executable name from a profile.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSessionPARAMETERS   Input to the session handle.
! \param [in]  hProfile             Input profile handle.
! \param [in]  appName              Input the executable name to be removed.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
! \retval ::NVAPI_EXECUTABLE_PATH_IS_AMBIGUOUS If the path provided could refer to two different executables,
!                                              this error will be returned
!
! \ingroup drsapi
```

<a id="sym-1846214"></a>

## NvAPI_DRS_GetApplicationInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 24985 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_GetApplicationInfo(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NvAPI_UnicodeString appName,NVDRS_APPLICATION * pApplication)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_GetApplicationInfo

!   DESCRIPTION: This API gets information about the given application.  The input application name
!                must match exactly what the Profile has stored for the application.
!                This function is better used to retrieve application information from a previous
!                enumeration.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   hSession       Input to the session handle.
! \param [in]   hProfile       Input profile handle.
! \param [in]   appName        Input application name.
! \param [out]  *pApplication  Returns NVDRS_APPLICATION struct with all the attributes.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!          If there are return error codes with specific meaning for this API,
!          they are listed below.
! \retval ::NVAPI_EXECUTABLE_PATH_IS_AMBIGUOUS   The application name could not
single out only one executable.
! \retval ::NVAPI_EXECUTABLE_NOT_FOUND           No application with that name is found on the profile.
!
! \ingroup drsapi
```

<a id="sym-1846215"></a>

## NvAPI_DRS_EnumApplications

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25008 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_EnumApplications(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NvU32 startIndex,NvU32 * appCount,NVDRS_APPLICATION * pApplication)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_EnumApplications

!   DESCRIPTION: This API enumerates all the applications in a given profile from the starting index to the maximum length.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      hSession         Input to the session handle.
! \param [in]      hProfile         Input profile handle.
! \param [in]      startIndex       Indicates starting index for enumeration.
! \param [in,out]  *appCount        Input maximum length of the passed in arrays. Returns the actual length.
! \param [out]     *pApplication    Returns NVDRS_APPLICATION struct with all the attributes.
!
! \retval ::NVAPI_OK               SUCCESS
! \retval ::NVAPI_ERROR            For miscellaneous errors.
! \retval ::NVAPI_END_ENUMERATION  startIndex exceeds the total appCount.
!
! \ingroup drsapi
```

<a id="sym-1846216"></a>

## NvAPI_DRS_FindApplicationByName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25035 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_FindApplicationByName(__in NvDRSSessionHandle hSession,__in NvAPI_UnicodeString appName,__out NvDRSProfileHandle * phProfile,__inout NVDRS_APPLICATION * pApplication)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_FindApplicationByName

!   DESCRIPTION: This API searches the application and the associated profile for the given application name.
!                If a fully qualified path is provided, this function will always return the profile
!                the driver will apply upon running the application (on the path provided).
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      hSession       Input to the hSession handle
! \param [in]      appName        Input appName. For best results, provide a fully qualified path of the type
!                                 c:/Folder1/Folder2/App.exe
! \param [out]     *phProfile     Returns profile handle.
! \param [in,out]  *pApplication  Returns NVDRS_APPLICATION struct pointer.
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!                  If there are return error codes with specific meaning for this API,
!                  they are listed below:
! \retval ::NVAPI_APPLICATION_NOT_FOUND          If App not found
! \retval ::NVAPI_EXECUTABLE_PATH_IS_AMBIGUOUS   If the input appName was not fully qualified, this error might return in the case of multiple matches
!
! \ingroup drsapi
```

<a id="sym-1846217"></a>

## NvAPI_DRS_SetSetting

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25055 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_SetSetting(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NVDRS_SETTING * pSetting)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_SetSetting

!   DESCRIPTION: This API adds/modifies a setting to a profile.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession     Input to the session handle.
! \param [in]  hProfile     Input profile handle.
! \param [in]   *pSetting   Input NVDRS_SETTING struct pointer.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846218"></a>

## NvAPI_DRS_GetSetting

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25076 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_GetSetting(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NvU32 settingId,NVDRS_SETTING * pSetting)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_GetSetting

!   DESCRIPTION: This API gets information about the given setting.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   hSession   Input to the session handle.
! \param [in]   hProfile   Input profile handle.
! \param [in]   settingId  Input settingId.
! \param [out]  *pSetting  Returns all the setting info
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846219"></a>

## NvAPI_DRS_EnumSettings

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25100 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_EnumSettings(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NvU32 startIndex,NvU32 * settingsCount,NVDRS_SETTING * pSetting)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_EnumSettings

!   DESCRIPTION: This API enumerates all the settings of a given profile from startIndex to the maximum length.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      hSession        Input to the session handle.
! \param [in]      hProfile        Input profile handle.
! \param [in]      startIndex      Indicates starting index for enumeration.
! \param [in,out]  *settingsCount  Input max length of the passed in arrays, Returns the actual length.
! \param [out]     *pSetting       Returns all the settings info.
!
! \retval ::NVAPI_OK              SUCCESS
! \retval ::NVAPI_ERROR           For miscellaneous errors.
! \retval ::NVAPI_END_ENUMERATION startIndex exceeds the total appCount.
!
! \ingroup drsapi
```

<a id="sym-1846220"></a>

## NvAPI_DRS_EnumAvailableSettingIds

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25120 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_EnumAvailableSettingIds(NvU32 * pSettingIds,NvU32 * pMaxCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_EnumAvailableSettingIds

!   DESCRIPTION: This API enumerates all the Ids of all the settings recognized by NVAPI.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [out]    pSettingIds     User-provided array of length *pMaxCount that NVAPI will fill with IDs.
! \param [in,out] pMaxCount       Input max length of the passed in array, Returns the actual length.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!                  NVAPI_END_ENUMERATION: the provided pMaxCount is not enough to hold all settingIds.
!
! \ingroup drsapi
```

<a id="sym-1846221"></a>

## NvAPI_DRS_EnumAvailableSettingValues

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25140 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_EnumAvailableSettingValues(NvU32 settingId,NvU32 * pMaxNumValues,NVDRS_SETTING_VALUES * pSettingValues)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_EnumAvailableSettingValues

!   DESCRIPTION: This API enumerates all available setting values for a given setting.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]      settingId          Input settingId.
! \param [in,out]  pMaxNumValues      Input max length of the passed in arrays, Returns the actual length.
! \param [out]     *pSettingValues    Returns all available setting values and its count.
!
! \retval ::NVAPI_OK     SUCCESS
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846222"></a>

## NvAPI_DRS_GetSettingIdFromName

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25161 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_GetSettingIdFromName(NvAPI_UnicodeString settingName,NvU32 * pSettingId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_GetSettingIdFromName

!   DESCRIPTION: This API gets the binary ID of a setting given the setting name.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   settingName  Input Unicode settingName.
! \param [out]  *pSettingId  Returns corresponding settingId.
!
! \retval ::NVAPI_OK                 SUCCESS if the profile is found
! \retval ::NVAPI_PROFILE_NOT_FOUND  if profile is not found
! \retval ::NVAPI_SETTING_NOT_FOUND  if setting is not found
! \retval ::NVAPI_ERROR              For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846223"></a>

## NvAPI_DRS_GetSettingNameFromId

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25182 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_GetSettingNameFromId(NvU32 settingId,NvAPI_UnicodeString * pSettingName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_GetSettingNameFromId

!   DESCRIPTION: This API gets the setting name given the binary ID.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  settingId        Input settingId.
! \param [in]  *pSettingName    Returns corresponding Unicode settingName.
!
! \retval ::NVAPI_OK                 SUCCESS if the profile is found
! \retval ::NVAPI_PROFILE_NOT_FOUND  if profile is not found
! \retval ::NVAPI_SETTING_NOT_FOUND  if setting is not found
! \retval ::NVAPI_ERROR              For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846224"></a>

## NvAPI_DRS_DeleteProfileSetting

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25202 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_DeleteProfileSetting(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NvU32 settingId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_DeleteProfileSetting

!   DESCRIPTION: This API deletes a setting or sets it back to predefined value.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession            Input to the session handle.
! \param [in]  hProfile            Input profile handle.
! \param [in]  settingId           Input settingId to be deleted.
!
! \retval ::NVAPI_OK     SUCCESS if the profile is found
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846225"></a>

## NvAPI_DRS_RestoreAllDefaults

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25220 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_RestoreAllDefaults(NvDRSSessionHandle hSession)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_RestoreAllDefaults

!   DESCRIPTION: This API restores the whole system to predefined(default) values.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession  Input to the session handle.
!
! \retval ::NVAPI_OK     SUCCESS if the profile is found
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846226"></a>

## NvAPI_DRS_RestoreProfileDefault

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25243 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_RestoreProfileDefault(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_RestoreProfileDefault

!   DESCRIPTION: This API restores the given profile to predefined(default) values.
!                Any and all user specified modifications will be removed.
!                If the whole profile was set by the user, the profile will be removed.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession  Input to the session handle.
! \param [in]  hProfile  Input profile handle.
!
! \retval ::NVAPI_OK              SUCCESS if the profile is found
! \retval ::NVAPI_ERROR           For miscellaneous errors.
! \retval ::NVAPI_PROFILE_REMOVED SUCCESS, and the hProfile is no longer valid.
! \retval ::NVAPI_ERROR           For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846227"></a>

## NvAPI_DRS_RestoreProfileDefaultSetting

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25263 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_RestoreProfileDefaultSetting(NvDRSSessionHandle hSession,NvDRSProfileHandle hProfile,NvU32 settingId)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_RestoreProfileDefaultSetting

!   DESCRIPTION: This API restores the given profile setting to predefined(default) values.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession  Input to the session handle.
! \param [in]  hProfile  Input profile handle.
! \param [in]  settingId Input settingId.
!
! \retval ::NVAPI_OK     SUCCESS if the profile is found
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846228"></a>

## NvAPI_DRS_GetBaseProfile

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25282 · prototype

```
NVAPI_INTERFACE NvAPI_DRS_GetBaseProfile(NvDRSSessionHandle hSession,NvDRSProfileHandle * phProfile)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_DRS_GetBaseProfile

!   DESCRIPTION: Returns the handle to the current global profile.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]  hSession    Input to the session handle.
! \param [in]  *phProfile   Returns Base profile handle.
!
! \retval ::NVAPI_OK     SUCCESS if the profile is found
! \retval ::NVAPI_ERROR  For miscellaneous errors.
!
! \ingroup drsapi
```

<a id="sym-1846229"></a>

## NvAPI_SYS_GetChipSetInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25371 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetChipSetInfo(NV_CHIPSET_INFO * pChipSetInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_SYS_GetChipSetInfo

!  This function returns information about the system's chipset.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 95
!
! \retval  NVAPI_INVALID_ARGUMENT              pChipSetInfo is NULL.
! \retval  NVAPI_OK                           *pChipSetInfo is now set.
! \retval  NVAPI_INCOMPATIBLE_STRUCT_VERSION   NV_CHIPSET_INFO version not compatible with driver.
! \ingroup sysgeneral
```

<a id="sym-1846230"></a>

## NvAPI_SYS_GetLidAndDockInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25409 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetLidAndDockInfo(NV_LID_DOCK_PARAMS * pLidAndDock)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GetLidDockInfo

! DESCRIPTION: This function returns the current lid and dock information.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 177
!
! \retval ::NVAPI_OK
! \retval ::NVAPI_ERROR
! \retval ::NVAPI_NOT_SUPPORTED
! \retval ::NVAPI_HANDLE_INVALIDATED
! \retval ::NVAPI_API_NOT_INTIALIZED
!
! \ingroup sysgeneral
```

<a id="sym-1846231"></a>

## NvAPI_SYS_GetDisplayIdFromGpuAndOutputId

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25436 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetDisplayIdFromGpuAndOutputId(NvPhysicalGpuHandle hPhysicalGpu,NvU32 outputId,NvU32 * displayId)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_SYS_GetDisplayIdFromGpuAndOutputId

! DESCRIPTION:     This API converts a Physical GPU handle and output ID to a
!                  display ID.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     hPhysicalGpu   Handle to the physical GPU
! \param [in]     outputId       Connected display output ID on the
!                                target GPU - must only have one bit set
! \param [out]    displayId      Pointer to an NvU32 which contains
!                                 the display ID
!
! \retval  ::NVAPI_OK - completed request
! \retval  ::NVAPI_API_NOT_INTIALIZED - NVAPI not initialized
! \retval  ::NVAPI_ERROR - miscellaneous error occurred
! \retval  ::NVAPI_INVALID_ARGUMENT - Invalid input parameter.
!
! \ingroup sysgeneral
```

<a id="sym-1846232"></a>

## NvAPI_SYS_GetGpuAndOutputIdFromDisplayId

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25463 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetGpuAndOutputIdFromDisplayId(NvU32 displayId,NvPhysicalGpuHandle * hPhysicalGpu,NvU32 * outputId)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_SYS_GetGpuAndOutputIdFromDisplayId

! DESCRIPTION:     This API converts a display ID to a Physical GPU handle and output ID.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]     displayId       Display ID of display to retrieve
!                                 GPU and outputId for
! \param [out]    hPhysicalGpu    Handle to the physical GPU
! \param [out]    outputId )      Connected display output ID on the
!                                 target GPU will only have one bit set.
!
! \retval ::NVAPI_OK
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_ID_OUT_OF_RANGE    The DisplayId corresponds to a
!                                    display which is not within the
!                                    normal outputId range.
! \retval ::NVAPI_ERROR
! \retval ::NVAPI_INVALID_ARGUMENT
!
! \ingroup sysgeneral
```

<a id="sym-1846233"></a>

## NvAPI_SYS_GetPhysicalGpuFromDisplayId

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25489 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetPhysicalGpuFromDisplayId(NvU32 displayId,NvPhysicalGpuHandle * hPhysicalGpu)
```

Комментарий исходника

```

FUNCTION NAME:   NvAPI_SYS_GetPhysicalGpuFromDisplayId

! \code
! DESCRIPTION:     This API retrieves the Physical GPU handle of the connected display
!
! \since Release: 313
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! PARAMETERS:      displayId(IN)     - Display ID of display to retrieve
!                                      GPU handle
!                  hPhysicalGpu(OUT) - Handle to the physical GPU
!
! RETURN STATUS:
!                  NVAPI_OK - completed request
!                  NVAPI_API_NOT_INTIALIZED - NVAPI not initialized
!                  NVAPI_ERROR - miscellaneous error occurred
!                  NVAPI_INVALID_ARGUMENT - Invalid input parameter.
! \endcode
! \ingroup sysgeneral
```

<a id="sym-1846234"></a>

## NvAPI_SYS_GetDisplayDriverInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25559 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetDisplayDriverInfo(__inout NV_DISPLAY_DRIVER_INFO * pDriverInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_SYS_GetDisplayDriverInfo

! DESCRIPTION: This API will return information related to the NVIDIA Display Driver.
!              Note that out of the driver types - Studio, Game Ready, RTX Production Branch, RTX New Feature Branch - only one driver type can be available in system.
!              If NVAPI is unable to get the information of particular driver type, we report all flags as 0 (Unknown).
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 396
!
! \param [inout] pDriverInfo - This structure will be filled with required information.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \ingroup gpu
```

<a id="sym-1846235"></a>

## NvAPI_SYS_GetPhysicalGPUs

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25606 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetPhysicalGPUs(__inout NV_PHYSICAL_GPUS * pPhysicalGPUs)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_SYS_GetPhysicalGPUs

! DESCRIPTION: This API will return the GPU handles for all the physical GPUs
!              in the system. Additional metadata is also returned with each handle.
!
! SUPPORTED OS:  Windows 10 and higher
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 530
!
! \param [inout]    pPhysicalGPUs    - Pointer to the structure holding the physical GPU handle related information.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \retval     NVAPI_NVIDIA_DEVICE_NOT_FOUND       No GPU handles are enumerated.
!
! \ingroup sysgeneral
```

<a id="sym-1846236"></a>

## NvAPI_SYS_GetLogicalGPUs

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25651 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetLogicalGPUs(__inout NV_LOGICAL_GPUS * pLogicalGPUs)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_SYS_GetLogicalGPUs

! DESCRIPTION: This API will return the GPU handles for all the logical GPUs in the system.
!              Additional metadata is also returned with each handle.
!
! SUPPORTED OS:  Windows 10 and higher
!
! MCDM_SUPPORTED
!
! \since Release: 530
!
! \param [inout]    pLogicalGPUs    - Pointer to the structure holding the logical GPU handle related information.
!
! \return  This API can return any of the error codes enumerated in
!          #NvAPI_Status.  If there are return error codes with specific
!          meaning for this API, they are listed below.
!
! \retval     NVAPI_NVIDIA_DEVICE_NOT_FOUND       No GPU handles are enumerated.
!
! \ingroup sysgeneral
```

<a id="sym-1846237"></a>

## NvAPI_NGX_GetDriverFeatureSupport

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25705 · prototype

```
NVAPI_INTERFACE NvAPI_NGX_GetDriverFeatureSupport(__inout NV_NGX_GET_DRIVER_FEATURE_SUPPORT_PARAMS * pParams)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_NGX_GetDriverFeatureSupport

! DESCRIPTION: Query driver support for NGX features.
!              Returns a boolean support status for each queried feature.
!              NV_TRUE indicates the feature is supported, NV_FALSE indicates
!              the feature is unsupported.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 595
!
! \param [inout]  pParams   Pointer to NV_NGX_GET_DRIVER_FEATURE_SUPPORT_PARAMS structure
!
! \return  This API can return any of the error codes enumerated in #NvAPI_Status.
!
! \ingroup sysgeneral
```

<a id="sym-1846238"></a>

## NvAPI_GPU_ClientRegisterForUtilizationSampleUpdates

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 25898 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_ClientRegisterForUtilizationSampleUpdates(__in NvPhysicalGpuHandle hPhysicalGpu,__in NV_GPU_CLIENT_UTILIZATION_PERIODIC_CALLBACK_SETTINGS * pCallbackSettings)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_ClientRegisterForUtilizationSampleUpdates

! \fn NvAPI_GPU_ClientRegisterForUtilizationSampleUpdates()
! \code
!   DESCRIPTION: Register to receive samples of utilization data periodically
!                via a function pointer callback.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release 455
!
! \return        NVAPI_OK                          - Registration was successful
!                NVAPI_API_NOT_INITIALIZED         - NVAPI not initialized
!                NVAPI_INCOMPATIBLE_STRUCT_VERSION - Invalid structure version specified
!                NVAPI_INVALID_CONFIGURATION       - Invalid software environment configuration
!                NVAPI_TIMEOUT                     - Registration request timed out
!                NVAPI_ERROR                       - Unknown underlying error
!
! \endcode
! \ingroup nvtopps
```

<a id="sym-1846239"></a>

## NvAPI_RegisterRiseCallback

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 26003 · prototype

```
NVAPI_INTERFACE NvAPI_RegisterRiseCallback(__in NV_RISE_CALLBACK_SETTINGS * pCallbackSettings)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_RegisterRiseCallback

! \fn NvAPI_RegisterRiseCallback()
! \code
!   DESCRIPTION: Registers a callback for RISE to invoke an interaction
!                back to the RISE client.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release r570
!
! \return        NVAPI_OK                          - Registration was successful
!                NVAPI_API_NOT_INITIALIZED         - NVAPI not initialized
!                NVAPI_INCOMPATIBLE_STRUCT_VERSION - Invalid structure version specified
!                NVAPI_ERROR                       - Unknown underlying error
!
! \endcode
! \ingroup nvtopps
```

<a id="sym-1846240"></a>

## NvAPI_RequestRise

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 26064 · prototype

```
NVAPI_INTERFACE NvAPI_RequestRise(__in NV_REQUEST_RISE_SETTINGS * requestContent)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_RequestRise

! \fn NvAPI_RequestRise()
! \code
!   DESCRIPTION: Request RISE assistance. Callback must be registered via
NvAPI_RegisterRiseCallback.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release r570
!
! \return        NVAPI_OK                          - Registration was successful
!                NVAPI_API_NOT_INITIALIZED         - NVAPI not initialized
!                NVAPI_INCOMPATIBLE_STRUCT_VERSION - Invalid structure version specified
!                NVAPI_INVALID_CONFIGURATION       - Invalid software environment configuration
!                NVAPI_ERROR                       - Unknown underlying error
!
! \endcode
! \ingroup nvtopps
```

<a id="sym-1846241"></a>

## NvAPI_UninstallRise

Source/ThirdParty/NVIDIA/nvapi/nvapi.h, строка 26110 · prototype

```
NVAPI_INTERFACE NvAPI_UninstallRise(__in NV_UNINSTALL_RISE_SETTINGS * requestContent)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_UninstallRise

! \fn NvAPI_UninstallRise()
! \code
!   DESCRIPTION: Uninstalls RISE from the machine. Fails if any clients are
registered via NvAPI_RegisterRiseCallback.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release r570
!
! \return        NVAPI_OK                          - Registration was successful
!                NVAPI_API_NOT_INITIALIZED         - NVAPI not initialized
!                NVAPI_INCOMPATIBLE_STRUCT_VERSION - Invalid structure version specified
!                NVAPI_INVALID_CONFIGURATION       - Invalid software environment configuration
!                NVAPI_ERROR                       - Unknown underlying error
!
! \endcode
! \ingroup nvtopps
```

<a id="sym-1846242"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 140 · prototype

```
NV_DECLARE_HANDLE(NvLogicalGpuHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

Комментарий исходника

```
! \addtogroup nvapihandles
! NVAPI Handles - These handles are retrieved from various calls and passed in to others in NvAPI
!                 These are meant to be opaque types.  Do not assume they correspond to indices, HDCs,
!                 display indexes or anything else.
!
!                 Most handles remain valid until a display re-configuration (display mode set) or GPU
!                 reconfiguration (going into or out of SLI modes) occurs.  If NVAPI_HANDLE_INVALIDATED
!                 is received by an app, it should discard all handles, and re-enumerate them.
! @{
```

<a id="sym-1846243"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 141 · prototype

```
NV_DECLARE_HANDLE(NvPhysicalGpuHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846244"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 142 · prototype

```
NV_DECLARE_HANDLE(NvDisplayHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846245"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 143 · prototype

```
NV_DECLARE_HANDLE(NvMonitorHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846246"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 144 · prototype

```
NV_DECLARE_HANDLE(NvUnAttachedDisplayHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846247"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 145 · prototype

```
NV_DECLARE_HANDLE(NvVisualComputingDeviceHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846248"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 146 · prototype

```
NV_DECLARE_HANDLE(NvEventHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846249"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 149 · prototype

```
NV_DECLARE_HANDLE(NvHICHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846250"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 150 · prototype

```
NV_DECLARE_HANDLE(NvGSyncDeviceHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846251"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 151 · prototype

```
NV_DECLARE_HANDLE(NvVioHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846252"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 152 · prototype

```
NV_DECLARE_HANDLE(NvTransitionHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846253"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 153 · prototype

```
NV_DECLARE_HANDLE(NvAudioHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846254"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 154 · prototype

```
NV_DECLARE_HANDLE(Nv3DVPContextHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846255"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 155 · prototype

```
NV_DECLARE_HANDLE(Nv3DVPTransceiverHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846256"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 156 · prototype

```
NV_DECLARE_HANDLE(Nv3DVPGlassesHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846257"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 157 · prototype

```
NV_DECLARE_HANDLE(NvPcfClientHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846258"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 161 · prototype

```
NV_DECLARE_HANDLE(NvSourceHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846259"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 162 · prototype

```
NV_DECLARE_HANDLE(NvTargetHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846260"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 163 · prototype

```
NV_DECLARE_HANDLE(NVDX_SwapChainHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846261"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 165 · prototype

```
NV_DECLARE_HANDLE(NvPresentBarrierClientHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846262"></a>

## NvAPI_SYS_GetDriverAndBranchVersion

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 449 · prototype

```
NVAPI_INTERFACE NvAPI_SYS_GetDriverAndBranchVersion(NvU32 * pDriverVersion,NvAPI_ShortString szBuildBranchString)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_SYS_GetDriverAndBranchVersion

!   DESCRIPTION: This API returns display driver version and driver-branch string.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [out]  pDriverVersion         Contains the driver version after successful return.
! \param [out]  szBuildBranchString    Contains the driver-branch string after successful return.
!
! \retval ::NVAPI_INVALID_ARGUMENT: either pDriverVersion is NULL or enum index too big
! \retval ::NVAPI_OK - completed request
! \retval ::NVAPI_API_NOT_INTIALIZED - NVAPI not initialized
! \retval ::NVAPI_ERROR - miscellaneous error occurred
!
! \ingroup driverapi
```

<a id="sym-1846263"></a>

## NvAPI_GPU_GetMemoryInfo

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 538 · prototype

```
NvAPI_GPU_GetMemoryInfo(NvPhysicalGpuHandle hPhysicalGpu,NV_DISPLAY_DRIVER_MEMORY_INFO * pMemoryInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846264"></a>

## NvAPI_GPU_GetMemoryInfoEx

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 600 · prototype

```
NVAPI_INTERFACE NvAPI_GPU_GetMemoryInfoEx(NvPhysicalGpuHandle hPhysicalGpu,NV_GPU_MEMORY_INFO_EX * pMemoryInfo)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_GPU_GetMemoryInfoEx

!   DESCRIPTION: This function retrieves the available driver memory footprint for the specified GPU.
!                If the GPU is in TCC Mode, only dedicatedVideoMemory will be returned in pMemoryInfo (NV_GPU_MEMORY_INFO_EX).
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! TCC_SUPPORTED
!
! MCDM_SUPPORTED
!
! \since Release: 520
!
!  \param [in]   hPhysicalGpu  Handle of the physical GPU for which the memory information is to be extracted.
!  \param [out]  pMemoryInfo   The memory footprint available in the driver. See NV_GPU_MEMORY_INFO_EX.
!
!  \retval       NVAPI_INVALID_ARGUMENT             pMemoryInfo is NULL.
!  \retval       NVAPI_OK                           Call successful.
!  \retval       NVAPI_NVIDIA_DEVICE_NOT_FOUND      No NVIDIA GPU driving a display was found.
!  \retval       NVAPI_INCOMPATIBLE_STRUCT_VERSION  NV_GPU_MEMORY_INFO_EX structure version mismatch.
!
!  \ingroup  driverapi
```

<a id="sym-1846265"></a>

## NvAPI_EnumPhysicalGPUs

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 633 · prototype

```
NVAPI_INTERFACE NvAPI_EnumPhysicalGPUs(NvPhysicalGpuHandle nvGPUHandle[NVAPI_MAX_PHYSICAL_GPUS],NvU32 * pGpuCount)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_EnumPhysicalGPUs

! This function returns an array of physical GPU handles.
! Each handle represents a physical GPU present in the system.
! That GPU may be part of an SLI configuration, or may not be visible to the OS directly.
!
! At least one GPU must be present in the system and running an NVIDIA display driver.
!
! The array nvGPUHandle will be filled with physical GPU handle values. The returned
! gpuCount determines how many entries in the array are valid.
!
! \note In drivers older than 105.00, all physical GPU handles get invalidated on a
!       modeset. So the calling applications need to renum the handles after every modeset.\n
!       With drivers 105.00 and up, all physical GPU handles are constant.
!       Physical GPU handles are constant as long as the GPUs are not physically moved and
!       the SBIOS VGA order is unchanged.
!
!       For GPU handles in TCC MODE please use NvAPI_EnumTCCPhysicalGPUs()
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \par Introduced in
! \since Release: 80
!
! \retval NVAPI_INVALID_ARGUMENT         nvGPUHandle or pGpuCount is NULL
! \retval NVAPI_OK                       One or more handles were returned
! \retval NVAPI_NVIDIA_DEVICE_NOT_FOUND  No NVIDIA GPU driving a display was found
! \ingroup gpu
```

<a id="sym-1846266"></a>

## NV_DECLARE_HANDLE

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 636 · prototype

```
NV_DECLARE_HANDLE(NVDX_ObjectHandle)
```

[Одноимённые определения макроса](macros.md#macro-1600)

<a id="sym-1846267"></a>

## NvAPI_D3D_GetObjectHandleForResource

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_common.h, строка 662 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_GetObjectHandleForResource(IUnknown * pDevice,IUnknown * pResource,NVDX_ObjectHandle * pHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_GetObjectHandleForResource

!   DESCRIPTION: This API gets a handle to a resource.
!
! \param [in]  pDev       The ID3D11Device, ID3D10Device or IDirect3DDevice9 or ID3D11DeviceContext to use
! \param [in]  pResource  The ID3D11Resource, ID3D10Resource or IDirect3DResource9 from which
!                         we want the NvAPI handle
! \param [out]  pHandle   A handle to the resource
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \return ::NVAPI_OK if the handle was populated.
!
! \ingroup dx
```

<a id="sym-1846268"></a>

## NvAPI_D3D11_CreateDevice

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_d3dext.h, строка 84 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateDevice(IDXGIAdapter * pAdapter,D3D_DRIVER_TYPE DriverType,HMODULE Software,UINT Flags,CONST D3D_FEATURE_LEVEL * pFeatureLevels,UINT FeatureLevels,UINT SDKVersion,ID3D11Device ** ppDevice,D3D_FEATURE_LEVEL * pFeatureLevel,ID3D11DeviceContext ** ppImmediateContext,NVAPI_DEVICE_FEATURE_LEVEL * pSupportedLevel)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_CreateDevice

!   DESCRIPTION: This function tries to create a DirectX 11 device. If the call fails (if we are running
!                on pre-DirectX 11 hardware), depending on the type of hardware it will try to create a DirectX 10.1 OR DirectX 10.0+
!                OR DirectX 10.0 device. The function call is the same as D3D11CreateDevice(), but with an extra
!                argument (D3D_FEATURE_LEVEL supported by the device) that the function fills in. This argument
!                can contain -1 (NVAPI_DEVICE_FEATURE_LEVEL_NULL), if the requested featureLevel is less than DirecX 10.0.
!
!            NOTE: When NvAPI_D3D11_CreateDevice is called with 10+ feature level we have an issue on few set of
!                  tesla hardware (G80/G84/G86/G92/G94/G96) which does not support all feature level 10+ functionality
!                  e.g. calling driver with mismatch between RenderTarget and Depth Buffer. App developers should
!                  take into consideration such limitation when using NVAPI on such tesla hardwares.
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [in]   pAdapter
! \param [in]   DriverType
! \param [in]   Software
! \param [in]   Flags
! \param [in]   *pFeatureLevels
! \param [in]   FeatureLevels
! \param [in]   SDKVersion
! \param [in]   **ppDevice
! \param [in]   *pFeatureLevel
! \param [in]   **ppImmediateContext
! \param [in]   *pSupportedLevel  D3D_FEATURE_LEVEL supported
!
! \return NVAPI_OK if the createDevice call succeeded.
!
! \ingroup dx
```

<a id="sym-1846269"></a>

## NvAPI_D3D11_CreateDeviceAndSwapChain

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_d3dext.h, строка 134 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_CreateDeviceAndSwapChain(IDXGIAdapter * pAdapter,D3D_DRIVER_TYPE DriverType,HMODULE Software,UINT Flags,CONST D3D_FEATURE_LEVEL * pFeatureLevels,UINT FeatureLevels,UINT SDKVersion,CONST DXGI_SWAP_CHAIN_DESC * pSwapChainDesc,IDXGISwapChain ** ppSwapChain,ID3D11Device ** ppDevice,D3D_FEATURE_LEVEL * pFeatureLevel,ID3D11DeviceContext ** ppImmediateContext,NVAPI_DEVICE_FEATURE_LEVEL * pSupportedLevel)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_CreateDeviceAndSwapChain

!   DESCRIPTION: This function tries to create a DirectX 11 device and swap chain. If the call fails (if we are
!                running on pre=DirectX 11 hardware), depending on the type of hardware it will try to create a DirectX 10.1 OR
!                DirectX 10.0+ OR DirectX 10.0 device. The function call is the same as D3D11CreateDeviceAndSwapChain,
!                but with an extra argument (D3D_FEATURE_LEVEL supported by the device) that the function fills
!                in. This argument can contain -1 (NVAPI_DEVICE_FEATURE_LEVEL_NULL), if the requested featureLevel
!                is less than DirectX 10.0.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [in]     pAdapter
! \param [in]     DriverType
! \param [in]     Software
! \param [in]     Flags
! \param [in]     *pFeatureLevels
! \param [in]     FeatureLevels
! \param [in]     SDKVersion
! \param [in]     *pSwapChainDesc
! \param [in]     **ppSwapChain
! \param [in]     **ppDevice
! \param [in]     *pFeatureLevel
! \param [in]     **ppImmediateContext
! \param [in]     *pSupportedLevel  D3D_FEATURE_LEVEL supported
!
!return  NVAPI_OK if the createDevice with swap chain call succeeded.
!
! \ingroup dx
```

<a id="sym-1846270"></a>

## NvAPI_D3D11_SetDepthBoundsTest

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_d3dext.h, строка 173 · prototype

```
NVAPI_INTERFACE NvAPI_D3D11_SetDepthBoundsTest(IUnknown * pDeviceOrContext,NvU32 bEnable,float fMinDepth,float fMaxDepth)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D11_SetDepthBoundsTest

!   DESCRIPTION: This function enables/disables the depth bounds test
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]        pDeviceOrContext   The device or device context to set depth bounds test
! \param [in]        bEnable            Enable(non-zero)/disable(zero) the depth bounds test
! \param [in]        fMinDepth          The minimum depth for depth bounds test
! \param [in]        fMaxDepth          The maximum depth for depth bounds test
!                                       The valid values for fMinDepth and fMaxDepth
!                                       are such that 0 <= fMinDepth <= fMaxDepth <= 1
!
! \return  ::NVAPI_OK if the depth bounds test was correcly enabled or disabled
!
! \ingroup dx
```

<a id="sym-1846271"></a>

## NvAPI_D3D_GetCurrentSLIState

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_sli.h, строка 92 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_GetCurrentSLIState(IUnknown * pDevice,NV_GET_CURRENT_SLI_STATE * pSliState)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_D3D_GetCurrentSLIState

! DESCRIPTION:     This function returns the current SLI state for the specified device.  The structure
!                  contains the number of AFR groups, the current AFR group index,
!                  and what the AFR group index will be for the next frame. \p
!                  pDevice can be either a IDirect3DDevice9 or ID3D10Device pointer.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 173
!
! \retval         NVAPI_OK     Completed request
! \retval         NVAPI_ERROR  Error occurred
!
! \ingroup  dx
```

<a id="sym-1846272"></a>

## NvAPI_D3D_SetResourceHint

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_sli.h, строка 171 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_SetResourceHint(IUnknown * pDev,NVDX_ObjectHandle obj,NVAPI_D3D_SETRESOURCEHINT_CATEGORY dwHintCategory,NvU32 dwHintName,NvU32 * pdwHintValue)
```

Комментарий исходника

```
! \ingroup dx
```

<a id="sym-1846273"></a>

## NvAPI_D3D_BeginResourceRendering

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_sli.h, строка 212 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_BeginResourceRendering(IUnknown * pDeviceOrContext,NVDX_ObjectHandle obj,NvU32 Flags)
```

Комментарий исходника

```
! \ingroup dx
```

<a id="sym-1846274"></a>

## NvAPI_D3D_EndResourceRendering

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_sli.h, строка 240 · prototype

```
NVAPI_INTERFACE NvAPI_D3D_EndResourceRendering(IUnknown * pDeviceOrContext,NVDX_ObjectHandle obj,NvU32 Flags)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_D3D_EndResourceRendering

!   DESCRIPTION: This function tells the driver that the resource is done receiving updates. It must be used in combination with
!                NvAPI_D3D_BeginResourceRendering().
!                The primary use of this function is allow the driver to initiate early inter-frame syncs of resources while running in AFR SLI mode.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 185
!
! \param [in]  pDev         IDirect3DDevice9, ID3D10Device, ID3D11Device or ID3D11DeviceContext that is using the resource
! \param [in]  obj          Previously obtained HV resource handle
! \param [in]  Flags        Reserved, must be zero

! \retval ::NVAPI_OK                Function succeeded, if used properly and driver can initiate proper sync'ing of the resources.
! \retval ::NVAPI_INVALID_ARGUMENT  Bad argument(s) or invalid flag values
! \retval ::NVAPI_INVALID_CALL      Mismatched begin/end calls
!
! \ingroup dx
```

<a id="sym-1846275"></a>

## NvAPI_Stereo_Enable

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 55 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_Enable(void)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_Enable

! DESCRIPTION:   This APU enables stereo mode in the registry.
!                Calls to this function affect the entire system.
!                If stereo is not enabled, then calls to functions that require that stereo is enabled have no effect,
!                and will return the appropriate error code.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \retval ::NVAPI_OK                      Stereo is now enabled.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED  Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846276"></a>

## NvAPI_Stereo_Disable

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 77 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_Disable(void)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_Disable

! DESCRIPTION:   This API disables stereo mode in the registry.
!                Calls to this function affect the entire system.
!                If stereo is not enabled, then calls to functions that require that stereo is enabled have no effect,
!                and will return the appropriate error code.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \retval ::NVAPI_OK                     Stereo is now disabled.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846277"></a>

## NvAPI_Stereo_IsEnabled

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 98 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_IsEnabled(NvU8 * pIsStereoEnabled)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_IsEnabled

! DESCRIPTION:   This API checks if stereo mode is enabled in the registry.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [out]     pIsStereoEnabled   Address where the result of the inquiry will be placed.
!
! \retval ::NVAPI_OK                       Check was sucessfully completed and result reflects current state of stereo availability.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED   Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846278"></a>

## NvAPI_Stereo_CreateHandleFromIUnknown

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 133 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_CreateHandleFromIUnknown(IUnknown * pDevice,StereoHandle * pStereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_CreateHandleFromIUnknown

! DESCRIPTION:   This API creates a stereo handle that is used in subsequent calls related to a given device interface.
!                This must be called before any other NvAPI_Stereo_ function for that handle.
!                Multiple devices can be used at one time using multiple calls to this function (one per each device).
!
! HOW TO USE:    After the Direct3D device is created, create the stereo handle.
!                On call success:
!                -# Use all other NvAPI_Stereo_ functions that have stereo handle as first parameter.
!                -# After the device interface that corresponds to the the stereo handle is destroyed,
!                the application should call NvAPI_DestroyStereoHandle() for that stereo handle.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     pDevice        Pointer to IUnknown interface that is IDirect3DDevice9* in DX9, ID3D10Device*.
! \param [out]    pStereoHandle  Pointer to the newly created stereo handle.
!
! \retval ::NVAPI_OK                       Stereo handle is created for given device interface.
! \retval ::NVAPI_INVALID_ARGUMENT         Provided device interface is invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED   Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846279"></a>

## NvAPI_Stereo_DestroyHandle

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 157 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_DestroyHandle(StereoHandle stereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_DestroyHandle

! DESCRIPTION:   This API destroys the stereo handle created with one of the NvAPI_Stereo_CreateHandleFrom() functions.
!                This should be called after the device corresponding to the handle has been destroyed.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle  Stereo handle that is to be destroyed.
!
! \retval ::NVAPI_OK                      Stereo handle is destroyed.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED  Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846280"></a>

## NvAPI_Stereo_Activate

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 184 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_Activate(StereoHandle stereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_Activate

! DESCRIPTION:   This API activates stereo for the device interface corresponding to the given stereo handle.
!                Activating stereo is possible only if stereo was enabled previously in the registry.
!                If stereo is not activated, then calls to functions that require that stereo is activated have no effect,
!                and will return the appropriate error code.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]    stereoHandle  Stereo handle corresponding to the device interface.
!
! \retval ::NVAPI_OK                                Stereo is turned on.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE   Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED            Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846281"></a>

## NvAPI_Stereo_Deactivate

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 210 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_Deactivate(StereoHandle stereoHandle)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_Deactivate

! DESCRIPTION:   This API deactivates stereo for the given device interface.
!                If stereo is not activated, then calls to functions that require that stereo is activated have no effect,
!                and will return the appropriate error code.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle  Stereo handle that corresponds to the device interface.
!
! \retval ::NVAPI_OK                               Stereo is turned off.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE  Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED           Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846282"></a>

## NvAPI_Stereo_IsActivated

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 235 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_IsActivated(StereoHandle stereoHandle,NvU8 * pIsStereoOn)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_IsActivated

! DESCRIPTION:   This API checks if stereo is activated for the given device interface.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]    stereoHandle  Stereo handle that corresponds to the device interface.
! \param [in]    pIsStereoOn   Address where result of the inquiry will be placed.
!
! \retval ::NVAPI_OK - Check was sucessfully completed and result reflects current state of stereo (on/off).
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE - Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED - NVAPI not initialized.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED - Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR - Something is wrong (generic error).
!
! \ingroup stereoapi
```

<a id="sym-1846283"></a>

## NvAPI_Stereo_GetSeparation

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 260 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_GetSeparation(StereoHandle stereoHandle,float * pSeparationPercentage)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_GetSeparation

! DESCRIPTION:   This API gets current separation value (in percents).
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle           Stereo handle that corresponds to the device interface.
! \param [out]    pSeparationPercentage  Address of @c float type variable to store current separation percentage in.
!
! \retval ::NVAPI_OK                                Retrieval of separation percentage was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE   Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED            Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846284"></a>

## NvAPI_Stereo_SetSeparation

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 286 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetSeparation(StereoHandle stereoHandle,float newSeparationPercentage)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_SetSeparation

! DESCRIPTION:   This API sets separation to given percentage.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle             Stereo handle that corresponds to the device interface.
! \param [in]     newSeparationPercentage  New value for separation percentage.
!
! \retval ::NVAPI_OK                               Setting of separation percentage was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE  Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED               NVAPI not initialized.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED           Stereo part of NVAPI not initialized.
! \retval ::NVAPI_STEREO_PARAMETER_OUT_OF_RANGE    Given separation percentage is out of [0..100] range.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846285"></a>

## NvAPI_Stereo_GetConvergence

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 311 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_GetConvergence(StereoHandle stereoHandle,float * pConvergence)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_GetConvergence

! DESCRIPTION:   This API gets the current convergence value.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle   Stereo handle that corresponds to the device interface.
! \param [out]    pConvergence   Address of @c float type variable to store current convergence value in.
!
! \retval ::NVAPI_OK                               Retrieval of convergence value was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE  Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED           Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846286"></a>

## NvAPI_Stereo_SetConvergence

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 336 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetConvergence(StereoHandle stereoHandle,float newConvergence)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_SetConvergence

! DESCRIPTION:   This API sets convergence to the given value.
!
! WHEN TO USE:   After the stereo handle for the device interface is created via successfull call to the appropriate NvAPI_Stereo_CreateHandleFrom() function.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \since Release: 180
!
! \param [in]     stereoHandle              Stereo handle that corresponds to the device interface.
! \param [in]     newConvergence            New value for convergence.
!
! \retval ::NVAPI_OK                                Setting of convergence value was successfull.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE   Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED
! \retval ::NVAPI_STEREO_NOT_INITIALIZED            Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR
!
! \ingroup stereoapi
```

<a id="sym-1846287"></a>

## NvAPI_Stereo_SetActiveEye

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 374 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetActiveEye(StereoHandle hStereoHandle,NV_STEREO_ACTIVE_EYE StereoEye)
```

Комментарий исходника

```
! \ingroup stereoapi
```

<a id="sym-1846288"></a>

## NvAPI_Stereo_SetDriverMode

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 408 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetDriverMode(NV_STEREO_DRIVER_MODE mode)
```

Комментарий исходника

```
! \ingroup stereoapi
```

<a id="sym-1846289"></a>

## NvAPI_Stereo_GetEyeSeparation

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 432 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_GetEyeSeparation(StereoHandle hStereoHandle,float * pSeparation)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_GetEyeSeparation

! DESCRIPTION:   This API returns eye separation as a ratio of <between eye distance>/<physical screen width>.
!
! HOW TO USE:    After the stereo handle for device interface is created via successfull call to appropriate API. Applies only to DirectX 9 and up.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [in]   stereoHandle  Stereo handle that corresponds to the device interface.
! \param [out]  pSeparation   Eye separation.
!
! \retval ::NVAPI_OK                               Active eye is set.
! \retval ::NVAPI_STEREO_INVALID_DEVICE_INTERFACE  Device interface is not valid. Create again, then attach again.
! \retval ::NVAPI_API_NOT_INTIALIZED               NVAPI not initialized.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED           Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR  (generic error).
!
! \ingroup stereoapi
```

<a id="sym-1846290"></a>

## NvAPI_Stereo_IsWindowedModeSupported

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 453 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_IsWindowedModeSupported(NvU8 * bSupported)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_IsWindowedModeSupported

! DESCRIPTION:   This API returns availability of windowed mode stereo
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! \param [out] bSupported(OUT)    != 0  - supported,  \n
!                                 == 0  - is not supported
!
!
! \retval ::NVAPI_OK                      Retrieval of frustum adjust mode was successfull.
! \retval ::NVAPI_API_NOT_INTIALIZED      NVAPI not initialized.
! \retval ::NVAPI_STEREO_NOT_INITIALIZED  Stereo part of NVAPI not initialized.
! \retval ::NVAPI_ERROR                   Something is wrong (generic error).
!
! \ingroup stereoapi
```

<a id="sym-1846291"></a>

## NvAPI_Stereo_SetSurfaceCreationMode

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 485 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetSurfaceCreationMode(__in StereoHandle hStereoHandle,__in NVAPI_STEREO_SURFACECREATEMODE creationMode)
```

Комментарий исходника

```
! \ingroup stereoapi
```

<a id="sym-1846292"></a>

## NvAPI_Stereo_GetSurfaceCreationMode

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 509 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_GetSurfaceCreationMode(__in StereoHandle hStereoHandle,__in NVAPI_STEREO_SURFACECREATEMODE * pCreationMode)
```

Комментарий исходника

```
! \ingroup stereoapi
```

<a id="sym-1846293"></a>

## NvAPI_Stereo_Debug_WasLastDrawStereoized

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 529 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_Debug_WasLastDrawStereoized(__in StereoHandle hStereoHandle,__out NvU8 * pWasStereoized)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_Debug_WasLastDrawStereoized

! \param [in]  hStereoHandle    Stereo handle that corresponds to the device interface.
! \param [out] pWasStereoized   Address where result of the inquiry will be placed.
!
! SUPPORTED OS:  Windows 10 and higher
!
!
! DESCRIPTION: This API checks if the last draw call was stereoized. It is a very expensive to call and should be used for debugging purpose *only*.
!
! WHEN TO USE: After the stereo handle for device interface is created via successful call to appropriate NvAPI_Stereo_CreateHandleFrom function.
!
! \return      This API can return any of the error codes enumerated in #NvAPI_Status.
!              There are no return error codes with specific meaning for this API.
!
! \ingroup stereoapi
```

<a id="sym-1846294"></a>

## NvAPI_Stereo_SetDefaultProfile

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 553 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_SetDefaultProfile(__in const char * szProfileName)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_SetDefaultProfile

!
! SUPPORTED OS:  Windows 10 and higher
!
!
! DESCRIPTION: This API defines the stereo profile used by the driver in case the application has no associated profile.
!
! WHEN TO USE: To take effect, this API must be called before D3D device is created. Calling once a device has been created will not affect the current device.
!
! \param [in]  szProfileName        Default profile name.
!
! \return      This API can return any of the error codes enumerated in #NvAPI_Status.
!              Error codes specific to this API are described below.
!
! \retval      NVAPI_SUCCESS                               - Default stereo profile name has been copied into szProfileName.
! \retval      NVAPI_INVALID_ARGUMENT                      - szProfileName == NULL.
! \retval      NVAPI_DEFAULT_STEREO_PROFILE_DOES_NOT_EXIST - Default stereo profile does not exist
!
! \ingroup stereoapi
```

<a id="sym-1846295"></a>

## NvAPI_Stereo_GetDefaultProfile

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_stereo.h, строка 586 · prototype

```
NVAPI_INTERFACE NvAPI_Stereo_GetDefaultProfile(__in NvU32 cbSizeIn,__out_bcount_part_opt (cbSizeIn,* pcbSizeOut)char * szProfileName,__out NvU32 * pcbSizeOut)
```

Комментарий исходника

```


FUNCTION NAME: NvAPI_Stereo_GetDefaultProfile

! SUPPORTED OS:  Windows 10 and higher
!
!
! DESCRIPTION: This API retrieves the current default stereo profile.
!
!              After call cbSizeOut contain 0 if default profile is not set required buffer size cbSizeOut.
!              To get needed buffer size this function can be called with szProfileName==0 and cbSizeIn == 0.
!
! WHEN TO USE: This API can be called at any time.
!
!
! \param [in]   cbSizeIn             Size of buffer allocated for default stereo profile name.
! \param [out]  szProfileName        Default stereo profile name.
! \param [out]  pcbSizeOut           Required buffer size.
!                     # ==0 - there is no default stereo profile name currently set
!                     # !=0 - size of buffer required for currently set default stereo profile name including trailing '0'.
!
!
! \return      This API can return any of the error codes enumerated in #NvAPI_Status.
!              Error codes specific to this API are described below.
!
! \retval      NVAPI_SUCCESS                                - Default stereo profile name has been copied into szProfileName.
! \retval      NVAPI_DEFAULT_STEREO_PROFILE_IS_NOT_DEFINED  - There is no default stereo profile set at this time.
! \retval      NVAPI_INVALID_ARGUMENT                       - pcbSizeOut == 0 or cbSizeIn >= *pcbSizeOut && szProfileName == 0
! \retval      NVAPI_INSUFFICIENT_BUFFER                    - cbSizeIn < *pcbSizeOut
!
! \ingroup stereoapi
```

<a id="sym-1846296"></a>

## NvAPI_DISP_GetGDIPrimaryDisplayId

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_surround.h, строка 53 · prototype

```
NVAPI_INTERFACE NvAPI_DISP_GetGDIPrimaryDisplayId(NvU32 * displayId)
```

Комментарий исходника

```
! SUPPORTED OS:  Windows 10 and higher
!


FUNCTION NAME:   NvAPI_DISP_GetGDIPrimaryDisplayId

! DESCRIPTION:     This API returns the Display ID of the GDI Primary.
!
! \param [out]     displayId   Display ID of the GDI Primary display.
!
! \retval ::NVAPI_OK:                          Capabilties have been returned.
! \retval ::NVAPI_NVIDIA_DEVICE_NOT_FOUND:     GDI Primary not on an NVIDIA GPU.
! \retval ::NVAPI_INVALID_ARGUMENT:            One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED:          The NvAPI API needs to be initialized first
! \retval ::NVAPI_NO_IMPLEMENTATION:           This entrypoint not available
! \retval ::NVAPI_ERROR:                       Miscellaneous error occurred
!
! \ingroup dispcontrol
```

<a id="sym-1846297"></a>

## NvAPI_Mosaic_GetDisplayViewportsByResolution

Source/ThirdParty/NVIDIA/nvapi/nvapi_lite_surround.h, строка 89 · prototype

```
NVAPI_INTERFACE NvAPI_Mosaic_GetDisplayViewportsByResolution(NvU32 displayId,NvU32 srcWidth,NvU32 srcHeight,NV_RECT viewports[NV_MOSAIC_MAX_DISPLAYS],NvU8 * bezelCorrected)
```

Комментарий исходника

```


FUNCTION NAME:   NvAPI_Mosaic_GetDisplayViewportsByResolution

! DESCRIPTION:     This API returns the viewports that would be applied on
!                  the requested display.
!
! \param [in]      displayId       Display ID of a single display in the active
!                                  mosaic topology to query.
! \param [in]      srcWidth        Width of full display topology. If both
!                                  width and height are 0, the current
!                                  resolution is used.
! \param [in]      srcHeight       Height of full display topology. If both
!                                  width and height are 0, the current
!                                  resolution is used.
! \param [out]     viewports       Array of NV_RECT viewports.
! SUPPORTED OS:  Windows 10 and higher
!
!                                  If the requested resolution is a single-wide
!                                  resolution, only viewports[0] will
!                                  contain the viewport details, regardless
!                                  of which display is driving the display.
! \param [out]     bezelCorrected  Returns 1 if the requested resolution is
!                                  bezel corrected. May be NULL.
!
! \retval ::NVAPI_OK                          Capabilties have been returned.
! \retval ::NVAPI_INVALID_ARGUMENT            One or more args passed in are invalid.
! \retval ::NVAPI_API_NOT_INTIALIZED          The NvAPI API needs to be initialized first
! \retval ::NVAPI_MOSAIC_NOT_ACTIVE           The display does not belong to an active Mosaic Topology
! \retval ::NVAPI_NO_IMPLEMENTATION           This entrypoint not available
! \retval ::NVAPI_ERROR                       Miscellaneous error occurred
!
! \ingroup mosaicapi
```

<a id="sym-1846298"></a>

## oggpack_writeinit

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 118 · prototype

```
void oggpack_writeinit(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846299"></a>

## oggpack_writecheck

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 119 · prototype

```
int oggpack_writecheck(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846300"></a>

## oggpack_writetrunc

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 120 · prototype

```
void oggpack_writetrunc(oggpack_buffer * b,long bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846301"></a>

## oggpack_writealign

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 121 · prototype

```
void oggpack_writealign(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846302"></a>

## oggpack_writecopy

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 122 · prototype

```
void oggpack_writecopy(oggpack_buffer * b,void * source,long bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846303"></a>

## oggpack_reset

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 123 · prototype

```
void oggpack_reset(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846304"></a>

## oggpack_writeclear

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 124 · prototype

```
void oggpack_writeclear(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846305"></a>

## oggpack_readinit

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 125 · prototype

```
void oggpack_readinit(oggpack_buffer * b,unsigned char * buf,int bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846306"></a>

## oggpack_write

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 126 · prototype

```
void oggpack_write(oggpack_buffer * b,unsigned long value,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846307"></a>

## oggpack_look

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 127 · prototype

```
long oggpack_look(oggpack_buffer * b,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846308"></a>

## oggpack_look1

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 128 · prototype

```
long oggpack_look1(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846309"></a>

## oggpack_adv

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 129 · prototype

```
void oggpack_adv(oggpack_buffer * b,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846310"></a>

## oggpack_adv1

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 130 · prototype

```
void oggpack_adv1(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846311"></a>

## oggpack_read

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 131 · prototype

```
long oggpack_read(oggpack_buffer * b,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846312"></a>

## oggpack_read1

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 132 · prototype

```
long oggpack_read1(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846313"></a>

## oggpack_bytes

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 133 · prototype

```
long oggpack_bytes(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846314"></a>

## oggpack_bits

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 134 · prototype

```
long oggpack_bits(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846315"></a>

## oggpack_get_buffer

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 135 · prototype

```
unsigned char * oggpack_get_buffer(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846316"></a>

## oggpackB_writeinit

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 137 · prototype

```
void oggpackB_writeinit(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846317"></a>

## oggpackB_writecheck

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 138 · prototype

```
int oggpackB_writecheck(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846318"></a>

## oggpackB_writetrunc

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 139 · prototype

```
void oggpackB_writetrunc(oggpack_buffer * b,long bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846319"></a>

## oggpackB_writealign

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 140 · prototype

```
void oggpackB_writealign(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846320"></a>

## oggpackB_writecopy

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 141 · prototype

```
void oggpackB_writecopy(oggpack_buffer * b,void * source,long bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846321"></a>

## oggpackB_reset

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 142 · prototype

```
void oggpackB_reset(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846322"></a>

## oggpackB_writeclear

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 143 · prototype

```
void oggpackB_writeclear(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846323"></a>

## oggpackB_readinit

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 144 · prototype

```
void oggpackB_readinit(oggpack_buffer * b,unsigned char * buf,int bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846324"></a>

## oggpackB_write

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 145 · prototype

```
void oggpackB_write(oggpack_buffer * b,unsigned long value,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846325"></a>

## oggpackB_look

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 146 · prototype

```
long oggpackB_look(oggpack_buffer * b,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846326"></a>

## oggpackB_look1

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 147 · prototype

```
long oggpackB_look1(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846327"></a>

## oggpackB_adv

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 148 · prototype

```
void oggpackB_adv(oggpack_buffer * b,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846328"></a>

## oggpackB_adv1

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 149 · prototype

```
void oggpackB_adv1(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846329"></a>

## oggpackB_read

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 150 · prototype

```
long oggpackB_read(oggpack_buffer * b,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846330"></a>

## oggpackB_read1

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 151 · prototype

```
long oggpackB_read1(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846331"></a>

## oggpackB_bytes

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 152 · prototype

```
long oggpackB_bytes(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846332"></a>

## oggpackB_bits

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 153 · prototype

```
long oggpackB_bits(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846333"></a>

## oggpackB_get_buffer

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 154 · prototype

```
unsigned char * oggpackB_get_buffer(oggpack_buffer * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846334"></a>

## ogg_stream_packetin

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 158 · prototype

```
int ogg_stream_packetin(ogg_stream_state * os,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846335"></a>

## ogg_stream_iovecin

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 159 · prototype

```
int ogg_stream_iovecin(ogg_stream_state * os,ogg_iovec_t * iov,int count,long e_o_s,ogg_int64_t granulepos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846336"></a>

## ogg_stream_pageout

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 161 · prototype

```
int ogg_stream_pageout(ogg_stream_state * os,ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846337"></a>

## ogg_stream_pageout_fill

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 162 · prototype

```
int ogg_stream_pageout_fill(ogg_stream_state * os,ogg_page * og,int nfill)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846338"></a>

## ogg_stream_flush

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 163 · prototype

```
int ogg_stream_flush(ogg_stream_state * os,ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846339"></a>

## ogg_sync_init

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 167 · prototype

```
int ogg_sync_init(ogg_sync_state * oy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846340"></a>

## ogg_sync_clear

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 168 · prototype

```
int ogg_sync_clear(ogg_sync_state * oy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846341"></a>

## ogg_sync_reset

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 169 · prototype

```
int ogg_sync_reset(ogg_sync_state * oy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846342"></a>

## ogg_sync_destroy

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 170 · prototype

```
int ogg_sync_destroy(ogg_sync_state * oy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846343"></a>

## ogg_sync_check

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 171 · prototype

```
int ogg_sync_check(ogg_sync_state * oy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846344"></a>

## ogg_sync_buffer

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 173 · prototype

```
char * ogg_sync_buffer(ogg_sync_state * oy,long size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846345"></a>

## ogg_sync_wrote

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 174 · prototype

```
int ogg_sync_wrote(ogg_sync_state * oy,long bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846346"></a>

## ogg_sync_pageseek

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 175 · prototype

```
long ogg_sync_pageseek(ogg_sync_state * oy,ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846347"></a>

## ogg_sync_pageout

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 176 · prototype

```
int ogg_sync_pageout(ogg_sync_state * oy,ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846348"></a>

## ogg_stream_pagein

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 177 · prototype

```
int ogg_stream_pagein(ogg_stream_state * os,ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846349"></a>

## ogg_stream_packetout

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 178 · prototype

```
int ogg_stream_packetout(ogg_stream_state * os,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846350"></a>

## ogg_stream_packetpeek

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 179 · prototype

```
int ogg_stream_packetpeek(ogg_stream_state * os,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846351"></a>

## ogg_stream_init

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 183 · prototype

```
int ogg_stream_init(ogg_stream_state * os,int serialno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846352"></a>

## ogg_stream_clear

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 184 · prototype

```
int ogg_stream_clear(ogg_stream_state * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846353"></a>

## ogg_stream_reset

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 185 · prototype

```
int ogg_stream_reset(ogg_stream_state * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846354"></a>

## ogg_stream_reset_serialno

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 186 · prototype

```
int ogg_stream_reset_serialno(ogg_stream_state * os,int serialno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846355"></a>

## ogg_stream_destroy

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 187 · prototype

```
int ogg_stream_destroy(ogg_stream_state * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846356"></a>

## ogg_stream_check

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 188 · prototype

```
int ogg_stream_check(ogg_stream_state * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846357"></a>

## ogg_stream_eos

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 189 · prototype

```
int ogg_stream_eos(ogg_stream_state * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846358"></a>

## ogg_page_checksum_set

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 191 · prototype

```
void ogg_page_checksum_set(ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846359"></a>

## ogg_page_version

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 193 · prototype

```
int ogg_page_version(const ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846360"></a>

## ogg_page_continued

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 194 · prototype

```
int ogg_page_continued(const ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846361"></a>

## ogg_page_bos

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 195 · prototype

```
int ogg_page_bos(const ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846362"></a>

## ogg_page_eos

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 196 · prototype

```
int ogg_page_eos(const ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846363"></a>

## ogg_page_granulepos

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 197 · prototype

```
ogg_int64_t ogg_page_granulepos(const ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846364"></a>

## ogg_page_serialno

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 198 · prototype

```
int ogg_page_serialno(const ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846365"></a>

## ogg_page_pageno

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 199 · prototype

```
long ogg_page_pageno(const ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846366"></a>

## ogg_page_packets

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 200 · prototype

```
int ogg_page_packets(const ogg_page * og)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846367"></a>

## ogg_packet_clear

Source/ThirdParty/Ogg/libogg-1.2.2/include/ogg/ogg.h, строка 202 · prototype

```
void ogg_packet_clear(ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846368"></a>

## oapvm_create

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 810 · prototype

```
OAPV_EXPORT oapvm_t oapvm_create(int * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846369"></a>

## oapvm_delete

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 811 · prototype

```
OAPV_EXPORT void oapvm_delete(oapvm_t mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846370"></a>

## oapvm_set

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 812 · prototype

```
OAPV_EXPORT int oapvm_set(oapvm_t mid,int group_id,int type,void * data,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846371"></a>

## oapvm_get

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 813 · prototype

```
OAPV_EXPORT int oapvm_get(oapvm_t mid,int group_id,int type,void ** data,int * size,unsigned char * uuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846372"></a>

## oapvm_rem

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 814 · prototype

```
OAPV_EXPORT int oapvm_rem(oapvm_t mid,int group_id,int type,unsigned char * uuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846373"></a>

## oapvm_set_all

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 815 · prototype

```
OAPV_EXPORT int oapvm_set_all(oapvm_t mid,oapvm_payload_t * pld,int num_plds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846374"></a>

## oapvm_get_all

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 816 · prototype

```
OAPV_EXPORT int oapvm_get_all(oapvm_t mid,oapvm_payload_t * pld,int * num_plds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846375"></a>

## oapvm_rem_all

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 817 · prototype

```
OAPV_EXPORT void oapvm_rem_all(oapvm_t mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846376"></a>

## oapve_create

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 824 · prototype

```
OAPV_EXPORT oapve_t oapve_create(oapve_cdesc_t * cdesc,int * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846377"></a>

## oapve_delete

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 825 · prototype

```
OAPV_EXPORT void oapve_delete(oapve_t eid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846378"></a>

## oapve_config

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 826 · prototype

```
OAPV_EXPORT int oapve_config(oapve_t eid,int cfg,void * buf,int * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846379"></a>

## oapve_param_default

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 827 · prototype

```
OAPV_EXPORT int oapve_param_default(oapve_param_t * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846380"></a>

## oapve_param_parse

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 828 · prototype

```
OAPV_EXPORT int oapve_param_parse(oapve_param_t * param,const char * name,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846381"></a>

## oapve_encode

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 829 · prototype

```
OAPV_EXPORT int oapve_encode(oapve_t eid,oapv_frms_t * ifrms,oapvm_t mid,oapv_bitb_t * bitb,oapve_stat_t * stat,oapv_frms_t * rfrms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846382"></a>

## oapvd_create

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 836 · prototype

```
OAPV_EXPORT oapvd_t oapvd_create(oapvd_cdesc_t * cdesc,int * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846383"></a>

## oapvd_delete

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 837 · prototype

```
OAPV_EXPORT void oapvd_delete(oapvd_t did)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846384"></a>

## oapvd_config

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 838 · prototype

```
OAPV_EXPORT int oapvd_config(oapvd_t did,int cfg,void * buf,int * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846385"></a>

## oapvd_decode

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 839 · prototype

```
OAPV_EXPORT int oapvd_decode(oapvd_t did,oapv_bitb_t * bitb,oapv_frms_t * ofrms,oapvm_t mid,oapvd_stat_t * stat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846386"></a>

## oapvd_decode_selective

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 840 · prototype

```
OAPV_EXPORT int oapvd_decode_selective(oapvd_t did,oapvd_istream_t * istream,oapv_selective_decode_t * sel_decode,oapvm_t mid,oapvd_stat_t * stat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846387"></a>

## oapvd_decode_selective_multi

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 841 · prototype

```
OAPV_EXPORT int oapvd_decode_selective_multi(oapvd_t did,oapvd_istream_t * istream,oapv_selective_decode_t * sel_decode,oapvm_t mid,oapvd_stat_t * stat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846388"></a>

## oapvd_decode_selective_multi_mips

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 842 · prototype

```
OAPV_EXPORT int oapvd_decode_selective_multi_mips(oapvd_t did,oapvd_istream_t * istream,oapv_multi_mip_decode_t * multi_mip_decode,oapvm_t mid,oapvd_stat_t * stat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846389"></a>

## oapvd_info

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 847 · prototype

```
OAPV_EXPORT int oapvd_info(void * au,int au_size,oapv_au_info_t * aui)
```

Комментарий исходника

```
***************************************************************************
interface for utility
***************************************************************************
```

<a id="sym-1846390"></a>

## oapve_family_bitrate

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 848 · prototype

```
OAPV_EXPORT int oapve_family_bitrate(int family,int w,int h,int fps_num,int fps_den,int * kbps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846391"></a>

## oapv_set_logging_callback

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 853 · prototype

```
OAPV_EXPORT void oapv_set_logging_callback(oapv_log_callback_t callback,void * userdata)
```

Комментарий исходника

```
***************************************************************************
openapv logging
***************************************************************************
```

<a id="sym-1846392"></a>

## oapv_set_logging_verbosity

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 854 · prototype

```
OAPV_EXPORT void oapv_set_logging_verbosity(int verbosity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846393"></a>

## oapv_set_memory_callbacks

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 859 · prototype

```
OAPV_EXPORT int oapv_set_memory_callbacks(const oapv_memory_callbacks_t * callbacks)
```

Комментарий исходника

```
***************************************************************************
openapv memory callbacks
***************************************************************************
```

<a id="sym-1846394"></a>

## oapv_set_cputrace_callbacks

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 864 · prototype

```
OAPV_EXPORT int oapv_set_cputrace_callbacks(const oapv_cputrace_callbacks_t * callbacks)
```

Комментарий исходника

```
***************************************************************************
cpu event tracing callbacks
***************************************************************************
```

<a id="sym-1846395"></a>

## oapv_version

Source/ThirdParty/OpenAPV/Deploy/include/oapv/oapv.h, строка 869 · prototype

```
OAPV_EXPORT const char * oapv_version(unsigned int * ver_num)
```

Комментарий исходника

```
***************************************************************************
openapv version
***************************************************************************
```

<a id="sym-1846396"></a>

## openblas_set_num_threads

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 41 · prototype

```
void openblas_set_num_threads(int num_threads)
```

Комментарий исходника

```
Set the number of threads on runtime.
```

<a id="sym-1846397"></a>

## goto_set_num_threads

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 42 · prototype

```
void goto_set_num_threads(int num_threads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846398"></a>

## openblas_set_num_threads_local

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 43 · prototype

```
int openblas_set_num_threads_local(int num_threads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846399"></a>

## openblas_get_num_threads

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 46 · prototype

```
int openblas_get_num_threads(void)
```

Комментарий исходника

```
Get the number of threads on runtime.
```

<a id="sym-1846400"></a>

## openblas_get_num_procs

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 49 · prototype

```
int openblas_get_num_procs(void)
```

Комментарий исходника

```
Get the number of physical processors (cores).
```

<a id="sym-1846401"></a>

## openblas_get_config

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 52 · prototype

```
char * openblas_get_config(void)
```

Комментарий исходника

```
Get the build configure on runtime.
```

<a id="sym-1846402"></a>

## openblas_get_corename

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 55 · prototype

```
char * openblas_get_corename(void)
```

Комментарий исходника

```
Get the CPU corename on runtime.
```

<a id="sym-1846403"></a>

## openblas_set_threads_callback_function

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 60 · prototype

```
void openblas_set_threads_callback_function(openblas_threads_callback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846404"></a>

## openblas_setaffinity

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 64 · prototype

```
int openblas_setaffinity(int thread_idx,size_t cpusetsize,cpu_set_t * cpu_set)
```

Комментарий исходника

```
Sets thread affinity for OpenBLAS threads. `thread_idx` is in [0, openblas_get_num_threads()-1].
```

<a id="sym-1846405"></a>

## openblas_getaffinity

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 66 · prototype

```
int openblas_getaffinity(int thread_idx,size_t cpusetsize,cpu_set_t * cpu_set)
```

Комментарий исходника

```
Queries thread affinity for OpenBLAS threads. `thread_idx` is in [0, openblas_get_num_threads()-1].
```

<a id="sym-1846406"></a>

## openblas_get_parallel

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 70 · prototype

```
int openblas_get_parallel(void)
```

Комментарий исходника

```
Get the parallelization type which is used by OpenBLAS
```

<a id="sym-1846407"></a>

## cblas_sdsdot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 97 · prototype

```
float cblas_sdsdot(OPENBLAS_CONST blasint n,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846408"></a>

## cblas_dsdot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 98 · prototype

```
double cblas_dsdot(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846409"></a>

## cblas_sdot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 99 · prototype

```
float cblas_sdot(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846410"></a>

## cblas_ddot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 100 · prototype

```
double cblas_ddot(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST double * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846411"></a>

## cblas_cdotu

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 102 · prototype

```
openblas_complex_float cblas_cdotu(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846412"></a>

## cblas_cdotc

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 103 · prototype

```
openblas_complex_float cblas_cdotc(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846413"></a>

## cblas_zdotu

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 104 · prototype

```
openblas_complex_double cblas_zdotu(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846414"></a>

## cblas_zdotc

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 105 · prototype

```
openblas_complex_double cblas_zdotc(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846415"></a>

## cblas_cdotu_sub

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 107 · prototype

```
void cblas_cdotu_sub(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * y,OPENBLAS_CONST blasint incy,void * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846416"></a>

## cblas_cdotc_sub

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 108 · prototype

```
void cblas_cdotc_sub(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * y,OPENBLAS_CONST blasint incy,void * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846417"></a>

## cblas_zdotu_sub

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 109 · prototype

```
void cblas_zdotu_sub(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * y,OPENBLAS_CONST blasint incy,void * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846418"></a>

## cblas_zdotc_sub

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 110 · prototype

```
void cblas_zdotc_sub(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * y,OPENBLAS_CONST blasint incy,void * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846419"></a>

## cblas_sasum

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 112 · prototype

```
float cblas_sasum(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846420"></a>

## cblas_dasum

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 113 · prototype

```
double cblas_dasum(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846421"></a>

## cblas_scasum

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 114 · prototype

```
float cblas_scasum(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846422"></a>

## cblas_dzasum

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 115 · prototype

```
double cblas_dzasum(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846423"></a>

## cblas_ssum

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 117 · prototype

```
float cblas_ssum(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846424"></a>

## cblas_dsum

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 118 · prototype

```
double cblas_dsum(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846425"></a>

## cblas_scsum

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 119 · prototype

```
float cblas_scsum(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846426"></a>

## cblas_dzsum

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 120 · prototype

```
double cblas_dzsum(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846427"></a>

## cblas_snrm2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 122 · prototype

```
float cblas_snrm2(OPENBLAS_CONST blasint N,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846428"></a>

## cblas_dnrm2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 123 · prototype

```
double cblas_dnrm2(OPENBLAS_CONST blasint N,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846429"></a>

## cblas_scnrm2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 124 · prototype

```
float cblas_scnrm2(OPENBLAS_CONST blasint N,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846430"></a>

## cblas_dznrm2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 125 · prototype

```
double cblas_dznrm2(OPENBLAS_CONST blasint N,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846431"></a>

## cblas_isamax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 127 · prototype

```
CBLAS_INDEX cblas_isamax(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846432"></a>

## cblas_idamax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 128 · prototype

```
CBLAS_INDEX cblas_idamax(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846433"></a>

## cblas_icamax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 129 · prototype

```
CBLAS_INDEX cblas_icamax(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846434"></a>

## cblas_izamax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 130 · prototype

```
CBLAS_INDEX cblas_izamax(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846435"></a>

## cblas_isamin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 132 · prototype

```
CBLAS_INDEX cblas_isamin(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846436"></a>

## cblas_idamin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 133 · prototype

```
CBLAS_INDEX cblas_idamin(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846437"></a>

## cblas_icamin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 134 · prototype

```
CBLAS_INDEX cblas_icamin(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846438"></a>

## cblas_izamin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 135 · prototype

```
CBLAS_INDEX cblas_izamin(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846439"></a>

## cblas_samax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 137 · prototype

```
float cblas_samax(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846440"></a>

## cblas_damax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 138 · prototype

```
double cblas_damax(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846441"></a>

## cblas_scamax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 139 · prototype

```
float cblas_scamax(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846442"></a>

## cblas_dzamax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 140 · prototype

```
double cblas_dzamax(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846443"></a>

## cblas_samin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 142 · prototype

```
float cblas_samin(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846444"></a>

## cblas_damin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 143 · prototype

```
double cblas_damin(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846445"></a>

## cblas_scamin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 144 · prototype

```
float cblas_scamin(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846446"></a>

## cblas_dzamin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 145 · prototype

```
double cblas_dzamin(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846447"></a>

## cblas_ismax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 147 · prototype

```
CBLAS_INDEX cblas_ismax(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846448"></a>

## cblas_idmax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 148 · prototype

```
CBLAS_INDEX cblas_idmax(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846449"></a>

## cblas_icmax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 149 · prototype

```
CBLAS_INDEX cblas_icmax(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846450"></a>

## cblas_izmax

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 150 · prototype

```
CBLAS_INDEX cblas_izmax(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846451"></a>

## cblas_ismin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 152 · prototype

```
CBLAS_INDEX cblas_ismin(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846452"></a>

## cblas_idmin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 153 · prototype

```
CBLAS_INDEX cblas_idmin(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846453"></a>

## cblas_icmin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 154 · prototype

```
CBLAS_INDEX cblas_icmin(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846454"></a>

## cblas_izmin

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 155 · prototype

```
CBLAS_INDEX cblas_izmin(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846455"></a>

## cblas_saxpy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 157 · prototype

```
void cblas_saxpy(OPENBLAS_CONST blasint n,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx,float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846456"></a>

## cblas_daxpy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 158 · prototype

```
void cblas_daxpy(OPENBLAS_CONST blasint n,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx,double * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846457"></a>

## cblas_caxpy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 159 · prototype

```
void cblas_caxpy(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846458"></a>

## cblas_zaxpy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 160 · prototype

```
void cblas_zaxpy(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846459"></a>

## cblas_caxpyc

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 162 · prototype

```
void cblas_caxpyc(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846460"></a>

## cblas_zaxpyc

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 163 · prototype

```
void cblas_zaxpyc(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846461"></a>

## cblas_scopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 165 · prototype

```
void cblas_scopy(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx,float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846462"></a>

## cblas_dcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 166 · prototype

```
void cblas_dcopy(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx,double * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846463"></a>

## cblas_ccopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 167 · prototype

```
void cblas_ccopy(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846464"></a>

## cblas_zcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 168 · prototype

```
void cblas_zcopy(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846465"></a>

## cblas_sswap

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 170 · prototype

```
void cblas_sswap(OPENBLAS_CONST blasint n,float * x,OPENBLAS_CONST blasint incx,float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846466"></a>

## cblas_dswap

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 171 · prototype

```
void cblas_dswap(OPENBLAS_CONST blasint n,double * x,OPENBLAS_CONST blasint incx,double * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846467"></a>

## cblas_cswap

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 172 · prototype

```
void cblas_cswap(OPENBLAS_CONST blasint n,void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846468"></a>

## cblas_zswap

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 173 · prototype

```
void cblas_zswap(OPENBLAS_CONST blasint n,void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846469"></a>

## cblas_srot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 175 · prototype

```
void cblas_srot(OPENBLAS_CONST blasint N,float * X,OPENBLAS_CONST blasint incX,float * Y,OPENBLAS_CONST blasint incY,OPENBLAS_CONST float c,OPENBLAS_CONST float s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846470"></a>

## cblas_drot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 176 · prototype

```
void cblas_drot(OPENBLAS_CONST blasint N,double * X,OPENBLAS_CONST blasint incX,double * Y,OPENBLAS_CONST blasint incY,OPENBLAS_CONST double c,OPENBLAS_CONST double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846471"></a>

## cblas_csrot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 177 · prototype

```
void cblas_csrot(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incY,OPENBLAS_CONST float c,OPENBLAS_CONST float s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846472"></a>

## cblas_zdrot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 178 · prototype

```
void cblas_zdrot(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,void * y,OPENBLAS_CONST blasint incY,OPENBLAS_CONST double c,OPENBLAS_CONST double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846473"></a>

## cblas_srotg

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 180 · prototype

```
void cblas_srotg(float * a,float * b,float * c,float * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846474"></a>

## cblas_drotg

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 181 · prototype

```
void cblas_drotg(double * a,double * b,double * c,double * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846475"></a>

## cblas_crotg

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 182 · prototype

```
void cblas_crotg(void * a,void * b,float * c,void * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846476"></a>

## cblas_zrotg

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 183 · prototype

```
void cblas_zrotg(void * a,void * b,double * c,void * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846477"></a>

## cblas_srotm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 186 · prototype

```
void cblas_srotm(OPENBLAS_CONST blasint N,float * X,OPENBLAS_CONST blasint incX,float * Y,OPENBLAS_CONST blasint incY,OPENBLAS_CONST float * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846478"></a>

## cblas_drotm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 187 · prototype

```
void cblas_drotm(OPENBLAS_CONST blasint N,double * X,OPENBLAS_CONST blasint incX,double * Y,OPENBLAS_CONST blasint incY,OPENBLAS_CONST double * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846479"></a>

## cblas_srotmg

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 189 · prototype

```
void cblas_srotmg(float * d1,float * d2,float * b1,OPENBLAS_CONST float b2,float * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846480"></a>

## cblas_drotmg

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 190 · prototype

```
void cblas_drotmg(double * d1,double * d2,double * b1,OPENBLAS_CONST double b2,double * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846481"></a>

## cblas_sscal

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 192 · prototype

```
void cblas_sscal(OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,float * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846482"></a>

## cblas_dscal

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 193 · prototype

```
void cblas_dscal(OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,double * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846483"></a>

## cblas_cscal

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 194 · prototype

```
void cblas_cscal(OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846484"></a>

## cblas_zscal

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 195 · prototype

```
void cblas_zscal(OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846485"></a>

## cblas_csscal

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 196 · prototype

```
void cblas_csscal(OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846486"></a>

## cblas_zdscal

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 197 · prototype

```
void cblas_zdscal(OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846487"></a>

## cblas_sgemv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 199 · prototype

```
void cblas_sgemv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE trans,OPENBLAS_CONST blasint m,OPENBLAS_CONST blasint n,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * a,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST float beta,float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846488"></a>

## cblas_dgemv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 201 · prototype

```
void cblas_dgemv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE trans,OPENBLAS_CONST blasint m,OPENBLAS_CONST blasint n,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * a,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST double beta,double * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846489"></a>

## cblas_cgemv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 203 · prototype

```
void cblas_cgemv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE trans,OPENBLAS_CONST blasint m,OPENBLAS_CONST blasint n,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * a,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * beta,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846490"></a>

## cblas_zgemv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 205 · prototype

```
void cblas_zgemv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE trans,OPENBLAS_CONST blasint m,OPENBLAS_CONST blasint n,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * a,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * beta,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846491"></a>

## cblas_sger

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 208 · prototype

```
void cblas_sger(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST float * Y,OPENBLAS_CONST blasint incY,float * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846492"></a>

## cblas_dger

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 209 · prototype

```
void cblas_dger(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST double * Y,OPENBLAS_CONST blasint incY,double * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846493"></a>

## cblas_cgeru

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 210 · prototype

```
void cblas_cgeru(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * Y,OPENBLAS_CONST blasint incY,void * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846494"></a>

## cblas_cgerc

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 211 · prototype

```
void cblas_cgerc(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * Y,OPENBLAS_CONST blasint incY,void * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846495"></a>

## cblas_zgeru

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 212 · prototype

```
void cblas_zgeru(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * Y,OPENBLAS_CONST blasint incY,void * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846496"></a>

## cblas_zgerc

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 213 · prototype

```
void cblas_zgerc(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * Y,OPENBLAS_CONST blasint incY,void * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846497"></a>

## cblas_strsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 215 · prototype

```
void cblas_strsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,float * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846498"></a>

## cblas_dtrsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 216 · prototype

```
void cblas_dtrsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,double * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846499"></a>

## cblas_ctrsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 217 · prototype

```
void cblas_ctrsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846500"></a>

## cblas_ztrsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 218 · prototype

```
void cblas_ztrsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846501"></a>

## cblas_strmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 220 · prototype

```
void cblas_strmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,float * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846502"></a>

## cblas_dtrmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 221 · prototype

```
void cblas_dtrmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,double * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846503"></a>

## cblas_ctrmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 222 · prototype

```
void cblas_ctrmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846504"></a>

## cblas_ztrmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 223 · prototype

```
void cblas_ztrmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846505"></a>

## cblas_ssyr

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 225 · prototype

```
void cblas_ssyr(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,float * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846506"></a>

## cblas_dsyr

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 226 · prototype

```
void cblas_dsyr(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,double * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846507"></a>

## cblas_cher

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 227 · prototype

```
void cblas_cher(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,void * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846508"></a>

## cblas_zher

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 228 · prototype

```
void cblas_zher(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,void * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846509"></a>

## cblas_ssyr2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 230 · prototype

```
void cblas_ssyr2(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST float * Y,OPENBLAS_CONST blasint incY,float * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846510"></a>

## cblas_dsyr2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 232 · prototype

```
void cblas_dsyr2(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST double * Y,OPENBLAS_CONST blasint incY,double * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846511"></a>

## cblas_cher2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 234 · prototype

```
void cblas_cher2(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * Y,OPENBLAS_CONST blasint incY,void * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846512"></a>

## cblas_zher2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 236 · prototype

```
void cblas_zher2(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * Y,OPENBLAS_CONST blasint incY,void * A,OPENBLAS_CONST blasint lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846513"></a>

## cblas_sgbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 239 · prototype

```
void cblas_sgbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint KL,OPENBLAS_CONST blasint KU,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST float beta,float * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846514"></a>

## cblas_dgbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 241 · prototype

```
void cblas_dgbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint KL,OPENBLAS_CONST blasint KU,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST double beta,double * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846515"></a>

## cblas_cgbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 243 · prototype

```
void cblas_cgbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint KL,OPENBLAS_CONST blasint KU,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * beta,void * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846516"></a>

## cblas_zgbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 245 · prototype

```
void cblas_zgbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint KL,OPENBLAS_CONST blasint KU,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * beta,void * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846517"></a>

## cblas_ssbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 248 · prototype

```
void cblas_ssbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST float beta,float * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846518"></a>

## cblas_dsbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 250 · prototype

```
void cblas_dsbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST double beta,double * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846519"></a>

## cblas_stbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 254 · prototype

```
void cblas_stbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,float * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846520"></a>

## cblas_dtbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 256 · prototype

```
void cblas_dtbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,double * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846521"></a>

## cblas_ctbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 258 · prototype

```
void cblas_ctbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846522"></a>

## cblas_ztbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 260 · prototype

```
void cblas_ztbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846523"></a>

## cblas_stbsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 263 · prototype

```
void cblas_stbsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,float * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846524"></a>

## cblas_dtbsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 265 · prototype

```
void cblas_dtbsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,double * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846525"></a>

## cblas_ctbsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 267 · prototype

```
void cblas_ctbsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846526"></a>

## cblas_ztbsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 269 · prototype

```
void cblas_ztbsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846527"></a>

## cblas_stpmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 272 · prototype

```
void cblas_stpmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST float * Ap,float * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846528"></a>

## cblas_dtpmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 274 · prototype

```
void cblas_dtpmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST double * Ap,double * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846529"></a>

## cblas_ctpmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 276 · prototype

```
void cblas_ctpmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * Ap,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846530"></a>

## cblas_ztpmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 278 · prototype

```
void cblas_ztpmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * Ap,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846531"></a>

## cblas_stpsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 281 · prototype

```
void cblas_stpsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST float * Ap,float * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846532"></a>

## cblas_dtpsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 283 · prototype

```
void cblas_dtpsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST double * Ap,double * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846533"></a>

## cblas_ctpsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 285 · prototype

```
void cblas_ctpsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * Ap,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846534"></a>

## cblas_ztpsv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 287 · prototype

```
void cblas_ztpsv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * Ap,void * X,OPENBLAS_CONST blasint incX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846535"></a>

## cblas_ssymv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 290 · prototype

```
void cblas_ssymv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST float beta,float * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846536"></a>

## cblas_dsymv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 292 · prototype

```
void cblas_dsymv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST double beta,double * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846537"></a>

## cblas_chemv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 294 · prototype

```
void cblas_chemv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * beta,void * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846538"></a>

## cblas_zhemv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 296 · prototype

```
void cblas_zhemv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * beta,void * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846539"></a>

## cblas_sspmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 300 · prototype

```
void cblas_sspmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * Ap,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST float beta,float * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846540"></a>

## cblas_dspmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 302 · prototype

```
void cblas_dspmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * Ap,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST double beta,double * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846541"></a>

## cblas_sspr

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 305 · prototype

```
void cblas_sspr(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,float * Ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846542"></a>

## cblas_dspr

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 306 · prototype

```
void cblas_dspr(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,double * Ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846543"></a>

## cblas_chpr

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 308 · prototype

```
void cblas_chpr(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,void * A)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846544"></a>

## cblas_zhpr

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 309 · prototype

```
void cblas_zhpr(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,void * A)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846545"></a>

## cblas_sspr2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 311 · prototype

```
void cblas_sspr2(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST float * Y,OPENBLAS_CONST blasint incY,float * A)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846546"></a>

## cblas_dspr2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 312 · prototype

```
void cblas_dspr2(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST double * Y,OPENBLAS_CONST blasint incY,double * A)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846547"></a>

## cblas_chpr2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 313 · prototype

```
void cblas_chpr2(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * Y,OPENBLAS_CONST blasint incY,void * Ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846548"></a>

## cblas_zhpr2

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 314 · prototype

```
void cblas_zhpr2(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * Y,OPENBLAS_CONST blasint incY,void * Ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846549"></a>

## cblas_chbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 316 · prototype

```
void cblas_chbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * beta,void * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846550"></a>

## cblas_zhbmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 318 · prototype

```
void cblas_zhbmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * beta,void * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846551"></a>

## cblas_chpmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 321 · prototype

```
void cblas_chpmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * Ap,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * beta,void * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846552"></a>

## cblas_zhpmv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 323 · prototype

```
void cblas_zhpmv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * Ap,OPENBLAS_CONST void * X,OPENBLAS_CONST blasint incX,OPENBLAS_CONST void * beta,void * Y,OPENBLAS_CONST blasint incY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846553"></a>

## cblas_sgemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 326 · prototype

```
void cblas_sgemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846554"></a>

## cblas_dgemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 328 · prototype

```
void cblas_dgemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST double beta,double * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846555"></a>

## cblas_cgemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 330 · prototype

```
void cblas_cgemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846556"></a>

## cblas_cgemm3m

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 332 · prototype

```
void cblas_cgemm3m(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846557"></a>

## cblas_zgemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 334 · prototype

```
void cblas_zgemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846558"></a>

## cblas_zgemm3m

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 336 · prototype

```
void cblas_zgemm3m(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846559"></a>

## cblas_sgemmt

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 339 · prototype

```
void cblas_sgemmt(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846560"></a>

## cblas_dgemmt

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 341 · prototype

```
void cblas_dgemmt(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint K,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST double beta,double * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846561"></a>

## cblas_cgemmt

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 343 · prototype

```
void cblas_cgemmt(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846562"></a>

## cblas_zgemmt

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 345 · prototype

```
void cblas_zgemmt(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846563"></a>

## cblas_ssymm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 348 · prototype

```
void cblas_ssymm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846564"></a>

## cblas_dsymm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 350 · prototype

```
void cblas_dsymm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST double beta,double * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846565"></a>

## cblas_csymm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 352 · prototype

```
void cblas_csymm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846566"></a>

## cblas_zsymm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 354 · prototype

```
void cblas_zsymm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846567"></a>

## cblas_ssyrk

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 357 · prototype

```
void cblas_ssyrk(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846568"></a>

## cblas_dsyrk

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 359 · prototype

```
void cblas_dsyrk(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double beta,double * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846569"></a>

## cblas_csyrk

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 361 · prototype

```
void cblas_csyrk(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846570"></a>

## cblas_zsyrk

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 363 · prototype

```
void cblas_zsyrk(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846571"></a>

## cblas_ssyr2k

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 366 · prototype

```
void cblas_ssyr2k(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846572"></a>

## cblas_dsyr2k

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 368 · prototype

```
void cblas_dsyr2k(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST double beta,double * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846573"></a>

## cblas_csyr2k

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 370 · prototype

```
void cblas_csyr2k(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846574"></a>

## cblas_zsyr2k

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 372 · prototype

```
void cblas_zsyr2k(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846575"></a>

## cblas_strmm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 375 · prototype

```
void cblas_strmm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,float * B,OPENBLAS_CONST blasint ldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846576"></a>

## cblas_dtrmm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 377 · prototype

```
void cblas_dtrmm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,double * B,OPENBLAS_CONST blasint ldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846577"></a>

## cblas_ctrmm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 379 · prototype

```
void cblas_ctrmm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * B,OPENBLAS_CONST blasint ldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846578"></a>

## cblas_ztrmm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 381 · prototype

```
void cblas_ztrmm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * B,OPENBLAS_CONST blasint ldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846579"></a>

## cblas_strsm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 384 · prototype

```
void cblas_strsm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,float * B,OPENBLAS_CONST blasint ldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846580"></a>

## cblas_dtrsm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 386 · prototype

```
void cblas_dtrsm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,double * B,OPENBLAS_CONST blasint ldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846581"></a>

## cblas_ctrsm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 388 · prototype

```
void cblas_ctrsm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * B,OPENBLAS_CONST blasint ldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846582"></a>

## cblas_ztrsm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 390 · prototype

```
void cblas_ztrsm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_DIAG Diag,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,void * B,OPENBLAS_CONST blasint ldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846583"></a>

## cblas_chemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 393 · prototype

```
void cblas_chemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846584"></a>

## cblas_zhemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 395 · prototype

```
void cblas_zhemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_SIDE Side,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846585"></a>

## cblas_cherk

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 398 · prototype

```
void cblas_cherk(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST float beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846586"></a>

## cblas_zherk

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 400 · prototype

```
void cblas_zherk(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST double alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST double beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846587"></a>

## cblas_cher2k

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 403 · prototype

```
void cblas_cher2k(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST float beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846588"></a>

## cblas_zher2k

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 405 · prototype

```
void cblas_zher2k(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_UPLO Uplo,OPENBLAS_CONST enum CBLAS_TRANSPOSE Trans,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST double beta,void * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846589"></a>

## cblas_xerbla

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 408 · prototype

```
void cblas_xerbla(blasint p,OPENBLAS_CONST char * rout,OPENBLAS_CONST char * form,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846590"></a>

## cblas_saxpby

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 412 · prototype

```
void cblas_saxpby(OPENBLAS_CONST blasint n,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST float beta,float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846591"></a>

## cblas_daxpby

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 414 · prototype

```
void cblas_daxpby(OPENBLAS_CONST blasint n,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST double beta,double * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846592"></a>

## cblas_caxpby

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 416 · prototype

```
void cblas_caxpby(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * beta,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846593"></a>

## cblas_zaxpby

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 418 · prototype

```
void cblas_zaxpby(OPENBLAS_CONST blasint n,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST void * beta,void * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846594"></a>

## cblas_somatcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 420 · prototype

```
void cblas_somatcopy(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST enum CBLAS_TRANSPOSE CTRANS,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST float calpha,OPENBLAS_CONST float * a,OPENBLAS_CONST blasint clda,float * b,OPENBLAS_CONST blasint cldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846595"></a>

## cblas_domatcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 422 · prototype

```
void cblas_domatcopy(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST enum CBLAS_TRANSPOSE CTRANS,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST double calpha,OPENBLAS_CONST double * a,OPENBLAS_CONST blasint clda,double * b,OPENBLAS_CONST blasint cldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846596"></a>

## cblas_comatcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 424 · prototype

```
void cblas_comatcopy(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST enum CBLAS_TRANSPOSE CTRANS,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST float * calpha,OPENBLAS_CONST float * a,OPENBLAS_CONST blasint clda,float * b,OPENBLAS_CONST blasint cldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846597"></a>

## cblas_zomatcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 426 · prototype

```
void cblas_zomatcopy(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST enum CBLAS_TRANSPOSE CTRANS,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST double * calpha,OPENBLAS_CONST double * a,OPENBLAS_CONST blasint clda,double * b,OPENBLAS_CONST blasint cldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846598"></a>

## cblas_simatcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 429 · prototype

```
void cblas_simatcopy(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST enum CBLAS_TRANSPOSE CTRANS,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST float calpha,float * a,OPENBLAS_CONST blasint clda,OPENBLAS_CONST blasint cldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846599"></a>

## cblas_dimatcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 431 · prototype

```
void cblas_dimatcopy(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST enum CBLAS_TRANSPOSE CTRANS,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST double calpha,double * a,OPENBLAS_CONST blasint clda,OPENBLAS_CONST blasint cldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846600"></a>

## cblas_cimatcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 433 · prototype

```
void cblas_cimatcopy(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST enum CBLAS_TRANSPOSE CTRANS,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST float * calpha,float * a,OPENBLAS_CONST blasint clda,OPENBLAS_CONST blasint cldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846601"></a>

## cblas_zimatcopy

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 435 · prototype

```
void cblas_zimatcopy(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST enum CBLAS_TRANSPOSE CTRANS,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST double * calpha,double * a,OPENBLAS_CONST blasint clda,OPENBLAS_CONST blasint cldb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846602"></a>

## cblas_sgeadd

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 438 · prototype

```
void cblas_sgeadd(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST float calpha,OPENBLAS_CONST float * a,OPENBLAS_CONST blasint clda,OPENBLAS_CONST float cbeta,float * c,OPENBLAS_CONST blasint cldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846603"></a>

## cblas_dgeadd

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 440 · prototype

```
void cblas_dgeadd(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST double calpha,OPENBLAS_CONST double * a,OPENBLAS_CONST blasint clda,OPENBLAS_CONST double cbeta,double * c,OPENBLAS_CONST blasint cldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846604"></a>

## cblas_cgeadd

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 442 · prototype

```
void cblas_cgeadd(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST float * calpha,OPENBLAS_CONST float * a,OPENBLAS_CONST blasint clda,OPENBLAS_CONST float * cbeta,float * c,OPENBLAS_CONST blasint cldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846605"></a>

## cblas_zgeadd

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 444 · prototype

```
void cblas_zgeadd(OPENBLAS_CONST enum CBLAS_ORDER CORDER,OPENBLAS_CONST blasint crows,OPENBLAS_CONST blasint ccols,OPENBLAS_CONST double * calpha,OPENBLAS_CONST double * a,OPENBLAS_CONST blasint clda,OPENBLAS_CONST double * cbeta,double * c,OPENBLAS_CONST blasint cldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846606"></a>

## cblas_sgemm_batch

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 447 · prototype

```
void cblas_sgemm_batch(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransA_array,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransB_array,OPENBLAS_CONST blasint * M_array,OPENBLAS_CONST blasint * N_array,OPENBLAS_CONST blasint * K_array,OPENBLAS_CONST float * alpha_array,OPENBLAS_CONST float ** A_array,OPENBLAS_CONST blasint * lda_array,OPENBLAS_CONST float ** B_array,OPENBLAS_CONST blasint * ldb_array,OPENBLAS_CONST float * beta_array,float ** C_array,OPENBLAS_CONST blasint * ldc_array,OPENBLAS_CONST blasint group_count,OPENBLAS_CONST blasint * group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846607"></a>

## cblas_dgemm_batch

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 450 · prototype

```
void cblas_dgemm_batch(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransA_array,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransB_array,OPENBLAS_CONST blasint * M_array,OPENBLAS_CONST blasint * N_array,OPENBLAS_CONST blasint * K_array,OPENBLAS_CONST double * alpha_array,OPENBLAS_CONST double ** A_array,OPENBLAS_CONST blasint * lda_array,OPENBLAS_CONST double ** B_array,OPENBLAS_CONST blasint * ldb_array,OPENBLAS_CONST double * beta_array,double ** C_array,OPENBLAS_CONST blasint * ldc_array,OPENBLAS_CONST blasint group_count,OPENBLAS_CONST blasint * group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846608"></a>

## cblas_cgemm_batch

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 453 · prototype

```
void cblas_cgemm_batch(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransA_array,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransB_array,OPENBLAS_CONST blasint * M_array,OPENBLAS_CONST blasint * N_array,OPENBLAS_CONST blasint * K_array,OPENBLAS_CONST void * alpha_array,OPENBLAS_CONST void ** A_array,OPENBLAS_CONST blasint * lda_array,OPENBLAS_CONST void ** B_array,OPENBLAS_CONST blasint * ldb_array,OPENBLAS_CONST void * beta_array,void ** C_array,OPENBLAS_CONST blasint * ldc_array,OPENBLAS_CONST blasint group_count,OPENBLAS_CONST blasint * group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846609"></a>

## cblas_zgemm_batch

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 456 · prototype

```
void cblas_zgemm_batch(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransA_array,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransB_array,OPENBLAS_CONST blasint * M_array,OPENBLAS_CONST blasint * N_array,OPENBLAS_CONST blasint * K_array,OPENBLAS_CONST void * alpha_array,OPENBLAS_CONST void ** A_array,OPENBLAS_CONST blasint * lda_array,OPENBLAS_CONST void ** B_array,OPENBLAS_CONST blasint * ldb_array,OPENBLAS_CONST void * beta_array,void ** C_array,OPENBLAS_CONST blasint * ldc_array,OPENBLAS_CONST blasint group_count,OPENBLAS_CONST blasint * group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846610"></a>

## cblas_sgemm_batch_strided

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 459 · prototype

```
void cblas_sgemm_batch_strided(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST float * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST blasint stridea,OPENBLAS_CONST float * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST blasint strideb,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc,OPENBLAS_CONST blasint stridec,OPENBLAS_CONST blasint group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846611"></a>

## cblas_dgemm_batch_strided

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 461 · prototype

```
void cblas_dgemm_batch_strided(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST double alpha,OPENBLAS_CONST double * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST blasint stridea,OPENBLAS_CONST double * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST blasint strideb,OPENBLAS_CONST double beta,double * C,OPENBLAS_CONST blasint ldc,OPENBLAS_CONST blasint stridec,OPENBLAS_CONST blasint group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846612"></a>

## cblas_cgemm_batch_strided

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 463 · prototype

```
void cblas_cgemm_batch_strided(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST blasint stridea,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST blasint strideb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc,OPENBLAS_CONST blasint stridec,OPENBLAS_CONST blasint group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846613"></a>

## cblas_zgemm_batch_strided

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 465 · prototype

```
void cblas_zgemm_batch_strided(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST void * alpha,OPENBLAS_CONST void * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST blasint stridea,OPENBLAS_CONST void * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST blasint strideb,OPENBLAS_CONST void * beta,void * C,OPENBLAS_CONST blasint ldc,OPENBLAS_CONST blasint stridec,OPENBLAS_CONST blasint group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846614"></a>

## cblas_sbstobf16

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 469 · prototype

```
void cblas_sbstobf16(OPENBLAS_CONST blasint n,OPENBLAS_CONST float * in,OPENBLAS_CONST blasint incin,bfloat16 * out,OPENBLAS_CONST blasint incout)
```

Комментарий исходника

```
convert float array to BFLOAT16 array by rounding
```

<a id="sym-1846615"></a>

## cblas_sbdtobf16

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 471 · prototype

```
void cblas_sbdtobf16(OPENBLAS_CONST blasint n,OPENBLAS_CONST double * in,OPENBLAS_CONST blasint incin,bfloat16 * out,OPENBLAS_CONST blasint incout)
```

Комментарий исходника

```
convert double array to BFLOAT16 array by rounding
```

<a id="sym-1846616"></a>

## cblas_sbf16tos

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 473 · prototype

```
void cblas_sbf16tos(OPENBLAS_CONST blasint n,OPENBLAS_CONST bfloat16 * in,OPENBLAS_CONST blasint incin,float * out,OPENBLAS_CONST blasint incout)
```

Комментарий исходника

```
convert BFLOAT16 array to float array
```

<a id="sym-1846617"></a>

## cblas_dbf16tod

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 475 · prototype

```
void cblas_dbf16tod(OPENBLAS_CONST blasint n,OPENBLAS_CONST bfloat16 * in,OPENBLAS_CONST blasint incin,double * out,OPENBLAS_CONST blasint incout)
```

Комментарий исходника

```
convert BFLOAT16 array to double array
```

<a id="sym-1846618"></a>

## cblas_bgemv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 476 · prototype

```
void cblas_bgemv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE trans,OPENBLAS_CONST blasint m,OPENBLAS_CONST blasint n,OPENBLAS_CONST bfloat16 alpha,OPENBLAS_CONST bfloat16 * a,OPENBLAS_CONST blasint lda,OPENBLAS_CONST bfloat16 * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST bfloat16 beta,bfloat16 * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846619"></a>

## cblas_sbdot

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 478 · prototype

```
float cblas_sbdot(OPENBLAS_CONST blasint n,OPENBLAS_CONST bfloat16 * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST bfloat16 * y,OPENBLAS_CONST blasint incy)
```

Комментарий исходника

```
dot production of BFLOAT16 input arrays, and output as float
```

<a id="sym-1846620"></a>

## cblas_sbgemv

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 479 · prototype

```
void cblas_sbgemv(OPENBLAS_CONST enum CBLAS_ORDER order,OPENBLAS_CONST enum CBLAS_TRANSPOSE trans,OPENBLAS_CONST blasint m,OPENBLAS_CONST blasint n,OPENBLAS_CONST float alpha,OPENBLAS_CONST bfloat16 * a,OPENBLAS_CONST blasint lda,OPENBLAS_CONST bfloat16 * x,OPENBLAS_CONST blasint incx,OPENBLAS_CONST float beta,float * y,OPENBLAS_CONST blasint incy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846621"></a>

## cblas_bgemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 481 · prototype

```
void cblas_bgemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST bfloat16 alpha,OPENBLAS_CONST bfloat16 * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST bfloat16 * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST bfloat16 beta,bfloat16 * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846622"></a>

## cblas_sbgemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 483 · prototype

```
void cblas_sbgemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST bfloat16 * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST bfloat16 * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846623"></a>

## cblas_sbgemm_batch

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 485 · prototype

```
void cblas_sbgemm_batch(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransA_array,OPENBLAS_CONST enum CBLAS_TRANSPOSE * TransB_array,OPENBLAS_CONST blasint * M_array,OPENBLAS_CONST blasint * N_array,OPENBLAS_CONST blasint * K_array,OPENBLAS_CONST float * alpha_array,OPENBLAS_CONST bfloat16 ** A_array,OPENBLAS_CONST blasint * lda_array,OPENBLAS_CONST bfloat16 ** B_array,OPENBLAS_CONST blasint * ldb_array,OPENBLAS_CONST float * beta_array,float ** C_array,OPENBLAS_CONST blasint * ldc_array,OPENBLAS_CONST blasint group_count,OPENBLAS_CONST blasint * group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846624"></a>

## cblas_sbgemm_batch_strided

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 488 · prototype

```
void cblas_sbgemm_batch_strided(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST bfloat16 * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST blasint stridea,OPENBLAS_CONST bfloat16 * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST blasint strideb,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc,OPENBLAS_CONST blasint stridec,OPENBLAS_CONST blasint group_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846625"></a>

## cblas_shgemm

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/cblas.h, строка 490 · prototype

```
void cblas_shgemm(OPENBLAS_CONST enum CBLAS_ORDER Order,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransA,OPENBLAS_CONST enum CBLAS_TRANSPOSE TransB,OPENBLAS_CONST blasint M,OPENBLAS_CONST blasint N,OPENBLAS_CONST blasint K,OPENBLAS_CONST float alpha,OPENBLAS_CONST hfloat16 * A,OPENBLAS_CONST blasint lda,OPENBLAS_CONST hfloat16 * B,OPENBLAS_CONST blasint ldb,OPENBLAS_CONST float beta,float * C,OPENBLAS_CONST blasint ldc)
```

Комментарий исходника

```
* FLOAT16 extensions **
```

<a id="sym-1846626"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 50 · prototype

```
int BLASFUNC(xerbla)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846627"></a>

## openblas_set_num_threads_

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 52 · prototype

```
void openblas_set_num_threads_(int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1846628"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 59 · prototype

```
FLOATRET BLASFUNC(sdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846629"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 60 · prototype

```
FLOATRET BLASFUNC(sdsdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846630"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 62 · prototype

```
double BLASFUNC(dsdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846631"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 63 · prototype

```
double BLASFUNC(ddot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846632"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 64 · prototype

```
xdouble BLASFUNC(qdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846633"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 66 · prototype

```
void BLASFUNC(bscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846634"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 67 · prototype

```
float BLASFUNC(sbdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846635"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 68 · prototype

```
void BLASFUNC(sbstobf16)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846636"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 69 · prototype

```
void BLASFUNC(sbdtobf16)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846637"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 70 · prototype

```
void BLASFUNC(sbf16tos)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846638"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 71 · prototype

```
void BLASFUNC(dbf16tod)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846639"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 86 · prototype

```
myccomplex_t BLASFUNC(cdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846640"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 87 · prototype

```
myccomplex_t BLASFUNC(cdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846641"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 88 · prototype

```
myzcomplex_t BLASFUNC(zdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846642"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 89 · prototype

```
myzcomplex_t BLASFUNC(zdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846643"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 90 · prototype

```
myxcomplex_t BLASFUNC(xdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846644"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 91 · prototype

```
myxcomplex_t BLASFUNC(xdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846645"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 94 · prototype

```
void BLASFUNC(cdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846646"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 95 · prototype

```
void BLASFUNC(cdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846647"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 96 · prototype

```
void BLASFUNC(zdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846648"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 97 · prototype

```
void BLASFUNC(zdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846649"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 98 · prototype

```
void BLASFUNC(xdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846650"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 99 · prototype

```
void BLASFUNC(xdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846651"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 101 · prototype

```
openblas_complex_float BLASFUNC(cdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846652"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 102 · prototype

```
openblas_complex_float BLASFUNC(cdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846653"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 103 · prototype

```
openblas_complex_double BLASFUNC(zdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846654"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 104 · prototype

```
openblas_complex_double BLASFUNC(zdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846655"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 105 · prototype

```
openblas_complex_xdouble BLASFUNC(xdotu)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846656"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 106 · prototype

```
openblas_complex_xdouble BLASFUNC(xdotc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846657"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 109 · prototype

```
void BLASFUNC(saxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846658"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 110 · prototype

```
void BLASFUNC(daxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846659"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 111 · prototype

```
void BLASFUNC(qaxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846660"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 112 · prototype

```
void BLASFUNC(caxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846661"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 113 · prototype

```
void BLASFUNC(zaxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846662"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 114 · prototype

```
void BLASFUNC(xaxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846663"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 115 · prototype

```
void BLASFUNC(caxpyc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846664"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 116 · prototype

```
void BLASFUNC(zaxpyc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846665"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 117 · prototype

```
void BLASFUNC(xaxpyc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846666"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 119 · prototype

```
void BLASFUNC(scopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846667"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 120 · prototype

```
void BLASFUNC(dcopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846668"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 121 · prototype

```
void BLASFUNC(qcopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846669"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 122 · prototype

```
void BLASFUNC(ccopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846670"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 123 · prototype

```
void BLASFUNC(zcopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846671"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 124 · prototype

```
void BLASFUNC(xcopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846672"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 126 · prototype

```
void BLASFUNC(sswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846673"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 127 · prototype

```
void BLASFUNC(dswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846674"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 128 · prototype

```
void BLASFUNC(qswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846675"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 129 · prototype

```
void BLASFUNC(cswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846676"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 130 · prototype

```
void BLASFUNC(zswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846677"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 131 · prototype

```
void BLASFUNC(xswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846678"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 133 · prototype

```
FLOATRET BLASFUNC(sasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846679"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 134 · prototype

```
FLOATRET BLASFUNC(scasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846680"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 135 · prototype

```
double BLASFUNC(dasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846681"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 136 · prototype

```
xdouble BLASFUNC(qasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846682"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 137 · prototype

```
double BLASFUNC(dzasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846683"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 138 · prototype

```
xdouble BLASFUNC(qxasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846684"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 140 · prototype

```
FLOATRET BLASFUNC(ssum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846685"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 141 · prototype

```
FLOATRET BLASFUNC(scsum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846686"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 142 · prototype

```
double BLASFUNC(dsum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846687"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 143 · prototype

```
xdouble BLASFUNC(qsum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846688"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 144 · prototype

```
double BLASFUNC(dzsum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846689"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 145 · prototype

```
xdouble BLASFUNC(qxsum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846690"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 147 · prototype

```
blasint BLASFUNC(isamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846691"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 148 · prototype

```
blasint BLASFUNC(idamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846692"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 149 · prototype

```
blasint BLASFUNC(iqamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846693"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 150 · prototype

```
blasint BLASFUNC(icamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846694"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 151 · prototype

```
blasint BLASFUNC(izamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846695"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 152 · prototype

```
blasint BLASFUNC(ixamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846696"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 154 · prototype

```
blasint BLASFUNC(ismax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846697"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 155 · prototype

```
blasint BLASFUNC(idmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846698"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 156 · prototype

```
blasint BLASFUNC(iqmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846699"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 157 · prototype

```
blasint BLASFUNC(icmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846700"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 158 · prototype

```
blasint BLASFUNC(izmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846701"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 159 · prototype

```
blasint BLASFUNC(ixmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846702"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 161 · prototype

```
blasint BLASFUNC(isamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846703"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 162 · prototype

```
blasint BLASFUNC(idamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846704"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 163 · prototype

```
blasint BLASFUNC(iqamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846705"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 164 · prototype

```
blasint BLASFUNC(icamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846706"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 165 · prototype

```
blasint BLASFUNC(izamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846707"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 166 · prototype

```
blasint BLASFUNC(ixamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846708"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 168 · prototype

```
blasint BLASFUNC(ismin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846709"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 169 · prototype

```
blasint BLASFUNC(idmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846710"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 170 · prototype

```
blasint BLASFUNC(iqmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846711"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 171 · prototype

```
blasint BLASFUNC(icmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846712"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 172 · prototype

```
blasint BLASFUNC(izmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846713"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 173 · prototype

```
blasint BLASFUNC(ixmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846714"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 175 · prototype

```
FLOATRET BLASFUNC(samax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846715"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 176 · prototype

```
double BLASFUNC(damax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846716"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 177 · prototype

```
xdouble BLASFUNC(qamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846717"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 178 · prototype

```
FLOATRET BLASFUNC(scamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846718"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 179 · prototype

```
double BLASFUNC(dzamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846719"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 180 · prototype

```
xdouble BLASFUNC(qxamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846720"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 182 · prototype

```
FLOATRET BLASFUNC(samin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846721"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 183 · prototype

```
double BLASFUNC(damin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846722"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 184 · prototype

```
xdouble BLASFUNC(qamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846723"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 185 · prototype

```
FLOATRET BLASFUNC(scamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846724"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 186 · prototype

```
double BLASFUNC(dzamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846725"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 187 · prototype

```
xdouble BLASFUNC(qxamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846726"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 189 · prototype

```
FLOATRET BLASFUNC(smax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846727"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 190 · prototype

```
double BLASFUNC(dmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846728"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 191 · prototype

```
xdouble BLASFUNC(qmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846729"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 192 · prototype

```
FLOATRET BLASFUNC(scmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846730"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 193 · prototype

```
double BLASFUNC(dzmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846731"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 194 · prototype

```
xdouble BLASFUNC(qxmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846732"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 196 · prototype

```
FLOATRET BLASFUNC(smin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846733"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 197 · prototype

```
double BLASFUNC(dmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846734"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 198 · prototype

```
xdouble BLASFUNC(qmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846735"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 199 · prototype

```
FLOATRET BLASFUNC(scmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846736"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 200 · prototype

```
double BLASFUNC(dzmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846737"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 201 · prototype

```
xdouble BLASFUNC(qxmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846738"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 203 · prototype

```
void BLASFUNC(sscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846739"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 204 · prototype

```
void BLASFUNC(dscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846740"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 205 · prototype

```
void BLASFUNC(qscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846741"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 206 · prototype

```
void BLASFUNC(cscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846742"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 207 · prototype

```
void BLASFUNC(zscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846743"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 208 · prototype

```
void BLASFUNC(xscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846744"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 209 · prototype

```
void BLASFUNC(csscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846745"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 210 · prototype

```
void BLASFUNC(zdscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846746"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 211 · prototype

```
void BLASFUNC(xqscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846747"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 213 · prototype

```
FLOATRET BLASFUNC(snrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846748"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 214 · prototype

```
FLOATRET BLASFUNC(scnrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846749"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 216 · prototype

```
double BLASFUNC(dnrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846750"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 217 · prototype

```
xdouble BLASFUNC(qnrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846751"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 218 · prototype

```
double BLASFUNC(dznrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846752"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 219 · prototype

```
xdouble BLASFUNC(qxnrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846753"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 221 · prototype

```
void BLASFUNC(srot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846754"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 222 · prototype

```
void BLASFUNC(drot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846755"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 223 · prototype

```
void BLASFUNC(qrot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846756"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 224 · prototype

```
void BLASFUNC(csrot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846757"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 225 · prototype

```
void BLASFUNC(zdrot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846758"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 226 · prototype

```
void BLASFUNC(xqrot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846759"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 228 · prototype

```
void BLASFUNC(srotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846760"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 229 · prototype

```
void BLASFUNC(drotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846761"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 230 · prototype

```
void BLASFUNC(qrotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846762"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 231 · prototype

```
void BLASFUNC(crotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846763"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 232 · prototype

```
void BLASFUNC(zrotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846764"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 233 · prototype

```
void BLASFUNC(xrotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846765"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 235 · prototype

```
void BLASFUNC(srotmg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846766"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 236 · prototype

```
void BLASFUNC(drotmg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846767"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 238 · prototype

```
void BLASFUNC(srotm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846768"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 239 · prototype

```
void BLASFUNC(drotm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846769"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 240 · prototype

```
void BLASFUNC(qrotm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846770"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 244 · prototype

```
void BLASFUNC(sger)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846771"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 246 · prototype

```
void BLASFUNC(dger)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846772"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 248 · prototype

```
void BLASFUNC(qger)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846773"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 250 · prototype

```
void BLASFUNC(cgeru)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846774"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 252 · prototype

```
void BLASFUNC(cgerc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846775"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 254 · prototype

```
void BLASFUNC(zgeru)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846776"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 256 · prototype

```
void BLASFUNC(zgerc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846777"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 258 · prototype

```
void BLASFUNC(xgeru)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846778"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 260 · prototype

```
void BLASFUNC(xgerc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846779"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 263 · prototype

```
void BLASFUNC(bgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846780"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 265 · prototype

```
void BLASFUNC(sbgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846781"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 267 · prototype

```
void BLASFUNC(shgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846782"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 269 · prototype

```
void BLASFUNC(sgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846783"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 271 · prototype

```
void BLASFUNC(dgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846784"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 273 · prototype

```
void BLASFUNC(qgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846785"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 275 · prototype

```
void BLASFUNC(cgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846786"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 277 · prototype

```
void BLASFUNC(zgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846787"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 279 · prototype

```
void BLASFUNC(xgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846788"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 282 · prototype

```
void BLASFUNC(strsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846789"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 284 · prototype

```
void BLASFUNC(dtrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846790"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 286 · prototype

```
void BLASFUNC(qtrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846791"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 288 · prototype

```
void BLASFUNC(ctrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846792"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 290 · prototype

```
void BLASFUNC(ztrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846793"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 292 · prototype

```
void BLASFUNC(xtrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846794"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 295 · prototype

```
void BLASFUNC(strmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846795"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 297 · prototype

```
void BLASFUNC(dtrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846796"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 299 · prototype

```
void BLASFUNC(qtrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846797"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 301 · prototype

```
void BLASFUNC(ctrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846798"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 303 · prototype

```
void BLASFUNC(ztrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846799"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 305 · prototype

```
void BLASFUNC(xtrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846800"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 308 · prototype

```
void BLASFUNC(stpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846801"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 309 · prototype

```
void BLASFUNC(dtpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846802"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 310 · prototype

```
void BLASFUNC(qtpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846803"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 311 · prototype

```
void BLASFUNC(ctpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846804"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 312 · prototype

```
void BLASFUNC(ztpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846805"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 313 · prototype

```
void BLASFUNC(xtpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846806"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 315 · prototype

```
void BLASFUNC(stpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846807"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 316 · prototype

```
void BLASFUNC(dtpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846808"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 317 · prototype

```
void BLASFUNC(qtpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846809"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 318 · prototype

```
void BLASFUNC(ctpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846810"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 319 · prototype

```
void BLASFUNC(ztpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846811"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 320 · prototype

```
void BLASFUNC(xtpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846812"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 322 · prototype

```
void BLASFUNC(stbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846813"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 323 · prototype

```
void BLASFUNC(dtbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846814"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 324 · prototype

```
void BLASFUNC(qtbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846815"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 325 · prototype

```
void BLASFUNC(ctbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846816"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 326 · prototype

```
void BLASFUNC(ztbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846817"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 327 · prototype

```
void BLASFUNC(xtbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846818"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 329 · prototype

```
void BLASFUNC(stbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846819"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 330 · prototype

```
void BLASFUNC(dtbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846820"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 331 · prototype

```
void BLASFUNC(qtbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846821"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 332 · prototype

```
void BLASFUNC(ctbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846822"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 333 · prototype

```
void BLASFUNC(ztbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846823"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 334 · prototype

```
void BLASFUNC(xtbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846824"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 336 · prototype

```
void BLASFUNC(ssymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846825"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 338 · prototype

```
void BLASFUNC(dsymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846826"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 340 · prototype

```
void BLASFUNC(qsymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846827"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 342 · prototype

```
void BLASFUNC(csymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846828"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 344 · prototype

```
void BLASFUNC(zsymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846829"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 346 · prototype

```
void BLASFUNC(xsymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846830"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 349 · prototype

```
void BLASFUNC(sspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846831"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 351 · prototype

```
void BLASFUNC(dspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846832"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 353 · prototype

```
void BLASFUNC(qspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846833"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 355 · prototype

```
void BLASFUNC(cspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846834"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 357 · prototype

```
void BLASFUNC(zspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846835"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 359 · prototype

```
void BLASFUNC(xspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846836"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 362 · prototype

```
void BLASFUNC(ssyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846837"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 364 · prototype

```
void BLASFUNC(dsyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846838"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 366 · prototype

```
void BLASFUNC(qsyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846839"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 368 · prototype

```
void BLASFUNC(csyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846840"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 370 · prototype

```
void BLASFUNC(zsyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846841"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 372 · prototype

```
void BLASFUNC(xsyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846842"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 375 · prototype

```
void BLASFUNC(ssyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846843"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 377 · prototype

```
void BLASFUNC(dsyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846844"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 379 · prototype

```
void BLASFUNC(qsyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846845"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 381 · prototype

```
void BLASFUNC(csyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846846"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 383 · prototype

```
void BLASFUNC(zsyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846847"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 385 · prototype

```
void BLASFUNC(xsyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846848"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 388 · prototype

```
void BLASFUNC(sspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846849"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 390 · prototype

```
void BLASFUNC(dspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846850"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 392 · prototype

```
void BLASFUNC(qspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846851"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 394 · prototype

```
void BLASFUNC(cspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846852"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 396 · prototype

```
void BLASFUNC(zspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846853"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 398 · prototype

```
void BLASFUNC(xspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846854"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 401 · prototype

```
void BLASFUNC(sspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846855"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 403 · prototype

```
void BLASFUNC(dspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846856"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 405 · prototype

```
void BLASFUNC(qspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846857"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 407 · prototype

```
void BLASFUNC(cspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846858"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 409 · prototype

```
void BLASFUNC(zspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846859"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 411 · prototype

```
void BLASFUNC(xspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846860"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 414 · prototype

```
void BLASFUNC(cher)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846861"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 416 · prototype

```
void BLASFUNC(zher)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846862"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 418 · prototype

```
void BLASFUNC(xher)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846863"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 421 · prototype

```
void BLASFUNC(chpr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846864"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 422 · prototype

```
void BLASFUNC(zhpr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846865"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 423 · prototype

```
void BLASFUNC(xhpr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846866"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 425 · prototype

```
void BLASFUNC(cher2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846867"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 427 · prototype

```
void BLASFUNC(zher2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846868"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 429 · prototype

```
void BLASFUNC(xher2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846869"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 432 · prototype

```
void BLASFUNC(chpr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846870"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 434 · prototype

```
void BLASFUNC(zhpr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846871"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 436 · prototype

```
void BLASFUNC(xhpr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846872"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 439 · prototype

```
void BLASFUNC(chemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846873"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 441 · prototype

```
void BLASFUNC(zhemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846874"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 443 · prototype

```
void BLASFUNC(xhemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846875"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 446 · prototype

```
void BLASFUNC(chpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846876"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 448 · prototype

```
void BLASFUNC(zhpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846877"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 450 · prototype

```
void BLASFUNC(xhpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846878"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 453 · prototype

```
int BLASFUNC(snorm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846879"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 454 · prototype

```
int BLASFUNC(dnorm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846880"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 455 · prototype

```
int BLASFUNC(cnorm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846881"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 456 · prototype

```
int BLASFUNC(znorm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846882"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 458 · prototype

```
void BLASFUNC(sgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846883"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 460 · prototype

```
void BLASFUNC(dgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846884"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 462 · prototype

```
void BLASFUNC(qgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846885"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 464 · prototype

```
void BLASFUNC(cgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846886"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 466 · prototype

```
void BLASFUNC(zgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846887"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 468 · prototype

```
void BLASFUNC(xgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846888"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 471 · prototype

```
void BLASFUNC(ssbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846889"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 473 · prototype

```
void BLASFUNC(dsbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846890"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 475 · prototype

```
void BLASFUNC(qsbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846891"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 477 · prototype

```
void BLASFUNC(csbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846892"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 479 · prototype

```
void BLASFUNC(zsbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846893"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 481 · prototype

```
void BLASFUNC(xsbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846894"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 484 · prototype

```
void BLASFUNC(chbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846895"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 486 · prototype

```
void BLASFUNC(zhbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846896"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 488 · prototype

```
void BLASFUNC(xhbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846897"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 493 · prototype

```
void BLASFUNC(shgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846898"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 495 · prototype

```
void BLASFUNC(bgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846899"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 497 · prototype

```
void BLASFUNC(sbgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846900"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 499 · prototype

```
void BLASFUNC(sgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846901"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 501 · prototype

```
void BLASFUNC(dgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846902"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 503 · prototype

```
void BLASFUNC(qgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846903"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 505 · prototype

```
void BLASFUNC(cgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846904"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 507 · prototype

```
void BLASFUNC(zgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846905"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 509 · prototype

```
void BLASFUNC(xgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846906"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 512 · prototype

```
void BLASFUNC(cgemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846907"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 514 · prototype

```
void BLASFUNC(zgemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846908"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 516 · prototype

```
void BLASFUNC(xgemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846909"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 519 · prototype

```
void BLASFUNC(sgemmt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846910"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 521 · prototype

```
void BLASFUNC(dgemmt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846911"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 523 · prototype

```
void BLASFUNC(cgemmt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846912"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 525 · prototype

```
void BLASFUNC(zgemmt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846913"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 528 · prototype

```
int BLASFUNC(sge2mm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846914"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 531 · prototype

```
int BLASFUNC(dge2mm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846915"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 534 · prototype

```
int BLASFUNC(cge2mm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846916"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 537 · prototype

```
int BLASFUNC(zge2mm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846917"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 541 · prototype

```
void BLASFUNC(strsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846918"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 543 · prototype

```
void BLASFUNC(dtrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846919"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 545 · prototype

```
void BLASFUNC(qtrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846920"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 547 · prototype

```
void BLASFUNC(ctrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846921"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 549 · prototype

```
void BLASFUNC(ztrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846922"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 551 · prototype

```
void BLASFUNC(xtrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846923"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 554 · prototype

```
void BLASFUNC(strmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846924"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 556 · prototype

```
void BLASFUNC(dtrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846925"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 558 · prototype

```
void BLASFUNC(qtrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846926"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 560 · prototype

```
void BLASFUNC(ctrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846927"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 562 · prototype

```
void BLASFUNC(ztrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846928"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 564 · prototype

```
void BLASFUNC(xtrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846929"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 567 · prototype

```
void BLASFUNC(ssymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846930"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 569 · prototype

```
void BLASFUNC(dsymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846931"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 571 · prototype

```
void BLASFUNC(qsymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846932"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 573 · prototype

```
void BLASFUNC(csymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846933"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 575 · prototype

```
void BLASFUNC(zsymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846934"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 577 · prototype

```
void BLASFUNC(xsymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846935"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 580 · prototype

```
void BLASFUNC(csymm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846936"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 582 · prototype

```
void BLASFUNC(zsymm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846937"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 584 · prototype

```
void BLASFUNC(xsymm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846938"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 587 · prototype

```
void BLASFUNC(ssyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846939"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 589 · prototype

```
void BLASFUNC(dsyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846940"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 591 · prototype

```
void BLASFUNC(qsyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846941"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 593 · prototype

```
void BLASFUNC(csyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846942"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 595 · prototype

```
void BLASFUNC(zsyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846943"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 597 · prototype

```
void BLASFUNC(xsyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846944"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 600 · prototype

```
void BLASFUNC(ssyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846945"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 602 · prototype

```
void BLASFUNC(dsyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846946"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 604 · prototype

```
void BLASFUNC(qsyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846947"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 606 · prototype

```
void BLASFUNC(csyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846948"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 608 · prototype

```
void BLASFUNC(zsyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846949"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 610 · prototype

```
void BLASFUNC(xsyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846950"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 613 · prototype

```
void BLASFUNC(chemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846951"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 615 · prototype

```
void BLASFUNC(zhemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846952"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 617 · prototype

```
void BLASFUNC(xhemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846953"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 620 · prototype

```
void BLASFUNC(chemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846954"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 622 · prototype

```
void BLASFUNC(zhemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846955"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 624 · prototype

```
void BLASFUNC(xhemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846956"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 627 · prototype

```
void BLASFUNC(cherk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846957"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 629 · prototype

```
void BLASFUNC(zherk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846958"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 631 · prototype

```
void BLASFUNC(xherk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846959"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 634 · prototype

```
void BLASFUNC(cher2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846960"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 636 · prototype

```
void BLASFUNC(zher2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846961"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 638 · prototype

```
void BLASFUNC(xher2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846962"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 641 · prototype

```
int BLASFUNC(cher2m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846963"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 643 · prototype

```
int BLASFUNC(zher2m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846964"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 645 · prototype

```
int BLASFUNC(xher2m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846965"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 648 · prototype

```
int BLASFUNC(sgemt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846966"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 650 · prototype

```
int BLASFUNC(dgemt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846967"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 652 · prototype

```
int BLASFUNC(cgemt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846968"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 654 · prototype

```
int BLASFUNC(zgemt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846969"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 657 · prototype

```
int BLASFUNC(sgema)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846970"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 659 · prototype

```
int BLASFUNC(dgema)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846971"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 661 · prototype

```
int BLASFUNC(cgema)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846972"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 663 · prototype

```
int BLASFUNC(zgema)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846973"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 666 · prototype

```
int BLASFUNC(sgems)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846974"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 668 · prototype

```
int BLASFUNC(dgems)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846975"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 670 · prototype

```
int BLASFUNC(cgems)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846976"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 672 · prototype

```
int BLASFUNC(zgems)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846977"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 675 · prototype

```
int BLASFUNC(sgemc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846978"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 677 · prototype

```
int BLASFUNC(dgemc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846979"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 679 · prototype

```
int BLASFUNC(qgemc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846980"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 681 · prototype

```
int BLASFUNC(cgemc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846981"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 683 · prototype

```
int BLASFUNC(zgemc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846982"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 685 · prototype

```
int BLASFUNC(xgemc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846983"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 690 · prototype

```
int BLASFUNC(sgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846984"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 691 · prototype

```
int BLASFUNC(dgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846985"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 692 · prototype

```
int BLASFUNC(qgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846986"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 693 · prototype

```
int BLASFUNC(cgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846987"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 694 · prototype

```
int BLASFUNC(zgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846988"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 695 · prototype

```
int BLASFUNC(xgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846989"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 697 · prototype

```
int BLASFUNC(sgetrf)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846990"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 698 · prototype

```
int BLASFUNC(dgetrf)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846991"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 699 · prototype

```
int BLASFUNC(qgetrf)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846992"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 700 · prototype

```
int BLASFUNC(cgetrf)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846993"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 701 · prototype

```
int BLASFUNC(zgetrf)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846994"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 702 · prototype

```
int BLASFUNC(xgetrf)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846995"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 704 · prototype

```
int BLASFUNC(slaswp)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846996"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 705 · prototype

```
int BLASFUNC(dlaswp)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846997"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 706 · prototype

```
int BLASFUNC(qlaswp)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846998"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 707 · prototype

```
int BLASFUNC(claswp)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1846999"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 708 · prototype

```
int BLASFUNC(zlaswp)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1847000"></a>

## BLASFUNC

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/f77blas.h, строка 709 · prototype

```
int BLASFUNC(xlaswp)
```

[Одноимённые определения макроса](macros.md#macro-45)

