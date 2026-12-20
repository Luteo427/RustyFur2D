# Записи 1604001–1605000

[По модулям](README.md) · [Предыдущий том](symbols-1604.md) · [Следующий том](symbols-1606.md)

<a id="sym-1604001"></a>

## FD3D11DynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 393 · prototype

```
FTextureRHIRef FD3D11DynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * Resource)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604235)

<a id="sym-1604002"></a>

## FD3D11DynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 394 · prototype

```
FTextureRHIRef FD3D11DynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding &,ID3D11Texture2D * Resource)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604236)

<a id="sym-1604003"></a>

## FD3D11DynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 395 · prototype

```
FTextureRHIRef FD3D11DynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * Resource)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604237)

<a id="sym-1604004"></a>

## FD3D11DynamicRHI::RHIGetResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 396 · prototype

```
ID3D11Buffer * FD3D11DynamicRHI::RHIGetResource(FRHIBuffer * InBuffer) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603844)

<a id="sym-1604005"></a>

## FD3D11DynamicRHI::RHIGetResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 397 · prototype

```
ID3D11Resource * FD3D11DynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603845)

<a id="sym-1604006"></a>

## FD3D11DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 398 · prototype

```
int64 FD3D11DynamicRHI::RHIGetResourceMemorySize(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603846)

<a id="sym-1604007"></a>

## FD3D11DynamicRHI::RHIGetRenderTargetView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 399 · prototype

```
ID3D11RenderTargetView * FD3D11DynamicRHI::RHIGetRenderTargetView(FRHITexture * InTexture,int32 InMipIndex=0,int32 InArraySliceIndex=-1) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603847)

<a id="sym-1604008"></a>

## FD3D11DynamicRHI::RHIGetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 400 · prototype

```
ID3D11ShaderResourceView * FD3D11DynamicRHI::RHIGetShaderResourceView(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603848)

<a id="sym-1604009"></a>

## FD3D11DynamicRHI::RHIVerifyResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 401 · prototype

```
void FD3D11DynamicRHI::RHIVerifyResult(ID3D11Device * Device,HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603849)

<a id="sym-1604010"></a>

## FD3D11DynamicRHI::RHIGetDisplaysInformation

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 403 · prototype

```
void FD3D11DynamicRHI::RHIGetDisplaysInformation(FDisplayInformationArray & OutDisplayInformation)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604394)

<a id="sym-1604011"></a>

## FD3D11DynamicRHI::GetDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 406 · function

```
ID3D11Device * FD3D11DynamicRHI::GetDevice() const
```

AST · строки 406–409

```
408 Возвращает Direct3DDevice
```

<a id="sym-1604012"></a>

## FD3D11DynamicRHI::GetDeviceContext

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 410 · function

```
FD3D11DeviceContext * FD3D11DynamicRHI::GetDeviceContext() const
```

AST · строки 410–413

```
412 Возвращает Direct3DDeviceIMContext
```

<a id="sym-1604013"></a>

## FD3D11DynamicRHI::GetFactory

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 415 · function

```
IDXGIFactory1 * FD3D11DynamicRHI::GetFactory() const
```

AST · строки 415–418

```
417 Возвращает DXGIFactory1
```

<a id="sym-1604014"></a>

## FD3D11DynamicRHI::AddLockedData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 420 · function

```
void FD3D11DynamicRHI::AddLockedData(const FD3D11LockedKey & Key,const FD3D11LockedData & LockedData)
```

AST · строки 420–424

```
422 Объявляет — FScopeLock Lock(&LockTrackerCS);
423 Вызывает LockTracker.Add(Key, LockedData)
```

<a id="sym-1604015"></a>

## FD3D11DynamicRHI::RemoveLockedData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 426 · function

```
bool FD3D11DynamicRHI::RemoveLockedData(const FD3D11LockedKey & Key,FD3D11LockedData & OutLockedData)
```

AST · строки 426–430

```
428 Объявляет — FScopeLock Lock(&LockTrackerCS);
429 Возвращает LockTracker.RemoveAndCopyValue(Key, OutLockedData)
```

<a id="sym-1604016"></a>

## FD3D11DynamicRHI::IsQuadBufferStereoEnabled

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 432 · prototype

```
bool FD3D11DynamicRHI::IsQuadBufferStereoEnabled()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604375)

<a id="sym-1604017"></a>

## FD3D11DynamicRHI::DisableQuadBufferStereo

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 433 · prototype

```
void FD3D11DynamicRHI::DisableQuadBufferStereo()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604376)

<a id="sym-1604018"></a>

## FD3D11DynamicRHI::BeginRecursiveCommand

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 435 · function

```
void FD3D11DynamicRHI::BeginRecursiveCommand()
```

AST · строки 435–438

```
436 Пустое тело функции.
```

<a id="sym-1604019"></a>

## FD3D11DynamicRHI::InitializeDeviceAgnosticVendorAPI

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 442 · prototype

```
void FD3D11DynamicRHI::InitializeDeviceAgnosticVendorAPI()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604380)

<a id="sym-1604020"></a>

## FD3D11DynamicRHI::EnableDepthBoundsTest

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 445 · prototype

```
void FD3D11DynamicRHI::EnableDepthBoundsTest(bool bEnable,float MinDepth,float MaxDepth)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603731)

<a id="sym-1604021"></a>

## FD3D11DynamicRHI::ClearUAV

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 447 · prototype

```
void FD3D11DynamicRHI::ClearUAV(TRHICommandList_RecursiveHazardous<FD3D11DynamicRHI> & RHICmdList,FD3D11UnorderedAccessView * UAV,const void * ClearValues,bool bFloat)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604253)

<a id="sym-1604022"></a>

## FD3D11DynamicRHI::RHIClearMRTImpl

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 455 · prototype

```
void FD3D11DynamicRHI::RHIClearMRTImpl(const bool * bClearColorArray,int32 NumClearColors,const FLinearColor * ColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603729)

<a id="sym-1604023"></a>

## FD3D11DynamicRHI::ClearShaderResourceViews

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 458 · prototype

```
void FD3D11DynamicRHI::ClearShaderResourceViews(FD3D11ViewableResource * Resource)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603826)

<a id="sym-1604024"></a>

## FD3D11DynamicRHI::ClearAllShaderResourcesForFrequency

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 461 · prototype

```
void FD3D11DynamicRHI::ClearAllShaderResourcesForFrequency()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603828)

<a id="sym-1604025"></a>

## FD3D11DynamicRHI::InternalSetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 464 · prototype

```
void FD3D11DynamicRHI::InternalSetShaderResourceView(FD3D11ViewableResource * Resource,ID3D11ShaderResourceView * SRV,int32 ResourceIndex)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603819)

<a id="sym-1604026"></a>

## FD3D11DynamicRHI::TrackResourceBoundAsVB

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 466 · prototype

```
void FD3D11DynamicRHI::TrackResourceBoundAsVB(FD3D11ViewableResource * Resource,int32 StreamIndex)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603824)

<a id="sym-1604027"></a>

## FD3D11DynamicRHI::TrackResourceBoundAsIB

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 467 · prototype

```
void FD3D11DynamicRHI::TrackResourceBoundAsIB(FD3D11ViewableResource * Resource)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603825)

<a id="sym-1604028"></a>

## FD3D11DynamicRHI::SetCurrentComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 469 · function

```
void FD3D11DynamicRHI::SetCurrentComputeShader(FRHIComputeShader * ComputeShader)
```

Выполняет присваивание CurrentComputeShader из ComputeShader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 469–472

```
471 Записывает в CurrentComputeShader значение ComputeShader
```

<a id="sym-1604029"></a>

## FD3D11DynamicRHI::GetCurrentComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 474 · function

```
const FComputeShaderRHIRef & FD3D11DynamicRHI::GetCurrentComputeShader() const
```

Границы Ctags · строки 474–477

```
476 Возвращает CurrentComputeShader
```

<a id="sym-1604030"></a>

## FD3D11DynamicRHI::SetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 482 · function

```
void FD3D11DynamicRHI::SetShaderResourceView(FD3D11ViewableResource * Resource,ID3D11ShaderResourceView * SRV,int32 ResourceIndex)
```

AST · строки 482–485

```
484 Вызывает InternalSetShaderResourceView<ShaderFrequency>(Resource, SRV, ResourceIndex)
```

<a id="sym-1604031"></a>

## FD3D11DynamicRHI::ClearState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 487 · prototype

```
void FD3D11DynamicRHI::ClearState()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603817)

<a id="sym-1604032"></a>

## FD3D11DynamicRHI::ConditionalClearShaderResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 488 · prototype

```
void FD3D11DynamicRHI::ConditionalClearShaderResource(FD3D11ViewableResource * Resource,bool bCheckBoundInputAssembler)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603827)

<a id="sym-1604033"></a>

## FD3D11DynamicRHI::ClearAllShaderResources

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 489 · prototype

```
void FD3D11DynamicRHI::ClearAllShaderResources()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603830)

<a id="sym-1604034"></a>

## FD3D11DynamicRHI::GetDisplayFormat

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 491 · prototype

```
EPixelFormat FD3D11DynamicRHI::GetDisplayFormat(EPixelFormat InPixelFormat) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603787)

<a id="sym-1604035"></a>

## FD3D11DynamicRHI::GetStateCache

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 493 · function

```
FD3D11StateCache & FD3D11DynamicRHI::GetStateCache()
```

Границы Ctags · строки 493–493

```
493 Возвращает StateCache
```

<a id="sym-1604036"></a>

## FD3D11DynamicRHI::FProfiler::FFrame::FEndFrameQuery::FEndFrameQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 596 · prototype

```
FD3D11DynamicRHI::FProfiler::FFrame::FEndFrameQuery::FEndFrameQuery()
```

Явное объявление · строки 596–596

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1604037"></a>

## FD3D11DynamicRHI::FProfiler::FFrame::FEndFrameQuery::FEndFrameQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 597 · function

```
FD3D11DynamicRHI::FProfiler::FFrame::FEndFrameQuery::FEndFrameQuery(FEndFrameQuery && Other)
```

AST · строки 597–601

```
598 Инициализирует — : Ptr(Other.Ptr)
600 Записывает в Other.Ptr значение nullptr
```

<a id="sym-1604038"></a>

## FD3D11DynamicRHI::FProfiler::FFrame::FFrame

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 611 · function

```
FD3D11DynamicRHI::FProfiler::FFrame::FFrame()
```

AST · строки 611–613

```
612 Инициализирует — : EventStream(UE::RHI::GPUProfiler::FQueue(UE::RHI::GPUProfiler::FQueue::EType::Graphics, 0, 0))
613 Пустое тело функции.
```

<a id="sym-1604039"></a>

## FD3D11DynamicRHI::EmplaceProfilerEvent

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 625 · function

```
TEventType & FD3D11DynamicRHI::EmplaceProfilerEvent(TArgs &&...Args)
```

Границы Ctags · строки 625–628

```
627 Возвращает Profiler.Current.EventStream.Emplace<TEventType>(Forward<TArgs>(Args)...)
```

<a id="sym-1604040"></a>

## FD3D11DynamicRHI::InsertProfilerTimestamp

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 630 · prototype

```
FD3D11RenderQuery * FD3D11DynamicRHI::InsertProfilerTimestamp(uint64 * Target,bool bEndFrame)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603850)

<a id="sym-1604041"></a>

## FD3D11DynamicRHI::FlushProfilerStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 632 · function

```
void FD3D11DynamicRHI::FlushProfilerStats()
```

AST · строки 632–640

```
635 Если (StatEvent)
637   Записывает в EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FStats>() значение StatEvent
638   Записывает в StatEvent значение {}
```

<a id="sym-1604042"></a>

## FD3D11DynamicRHI::CalibrateTimers

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 652 · prototype

```
TOptional<FTimestampCalibration> FD3D11DynamicRHI::CalibrateTimers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1604043"></a>

## FD3D11DynamicRHI::GetAdapter

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 691 · function

```
const FD3D11Adapter & FD3D11DynamicRHI::GetAdapter() const
```

Границы Ctags · строки 691–691

```
691 Возвращает Adapter
```

<a id="sym-1604044"></a>

## FD3D11DynamicRHI::CreateTextureFromResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 697 · prototype

```
FD3D11Texture * FD3D11DynamicRHI::CreateTextureFromResource(bool bTextureArray,bool bCubeTexture,EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * TextureResource)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604234)

<a id="sym-1604045"></a>

## FD3D11DynamicRHI::InitConstantBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 700 · prototype

```
void FD3D11DynamicRHI::InitConstantBuffers()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604340)

Комментарий исходника

```
Initializes the constant buffers.  Called once at RHI initialization time.
```

<a id="sym-1604046"></a>

## FD3D11DynamicRHI::CommitNonComputeShaderConstants

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 703 · prototype

```
void FD3D11DynamicRHI::CommitNonComputeShaderConstants()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603720)

Комментарий исходника

```
needs to be called before each draw call
```

<a id="sym-1604047"></a>

## FD3D11DynamicRHI::CommitComputeShaderConstants

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 706 · prototype

```
void FD3D11DynamicRHI::CommitComputeShaderConstants()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603721)

Комментарий исходника

```
needs to be called before each dispatch call
```

<a id="sym-1604048"></a>

## FD3D11DynamicRHI::SetResourcesFromTables

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 708 · prototype

```
void FD3D11DynamicRHI::SetResourcesFromTables(const ShaderType * RESTRICT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1047](symbols-1604.md#sym-1603723) · [строка 1093](symbols-1604.md#sym-1603724)

<a id="sym-1604049"></a>

## FD3D11DynamicRHI::CommitGraphicsResourceTables

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 710 · prototype

```
void FD3D11DynamicRHI::CommitGraphicsResourceTables()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603723)

<a id="sym-1604050"></a>

## FD3D11DynamicRHI::CommitComputeResourceTables

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 711 · prototype

```
void FD3D11DynamicRHI::CommitComputeResourceTables(FD3D11ComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603724)

<a id="sym-1604051"></a>

## FD3D11DynamicRHI::ValidateExclusiveDepthStencilAccess

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 713 · prototype

```
void FD3D11DynamicRHI::ValidateExclusiveDepthStencilAccess(FExclusiveDepthStencil Src) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603705)

<a id="sym-1604052"></a>

## FD3D11DynamicRHI::GetBestSupportedMSAASetting

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 723 · prototype

```
void FD3D11DynamicRHI::GetBestSupportedMSAASetting(DXGI_FORMAT PlatformFormat,uint32 MSAACount,uint32 & OutBestMSAACount,uint32 & OutMSAAQualityLevels)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603775)

Комментарий исходника

```
Gets the best supported MSAA settings from the provided MSAA count to check against. 

@param PlatformFormat		The format of the texture being created 
@param MSAACount				The MSAA count to check against. 
@param OutBestMSAACount		The best MSAA count that is suppored.  Could be smaller than MSAACount if it is not supported 
@param OutMSAAQualityLevels	The number MSAA quality levels for the best msaa count supported
```

<a id="sym-1604053"></a>

## FD3D11DynamicRHI::SetupAfterDeviceCreation

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 727 · prototype

```
void FD3D11DynamicRHI::SetupAfterDeviceCreation()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603778)

Комментарий исходника

```
shared code for different D3D11 devices (e.g. PC DirectX11 and XboxOne) called
after device creation and GRHISupportsAsyncTextureCreation was set and before resource init
```

<a id="sym-1604054"></a>

## FD3D11DynamicRHI::UpdateMSAASettings

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 730 · prototype

```
void FD3D11DynamicRHI::UpdateMSAASettings()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603781)

Комментарий исходника

```
called by SetupAfterDeviceCreation() when the device gets initialized
```

<a id="sym-1604055"></a>

## FD3D11DynamicRHI::GetMaxMSAAQuality

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 733 · prototype

```
uint32 FD3D11DynamicRHI::GetMaxMSAAQuality(uint32 SampleCount)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603776)

Комментарий исходника

```
@return 0xffffffff if not not supported
```

<a id="sym-1604056"></a>

## FD3D11DynamicRHI::CommitRenderTargetsAndUAVs

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 735 · prototype

```
void FD3D11DynamicRHI::CommitRenderTargetsAndUAVs()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603710)

<a id="sym-1604057"></a>

## FD3D11DynamicRHI::CommitRenderTargets

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 736 · prototype

```
void FD3D11DynamicRHI::CommitRenderTargets(bool bClearUAVS)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603711)

<a id="sym-1604058"></a>

## FD3D11DynamicRHI::CommitUAVs

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 737 · prototype

```
void FD3D11DynamicRHI::CommitUAVs()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603714)

<a id="sym-1604059"></a>

## FD3D11DynamicRHI::CleanupD3DDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 743 · prototype

```
void FD3D11DynamicRHI::CleanupD3DDevice()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603783)

Комментарий исходника

```
Cleanup the D3D device.
This function must be called from the main game thread.
```

<a id="sym-1604060"></a>

## FD3D11DynamicRHI::ReleasePooledUniformBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 745 · prototype

```
void FD3D11DynamicRHI::ReleasePooledUniformBuffers()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604268)

<a id="sym-1604061"></a>

## FD3D11DynamicRHI::ResolveTextureUsingShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 748 · prototype

```
void FD3D11DynamicRHI::ResolveTextureUsingShader(FD3D11DynamicRHI * const This,FD3D11Texture * const SourceTexture,FD3D11Texture * const DestTexture,ID3D11RenderTargetView * const DestTextureRTV,ID3D11DepthStencilView * const DestTextureDSV,D3D11_TEXTURE2D_DESC const & ResolveTargetDesc,FResolveRect const & SourceRect,FResolveRect const & DestRect,typename TPixelShader::FParameter const PixelShaderParameter)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604098)

<a id="sym-1604062"></a>

## FD3D11DynamicRHI::GetStagingTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 768 · prototype

```
TRefCountPtr<ID3D11Texture2D> FD3D11DynamicRHI::GetStagingTexture(FRHITexture * TextureRHI,FIntRect InRect,FIntRect & OutRect,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604104)

Комментарий исходника

```
Returns a pointer to a texture resource that can be used for CPU reads.
Note: the returned resource could be the original texture or a new temporary texture.
@param TextureRHI - Source texture to create a staging texture from.
@param InRect - rectangle to 'stage'.
@param StagingRectOUT - parameter is filled with the rectangle to read from the returned texture.
@return The CPU readable Texture object.
```

<a id="sym-1604063"></a>

## FD3D11DynamicRHI::ReadSurfaceDataNoMSAARaw

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 770 · prototype

```
void FD3D11DynamicRHI::ReadSurfaceDataNoMSAARaw(FRHITexture * TextureRHI,FIntRect Rect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604105)

<a id="sym-1604064"></a>

## FD3D11DynamicRHI::ReadSurfaceDataMSAARaw

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 772 · prototype

```
void FD3D11DynamicRHI::ReadSurfaceDataMSAARaw(FRHITexture * TextureRHI,FIntRect Rect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604107)

<a id="sym-1604065"></a>

## FD3D11DynamicRHI::StartIntelExtensions

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 775 · prototype

```
void FD3D11DynamicRHI::StartIntelExtensions()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604378)

<a id="sym-1604066"></a>

## FD3D11DynamicRHI::StopIntelExtensions

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 776 · prototype

```
void FD3D11DynamicRHI::StopIntelExtensions()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604379)

<a id="sym-1604067"></a>

## FD3D11DynamicRHI::EnableUAVOverlap

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 780 · prototype

```
void FD3D11DynamicRHI::EnableUAVOverlap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603737)

<a id="sym-1604068"></a>

## FD3D11DynamicRHI::DisableUAVOverlap

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 781 · prototype

```
void FD3D11DynamicRHI::DisableUAVOverlap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603738)

<a id="sym-1604069"></a>

## FD3D11DynamicRHI::SetupDisplayHDRMetaData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 783 · prototype

```
bool FD3D11DynamicRHI::SetupDisplayHDRMetaData()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604362)

<a id="sym-1604070"></a>

## FD3D11DynamicRHI::UpdateMemoryStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 785 · prototype

```
void FD3D11DynamicRHI::UpdateMemoryStats()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603835)

<a id="sym-1604071"></a>

## FD3D11DynamicRHIModule::SupportsDynamicReloading

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 795 · function

```
bool FD3D11DynamicRHIModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 795–795

```
795 Возвращает false
```

<a id="sym-1604072"></a>

## FD3D11DynamicRHIModule::IsSupported

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 798 · prototype

```
bool FD3D11DynamicRHIModule::IsSupported()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604366)

Комментарий исходника

```
IDynamicRHIModule
```

<a id="sym-1604073"></a>

## FD3D11DynamicRHIModule::IsSupported

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 799 · prototype

```
bool FD3D11DynamicRHIModule::IsSupported(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604367)

<a id="sym-1604074"></a>

## FD3D11DynamicRHIModule::CreateRHI

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 800 · prototype

```
FDynamicRHI * FD3D11DynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel=ERHIFeatureLevel::Num)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604373)

<a id="sym-1604075"></a>

## FD3D11DynamicRHIModule::FindAdapter

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 806 · prototype

```
void FD3D11DynamicRHIModule::FindAdapter()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604371)

Комментарий исходника

```
set MaxSupportedFeatureLevel and ChosenAdapter
```

<a id="sym-1604076"></a>

## FRangeAllocator::FRange::FRange

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 819 · function

```
FRangeAllocator::FRange::FRange()
```

AST · строки 819–824

```
820 Инициализирует — : Start(0) , Size(0)
823 Вызывает check(!IsValid())
```

<a id="sym-1604077"></a>

## FRangeAllocator::FRange::SetOccupied

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 826 · function

```
void FRangeAllocator::FRange::SetOccupied(int32 InStart,int32 InSize)
```

AST · строки 826–834

```
828 Вызывает check(InStart >= 0)
829 Вызывает check(InSize > 0)
831 Записывает в Start значение InStart
832 Записывает в Size значение InSize
833 Вызывает check(IsOccupied())
```

<a id="sym-1604078"></a>

## FRangeAllocator::FRange::SetUnOccupied

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 836 · function

```
void FRangeAllocator::FRange::SetUnOccupied(int32 InStart,int32 InSize)
```

AST · строки 836–844

```
838 Вызывает check(InStart >= 0)
839 Вызывает check(InSize > 0)
841 Записывает в Start значение InStart
842 Записывает в Size значение -InSize
843 Вызывает check(!IsOccupied())
```

<a id="sym-1604079"></a>

## FRangeAllocator::FRange::IsValid

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 846 · function

```
bool FRangeAllocator::FRange::IsValid()
```

Результат определяет оператор != для левого операнда Size и правого операнда 0.

AST · строки 846–846

```
846 Возвращает Size != 0
```

<a id="sym-1604080"></a>

## FRangeAllocator::FRange::IsOccupied

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 848 · function

```
bool FRangeAllocator::FRange::IsOccupied() const
```

Результат определяет оператор > для левого операнда Size и правого операнда 0.

AST · строки 848–848

```
848 Возвращает Size > 0
```

<a id="sym-1604081"></a>

## FRangeAllocator::FRange::ComputeSize

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 849 · function

```
uint32 FRangeAllocator::FRange::ComputeSize() const
```

AST · строки 849–849

```
849 Возвращает (Size > 0) ? Size : -Size
```

<a id="sym-1604082"></a>

## FRangeAllocator::FRange::ExtendUnoccupied

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 852 · function

```
void FRangeAllocator::FRange::ExtendUnoccupied(int32 InSize)
```

AST · строки 852–852

```
852 Вызывает check(!IsOccupied())
852 Обновляет Size операцией -= с InSize
```

<a id="sym-1604083"></a>

## FRangeAllocator::FRange::MakeOccupied

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 854 · function

```
void FRangeAllocator::FRange::MakeOccupied(int32 InSize)
```

AST · строки 854–854

```
854 Вызывает check(InSize > 0)
854 Вызывает check(!IsOccupied())
854 Записывает в Size значение InSize
```

<a id="sym-1604084"></a>

## FRangeAllocator::FRange::MakeUnOccupied

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 855 · function

```
void FRangeAllocator::FRange::MakeUnOccupied()
```

AST · строки 855–855

```
855 Вызывает check(IsOccupied())
855 Записывает в Size значение -Size
```

<a id="sym-1604085"></a>

## FRangeAllocator::FRange::operator ==

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 857 · function

```
bool FRangeAllocator::FRange::operator ==(const FRange & rhs) const
```

AST · строки 857–857

```
857 Возвращает Start == rhs.Start && Size == rhs.Size
```

<a id="sym-1604086"></a>

## FRangeAllocator::FRange::GetStart

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 859 · function

```
int32 FRangeAllocator::FRange::GetStart()
```

AST · строки 859–859

```
859 Возвращает Start
```

<a id="sym-1604087"></a>

## FRangeAllocator::FRange::GetEnd

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 860 · function

```
int32 FRangeAllocator::FRange::GetEnd()
```

AST · строки 860–860

```
860 Возвращает Start + ComputeSize()
```

<a id="sym-1604088"></a>

## FRangeAllocator::FRangeAllocator

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 871 · function

```
FRangeAllocator::FRangeAllocator(uint32 TotalSize)
```

AST · строки 871–878

```
873 Объявляет — FRange NewRange;
875 Вызывает NewRange.SetUnOccupied(0, TotalSize)
877 Вызывает Entries.Add(NewRange)
```

<a id="sym-1604089"></a>

## FRangeAllocator::OccupyRange

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 881 · function

```
void FRangeAllocator::OccupyRange(FRange InRange)
```

AST · строки 881–937

```
883 Вызывает check(InRange.IsValid())
884 Вызывает check(InRange.IsOccupied())
886 Цикл — for(uint32 i = 0, Num = Entries.Num(); i < Num; ++i)
888   Объявляет — FRange& ref = Entries[i];
890   Если (!ref.IsOccupied())
892     Объявляет — int32 OverlapSize = ref.GetEnd() - InRange.GetStart();
894     Если (OverlapSize > 0)
896       Объявляет — int32 FrontCutSize = InRange.GetStart() - ref.GetStart();
899       Если (FrontCutSize > 0)
901         Объявляет — FRange NewFrontRange;
903         Вызывает NewFrontRange.SetUnOccupied(InRange.GetStart(), ref.ComputeSize() - FrontCutSize)
905         Вызывает ref.SetUnOccupied(ref.GetStart(), FrontCutSize)
907         Операция — ++i
910         Вызывает Entries.Insert(NewFrontRange, i)
915       Вызывает check(Entries[i].GetStart() == InRange.GetStart())
917       Объявляет — int32 BackCutSize = Entries[i].ComputeSize() - InRange.ComputeSize();
920       Вызывает check(BackCutSize >= 0)
923       Если (BackCutSize > 0)
925         Объявляет — FRange NewBackRange;
927         Вызывает NewBackRange.SetUnOccupied(Entries[i].GetStart() + InRange.ComputeSize(), BackCutSize)
929         Вызывает Entries.Insert(NewBackRange, i + 1)
932       Записывает в Entries[i] значение InRange
933       Завершает вызов без значения
```

<a id="sym-1604090"></a>

## FRangeAllocator::AllocRange

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 940 · function

```
FRange FRangeAllocator::AllocRange(uint32 InSize)
```

AST · строки 940–975

```
942 Вызывает check(InSize > 0)
944 Цикл — for(uint32 i = 0, Num = Entries.Num(); i < Num; ++i)
946   Объявляет — FRange& ref = Entries[i];
948   Если (!ref.IsOccupied())
950     Объявляет — uint32 RefSize = ref.ComputeSize();
953     Если (RefSize >= InSize)
955       Вызывает ref.MakeOccupied(InSize)
957       Объявляет — FRange Ret = ref;
959       Если (RefSize > InSize)
961         Объявляет — FRange NewRange;
963         Вызывает NewRange.SetUnOccupied(ref.GetEnd(), RefSize - InSize)
966         Вызывает Entries.Insert(NewRange, i + 1)
968       Возвращает Ret
974 Возвращает FRange()
```

<a id="sym-1604091"></a>

## FRangeAllocator::ReleaseRange

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 978 · function

```
void FRangeAllocator::ReleaseRange(FRange In)
```

AST · строки 978–989

```
980 Объявляет — int32 Index = Entries.Find(In);
982 Вызывает check(Index != INDEX_NONE)
984 Объявляет — FRange& refIndex = Entries[Index];
986 Вызывает refIndex.MakeUnOccupied()
988 Вызывает Compacten(Index)
```

<a id="sym-1604092"></a>

## FRangeAllocator::GetNumEntries

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 992 · function

```
uint32 FRangeAllocator::GetNumEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–992

```
992 Возвращает Entries.Num()
```

<a id="sym-1604093"></a>

## FRangeAllocator::ComputeUnoccupiedSize

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 995 · function

```
uint32 FRangeAllocator::ComputeUnoccupiedSize() const
```

AST · строки 995–1012

```
997 Объявляет — uint32 Ret = 0;
999 Цикл — for(uint32 i = 0, Num = Entries.Num(); i < Num; ++i)
1001   Объявляет — const FRange& ref = Entries[i];
1003   Если (!ref.IsOccupied())
1005     Объявляет — uint32 RefSize = ref.ComputeSize();
1007     Обновляет Ret операцией += с RefSize
1011 Возвращает Ret
```

<a id="sym-1604094"></a>

## FRangeAllocator::Compacten

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 1016 · function

```
void FRangeAllocator::Compacten(uint32 StartIndex)
```

AST · строки 1016–1050

```
1018 Вызывает check(!Entries[StartIndex].IsOccupied())
1020 Если (StartIndex && !Entries[StartIndex-1].IsOccupied())
1024   Операция — --StartIndex
1027 Объявляет — uint32 ElementsToRemove = 0;
1028 Объявляет — uint32 SizeGained = 0;
1030 Цикл — for(uint32 i = StartIndex + 1, Num = Entries.Num(); i < Num; ++i)
1032   Объявляет — FRange& ref = Entries[i];
1034   Если (!ref.IsOccupied())
1036     Операция — ++ElementsToRemove
1037     Обновляет SizeGained операцией += с ref.ComputeSize()
1039   Иначе
1041     Выходит из ближайшего цикла или switch — break;
1045 Если (ElementsToRemove)
1047   Вызывает Entries.RemoveAt(StartIndex + 1, ElementsToRemove, EAllowShrinking::No)
1048   Вызывает Entries[StartIndex].ExtendUnoccupied(SizeGained)
```

<a id="sym-1604095"></a>

## FRangeAllocator::Test

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 1053 · function

```
void FRangeAllocator::Test()
```

AST · строки 1053–1143

```
1056 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1059   Объявляет — FRangeAllocator A(10);
1060   Вызывает check(A.GetNumEntries() == 1)
1061   Вызывает check(A.ComputeUnoccupiedSize() == 10)
1064   Объявляет — FRangeAllocator::FRange a = A.AllocRange(3);
1065   Вызывает check(a.GetStart() == 0)
1066   Вызывает check(a.GetEnd() == 3)
1067   Вызывает check(a.IsOccupied())
1068   Вызывает check(A.GetNumEntries() == 2)
1069   Вызывает check(A.ComputeUnoccupiedSize() == 7)
1072   Объявляет — FRangeAllocator::FRange b = A.AllocRange(4);
1073   Вызывает check(b.GetStart() == 3)
1074   Вызывает check(b.GetEnd() == 7)
1075   Вызывает check(b.IsOccupied())
1076   Вызывает check(A.GetNumEntries() == 3)
1077   Вызывает check(A.ComputeUnoccupiedSize() == 3)
1080   Объявляет — FRangeAllocator::FRange c = A.AllocRange(4);
1081   Вызывает check(!c.IsValid())
1082   Вызывает check(!c.IsOccupied())
1083   Вызывает check(A.GetNumEntries() == 3)
1084   Вызывает check(A.ComputeUnoccupiedSize() == 3)
1087   Объявляет — FRangeAllocator::FRange d = A.AllocRange(3);
1088   Вызывает check(d.GetStart() == 7)
1089   Вызывает check(d.GetEnd() == 10)
1090   Вызывает check(d.IsOccupied())
1091   Вызывает check(A.GetNumEntries() == 3)
1092   Вызывает check(A.ComputeUnoccupiedSize() == 0)
1094   Вызывает A.ReleaseRange(b)
1095   Вызывает check(A.GetNumEntries() == 3)
1096   Вызывает check(A.ComputeUnoccupiedSize() == 4)
1098   Вызывает A.ReleaseRange(a)
1099   Вызывает check(A.GetNumEntries() == 2)
1100   Вызывает check(A.ComputeUnoccupiedSize() == 7)
1102   Вызывает A.ReleaseRange(d)
1103   Вызывает check(A.GetNumEntries() == 1)
1104   Вызывает check(A.ComputeUnoccupiedSize() == 10)
1108   Объявляет — FRangeAllocator::FRange e = A.AllocRange(10);
1109   Вызывает check(e.GetStart() == 0)
1110   Вызывает check(e.GetEnd() == 10)
1111   Вызывает check(e.IsOccupied())
1112   Вызывает check(A.GetNumEntries() == 1)
1113   Вызывает check(A.ComputeUnoccupiedSize() == 0)
1115   Вызывает A.ReleaseRange(e)
1116   Вызывает check(A.GetNumEntries() == 1)
1117   Вызывает check(A.ComputeUnoccupiedSize() == 10)
1122   Объявляет — FRangeAllocator::FRange f;
1123   Вызывает f.SetOccupied(2, 4)
1124   Вызывает A.OccupyRange(f)
1125   Вызывает check(A.GetNumEntries() == 3)
1126   Вызывает check(A.ComputeUnoccupiedSize() == 6)
1128   Объявляет — FRangeAllocator::FRange g = A.AllocRange(2);
1129   Вызывает check(g.GetStart() == 0)
1130   Вызывает check(g.GetEnd() == 2)
1131   Вызывает check(g.IsOccupied())
1132   Вызывает check(A.GetNumEntries() == 3)
1133   Вызывает check(A.ComputeUnoccupiedSize() == 4)
1135   Объявляет — FRangeAllocator::FRange h = A.AllocRange(4);
1136   Вызывает check(h.GetStart() == 6)
1137   Вызывает check(h.GetEnd() == 10)
1138   Вызывает check(h.IsOccupied())
1139   Вызывает check(A.GetNumEntries() == 3)
1140   Вызывает check(A.ComputeUnoccupiedSize() == 0)
```

<a id="sym-1604096"></a>

## ConvertTypelessToUnorm

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 17 · function

```
DXGI_FORMAT ConvertTypelessToUnorm(DXGI_FORMAT Format)
```

AST · строки 17–36

```
25 Выбор ветви — switch (Format)
27   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
28     Возвращает DXGI_FORMAT_R8G8B8A8_UNORM
30   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
31     Возвращает DXGI_FORMAT_B8G8R8A8_UNORM
33   Ветка default
34     Возвращает Format
```

<a id="sym-1604097"></a>

## GetDefaultRect

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 38 · function

```
FResolveRect GetDefaultRect(const FResolveRect & Rect,uint32 DefaultWidth,uint32 DefaultHeight)
```

AST · строки 38–48

```
40 Если (Rect.X1 >= 0 && Rect.X2 >= 0 && Rect.Y1 >= 0 && Rect.Y2 >= 0)
42   Возвращает Rect
44 Иначе
46   Возвращает FResolveRect(0,0,DefaultWidth,DefaultHeight)
```

<a id="sym-1604098"></a>

## FD3D11DynamicRHI::ResolveTextureUsingShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 51 · function

```
void FD3D11DynamicRHI::ResolveTextureUsingShader(FD3D11DynamicRHI * const This,FD3D11Texture * const SourceTexture,FD3D11Texture * const DestTexture,ID3D11RenderTargetView * const DestTextureRTV,ID3D11DepthStencilView * const DestTextureDSV,D3D11_TEXTURE2D_DESC const & ResolveTargetDesc,FResolveRect const & SourceRect,FResolveRect const & DestRect,typename TPixelShader::FParameter const PixelShaderParameter)
```

AST · строки 51–187

```
64 Объявляет — D3D11_VIEWPORT SavedViewport;
65 Объявляет — uint32 NumSavedViewports = 1;
66 Вызывает This->StateCache.GetViewports(&NumSavedViewports, &SavedViewport)
68 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
71 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
72 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
75 Если (DestTexture)
77   Вызывает This->ConditionalClearShaderResource(DestTexture, false)
83 Объявляет — const bool bClearDestTexture = DestRect.X1 == 0 && DestRect.Y1 == 0 && DestRect.X2 == ResolveTargetDesc.Width && DestRect.Y2 == ResolveTargetDesc.Height;
89 Объявляет — const bool bDepthStencil = ResolveTargetDesc.BindFlags & D3D11_BIND_DEPTH_STENCIL;
93 Объявляет — FExclusiveDepthStencil OriginalDSVAccessType = This->CurrentDSVAccessType;
94 Объявляет — TRefCountPtr<FD3D11Texture> OriginalDepthTexture = This->CurrentDepthTexture;
97 Объявляет — TRHICommandList_RecursiveHazardous<FD3D11DynamicRHI> RHICmdList(This);
98 Если (bDepthStencil)
100   Вызывает RHICmdList.RunOnContext([bClearDestTexture, DestTextureDSV](auto& Context) { // Clear the destination texture. if (bClearDestTexture) { Context.Direct3DDeviceIMContext->ClearDepthStencilView(DestTextureDSV,D3D11_CLEAR_DEPTH | D3D11_CLEAR_STENCIL,0,0); } //hack this to pass validation in SetDepthStencil state since we are directly changing targets with a call to OMSetRenderTargets later. Context.CurrentDSVAccessType = FExclusiveDepthStencil::DepthWrite_StencilWrite; })
112   Вызывает check(DestTexture)
113   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<true, CF_Always>::GetRHI()
114   Записывает в GraphicsPSOInit.DepthStencilTargetFormat значение DestTexture->GetFormat()
116   Вызывает RHICmdList.BeginRenderPass(FRHIRenderPassInfo(DestTexture, EDepthStencilTargetActions::LoadDepthStencil_StoreDepthStencil), TEXT(""))
118 Иначе
120   Вызывает RHICmdList.RunOnContext([bClearDestTexture, DestTextureRTV](auto& Context) { // Clear the destination texture. if (bClearDestTexture) { FLinearColor ClearColor(0,0,0,0); Context.Direct3DDeviceIMContext->ClearRenderTargetView(DestTextureRTV,(float*)&ClearColor); } })
130   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
132   Вызывает RHICmdList.BeginRenderPass(FRHIRenderPassInfo(DestTexture, ERenderTargetActions::Load_Store), TEXT(""))
135 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)ResolveTargetDesc.Width, (float)ResolveTargetDesc.Height, 1.0f)
138 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
139 Объявляет — TShaderMapRef<FResolveVS> ResolveVertexShader(ShaderMap);
140 Объявляет — TShaderMapRef<TPixelShader> ResolvePixelShader(ShaderMap);
142 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
143 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение ResolveVertexShader.GetVertexShader()
144 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ResolvePixelShader.GetPixelShader()
145 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
147 Вызывает RHICmdList.RunOnContext([DestTexture](auto& Context) { Context.CurrentDepthTexture = DestTexture; })
151 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
152 Вызывает RHICmdList.SetBlendFactor(FLinearColor::White)
154 Вызывает SetShaderParametersLegacyVS(RHICmdList, ResolveVertexShader, SourceRect, DestRect, ResolveTargetDesc.Width, ResolveTargetDesc.Height)
155 Вызывает SetShaderParametersLegacyPS(RHICmdList, ResolvePixelShader, PixelShaderParameter)
158 Объявляет — const uint32 TextureIndex = ResolvePixelShader->UnresolvedSurface.GetBaseIndex();
160 Если (SourceTexture)
162   Вызывает RHICmdList.RunOnContext([SourceTexture, TextureIndex](FD3D11DynamicRHI& Context) { Context.SetShaderResourceView<SF_Pixel>(SourceTexture, SourceTexture->GetShaderResourceView(), TextureIndex); })
168 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
170 Вызывает RHICmdList.EndRenderPass()
173 Если (SourceTexture)
175   Вызывает This->ConditionalClearShaderResource(SourceTexture, false)
179 Вызывает This->CommitRenderTargetsAndUAVs()
182 Вызывает This->RHISetMultipleViewports(1, (FViewportBounds*)&SavedViewport)
185 Записывает в This->CurrentDSVAccessType значение OriginalDSVAccessType
186 Записывает в This->CurrentDepthTexture значение OriginalDepthTexture
```

<a id="sym-1604099"></a>

## FD3D11DynamicRHI::ResolveTextureUsingShader::__anonc6c89c400102

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 101 · function

```
FD3D11DynamicRHI::ResolveTextureUsingShader::__anonc6c89c400102(auto& Context)
```

Лямбда AST · строки 101–110

```
100 Захват лямбды — [bClearDestTexture, DestTextureDSV]
103 Если (bClearDestTexture)
105   Вызывает Context.Direct3DDeviceIMContext->ClearDepthStencilView(DestTextureDSV,D3D11_CLEAR_DEPTH | D3D11_CLEAR_STENCIL,0,0)
109 Записывает в Context.CurrentDSVAccessType значение FExclusiveDepthStencil::DepthWrite_StencilWrite
```

<a id="sym-1604100"></a>

## FD3D11DynamicRHI::ResolveTextureUsingShader::__anonc6c89c400202

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 121 · function

```
FD3D11DynamicRHI::ResolveTextureUsingShader::__anonc6c89c400202(auto& Context)
```

Лямбда AST · строки 121–128

```
120 Захват лямбды — [bClearDestTexture, DestTextureRTV]
123 Если (bClearDestTexture)
125   Объявляет — FLinearColor ClearColor(0,0,0,0);
126   Вызывает Context.Direct3DDeviceIMContext->ClearRenderTargetView(DestTextureRTV,(float*)&ClearColor)
```

<a id="sym-1604101"></a>

## FD3D11DynamicRHI::ResolveTextureUsingShader::__anonc6c89c400302

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 148 · function

```
FD3D11DynamicRHI::ResolveTextureUsingShader::__anonc6c89c400302(auto& Context)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [DestTexture]
149 Записывает в Context.CurrentDepthTexture значение DestTexture
```

<a id="sym-1604102"></a>

## FD3D11DynamicRHI::ResolveTextureUsingShader::__anonc6c89c400402

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 163 · function

```
FD3D11DynamicRHI::ResolveTextureUsingShader::__anonc6c89c400402(FD3D11DynamicRHI& Context)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [SourceTexture, TextureIndex]
164 Вызывает Context.SetShaderResourceView<SF_Pixel>(SourceTexture, SourceTexture->GetShaderResourceView(), TextureIndex)
```

<a id="sym-1604103"></a>

## D3D11RT_ComputeBytesPerPixel

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 190 · function

```
uint32 D3D11RT_ComputeBytesPerPixel(DXGI_FORMAT Format)
```

AST · строки 190–286

```
192 Объявляет — uint32 BytesPerPixel = 0;
194 Выбор ветви — switch(Format)
196   Ветка DXGI_FORMAT_R8G8_TYPELESS
197   Ветка DXGI_FORMAT_R8G8_UNORM
198   Ветка DXGI_FORMAT_R8G8_UINT
199   Ветка DXGI_FORMAT_R8G8_SNORM
200   Ветка DXGI_FORMAT_R8G8_SINT
201   Ветка DXGI_FORMAT_R16_TYPELESS
202   Ветка DXGI_FORMAT_R16_FLOAT
203   Ветка DXGI_FORMAT_D16_UNORM
204   Ветка DXGI_FORMAT_R16_UNORM
205   Ветка DXGI_FORMAT_R16_UINT
206   Ветка DXGI_FORMAT_R16_SNORM
207   Ветка DXGI_FORMAT_R16_SINT
208   Ветка DXGI_FORMAT_B5G6R5_UNORM
209   Ветка DXGI_FORMAT_B5G5R5A1_UNORM
210     Записывает в BytesPerPixel значение 2
211     Выходит из ближайшего цикла или switch — break;
212   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
213   Ветка DXGI_FORMAT_B8G8R8A8_UNORM
214   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
215   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
216   Ветка DXGI_FORMAT_R24G8_TYPELESS
217   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
218   Ветка DXGI_FORMAT_R11G11B10_FLOAT
219   Ветка DXGI_FORMAT_R16G16_UNORM
220   Ветка DXGI_FORMAT_R32_UINT
221   Ветка DXGI_FORMAT_R32_TYPELESS
222   Ветка DXGI_FORMAT_R32_FLOAT
223   Ветка DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
224   Ветка DXGI_FORMAT_B8G8R8X8_TYPELESS
225   Ветка DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
226   Ветка DXGI_FORMAT_B8G8R8X8_UNORM
227   Ветка DXGI_FORMAT_R10G10B10A2_TYPELESS
228   Ветка DXGI_FORMAT_R10G10B10A2_UINT
229   Ветка DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
230   Ветка DXGI_FORMAT_R8G8B8A8_UINT
231   Ветка DXGI_FORMAT_R8G8B8A8_SNORM
232   Ветка DXGI_FORMAT_R8G8B8A8_SINT
233   Ветка DXGI_FORMAT_R16G16_TYPELESS
234   Ветка DXGI_FORMAT_R16G16_FLOAT
235   Ветка DXGI_FORMAT_R16G16_UINT
236   Ветка DXGI_FORMAT_R16G16_SNORM
237   Ветка DXGI_FORMAT_R16G16_SINT
238   Ветка DXGI_FORMAT_D32_FLOAT
239   Ветка DXGI_FORMAT_R32_SINT
240     Записывает в BytesPerPixel значение 4
241     Выходит из ближайшего цикла или switch — break;
242   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
243   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
244   Ветка DXGI_FORMAT_R16G16B16A16_TYPELESS
245   Ветка DXGI_FORMAT_R16G16B16A16_UINT
246   Ветка DXGI_FORMAT_R16G16B16A16_SNORM
247   Ветка DXGI_FORMAT_R16G16B16A16_SINT
248   Ветка DXGI_FORMAT_R32G32_TYPELESS
249   Ветка DXGI_FORMAT_R32G32_FLOAT
250   Ветка DXGI_FORMAT_R32G32_UINT
251   Ветка DXGI_FORMAT_R32G32_SINT
252     Записывает в BytesPerPixel значение 8
253     Выходит из ближайшего цикла или switch — break;
255   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
256   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
257   Ветка DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
258     Записывает в BytesPerPixel значение 8
259     Выходит из ближайшего цикла или switch — break;
260   Ветка DXGI_FORMAT_R8_TYPELESS
261   Ветка DXGI_FORMAT_R8_UNORM
262   Ветка DXGI_FORMAT_R8_UINT
263   Ветка DXGI_FORMAT_R8_SNORM
264   Ветка DXGI_FORMAT_R8_SINT
265   Ветка DXGI_FORMAT_A8_UNORM
266   Ветка DXGI_FORMAT_R1_UNORM
267     Записывает в BytesPerPixel значение 1
268     Выходит из ближайшего цикла или switch — break;
269   Ветка DXGI_FORMAT_R32G32B32A32_UINT
270   Ветка DXGI_FORMAT_R32G32B32A32_TYPELESS
271   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
272   Ветка DXGI_FORMAT_R32G32B32A32_SINT
273     Записывает в BytesPerPixel значение 16
274     Выходит из ближайшего цикла или switch — break;
276   Ветка default
278     Вызывает check(false)
279     Выходит из ближайшего цикла или switch — break;
283 Вызывает check(BytesPerPixel == UE::DXGIUtilities::GetFormatSizeInBytes(Format) )
285 Возвращает BytesPerPixel
```

<a id="sym-1604104"></a>

## FD3D11DynamicRHI::GetStagingTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 288 · function

```
TRefCountPtr<ID3D11Texture2D> FD3D11DynamicRHI::GetStagingTexture(FRHITexture * TextureRHI,FIntRect InRect,FIntRect & StagingRectOUT,FReadSurfaceDataFlags InFlags)
```

AST · строки 288–361

```
290 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
292 Объявляет — D3D11_TEXTURE2D_DESC SourceDesc;
293 Вызывает Texture->GetD3D11Texture2D()->GetDesc(&SourceDesc)
295 Объявляет — bool bRequiresTempStagingTexture = SourceDesc.Usage != D3D11_USAGE_STAGING;
296 Если (bRequiresTempStagingTexture == false)
301   Записывает в StagingRectOUT значение InRect
302   Возвращает Texture->GetD3D11Texture2D()
306 Объявляет — int32 SizeX = InRect.Width();
307 Объявляет — int32 SizeY = InRect.Height();
309 Объявляет — D3D11_BOX Rect;
310 Записывает в Rect.left значение InRect.Min.X
311 Записывает в Rect.top значение InRect.Min.Y
312 Записывает в Rect.right значение InRect.Max.X
313 Записывает в Rect.bottom значение InRect.Max.Y
314 Записывает в Rect.back значение 1
315 Записывает в Rect.front значение 0
318 Объявляет — D3D11_TEXTURE2D_DESC Desc;
319 Вызывает ZeroMemory( &Desc, sizeof( D3D11_TEXTURE2D_DESC ) )
320 Записывает в Desc.Width значение SizeX
321 Записывает в Desc.Height значение SizeY
322 Записывает в Desc.MipLevels значение 1
323 Записывает в Desc.ArraySize значение 1
324 Записывает в Desc.Format значение SourceDesc.Format
325 Записывает в Desc.SampleDesc.Count значение 1
326 Записывает в Desc.SampleDesc.Quality значение 0
327 Записывает в Desc.Usage значение D3D11_USAGE_STAGING
328 Записывает в Desc.BindFlags значение 0
329 Записывает в Desc.CPUAccessFlags значение D3D11_CPU_ACCESS_READ
330 Записывает в Desc.MiscFlags значение 0
331 Объявляет — TRefCountPtr<ID3D11Texture2D> TempTexture2D;
332 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateTexture2D(&Desc,NULL,TempTexture2D.GetInitReference()), Direct3DDevice)
335 Записывает в StagingRectOUT.Min значение FIntPoint::ZeroValue
336 Записывает в StagingRectOUT.Max значение FIntPoint(SizeX,SizeY)
339 Объявляет — uint32 Subresource = 0;
340 Если ( SourceDesc.MiscFlags == D3D11_RESOURCE_MISC_TEXTURECUBE )
342   Объявляет — uint32 D3DFace = GetD3D11CubeFace(InFlags.GetCubeFace());
343   Записывает в Subresource значение D3D11CalcSubresource(InFlags.GetMip(), InFlags.GetArrayIndex() * 6 + D3DFace, TextureRHI->GetNumMips())
345 Иначе
347   Объявляет — const bool bIsTextureArray = Texture->GetDesc().IsTextureArray();
348   Записывает в Subresource значение D3D11CalcSubresource(InFlags.GetMip(), bIsTextureArray ? InFlags.GetArrayIndex() : 0, TextureRHI->GetNumMips())
351 Объявляет — D3D11_BOX* RectPtr = NULL;
352 Если (Rect.left != 0 || Rect.top != 0 || Rect.right != SourceDesc.Width || Rect.bottom != SourceDesc.Height)
355   Записывает в RectPtr значение &Rect
358 Вызывает Direct3DDeviceIMContext->CopySubresourceRegion(TempTexture2D,0,0,0,0,Texture->GetResource(),Subresource,RectPtr)
360 Возвращает TempTexture2D
```

<a id="sym-1604105"></a>

## FD3D11DynamicRHI::ReadSurfaceDataNoMSAARaw

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 363 · function

```
void FD3D11DynamicRHI::ReadSurfaceDataNoMSAARaw(FRHITexture * TextureRHI,FIntRect InRect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 363–402

```
365 Вызывает checkf(InRect.Width() <= TextureRHI->GetSizeXYZ().X >> InFlags.GetMip(), TEXT("Provided rect width (%d), must be smaller or equal to the texture size requested Mip (%d)"), InRect.Width(), TextureRHI->GetSizeXYZ().X >> InFlags.GetMip())
366 Вызывает checkf(InRect.Height() <= TextureRHI->GetSizeXYZ().Y >> InFlags.GetMip(), TEXT("Provided rect height (%d), must be smaller or equal to the texture size requested Mip (%d)"), InRect.Height(), TextureRHI->GetSizeXYZ().Y >> InFlags.GetMip())
368 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
370 Объявляет — const uint32 SizeX = InRect.Width();
371 Объявляет — const uint32 SizeY = InRect.Height();
374 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
375 Вызывает Texture->GetD3D11Texture2D()->GetDesc(&TextureDesc)
377 Объявляет — uint32 BytesPerPixel = D3D11RT_ComputeBytesPerPixel(TextureDesc.Format);
380 Вызывает OutData.SetNumUninitialized(SizeX * SizeY * BytesPerPixel)
382 Объявляет — bool bIsUsingTempStagingTexture = TextureDesc.Usage != D3D11_USAGE_STAGING;
383 Объявляет — FIntRect StagingRect;
384 Объявляет — TRefCountPtr<ID3D11Texture2D> TempTexture2D = GetStagingTexture(TextureRHI, InRect, StagingRect, InFlags);
387 Объявляет — uint32 MappedSubresource = bIsUsingTempStagingTexture ? 0 : InFlags.GetMip();
388 Объявляет — D3D11_MAPPED_SUBRESOURCE LockedRect;
389 Вызывает VERIFYD3D11RESULT_EX(Direct3DDeviceIMContext->Map(TempTexture2D, MappedSubresource, D3D11_MAP_READ,0,&LockedRect), Direct3DDevice)
391 Объявляет — uint32 BytesPerLine = BytesPerPixel * InRect.Width();
392 Объявляет — uint8* DestPtr = OutData.GetData();
393 Объявляет — uint8* SrcPtr = (uint8*)LockedRect.pData + StagingRect.Min.X * BytesPerPixel + StagingRect.Min.Y * LockedRect.RowPitch;
394 Цикл — for(uint32 Y = 0; Y < SizeY; Y++)
396   Вызывает memcpy(DestPtr, SrcPtr, BytesPerLine)
397   Обновляет DestPtr операцией += с BytesPerLine
398   Обновляет SrcPtr операцией += с LockedRect.RowPitch
401 Вызывает Direct3DDeviceIMContext->Unmap(TempTexture2D, MappedSubresource)
```

<a id="sym-1604106"></a>

## FD3D11DynamicRHI::RHIReadSurfaceData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 404 · function

```
void FD3D11DynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 404–455

```
406 Если (!ensure(TextureRHI))
408   Вызывает OutData.SetNumUninitialized(InRect.Width() * InRect.Height())
409   Вызывает FMemory::Memzero(OutData.GetData(), OutData.Num() * sizeof(FColor))
410   Завершает вызов без значения
413 Объявляет — TArray<uint8> OutDataRaw;
415 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
418 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
419 Вызывает Texture->GetD3D11Texture2D()->GetDesc(&TextureDesc)
421 Вызывает check(TextureDesc.SampleDesc.Count >= 1)
423 Если (TextureDesc.SampleDesc.Count == 1)
425   Вызывает ReadSurfaceDataNoMSAARaw(TextureRHI, InRect, OutDataRaw, InFlags)
427 Иначе
429   Вызывает ReadSurfaceDataMSAARaw(TextureRHI, InRect, OutDataRaw, InFlags)
432 Объявляет — const uint32 SizeX = InRect.Width() * TextureDesc.SampleDesc.Count;
433 Объявляет — const uint32 SizeY = InRect.Height();
436 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
438 Объявляет — uint32 BytesPerPixel = D3D11RT_ComputeBytesPerPixel(TextureDesc.Format);
439 Объявляет — uint32 SrcPitch = SizeX * BytesPerPixel;
444 Объявляет — EPixelFormat Format = TextureRHI->GetFormat();
445 Вызывает check( ConvertTypelessToUnorm((DXGI_FORMAT)GPixelFormats[Format].PlatformFormat) == ConvertTypelessToUnorm(TextureDesc.Format) )
446 Вызывает check( GPixelFormats[Format].BlockBytes == D3D11RT_ComputeBytesPerPixel(TextureDesc.Format) )
450 Если ( ! ConvertDXGIToFColor(TextureDesc.Format, SizeX, SizeY, OutDataRaw.GetData(), SrcPitch, OutData.GetData(), InFlags) )
452   Вызывает checkf(0, TEXT("Unsupported surface format!"))
453   Вызывает OutData.Empty()
```

<a id="sym-1604107"></a>

## FD3D11DynamicRHI::ReadSurfaceDataMSAARaw

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 457 · function

```
void FD3D11DynamicRHI::ReadSurfaceDataMSAARaw(FRHITexture * TextureRHI,FIntRect InRect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 457–584

```
459 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
461 Объявляет — const uint32 SizeX = InRect.Width();
462 Объявляет — const uint32 SizeY = InRect.Height();
465 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
466 Вызывает Texture->GetD3D11Texture2D()->GetDesc(&TextureDesc)
468 Объявляет — uint32 BytesPerPixel = D3D11RT_ComputeBytesPerPixel(TextureDesc.Format);
470 Объявляет — const uint32 NumSamples = TextureDesc.SampleDesc.Count;
473 Объявляет — D3D11_BOX Rect;
474 Записывает в Rect.left значение InRect.Min.X
475 Записывает в Rect.top значение InRect.Min.Y
476 Записывает в Rect.right значение InRect.Max.X
477 Записывает в Rect.bottom значение InRect.Max.Y
478 Записывает в Rect.back значение 1
479 Записывает в Rect.front значение 0
482 Объявляет — D3D11_TEXTURE2D_DESC NonMSAADesc;
483 Вызывает ZeroMemory( &NonMSAADesc, sizeof( D3D11_TEXTURE2D_DESC ) )
484 Записывает в NonMSAADesc.Width значение SizeX
485 Записывает в NonMSAADesc.Height значение SizeY
486 Записывает в NonMSAADesc.MipLevels значение 1
487 Записывает в NonMSAADesc.ArraySize значение 1
488 Записывает в NonMSAADesc.Format значение TextureDesc.Format
489 Записывает в NonMSAADesc.SampleDesc.Count значение 1
490 Записывает в NonMSAADesc.SampleDesc.Quality значение 0
491 Записывает в NonMSAADesc.Usage значение D3D11_USAGE_DEFAULT
492 Записывает в NonMSAADesc.BindFlags значение D3D11_BIND_RENDER_TARGET
493 Записывает в NonMSAADesc.CPUAccessFlags значение 0
494 Записывает в NonMSAADesc.MiscFlags значение 0
495 Объявляет — TRefCountPtr<ID3D11Texture2D> NonMSAATexture2D;
496 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateTexture2D(&NonMSAADesc,NULL,NonMSAATexture2D.GetInitReference()), Direct3DDevice)
498 Объявляет — TRefCountPtr<ID3D11RenderTargetView> NonMSAARTV;
499 Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
500 Вызывает FMemory::Memset(&RTVDesc,0,sizeof(RTVDesc))
503 Записывает в RTVDesc.Format значение ConvertTypelessToUnorm(NonMSAADesc.Format)
505 Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2D
506 Записывает в RTVDesc.Texture2D.MipSlice значение 0
507 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateRenderTargetView(NonMSAATexture2D,&RTVDesc,NonMSAARTV.GetInitReference()), Direct3DDevice)
510 Объявляет — TRefCountPtr<ID3D11Texture2D> StagingTexture2D;
511 Объявляет — D3D11_TEXTURE2D_DESC StagingDesc;
512 Вызывает ZeroMemory( &StagingDesc, sizeof( D3D11_TEXTURE2D_DESC ) )
513 Записывает в StagingDesc.Width значение SizeX
514 Записывает в StagingDesc.Height значение SizeY
515 Записывает в StagingDesc.MipLevels значение 1
516 Записывает в StagingDesc.ArraySize значение 1
517 Записывает в StagingDesc.Format значение TextureDesc.Format
518 Записывает в StagingDesc.SampleDesc.Count значение 1
519 Записывает в StagingDesc.SampleDesc.Quality значение 0
520 Записывает в StagingDesc.Usage значение D3D11_USAGE_STAGING
521 Записывает в StagingDesc.BindFlags значение 0
522 Записывает в StagingDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_READ
523 Записывает в StagingDesc.MiscFlags значение 0
524 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateTexture2D(&StagingDesc,NULL,StagingTexture2D.GetInitReference()), Direct3DDevice)
527 Объявляет — uint32 Subresource = 0;
528 Если (TextureDesc.MiscFlags == D3D11_RESOURCE_MISC_TEXTURECUBE)
530   Объявляет — uint32 D3DFace = GetD3D11CubeFace(InFlags.GetCubeFace());
531   Записывает в Subresource значение D3D11CalcSubresource(InFlags.GetMip(), InFlags.GetArrayIndex() * 6 + D3DFace, TextureRHI->GetNumMips())
533 Иначе
535   Объявляет — const bool bIsTextureArray = Texture->GetDesc().IsTextureArray();
536   Записывает в Subresource значение D3D11CalcSubresource(InFlags.GetMip(), bIsTextureArray ? InFlags.GetArrayIndex() : 0, TextureRHI->GetNumMips())
540 Вызывает OutData.SetNumUninitialized(SizeX * SizeY * NumSamples * BytesPerPixel)
543 Цикл — for(uint32 SampleIndex = 0;SampleIndex < NumSamples;++SampleIndex)
546   Вызывает ResolveTextureUsingShader<FResolveSingleSamplePS>( this, Texture, NULL, NonMSAARTV, NULL, NonMSAADesc, FResolveRect(InRect.Min.X, InRect.Min.Y, InRect.Max.X, InRect.Max.Y), FResolveRect(0,0,SizeX,SizeY), SampleIndex )
559   Вызывает Direct3DDeviceIMContext->CopySubresourceRegion(StagingTexture2D,0,0,0,0,NonMSAATexture2D,Subresource,&Rect)
562   Объявляет — D3D11_MAPPED_SUBRESOURCE LockedRect;
563   Вызывает VERIFYD3D11RESULT_EX(Direct3DDeviceIMContext->Map(StagingTexture2D,0,D3D11_MAP_READ,0,&LockedRect), Direct3DDevice)
566   Цикл — for(int32 Y = InRect.Min.Y; Y < InRect.Max.Y; Y++)
568     Объявляет — uint8* SrcPtr = (uint8*)LockedRect.pData + (Y - InRect.Min.Y) * LockedRect.RowPitch + InRect.Min.X * BytesPerPixel;
569     Объявляет — uint8* DestPtr = &OutData[(Y - InRect.Min.Y) * SizeX * NumSamples * BytesPerPixel + SampleIndex * BytesPerPixel];
571     Цикл — for(int32 X = InRect.Min.X; X < InRect.Max.X; X++)
573       Цикл — for(uint32 i = 0; i < BytesPerPixel; ++i)
575         Записывает в *DestPtr++ значение *SrcPtr++
578       Обновляет DestPtr операцией += с (NumSamples - 1) * BytesPerPixel
582   Вызывает Direct3DDeviceIMContext->Unmap(StagingTexture2D,0)
```

<a id="sym-1604108"></a>

## FD3D11DynamicRHI::RHIMapStagingSurface

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 586 · function

```
void FD3D11DynamicRHI::RHIMapStagingSurface(FRHITexture * TextureRHI,FRHIGPUFence * FenceRHI,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex)
```

AST · строки 586–601

```
588 Объявляет — ID3D11Resource* Resource = ResourceCast(TextureRHI)->GetResource();
590 Объявляет — DXGI_FORMAT Format = (DXGI_FORMAT)GPixelFormats[TextureRHI->GetDesc().Format].PlatformFormat;
591 Объявляет — uint32 BytesPerPixel = D3D11RT_ComputeBytesPerPixel(Format);
593 Объявляет — D3D11_MAPPED_SUBRESOURCE LockedRect;
594 Вызывает VERIFYD3D11RESULT_EX(Direct3DDeviceIMContext->Map(Resource, 0, D3D11_MAP_READ, 0, &LockedRect), Direct3DDevice)
596 Записывает в OutData значение LockedRect.pData
597 Записывает в OutWidth значение LockedRect.RowPitch / BytesPerPixel
598 Записывает в OutHeight значение LockedRect.DepthPitch / LockedRect.RowPitch
600 Вызывает check(OutData)
```

<a id="sym-1604109"></a>

## FD3D11DynamicRHI::RHIUnmapStagingSurface

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 603 · function

```
void FD3D11DynamicRHI::RHIUnmapStagingSurface(FRHITexture * TextureRHI,uint32 GPUIndex)
```

AST · строки 603–607

```
605 Объявляет — ID3D11Resource* Resource = ResourceCast(TextureRHI)->GetResource();
606 Вызывает Direct3DDeviceIMContext->Unmap(Resource, 0)
```

<a id="sym-1604110"></a>

## FD3D11DynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 609 · function

```
void FD3D11DynamicRHI::RHIReadSurfaceFloatData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 609–686

```
611 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
613 Объявляет — uint32 SizeX = InRect.Width();
614 Объявляет — uint32 SizeY = InRect.Height();
617 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
618 Вызывает Texture->GetD3D11Texture2D()->GetDesc(&TextureDesc)
621 Если ( ! ensure(TextureDesc.Format == GPixelFormats[PF_FloatRGBA].PlatformFormat) )
623   Вызывает checkf(0, TEXT("Unsupported surface format!"))
624   Вызывает OutData.Empty()
625   Завершает вызов без значения
629 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
632 Объявляет — D3D11_BOX Rect;
633 Записывает в Rect.left значение InRect.Min.X
634 Записывает в Rect.top значение InRect.Min.Y
635 Записывает в Rect.right значение InRect.Max.X
636 Записывает в Rect.bottom значение InRect.Max.Y
637 Записывает в Rect.back значение 1
638 Записывает в Rect.front значение 0
641 Объявляет — D3D11_TEXTURE2D_DESC Desc;
642 Вызывает ZeroMemory( &Desc, sizeof( D3D11_TEXTURE2D_DESC ) )
643 Записывает в Desc.Width значение SizeX
644 Записывает в Desc.Height значение SizeY
645 Записывает в Desc.MipLevels значение 1
646 Записывает в Desc.ArraySize значение 1
647 Записывает в Desc.Format значение TextureDesc.Format
648 Записывает в Desc.SampleDesc.Count значение 1
649 Записывает в Desc.SampleDesc.Quality значение 0
650 Записывает в Desc.Usage значение D3D11_USAGE_STAGING
651 Записывает в Desc.BindFlags значение 0
652 Записывает в Desc.CPUAccessFlags значение D3D11_CPU_ACCESS_READ
653 Записывает в Desc.MiscFlags значение 0
654 Объявляет — TRefCountPtr<ID3D11Texture2D> TempTexture2D;
655 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateTexture2D(&Desc,NULL,TempTexture2D.GetInitReference()), Direct3DDevice)
658 Объявляет — uint32 Subresource = 0;
659 Если ( TextureDesc.MiscFlags == D3D11_RESOURCE_MISC_TEXTURECUBE )
661   Объявляет — uint32 D3DFace = GetD3D11CubeFace(CubeFace);
662   Записывает в Subresource значение D3D11CalcSubresource(MipIndex, ArrayIndex * 6 + D3DFace, TextureDesc.MipLevels)
664 Иначе
666   Объявляет — const bool bIsTextureArray = TextureRHI->GetTexture2DArray() != nullptr;
667   Записывает в Subresource значение D3D11CalcSubresource(MipIndex, bIsTextureArray ? ArrayIndex : 0, TextureDesc.MipLevels)
669 Вызывает Direct3DDeviceIMContext->CopySubresourceRegion(TempTexture2D,0,0,0,0,Texture->GetResource(),Subresource,&Rect)
672 Объявляет — D3D11_MAPPED_SUBRESOURCE LockedRect;
673 Вызывает VERIFYD3D11RESULT_EX(Direct3DDeviceIMContext->Map(TempTexture2D,0,D3D11_MAP_READ,0,&LockedRect), Direct3DDevice)
675 Цикл — for(int32 Y = InRect.Min.Y; Y < InRect.Max.Y; Y++)
677   Объявляет — FFloat16Color* SrcPtr = (FFloat16Color*)((uint8*)LockedRect.pData + (Y - InRect.Min.Y) * LockedRect.RowPitch);
678   Объявляет — int32 Index = (Y - InRect.Min.Y) * SizeX;
679   Вызывает check(Index + ((int32)SizeX - 1) < OutData.Num())
680   Объявляет — FFloat16Color* DestColor = &OutData[Index];
681   Объявляет — FFloat16* DestPtr = (FFloat16*)(DestColor);
682   Вызывает FMemory::Memcpy(DestPtr,SrcPtr,SizeX * sizeof(FFloat16) * 4)
685 Вызывает Direct3DDeviceIMContext->Unmap(TempTexture2D,0)
```

<a id="sym-1604111"></a>

## FD3D11DynamicRHI::RHIReadSurfaceData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 688 · function

```
void FD3D11DynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 688–731

```
690 Объявляет — TArray<uint8> OutDataRaw;
692 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
695 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
696 Вызывает Texture->GetD3D11Texture2D()->GetDesc(&TextureDesc)
698 Вызывает check(TextureDesc.SampleDesc.Count >= 1)
700 Если (TextureDesc.SampleDesc.Count == 1)
702   Вызывает ReadSurfaceDataNoMSAARaw(TextureRHI, InRect, OutDataRaw, InFlags)
704 Иначе
706   Вызывает ReadSurfaceDataMSAARaw(TextureRHI, InRect, OutDataRaw, InFlags)
709 Объявляет — const uint32 SizeX = InRect.Width() * TextureDesc.SampleDesc.Count;
710 Объявляет — const uint32 SizeY = InRect.Height();
713 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
715 Объявляет — uint32 BytesPerPixel = D3D11RT_ComputeBytesPerPixel(TextureDesc.Format);
716 Объявляет — uint32 SrcPitch = SizeX * BytesPerPixel;
717 Объявляет — EPixelFormat Format = TextureRHI->GetFormat();
719 Вызывает check( ConvertTypelessToUnorm((DXGI_FORMAT)GPixelFormats[Format].PlatformFormat) == ConvertTypelessToUnorm(TextureDesc.Format) )
724 Вызывает check( GPixelFormats[Format].BlockBytes == D3D11RT_ComputeBytesPerPixel(TextureDesc.Format) )
726 Если ( ! ConvertRAWSurfaceDataToFLinearColor(Format, SizeX, SizeY, OutDataRaw.GetData(), SrcPitch, OutData.GetData(), InFlags) )
728   Вызывает checkf(0, TEXT("Unsupported surface format!"))
729   Вызывает OutData.Empty()
```

<a id="sym-1604112"></a>

## FD3D11DynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 733 · function

```
void FD3D11DynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * TextureRHI,FIntRect InRect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

AST · строки 733–848

```
735 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
737 Объявляет — uint32 SizeX = InRect.Width();
738 Объявляет — uint32 SizeY = InRect.Height();
739 Объявляет — uint32 SizeZ = ZMinMax.Y - ZMinMax.X;
742 Объявляет — D3D11_TEXTURE3D_DESC TextureDesc;
743 Вызывает Texture->GetD3D11Texture3D()->GetDesc(&TextureDesc)
745 Объявляет — bool bIsRGBAFmt = TextureDesc.Format == GPixelFormats[PF_FloatRGBA].PlatformFormat;
746 Объявляет — bool bIsR16FFmt = TextureDesc.Format == GPixelFormats[PF_R16F].PlatformFormat;
747 Объявляет — bool bIsR32FFmt = TextureDesc.Format == GPixelFormats[PF_R32_FLOAT].PlatformFormat;
748 Если ( ! ensure(bIsRGBAFmt || bIsR16FFmt || bIsR32FFmt) )
750   Вызывает OutData.Empty()
751   Завершает вызов без значения
755 Вызывает OutData.SetNumUninitialized(SizeX * SizeY * SizeZ)
758 Объявляет — D3D11_BOX Rect;
759 Записывает в Rect.left значение InRect.Min.X
760 Записывает в Rect.top значение InRect.Min.Y
761 Записывает в Rect.right значение InRect.Max.X
762 Записывает в Rect.bottom значение InRect.Max.Y
763 Записывает в Rect.back значение ZMinMax.Y
764 Записывает в Rect.front значение ZMinMax.X
767 Объявляет — D3D11_TEXTURE3D_DESC Desc;
768 Вызывает ZeroMemory( &Desc, sizeof( D3D11_TEXTURE3D_DESC ) )
769 Записывает в Desc.Width значение SizeX
770 Записывает в Desc.Height значение SizeY
771 Записывает в Desc.Depth значение SizeZ
772 Записывает в Desc.MipLevels значение 1
773 Записывает в Desc.Format значение TextureDesc.Format
774 Записывает в Desc.Usage значение D3D11_USAGE_STAGING
775 Записывает в Desc.BindFlags значение 0
776 Записывает в Desc.CPUAccessFlags значение D3D11_CPU_ACCESS_READ
777 Записывает в Desc.MiscFlags значение 0
778 Объявляет — TRefCountPtr<ID3D11Texture3D> TempTexture3D;
779 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateTexture3D(&Desc,NULL,TempTexture3D.GetInitReference()), Direct3DDevice)
782 Объявляет — uint32 Subresource = 0;
783 Вызывает Direct3DDeviceIMContext->CopySubresourceRegion(TempTexture3D,0,0,0,0,Texture->GetResource(),Subresource,&Rect)
786 Объявляет — D3D11_MAPPED_SUBRESOURCE LockedRect;
787 Вызывает VERIFYD3D11RESULT_EX(Direct3DDeviceIMContext->Map(TempTexture3D,0,D3D11_MAP_READ,0,&LockedRect), Direct3DDevice)
790 Если (bIsRGBAFmt)
793   Цикл — for (int32 Z = ZMinMax.X; Z < ZMinMax.Y; ++Z)
795     Цикл — for (int32 Y = InRect.Min.Y; Y < InRect.Max.Y; ++Y)
797       Объявляет — const FFloat16Color* SrcPtr = (const FFloat16Color*)((const uint8*)LockedRect.pData + (Y - InRect.Min.Y) * LockedRect.RowPitch + (Z - ZMinMax.X) * LockedRect.DepthPitch);
798       Объявляет — int32 Index = (Y - InRect.Min.Y) * SizeX + (Z - ZMinMax.X) * SizeX * SizeY;
799       Вызывает check(Index < OutData.Num())
800       Объявляет — FFloat16Color* DestPtr = &OutData[Index];
801       Вызывает FMemory::Memcpy(DestPtr, SrcPtr, SizeX * sizeof(FFloat16Color))
805 Иначе
805   Если (bIsR16FFmt)
808     Цикл — for (int32 Z = ZMinMax.X; Z < ZMinMax.Y; ++Z)
810       Цикл — for (int32 Y = InRect.Min.Y; Y < InRect.Max.Y; ++Y)
812         Объявляет — const FFloat16* SrcPtr = (const FFloat16*)((const uint8*)LockedRect.pData + (Y - InRect.Min.Y) * LockedRect.RowPitch + (Z - ZMinMax.X) * LockedRect.DepthPitch);
813         Цикл — for (int32 X = InRect.Min.X; X < InRect.Max.X; ++X)
815           Объявляет — int32 Index = (Y - InRect.Min.Y) * SizeX + (Z - ZMinMax.X) * SizeX * SizeY + X;
816           Вызывает check(Index < OutData.Num())
817           Записывает в OutData[Index].R значение SrcPtr[X]
818           Записывает в OutData[Index].A значение FFloat16(1.0f)
823   Иначе
823     Если (bIsR32FFmt)
826       Цикл — for (int32 Z = ZMinMax.X; Z < ZMinMax.Y; ++Z)
828         Цикл — for (int32 Y = InRect.Min.Y; Y < InRect.Max.Y; ++Y)
830           Объявляет — const float* SrcPtr = (const float*)((const uint8*)LockedRect.pData + (Y - InRect.Min.Y) * LockedRect.RowPitch + (Z - ZMinMax.X) * LockedRect.DepthPitch);
831           Цикл — for (int32 X = InRect.Min.X; X < InRect.Max.X; ++X)
833             Объявляет — int32 Index = (Y - InRect.Min.Y) * SizeX + (Z - ZMinMax.X) * SizeX * SizeY + X;
834             Вызывает check(Index < OutData.Num())
835             Записывает в OutData[Index].R значение FFloat16(SrcPtr[X])
836             Записывает в OutData[Index].A значение FFloat16(1.0f)
841     Иначе
844       Вызывает check(0)
847 Вызывает Direct3DDeviceIMContext->Unmap(TempTexture3D,0)
```

<a id="sym-1604113"></a>

## FD3D11DynamicRHI::RHIBeginRenderPass

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 850 · function

```
void FD3D11DynamicRHI::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 850–857

```
852 Объявляет — FRHISetRenderTargetsInfo RTInfo;
853 Вызывает InInfo.ConvertToRenderTargetsInfo(RTInfo)
854 Вызывает SetRenderTargetsAndClear(RTInfo)
856 Записывает в RenderPassInfo значение InInfo
```

<a id="sym-1604114"></a>

## FD3D11DynamicRHI::RHIEndRenderPass

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 859 · function

```
void FD3D11DynamicRHI::RHIEndRenderPass()
```

AST · строки 859–869

```
861 Вызывает UE::RHICore::ResolveRenderPassTargets(RenderPassInfo, [this](UE::RHICore::FResolveTextureInfo Info) { ResolveTexture(Info); })
866 Объявляет — FRHIRenderTargetView RTV(nullptr, ERenderTargetLoadAction::ENoAction);
867 Объявляет — FRHIDepthRenderTargetView DepthRTV(nullptr, ERenderTargetLoadAction::ENoAction, ERenderTargetStoreAction::ENoAction);
868 Вызывает SetRenderTargets(1, &RTV, &DepthRTV)
```

<a id="sym-1604115"></a>

## FD3D11DynamicRHI::RHIEndRenderPass::__anonc6c89c400502

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 862 · function

```
FD3D11DynamicRHI::RHIEndRenderPass::__anonc6c89c400502(UE::RHICore::FResolveTextureInfo Info)
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — [this]
863 Вызывает ResolveTexture(Info)
```

<a id="sym-1604116"></a>

## FD3D11DynamicRHI::ResolveTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11RenderTarget.cpp, строка 871 · function

```
void FD3D11DynamicRHI::ResolveTexture(UE::RHICore::FResolveTextureInfo Info)
```

AST · строки 871–917

```
873 Объявляет — FD3D11Texture* SourceTexture = ResourceCast(Info.SourceTexture);
874 Объявляет — const FRHITextureDesc& SourceDesc = SourceTexture->GetDesc();
876 Объявляет — FD3D11Texture* DestTexture = ResourceCast(Info.DestTexture);
877 Объявляет — const FRHITextureDesc& DestDesc = DestTexture->GetDesc();
879 Если (SourceDesc.Format == PF_DepthStencil)
881   Объявляет — D3D11_TEXTURE2D_DESC ResolveTargetDesc;
882   Вызывает DestTexture->GetD3D11Texture2D()->GetDesc(&ResolveTargetDesc)
884   Вызывает ResolveTextureUsingShader<FResolveDepthPS>( this, SourceTexture, DestTexture, DestTexture->GetRenderTargetView(0, -1), DestTexture->GetDepthStencilView(FExclusiveDepthStencil::DepthWrite_StencilWrite), ResolveTargetDesc, GetDefaultRect(Info.ResolveRect, SourceDesc.Extent.X, SourceDesc.Extent.Y), GetDefaultRect(Info.ResolveRect, DestDesc.Extent.X, DestDesc.Extent.Y), FDummyResolveParameter() )
896 Иначе
898   Объявляет — const DXGI_FORMAT DestFormatTypeless = ConvertTypelessToUnorm((DXGI_FORMAT)GPixelFormats[DestDesc.Format].PlatformFormat);
900   Объявляет — int32 ArraySliceBegin = Info.ArraySlice;
901   Объявляет — int32 ArraySliceEnd = Info.ArraySlice + 1;
903   Если (Info.ArraySlice < 0)
905     Записывает в ArraySliceBegin значение 0
906     Записывает в ArraySliceEnd значение SourceDesc.ArraySize
909   Цикл — for (int32 ArraySlice = ArraySliceBegin; ArraySlice < ArraySliceEnd; ArraySlice++)
911     Объявляет — int32 DestSubresource = D3D11CalcSubresource(Info.MipLevel, ArraySlice, DestDesc.NumMips);
912     Объявляет — int32 SourceSubresource = D3D11CalcSubresource(Info.MipLevel, ArraySlice, SourceDesc.NumMips);
914     Вызывает Direct3DDeviceIMContext->ResolveSubresource(DestTexture->GetResource(), DestSubresource, SourceTexture->GetResource(), SourceSubresource, DestFormatTypeless)
```

<a id="sym-1604117"></a>

## FD3D11ViewableResource::UpdateLinkedViews

Source/Runtime/Windows/D3D11RHI/Private/D3D11SRV.cpp, строка 5 · function

```
void FD3D11ViewableResource::UpdateLinkedViews()
```

AST · строки 5–11

```
7 Цикл — for (FD3D11View* LinkedView = LinkedViews; LinkedView; LinkedView = LinkedView->Next())
9   Вызывает LinkedView->UpdateView()
```

<a id="sym-1604118"></a>

## FD3D11ShaderResourceView::FD3D11ShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11SRV.cpp, строка 19 · function

```
FD3D11ShaderResourceView::FD3D11ShaderResourceView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 19–27

```
20 Инициализирует — : FRHIShaderResourceView(Resource, ViewDesc)
22 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase&) { LinkHead(GetBaseResource()->LinkedViews); UpdateView(); })
```

<a id="sym-1604119"></a>

## FD3D11ShaderResourceView::FD3D11ShaderResourceView::__anon097225b40102

Source/Runtime/Windows/D3D11RHI/Private/D3D11SRV.cpp, строка 23 · function

```
FD3D11ShaderResourceView::FD3D11ShaderResourceView::__anon097225b40102(FRHICommandListBase&)
```

Лямбда AST · строки 23–26

```
22 Захват лямбды — [this]
24 Вызывает LinkHead(GetBaseResource()->LinkedViews)
25 Вызывает UpdateView()
```

<a id="sym-1604120"></a>

## FD3D11ShaderResourceView::UpdateView

Source/Runtime/Windows/D3D11RHI/Private/D3D11SRV.cpp, строка 29 · function

```
void FD3D11ShaderResourceView::UpdateView()
```

AST · строки 29–142

```
31 Объявляет — ID3D11Resource* D3DResource = nullptr;
32 Объявляет — D3D11_SHADER_RESOURCE_VIEW_DESC SRVDesc = {};
34 Если (IsBuffer())
36   Объявляет — FD3D11Buffer* Buffer = FD3D11DynamicRHI::ResourceCast(GetBuffer());
37   Объявляет — auto const Info = ViewDesc.Buffer.SRV.GetViewInfo(Buffer);
39   Если (!Info.bNullView)
41     Записывает в D3DResource значение Buffer->Resource
42     Записывает в SRVDesc.Format значение UE::DXGIUtilities::FindShaderResourceFormat(DXGI_FORMAT(GPixelFormats[Info.Format].PlatformFormat), false)
44     Выбор ветви — switch (Info.BufferType)
46       Ветка FRHIViewDesc::EBufferType::Typed
47       Ветка FRHIViewDesc::EBufferType::Structured
48         Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_BUFFER
49         Записывает в SRVDesc.Buffer.FirstElement значение Info.OffsetInBytes / Info.StrideInBytes
50         Записывает в SRVDesc.Buffer.NumElements значение Info.NumElements
51         Выходит из ближайшего цикла или switch — break;
53       Ветка FRHIViewDesc::EBufferType::Raw
54         Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_BUFFEREX
55         Записывает в SRVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
56         Записывает в SRVDesc.BufferEx.FirstElement значение Info.OffsetInBytes / Info.StrideInBytes
57         Записывает в SRVDesc.BufferEx.NumElements значение Info.NumElements
58         Записывает в SRVDesc.BufferEx.Flags значение D3D11_BUFFEREX_SRV_FLAG_RAW
59         Выходит из ближайшего цикла или switch — break;
61       Ветка default
62         Вызывает checkNoEntry()
63         Выходит из ближайшего цикла или switch — break;
67 Иначе
69   Объявляет — FD3D11Texture* Texture = FD3D11DynamicRHI::ResourceCast(GetTexture());
70   Записывает в D3DResource значение Texture->GetResource()
72   Объявляет — FRHITextureDesc const& TextureDesc = Texture->GetDesc();
73   Объявляет — auto const Info = ViewDesc.Texture.SRV.GetViewInfo(Texture);
75   Записывает в SRVDesc.Format значение UE::DXGIUtilities::FindShaderResourceFormat(DXGI_FORMAT(GPixelFormats[Info.Format].PlatformFormat), Info.bSRGB)
77   Объявляет — FRHIViewDesc::EDimension ViewDimension = UE::RHICore::AdjustViewInfoDimensionForNarrowing(Info, TextureDesc);
78   Выбор ветви — switch (ViewDimension)
80     Ветка FRHIViewDesc::EDimension::Texture2D
81       Если (TextureDesc.NumSamples > 1)
83         Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DMS
85       Иначе
87         Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2D
88         Записывает в SRVDesc.Texture2D.MostDetailedMip значение Info.MipRange.First
89         Записывает в SRVDesc.Texture2D.MipLevels значение Info.MipRange.Num
91       Выходит из ближайшего цикла или switch — break;
93     Ветка FRHIViewDesc::EDimension::Texture2DArray
94       Если (TextureDesc.NumSamples > 1)
96         Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY
97         Записывает в SRVDesc.Texture2DMSArray.FirstArraySlice значение Info.ArrayRange.First
98         Записывает в SRVDesc.Texture2DMSArray.ArraySize значение Info.ArrayRange.Num
100       Иначе
102         Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DARRAY
103         Записывает в SRVDesc.Texture2DArray.FirstArraySlice значение Info.ArrayRange.First
104         Записывает в SRVDesc.Texture2DArray.ArraySize значение Info.ArrayRange.Num
105         Записывает в SRVDesc.Texture2DArray.MostDetailedMip значение Info.MipRange.First
106         Записывает в SRVDesc.Texture2DArray.MipLevels значение Info.MipRange.Num
108       Выходит из ближайшего цикла или switch — break;
110     Ветка FRHIViewDesc::EDimension::Texture3D
111       Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE3D
112       Записывает в SRVDesc.Texture3D.MostDetailedMip значение Info.MipRange.First
113       Записывает в SRVDesc.Texture3D.MipLevels значение Info.MipRange.Num
114       Выходит из ближайшего цикла или switch — break;
116     Ветка FRHIViewDesc::EDimension::TextureCube
117       Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURECUBE
118       Записывает в SRVDesc.TextureCube.MostDetailedMip значение Info.MipRange.First
119       Записывает в SRVDesc.TextureCube.MipLevels значение Info.MipRange.Num
120       Выходит из ближайшего цикла или switch — break;
122     Ветка FRHIViewDesc::EDimension::TextureCubeArray
123       Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURECUBEARRAY
124       Записывает в SRVDesc.TextureCubeArray.MostDetailedMip значение Info.MipRange.First
125       Записывает в SRVDesc.TextureCubeArray.MipLevels значение Info.MipRange.Num
126       Записывает в SRVDesc.TextureCubeArray.First2DArrayFace значение Info.ArrayRange.First * 6
127       Записывает в SRVDesc.TextureCubeArray.NumCubes значение Info.ArrayRange.Num
128       Выходит из ближайшего цикла или switch — break;
130     Ветка default
131       Вызывает checkNoEntry()
132       Выходит из ближайшего цикла или switch — break;
136 Записывает в View значение nullptr
137 Если (D3DResource)
139   Объявляет — ID3D11Device* Device = FD3D11DynamicRHI::Get().GetDevice();
140   Вызывает VERIFYD3D11RESULT_EX(Device->CreateShaderResourceView(D3DResource, &SRVDesc, View.GetInitReference()), Device)
```

<a id="sym-1604121"></a>

## FD3D11ShaderResourceView::GetBaseResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11SRV.cpp, строка 144 · function

```
FD3D11ViewableResource * FD3D11ShaderResourceView::GetBaseResource() const
```

AST · строки 144–149

```
146 Возвращает IsBuffer() ? static_cast<FD3D11ViewableResource*>(FD3D11DynamicRHI::ResourceCast(GetBuffer())) : static_cast<FD3D11ViewableResource*>(FD3D11DynamicRHI::ResourceCast(GetTexture()))
```

<a id="sym-1604122"></a>

## FD3D11DynamicRHI::RHICreateShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11SRV.cpp, строка 159 · function

```
FShaderResourceViewRHIRef FD3D11DynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 159–162

```
161 Возвращает new FD3D11ShaderResourceView(RHICmdList, Resource, ViewDesc)
```

<a id="sym-1604123"></a>

## ReadShaderOptionalData

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 16 · function

```
void ReadShaderOptionalData(FShaderCodeReader & InShaderCode,TShaderType & OutShader)
```

AST · строки 16–59

```
18 Объявляет — auto PackedResourceCounts = InShaderCode.FindOptionalData<FShaderCodePackedResourceCounts>();
19 Вызывает check(PackedResourceCounts)
21 Записывает в OutShader.UAVMask значение 0
22 Если (auto ResourceMasks = InShaderCode.FindOptionalData<FShaderCodeResourceMasks>())
24   Записывает в OutShader.UAVMask значение ResourceMasks->UAVMask
27 Записывает в OutShader.bShaderNeedsGlobalConstantBuffer значение EnumHasAnyFlags(PackedResourceCounts->UsageFlags, EShaderResourceUsageFlags::GlobalUniformBuffer)
28 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
29   Записывает в OutShader.Debug.ShaderName значение InShaderCode.FindOptionalData(FShaderCodeName::Key)
31   Объявляет — int32 UniformBufferTableSize = 0;
32   Объявляет — const uint8* UniformBufferData = InShaderCode.FindOptionalDataAndSize(FShaderCodeUniformBuffers::Key, UniformBufferTableSize);
33   Если (UniformBufferData && UniformBufferTableSize > 0)
35     Объявляет — FBufferReader UBReader((void*)UniformBufferData, UniformBufferTableSize, false);
36     Объявляет — TArray<FString> Names;
37     Операция — UBReader << Names
38     Вызывает check(OutShader.Debug.UniformBufferNames.Num() == 0)
39     Цикл — for (int32 Index = 0; Index < Names.Num(); ++Index)
41       Вызывает OutShader.Debug.UniformBufferNames.Add(FName(*Names[Index]))
45 Объявляет — int32 VendorExtensionTableSize = 0;
46 Объявляет — auto* VendorExtensionData = InShaderCode.FindOptionalDataAndSize(FShaderCodeVendorExtension::Key, VendorExtensionTableSize);
47 Если (VendorExtensionData && VendorExtensionTableSize > 0)
49   Объявляет — FBufferReader Ar((void*)VendorExtensionData, VendorExtensionTableSize, false);
50   Операция — Ar << OutShader.VendorExtensions
52 Записывает в OutShader.bShaderNeedsGlobalConstantBuffer значение EnumHasAnyFlags(PackedResourceCounts->UsageFlags, EShaderResourceUsageFlags::GlobalUniformBuffer)
54 Объявляет — int32 IsSm6ShaderSize = 1;
55 Объявляет — const uint8* IsSm6Shader = InShaderCode.FindOptionalData(EShaderOptionalDataKey::ShaderModel6, IsSm6ShaderSize);
56 Записывает в OutShader.bIsSm6Shader значение IsSm6Shader && IsSm6ShaderSize && *IsSm6Shader
58 Вызывает UE::RHICore::SetupShaderCodeValidationData(&OutShader, InShaderCode)
```

<a id="sym-1604124"></a>

## ApplyVendorExtensions

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 61 · function

```
bool ApplyVendorExtensions(ID3D11Device * Direct3DDevice,EShaderFrequency Frequency,const FD3D11ShaderData * ShaderData,bool & OutNeedsReset)
```

AST · строки 61–110

```
63 Если (ShaderData->bIsSm6Shader)
65   Возвращает false
68 Объявляет — bool IsValidHardwareExtension = true;
70 Перебор — for (const FShaderCodeVendorExtension& Extension : ShaderData->VendorExtensions)
72   Если (Extension.VendorId == EGpuVendorId::Nvidia)
74     Если (!IsRHIDeviceNVIDIA())
76       Записывает в IsValidHardwareExtension значение false
77       Выходит из ближайшего цикла или switch — break;
80     Ветка препроцессора — #if WITH_NVAPI
82       Если (Extension.Parameter.Type == EShaderParameterType::UAV)
84         Вызывает NvAPI_D3D11_SetNvShaderExtnSlot(Direct3DDevice, Extension.Parameter.BaseIndex)
85         Записывает в OutNeedsReset значение true
89   Иначе
89     Если (Extension.VendorId == EGpuVendorId::Amd)
91       Если (!IsRHIDeviceAMD())
93         Записывает в IsValidHardwareExtension значение false
94         Выходит из ближайшего цикла или switch — break;
98     Иначе
98       Если (Extension.VendorId == EGpuVendorId::Intel)
100         Если (!IsRHIDeviceIntel())
102           Записывает в IsValidHardwareExtension значение false
103           Выходит из ближайшего цикла или switch — break;
109 Возвращает IsValidHardwareExtension
```

<a id="sym-1604125"></a>

## ResetVendorExtensions

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 112 · function

```
void ResetVendorExtensions(ID3D11Device * Direct3DDevice)
```

AST · строки 112–120

```
114 Ветка препроцессора — #if WITH_NVAPI
115   Если (IsRHIDeviceNVIDIA())
117     Вызывает NvAPI_D3D11_SetNvShaderExtnSlot(Direct3DDevice, ~uint32(0))
```

<a id="sym-1604126"></a>

## FD3D11DynamicRHI::RHICreateVertexShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 122 · function

```
FVertexShaderRHIRef FD3D11DynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 122–151

```
124 Объявляет — FShaderCodeReader ShaderCode(CreateShaderDesc.Code);
125 Объявляет — FD3D11VertexShader* Shader = new FD3D11VertexShader;
127 Объявляет — FMemoryReaderView Ar( CreateShaderDesc.Code, true );
128 Вызывает Shader->SerializeShaderResourceTable(Ar)
129 Объявляет — int32 Offset = Ar.Tell();
131 Объявляет — TArrayView<const uint8> ActualCode = ShaderCode.GetOffsetShaderCode(Offset);
133 Вызывает ReadShaderOptionalData(ShaderCode, *Shader)
135 Объявляет — bool bNeedsReset = false;
136 Если (ApplyVendorExtensions(Direct3DDevice, SF_Vertex, Shader, bNeedsReset))
138   Вызывает VERIFYD3D11SHADERRESULT(Direct3DDevice->CreateVertexShader(ActualCode.GetData(), ActualCode.Num(), nullptr, Shader->Resource.GetInitReference()), Shader, Direct3DDevice)
139   Если (bNeedsReset)
141     Вызывает ResetVendorExtensions(Direct3DDevice)
143   Вызывает UE::RHICore::InitStaticUniformBufferSlots(Shader)
147 Записывает в Shader->Code значение CreateShaderDesc.Code
148 Записывает в Shader->Offset значение Offset
150 Возвращает Shader
```

<a id="sym-1604127"></a>

## FD3D11DynamicRHI::RHICreateGeometryShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 153 · function

```
FGeometryShaderRHIRef FD3D11DynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 153–178

```
155 Объявляет — FShaderCodeReader ShaderCode(CreateShaderDesc.Code);
156 Объявляет — FD3D11GeometryShader* Shader = new FD3D11GeometryShader;
158 Объявляет — FMemoryReaderView Ar( CreateShaderDesc.Code, true );
159 Вызывает Shader->SerializeShaderResourceTable(Ar)
160 Объявляет — int32 Offset = Ar.Tell();
162 Объявляет — TArrayView<const uint8> ActualCode = ShaderCode.GetOffsetShaderCode(Offset);
164 Вызывает ReadShaderOptionalData(ShaderCode, *Shader)
166 Объявляет — bool bNeedsReset = false;
167 Если (ApplyVendorExtensions(Direct3DDevice, SF_Geometry, Shader, bNeedsReset))
169   Вызывает VERIFYD3D11SHADERRESULT(Direct3DDevice->CreateGeometryShader(ActualCode.GetData(), ActualCode.Num(), nullptr, Shader->Resource.GetInitReference()), Shader, Direct3DDevice)
170   Если (bNeedsReset)
172     Вызывает ResetVendorExtensions(Direct3DDevice)
174   Вызывает UE::RHICore::InitStaticUniformBufferSlots(Shader)
177 Возвращает Shader
```

<a id="sym-1604128"></a>

## FD3D11DynamicRHI::RHICreatePixelShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 180 · function

```
FPixelShaderRHIRef FD3D11DynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 180–205

```
182 Объявляет — FShaderCodeReader ShaderCode(CreateShaderDesc.Code);
183 Объявляет — FD3D11PixelShader* Shader = new FD3D11PixelShader;
185 Объявляет — FMemoryReaderView Ar( CreateShaderDesc.Code, true );
186 Вызывает Shader->SerializeShaderResourceTable(Ar)
187 Объявляет — int32 Offset = Ar.Tell();
189 Объявляет — TArrayView<const uint8> ActualCode = ShaderCode.GetOffsetShaderCode(Offset);
191 Вызывает ReadShaderOptionalData(ShaderCode, *Shader)
193 Объявляет — bool bNeedsReset = false;
194 Если (ApplyVendorExtensions(Direct3DDevice, SF_Pixel, Shader, bNeedsReset))
196   Вызывает VERIFYD3D11SHADERRESULT(Direct3DDevice->CreatePixelShader(ActualCode.GetData(), ActualCode.Num(), nullptr, Shader->Resource.GetInitReference()), Shader, Direct3DDevice)
197   Если (bNeedsReset)
199     Вызывает ResetVendorExtensions(Direct3DDevice)
201   Вызывает UE::RHICore::InitStaticUniformBufferSlots(Shader)
204 Возвращает Shader
```

<a id="sym-1604129"></a>

## FD3D11DynamicRHI::RHICreateComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 207 · function

```
FComputeShaderRHIRef FD3D11DynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 207–232

```
209 Объявляет — FShaderCodeReader ShaderCode(CreateShaderDesc.Code);
210 Объявляет — FD3D11ComputeShader* Shader = new FD3D11ComputeShader;
212 Объявляет — FMemoryReaderView Ar( CreateShaderDesc.Code, true );
213 Вызывает Shader->SerializeShaderResourceTable(Ar)
214 Объявляет — int32 Offset = Ar.Tell();
216 Объявляет — TArrayView<const uint8> ActualCode = ShaderCode.GetOffsetShaderCode(Offset);
218 Вызывает ReadShaderOptionalData(ShaderCode, *Shader)
220 Объявляет — bool bNeedsReset = false;
221 Если (ApplyVendorExtensions(Direct3DDevice, SF_Compute, Shader, bNeedsReset))
223   Вызывает VERIFYD3D11SHADERRESULT(Direct3DDevice->CreateComputeShader(ActualCode.GetData(), ActualCode.Num(), nullptr, Shader->Resource.GetInitReference()), Shader, Direct3DDevice)
224   Если (bNeedsReset)
226     Вызывает ResetVendorExtensions(Direct3DDevice)
228   Вызывает UE::RHICore::InitStaticUniformBufferSlots(Shader)
231 Возвращает Shader
```

<a id="sym-1604130"></a>

## FD3D11DynamicRHI::RHISetMultipleViewports

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 234 · function

```
void FD3D11DynamicRHI::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

AST · строки 234–243

```
236 Вызывает check(Count > 0)
237 Вызывает check(Data)
240 Объявляет — D3D11_VIEWPORT* D3DData = (D3D11_VIEWPORT*)Data;
242 Вызывает StateCache.SetViewports(Count, D3DData)
```

<a id="sym-1604131"></a>

## FD3D11BoundShaderState::FD3D11BoundShaderState

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 245 · function

```
FD3D11BoundShaderState::FD3D11BoundShaderState(FRHIVertexDeclaration * InVertexDeclarationRHI,FRHIVertexShader * InVertexShaderRHI,FRHIPixelShader * InPixelShaderRHI,FRHIGeometryShader * InGeometryShaderRHI,ID3D11Device * Direct3DDevice)
```

AST · строки 245–298

```
251 Инициализирует — : CacheLink(InVertexDeclarationRHI,InVertexShaderRHI,InPixelShaderRHI,InGeometryShaderRHI,this)
254 Вызывает INC_DWORD_STAT(STAT_D3D11NumBoundShaderState)
256 Объявляет — FD3D11VertexDeclaration* InVertexDeclaration = FD3D11DynamicRHI::ResourceCast(InVertexDeclarationRHI);
257 Объявляет — FD3D11VertexShader* InVertexShader = FD3D11DynamicRHI::ResourceCast(InVertexShaderRHI);
258 Объявляет — FD3D11PixelShader* InPixelShader = FD3D11DynamicRHI::ResourceCast(InPixelShaderRHI);
259 Объявляет — FD3D11GeometryShader* InGeometryShader = FD3D11DynamicRHI::ResourceCast(InGeometryShaderRHI);
262 Объявляет — D3D11_INPUT_ELEMENT_DESC NullInputElement;
263 Вызывает FMemory::Memzero(&NullInputElement,sizeof(D3D11_INPUT_ELEMENT_DESC))
265 Объявляет — FShaderCodeReader VertexShaderCode(InVertexShader->Code);
267 Если (InVertexDeclaration == nullptr)
269   Записывает в InputLayout значение nullptr
271 Иначе
273   Вызывает FMemory::Memcpy(StreamStrides, InVertexDeclaration->StreamStrides, sizeof(StreamStrides))
275   Вызывает VERIFYD3D11RESULT_EX( Direct3DDevice->CreateInputLayout( InVertexDeclaration && InVertexDeclaration->VertexElements.Num() ? InVertexDeclaration->VertexElements.GetData() : &NullInputElement, InVertexDeclaration ? InVertexDeclaration->VertexElements.Num() : 0, &InVertexShader->Code[ InVertexShader->Offset ], // TEMP ugly VertexShaderCode.GetActualShaderCodeSize() - InVertexShader->Offset, InputLayout.GetInitReference() ), Direct3DDevice )
287 Записывает в VertexShader значение InVertexShader->Resource
288 Записывает в PixelShader значение InPixelShader ? InPixelShader->Resource : nullptr
289 Записывает в GeometryShader значение InGeometryShader ? InGeometryShader->Resource : nullptr
291 Вызывает FMemory::Memzero(&bShaderNeedsGlobalConstantBuffer,sizeof(bShaderNeedsGlobalConstantBuffer))
293 Записывает в bShaderNeedsGlobalConstantBuffer[SF_Vertex] значение InVertexShader->bShaderNeedsGlobalConstantBuffer
294 Записывает в bShaderNeedsGlobalConstantBuffer[SF_Pixel] значение InPixelShader ? InPixelShader->bShaderNeedsGlobalConstantBuffer : false
295 Записывает в bShaderNeedsGlobalConstantBuffer[SF_Geometry] значение InGeometryShader ? InGeometryShader->bShaderNeedsGlobalConstantBuffer : false
297 Операция — static_assert(UE_ARRAY_COUNT(bShaderNeedsGlobalConstantBuffer) == SF_NumStandardFrequencies, "EShaderFrequency size should match with array count of bShaderNeedsGlobalConstantBuffer.");
```

<a id="sym-1604132"></a>

## FD3D11BoundShaderState::~FD3D11BoundShaderState

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 300 · function

```
FD3D11BoundShaderState::~FD3D11BoundShaderState()
```

Передаёт управление DEC_DWORD_STAT с аргументами STAT_D3D11NumBoundShaderState. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает DEC_DWORD_STAT(STAT_D3D11NumBoundShaderState)
```

<a id="sym-1604133"></a>

## FD3D11DynamicRHI::RHICreateBoundShaderState

Source/Runtime/Windows/D3D11RHI/Private/D3D11Shaders.cpp, строка 313 · function

```
FBoundShaderStateRHIRef FD3D11DynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclarationRHI,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,FRHIGeometryShader * GeometryShaderRHI)
```

AST · строки 313–343

```
320 Вызывает check(IsInRenderingThread() || IsInRHIThread())
322 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11CreateBoundShaderStateTime)
324 Вызывает checkf(GIsRHIInitialized && Direct3DDeviceIMContext,(TEXT("Bound shader state RHI resource was created without initializing Direct3D first")))
327 Объявляет — FCachedBoundShaderStateLink* CachedBoundShaderStateLink = GetCachedBoundShaderState( VertexDeclarationRHI, VertexShaderRHI, PixelShaderRHI, GeometryShaderRHI );
333 Если (CachedBoundShaderStateLink)
336   Возвращает CachedBoundShaderStateLink->BoundShaderState
338 Иначе
340   Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11NewBoundShaderStateTime)
341   Возвращает new FD3D11BoundShaderState(VertexDeclarationRHI,VertexShaderRHI,PixelShaderRHI,GeometryShaderRHI,Direct3DDevice)
```

<a id="sym-1604134"></a>

## EmptyD3DSamplerStateCache

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 17 · function

```
void EmptyD3DSamplerStateCache()
```

AST · строки 17–29

```
19 Объявляет — FScopeLock Lock(&GSamplerStateCacheCS);
21 Цикл — for (auto Iter = GSamplerStateCache.CreateIterator(); Iter; ++Iter )
23   Объявляет — auto* State = Iter.Value();
25   Вызывает State->Release()
28 Вызывает GSamplerStateCache.Empty()
```

<a id="sym-1604135"></a>

## TranslateAddressMode

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 31 · function

```
D3D11_TEXTURE_ADDRESS_MODE TranslateAddressMode(ESamplerAddressMode AddressMode)
```

AST · строки 31–40

```
33 Выбор ветви — switch(AddressMode)
35   Ветка AM_Clamp
35     Возвращает D3D11_TEXTURE_ADDRESS_CLAMP
36   Ветка AM_Mirror
36     Возвращает D3D11_TEXTURE_ADDRESS_MIRROR
37   Ветка AM_Border
37     Возвращает D3D11_TEXTURE_ADDRESS_BORDER
38   Ветка default
38     Возвращает D3D11_TEXTURE_ADDRESS_WRAP
39 Операция — ;
```

<a id="sym-1604136"></a>

## TranslateCullMode

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 42 · function

```
D3D11_CULL_MODE TranslateCullMode(ERasterizerCullMode CullMode)
```

AST · строки 42–50

```
44 Выбор ветви — switch(CullMode)
46   Ветка CM_CW
46     Возвращает D3D11_CULL_BACK
47   Ветка CM_CCW
47     Возвращает D3D11_CULL_FRONT
48   Ветка default
48     Возвращает D3D11_CULL_NONE
49 Операция — ;
```

<a id="sym-1604137"></a>

## TranslateFillMode

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 52 · function

```
D3D11_FILL_MODE TranslateFillMode(ERasterizerFillMode FillMode)
```

AST · строки 52–59

```
54 Выбор ветви — switch(FillMode)
56   Ветка FM_Wireframe
56     Возвращает D3D11_FILL_WIREFRAME
57   Ветка default
57     Возвращает D3D11_FILL_SOLID
58 Операция — ;
```

<a id="sym-1604138"></a>

## TranslateCompareFunction

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 61 · function

```
D3D11_COMPARISON_FUNC TranslateCompareFunction(ECompareFunction CompareFunction)
```

AST · строки 61–74

```
63 Выбор ветви — switch(CompareFunction)
65   Ветка CF_Less
65     Возвращает D3D11_COMPARISON_LESS
66   Ветка CF_LessEqual
66     Возвращает D3D11_COMPARISON_LESS_EQUAL
67   Ветка CF_Greater
67     Возвращает D3D11_COMPARISON_GREATER
68   Ветка CF_GreaterEqual
68     Возвращает D3D11_COMPARISON_GREATER_EQUAL
69   Ветка CF_Equal
69     Возвращает D3D11_COMPARISON_EQUAL
70   Ветка CF_NotEqual
70     Возвращает D3D11_COMPARISON_NOT_EQUAL
71   Ветка CF_Never
71     Возвращает D3D11_COMPARISON_NEVER
72   Ветка default
72     Возвращает D3D11_COMPARISON_ALWAYS
73 Операция — ;
```

<a id="sym-1604139"></a>

## TranslateSamplerCompareFunction

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 76 · function

```
D3D11_COMPARISON_FUNC TranslateSamplerCompareFunction(ESamplerCompareFunction SamplerComparisonFunction)
```

AST · строки 76–84

```
78 Выбор ветви — switch(SamplerComparisonFunction)
80   Ветка SCF_Less
80     Возвращает D3D11_COMPARISON_LESS
81   Ветка SCF_Never
82   Ветка default
82     Возвращает D3D11_COMPARISON_NEVER
83 Операция — ;
```

<a id="sym-1604140"></a>

## TranslateStencilOp

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 86 · function

```
D3D11_STENCIL_OP TranslateStencilOp(EStencilOp StencilOp)
```

AST · строки 86–99

```
88 Выбор ветви — switch(StencilOp)
90   Ветка SO_Zero
90     Возвращает D3D11_STENCIL_OP_ZERO
91   Ветка SO_Replace
91     Возвращает D3D11_STENCIL_OP_REPLACE
92   Ветка SO_SaturatedIncrement
92     Возвращает D3D11_STENCIL_OP_INCR_SAT
93   Ветка SO_SaturatedDecrement
93     Возвращает D3D11_STENCIL_OP_DECR_SAT
94   Ветка SO_Invert
94     Возвращает D3D11_STENCIL_OP_INVERT
95   Ветка SO_Increment
95     Возвращает D3D11_STENCIL_OP_INCR
96   Ветка SO_Decrement
96     Возвращает D3D11_STENCIL_OP_DECR
97   Ветка default
97     Возвращает D3D11_STENCIL_OP_KEEP
98 Операция — ;
```

<a id="sym-1604141"></a>

## TranslateBlendOp

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 101 · function

```
D3D11_BLEND_OP TranslateBlendOp(EBlendOperation BlendOp)
```

AST · строки 101–111

```
103 Выбор ветви — switch(BlendOp)
105   Ветка BO_Subtract
105     Возвращает D3D11_BLEND_OP_SUBTRACT
106   Ветка BO_Min
106     Возвращает D3D11_BLEND_OP_MIN
107   Ветка BO_Max
107     Возвращает D3D11_BLEND_OP_MAX
108   Ветка BO_ReverseSubtract
108     Возвращает D3D11_BLEND_OP_REV_SUBTRACT
109   Ветка default
109     Возвращает D3D11_BLEND_OP_ADD
110 Операция — ;
```

<a id="sym-1604142"></a>

## TranslateBlendFactor

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 113 · function

```
D3D11_BLEND TranslateBlendFactor(EBlendFactor BlendFactor)
```

AST · строки 113–135

```
115 Выбор ветви — switch(BlendFactor)
117   Ветка BF_One
117     Возвращает D3D11_BLEND_ONE
118   Ветка BF_SourceColor
118     Возвращает D3D11_BLEND_SRC_COLOR
119   Ветка BF_InverseSourceColor
119     Возвращает D3D11_BLEND_INV_SRC_COLOR
120   Ветка BF_SourceAlpha
120     Возвращает D3D11_BLEND_SRC_ALPHA
121   Ветка BF_InverseSourceAlpha
121     Возвращает D3D11_BLEND_INV_SRC_ALPHA
122   Ветка BF_DestAlpha
122     Возвращает D3D11_BLEND_DEST_ALPHA
123   Ветка BF_InverseDestAlpha
123     Возвращает D3D11_BLEND_INV_DEST_ALPHA
124   Ветка BF_DestColor
124     Возвращает D3D11_BLEND_DEST_COLOR
125   Ветка BF_InverseDestColor
125     Возвращает D3D11_BLEND_INV_DEST_COLOR
126   Ветка BF_ConstantBlendFactor
126     Возвращает D3D11_BLEND_BLEND_FACTOR
127   Ветка BF_InverseConstantBlendFactor
127     Возвращает D3D11_BLEND_INV_BLEND_FACTOR
128   Ветка BF_Source1Color
128     Возвращает D3D11_BLEND_SRC1_COLOR
129   Ветка BF_InverseSource1Color
129     Возвращает D3D11_BLEND_INV_SRC1_COLOR
130   Ветка BF_Source1Alpha
130     Возвращает D3D11_BLEND_SRC1_ALPHA
131   Ветка BF_InverseSource1Alpha
131     Возвращает D3D11_BLEND_INV_SRC1_ALPHA
133   Ветка default
133     Возвращает D3D11_BLEND_ZERO
134 Операция — ;
```

<a id="sym-1604143"></a>

## FD3D11DynamicRHI::RHICreateSamplerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 137 · function

```
FSamplerStateRHIRef FD3D11DynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 137–201

```
139 Объявляет — D3D11_SAMPLER_DESC SamplerDesc;
140 Вызывает FMemory::Memzero(&SamplerDesc,sizeof(D3D11_SAMPLER_DESC))
142 Записывает в SamplerDesc.AddressU значение TranslateAddressMode(Initializer.AddressU)
143 Записывает в SamplerDesc.AddressV значение TranslateAddressMode(Initializer.AddressV)
144 Записывает в SamplerDesc.AddressW значение TranslateAddressMode(Initializer.AddressW)
145 Записывает в SamplerDesc.MipLODBias значение Initializer.MipBias
146 Записывает в SamplerDesc.MaxAnisotropy значение ComputeAnisotropyRT(Initializer.MaxAnisotropy)
147 Записывает в SamplerDesc.MinLOD значение Initializer.MinMipLevel
148 Записывает в SamplerDesc.MaxLOD значение Initializer.MaxMipLevel
151 Объявляет — const bool bComparisonEnabled = Initializer.SamplerComparisonFunction != SCF_Never;
152 Выбор ветви — switch(Initializer.Filter)
154   Ветка SF_AnisotropicLinear
155   Ветка SF_AnisotropicPoint
156     Если (SamplerDesc.MaxAnisotropy == 1)
158       Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D11_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR : D3D11_FILTER_MIN_MAG_MIP_LINEAR
160     Иначе
163       Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D11_FILTER_COMPARISON_ANISOTROPIC : D3D11_FILTER_ANISOTROPIC
166     Выходит из ближайшего цикла или switch — break;
167   Ветка SF_Trilinear
168     Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D11_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR : D3D11_FILTER_MIN_MAG_MIP_LINEAR
169     Выходит из ближайшего цикла или switch — break;
170   Ветка SF_Bilinear
171     Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D11_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT : D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT
172     Выходит из ближайшего цикла или switch — break;
173   Ветка SF_Point
174     Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D11_FILTER_COMPARISON_MIN_MAG_MIP_POINT : D3D11_FILTER_MIN_MAG_MIP_POINT
175     Выходит из ближайшего цикла или switch — break;
177 Объявляет — const FLinearColor LinearBorderColor = FColor(Initializer.BorderColor);
178 Записывает в SamplerDesc.BorderColor[0] значение LinearBorderColor.R
179 Записывает в SamplerDesc.BorderColor[1] значение LinearBorderColor.G
180 Записывает в SamplerDesc.BorderColor[2] значение LinearBorderColor.B
181 Записывает в SamplerDesc.BorderColor[3] значение LinearBorderColor.A
182 Записывает в SamplerDesc.ComparisonFunc значение TranslateSamplerCompareFunction(Initializer.SamplerComparisonFunction)
185 Объявляет — TRefCountPtr<ID3D11SamplerState> SamplerStateHandle;
186 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateSamplerState(&SamplerDesc, SamplerStateHandle.GetInitReference()), Direct3DDevice)
188 Объявляет — FScopeLock Lock(&GSamplerStateCacheCS);
189 Объявляет — FD3D11SamplerState** Found = GSamplerStateCache.Find(SamplerStateHandle);
190 Если (Found)
192   Возвращает *Found
195 Объявляет — FD3D11SamplerState* SamplerState = new FD3D11SamplerState;
196 Записывает в SamplerState->Resource значение SamplerStateHandle
198 Вызывает SamplerState->AddRef()
199 Вызывает GSamplerStateCache.Add(SamplerStateHandle.GetReference(), SamplerState)
200 Возвращает SamplerState
```

<a id="sym-1604144"></a>

## FD3D11DynamicRHI::RHICreateRasterizerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 203 · function

```
FRasterizerStateRHIRef FD3D11DynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 203–220

```
205 Объявляет — D3D11_RASTERIZER_DESC RasterizerDesc;
206 Вызывает FMemory::Memzero(&RasterizerDesc,sizeof(D3D11_RASTERIZER_DESC))
208 Записывает в RasterizerDesc.CullMode значение TranslateCullMode(Initializer.CullMode)
209 Записывает в RasterizerDesc.FillMode значение TranslateFillMode(Initializer.FillMode)
210 Записывает в RasterizerDesc.SlopeScaledDepthBias значение Initializer.SlopeScaleDepthBias
211 Записывает в RasterizerDesc.FrontCounterClockwise значение true
212 Записывает в RasterizerDesc.DepthBias значение FMath::FloorToInt(Initializer.DepthBias * (float)(1 << 24))
213 Записывает в RasterizerDesc.DepthClipEnable значение Initializer.DepthClipMode == ERasterizerDepthClipMode::DepthClip
214 Записывает в RasterizerDesc.MultisampleEnable значение Initializer.bAllowMSAA
215 Записывает в RasterizerDesc.ScissorEnable значение true
217 Объявляет — FD3D11RasterizerState* RasterizerState = new FD3D11RasterizerState;
218 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateRasterizerState(&RasterizerDesc,RasterizerState->Resource.GetInitReference()), Direct3DDevice)
219 Возвращает RasterizerState
```

<a id="sym-1604145"></a>

## FD3D11DynamicRHI::RHICreateDepthStencilState

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 222 · function

```
FDepthStencilStateRHIRef FD3D11DynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 222–267

```
224 Объявляет — FD3D11DepthStencilState* DepthStencilState = new FD3D11DepthStencilState;
226 Объявляет — D3D11_DEPTH_STENCIL_DESC DepthStencilDesc;
227 Вызывает FMemory::Memzero(&DepthStencilDesc,sizeof(D3D11_DEPTH_STENCIL_DESC))
230 Записывает в DepthStencilDesc.DepthEnable значение Initializer.DepthTest != CF_Always || Initializer.bEnableDepthWrite
231 Записывает в DepthStencilDesc.DepthWriteMask значение Initializer.bEnableDepthWrite ? D3D11_DEPTH_WRITE_MASK_ALL : D3D11_DEPTH_WRITE_MASK_ZERO
232 Записывает в DepthStencilDesc.DepthFunc значение TranslateCompareFunction(Initializer.DepthTest)
235 Записывает в DepthStencilDesc.StencilEnable значение Initializer.bEnableFrontFaceStencil || Initializer.bEnableBackFaceStencil
236 Записывает в DepthStencilDesc.StencilReadMask значение Initializer.StencilReadMask
237 Записывает в DepthStencilDesc.StencilWriteMask значение Initializer.StencilWriteMask
238 Записывает в DepthStencilDesc.FrontFace.StencilFunc значение TranslateCompareFunction(Initializer.FrontFaceStencilTest)
239 Записывает в DepthStencilDesc.FrontFace.StencilFailOp значение TranslateStencilOp(Initializer.FrontFaceStencilFailStencilOp)
240 Записывает в DepthStencilDesc.FrontFace.StencilDepthFailOp значение TranslateStencilOp(Initializer.FrontFaceDepthFailStencilOp)
241 Записывает в DepthStencilDesc.FrontFace.StencilPassOp значение TranslateStencilOp(Initializer.FrontFacePassStencilOp)
242 Если ( Initializer.bEnableBackFaceStencil )
244   Записывает в DepthStencilDesc.BackFace.StencilFunc значение TranslateCompareFunction(Initializer.BackFaceStencilTest)
245   Записывает в DepthStencilDesc.BackFace.StencilFailOp значение TranslateStencilOp(Initializer.BackFaceStencilFailStencilOp)
246   Записывает в DepthStencilDesc.BackFace.StencilDepthFailOp значение TranslateStencilOp(Initializer.BackFaceDepthFailStencilOp)
247   Записывает в DepthStencilDesc.BackFace.StencilPassOp значение TranslateStencilOp(Initializer.BackFacePassStencilOp)
249 Иначе
251   Записывает в DepthStencilDesc.BackFace значение DepthStencilDesc.FrontFace
254 Объявляет — const bool bStencilOpIsKeep = Initializer.FrontFaceStencilFailStencilOp == SO_Keep && Initializer.FrontFaceDepthFailStencilOp == SO_Keep && Initializer.FrontFacePassStencilOp == SO_Keep && Initializer.BackFaceStencilFailStencilOp == SO_Keep && Initializer.BackFaceDepthFailStencilOp == SO_Keep && Initializer.BackFacePassStencilOp == SO_Keep;
262 Объявляет — const bool bMayWriteStencil = Initializer.StencilWriteMask != 0 && !bStencilOpIsKeep;
263 Вызывает DepthStencilState->AccessType.SetDepthStencilWrite(Initializer.bEnableDepthWrite, bMayWriteStencil)
265 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateDepthStencilState(&DepthStencilDesc,DepthStencilState->Resource.GetInitReference()), Direct3DDevice)
266 Возвращает DepthStencilState
```

<a id="sym-1604146"></a>

## FD3D11DynamicRHI::RHICreateBlendState

Source/Runtime/Windows/D3D11RHI/Private/D3D11State.cpp, строка 269 · function

```
FBlendStateRHIRef FD3D11DynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 269–301

```
271 Объявляет — D3D11_BLEND_DESC BlendDesc;
272 Вызывает FMemory::Memzero(&BlendDesc,sizeof(D3D11_BLEND_DESC))
274 Записывает в BlendDesc.AlphaToCoverageEnable значение Initializer.bUseAlphaToCoverage
275 Записывает в BlendDesc.IndependentBlendEnable значение Initializer.bUseIndependentRenderTargetBlendStates
277 Операция — static_assert(MaxSimultaneousRenderTargets <= D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT, "Too many MRTs.");
278 Цикл — for(uint32 RenderTargetIndex = 0;RenderTargetIndex < MaxSimultaneousRenderTargets;++RenderTargetIndex)
280   Объявляет — const FBlendStateInitializerRHI::FRenderTarget& RenderTargetInitializer = Initializer.RenderTargets[RenderTargetIndex];
281   Объявляет — D3D11_RENDER_TARGET_BLEND_DESC& RenderTarget = BlendDesc.RenderTarget[RenderTargetIndex];
282   Записывает в RenderTarget.BlendEnable значение RenderTargetInitializer.ColorBlendOp != BO_Add || RenderTargetInitializer.ColorDestBlend != BF_Zero || RenderTargetInitializer.ColorSrcBlend != BF_One || RenderTargetInitializer.AlphaBlendOp != BO_Add || RenderTargetInitializer.AlphaDestBlend != BF_Zero || RenderTargetInitializer.AlphaSrcBlend != BF_One
285   Записывает в RenderTarget.BlendOp значение TranslateBlendOp(RenderTargetInitializer.ColorBlendOp)
286   Записывает в RenderTarget.SrcBlend значение TranslateBlendFactor(RenderTargetInitializer.ColorSrcBlend)
287   Записывает в RenderTarget.DestBlend значение TranslateBlendFactor(RenderTargetInitializer.ColorDestBlend)
288   Записывает в RenderTarget.BlendOpAlpha значение TranslateBlendOp(RenderTargetInitializer.AlphaBlendOp)
289   Записывает в RenderTarget.SrcBlendAlpha значение TranslateBlendFactor(RenderTargetInitializer.AlphaSrcBlend)
290   Записывает в RenderTarget.DestBlendAlpha значение TranslateBlendFactor(RenderTargetInitializer.AlphaDestBlend)
291   Записывает в RenderTarget.RenderTargetWriteMask значение ((RenderTargetInitializer.ColorWriteMask & CW_RED) ? D3D11_COLOR_WRITE_ENABLE_RED : 0) | ((RenderTargetInitializer.ColorWriteMask & CW_GREEN) ? D3D11_COLOR_WRITE_ENABLE_GREEN : 0) | ((RenderTargetInitializer.ColorWriteMask & CW_BLUE) ? D3D11_COLOR_WRITE_ENABLE_BLUE : 0) | ((RenderTargetInitializer.ColorWriteMask & CW_ALPHA) ? D3D11_COLOR_WRITE_ENABLE_ALPHA : 0)
298 Объявляет — FD3D11BlendState* BlendState = new FD3D11BlendState;
299 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateBlendState(&BlendDesc,BlendState->Resource.GetInitReference()), Direct3DDevice)
300 Возвращает BlendState
```

<a id="sym-1604147"></a>

## FD3D11ToggleStateCacheExecHelper::Exec

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCache.cpp, строка 21 · function

```
bool FD3D11ToggleStateCacheExecHelper::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 21–30

```
23 Если (FParse::Command(&Cmd, TEXT("TOGGLESTATECACHE")))
25   Записывает в GD3D11SkipStateCaching значение !GD3D11SkipStateCaching
26   Вызывает Ar.Log(FString::Printf(TEXT("D3D11 State Caching: %s"), GD3D11SkipStateCaching ? TEXT("OFF") : TEXT("ON")))
27   Возвращает true
29 Возвращает false
```

<a id="sym-1604148"></a>

## FD3D11StateCacheBase::VerifySamplerStates

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCache.cpp, строка 39 · function

```
void FD3D11StateCacheBase::VerifySamplerStates()
```

AST · строки 39–59

```
41 Объявляет — ID3D11SamplerState* SamplerStates[D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT];
42 Выбор ветви — switch (ShaderFrequency)
44   Ветка SF_Vertex
44     Вызывает Direct3DDeviceIMContext->VSGetSamplers(0, D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT, SamplerStates)
44     Выходит из ближайшего цикла или switch — break;
45   Ветка SF_Geometry
45     Вызывает Direct3DDeviceIMContext->GSGetSamplers(0, D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT, SamplerStates)
45     Выходит из ближайшего цикла или switch — break;
46   Ветка SF_Pixel
46     Вызывает Direct3DDeviceIMContext->PSGetSamplers(0, D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT, SamplerStates)
46     Выходит из ближайшего цикла или switch — break;
47   Ветка SF_Compute
47     Вызывает Direct3DDeviceIMContext->CSGetSamplers(0, D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT, SamplerStates)
47     Выходит из ближайшего цикла или switch — break;
50 Цикл — for (uint32 Index = 0; Index < D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT; Index++)
52   Вызывает checkf(SamplerStates[Index] == CurrentSamplerStates[ShaderFrequency][Index], TEXT("Dangling bound SamplerState, try running with -d3debug to track it down."))
54   Если (SamplerStates[Index])
56     Вызывает SamplerStates[Index]->Release()
```

<a id="sym-1604149"></a>

## FD3D11StateCacheBase::VerifyConstantBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCache.cpp, строка 62 · function

```
void FD3D11StateCacheBase::VerifyConstantBuffers()
```

AST · строки 62–82

```
64 Объявляет — ID3D11Buffer* Buffers[D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT];
66 Выбор ветви — switch (ShaderFrequency)
68   Ветка SF_Vertex
68     Вызывает Direct3DDeviceIMContext->VSGetConstantBuffers(0, D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, Buffers)
68     Выходит из ближайшего цикла или switch — break;
69   Ветка SF_Geometry
69     Вызывает Direct3DDeviceIMContext->GSGetConstantBuffers(0, D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, Buffers)
69     Выходит из ближайшего цикла или switch — break;
70   Ветка SF_Pixel
70     Вызывает Direct3DDeviceIMContext->PSGetConstantBuffers(0, D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, Buffers)
70     Выходит из ближайшего цикла или switch — break;
71   Ветка SF_Compute
71     Вызывает Direct3DDeviceIMContext->CSGetConstantBuffers(0, D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, Buffers)
71     Выходит из ближайшего цикла или switch — break;
74 Цикл — for (uint32 Index = 0; Index < D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT; Index++)
76   Вызывает checkf(Buffers[Index] == CurrentConstantBuffers[ShaderFrequency][Index].Buffer, TEXT("Dangling bound Constant Buffer, try running with -d3debug to track it down."))
77   Если (Buffers[Index])
79     Вызывает Buffers[Index]->Release()
```

<a id="sym-1604150"></a>

## FD3D11StateCacheBase::VerifyShaderResourceViews

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCache.cpp, строка 85 · function

```
void FD3D11StateCacheBase::VerifyShaderResourceViews()
```

AST · строки 85–106

```
87 Объявляет — ID3D11ShaderResourceView* Views[D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT];
89 Выбор ветви — switch (ShaderFrequency)
91   Ветка SF_Vertex
91     Вызывает Direct3DDeviceIMContext->VSGetShaderResources(0, D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, Views)
91     Выходит из ближайшего цикла или switch — break;
92   Ветка SF_Geometry
92     Вызывает Direct3DDeviceIMContext->GSGetShaderResources(0, D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, Views)
92     Выходит из ближайшего цикла или switch — break;
93   Ветка SF_Pixel
93     Вызывает Direct3DDeviceIMContext->PSGetShaderResources(0, D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, Views)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка SF_Compute
94     Вызывает Direct3DDeviceIMContext->CSGetShaderResources(0, D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, Views)
94     Выходит из ближайшего цикла или switch — break;
97 Цикл — for (uint32 Index = 0; Index < D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT; Index++)
99   Вызывает checkf(Views[Index] == CurrentShaderResourceViews[ShaderFrequency][Index], TEXT("Dangling bound SRV, try running with -d3debug to track it down."))
101   Если (Views[Index])
103     Вызывает Views[Index]->Release()
```

<a id="sym-1604151"></a>

## FD3D11StateCacheBase::VerifyCacheStatePre

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCache.cpp, строка 112 · function

```
void FD3D11StateCacheBase::VerifyCacheStatePre()
```

Передаёт управление VerifyCacheState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает VerifyCacheState()
```

<a id="sym-1604152"></a>

## FD3D11StateCacheBase::VerifyCacheStatePost

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCache.cpp, строка 118 · function

```
void FD3D11StateCacheBase::VerifyCacheStatePost()
```

Передаёт управление VerifyCacheState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает VerifyCacheState()
```

<a id="sym-1604153"></a>

## FD3D11StateCacheBase::VerifyCacheState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCache.cpp, строка 123 · function

```
void FD3D11StateCacheBase::VerifyCacheState()
```

AST · строки 123–260

```
125 Если (!Direct3DDeviceIMContext)
127   Завершает вызов без значения
132 Объявляет — TRefCountPtr<ID3D11VertexShader> VertexShader;
133 Объявляет — TRefCountPtr<ID3D11GeometryShader> GeometryShader;
134 Объявляет — TRefCountPtr<ID3D11PixelShader> PixelShader;
135 Объявляет — TRefCountPtr<ID3D11ComputeShader> ComputeShader;
137 Вызывает Direct3DDeviceIMContext->VSGetShader(VertexShader.GetInitReference(), nullptr, nullptr)
138 Вызывает Direct3DDeviceIMContext->GSGetShader(GeometryShader.GetInitReference(), nullptr, nullptr)
139 Вызывает Direct3DDeviceIMContext->PSGetShader(PixelShader.GetInitReference(), nullptr, nullptr)
140 Вызывает Direct3DDeviceIMContext->CSGetShader(ComputeShader.GetInitReference(), nullptr, nullptr)
142 Вызывает check(VertexShader.GetReference() == CurrentVertexShader)
143 Вызывает check(GeometryShader.GetReference() == CurrentGeometryShader)
144 Вызывает check(PixelShader.GetReference() == CurrentPixelShader)
145 Вызывает check(ComputeShader.GetReference() == CurrentComputeShader)
150 Объявляет — TRefCountPtr<ID3D11DepthStencilState> DepthStencilState;
151 Объявляет — uint32 StencilRef;
153 Вызывает Direct3DDeviceIMContext->OMGetDepthStencilState(DepthStencilState.GetInitReference(), &StencilRef)
155 Вызывает check(DepthStencilState.GetReference() == CurrentDepthStencilState)
156 Вызывает check(StencilRef == CurrentReferenceStencil)
161 Объявляет — TRefCountPtr<ID3D11RasterizerState> RasterizerState;
163 Вызывает Direct3DDeviceIMContext->RSGetState(RasterizerState.GetInitReference())
165 Вызывает check(RasterizerState.GetReference() == CurrentRasterizerState)
170 Объявляет — TRefCountPtr<ID3D11BlendState> BlendState;
171 Объявляет — float BlendFactor[4];
172 Объявляет — uint32 SampleMask;
174 Вызывает Direct3DDeviceIMContext->OMGetBlendState(BlendState.GetInitReference(), BlendFactor, &SampleMask)
176 Вызывает check(BlendState.GetReference() == CurrentBlendState)
177 Вызывает check(FMemory::Memcmp(BlendFactor, CurrentBlendFactor, sizeof(CurrentBlendFactor)) == 0)
178 Вызывает check(SampleMask == CurrentBlendSampleMask)
183 Объявляет — D3D11_VIEWPORT vp[D3D11_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE];
184 Объявляет — uint32 numVP = CurrentNumberOfViewports;
185 Вызывает Direct3DDeviceIMContext->RSGetViewports(&numVP,&vp[0])
186 Вызывает check(numVP == CurrentNumberOfViewports)
187 Вызывает check( FMemory::Memcmp( &vp, &CurrentViewport[0],sizeof(D3D11_VIEWPORT) * CurrentNumberOfViewports) ==0)
192 Объявляет — TRefCountPtr<ID3D11InputLayout> InputLayout;
193 Вызывает Direct3DDeviceIMContext->IAGetInputLayout(InputLayout.GetInitReference())
194 Вызывает checkf(InputLayout.GetReference() == CurrentInputLayout, TEXT("Dangling bound Input Layout, try running with -d3debug to track it down."))
199 Вызывает VerifySamplerStates<SF_Vertex>()
200 Вызывает VerifySamplerStates<SF_Geometry>()
201 Вызывает VerifySamplerStates<SF_Pixel>()
202 Вызывает VerifySamplerStates<SF_Compute>()
207 Объявляет — ID3D11Buffer* VertexBuffers[D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT];
208 Объявляет — uint32 Strides[D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT];
209 Объявляет — uint32 Offsets[D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT];
211 Вызывает Direct3DDeviceIMContext->IAGetVertexBuffers(0, D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT, VertexBuffers, Strides, Offsets)
213 Цикл — for (uint32 Index = 0; Index < D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT; Index++)
215   Вызывает check(VertexBuffers[Index] == CurrentVertexBuffers[Index].VertexBuffer)
216   Вызывает check(Strides[Index] == CurrentVertexBuffers[Index].Stride)
217   Вызывает check(Offsets[Index] == CurrentVertexBuffers[Index].Offset)
218   Если (VertexBuffers[Index])
220     Вызывает VertexBuffers[Index]->Release()
227 Объявляет — TRefCountPtr<ID3D11Buffer> IndexBuffer;
228 Объявляет — DXGI_FORMAT Format;
229 Объявляет — uint32 Offset;
231 Вызывает Direct3DDeviceIMContext->IAGetIndexBuffer(IndexBuffer.GetInitReference(), &Format, &Offset)
233 Вызывает check(IndexBuffer.GetReference() == CurrentIndexBuffer)
234 Вызывает check(Format == CurrentIndexFormat)
235 Вызывает check(Offset == CurrentIndexOffset)
240 Объявляет — D3D11_PRIMITIVE_TOPOLOGY PrimitiveTopology;
241 Вызывает Direct3DDeviceIMContext->IAGetPrimitiveTopology(&PrimitiveTopology)
242 Вызывает check(PrimitiveTopology == CurrentPrimitiveTopology)
247 Вызывает ((FD3D11StateCache*)this)->VerifyConstantBuffers<SF_Vertex>()
248 Вызывает ((FD3D11StateCache*)this)->VerifyConstantBuffers<SF_Geometry>()
249 Вызывает ((FD3D11StateCache*)this)->VerifyConstantBuffers<SF_Pixel>()
250 Вызывает ((FD3D11StateCache*)this)->VerifyConstantBuffers<SF_Compute>()
255 Вызывает VerifyShaderResourceViews<SF_Vertex>()
256 Вызывает VerifyShaderResourceViews<SF_Geometry>()
257 Вызывает VerifyShaderResourceViews<SF_Pixel>()
258 Вызывает VerifyShaderResourceViews<SF_Compute>()
```

<a id="sym-1604154"></a>

## FD3D11StateCacheBase::ClearState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCache.cpp, строка 263 · function

```
void FD3D11StateCacheBase::ClearState()
```

AST · строки 263–334

```
265 Если (Direct3DDeviceIMContext)
267   Вызывает Direct3DDeviceIMContext->ClearState()
270 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
272   Цикл — for (uint32 ShaderFrequency = 0; ShaderFrequency < SF_NumStandardFrequencies; ShaderFrequency++)
274     Цикл — for (uint32 Index = 0; Index < D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT; Index++)
276       Если (CurrentShaderResourceViews[ShaderFrequency][Index])
278         Вызывает CurrentShaderResourceViews[ShaderFrequency][Index]->Release()
279         Записывает в CurrentShaderResourceViews[ShaderFrequency][Index] значение NULL
285   Записывает в CurrentRasterizerState значение nullptr
288   Записывает в CurrentReferenceStencil значение 0
289   Записывает в CurrentDepthStencilState значение nullptr
290   Записывает в bDepthBoundsEnabled значение false
291   Записывает в DepthBoundsMin значение 0.0f
292   Записывает в DepthBoundsMax значение 1.0f
295   Записывает в CurrentVertexShader значение nullptr
296   Записывает в CurrentGeometryShader значение nullptr
297   Записывает в CurrentPixelShader значение nullptr
298   Записывает в CurrentComputeShader значение nullptr
301   Записывает в CurrentBlendFactor[0] значение 1.0f
302   Записывает в CurrentBlendFactor[1] значение 1.0f
303   Записывает в CurrentBlendFactor[2] значение 1.0f
304   Записывает в CurrentBlendFactor[3] значение 1.0f
306   Вызывает FMemory::Memset( &CurrentViewport[0], 0, sizeof(D3D11_VIEWPORT) * D3D11_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE )
307   Записывает в CurrentNumberOfViewports значение 0
309   Записывает в CurrentBlendSampleMask значение 0xffffffff
310   Записывает в CurrentBlendState значение nullptr
312   Записывает в CurrentInputLayout значение nullptr
314   Вызывает FMemory::Memzero(CurrentVertexBuffers, sizeof(CurrentVertexBuffers))
315   Вызывает FMemory::Memzero(CurrentSamplerStates, sizeof(CurrentSamplerStates))
317   Записывает в CurrentIndexBuffer значение nullptr
318   Записывает в CurrentIndexFormat значение DXGI_FORMAT_UNKNOWN
320   Записывает в CurrentIndexOffset значение 0
321   Записывает в CurrentPrimitiveTopology значение D3D11_PRIMITIVE_TOPOLOGY_UNDEFINED
323   Цикл — for (uint32 Frequency = 0; Frequency < SF_NumStandardFrequencies; Frequency++)
325     Цикл — for (uint32 Index = 0; Index < D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT; Index++)
327       Записывает в CurrentConstantBuffers[Frequency][Index].Buffer значение nullptr
328       Записывает в CurrentConstantBuffers[Frequency][Index].FirstConstant значение 0
329       Записывает в CurrentConstantBuffers[Frequency][Index].NumConstants значение D3D11_REQ_CONSTANT_BUFFER_ELEMENT_COUNT
```

<a id="sym-1604155"></a>

## FD3D11StateCacheBase::InternalSetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 132 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::InternalSetShaderResourceView(uint32 ResourceIndex,ID3D11ShaderResourceView * & SRV)
```

AST · строки 132–143

```
135 Вызывает CA_SUPPRESS(6326)
136 Выбор ветви — switch (ShaderFrequency)
138   Ветка SF_Vertex
138     Вызывает Direct3DDeviceIMContext->VSSetShaderResources(ResourceIndex, 1, &SRV)
138     Выходит из ближайшего цикла или switch — break;
139   Ветка SF_Geometry
139     Вызывает Direct3DDeviceIMContext->GSSetShaderResources(ResourceIndex, 1, &SRV)
139     Выходит из ближайшего цикла или switch — break;
140   Ветка SF_Pixel
140     Вызывает Direct3DDeviceIMContext->PSSetShaderResources(ResourceIndex, 1, &SRV)
140     Выходит из ближайшего цикла или switch — break;
141   Ветка SF_Compute
141     Вызывает Direct3DDeviceIMContext->CSSetShaderResources(ResourceIndex, 1, &SRV)
141     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1604156"></a>

## FD3D11StateCacheBase::InternalSetSamplerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 146 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::InternalSetSamplerState(uint32 SamplerIndex,ID3D11SamplerState * & SamplerState)
```

AST · строки 146–156

```
148 Вызывает CA_SUPPRESS(6326)
149 Выбор ветви — switch (ShaderFrequency)
151   Ветка SF_Vertex
151     Вызывает Direct3DDeviceIMContext->VSSetSamplers(SamplerIndex, 1, &SamplerState)
151     Выходит из ближайшего цикла или switch — break;
152   Ветка SF_Geometry
152     Вызывает Direct3DDeviceIMContext->GSSetSamplers(SamplerIndex, 1, &SamplerState)
152     Выходит из ближайшего цикла или switch — break;
153   Ветка SF_Pixel
153     Вызывает Direct3DDeviceIMContext->PSSetSamplers(SamplerIndex, 1, &SamplerState)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка SF_Compute
154     Вызывает Direct3DDeviceIMContext->CSSetSamplers(SamplerIndex, 1, &SamplerState)
154     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1604157"></a>

## FD3D11StateCacheBase::InternalSetSetConstantBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 159 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::InternalSetSetConstantBuffer(uint32 SlotIndex,ID3D11Buffer * & ConstantBuffer)
```

AST · строки 159–169

```
161 Вызывает CA_SUPPRESS(6326)
162 Выбор ветви — switch (ShaderFrequency)
164   Ветка SF_Vertex
164     Вызывает Direct3DDeviceIMContext->VSSetConstantBuffers(SlotIndex, 1, &ConstantBuffer)
164     Выходит из ближайшего цикла или switch — break;
165   Ветка SF_Geometry
165     Вызывает Direct3DDeviceIMContext->GSSetConstantBuffers(SlotIndex, 1, &ConstantBuffer)
165     Выходит из ближайшего цикла или switch — break;
166   Ветка SF_Pixel
166     Вызывает Direct3DDeviceIMContext->PSSetConstantBuffers(SlotIndex, 1, &ConstantBuffer)
166     Выходит из ближайшего цикла или switch — break;
167   Ветка SF_Compute
167     Вызывает Direct3DDeviceIMContext->CSSetConstantBuffers(SlotIndex, 1, &ConstantBuffer)
167     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1604158"></a>

## FD3D11StateCacheBase::InternalSetIndexBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 171 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::InternalSetIndexBuffer(ID3D11Buffer * IndexBuffer,DXGI_FORMAT Format,uint32 Offset)
```

AST · строки 171–187

```
173 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
174   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
176   Если ( bAlwaysSetIndexBuffers || (CurrentIndexBuffer != IndexBuffer || CurrentIndexFormat != Format || CurrentIndexOffset != Offset) || GD3D11SkipStateCaching)
178     Записывает в CurrentIndexBuffer значение IndexBuffer
179     Записывает в CurrentIndexFormat значение Format
180     Записывает в CurrentIndexOffset значение Offset
181     Вызывает Direct3DDeviceIMContext->IASetIndexBuffer(IndexBuffer, Format, Offset)
183   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
184   Ветка препроцессора — #else
185     Вызывает Direct3DDeviceIMContext->IASetIndexBuffer(IndexBuffer, Format, Offset)
```

<a id="sym-1604159"></a>

## FD3D11StateCacheBase::InternalSetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 190 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::InternalSetShaderResourceView(ID3D11ShaderResourceView * & SRV,uint32 ResourceIndex)
```

AST · строки 190–212

```
192 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
193   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
194   Вызывает check(ResourceIndex < ARRAYSIZE(CurrentShaderResourceViews[ShaderFrequency]))
195   Если ((CurrentShaderResourceViews[ShaderFrequency][ResourceIndex] != SRV) || GD3D11SkipStateCaching)
197     Если (SRV)
199       Вызывает SRV->AddRef()
201     Если (CurrentShaderResourceViews[ShaderFrequency][ResourceIndex])
203       Вызывает CurrentShaderResourceViews[ShaderFrequency][ResourceIndex]->Release()
205     Записывает в CurrentShaderResourceViews[ShaderFrequency][ResourceIndex] значение SRV
206     Вызывает InternalSetShaderResourceView<ShaderFrequency>(ResourceIndex, SRV)
208   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
209   Ветка препроцессора — #else // !D3D11_ALLOW_STATE_CACHE
210     Вызывает InternalSetShaderResourceView<ShaderFrequency>(ResourceIndex, SRV)
```

<a id="sym-1604160"></a>

## FD3D11StateCacheBase::InternalSetStreamSource

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 214 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::InternalSetStreamSource(ID3D11Buffer * VertexBuffer,uint32 StreamIndex,uint32 Stride,uint32 Offset)
```

AST · строки 214–231

```
216 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
217   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
218   Вызывает check(StreamIndex < ARRAYSIZE(CurrentVertexBuffers))
219   Объявляет — FD3D11VertexBufferState& Slot = CurrentVertexBuffers[StreamIndex];
220   Если ((Slot.VertexBuffer != VertexBuffer || Slot.Offset != Offset || Slot.Stride != Stride) || GD3D11SkipStateCaching)
222     Записывает в Slot.VertexBuffer значение VertexBuffer
223     Записывает в Slot.Offset значение Offset
224     Записывает в Slot.Stride значение Stride
225     Вызывает Direct3DDeviceIMContext->IASetVertexBuffers(StreamIndex, 1, &VertexBuffer, &Stride, &Offset)
227   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
228   Ветка препроцессора — #else
229     Вызывает Direct3DDeviceIMContext->IASetVertexBuffers(StreamIndex, 1, &VertexBuffer, &Stride, &Offset)
```

<a id="sym-1604161"></a>

## FD3D11StateCacheBase::InternalSetSamplerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 234 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::InternalSetSamplerState(ID3D11SamplerState * SamplerState,uint32 SamplerIndex)
```

AST · строки 234–248

```
236 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
237   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
238   Вызывает check(SamplerIndex < ARRAYSIZE(CurrentSamplerStates[ShaderFrequency]))
239   Если ((CurrentSamplerStates[ShaderFrequency][SamplerIndex] != SamplerState) || GD3D11SkipStateCaching)
241     Записывает в CurrentSamplerStates[ShaderFrequency][SamplerIndex] значение SamplerState
242     Вызывает InternalSetSamplerState<ShaderFrequency>(SamplerIndex, SamplerState)
244   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
245   Ветка препроцессора — #else
246     Вызывает InternalSetSamplerState<ShaderFrequency>(SamplerIndex, SamplerState)
```

<a id="sym-1604162"></a>

## FD3D11StateCacheBase::ClearConstantBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 252 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::ClearConstantBuffers()
```

AST · строки 252–266

```
254 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
255   Вызывает FMemory::Memzero(CurrentConstantBuffers[ShaderFrequency])
257 Объявляет — ID3D11Buffer* Empty[D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT] = {0};
258 Вызывает CA_SUPPRESS(6326)
259 Выбор ветви — switch (ShaderFrequency)
261   Ветка SF_Vertex
261     Вызывает Direct3DDeviceIMContext->VSSetConstantBuffers(0, D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, Empty)
261     Выходит из ближайшего цикла или switch — break;
262   Ветка SF_Geometry
262     Вызывает Direct3DDeviceIMContext->GSSetConstantBuffers(0, D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, Empty)
262     Выходит из ближайшего цикла или switch — break;
263   Ветка SF_Pixel
263     Вызывает Direct3DDeviceIMContext->PSSetConstantBuffers(0, D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, Empty)
263     Выходит из ближайшего цикла или switch — break;
264   Ветка SF_Compute
264     Вызывает Direct3DDeviceIMContext->CSSetConstantBuffers(0, D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, Empty)
264     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1604163"></a>

## FD3D11StateCacheBase::SetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 269 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetShaderResourceView(ID3D11ShaderResourceView * SRV,uint32 ResourceIndex)
```

AST · строки 269–272

```
271 Вызывает InternalSetShaderResourceView<ShaderFrequency>(SRV, ResourceIndex)
```

<a id="sym-1604164"></a>

## FD3D11StateCacheBase::SetViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 274 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetViewport(D3D11_VIEWPORT Viewport)
```

AST · строки 274–288

```
276 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
277   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
278   Если ((CurrentNumberOfViewports != 1 || FMemory::Memcmp(&CurrentViewport[0],&Viewport, sizeof(D3D11_VIEWPORT))) || GD3D11SkipStateCaching)
280     Вызывает FMemory::Memcpy(&CurrentViewport[0], &Viewport, sizeof(D3D11_VIEWPORT))
281     Записывает в CurrentNumberOfViewports значение 1
282     Вызывает Direct3DDeviceIMContext->RSSetViewports(1,&Viewport)
284   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
285   Ветка препроцессора — #else // !D3D11_ALLOW_STATE_CACHE
286     Вызывает Direct3DDeviceIMContext->RSSetViewports(1,&Viewport)
```

<a id="sym-1604165"></a>

## FD3D11StateCacheBase::SetViewports

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 290 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetViewports(uint32 Count,D3D11_VIEWPORT * Viewports)
```

AST · строки 290–304

```
292 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
293   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
294   Если ((CurrentNumberOfViewports != Count || FMemory::Memcmp(&CurrentViewport[0], Viewports, sizeof(D3D11_VIEWPORT) * Count)) || GD3D11SkipStateCaching)
296     Вызывает FMemory::Memcpy(&CurrentViewport[0], Viewports, sizeof(D3D11_VIEWPORT) * Count)
297     Записывает в CurrentNumberOfViewports значение Count
298     Вызывает Direct3DDeviceIMContext->RSSetViewports(Count, Viewports)
300   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
301   Ветка препроцессора — #else // !D3D11_ALLOW_STATE_CACHE
302     Вызывает Direct3DDeviceIMContext->RSSetViewports(Count, Viewports)
```

<a id="sym-1604166"></a>

## FD3D11StateCacheBase::GetViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 306 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::GetViewport(D3D11_VIEWPORT * Viewport)
```

AST · строки 306–315

```
308 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
309   Вызывает check(Viewport)
310   Вызывает FMemory::Memcpy(Viewport,&CurrentViewport,sizeof(D3D11_VIEWPORT))
311   Ветка препроцессора — #else // !D3D11_ALLOW_STATE_CACHE
312     Объявляет — uint32 one = 1;
313     Вызывает Direct3DDeviceIMContext->RSGetViewports(&one,Viewport)
```

<a id="sym-1604167"></a>

## FD3D11StateCacheBase::GetViewports

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 317 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::GetViewports(uint32 * Count,D3D11_VIEWPORT * Viewports)
```

AST · строки 317–341

```
319 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
320   Вызывает check (*Count)
321   Если (Viewports)
324     Объявляет — int32 StorageSizeCount = (int32)(*Count);
325     Объявляет — int32 CopyCount = FMath::Min(FMath::Min(StorageSizeCount, (int32)CurrentNumberOfViewports), D3D11_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE);
326     Если (CopyCount > 0)
328       Вызывает FMemory::Memcpy(Viewports, &CurrentViewport[0], sizeof(D3D11_VIEWPORT) * CopyCount)
331     Если (StorageSizeCount > CopyCount)
333       Вызывает FMemory::Memset(&Viewports[CopyCount], 0, sizeof(D3D11_VIEWPORT) * (StorageSizeCount - CopyCount))
336   Записывает в *Count значение CurrentNumberOfViewports
338   Ветка препроцессора — #else // !D3D11_ALLOW_STATE_CACHE
339     Вызывает Direct3DDeviceIMContext->RSGetViewports(Count, Viewports)
```

<a id="sym-1604168"></a>

## FD3D11StateCacheBase::SetSamplerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 344 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetSamplerState(ID3D11SamplerState * SamplerState,uint32 SamplerIndex)
```

AST · строки 344–347

```
346 Вызывает InternalSetSamplerState<ShaderFrequency>(SamplerState, SamplerIndex)
```

<a id="sym-1604169"></a>

## FD3D11StateCacheBase::SetConstantBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 350 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetConstantBuffer(ID3D11Buffer * ConstantBuffer,uint32 SlotIndex)
```

AST · строки 350–366

```
352 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
353   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
354   Объявляет — FD3D11ConstantBufferState& Current = CurrentConstantBuffers[ShaderFrequency][SlotIndex];
355   Если ((Current.Buffer != ConstantBuffer || Current.FirstConstant != 0 || Current.NumConstants != D3D11_REQ_CONSTANT_BUFFER_ELEMENT_COUNT) || GD3D11SkipStateCaching)
357     Записывает в Current.Buffer значение ConstantBuffer
358     Записывает в Current.FirstConstant значение 0
359     Записывает в Current.NumConstants значение D3D11_REQ_CONSTANT_BUFFER_ELEMENT_COUNT
360     Вызывает InternalSetSetConstantBuffer<ShaderFrequency>(SlotIndex, ConstantBuffer)
362   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
363   Ветка препроцессора — #else
364     Вызывает InternalSetSetConstantBuffer<ShaderFrequency>(SlotIndex, ConstantBuffer)
```

<a id="sym-1604170"></a>

## FD3D11StateCacheBase::SetRasterizerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 368 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetRasterizerState(ID3D11RasterizerState * State)
```

AST · строки 368–381

```
370 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
371   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
372   Если ((CurrentRasterizerState != State) || GD3D11SkipStateCaching)
374     Записывает в CurrentRasterizerState значение State
375     Вызывает Direct3DDeviceIMContext->RSSetState(State)
377   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
378   Ветка препроцессора — #else
379     Вызывает Direct3DDeviceIMContext->RSSetState(State)
```

<a id="sym-1604171"></a>

## FD3D11StateCacheBase::SetBlendState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 383 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetBlendState(ID3D11BlendState * State,const float BlendFactor[4],uint32 SampleMask)
```

AST · строки 383–398

```
385 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
386   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
387   Если ((CurrentBlendState != State || CurrentBlendSampleMask != SampleMask || FMemory::Memcmp(CurrentBlendFactor, BlendFactor, sizeof(CurrentBlendFactor))) || GD3D11SkipStateCaching)
389     Записывает в CurrentBlendState значение State
390     Записывает в CurrentBlendSampleMask значение SampleMask
391     Вызывает FMemory::Memcpy(CurrentBlendFactor, BlendFactor, sizeof(CurrentBlendFactor))
392     Вызывает Direct3DDeviceIMContext->OMSetBlendState(State, BlendFactor, SampleMask)
394   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
395   Ветка препроцессора — #else
396     Вызывает Direct3DDeviceIMContext->OMSetBlendState(State, BlendFactor, SampleMask)
```

<a id="sym-1604172"></a>

## FD3D11StateCacheBase::SetBlendFactor

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 400 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetBlendFactor(const float BlendFactor[4],uint32 SampleMask)
```

AST · строки 400–414

```
402 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
403   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
404   Если ((CurrentBlendSampleMask != SampleMask || FMemory::Memcmp(CurrentBlendFactor, BlendFactor, sizeof(CurrentBlendFactor))) || GD3D11SkipStateCaching)
406     Записывает в CurrentBlendSampleMask значение SampleMask
407     Вызывает FMemory::Memcpy(CurrentBlendFactor, BlendFactor, sizeof(CurrentBlendFactor))
408     Вызывает Direct3DDeviceIMContext->OMSetBlendState(CurrentBlendState, BlendFactor, SampleMask)
410   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
411   Ветка препроцессора — #else
412     Вызывает Direct3DDeviceIMContext->OMSetBlendState(CurrentBlendState, BlendFactor, SampleMask)
```

<a id="sym-1604173"></a>

## FD3D11StateCacheBase::SetDepthStencilState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 416 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetDepthStencilState(ID3D11DepthStencilState * State,uint32 RefStencil)
```

AST · строки 416–430

```
418 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
419   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
420   Если ((CurrentDepthStencilState != State || CurrentReferenceStencil != RefStencil) || GD3D11SkipStateCaching)
422     Записывает в CurrentDepthStencilState значение State
423     Записывает в CurrentReferenceStencil значение RefStencil
424     Вызывает Direct3DDeviceIMContext->OMSetDepthStencilState(State, RefStencil)
426   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
427   Ветка препроцессора — #else
428     Вызывает Direct3DDeviceIMContext->OMSetDepthStencilState(State, RefStencil)
```

<a id="sym-1604174"></a>

## FD3D11StateCacheBase::SetStencilRef

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 432 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetStencilRef(uint32 RefStencil)
```

AST · строки 432–445

```
434 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
435   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
436   Если (CurrentReferenceStencil != RefStencil || GD3D11SkipStateCaching)
438     Записывает в CurrentReferenceStencil значение RefStencil
439     Вызывает Direct3DDeviceIMContext->OMSetDepthStencilState(CurrentDepthStencilState, RefStencil)
441   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
442   Ветка препроцессора — #else
443     Вызывает Direct3DDeviceIMContext->OMSetDepthStencilState(CurrentDepthStencilState, RefStencil)
```

<a id="sym-1604175"></a>

## FD3D11StateCacheBase::SetVertexShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 447 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetVertexShader(ID3D11VertexShader * Shader)
```

AST · строки 447–460

```
449 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
450   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
451   Если ((CurrentVertexShader != Shader) || GD3D11SkipStateCaching)
453     Записывает в CurrentVertexShader значение Shader
454     Вызывает Direct3DDeviceIMContext->VSSetShader(Shader, nullptr, 0)
456   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
457   Ветка препроцессора — #else
458     Вызывает Direct3DDeviceIMContext->VSSetShader(Shader, nullptr, 0)
```

<a id="sym-1604176"></a>

## FD3D11StateCacheBase::GetVertexShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 462 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::GetVertexShader(ID3D11VertexShader ** VertexShader)
```

AST · строки 462–473

```
464 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
465   Записывает в *VertexShader значение CurrentVertexShader
466   Если (CurrentVertexShader)
468     Вызывает CurrentVertexShader->AddRef()
470   Ветка препроцессора — #else
471     Вызывает Direct3DDeviceIMContext->VSGetShader(VertexShader, nullptr, nullptr)
```

<a id="sym-1604177"></a>

## FD3D11StateCacheBase::SetGeometryShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 475 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetGeometryShader(ID3D11GeometryShader * Shader)
```

AST · строки 475–488

```
477 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
478   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
479   Если ((CurrentGeometryShader != Shader) || GD3D11SkipStateCaching)
481     Записывает в CurrentGeometryShader значение Shader
482     Вызывает Direct3DDeviceIMContext->GSSetShader(Shader, nullptr, 0)
484   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
485   Ветка препроцессора — #else
486     Вызывает Direct3DDeviceIMContext->GSSetShader(Shader, nullptr, 0)
```

<a id="sym-1604178"></a>

## FD3D11StateCacheBase::GetGeometryShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 490 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::GetGeometryShader(ID3D11GeometryShader ** GeometryShader)
```

AST · строки 490–501

```
492 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
493   Записывает в *GeometryShader значение CurrentGeometryShader
494   Если (CurrentGeometryShader)
496     Вызывает CurrentGeometryShader->AddRef()
498   Ветка препроцессора — #else
499     Вызывает Direct3DDeviceIMContext->GSGetShader(GeometryShader, nullptr, nullptr)
```

<a id="sym-1604179"></a>

## FD3D11StateCacheBase::SetPixelShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 503 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetPixelShader(ID3D11PixelShader * Shader)
```

AST · строки 503–516

```
505 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
506   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
507   Если ((CurrentPixelShader != Shader) || GD3D11SkipStateCaching)
509     Записывает в CurrentPixelShader значение Shader
510     Вызывает Direct3DDeviceIMContext->PSSetShader(Shader, nullptr, 0)
512   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
513   Ветка препроцессора — #else
514     Вызывает Direct3DDeviceIMContext->PSSetShader(Shader, nullptr, 0)
```

<a id="sym-1604180"></a>

## FD3D11StateCacheBase::GetPixelShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 518 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::GetPixelShader(ID3D11PixelShader ** PixelShader)
```

AST · строки 518–529

```
520 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
521   Записывает в *PixelShader значение CurrentPixelShader
522   Если (CurrentPixelShader)
524     Вызывает CurrentPixelShader->AddRef()
526   Ветка препроцессора — #else
527     Вызывает Direct3DDeviceIMContext->PSGetShader(PixelShader, nullptr, nullptr)
```

<a id="sym-1604181"></a>

## FD3D11StateCacheBase::SetComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 531 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetComputeShader(ID3D11ComputeShader * Shader)
```

AST · строки 531–544

```
533 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
534   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
535   Если ((CurrentComputeShader != Shader) || GD3D11SkipStateCaching)
537     Записывает в CurrentComputeShader значение Shader
538     Вызывает Direct3DDeviceIMContext->CSSetShader(Shader, nullptr, 0)
540   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
541   Ветка препроцессора — #else
542     Вызывает Direct3DDeviceIMContext->CSSetShader(Shader, nullptr, 0)
```

<a id="sym-1604182"></a>

## FD3D11StateCacheBase::GetComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 546 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::GetComputeShader(ID3D11ComputeShader ** ComputeShader)
```

AST · строки 546–557

```
548 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
549   Записывает в *ComputeShader значение CurrentComputeShader
550   Если (CurrentComputeShader)
552     Вызывает CurrentComputeShader->AddRef()
554   Ветка препроцессора — #else
555     Вызывает Direct3DDeviceIMContext->CSGetShader(ComputeShader, nullptr, nullptr)
```

<a id="sym-1604183"></a>

## FD3D11StateCacheBase::SetStreamStrides

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 559 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetStreamStrides(const uint16 * InStreamStrides)
```

AST · строки 559–562

```
561 Вызывает FMemory::Memcpy(StreamStrides, InStreamStrides, sizeof(StreamStrides))
```

<a id="sym-1604184"></a>

## FD3D11StateCacheBase::SetInputLayout

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 564 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetInputLayout(ID3D11InputLayout * InputLayout)
```

AST · строки 564–577

```
566 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
567   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
568   Если ((CurrentInputLayout != InputLayout) || GD3D11SkipStateCaching)
570     Записывает в CurrentInputLayout значение InputLayout
571     Вызывает Direct3DDeviceIMContext->IASetInputLayout(InputLayout)
573   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
574   Ветка препроцессора — #else
575     Вызывает Direct3DDeviceIMContext->IASetInputLayout(InputLayout)
```

<a id="sym-1604185"></a>

## FD3D11StateCacheBase::SetStreamSource

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 579 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetStreamSource(ID3D11Buffer * VertexBuffer,uint32 StreamIndex,uint32 Stride,uint32 Offset)
```

AST · строки 579–583

```
581 Вызывает ensure(Stride == StreamStrides[StreamIndex])
582 Вызывает InternalSetStreamSource(VertexBuffer, StreamIndex, Stride, Offset)
```

<a id="sym-1604186"></a>

## FD3D11StateCacheBase::SetStreamSource

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 585 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetStreamSource(ID3D11Buffer * VertexBuffer,uint32 StreamIndex,uint32 Offset)
```

Передаёт управление InternalSetStreamSource с аргументами VertexBuffer, StreamIndex, StreamStrides[StreamIndex], Offset. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает InternalSetStreamSource(VertexBuffer, StreamIndex, StreamStrides[StreamIndex], Offset)
```

<a id="sym-1604187"></a>

## FD3D11StateCacheBase::SetIndexBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 592 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetIndexBuffer(ID3D11Buffer * IndexBuffer,DXGI_FORMAT Format,uint32 Offset)
```

Передаёт управление InternalSetIndexBuffer с аргументами IndexBuffer, Format, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 592–595

```
594 Вызывает InternalSetIndexBuffer(IndexBuffer, Format, Offset)
```

<a id="sym-1604188"></a>

## FD3D11StateCacheBase::SetPrimitiveTopology

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 597 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY PrimitiveTopology)
```

AST · строки 597–610

```
599 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
600   Вызывает D3D11_STATE_CACHE_VERIFY_PRE()
601   Если ((CurrentPrimitiveTopology != PrimitiveTopology) || GD3D11SkipStateCaching)
603     Записывает в CurrentPrimitiveTopology значение PrimitiveTopology
604     Вызывает Direct3DDeviceIMContext->IASetPrimitiveTopology(PrimitiveTopology)
606   Вызывает D3D11_STATE_CACHE_VERIFY_POST()
607   Ветка препроцессора — #else
608     Вызывает Direct3DDeviceIMContext->IASetPrimitiveTopology(PrimitiveTopology)
```

<a id="sym-1604189"></a>

## FD3D11StateCacheBase::FD3D11StateCacheBase

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 612 · function

```
FD3D11StateCacheBase::FD3D11StateCacheBase()
```

AST · строки 612–616

```
613 Инициализирует — : Direct3DDeviceIMContext(nullptr)
615 Вызывает FMemory::Memzero(CurrentShaderResourceViews, sizeof(CurrentShaderResourceViews))
```

<a id="sym-1604190"></a>

## FD3D11StateCacheBase::Init

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 618 · function

```
void FD3D11StateCacheBase::Init(ID3D11DeviceContext * InDeviceContext,bool bInAlwaysSetIndexBuffers=false)
```

AST · строки 618–625

```
620 Вызывает SetContext(InDeviceContext)
622 Ветка препроцессора — #if D3D11_ALLOW_STATE_CACHE
623   Записывает в bAlwaysSetIndexBuffers значение bInAlwaysSetIndexBuffers
```

<a id="sym-1604191"></a>

## FD3D11StateCacheBase::~FD3D11StateCacheBase

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 627 · prototype

```
FD3D11StateCacheBase::~FD3D11StateCacheBase()
```

Явное объявление · строки 627–627

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1604192"></a>

## FD3D11StateCacheBase::SetContext

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 629 · function

```
D3D11_STATE_CACHE_INLINE void FD3D11StateCacheBase::SetContext(ID3D11DeviceContext * InDeviceContext)
```

AST · строки 629–634

```
631 Записывает в Direct3DDeviceIMContext значение InDeviceContext
632 Вызывает ClearState()
633 Вызывает D3D11_STATE_CACHE_VERIFY()
```

<a id="sym-1604193"></a>

## FD3D11StateCacheBase::ClearState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 641 · prototype

```
void FD3D11StateCacheBase::ClearState()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604154)

Комментарий исходника

```
Clears all D3D11 State, setting all input/output resource slots, shaders, input layouts,
predications, scissor rectangles, depth-stencil state, rasterizer state, blend state,
sampler state, and viewports to NULL
```

<a id="sym-1604194"></a>

## FD3D11StateCacheBase::VerifySamplerStates

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 647 · prototype

```
void FD3D11StateCacheBase::VerifySamplerStates()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604148)

Комментарий исходника

```
Debug helper methods to verify cached state integrity.
```

<a id="sym-1604195"></a>

## FD3D11StateCacheBase::VerifyConstantBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 650 · prototype

```
void FD3D11StateCacheBase::VerifyConstantBuffers()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604149)

<a id="sym-1604196"></a>

## FD3D11StateCacheBase::VerifyShaderResourceViews

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 653 · prototype

```
void FD3D11StateCacheBase::VerifyShaderResourceViews()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604150)

<a id="sym-1604197"></a>

## FD3D11StateCacheBase::VerifyCacheStatePre

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 655 · prototype

```
void FD3D11StateCacheBase::VerifyCacheStatePre()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604151)

<a id="sym-1604198"></a>

## FD3D11StateCacheBase::VerifyCacheStatePost

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 656 · prototype

```
void FD3D11StateCacheBase::VerifyCacheStatePost()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604152)

<a id="sym-1604199"></a>

## FD3D11StateCacheBase::VerifyCacheState

Source/Runtime/Windows/D3D11RHI/Private/D3D11StateCachePrivate.h, строка 657 · prototype

```
void FD3D11StateCacheBase::VerifyCacheState()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604153)

<a id="sym-1604200"></a>

## UpdateD3D11TextureStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 42 · function

```
void UpdateD3D11TextureStats(FD3D11Texture & Texture,bool bAllocating)
```

AST · строки 42–91

```
44 Объявляет — const FRHITextureDesc& TextureDesc = Texture.GetDesc();
46 Объявляет — uint32 BindFlags;
47 Если (TextureDesc.IsTexture3D())
49   Объявляет — D3D11_TEXTURE3D_DESC Desc;
50   Вызывает Texture.GetD3D11Texture3D()->GetDesc(&Desc)
51   Записывает в BindFlags значение Desc.BindFlags
53 Иначе
55   Объявляет — D3D11_TEXTURE2D_DESC Desc;
56   Вызывает Texture.GetD3D11Texture2D()->GetDesc(&Desc)
57   Записывает в BindFlags значение Desc.BindFlags
60 Объявляет — const uint64 TextureSize = Texture.GetMemorySize();
62 Объявляет — const bool bOnlyStreamableTexturesInTexturePool = false;
63 Вызывает UE::RHICore::UpdateGlobalTextureStats(TextureDesc, TextureSize, bOnlyStreamableTexturesInTexturePool, bAllocating)
65 Если (bAllocating)
67   Вызывает INC_DWORD_STAT(STAT_D3D11TexturesAllocated)
69 Иначе
71   Вызывает INC_DWORD_STAT(STAT_D3D11TexturesReleased)
76 Если (bAllocating)
78   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Texture.GetResource(), TextureSize, ELLMTag::GraphicsPlatform))
79   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default , Texture.GetResource(), TextureSize, ELLMTag::Textures))
81   Вызывает LLM(UE_MEMSCOPE_DEFAULT(ELLMTag::Textures))
82   Вызывает MemoryTrace_Alloc((uint64)Texture.GetResource(), TextureSize, 1024, EMemoryTraceRootHeap::VideoMemory)
85 Иначе
87   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Texture.GetResource()))
88   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default , Texture.GetResource()))
89   Вызывает MemoryTrace_Free((uint64)Texture.GetResource(), EMemoryTraceRootHeap::VideoMemory)
```

<a id="sym-1604201"></a>

## FD3D11DynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 93 · function

```
FDynamicRHI::FRHICalcTextureSizeResult FD3D11DynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

AST · строки 93–101

```
97 Объявляет — FDynamicRHI::FRHICalcTextureSizeResult Result;
98 Записывает в Result.Size значение Desc.CalcMemorySizeEstimate(FirstMipIndex)
99 Записывает в Result.Align значение 1
100 Возвращает Result
```

<a id="sym-1604202"></a>

## FD3D11DynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 103 · function

```
void FD3D11DynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

AST · строки 103–113

```
105 Вызывает UE::RHICore::FillBaselineTextureMemoryStats(OutStats)
107 Записывает в OutStats.DedicatedVideoMemory значение FD3D11GlobalStats::GDedicatedVideoMemory
108 Записывает в OutStats.DedicatedSystemMemory значение FD3D11GlobalStats::GDedicatedSystemMemory
109 Записывает в OutStats.SharedSystemMemory значение FD3D11GlobalStats::GSharedSystemMemory
110 Записывает в OutStats.TotalGraphicsMemory значение FD3D11GlobalStats::GTotalGraphicsMemory ? FD3D11GlobalStats::GTotalGraphicsMemory : -1
112 Записывает в OutStats.LargestContiguousAllocation значение OutStats.StreamingMemorySize
```

<a id="sym-1604203"></a>

## FD3D11DynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 115 · function

```
bool FD3D11DynamicRHI::RHIGetTextureMemoryVisualizeData(FColor *,int32,int32,int32,int32)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–119

```
118 Возвращает false
```

<a id="sym-1604204"></a>

## ApplyBC7SoftwareAdapterWorkaround

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 124 · function

```
void ApplyBC7SoftwareAdapterWorkaround(bool bSoftwareAdapter,D3D11_TEXTURE2D_DESC & Desc)
```

AST · строки 124–139

```
126 Если (bSoftwareAdapter)
128   Объявляет — bool bApplyWorkaround = Desc.Format == DXGI_FORMAT_BC7_TYPELESS && Desc.Usage == D3D11_USAGE_DEFAULT && Desc.MipLevels == 1 && Desc.ArraySize == 1 && Desc.CPUAccessFlags == 0;
134   Если (bApplyWorkaround)
136     Обновляет Desc.MiscFlags операцией |= с D3D11_RESOURCE_MISC_SHARED
```

<a id="sym-1604205"></a>

## SafeCreateTexture2D

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 147 · function

```
void SafeCreateTexture2D(ID3D11Device * Direct3DDevice,int32 UEFormat,const D3D11_TEXTURE2D_DESC * TextureDesc,const D3D11_SUBRESOURCE_DATA * SubResourceData,ID3D11Texture2D ** OutTexture2D,const TCHAR * DebugName)
```

AST с фрагментами · строки 147–194

```
149 Ветка препроцессора — #if GUARDED_TEXTURE_CREATES
150   Объявляет — bool bDriverCrash = true;
151   Операция — __try { #endif // #if GUARDED_TEXTURE_CREATES VERIFYD3D11CREATETEXTURERESULT( Direct3DDevice->CreateTexture2D(TextureDesc,SubResourceData,OutTexture2D), UEFormat, TextureDesc->Width, TextureDesc->Height, TextureDesc->ArraySize, TextureDesc->Format, TextureDesc->MipLevels, TextureDesc->BindFlags, TextureDesc->Usage, TextureDesc->CPUAccessFlags, TextureDesc->MiscFlags, TextureDesc->SampleDesc.Count, TextureDesc->SampleDesc.Quality, SubResourceData ? SubResourceData->pSysMem : nullptr, SubResourceData ? SubResourceData->SysMemPitch : 0, SubResourceData ? SubResourceData->SysMemSlicePitch : 0, Direct3DDevice, DebugName ); #if GUARDED_TEXTURE_CREATES bDriverCrash = false; } __finally { if (bDriverCrash) { UE_LOGF(LogD3D11RHI,Error, "Driver crashed while creating texture: %ux%ux%u %ls(0x%08x) with %u mips, PF_ %d", TextureDesc->Width, TextureDesc->Height, TextureDesc->ArraySize, UE::DXGIUtilities::GetFormatString(TextureDesc->Format), (uint32)TextureDesc->Format, TextureDesc->MipLevels, UEFormat ); } }
```

<a id="sym-1604206"></a>

## SafeCreateTexture3D

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 196 · function

```
void SafeCreateTexture3D(FD3D11Device * Direct3DDevice,int32 UEFormat,const D3D11_TEXTURE3D_DESC * TextureDesc,const D3D11_SUBRESOURCE_DATA * SubResourceData,ID3D11Texture3D ** OutTexture2D,const TCHAR * DebugName)
```

AST с фрагментами · строки 196–243

```
198 Ветка препроцессора — #if GUARDED_TEXTURE_CREATES
199   Объявляет — bool bDriverCrash = true;
200   Операция — __try { #endif // #if GUARDED_TEXTURE_CREATES VERIFYD3D11CREATETEXTURERESULT( Direct3DDevice->CreateTexture3D(TextureDesc,SubResourceData,OutTexture2D), UEFormat, TextureDesc->Width, TextureDesc->Height, TextureDesc->Depth, TextureDesc->Format, TextureDesc->MipLevels, TextureDesc->BindFlags, TextureDesc->Usage, TextureDesc->CPUAccessFlags, TextureDesc->MiscFlags, 0, 0, SubResourceData ? SubResourceData->pSysMem : nullptr, SubResourceData ? SubResourceData->SysMemPitch : 0, SubResourceData ? SubResourceData->SysMemSlicePitch : 0, Direct3DDevice, DebugName ); #if GUARDED_TEXTURE_CREATES bDriverCrash = false; } __finally { if (bDriverCrash) { UE_LOGF(LogD3D11RHI,Error, "Driver crashed while creating texture: %ux%ux%u %ls(0x%08x) with %u mips, PF_ %d", TextureDesc->Width, TextureDesc->Height, TextureDesc->Depth, UE::DXGIUtilities::GetFormatString(TextureDesc->Format), (uint32)TextureDesc->Format, TextureDesc->MipLevels, UEFormat ); } }
```

<a id="sym-1604207"></a>

## FD3D11DynamicRHI::BeginCreateTextureInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 245 · function

```
FD3D11Texture * FD3D11DynamicRHI::BeginCreateTextureInternal(const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 245–249

```
247 Объявляет — FD3D11Texture* Texture = new FD3D11Texture(CreateDesc);
248 Возвращает Texture
```

<a id="sym-1604208"></a>

## GetMaxMSAAQuality

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 251 · function

```
uint32 GetMaxMSAAQuality(uint32 SampleCount)
```

AST · строки 251–258

```
253 Если (SampleCount <= DX_MAX_MSAA_COUNT)
255   Возвращает 0
257 Возвращает 0xffffffff
```

<a id="sym-1604209"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 267 · prototype

```
ENUM_CLASS_FLAGS(ED3D11TextureCreateViewFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1604210"></a>

## SetupD3D11TextureCommonDesc

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 271 · function

```
ED3D11TextureCreateViewFlags SetupD3D11TextureCommonDesc(TDesc & D3D11Desc,const FRHITextureDesc & TextureDesc,DXGI_FORMAT PlatformResourceFormat)
```

AST · строки 271–413

```
273 Вызывает FMemory::Memzero(D3D11Desc)
275 Объявляет — const bool bTextureArray = TextureDesc.IsTextureArray();
276 Объявляет — const bool bCubeTexture = TextureDesc.IsTextureCube();
277 Объявляет — const uint32 SizeX = TextureDesc.Extent.X;
278 Объявляет — const uint32 SizeY = TextureDesc.Extent.Y;
279 Объявляет — const uint32 SizeZ = bCubeTexture ? TextureDesc.ArraySize * 6 : TextureDesc.ArraySize;
280 Объявляет — const EPixelFormat Format = TextureDesc.Format;
281 Объявляет — const uint32 NumMips = TextureDesc.NumMips;
282 Объявляет — const uint32 NumSamples = TextureDesc.NumSamples;
283 Объявляет — const ETextureCreateFlags Flags = TextureDesc.Flags;
285 Вызывает check(SizeX > 0 && SizeY > 0 && NumMips > 0)
287 Объявляет — const bool bSRGB = EnumHasAnyFlags(Flags, ETextureCreateFlags::SRGB);
289 Объявляет — uint32 CPUAccessFlags = 0;
290 Объявляет — D3D11_USAGE TextureUsage = D3D11_USAGE_DEFAULT;
291 Объявляет — bool bCreateShaderResource = true;
293 Объявляет — uint32 ActualMSAAQuality = GetMaxMSAAQuality(NumSamples);
294 Вызывает check(ActualMSAAQuality != 0xffffffff)
295 Вызывает check(NumSamples == 1 || !EnumHasAnyFlags(Flags, ETextureCreateFlags::Shared))
297 Объявляет — const bool bIsMultisampled = NumSamples > 1;
299 Если (EnumHasAnyFlags(Flags, ETextureCreateFlags::CPUReadback))
301   Вызывает check(!EnumHasAnyFlags(Flags, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::DepthStencilTargetable | ETextureCreateFlags::ShaderResource))
303   Записывает в CPUAccessFlags значение D3D11_CPU_ACCESS_READ
304   Записывает в TextureUsage значение D3D11_USAGE_STAGING
305   Записывает в bCreateShaderResource значение false
308 Если (EnumHasAnyFlags(Flags, ETextureCreateFlags::CPUWritable))
310   Записывает в CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE
311   Записывает в TextureUsage значение D3D11_USAGE_STAGING
312   Записывает в bCreateShaderResource значение false
316 Записывает в D3D11Desc.Width значение SizeX
317 Записывает в D3D11Desc.Height значение SizeY
318 Записывает в D3D11Desc.MipLevels значение NumMips
319 Записывает в D3D11Desc.Format значение PlatformResourceFormat
320 Записывает в D3D11Desc.Usage значение TextureUsage
321 Записывает в D3D11Desc.BindFlags значение bCreateShaderResource ? D3D11_BIND_SHADER_RESOURCE : 0
322 Записывает в D3D11Desc.CPUAccessFlags значение CPUAccessFlags
323 Записывает в D3D11Desc.MiscFlags значение bCubeTexture ? D3D11_RESOURCE_MISC_TEXTURECUBE : 0
327 Если (Format == PF_NV12 || Format == PF_P010)
331   Записывает в bCreateShaderResource значение false
334 Если (EnumHasAnyFlags(Flags, ETextureCreateFlags::DisableSRVCreation))
336   Записывает в bCreateShaderResource значение false
339 Если (EnumHasAnyFlags(Flags, ETextureCreateFlags::Shared))
341   Если (GCVarUseSharedKeyedMutex->GetInt() != 0)
343     Обновляет D3D11Desc.MiscFlags операцией |= с D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX
345   Иначе
347     Обновляет D3D11Desc.MiscFlags операцией |= с D3D11_RESOURCE_MISC_SHARED
352 Объявляет — bool bCreateRTV = false;
353 Объявляет — bool bCreateDSV = false;
355 Если (EnumHasAnyFlags(Flags, ETextureCreateFlags::RenderTargetable))
357   Вызывает check(!EnumHasAnyFlags(Flags, ETextureCreateFlags::DepthStencilTargetable | ETextureCreateFlags::ResolveTargetable))
358   Обновляет D3D11Desc.BindFlags операцией |= с D3D11_BIND_RENDER_TARGET
359   Записывает в bCreateRTV значение true
361 Иначе
361   Если (EnumHasAnyFlags(Flags, ETextureCreateFlags::DepthStencilTargetable))
363     Вызывает check(!EnumHasAnyFlags(Flags, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ResolveTargetable))
364     Обновляет D3D11Desc.BindFlags операцией |= с D3D11_BIND_DEPTH_STENCIL
365     Записывает в bCreateDSV значение true
367   Иначе
367     Если (EnumHasAnyFlags(Flags, ETextureCreateFlags::ResolveTargetable))
369       Вызывает check(!EnumHasAnyFlags(Flags, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::DepthStencilTargetable))
370       Если (Format == PF_DepthStencil || Format == PF_ShadowDepth || Format == PF_D24)
372         Обновляет D3D11Desc.BindFlags операцией |= с D3D11_BIND_DEPTH_STENCIL
373         Записывает в bCreateDSV значение true
375       Иначе
377         Обновляет D3D11Desc.BindFlags операцией |= с D3D11_BIND_RENDER_TARGET
378         Записывает в bCreateRTV значение true
383 Если (Format == PF_NV12 || Format == PF_P010)
385   Записывает в bCreateRTV значение false
388 Если (EnumHasAnyFlags(Flags, ETextureCreateFlags::UAV))
390   Обновляет D3D11Desc.BindFlags операцией |= с D3D11_BIND_UNORDERED_ACCESS
393 Если (bCreateDSV && !EnumHasAnyFlags(Flags, ETextureCreateFlags::ShaderResource))
395   Обновляет D3D11Desc.BindFlags операцией &= с ~D3D11_BIND_SHADER_RESOURCE
396   Записывает в bCreateShaderResource значение false
399 Объявляет — ED3D11TextureCreateViewFlags CreateViewFlags = ED3D11TextureCreateViewFlags::None;
400 Если (bCreateShaderResource)
402   Вызывает EnumAddFlags(CreateViewFlags, ED3D11TextureCreateViewFlags::SRV)
404 Если (bCreateRTV)
406   Вызывает EnumAddFlags(CreateViewFlags, ED3D11TextureCreateViewFlags::RTV)
408 Если (bCreateDSV)
410   Вызывает EnumAddFlags(CreateViewFlags, ED3D11TextureCreateViewFlags::DSV)
412 Возвращает CreateViewFlags
```

<a id="sym-1604211"></a>

## CreateRTV

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 415 · function

```
TRefCountPtr<ID3D11RenderTargetView> CreateRTV(FD3D11Device * Direct3DDevice,ID3D11Resource * Resource,const FRHITextureDesc & TextureDesc,DXGI_FORMAT PlatformResourceFormat,uint32 MipIndex,uint32 SliceIndex,uint32 SliceCount)
```

AST · строки 415–463

```
417 Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
418 Вызывает FMemory::Memzero(RTVDesc)
420 Записывает в RTVDesc.Format значение UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::SRGB))
422 Если (TextureDesc.IsTexture3D())
424   Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE3D
425   Записывает в RTVDesc.Texture3D.MipSlice значение MipIndex
426   Записывает в RTVDesc.Texture3D.FirstWSlice значение 0
427   Записывает в RTVDesc.Texture3D.WSize значение TextureDesc.Depth
429 Иначе
429   Если (TextureDesc.IsTextureArray() || TextureDesc.IsTextureCube())
431     Если (TextureDesc.NumSamples > 1)
433       Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY
434       Записывает в RTVDesc.Texture2DMSArray.FirstArraySlice значение SliceIndex
435       Записывает в RTVDesc.Texture2DMSArray.ArraySize значение SliceCount
437     Иначе
439       Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2DARRAY
440       Записывает в RTVDesc.Texture2DArray.FirstArraySlice значение SliceIndex
441       Записывает в RTVDesc.Texture2DArray.ArraySize значение SliceCount
442       Записывает в RTVDesc.Texture2DArray.MipSlice значение MipIndex
445   Иначе
447     Если (TextureDesc.NumSamples > 1)
449       Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2DMS
452     Иначе
454       Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2D
455       Записывает в RTVDesc.Texture2D.MipSlice значение MipIndex
459 Объявляет — TRefCountPtr<ID3D11RenderTargetView> RenderTargetView;
460 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateRenderTargetView(Resource, &RTVDesc, RenderTargetView.GetInitReference()), Direct3DDevice)
462 Возвращает RenderTargetView
```

<a id="sym-1604212"></a>

## CreateSRV

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 465 · function

```
TRefCountPtr<ID3D11ShaderResourceView> CreateSRV(FD3D11Device * Direct3DDevice,ID3D11Resource * Resource,const FRHITextureDesc & TextureDesc,DXGI_FORMAT PlatformResourceFormat)
```

AST · строки 465–530

```
467 Объявляет — const DXGI_FORMAT PlatformShaderResourceFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::SRGB));
469 Объявляет — D3D11_SHADER_RESOURCE_VIEW_DESC SRVDesc;
470 Вызывает FMemory::Memzero(SRVDesc)
472 Записывает в SRVDesc.Format значение PlatformShaderResourceFormat
474 Выбор ветви — switch (TextureDesc.Dimension)
476   Ветка ETextureDimension::Texture2D
477     Если (TextureDesc.NumSamples > 1)
479       Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DMS
482     Иначе
484       Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2D
485       Записывает в SRVDesc.Texture2D.MostDetailedMip значение 0
486       Записывает в SRVDesc.Texture2D.MipLevels значение TextureDesc.NumMips
488     Выходит из ближайшего цикла или switch — break;
489   Ветка ETextureDimension::Texture2DArray
490     Если (TextureDesc.NumSamples > 1)
492       Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY
493       Записывает в SRVDesc.Texture2DMSArray.FirstArraySlice значение 0
494       Записывает в SRVDesc.Texture2DMSArray.ArraySize значение TextureDesc.ArraySize
496     Иначе
498       Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DARRAY
499       Записывает в SRVDesc.Texture2DArray.MostDetailedMip значение 0
500       Записывает в SRVDesc.Texture2DArray.MipLevels значение TextureDesc.NumMips
501       Записывает в SRVDesc.Texture2DArray.FirstArraySlice значение 0
502       Записывает в SRVDesc.Texture2DArray.ArraySize значение TextureDesc.ArraySize
504     Выходит из ближайшего цикла или switch — break;
505   Ветка ETextureDimension::Texture3D
506     Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE3D
507     Записывает в SRVDesc.Texture3D.MipLevels значение TextureDesc.NumMips
508     Записывает в SRVDesc.Texture3D.MostDetailedMip значение 0
509     Выходит из ближайшего цикла или switch — break;
510   Ветка ETextureDimension::TextureCube
511     Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURECUBE
512     Записывает в SRVDesc.TextureCube.MostDetailedMip значение 0
513     Записывает в SRVDesc.TextureCube.MipLevels значение TextureDesc.NumMips
514     Выходит из ближайшего цикла или switch — break;
515   Ветка ETextureDimension::TextureCubeArray
516     Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURECUBEARRAY
517     Записывает в SRVDesc.TextureCubeArray.MostDetailedMip значение 0
518     Записывает в SRVDesc.TextureCubeArray.MipLevels значение TextureDesc.NumMips
519     Записывает в SRVDesc.TextureCubeArray.First2DArrayFace значение 0
520     Записывает в SRVDesc.TextureCubeArray.NumCubes значение TextureDesc.ArraySize
521     Выходит из ближайшего цикла или switch — break;
522   Ветка default
523     Выходит из ближайшего цикла или switch — break;
526 Объявляет — TRefCountPtr<ID3D11ShaderResourceView> SRV;
527 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateShaderResourceView(Resource, &SRVDesc, SRV.GetInitReference()), Direct3DDevice)
529 Возвращает SRV
```

<a id="sym-1604213"></a>

## FD3D11DynamicRHI::FinalizeCreateTexture2DInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 532 · function

```
void FD3D11DynamicRHI::FinalizeCreateTexture2DInternal(FD3D11Texture * Texture,TConstArrayView<D3D11_SUBRESOURCE_DATA> InitialData)
```

AST с фрагментами · строки 532–696

```
534 Объявляет — const FString DebugName = Texture->GetName().ToString();
535 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
537 Вызывает check(!TextureDesc.IsTexture3D())
539 Объявляет — const bool bTextureArray = TextureDesc.IsTextureArray();
540 Объявляет — const bool bCubeTexture = TextureDesc.IsTextureCube();
541 Объявляет — const uint32 SizeX = TextureDesc.Extent.X;
542 Объявляет — const uint32 SizeY = TextureDesc.Extent.Y;
543 Объявляет — const uint32 SizeZ = bCubeTexture ? TextureDesc.ArraySize * 6 : TextureDesc.ArraySize;
544 Объявляет — const EPixelFormat Format = TextureDesc.Format;
545 Объявляет — const uint32 NumMips = TextureDesc.NumMips;
546 Объявляет — const uint32 NumSamples = TextureDesc.NumSamples;
547 Объявляет — const ETextureCreateFlags Flags = TextureDesc.Flags;
549 Вызывает check(SizeX > 0 && SizeY > 0 && NumMips > 0)
551 Если (bCubeTexture)
553   Вызывает checkf(SizeX <= GetMaxCubeTextureDimension(), TEXT("Requested cube texture size too large: %i, Max: %i, DebugName: '%s'"), SizeX, GetMaxCubeTextureDimension(), *DebugName)
554   Вызывает check(SizeX == SizeY)
556 Иначе
558   Вызывает checkf(SizeX <= GetMax2DTextureDimension(), TEXT("Requested texture2d x size too large: %i, Max: %i, DebugName: '%s'"), SizeX, GetMax2DTextureDimension(), *DebugName)
559   Вызывает checkf(SizeY <= GetMax2DTextureDimension(), TEXT("Requested texture2d y size too large: %i, Max: %i, DebugName: '%s'"), SizeY, GetMax2DTextureDimension(), *DebugName)
562 Если (bTextureArray)
564   Вызывает checkf(SizeZ <= GetMaxTextureArrayLayers(), TEXT("Requested texture array size too large: %i, Max: %i, DebugName: '%s'"), SizeZ, GetMaxTextureArrayLayers(), *DebugName)
567 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11CreateTextureTime)
569 Объявляет — const DXGI_FORMAT PlatformResourceFormat = UE::DXGIUtilities::GetPlatformTextureResourceFormat(Format, Flags);
571 Объявляет — const uint32 ActualMSAAQuality = GetMaxMSAAQuality(TextureDesc.NumSamples);
572 Вызывает check(ActualMSAAQuality != 0xffffffff)
573 Вызывает check(TextureDesc.NumSamples == 1 || !EnumHasAnyFlags(Flags, ETextureCreateFlags::Shared))
576 Объявляет — D3D11_TEXTURE2D_DESC Desc;
578 Объявляет — ED3D11TextureCreateViewFlags CreateViewFlags = SetupD3D11TextureCommonDesc(Desc, TextureDesc, PlatformResourceFormat);
581 Записывает в Desc.ArraySize значение SizeZ
582 Записывает в Desc.SampleDesc.Count значение NumSamples
583 Записывает в Desc.SampleDesc.Quality значение ActualMSAAQuality
585 Вызывает ApplyBC7SoftwareAdapterWorkaround(Adapter.bSoftwareAdapter, Desc)
587 Объявляет — const D3D11_SUBRESOURCE_DATA* pSubresourceData = nullptr;
588 Если (InitialData.Num())
591   Вызывает check(InitialData.Num() == NumMips * SizeZ)
592   Записывает в pSubresourceData значение InitialData.GetData()
595 Объявляет — TRefCountPtr<ID3D11Texture2D> TextureResource;
597 Ветка препроцессора — #if INTEL_EXTENSIONS
598   Если (EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::Atomic64Compatible) && IsRHIDeviceIntel() && GRHIGlobals.SupportsAtomicUInt64)
600     Объявляет — INTC_D3D11_TEXTURE2D_DESC IntelDesc{};
601     Записывает в IntelDesc.EmulatedTyped64bitAtomics значение true
602     Записывает в IntelDesc.pD3D11Desc значение &Desc
604     Вызывает VERIFYD3D11RESULT(INTC_D3D11_CreateTexture2D(IntelExtensionContext, &IntelDesc, pSubresourceData, TextureResource.GetInitReference()))
606   Фрагмент с неоднозначным синтаксисом — else
609 Вызывает SafeCreateTexture2D(Direct3DDevice, Format, &Desc, pSubresourceData, TextureResource.GetInitReference(), *DebugName)
612 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
613   Если (Texture->GetName() != NAME_None)
615     Вызывает SetD3D11ObjectName(TextureResource, DebugName)
619 Объявляет — TArray<TRefCountPtr<ID3D11RenderTargetView>> RenderTargetViews;
620 Объявляет — bool bCreatedRTVPerSlice = false;
622 Если (EnumHasAnyFlags(CreateViewFlags, ED3D11TextureCreateViewFlags::RTV))
624   Если (EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::TargetArraySlicesIndependently) && (TextureDesc.IsTextureArray() || TextureDesc.IsTextureCube()))
626     Записывает в bCreatedRTVPerSlice значение true
628     Цикл — for (uint32 MipIndex = 0; MipIndex < NumMips; MipIndex++)
630       Цикл — for (uint32 SliceIndex = 0; SliceIndex < Desc.ArraySize; SliceIndex++)
632         Вызывает RenderTargetViews.Emplace(CreateRTV(Direct3DDevice, TextureResource, TextureDesc, PlatformResourceFormat, MipIndex, SliceIndex, 1))
636   Иначе
638     Цикл — for (uint32 MipIndex = 0; MipIndex < NumMips; MipIndex++)
640       Вызывает RenderTargetViews.Emplace(CreateRTV(Direct3DDevice, TextureResource, TextureDesc, PlatformResourceFormat, MipIndex, 0, Desc.ArraySize))
645 Объявляет — TRefCountPtr<ID3D11DepthStencilView> DepthStencilViews[FExclusiveDepthStencil::MaxIndex];
647 Если (EnumHasAnyFlags(CreateViewFlags, ED3D11TextureCreateViewFlags::DSV))
649   Объявляет — const D3D11_DSV_DIMENSION DSVDimension = (bTextureArray || bCubeTexture) ? (TextureDesc.NumSamples > 1 ? D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY : D3D11_DSV_DIMENSION_TEXTURE2DARRAY) : (TextureDesc.NumSamples > 1 ? D3D11_DSV_DIMENSION_TEXTURE2DMS : D3D11_DSV_DIMENSION_TEXTURE2D);
655   Объявляет — CD3D11_DEPTH_STENCIL_VIEW_DESC DSVDesc( DSVDimension, UE::DXGIUtilities::FindDepthStencilFormat((DXGI_FORMAT)GPixelFormats[TextureDesc.Format].PlatformFormat), 0, // MipSlice 0, // FirstArraySlice Desc.ArraySize, 0 // Flags );
664   Цикл — for (uint32 AccessType = 0; AccessType < FExclusiveDepthStencil::MaxIndex; ++AccessType)
669     Записывает в DSVDesc.Flags значение (AccessType & FExclusiveDepthStencil::DepthRead_StencilWrite) ? D3D11_DSV_READ_ONLY_DEPTH : 0
670     Если (UE::DXGIUtilities::HasStencilBits(DSVDesc.Format))
672       Обновляет DSVDesc.Flags операцией |= с (AccessType & FExclusiveDepthStencil::DepthWrite_StencilRead) ? D3D11_DSV_READ_ONLY_STENCIL : 0
674     Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateDepthStencilView(TextureResource,&DSVDesc,DepthStencilViews[AccessType].GetInitReference()), Direct3DDevice)
677 Вызывает check(IsValidRef(TextureResource))
680 Объявляет — TRefCountPtr<ID3D11ShaderResourceView> ShaderResourceView;
682 Если (EnumHasAnyFlags(CreateViewFlags, ED3D11TextureCreateViewFlags::SRV))
684   Записывает в ShaderResourceView значение CreateSRV(Direct3DDevice, TextureResource, TextureDesc, PlatformResourceFormat)
685   Вызывает check(IsValidRef(ShaderResourceView))
688 Вызывает Texture->FinalizeCreation( TextureResource, ShaderResourceView, Desc.ArraySize, bCreatedRTVPerSlice, RenderTargetViews, DepthStencilViews )
```

<a id="sym-1604214"></a>

## FD3D11DynamicRHI::FinalizeCreateTexture3DInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 698 · function

```
void FD3D11DynamicRHI::FinalizeCreateTexture3DInternal(FD3D11Texture * Texture,TConstArrayView<D3D11_SUBRESOURCE_DATA> InitialData)
```

AST · строки 698–762

```
700 Объявляет — const FString DebugName = Texture->GetName().ToString();
701 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
703 Вызывает check(TextureDesc.IsTexture3D())
704 Вызывает check(TextureDesc.ArraySize == 1)
706 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11CreateTextureTime)
709 Вызывает check(!EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::DepthStencilTargetable | ETextureCreateFlags::ResolveTargetable))
711 Объявляет — const DXGI_FORMAT PlatformResourceFormat = UE::DXGIUtilities::GetPlatformTextureResourceFormat(TextureDesc.Format, TextureDesc.Flags);
714 Объявляет — D3D11_TEXTURE3D_DESC Desc;
716 Объявляет — const ED3D11TextureCreateViewFlags CreateViewFlags = SetupD3D11TextureCommonDesc(Desc, TextureDesc, PlatformResourceFormat);
719 Записывает в Desc.Depth значение TextureDesc.Depth
721 Объявляет — const D3D11_SUBRESOURCE_DATA* pSubresourceData = nullptr;
722 Если (InitialData.Num())
725   Вызывает check(InitialData.Num() == TextureDesc.NumMips)
726   Записывает в pSubresourceData значение InitialData.GetData()
729 Объявляет — TRefCountPtr<ID3D11Texture3D> TextureResource;
730 Вызывает SafeCreateTexture3D(Direct3DDevice, TextureDesc.Format, &Desc, pSubresourceData, TextureResource.GetInitReference(), *DebugName)
732 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
733   Если (Texture->GetName() != NAME_None)
735     Вызывает SetD3D11ObjectName(TextureResource, DebugName)
740 Объявляет — TRefCountPtr<ID3D11ShaderResourceView> ShaderResourceView;
742 Если (EnumHasAnyFlags(CreateViewFlags, ED3D11TextureCreateViewFlags::SRV))
744   Записывает в ShaderResourceView значение CreateSRV(Direct3DDevice, TextureResource, TextureDesc, PlatformResourceFormat)
747 Объявляет — TRefCountPtr<ID3D11RenderTargetView> RenderTargetView;
749 Если (EnumHasAnyFlags(CreateViewFlags, ED3D11TextureCreateViewFlags::RTV))
751   Записывает в RenderTargetView значение CreateRTV(Direct3DDevice, TextureResource, TextureDesc, PlatformResourceFormat, 0, 0, 1)
754 Вызывает Texture->FinalizeCreation( TextureResource, ShaderResourceView, 1, // InRTVArraySize false, // bInCreatedRTVsPerSlice { RenderTargetView }, {} )
```

<a id="sym-1604215"></a>

## FillSubresourceData

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 764 · function

```
const D3D11_SUBRESOURCE_DATA * FillSubresourceData(TArray<D3D11_SUBRESOURCE_DATA> & SubresourceData,const FRHITextureDesc & CreateDesc,TConstArrayView<uint8> InitialData)
```

AST · строки 764–807

```
766 Объявляет — const D3D11_SUBRESOURCE_DATA* pSubresourceData = nullptr;
768 Если (InitialData.Num())
770   Объявляет — const FPixelFormatInfo& PixelFormat = GPixelFormats[CreateDesc.Format];
772   Объявляет — const uint32 FaceCount = CreateDesc.IsTextureCube() ? 6 : 1;
773   Объявляет — const uint32 ArrayCount = CreateDesc.ArraySize * FaceCount;
774   Объявляет — const uint32 MipCount = CreateDesc.NumMips;
777   Вызывает SubresourceData.AddZeroed(MipCount * ArrayCount)
779   Объявляет — uint32 SliceOffset = 0;
780   Цикл — for (uint32 ArraySliceIndex = 0; ArraySliceIndex < ArrayCount; ++ArraySliceIndex)
782     Объявляет — uint32 MipOffset = 0;
783     Цикл — for (uint32 MipIndex = 0; MipIndex < MipCount; ++MipIndex)
785       Объявляет — const uint32 DataOffset = SliceOffset + MipOffset;
786       Объявляет — const uint32 SubResourceIndex = ArraySliceIndex * MipCount + MipIndex;
788       Объявляет — const FUintVector3 BlockCounts = UE::RHITextureUtils::CalculateMipBlockCounts(CreateDesc, MipIndex, PixelFormat);
790       Объявляет — const uint32 RowPitch = BlockCounts.X * PixelFormat.BlockBytes;
791       Объявляет — const uint32 SlicePitch = BlockCounts.Y * RowPitch;
793       Записывает в SubresourceData[SubResourceIndex].pSysMem значение &InitialData[DataOffset]
794       Записывает в SubresourceData[SubResourceIndex].SysMemPitch значение RowPitch
795       Записывает в SubresourceData[SubResourceIndex].SysMemSlicePitch значение SlicePitch
797       Обновляет MipOffset операцией += с SlicePitch * BlockCounts.Z
800     Обновляет SliceOffset операцией += с MipOffset
803   Записывает в pSubresourceData значение SubresourceData.GetData()
806 Возвращает pSubresourceData
```

<a id="sym-1604216"></a>

## FD3D11DynamicRHI::FinalizeCreateTextureInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 809 · function

```
FD3D11Texture * FD3D11DynamicRHI::FinalizeCreateTextureInternal(FD3D11Texture * Texture,const FRHITextureDesc & InDesc,TConstArrayView<uint8> InitialData)
```

AST · строки 809–824

```
811 Объявляет — TArray<D3D11_SUBRESOURCE_DATA> SubresourceData;
812 Вызывает FillSubresourceData(SubresourceData, InDesc, InitialData)
814 Если (InDesc.IsTexture3D())
816   Вызывает FinalizeCreateTexture3DInternal(Texture, TConstArrayView<D3D11_SUBRESOURCE_DATA>(SubresourceData))
818 Иначе
820   Вызывает FinalizeCreateTexture2DInternal(Texture, TConstArrayView<D3D11_SUBRESOURCE_DATA>(SubresourceData))
823 Возвращает Texture
```

<a id="sym-1604217"></a>

## FD3D11DynamicRHI::CreateTextureInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 826 · function

```
FD3D11Texture * FD3D11DynamicRHI::CreateTextureInternal(const FRHITextureCreateDesc & CreateDesc,TConstArrayView<uint8> InitialData)
```

AST · строки 826–833

```
828 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
829 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
830 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
831 Объявляет — FD3D11Texture* Texture = BeginCreateTextureInternal(CreateDesc);
832 Возвращает FinalizeCreateTextureInternal(Texture, CreateDesc, InitialData)
```

<a id="sym-1604218"></a>

## FD3D11DynamicRHI::RHICreateTextureInitializer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 835 · function

```
FRHITextureInitializer FD3D11DynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 835–875

```
837 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
838 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
839 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
841 Если (CreateDesc.InitAction == ERHITextureInitAction::Default)
843   Возвращает UE::RHICore::FDefaultTextureInitializer(RHICmdList, CreateTextureInternal(CreateDesc, {}))
846 Если (CreateDesc.InitAction == ERHITextureInitAction::BulkData)
848   Вызывает check(CreateDesc.BulkData)
850   Объявляет — FD3D11Texture* Texture = CreateTextureInternal(CreateDesc, CreateDesc.BulkData->GetBulkDataView<uint8>());
853   Вызывает CreateDesc.BulkData->Discard()
855   Возвращает UE::RHICore::FDefaultTextureInitializer(RHICmdList, Texture)
858 Если (CreateDesc.InitAction == ERHITextureInitAction::Initializer)
860   Объявляет — FD3D11Texture* Texture = BeginCreateTextureInternal(CreateDesc);
862   Объявляет — const uint64 UploadMemorySize = UE::RHITextureUtils::CalculateTextureSize(CreateDesc);
863   Объявляет — void* UploadMemory = FMemory::Malloc(UploadMemorySize, 16);
865   Возвращает UE::RHICore::FDefaultLayoutTextureInitializer(RHICmdList, Texture, UploadMemory, UploadMemorySize, [this, Texture = TRefCountPtr<FD3D11Texture>(Texture), UploadMemory = UE::RHICore::FInitializerScopedMemory(UploadMemory), UploadMemorySize](FRHICommandListBase& RHICmdList) mutable { TConstArrayView<uint8> InitialData(reinterpret_cast<const uint8*>(UploadMemory.Pointer), UploadMemorySize); return TRefCountPtr<FRHITexture>(FinalizeCreateTextureInternal(Texture, Texture->GetDesc(), InitialData)); })
874 Возвращает UE::RHICore::HandleUnknownTextureInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1604219"></a>

## FD3D11DynamicRHI::RHICreateTextureInitializer::__anon6ef908ca0102

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 867 · function

```
FD3D11DynamicRHI::RHICreateTextureInitializer::__anon6ef908ca0102(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 867–871

```
866 Захват лямбды — [this, Texture = TRefCountPtr<FD3D11Texture>(Texture), UploadMemory = UE::RHICore::FInitializerScopedMemory(UploadMemory), UploadMemorySize]
868 Объявляет — TConstArrayView<uint8> InitialData(reinterpret_cast<const uint8*>(UploadMemory.Pointer), UploadMemorySize);
870 Возвращает TRefCountPtr<FRHITexture>(FinalizeCreateTextureInternal(Texture, Texture->GetDesc(), InitialData))
```

<a id="sym-1604220"></a>

## FD3D11DynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 877 · function

```
FTextureRHIRef FD3D11DynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

AST · строки 877–935

```
879 Объявляет — const FPixelFormatInfo& PixelFormat = GPixelFormats[Format];
881 Объявляет — TArray<D3D11_SUBRESOURCE_DATA, TInlineAllocator<12>> SubresourceData;
882 Вызывает SubresourceData.SetNumUninitialized(NumMips)
884 Цикл — for (uint32 MipIndex = 0; MipIndex < NumInitialMips; ++MipIndex)
886   Объявляет — const uint32 NumBlocksX = UE::RHITextureUtils::CalculateMipBlockCount(SizeX, MipIndex, PixelFormat.BlockSizeX);
887   Объявляет — const uint32 NumBlocksY = UE::RHITextureUtils::CalculateMipBlockCount(SizeY, MipIndex, PixelFormat.BlockSizeY);
889   Записывает в SubresourceData[MipIndex].pSysMem значение InitialMipData[MipIndex]
890   Записывает в SubresourceData[MipIndex].SysMemPitch значение NumBlocksX * PixelFormat.BlockBytes
891   Записывает в SubresourceData[MipIndex].SysMemSlicePitch значение NumBlocksX * NumBlocksY * PixelFormat.BlockBytes
894 Объявляет — void* TempBuffer = ZeroBuffer;
895 Объявляет — uint32 TempBufferSize = ZeroBufferSize;
896 Цикл — for (uint32 MipIndex = NumInitialMips; MipIndex < NumMips; ++MipIndex)
898   Объявляет — const uint32 NumBlocksX = UE::RHITextureUtils::CalculateMipBlockCount(SizeX, MipIndex, PixelFormat.BlockSizeX);
899   Объявляет — const uint32 NumBlocksY = UE::RHITextureUtils::CalculateMipBlockCount(SizeY, MipIndex, PixelFormat.BlockSizeY);
901   Объявляет — uint32 MipSize = NumBlocksX * NumBlocksY * PixelFormat.BlockBytes;
903   Если (MipSize > TempBufferSize)
905     Вызывает UE_LOGF(LogD3D11RHI, Verbose, "Temp texture streaming buffer not large enough, needed %d bytes", MipSize)
906     Вызывает check(TempBufferSize == ZeroBufferSize)
907     Записывает в TempBufferSize значение MipSize
908     Записывает в TempBuffer значение FMemory::Malloc(TempBufferSize)
909     Вызывает FMemory::Memzero(TempBuffer, TempBufferSize)
912   Записывает в SubresourceData[MipIndex].pSysMem значение TempBuffer
913   Записывает в SubresourceData[MipIndex].SysMemPitch значение NumBlocksX * PixelFormat.BlockBytes
914   Записывает в SubresourceData[MipIndex].SysMemSlicePitch значение MipSize
917 Объявляет — const FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(DebugName, SizeX, SizeY, (EPixelFormat)Format) .SetClearValue(FClearValueBinding::None) .SetFlags(Flags) .SetNumMips(NumMips) .DetermineInititialState();
924 Объявляет — FD3D11Texture* Texture = BeginCreateTextureInternal(CreateDesc);
925 Вызывает FinalizeCreateTexture2DInternal(Texture, SubresourceData)
927 Если (TempBufferSize != ZeroBufferSize)
929   Вызывает FMemory::Free(TempBuffer)
932 Записывает в OutCompletionEvent значение nullptr
934 Возвращает Texture
```

<a id="sym-1604221"></a>

## FD3D11DynamicRHI::RHIComputeMemorySize

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 937 · function

```
uint32 FD3D11DynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

AST · строки 937–946

```
939 Если (!TextureRHI)
941   Возвращает 0
944 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
945 Возвращает Texture->GetMemorySize()
```

<a id="sym-1604222"></a>

## FD3D11Texture::Lock

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 948 · function

```
FRHILockTextureResult FD3D11Texture::Lock(FD3D11DynamicRHI * D3DRHI,const FRHILockTextureArgs & Arguments,bool bForceLockDeferred)
```

AST · строки 948–1065

```
950 Вызывает check(!IsTexture3D())
952 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11LockTextureTime)
954 Объявляет — const FRHITextureDesc& Desc = this->GetDesc();
956 Объявляет — const uint32 ArrayIndex = UE::RHICore::GetLockArrayIndex(Desc, Arguments);
959 Объявляет — const uint32 Subresource = D3D11CalcSubresource(Arguments.MipIndex, ArrayIndex, Desc.NumMips);
962 Объявляет — const uint32 BlockSizeX = GPixelFormats[Desc.Format].BlockSizeX;
963 Объявляет — const uint32 BlockSizeY = GPixelFormats[Desc.Format].BlockSizeY;
964 Объявляет — const uint32 BlockBytes = GPixelFormats[Desc.Format].BlockBytes;
966 Объявляет — const uint32 MipSizeX = FMath::Max(uint32(Desc.Extent.X) >> Arguments.MipIndex, BlockSizeX);
967 Объявляет — const uint32 MipSizeY = FMath::Max(uint32(Desc.Extent.Y) >> Arguments.MipIndex, BlockSizeY);
968 Объявляет — const uint32 NumBlocksX = (MipSizeX + BlockSizeX - 1) / BlockSizeX;
969 Объявляет — const uint32 NumBlocksY = (MipSizeY + BlockSizeY - 1) / BlockSizeY;
970 Объявляет — const uint32 MipBytes = NumBlocksX * NumBlocksY * BlockBytes;
972 Объявляет — FRHILockTextureResult Result;
974 Объявляет — FD3D11LockedData LockedData;
975 Если (Arguments.LockMode == RLM_WriteOnly)
977   Если (!bForceLockDeferred && EnumHasAnyFlags(Desc.Flags, TexCreate_CPUWritable))
979     Объявляет — D3D11_MAPPED_SUBRESOURCE MappedTexture{};
980     Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDeviceContext()->Map(GetResource(), Subresource, D3D11_MAP_WRITE, 0, &MappedTexture), D3DRHI->GetDevice())
982     Вызывает LockedData.SetData(MappedTexture.pData)
983     Записывает в LockedData.Pitch значение MappedTexture.RowPitch
985   Иначе
988     Вызывает LockedData.AllocData(MipBytes)
989     Записывает в LockedData.Pitch значение NumBlocksX * BlockBytes
990     Записывает в LockedData.bLockDeferred значение true
993 Иначе
995   Вызывает check(!bForceLockDeferred)
999   Объявляет — D3D11_TEXTURE2D_DESC StagingTextureDesc{};
1000   Вызывает GetD3D11Texture2D()->GetDesc(&StagingTextureDesc)
1002   Записывает в StagingTextureDesc.Width значение MipSizeX
1003   Записывает в StagingTextureDesc.Height значение MipSizeY
1004   Записывает в StagingTextureDesc.MipLevels значение 1
1005   Записывает в StagingTextureDesc.ArraySize значение 1
1006   Записывает в StagingTextureDesc.Usage значение D3D11_USAGE_STAGING
1007   Записывает в StagingTextureDesc.BindFlags значение 0
1008   Записывает в StagingTextureDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_READ
1009   Записывает в StagingTextureDesc.MiscFlags значение 0
1011   Объявляет — const FString StagingTextureName = FString::Printf(TEXT("%s_Staging"), *GetName().ToString());
1013   Объявляет — TRefCountPtr<ID3D11Texture2D> StagingTexture;
1014   Вызывает VERIFYD3D11CREATETEXTURERESULT( D3DRHI->GetDevice()->CreateTexture2D(&StagingTextureDesc, NULL, StagingTexture.GetInitReference()), Desc.Format, Desc.Extent.X, Desc.Extent.Y, this->GetSizeZ(), StagingTextureDesc.Format, 1, 0, StagingTextureDesc.Usage, StagingTextureDesc.CPUAccessFlags, StagingTextureDesc.MiscFlags, StagingTextureDesc.SampleDesc.Count, StagingTextureDesc.SampleDesc.Quality, nullptr, 0, 0, D3DRHI->GetDevice(), *StagingTextureName )
1034   Записывает в LockedData.StagingResource значение StagingTexture
1037   Вызывает D3DRHI->GetDeviceContext()->CopySubresourceRegion(StagingTexture, 0, 0, 0, 0, GetResource(), Subresource, NULL)
1040   Объявляет — D3D11_MAPPED_SUBRESOURCE MappedTexture{};
1041   Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDeviceContext()->Map(StagingTexture, 0, D3D11_MAP_READ, 0, &MappedTexture), D3DRHI->GetDevice())
1043   Вызывает LockedData.SetData(MappedTexture.pData)
1044   Записывает в LockedData.Pitch значение MappedTexture.RowPitch
1048 Если (!bForceLockDeferred)
1050   Вызывает D3DRHI->AddLockedData(FD3D11LockedKey(GetResource(), Subresource), LockedData)
1052 Иначе
1054   Вызывает RunOnRHIThread([this, Subresource, LockedData, D3DRHI]() { D3DRHI->AddLockedData(FD3D11LockedKey(GetResource(), Subresource), LockedData); })
1060 Записывает в Result.Data значение LockedData.GetData()
1061 Записывает в Result.ByteCount значение MipBytes
1062 Записывает в Result.Stride значение LockedData.Pitch
1064 Возвращает Result
```

<a id="sym-1604223"></a>

## FD3D11Texture::Lock::__anon6ef908ca0202

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1055 · function

```
FD3D11Texture::Lock::__anon6ef908ca0202()
```

Лямбда AST · строки 1055–1057

```
1054 Захват лямбды — [this, Subresource, LockedData, D3DRHI]
1056 Вызывает D3DRHI->AddLockedData(FD3D11LockedKey(GetResource(), Subresource), LockedData)
```

<a id="sym-1604224"></a>

## FD3D11Texture::Unlock

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1067 · function

```
void FD3D11Texture::Unlock(FD3D11DynamicRHI * D3DRHI,const FRHILockTextureArgs & Arguments)
```

AST · строки 1067–1097

```
1069 Вызывает check(!IsTexture3D())
1071 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11UnlockTextureTime)
1073 Объявляет — const FRHITextureDesc& Desc = this->GetDesc();
1074 Объявляет — const uint32 ArrayIndex = UE::RHICore::GetLockArrayIndex(Desc, Arguments);
1077 Объявляет — const uint32 Subresource = D3D11CalcSubresource(Arguments.MipIndex, ArrayIndex, Desc.NumMips);
1080 Объявляет — FD3D11LockedData LockedData;
1081 Вызывает verifyf(D3DRHI->RemoveLockedData(FD3D11LockedKey(GetResource(), Subresource), LockedData), TEXT("Texture is not locked"))
1083 Если (!LockedData.bLockDeferred && EnumHasAnyFlags(Desc.Flags, TexCreate_CPUWritable))
1085   Вызывает D3DRHI->GetDeviceContext()->Unmap(GetResource(), 0)
1087 Иначе
1087   Если (!LockedData.StagingResource)
1090     Вызывает D3DRHI->GetDeviceContext()->UpdateSubresource(GetResource(), Subresource, NULL, LockedData.GetData(), LockedData.Pitch, 0)
1091     Вызывает LockedData.FreeData()
1093   Иначе
1095     Вызывает D3DRHI->GetDeviceContext()->Unmap(LockedData.StagingResource, 0)
```

<a id="sym-1604225"></a>

## FD3D11DynamicRHI::RHILockTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1099 · function

```
FRHILockTextureResult FD3D11DynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1099–1118

```
1101 Объявляет — FD3D11Texture* Texture = ResourceCast(Arguments.Texture);
1103 Если (ShouldNotEnqueueRHICommand())
1105   Вызывает ConditionalClearShaderResource(Texture, false)
1106   Возвращает Texture->Lock(this, Arguments, false /* bForceLockDeferred */)
1109 Если (Arguments.LockMode == RLM_ReadOnly)
1111   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
1113   Вызывает ConditionalClearShaderResource(Texture, false)
1114   Возвращает Texture->Lock(this, Arguments, false /* bForceLockDeferred */)
1117 Возвращает Texture->Lock(this, Arguments, true /* bForceLockDeferred */)
```

<a id="sym-1604226"></a>

## FD3D11DynamicRHI::RHIUnlockTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1120 · function

```
void FD3D11DynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1120–1135

```
1122 Объявляет — FD3D11Texture* Texture = ResourceCast(Arguments.Texture);
1124 Если (ShouldNotEnqueueRHICommand())
1126   Вызывает Texture->Unlock(this, Arguments)
1128 Иначе
1130   Вызывает RunOnRHIThread([this, Texture, Arguments]() { Texture->Unlock(this, Arguments); })
```

<a id="sym-1604227"></a>

## FD3D11DynamicRHI::RHIUnlockTexture::__anon6ef908ca0302

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1131 · function

```
FD3D11DynamicRHI::RHIUnlockTexture::__anon6ef908ca0302()
```

Лямбда AST · строки 1131–1133

```
1130 Захват лямбды — [this, Texture, Arguments]
1132 Вызывает Texture->Unlock(this, Arguments)
```

<a id="sym-1604228"></a>

## FD3D11DynamicRHI::RHIUpdateTexture2D

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1137 · function

```
void FD3D11DynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST · строки 1137–1195

```
1139 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[TextureRHI->GetFormat()];
1141 Вызывает check(UpdateRegion.Width % FormatInfo.BlockSizeX == 0)
1142 Вызывает check(UpdateRegion.Height % FormatInfo.BlockSizeY == 0)
1143 Вызывает check(UpdateRegion.DestX % FormatInfo.BlockSizeX == 0)
1144 Вызывает check(UpdateRegion.DestY % FormatInfo.BlockSizeY == 0)
1145 Вызывает check(UpdateRegion.SrcX % FormatInfo.BlockSizeX == 0)
1146 Вызывает check(UpdateRegion.SrcY % FormatInfo.BlockSizeY == 0)
1148 Объявляет — const uint32 SrcXInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcX, FormatInfo.BlockSizeX);
1149 Объявляет — const uint32 SrcYInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcY, FormatInfo.BlockSizeY);
1150 Объявляет — const uint32 WidthInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Width, FormatInfo.BlockSizeX);
1151 Объявляет — const uint32 HeightInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Height, FormatInfo.BlockSizeY);
1153 Объявляет — const void* UpdateMemory = SourceData + FormatInfo.BlockBytes * SrcXInBlocks + SourcePitch * SrcYInBlocks;
1154 Объявляет — uint32 UpdatePitch = SourcePitch;
1156 Объявляет — const bool bNeedStagingMemory = RHICmdList.IsTopOfPipe();
1157 Если (bNeedStagingMemory)
1159   Объявляет — const size_t SourceDataSizeInBlocks = static_cast<size_t>(WidthInBlocks) * static_cast<size_t>(HeightInBlocks);
1160   Объявляет — const size_t SourceDataSize = SourceDataSizeInBlocks * FormatInfo.BlockBytes;
1162   Объявляет — uint8* const StagingMemory = (uint8*)FMemory::Malloc(SourceDataSize);
1163   Объявляет — const size_t StagingPitch = static_cast<size_t>(WidthInBlocks) * FormatInfo.BlockBytes;
1165   Объявляет — const uint8* CopySrc = (const uint8*)UpdateMemory;
1166   Объявляет — uint8* CopyDst = (uint8*)StagingMemory;
1167   Цикл — for (uint32 BlockRow = 0; BlockRow < HeightInBlocks; BlockRow++)
1169     Вызывает FMemory::Memcpy(CopyDst, CopySrc, WidthInBlocks * FormatInfo.BlockBytes)
1170     Обновляет CopySrc операцией += с SourcePitch
1171     Обновляет CopyDst операцией += с StagingPitch
1174   Записывает в UpdateMemory значение StagingMemory
1175   Записывает в UpdatePitch значение StagingPitch
1178 Вызывает RHICmdList.EnqueueLambda([this, TextureRHI, MipIndex, UpdateRegion, UpdatePitch, UpdateMemory, bNeedStagingMemory] (FRHICommandListBase&) { FD3D11Texture* Texture = ResourceCast(TextureRHI); D3D11_BOX DestBox = { UpdateRegion.DestX, UpdateRegion.DestY, 0, UpdateRegion.DestX + UpdateRegion.Width, UpdateRegion.DestY + UpdateRegion.Height, 1 }; Direct3DDeviceIMContext->UpdateSubresource(Texture->GetResource(), MipIndex, &DestBox, UpdateMemory, UpdatePitch, 0); if (bNeedStagingMemory) { FMemory::Free(const_cast<void*>(UpdateMemory)); } })
```

<a id="sym-1604229"></a>

## FD3D11DynamicRHI::RHIUpdateTexture2D::__anon6ef908ca0402

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1179 · function

```
FD3D11DynamicRHI::RHIUpdateTexture2D::__anon6ef908ca0402(FRHICommandListBase&)
```

Лямбда AST · строки 1179–1194

```
1178 Захват лямбды — [this, TextureRHI, MipIndex, UpdateRegion, UpdatePitch, UpdateMemory, bNeedStagingMemory]
1180 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
1182 Объявляет — D3D11_BOX DestBox = { UpdateRegion.DestX, UpdateRegion.DestY, 0, UpdateRegion.DestX + UpdateRegion.Width, UpdateRegion.DestY + UpdateRegion.Height, 1 };
1188 Вызывает Direct3DDeviceIMContext->UpdateSubresource(Texture->GetResource(), MipIndex, &DestBox, UpdateMemory, UpdatePitch, 0)
1190 Если (bNeedStagingMemory)
1192   Вызывает FMemory::Free(const_cast<void*>(UpdateMemory))
```

<a id="sym-1604230"></a>

## FD3D11DynamicRHI::RHIUpdateTexture3D

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1197 · function

```
void FD3D11DynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

AST · строки 1197–1224

```
1199 Объявляет — const SIZE_T SourceDataSize = static_cast<SIZE_T>(SourceDepthPitch) * UpdateRegion.Depth;
1200 Объявляет — uint8* SourceDataCopy = (uint8*)FMemory::Malloc(SourceDataSize);
1201 Вызывает FMemory::Memcpy(SourceDataCopy, SourceData, SourceDataSize)
1202 Записывает в SourceData значение SourceDataCopy
1204 Вызывает RHICmdList.EnqueueLambda([this, TextureRHI, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData] (FRHICommandListBase&) { FD3D11Texture* Texture = ResourceCast(TextureRHI); // The engine calls this with the texture size in the region. // Some platforms like D3D11 needs that to be rounded up to the block size. const FPixelFormatInfo& Format = GPixelFormats[Texture->GetFormat()]; const int32 NumBlockX = FMath::DivideAndRoundUp<int32>(UpdateRegion.Width, Format.BlockSizeX); const int32 NumBlockY = FMath::DivideAndRoundUp<int32>(UpdateRegion.Height, Format.BlockSizeY); D3D11_BOX DestBox = { UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.DestZ, UpdateRegion.DestX + NumBlockX * Format.BlockSizeX, UpdateRegion.DestY + NumBlockY * Format.BlockSizeY, UpdateRegion.DestZ + UpdateRegion.Depth }; Direct3DDeviceIMContext->UpdateSubresource(Texture->GetResource(), MipIndex, &DestBox, SourceData, SourceRowPitch, SourceDepthPitch); FMemory::Free((void*)SourceData); })
```

<a id="sym-1604231"></a>

## FD3D11DynamicRHI::RHIUpdateTexture3D::__anon6ef908ca0502

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1205 · function

```
FD3D11DynamicRHI::RHIUpdateTexture3D::__anon6ef908ca0502(FRHICommandListBase&)
```

Лямбда AST · строки 1205–1223

```
1204 Захват лямбды — [this, TextureRHI, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData]
1206 Объявляет — FD3D11Texture* Texture = ResourceCast(TextureRHI);
1210 Объявляет — const FPixelFormatInfo& Format = GPixelFormats[Texture->GetFormat()];
1211 Объявляет — const int32 NumBlockX = FMath::DivideAndRoundUp<int32>(UpdateRegion.Width, Format.BlockSizeX);
1212 Объявляет — const int32 NumBlockY = FMath::DivideAndRoundUp<int32>(UpdateRegion.Height, Format.BlockSizeY);
1214 Объявляет — D3D11_BOX DestBox = { UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.DestZ, UpdateRegion.DestX + NumBlockX * Format.BlockSizeX, UpdateRegion.DestY + NumBlockY * Format.BlockSizeY, UpdateRegion.DestZ + UpdateRegion.Depth };
1220 Вызывает Direct3DDeviceIMContext->UpdateSubresource(Texture->GetResource(), MipIndex, &DestBox, SourceData, SourceRowPitch, SourceDepthPitch)
1222 Вызывает FMemory::Free((void*)SourceData)
```

<a id="sym-1604232"></a>

## FD3D11DynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1226 · function

```
void FD3D11DynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

AST · строки 1226–1231

```
1228 Вызывает RHIUpdateTexture3D(RHICmdList, UpdateData.Texture, UpdateData.MipIndex, UpdateData.UpdateRegion, UpdateData.RowPitch, UpdateData.DepthPitch, UpdateData.Data)
1229 Вызывает FMemory::Free(UpdateData.Data)
1230 Записывает в UpdateData.Data значение nullptr
```

<a id="sym-1604233"></a>

## FD3D11DynamicRHI::RHIBindDebugLabelName

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1233 · function

```
void FD3D11DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,const TCHAR * Name)
```

AST · строки 1233–1240

```
1235 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
1236   Вызывает TextureRHI->SetName(Name)
1238   Вызывает SetD3D11ResourceName(ResourceCast(TextureRHI), Name)
```

<a id="sym-1604234"></a>

## FD3D11DynamicRHI::CreateTextureFromResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1242 · function

```
FD3D11Texture * FD3D11DynamicRHI::CreateTextureFromResource(bool bTextureArray,bool bCubeTexture,EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * TextureResource)
```

AST · строки 1242–1492

```
1244 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
1245 Вызывает TextureResource->GetDesc(&TextureDesc)
1247 Объявляет — const bool bSRGB = EnumHasAnyFlags(TexCreateFlags, TexCreate_SRGB);
1249 Объявляет — const DXGI_FORMAT PlatformResourceFormat = UE::DXGIUtilities::GetPlatformTextureResourceFormat(Format, TexCreateFlags);
1250 Объявляет — const DXGI_FORMAT PlatformShaderResourceFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, bSRGB);
1251 Объявляет — const DXGI_FORMAT PlatformRenderTargetFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, bSRGB);
1253 Объявляет — const bool bIsMultisampled = TextureDesc.SampleDesc.Count > 1;
1255 Объявляет — TRefCountPtr<ID3D11ShaderResourceView> ShaderResourceView;
1256 Объявляет — TArray<TRefCountPtr<ID3D11RenderTargetView> > RenderTargetViews;
1257 Объявляет — TRefCountPtr<ID3D11DepthStencilView> DepthStencilViews[FExclusiveDepthStencil::MaxIndex];
1259 Объявляет — bool bCreateRTV = (TextureDesc.BindFlags & D3D11_BIND_RENDER_TARGET) != 0;
1260 Объявляет — bool bCreateDSV = (TextureDesc.BindFlags & D3D11_BIND_DEPTH_STENCIL) != 0;
1261 Объявляет — bool bCreateShaderResource = (TextureDesc.BindFlags & D3D11_BIND_SHADER_RESOURCE) != 0;
1265 Если (Format == PF_NV12 || Format == PF_P010)
1267   Записывает в bCreateRTV значение false
1268   Записывает в bCreateShaderResource значение false
1271 Объявляет — bool bCreatedRTVPerSlice = false;
1273 Если (bCreateRTV)
1276   Цикл — for (uint32 MipIndex = 0; MipIndex < TextureDesc.MipLevels; MipIndex++)
1278     Если (EnumHasAnyFlags(TexCreateFlags, TexCreate_TargetArraySlicesIndependently) && (bTextureArray || bCubeTexture))
1280       Записывает в bCreatedRTVPerSlice значение true
1282       Цикл — for (uint32 SliceIndex = 0; SliceIndex < TextureDesc.ArraySize; SliceIndex++)
1284         Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
1285         Вызывает FMemory::Memzero(RTVDesc)
1287         Записывает в RTVDesc.Format значение PlatformRenderTargetFormat
1289         Если (bIsMultisampled)
1291           Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY
1292           Записывает в RTVDesc.Texture2DMSArray.FirstArraySlice значение SliceIndex
1293           Записывает в RTVDesc.Texture2DMSArray.ArraySize значение 1
1295         Иначе
1297           Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2DARRAY
1298           Записывает в RTVDesc.Texture2DArray.FirstArraySlice значение SliceIndex
1299           Записывает в RTVDesc.Texture2DArray.ArraySize значение 1
1300           Записывает в RTVDesc.Texture2DArray.MipSlice значение MipIndex
1303         Объявляет — TRefCountPtr<ID3D11RenderTargetView> RenderTargetView;
1304         Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateRenderTargetView(TextureResource,&RTVDesc,RenderTargetView.GetInitReference()), Direct3DDevice)
1305         Вызывает RenderTargetViews.Add(RenderTargetView)
1308     Иначе
1310       Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
1311       Вызывает FMemory::Memzero(RTVDesc)
1313       Записывает в RTVDesc.Format значение PlatformRenderTargetFormat
1315       Если (bTextureArray || bCubeTexture)
1317         Если (bIsMultisampled)
1319           Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY
1320           Записывает в RTVDesc.Texture2DMSArray.FirstArraySlice значение 0
1321           Записывает в RTVDesc.Texture2DMSArray.ArraySize значение TextureDesc.ArraySize
1323         Иначе
1325           Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2DARRAY
1326           Записывает в RTVDesc.Texture2DArray.FirstArraySlice значение 0
1327           Записывает в RTVDesc.Texture2DArray.ArraySize значение TextureDesc.ArraySize
1328           Записывает в RTVDesc.Texture2DArray.MipSlice значение MipIndex
1331       Иначе
1333         Если (bIsMultisampled)
1335           Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2DMS
1338         Иначе
1340           Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2D
1341           Записывает в RTVDesc.Texture2D.MipSlice значение MipIndex
1345       Объявляет — TRefCountPtr<ID3D11RenderTargetView> RenderTargetView;
1346       Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateRenderTargetView(TextureResource,&RTVDesc,RenderTargetView.GetInitReference()), Direct3DDevice)
1347       Вызывает RenderTargetViews.Add(RenderTargetView)
1352 Если (bCreateDSV)
1355   Объявляет — D3D11_DEPTH_STENCIL_VIEW_DESC DSVDesc;
1356   Вызывает FMemory::Memzero(DSVDesc)
1358   Записывает в DSVDesc.Format значение UE::DXGIUtilities::FindDepthStencilFormat(PlatformResourceFormat)
1360   Если (bTextureArray || bCubeTexture)
1362     Если (bIsMultisampled)
1364       Записывает в DSVDesc.ViewDimension значение D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY
1365       Записывает в DSVDesc.Texture2DMSArray.FirstArraySlice значение 0
1366       Записывает в DSVDesc.Texture2DMSArray.ArraySize значение TextureDesc.ArraySize
1368     Иначе
1370       Записывает в DSVDesc.ViewDimension значение D3D11_DSV_DIMENSION_TEXTURE2DARRAY
1371       Записывает в DSVDesc.Texture2DArray.FirstArraySlice значение 0
1372       Записывает в DSVDesc.Texture2DArray.ArraySize значение TextureDesc.ArraySize
1373       Записывает в DSVDesc.Texture2DArray.MipSlice значение 0
1376   Иначе
1378     Если (bIsMultisampled)
1380       Записывает в DSVDesc.ViewDimension значение D3D11_DSV_DIMENSION_TEXTURE2DMS
1383     Иначе
1385       Записывает в DSVDesc.ViewDimension значение D3D11_DSV_DIMENSION_TEXTURE2D
1386       Записывает в DSVDesc.Texture2D.MipSlice значение 0
1390   Цикл — for (uint32 AccessType = 0; AccessType < FExclusiveDepthStencil::MaxIndex; ++AccessType)
1395     Записывает в DSVDesc.Flags значение (AccessType & FExclusiveDepthStencil::DepthRead_StencilWrite) ? D3D11_DSV_READ_ONLY_DEPTH : 0
1396     Если (UE::DXGIUtilities::HasStencilBits(DSVDesc.Format))
1398       Обновляет DSVDesc.Flags операцией |= с (AccessType & FExclusiveDepthStencil::DepthWrite_StencilRead) ? D3D11_DSV_READ_ONLY_STENCIL : 0
1400     Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateDepthStencilView(TextureResource,&DSVDesc,DepthStencilViews[AccessType].GetInitReference()), Direct3DDevice)
1405 Если (bCreateShaderResource)
1408   Объявляет — D3D11_SHADER_RESOURCE_VIEW_DESC SRVDesc;
1409   Вызывает FMemory::Memzero(SRVDesc)
1411   Записывает в SRVDesc.Format значение PlatformShaderResourceFormat
1413   Если (bCubeTexture && bTextureArray)
1415     Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURECUBEARRAY
1416     Записывает в SRVDesc.TextureCubeArray.MostDetailedMip значение 0
1417     Записывает в SRVDesc.TextureCubeArray.MipLevels значение TextureDesc.MipLevels
1418     Записывает в SRVDesc.TextureCubeArray.First2DArrayFace значение 0
1419     Записывает в SRVDesc.TextureCubeArray.NumCubes значение TextureDesc.ArraySize / 6
1421   Иначе
1421     Если (bCubeTexture)
1423       Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURECUBE
1424       Записывает в SRVDesc.TextureCube.MostDetailedMip значение 0
1425       Записывает в SRVDesc.TextureCube.MipLevels значение TextureDesc.MipLevels
1427     Иначе
1427       Если (bTextureArray)
1429         Если (bIsMultisampled)
1431           Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY
1432           Записывает в SRVDesc.Texture2DMSArray.FirstArraySlice значение 0
1433           Записывает в SRVDesc.Texture2DMSArray.ArraySize значение TextureDesc.ArraySize
1435         Иначе
1437           Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DARRAY
1438           Записывает в SRVDesc.Texture2DArray.MostDetailedMip значение 0
1439           Записывает в SRVDesc.Texture2DArray.MipLevels значение TextureDesc.MipLevels
1440           Записывает в SRVDesc.Texture2DArray.FirstArraySlice значение 0
1441           Записывает в SRVDesc.Texture2DArray.ArraySize значение TextureDesc.ArraySize
1444       Иначе
1446         Если (bIsMultisampled)
1448           Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2DMS
1451         Иначе
1453           Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2D
1454           Записывает в SRVDesc.Texture2D.MostDetailedMip значение 0
1455           Записывает в SRVDesc.Texture2D.MipLevels значение TextureDesc.MipLevels
1458   Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateShaderResourceView(TextureResource,&SRVDesc,ShaderResourceView.GetInitReference()), Direct3DDevice)
1461   Вызывает check(IsValidRef(ShaderResourceView))
1464 Объявляет — const ETextureDimension Dimension = bTextureArray ? (bCubeTexture ? ETextureDimension::TextureCubeArray : ETextureDimension::Texture2DArray) : (bCubeTexture ? ETextureDimension::TextureCube : ETextureDimension::Texture2D );
1468 Объявляет — const uint32 RHIArraySize = bCubeTexture ? TextureDesc.ArraySize / 6 : TextureDesc.ArraySize;
1470 Объявляет — const FRHITextureCreateDesc RHITextureDesc = FRHITextureCreateDesc::Create(TEXT("FD3D11DynamicRHI::CreateTextureFromResource"), Dimension) .SetExtent(TextureDesc.Width, TextureDesc.Height) .SetFormat((EPixelFormat)Format) .SetClearValue(ClearValueBinding) .SetArraySize(RHIArraySize) .SetFlags(TexCreateFlags) .SetNumMips(TextureDesc.MipLevels) .SetNumSamples(TextureDesc.SampleDesc.Count) .DetermineInititialState();
1481 Объявляет — FD3D11Texture* Texture2D = new FD3D11Texture( RHITextureDesc, TextureResource, ShaderResourceView, TextureDesc.ArraySize, bCreatedRTVPerSlice, RenderTargetViews, DepthStencilViews );
1491 Возвращает Texture2D
```

<a id="sym-1604235"></a>

## FD3D11DynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1494 · function

```
FTextureRHIRef FD3D11DynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * TextureResource)
```

Возвращает результат CreateTextureFromResource с аргументами false, false, Format, TexCreateFlags, ClearValueBinding, TextureResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1494–1497

```
1496 Возвращает CreateTextureFromResource(false, false, Format, TexCreateFlags, ClearValueBinding, TextureResource)
```

<a id="sym-1604236"></a>

## FD3D11DynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1499 · function

```
FTextureRHIRef FD3D11DynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * TextureResource)
```

Возвращает результат CreateTextureFromResource с аргументами true, false, Format, TexCreateFlags, ClearValueBinding, TextureResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1499–1502

```
1501 Возвращает CreateTextureFromResource(true, false, Format, TexCreateFlags, ClearValueBinding, TextureResource)
```

<a id="sym-1604237"></a>

## FD3D11DynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1504 · function

```
FTextureRHIRef FD3D11DynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * TextureResource)
```

Возвращает результат CreateTextureFromResource с аргументами false, true, Format, TexCreateFlags, ClearValueBinding, TextureResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1504–1507

```
1506 Возвращает CreateTextureFromResource(false, true, Format, TexCreateFlags, ClearValueBinding, TextureResource)
```

<a id="sym-1604238"></a>

## FD3D11Texture::FD3D11Texture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1509 · function

```
FD3D11Texture::FD3D11Texture(const FRHITextureCreateDesc & InDesc)
```

AST · строки 1509–1514

```
1510 Инициализирует — : FRHITexture(InDesc) , bCreatedRTVsPerSlice(false) , bAlias(false)
1513 Пустое тело функции.
```

<a id="sym-1604239"></a>

## FD3D11Texture::FinalizeCreation

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1516 · function

```
void FD3D11Texture::FinalizeCreation(ID3D11Resource * InResource,ID3D11ShaderResourceView * InShaderResourceView,int32 InRTVArraySize,bool bInCreatedRTVsPerSlice,TConstArrayView<TRefCountPtr<ID3D11RenderTargetView>> InRenderTargetViews,TConstArrayView<TRefCountPtr<ID3D11DepthStencilView>> InDepthStencilViews)
```

AST · строки 1516–1541

```
1524 Записывает в Resource значение InResource
1525 Записывает в ShaderResourceView значение InShaderResourceView
1526 Записывает в RenderTargetViews значение InRenderTargetViews
1527 Записывает в RTVArraySize значение InRTVArraySize
1528 Записывает в bCreatedRTVsPerSlice значение bInCreatedRTVsPerSlice
1531 Если (InDepthStencilViews.Num())
1533   Вызывает check(InDepthStencilViews.Num() == FExclusiveDepthStencil::MaxIndex)
1534   Цикл — for (uint32 Index = 0; Index < FExclusiveDepthStencil::MaxIndex; Index++)
1536     Записывает в DepthStencilViews[Index] значение InDepthStencilViews[Index]
1540 Вызывает UpdateD3D11TextureStats(*this, true)
```

<a id="sym-1604240"></a>

## FD3D11Texture::FD3D11Texture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1543 · function

```
FD3D11Texture::FD3D11Texture(FD3D11Texture const & Other,const FString & Name,EAliasResourceParam)
```

AST · строки 1543–1548

```
1544 Инициализирует — : FRHITexture(FRHITextureCreateDesc(Other.GetDesc(), ERHIAccess::SRVMask, *Name)) , bAlias(true)
1547 Вызывает AliasResource(Other)
```

<a id="sym-1604241"></a>

## FD3D11Texture::~FD3D11Texture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1550 · function

```
FD3D11Texture::~FD3D11Texture()
```

AST · строки 1550–1556

```
1552 Если (!bAlias)
1554   Вызывает UpdateD3D11TextureStats(*this, false)
```

<a id="sym-1604242"></a>

## FD3D11Texture::AliasResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1558 · function

```
void FD3D11Texture::AliasResource(FD3D11Texture const & Other)
```

AST · строки 1558–1572

```
1560 Вызывает check(bAlias)
1561 Записывает в IHVResourceHandle значение Other.IHVResourceHandle
1562 Записывает в Resource значение Other.Resource
1563 Записывает в ShaderResourceView значение Other.ShaderResourceView
1564 Записывает в RenderTargetViews значение Other.RenderTargetViews
1565 Записывает в bCreatedRTVsPerSlice значение Other.bCreatedRTVsPerSlice
1566 Записывает в RTVArraySize значение Other.RTVArraySize
1568 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(DepthStencilViews); ++Index)
1570   Записывает в DepthStencilViews[Index] значение Other.DepthStencilViews[Index]
```

<a id="sym-1604243"></a>

## FD3D11DynamicRHI::RHIAliasTextureResources

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1574 · function

```
void FD3D11DynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DstTextureRHI,FTextureRHIRef & SrcTextureRHI)
```

AST · строки 1574–1581

```
1576 Объявляет — FD3D11Texture* DstTexture = ResourceCast(DstTextureRHI);
1577 Объявляет — FD3D11Texture* SrcTexture = ResourceCast(SrcTextureRHI);
1578 Вызывает check(DstTexture && SrcTexture)
1580 Вызывает DstTexture->AliasResource(*SrcTexture)
```

<a id="sym-1604244"></a>

## FD3D11DynamicRHI::RHICreateAliasedTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1583 · function

```
FTextureRHIRef FD3D11DynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SrcTextureRHI)
```

AST · строки 1583–1590

```
1585 Объявляет — FD3D11Texture* SrcTexture = ResourceCast(SrcTextureRHI);
1586 Вызывает check(SrcTexture)
1587 Объявляет — const FString Name = SrcTextureRHI->GetName().ToString() + TEXT("Alias");
1589 Возвращает new FD3D11Texture(*SrcTexture, *Name, FD3D11Texture::CreateAlias)
```

<a id="sym-1604245"></a>

## FD3D11DynamicRHI::RHICopyTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1592 · function

```
void FD3D11DynamicRHI::RHICopyTexture(FRHITexture * SourceTextureRHI,FRHITexture * DestTextureRHI,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 1592–1656

```
1594 Объявляет — FRHICommandList_RecursiveHazardous RHICmdList(this);
1596 Объявляет — FD3D11Texture* SourceTexture = ResourceCast(SourceTextureRHI);
1597 Объявляет — FD3D11Texture* DestTexture = ResourceCast(DestTextureRHI);
1599 Вызывает check(SourceTexture && DestTexture)
1601 Объявляет — const FRHITextureDesc& SourceDesc = SourceTextureRHI->GetDesc();
1602 Объявляет — const FRHITextureDesc& DestDesc = DestTextureRHI->GetDesc();
1604 Объявляет — const uint16 SourceArraySize = SourceDesc.ArraySize * (SourceDesc.IsTextureCube() ? 6 : 1);
1605 Объявляет — const uint16 DestArraySize = DestDesc.ArraySize * (DestDesc.IsTextureCube() ? 6 : 1);
1607 Объявляет — const bool bAllPixels = SourceDesc.GetSize() == DestDesc.GetSize() && (CopyInfo.Size == FIntVector::ZeroValue || CopyInfo.Size == SourceDesc.GetSize());
1610 Объявляет — const bool bAllSubresources = SourceDesc.NumMips == DestDesc.NumMips && SourceDesc.NumMips == CopyInfo.NumMips && SourceArraySize == DestArraySize && SourceArraySize == CopyInfo.NumSlices;
1614 Если (!bAllPixels || !bAllSubresources)
1616   Объявляет — const FPixelFormatInfo& PixelFormatInfo = GPixelFormats[SourceTextureRHI->GetFormat()];
1618   Объявляет — const FIntVector SourceSize = SourceDesc.GetSize();
1619   Объявляет — const FIntVector CopySize = CopyInfo.Size == FIntVector::ZeroValue ? SourceSize >> CopyInfo.SourceMipIndex : CopyInfo.Size;
1621   Цикл — for (uint32 SliceIndex = 0; SliceIndex < CopyInfo.NumSlices; ++SliceIndex)
1623     Объявляет — uint32 SourceSliceIndex = CopyInfo.SourceSliceIndex + SliceIndex;
1624     Объявляет — uint32 DestSliceIndex = CopyInfo.DestSliceIndex + SliceIndex;
1626     Цикл — for (uint32 MipIndex = 0; MipIndex < CopyInfo.NumMips; ++MipIndex)
1628       Объявляет — uint32 SourceMipIndex = CopyInfo.SourceMipIndex + MipIndex;
1629       Объявляет — uint32 DestMipIndex = CopyInfo.DestMipIndex + MipIndex;
1631       Объявляет — const uint32 SourceSubresource = D3D11CalcSubresource(SourceMipIndex, SourceSliceIndex, SourceTextureRHI->GetNumMips());
1632       Объявляет — const uint32 DestSubresource = D3D11CalcSubresource(DestMipIndex, DestSliceIndex, DestTextureRHI->GetNumMips());
1634       Объявляет — D3D11_BOX SrcBox;
1635       Записывает в SrcBox.left значение CopyInfo.SourcePosition.X >> MipIndex
1636       Записывает в SrcBox.top значение CopyInfo.SourcePosition.Y >> MipIndex
1637       Записывает в SrcBox.front значение CopyInfo.SourcePosition.Z >> MipIndex
1638       Записывает в SrcBox.right значение AlignArbitrary<uint32>(FMath::Max<uint32>((CopyInfo.SourcePosition.X + CopySize.X) >> MipIndex, 1), PixelFormatInfo.BlockSizeX)
1639       Записывает в SrcBox.bottom значение AlignArbitrary<uint32>(FMath::Max<uint32>((CopyInfo.SourcePosition.Y + CopySize.Y) >> MipIndex, 1), PixelFormatInfo.BlockSizeY)
1640       Записывает в SrcBox.back значение AlignArbitrary<uint32>(FMath::Max<uint32>((CopyInfo.SourcePosition.Z + CopySize.Z) >> MipIndex, 1), PixelFormatInfo.BlockSizeZ)
1642       Объявляет — const uint32 DestX = CopyInfo.DestPosition.X >> MipIndex;
1643       Объявляет — const uint32 DestY = CopyInfo.DestPosition.Y >> MipIndex;
1644       Объявляет — const uint32 DestZ = CopyInfo.DestPosition.Z >> MipIndex;
1646       Вызывает Direct3DDeviceIMContext->CopySubresourceRegion(DestTexture->GetResource(), DestSubresource, DestX, DestY, DestZ, SourceTexture->GetResource(), SourceSubresource, &SrcBox)
1650 Иначе
1653   Вызывает ensure(CopyInfo.SourceSliceIndex == 0 && CopyInfo.DestSliceIndex == 0 && CopyInfo.SourcePosition == FIntVector::ZeroValue && CopyInfo.DestPosition == FIntVector::ZeroValue && CopyInfo.SourceMipIndex == 0 && CopyInfo.DestMipIndex == 0)
1654   Вызывает Direct3DDeviceIMContext->CopyResource(DestTexture->GetResource(), SourceTexture->GetResource())
```

<a id="sym-1604246"></a>

## FD3D11DynamicRHI::RHICopyBufferRegion

Source/Runtime/Windows/D3D11RHI/Private/D3D11Texture.cpp, строка 1658 · function

```
void FD3D11DynamicRHI::RHICopyBufferRegion(FRHIBuffer * DstBuffer,uint64 DstOffset,FRHIBuffer * SrcBuffer,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 1658–1682

```
1660 Если (!DstBuffer || !SrcBuffer || DstBuffer == SrcBuffer || !NumBytes)
1662   Завершает вызов без значения
1665 Объявляет — FD3D11Buffer* DstBufferD3D11 = ResourceCast(DstBuffer);
1666 Объявляет — FD3D11Buffer* SrcBufferD3D11 = ResourceCast(SrcBuffer);
1668 Вызывает check(DstBufferD3D11 && SrcBufferD3D11)
1669 Вызывает check(DstOffset + NumBytes <= DstBuffer->GetSize() && SrcOffset + NumBytes <= SrcBuffer->GetSize())
1671 Объявляет — D3D11_BOX SrcBox;
1672 Записывает в SrcBox.left значение SrcOffset
1673 Записывает в SrcBox.right значение SrcOffset + NumBytes
1674 Записывает в SrcBox.top значение 0
1675 Записывает в SrcBox.bottom значение 1
1676 Записывает в SrcBox.front значение 0
1677 Записывает в SrcBox.back значение 1
1679 Объявляет — ID3D11Resource* DstResource = DstBufferD3D11->Resource.GetReference();
1680 Объявляет — ID3D11Resource* SrcResource = SrcBufferD3D11->Resource.GetReference();
1681 Вызывает Direct3DDeviceIMContext->CopySubresourceRegion(DstResource, 0, DstOffset, 0, 0, SrcResource, 0, &SrcBox)
```

<a id="sym-1604247"></a>

## FD3D11UnorderedAccessView::FD3D11UnorderedAccessView

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 12 · function

```
FD3D11UnorderedAccessView::FD3D11UnorderedAccessView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 12–20

```
13 Инициализирует — : FRHIUnorderedAccessView(Resource, ViewDesc)
15 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase&) { LinkHead(GetBaseResource()->LinkedViews); UpdateView(); })
```

<a id="sym-1604248"></a>

## FD3D11UnorderedAccessView::FD3D11UnorderedAccessView::__anon7bbeec850102

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 16 · function

```
FD3D11UnorderedAccessView::FD3D11UnorderedAccessView::__anon7bbeec850102(FRHICommandListBase&)
```

Лямбда AST · строки 16–19

```
15 Захват лямбды — [this]
17 Вызывает LinkHead(GetBaseResource()->LinkedViews)
18 Вызывает UpdateView()
```

<a id="sym-1604249"></a>

## FD3D11UnorderedAccessView::UpdateView

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 22 · function

```
void FD3D11UnorderedAccessView::UpdateView()
```

AST · строки 22–114

```
24 Объявляет — ID3D11Resource* D3DResource = nullptr;
25 Объявляет — D3D11_UNORDERED_ACCESS_VIEW_DESC UAVDesc = {};
27 Если (IsBuffer())
29   Объявляет — FD3D11Buffer* Buffer = FD3D11DynamicRHI::ResourceCast(GetBuffer());
30   Объявляет — auto const Info = ViewDesc.Buffer.UAV.GetViewInfo(Buffer);
32   Если (!Info.bNullView)
34     Записывает в D3DResource значение Buffer->Resource
36     Записывает в UAVDesc.Format значение UE::DXGIUtilities::FindUnorderedAccessFormat(DXGI_FORMAT(GPixelFormats[Info.Format].PlatformFormat))
37     Записывает в UAVDesc.ViewDimension значение D3D11_UAV_DIMENSION_BUFFER
39     Записывает в UAVDesc.Buffer.FirstElement значение Info.OffsetInBytes / Info.StrideInBytes
40     Записывает в UAVDesc.Buffer.NumElements значение Info.NumElements
42     Обновляет UAVDesc.Buffer.Flags операцией |= с Info.bAppendBuffer ? D3D11_BUFFER_UAV_FLAG_APPEND : 0
43     Обновляет UAVDesc.Buffer.Flags операцией |= с Info.bAtomicCounter ? D3D11_BUFFER_UAV_FLAG_COUNTER : 0
45     Выбор ветви — switch (Info.BufferType)
47       Ветка FRHIViewDesc::EBufferType::Typed
48       Ветка FRHIViewDesc::EBufferType::Structured
49         Выходит из ближайшего цикла или switch — break;
51       Ветка FRHIViewDesc::EBufferType::Raw
52         Записывает в UAVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
53         Обновляет UAVDesc.Buffer.Flags операцией |= с D3D11_BUFFER_UAV_FLAG_RAW
54         Выходит из ближайшего цикла или switch — break;
56       Ветка default
57         Вызывает checkNoEntry()
58         Выходит из ближайшего цикла или switch — break;
62 Иначе
64   Объявляет — FD3D11Texture* Texture = FD3D11DynamicRHI::ResourceCast(GetTexture());
65   Записывает в D3DResource значение Texture->GetResource()
67   Объявляет — FRHITextureDesc const& TextureDesc = Texture->GetDesc();
68   Объявляет — auto const Info = ViewDesc.Texture.UAV.GetViewInfo(Texture);
70   Записывает в UAVDesc.Format значение UE::DXGIUtilities::FindUnorderedAccessFormat(DXGI_FORMAT(GPixelFormats[Info.Format].PlatformFormat))
72   Выбор ветви — switch (Info.Dimension)
74     Ветка FRHIViewDesc::EDimension::Texture2D
75       Записывает в UAVDesc.ViewDimension значение D3D11_UAV_DIMENSION_TEXTURE2D
76       Записывает в UAVDesc.Texture2D.MipSlice значение Info.MipLevel
77       Вызывает ensureAlwaysMsgf(Info.ArrayRange.First == 0, TEXT("Trying to create an UAV beyond the first slice. This is not supported on d3d11, and binding a single slice 2D array as an HLSL RWTexture2D is not supported either"))
78       Выходит из ближайшего цикла или switch — break;
80     Ветка FRHIViewDesc::EDimension::TextureCube
81     Ветка FRHIViewDesc::EDimension::TextureCubeArray
82       Записывает в UAVDesc.ViewDimension значение D3D11_UAV_DIMENSION_TEXTURE2DARRAY
83       Записывает в UAVDesc.Texture2DArray.FirstArraySlice значение Info.ArrayRange.First * 6
84       Записывает в UAVDesc.Texture2DArray.ArraySize значение Info.ArrayRange.Num * 6
85       Записывает в UAVDesc.Texture2DArray.MipSlice значение Info.MipLevel
86       Выходит из ближайшего цикла или switch — break;
88     Ветка FRHIViewDesc::EDimension::Texture2DArray
89       Записывает в UAVDesc.ViewDimension значение D3D11_UAV_DIMENSION_TEXTURE2DARRAY
90       Записывает в UAVDesc.Texture2DArray.FirstArraySlice значение Info.ArrayRange.First
91       Записывает в UAVDesc.Texture2DArray.ArraySize значение Info.ArrayRange.Num
92       Записывает в UAVDesc.Texture2DArray.MipSlice значение Info.MipLevel
93       Выходит из ближайшего цикла или switch — break;
95     Ветка FRHIViewDesc::EDimension::Texture3D
96       Записывает в UAVDesc.ViewDimension значение D3D11_UAV_DIMENSION_TEXTURE3D
97       Записывает в UAVDesc.Texture3D.FirstWSlice значение 0
98       Записывает в UAVDesc.Texture3D.WSize значение FMath::Max(TextureDesc.Depth >> Info.MipLevel, 1)
99       Записывает в UAVDesc.Texture3D.MipSlice значение Info.MipLevel
100       Выходит из ближайшего цикла или switch — break;
102     Ветка default
103       Вызывает checkNoEntry()
104       Выходит из ближайшего цикла или switch — break;
108 Записывает в View значение nullptr
109 Если (D3DResource)
111   Объявляет — ID3D11Device* Device = FD3D11DynamicRHI::Get().GetDevice();
112   Вызывает VERIFYD3D11RESULT_EX(Device->CreateUnorderedAccessView(D3DResource, &UAVDesc, View.GetInitReference()), Device)
```

<a id="sym-1604250"></a>

## FD3D11UnorderedAccessView::GetBaseResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 116 · function

```
FD3D11ViewableResource * FD3D11UnorderedAccessView::GetBaseResource() const
```

AST · строки 116–121

```
118 Возвращает IsBuffer() ? static_cast<FD3D11ViewableResource*>(FD3D11DynamicRHI::ResourceCast(GetBuffer())) : static_cast<FD3D11ViewableResource*>(FD3D11DynamicRHI::ResourceCast(GetTexture()))
```

<a id="sym-1604251"></a>

## FD3D11DynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 129 · function

```
FUnorderedAccessViewRHIRef FD3D11DynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 129–132

```
131 Возвращает new FD3D11UnorderedAccessView(RHICmdList, Resource, ViewDesc)
```

<a id="sym-1604252"></a>

## FD3D11DynamicRHI::RHIBindDebugLabelName

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 134 · function

```
void FD3D11DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIUnorderedAccessView * UnorderedAccessViewRHI,const TCHAR * Name)
```

AST · строки 134–139

```
136 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
137   Вызывает SetD3D11ResourceName(ResourceCast(UnorderedAccessViewRHI), Name)
```

<a id="sym-1604253"></a>

## FD3D11DynamicRHI::ClearUAV

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 147 · function

```
void FD3D11DynamicRHI::ClearUAV(TRHICommandList_RecursiveHazardous<FD3D11DynamicRHI> & RHICmdList,FD3D11UnorderedAccessView * UnorderedAccessView,const void * ClearValues,bool bFloat)
```

AST · строки 147–252

```
149 Объявляет — D3D11_UNORDERED_ACCESS_VIEW_DESC UAVDesc;
150 Вызывает UnorderedAccessView->View->GetDesc(&UAVDesc)
153 Вызывает check(UAVDesc.ViewDimension == D3D11_UAV_DIMENSION_BUFFER || UAVDesc.Format != DXGI_FORMAT_UNKNOWN)
155 Объявляет — EClearReplacementValueType ValueType = bFloat ? EClearReplacementValueType::Float : EClearReplacementValueType::Uint32;
156 Выбор ветви — switch (UAVDesc.Format)
158   Ветка DXGI_FORMAT_R32G32B32A32_SINT
159   Ветка DXGI_FORMAT_R32G32B32_SINT
160   Ветка DXGI_FORMAT_R16G16B16A16_SINT
161   Ветка DXGI_FORMAT_R32G32_SINT
162   Ветка DXGI_FORMAT_R8G8B8A8_SINT
163   Ветка DXGI_FORMAT_R16G16_SINT
164   Ветка DXGI_FORMAT_R32_SINT
165   Ветка DXGI_FORMAT_R8G8_SINT
166   Ветка DXGI_FORMAT_R16_SINT
167   Ветка DXGI_FORMAT_R8_SINT
168     Записывает в ValueType значение EClearReplacementValueType::Int32
169     Выходит из ближайшего цикла или switch — break;
171   Ветка DXGI_FORMAT_R32G32B32A32_UINT
172   Ветка DXGI_FORMAT_R32G32B32_UINT
173   Ветка DXGI_FORMAT_R16G16B16A16_UINT
174   Ветка DXGI_FORMAT_R32G32_UINT
175   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
176   Ветка DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
177   Ветка DXGI_FORMAT_R10G10B10A2_UINT
178   Ветка DXGI_FORMAT_R8G8B8A8_UINT
179   Ветка DXGI_FORMAT_R16G16_UINT
180   Ветка DXGI_FORMAT_R32_UINT
181   Ветка DXGI_FORMAT_D24_UNORM_S8_UINT
182   Ветка DXGI_FORMAT_X24_TYPELESS_G8_UINT
183   Ветка DXGI_FORMAT_R8G8_UINT
184   Ветка DXGI_FORMAT_R16_UINT
185   Ветка DXGI_FORMAT_R8_UINT
186     Записывает в ValueType значение EClearReplacementValueType::Uint32
187     Выходит из ближайшего цикла или switch — break;
190 Вызывает ensureMsgf((UAVDesc.Format == DXGI_FORMAT_UNKNOWN) || (bFloat == (ValueType == EClearReplacementValueType::Float)), TEXT("Attempt to clear a UAV using the wrong RHIClearUAV function. Float vs Integer mismatch."))
192 Если (UAVDesc.ViewDimension == D3D11_UAV_DIMENSION_BUFFER)
194   Объявляет — const bool bByteAddressBuffer = (UAVDesc.Buffer.Flags & D3D11_BUFFER_UAV_FLAG_RAW) != 0;
196   Если (UAVDesc.Format == DXGI_FORMAT_UNKNOWN || bByteAddressBuffer)
199     Вызывает RHICmdList.RunOnContext([UnorderedAccessView, ClearValues](auto& Context) { Context.Direct3DDeviceIMContext->ClearUnorderedAccessViewUint(UnorderedAccessView->View, *reinterpret_cast<const UINT(*)[4]>(ClearValues)); })
204   Иначе
206     Если (UAVDesc.Buffer.NumElements < 65536 * 64)
208       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Buffer, 4, false>(RHICmdList, UnorderedAccessView, UAVDesc.Buffer.NumElements, 1, 1, ClearValues, ValueType)
210     Иначе
212       Вызывает ClearUAVShader_T<EClearReplacementResourceType::LargeBuffer, 4, false>(RHICmdList, UnorderedAccessView, UAVDesc.Buffer.NumElements, 1, 1, ClearValues, ValueType)
217 Иначе
219   Если (UAVDesc.ViewDimension == D3D11_UAV_DIMENSION_TEXTURE2D)
221     Объявляет — FD3D11Texture* Texture = ResourceCast(UnorderedAccessView->GetTexture());
222     Объявляет — FIntVector Size = Texture->GetSizeXYZ();
224     Объявляет — uint32 Width = Size.X >> UAVDesc.Texture2D.MipSlice;
225     Объявляет — uint32 Height = Size.Y >> UAVDesc.Texture2D.MipSlice;
226     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2D, 4, false>(RHICmdList, UnorderedAccessView, Width, Height, 1, ClearValues, ValueType)
228   Иначе
228     Если (UAVDesc.ViewDimension == D3D11_UAV_DIMENSION_TEXTURE2DARRAY)
230       Объявляет — FD3D11Texture* Texture = ResourceCast(UnorderedAccessView->GetTexture());
231       Объявляет — FIntVector Size = Texture->GetSizeXYZ();
233       Объявляет — uint32 Width = Size.X >> UAVDesc.Texture2DArray.MipSlice;
234       Объявляет — uint32 Height = Size.Y >> UAVDesc.Texture2DArray.MipSlice;
235       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2DArray, 4, false>(RHICmdList, UnorderedAccessView, Width, Height, UAVDesc.Texture2DArray.ArraySize, ClearValues, ValueType)
237     Иначе
237       Если (UAVDesc.ViewDimension == D3D11_UAV_DIMENSION_TEXTURE3D)
239         Объявляет — FD3D11Texture* Texture = ResourceCast(UnorderedAccessView->GetTexture());
240         Объявляет — FIntVector Size = Texture->GetSizeXYZ();
243         Объявляет — uint32 Width = Size.X >> UAVDesc.Texture2DArray.MipSlice;
244         Объявляет — uint32 Height = Size.Y >> UAVDesc.Texture2DArray.MipSlice;
245         Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture3D, 4, false>(RHICmdList, UnorderedAccessView, Width, Height, UAVDesc.Texture3D.WSize, ClearValues, ValueType)
247       Иначе
249         Вызывает ensure(0)
```

<a id="sym-1604254"></a>

## FD3D11DynamicRHI::ClearUAV::__anon7bbeec850202

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 200 · function

```
FD3D11DynamicRHI::ClearUAV::__anon7bbeec850202(auto& Context)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [UnorderedAccessView, ClearValues]
201 Вызывает Context.Direct3DDeviceIMContext->ClearUnorderedAccessViewUint(UnorderedAccessView->View, *reinterpret_cast<const UINT(*)[4]>(ClearValues))
```

<a id="sym-1604255"></a>

## FD3D11DynamicRHI::RHIClearUAVFloat

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 254 · function

```
void FD3D11DynamicRHI::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 254–258

```
256 Объявляет — TRHICommandList_RecursiveHazardous<FD3D11DynamicRHI> RHICmdList(this);
257 Вызывает ClearUAV(RHICmdList, ResourceCast(UnorderedAccessViewRHI), &Values, true)
```

<a id="sym-1604256"></a>

## FD3D11DynamicRHI::RHIClearUAVUint

Source/Runtime/Windows/D3D11RHI/Private/D3D11UAV.cpp, строка 260 · function

```
void FD3D11DynamicRHI::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

AST · строки 260–264

```
262 Объявляет — TRHICommandList_RecursiveHazardous<FD3D11DynamicRHI> RHICmdList(this);
263 Вызывает ClearUAV(RHICmdList, ResourceCast(UnorderedAccessViewRHI), &Values, false)
```

<a id="sym-1604257"></a>

## GetPoolBucketSize

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 33 · function

```
uint32 GetPoolBucketSize(uint32 NumBytes)
```

Возвращает результат FMath::RoundUpToPowerOfTwo с аргументами NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FMath::RoundUpToPowerOfTwo(NumBytes)
```

<a id="sym-1604258"></a>

## GetPoolBucketIndex

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 39 · function

```
uint32 GetPoolBucketIndex(uint32 NumBytes)
```

Возвращает результат FMath::CeilLogTwo с аргументами NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FMath::CeilLogTwo(NumBytes)
```

<a id="sym-1604259"></a>

## UniformBufferBeginFrame

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 59 · function

```
void UniformBufferBeginFrame()
```

AST · строки 59–104

```
61 Объявляет — int32 NumCleaned = 0;
63 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11CleanUniformBufferTime)
66 Цикл — for (int32 BucketIndex = 0; BucketIndex < NumPoolBuckets; BucketIndex++)
68   Цикл — for (int32 EntryIndex = UniformBufferPool[BucketIndex].Num() - 1; EntryIndex >= 0 && NumCleaned < 10; EntryIndex--)
70     Объявляет — FPooledUniformBuffer& PoolEntry = UniformBufferPool[BucketIndex][EntryIndex];
72     Вызывает check(IsValidRef(PoolEntry.Buffer))
75     Если (GFrameNumberRenderThread - PoolEntry.FrameFreed > (uint32)GD3DUniformPoolRecycleDepth)
77       Вызывает DEC_DWORD_STAT(STAT_D3D11NumFreeUniformBuffers)
78       Вызывает DEC_MEMORY_STAT_BY(STAT_D3D11FreeUniformBufferMemory, PoolEntry.CreatedSize)
79       Операция — NumCleaned++
80       Вызывает D3D11BufferStats::UpdateUniformBufferStats(PoolEntry.Buffer, PoolEntry.CreatedSize, false)
81       Вызывает PoolEntry.Buffer.SafeRelease()
82       Вызывает UniformBufferPool[BucketIndex].RemoveAtSwap(EntryIndex)
88 Объявляет — const int32 SafeFrameIndex = GFrameNumberRenderThread % NumSafeFrames;
91 Цикл — for (int32 BucketIndex = 0; BucketIndex < NumPoolBuckets; BucketIndex++)
93   Объявляет — int32 LastNum = UniformBufferPool[BucketIndex].Num();
94   Вызывает UniformBufferPool[BucketIndex].Append(SafeUniformBufferPools[SafeFrameIndex][BucketIndex])
95   Ветка препроцессора — #if DO_CHECK
96     Цикл с условием — while (LastNum < UniformBufferPool[BucketIndex].Num())
98       Вызывает check(IsValidRef(UniformBufferPool[BucketIndex][LastNum].Buffer))
99       Операция — LastNum++
102   Вызывает SafeUniformBufferPools[SafeFrameIndex][BucketIndex].Reset()
```

<a id="sym-1604260"></a>

## IsPoolingEnabled

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 106 · function

```
bool IsPoolingEnabled()
```

AST · строки 106–111

```
108 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.UniformBufferPooling"));
109 Объявляет — int32 CVarValue = CVar->GetValueOnAnyThread();
110 Возвращает CVarValue != 0
```

<a id="sym-1604261"></a>

## CreateAndUpdatePooledUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 113 · function

```
TRefCountPtr<ID3D11Buffer> CreateAndUpdatePooledUniformBuffer(FD3D11Device * Device,FD3D11DeviceContext * Context,const void * Contents,uint32 NumBytes)
```

AST · строки 113–168

```
119 Объявляет — TRefCountPtr<ID3D11Buffer> UniformBufferResource;
122 Объявляет — const uint32 BucketIndex = GetPoolBucketIndex(NumBytes);
123 Объявляет — TArray<FPooledUniformBuffer>& PoolBucket = UniformBufferPool[BucketIndex];
125 Если (PoolBucket.Num() > 0)
128   Объявляет — FPooledUniformBuffer FreeBufferEntry = PoolBucket.Pop();
129   Вызывает check(IsValidRef(FreeBufferEntry.Buffer))
130   Вызывает checkf(FreeBufferEntry.CreatedSize >= NumBytes, TEXT("%u %u %u %u"), NumBytes, BucketIndex, FreeBufferEntry.CreatedSize, GetPoolBucketSize(NumBytes))
131   Вызывает DEC_DWORD_STAT(STAT_D3D11NumFreeUniformBuffers)
132   Вызывает DEC_MEMORY_STAT_BY(STAT_D3D11FreeUniformBufferMemory, FreeBufferEntry.CreatedSize)
133   Записывает в UniformBufferResource значение FreeBufferEntry.Buffer
136 Если (!IsValidRef(UniformBufferResource))
138   Объявляет — D3D11_BUFFER_DESC Desc;
140   Записывает в Desc.ByteWidth значение GetPoolBucketSize(NumBytes)
144   Записывает в Desc.Usage значение D3D11_USAGE_DYNAMIC
145   Записывает в Desc.BindFlags значение D3D11_BIND_CONSTANT_BUFFER
146   Записывает в Desc.CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE
147   Записывает в Desc.MiscFlags значение 0
148   Записывает в Desc.StructureByteStride значение 0
150   Вызывает VERIFYD3D11RESULT_EX(Device->CreateBuffer(&Desc, NULL, UniformBufferResource.GetInitReference()), Device)
152   Вызывает D3D11BufferStats::UpdateUniformBufferStats(UniformBufferResource, Desc.ByteWidth, true)
155 Вызывает check(IsValidRef(UniformBufferResource))
157 Если (Contents)
159   Объявляет — D3D11_MAPPED_SUBRESOURCE MappedSubresource;
161   Вызывает VERIFYD3D11RESULT_EX(Context->Map(UniformBufferResource, 0, D3D11_MAP_WRITE_DISCARD, 0, &MappedSubresource), Device)
162   Вызывает check(MappedSubresource.RowPitch >= NumBytes)
163   Вызывает FMemory::Memcpy(MappedSubresource.pData, Contents, NumBytes)
164   Вызывает Context->Unmap(UniformBufferResource, 0)
167 Возвращает UniformBufferResource
```

<a id="sym-1604262"></a>

## FD3D11DynamicRHI::RHICreateUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 170 · function

```
FUniformBufferRHIRef FD3D11DynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

AST с фрагментами · строки 170–277

```
172 Если (Contents && Validation == EUniformBufferValidation::ValidateResources)
174   Вызывает ValidateShaderParameterResourcesRHI(Contents, *Layout)
177 Объявляет — FD3D11UniformBuffer* NewUniformBuffer = nullptr;
178 Объявляет — const uint32 NumBytes = Layout->ConstantBufferSize;
179 Если (NumBytes > 0)
182   Вызывает check(Align(NumBytes,16) == NumBytes)
183   Вызывает check(Align(Contents,16) == Contents)
184   Вызывает check(NumBytes <= D3D11_REQ_CONSTANT_BUFFER_ELEMENT_COUNT * 16)
185   Вызывает check(NumBytes < (1 << NumPoolBuckets))
187   Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11UpdateUniformBufferTime)
189   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
229   Операция — else { // No pooling D3D11_BUFFER_DESC Desc; Desc.ByteWidth = NumBytes; Desc.Usage = D3D11_USAGE_DYNAMIC; Desc.BindFlags = D3D11_BIND_CONSTANT_BUFFER; Desc.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE; Desc.MiscFlags = 0; Desc.StructureByteStride = 0
240   Объявляет — D3D11_SUBRESOURCE_DATA ImmutableData;
241   Записывает в ImmutableData.pSysMem значение Contents
242   Записывает в ImmutableData.SysMemPitch значение ImmutableData.SysMemSlicePitch = 0
244   Объявляет — TRefCountPtr<ID3D11Buffer> UniformBufferResource;
245   Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateBuffer(&Desc, Contents ? &ImmutableData : nullptr,UniformBufferResource.GetInitReference()), Direct3DDevice)
247   Объявляет — const bool bAllocatedFromPool = false;
248   Записывает в NewUniformBuffer значение new FD3D11UniformBuffer(this, Layout, UniformBufferResource, FRingAllocation(), bAllocatedFromPool)
250   Вызывает INC_DWORD_STAT(STAT_D3D11NumImmutableUniformBuffers)
```

<a id="sym-1604263"></a>

## FD3D11DynamicRHI::RHICreateUniformBuffer::__anon4ec181d30102

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 219 · function

```
FD3D11DynamicRHI::RHICreateUniformBuffer::__anon4ec181d30102()
```

Лямбда AST · строки 219–226

```
218 Захват лямбды — [NewUniformBuffer, CPUContent, NumBytes]
220 Записывает в NewUniformBuffer->Resource значение CreateAndUpdatePooledUniformBuffer( D3D11RHI_DEVICE, D3D11RHI_IMMEDIATE_CONTEXT, CPUContent, NumBytes)
225 Вызывает FMemory::Free(CPUContent)
```

<a id="sym-1604264"></a>

## UpdateUniformBufferContents

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 279 · function

```
void UpdateUniformBufferContents(FD3D11Device * Direct3DDevice,FD3D11DeviceContext * Context,FD3D11UniformBuffer * UniformBuffer,const void * Contents,uint32 ConstantBufferSize)
```

AST · строки 279–294

```
282 Если (ConstantBufferSize > 0)
285   Вызывает check(Align(Contents, 16) == Contents)
287   Объявляет — D3D11_MAPPED_SUBRESOURCE MappedSubresource;
289   Вызывает VERIFYD3D11RESULT_EX(Context->Map(UniformBuffer->Resource.GetReference(), 0, D3D11_MAP_WRITE_DISCARD, 0, &MappedSubresource), Direct3DDevice)
290   Вызывает check(MappedSubresource.RowPitch >= ConstantBufferSize)
291   Вызывает FMemory::Memcpy(MappedSubresource.pData, Contents, ConstantBufferSize)
292   Вызывает Context->Unmap(UniformBuffer->Resource.GetReference(), 0)
```

<a id="sym-1604265"></a>

## FD3D11DynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 296 · function

```
void FD3D11DynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

AST · строки 296–359

```
298 Вызывает check(UniformBufferRHI)
300 Объявляет — FD3D11UniformBuffer* UniformBuffer = ResourceCast(UniformBufferRHI);
301 Объявляет — const FRHIUniformBufferLayout& Layout = UniformBufferRHI->GetLayout();
302 Вызывает ValidateShaderParameterResourcesRHI(Contents, Layout)
304 Объявляет — const uint32 ConstantBufferSize = Layout.ConstantBufferSize;
305 Объявляет — const int32 NumResources = Layout.Resources.Num();
307 Вызывает check(UniformBuffer->GetResourceTable().Num() == NumResources)
309 Если (RHICmdList.Bypass())
311   Вызывает UpdateUniformBufferContents(Direct3DDevice, Direct3DDeviceIMContext, UniformBuffer, Contents, ConstantBufferSize)
313   Цикл — for (int32 Index = 0; Index < NumResources; ++Index)
315     Объявляет — const auto Parameter = Layout.Resources[Index];
316     Записывает в UniformBuffer->GetResourceTable()[Index] значение GetShaderParameterResourceRHI(Contents, Parameter.MemberOffset, Parameter.MemberType)
319 Иначе
321   Объявляет — FRHIResource** CmdListResources = nullptr;
322   Объявляет — void* CmdListConstantBufferData = nullptr;
324   Если (NumResources > 0)
326     Записывает в CmdListResources значение (FRHIResource**)RHICmdList.Alloc(sizeof(FRHIResource*) * NumResources, alignof(FRHIResource*))
328     Цикл — for (int32 Index = 0; Index < NumResources; ++Index)
330       Объявляет — const auto Parameter = Layout.Resources[Index];
331       Записывает в CmdListResources[Index] значение GetShaderParameterResourceRHI(Contents, Parameter.MemberOffset, Parameter.MemberType)
335   Если (ConstantBufferSize > 0)
337     Записывает в CmdListConstantBufferData значение (void*)RHICmdList.Alloc(ConstantBufferSize, 16)
338     Вызывает FMemory::Memcpy(CmdListConstantBufferData, Contents, ConstantBufferSize)
341   Вызывает RHICmdList.EnqueueLambda([Direct3DDeviceIMContext = Direct3DDeviceIMContext.GetReference(), Direct3DDevice = Direct3DDevice.GetReference(), UniformBuffer, CmdListResources, NumResources, CmdListConstantBufferData, ConstantBufferSize](FRHICommandListBase&) { UpdateUniformBufferContents(Direct3DDevice, Direct3DDeviceIMContext, UniformBuffer, CmdListConstantBufferData, ConstantBufferSize); // Update resource table. for (int32 ResourceIndex = 0; ResourceIndex < NumResources; ++ResourceIndex) { UniformBuffer->GetResourceTable()[ResourceIndex] = CmdListResources[ResourceIndex]; } })
357   Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1604266"></a>

## FD3D11DynamicRHI::RHIUpdateUniformBuffer::__anon4ec181d30202

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 348 · function

```
FD3D11DynamicRHI::RHIUpdateUniformBuffer::__anon4ec181d30202(FRHICommandListBase&)
```

Лямбда AST · строки 348–356

```
341 Захват лямбды — [Direct3DDeviceIMContext = Direct3DDeviceIMContext.GetReference(), Direct3DDevice = Direct3DDevice.GetReference(), UniformBuffer, CmdListResources, NumResources, CmdListConstantBufferData, ConstantBufferSize]
349 Вызывает UpdateUniformBufferContents(Direct3DDevice, Direct3DDeviceIMContext, UniformBuffer, CmdListConstantBufferData, ConstantBufferSize)
352 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < NumResources; ++ResourceIndex)
354   Записывает в UniformBuffer->GetResourceTable()[ResourceIndex] значение CmdListResources[ResourceIndex]
```

<a id="sym-1604267"></a>

## FD3D11UniformBuffer::~FD3D11UniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 361 · function

```
FD3D11UniformBuffer::~FD3D11UniformBuffer()
```

AST · строки 361–392

```
364 Если (bAllocatedFromPool && !RingAllocation.IsValid() && Resource != nullptr)
366   Вызывает check(IsInRHIThread() || IsInRenderingThread())
367   Объявляет — D3D11_BUFFER_DESC Desc;
368   Вызывает Resource->GetDesc(&Desc)
371   Если (Desc.CPUAccessFlags == D3D11_CPU_ACCESS_WRITE && Desc.Usage == D3D11_USAGE_DYNAMIC)
373     Вызывает check(IsValidRef(Resource))
374     Объявляет — FPooledUniformBuffer NewEntry;
375     Записывает в NewEntry.Buffer значение Resource
376     Записывает в NewEntry.FrameFreed значение GFrameNumberRenderThread
377     Записывает в NewEntry.CreatedSize значение Desc.ByteWidth
380     Объявляет — const int32 SafeFrameIndex = (GFrameNumberRenderThread - 1) % NumSafeFrames;
381     Объявляет — const uint32 BucketIndex = GetPoolBucketIndex(Desc.ByteWidth);
382     Объявляет — int32 LastNum = SafeUniformBufferPools[SafeFrameIndex][BucketIndex].Num();
383     Вызывает check(Desc.ByteWidth <= GetPoolBucketSize(Desc.ByteWidth))
384     Вызывает SafeUniformBufferPools[SafeFrameIndex][BucketIndex].Add(NewEntry)
385     Вызывает INC_DWORD_STAT(STAT_D3D11NumFreeUniformBuffers)
386     Вызывает INC_MEMORY_STAT_BY(STAT_D3D11FreeUniformBufferMemory, Desc.ByteWidth)
388     Вызывает FPlatformMisc::MemoryBarrier()
389     Вызывает check(SafeUniformBufferPools[SafeFrameIndex][BucketIndex].Num() == LastNum + 1)
```

<a id="sym-1604268"></a>

## FD3D11DynamicRHI::ReleasePooledUniformBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11UniformBuffer.cpp, строка 395 · function

```
void FD3D11DynamicRHI::ReleasePooledUniformBuffers()
```

AST · строки 395–411

```
399 Цикл — for (int32 BucketIndex = 0; BucketIndex < NumPoolBuckets; BucketIndex++)
401   Вызывает UniformBufferPool[BucketIndex].Empty()
404 Цикл — for (int32 SafeFrameIndex = 0; SafeFrameIndex < NumSafeFrames; SafeFrameIndex++)
406   Цикл — for (int32 BucketIndex = 0; BucketIndex < NumPoolBuckets; BucketIndex++)
408     Вызывает SafeUniformBufferPools[SafeFrameIndex][BucketIndex].Empty()
```

<a id="sym-1604269"></a>

## SetD3D11ObjectName

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 18 · function

```
void SetD3D11ObjectName(ID3D11DeviceChild * Object,FAnsiStringView Name)
```

AST · строки 18–26

```
20 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
21   Если (Object)
23     Вызывает Object->SetPrivateData(WKPDID_D3DDebugObjectName, Name.Len() + 1, GetData(Name))
```

<a id="sym-1604270"></a>

## SetD3D11ObjectName

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 28 · function

```
void SetD3D11ObjectName(ID3D11DeviceChild * Object,FStringView Name)
```

AST · строки 28–37

```
30 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
31   Если (Object != nullptr)
33     Объявляет — FAnsiString AnsiString(Name);
34     Вызывает SetD3D11ObjectName(Object, AnsiString)
```

<a id="sym-1604271"></a>

## SetD3D11ResourceName

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 39 · function

```
void SetD3D11ResourceName(FD3D11Texture * Texture,FStringView Name)
```

AST · строки 39–42

```
41 Вызывает SetD3D11ObjectName(Texture->GetResource(), Name)
```

<a id="sym-1604272"></a>

## SetD3D11ResourceName

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 44 · function

```
void SetD3D11ResourceName(FD3D11Buffer * Buffer,FStringView Name)
```

AST · строки 44–47

```
46 Вызывает SetD3D11ObjectName(Buffer->GetResource(), Name)
```

<a id="sym-1604273"></a>

## SetD3D11ResourceName

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 49 · function

```
void SetD3D11ResourceName(FD3D11UnorderedAccessView * UAV,FStringView Name)
```

Передаёт управление SetD3D11ObjectName с аргументами UAV->View, Name. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает SetD3D11ObjectName(UAV->View, Name)
```

<a id="sym-1604274"></a>

## GetD3D11DeviceHungErrorString

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 54 · function

```
FString GetD3D11DeviceHungErrorString(HRESULT ErrorCode)
```

AST с фрагментами · строки 54–69

```
56 Объявляет — FString ErrorCodeText;
58 Выбор ветви — switch(ErrorCode)
60   Вызывает D3DERR(DXGI_ERROR_DEVICE_HUNG)
61   Вызывает D3DERR(DXGI_ERROR_DEVICE_REMOVED)
62   Вызывает D3DERR(DXGI_ERROR_DEVICE_RESET)
63   Вызывает D3DERR(DXGI_ERROR_DRIVER_INTERNAL_ERROR)
64   Вызывает D3DERR(DXGI_ERROR_INVALID_CALL)
65   Ветка default
65     Записывает в ErrorCodeText значение FString::Printf(TEXT("%08X"),(int32)ErrorCode)
68 Возвращает ErrorCodeText
```

<a id="sym-1604275"></a>

## GetD3D11ErrorString

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 71 · function

```
FString GetD3D11ErrorString(HRESULT ErrorCode,ID3D11Device * Device)
```

AST с фрагментами · строки 71–98

```
73 Объявляет — FString ErrorCodeText;
75 Выбор ветви — switch(ErrorCode)
77   Вызывает D3DERR(S_OK)
78   Вызывает D3DERR(D3D11_ERROR_FILE_NOT_FOUND)
79   Вызывает D3DERR(D3D11_ERROR_TOO_MANY_UNIQUE_STATE_OBJECTS)
80   Вызывает D3DERR(E_FAIL)
81   Вызывает D3DERR(E_INVALIDARG)
82   Вызывает D3DERR(E_OUTOFMEMORY)
83   Вызывает D3DERR(DXGI_ERROR_INVALID_CALL)
84   Вызывает D3DERR(DXGI_ERROR_WAS_STILL_DRAWING)
85   Вызывает D3DERR(E_NOINTERFACE)
86   Вызывает D3DERR(DXGI_ERROR_DEVICE_REMOVED)
87   Вызывает D3DERR(DXGI_ERROR_NOT_CURRENTLY_AVAILABLE)
88   Ветка default
88     Записывает в ErrorCodeText значение FString::Printf(TEXT("%08X"),(int32)ErrorCode)
91 Если (ErrorCode == DXGI_ERROR_DEVICE_REMOVED && Device)
93   Объявляет — HRESULT hResDeviceRemoved = Device->GetDeviceRemovedReason();
94   Обновляет ErrorCodeText операцией += с FString(" ") + GetD3D11DeviceHungErrorString(hResDeviceRemoved)
97 Возвращает ErrorCodeText
```

<a id="sym-1604276"></a>

## GetD3D11TextureFlagString

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 102 · function

```
FString GetD3D11TextureFlagString(uint32 TextureFlags)
```

AST · строки 102–127

```
104 Объявляет — FString TextureFormatText;
106 Если (TextureFlags & D3D11_BIND_RENDER_TARGET)
108   Обновляет TextureFormatText операцией += с TEXT("D3D11_BIND_RENDER_TARGET ")
111 Если (TextureFlags & D3D11_BIND_DEPTH_STENCIL)
113   Обновляет TextureFormatText операцией += с TEXT("D3D11_BIND_DEPTH_STENCIL ")
116 Если (TextureFlags & D3D11_BIND_SHADER_RESOURCE)
118   Обновляет TextureFormatText операцией += с TEXT("D3D11_BIND_SHADER_RESOURCE ")
121 Если (TextureFlags & D3D11_BIND_UNORDERED_ACCESS)
123   Обновляет TextureFormatText операцией += с TEXT("D3D11_BIND_UNORDERED_ACCESS ")
126 Возвращает TextureFormatText
```

<a id="sym-1604277"></a>

## TerminateOnDeviceRemoved

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 130 · function

```
void TerminateOnDeviceRemoved(HRESULT D3DResult,ID3D11Device * Direct3DDevice)
```

AST · строки 130–189

```
132 Если (D3DResult == DXGI_ERROR_DEVICE_REMOVED)
134   Вызывает FGenericCrashContext::SetEngineData(TEXT("GPUCrash.D3DResult"), FString::FromInt(D3DResult))
135   Если (Direct3DDevice)
137     Объявляет — const HRESULT hRes = Direct3DDevice->GetDeviceRemovedReason();
138     Если (hRes != S_OK)
140       Вызывает FGenericCrashContext::SetEngineData(TEXT("GPUCrash.D3DDeviceRemovedReason"), FString::FromInt(hRes))
144   Ветка препроцессора — #if NV_AFTERMATH
145     Объявляет — TArray<UE::RHICore::Nvidia::Aftermath::FCrashResult> AftermathResults;
146     Вызывает UE::RHICore::Nvidia::Aftermath::OnGPUCrash(AftermathResults)
149   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
150   Если (GameEngine)
152     Вызывает GameEngine->OnGPUCrash()
156   Вызывает ReportGPUCrash(TEXT("GPU Crash dump Triggered"), nullptr)
158   Записывает в GIsGPUCrashed значение true
159   Если (Direct3DDevice)
161     Объявляет — HRESULT hRes = Direct3DDevice->GetDeviceRemovedReason();
163     Объявляет — const TCHAR* Reason = TEXT("?");
164     Выбор ветви — switch (hRes)
166       Ветка DXGI_ERROR_DEVICE_HUNG
166         Записывает в Reason значение TEXT("HUNG")
166         Выходит из ближайшего цикла или switch — break;
167       Ветка DXGI_ERROR_DEVICE_REMOVED
167         Записывает в Reason значение TEXT("REMOVED")
167         Выходит из ближайшего цикла или switch — break;
168       Ветка DXGI_ERROR_DEVICE_RESET
168         Записывает в Reason значение TEXT("RESET")
168         Выходит из ближайшего цикла или switch — break;
169       Ветка DXGI_ERROR_DRIVER_INTERNAL_ERROR
169         Записывает в Reason значение TEXT("INTERNAL_ERROR")
169         Выходит из ближайшего цикла или switch — break;
170       Ветка DXGI_ERROR_INVALID_CALL
170         Записывает в Reason значение TEXT("INVALID_CALL")
170         Выходит из ближайшего цикла или switch — break;
171       Ветка S_OK
171         Записывает в Reason значение TEXT("S_OK")
171         Выходит из ближайшего цикла или switch — break;
176     Вызывает UE_LOGF(LogD3D11RHI, Fatal, "Unreal Engine is exiting due to D3D device being lost. (Error: 0x%X - '%ls')", hRes, Reason)
178   Иначе
180     Вызывает UE_LOGF(LogD3D11RHI, Fatal, "Unreal Engine is exiting due to D3D device being lost. D3D device was not available to determine DXGI cause.")
185   Ветка препроцессора — #if !IS_MONOLITHIC
186     Вызывает FPlatformMisc::RequestExit(true, TEXT("TerminateOnDeviceRemoved"))
```

<a id="sym-1604278"></a>

## GetAndLogMemoryStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 191 · function

```
void GetAndLogMemoryStats(const FD3D11Adapter & InAdapter,uint64 & OutVRAMBudgetBytes,uint64 & OutVRAMUsageBytes)
```

AST · строки 191–203

```
193 Объявляет — FRHIMemoryStats MemoryStats;
194 Если (SUCCEEDED(UE::DXGIUtilities::GetD3DMemoryStats(InAdapter.DXGIAdapter, MemoryStats)))
196   Вызывает UE_LOGF(LogD3D11RHI, Error, "\tLocal Budget:\t%7.2f MB", MemoryStats.BudgetLocal / (1024.0f * 1024))
197   Вызывает UE_LOGF(LogD3D11RHI, Error, "\tLocal Used:\t%7.2f MB", MemoryStats.UsedLocal / (1024.0f * 1024))
198   Вызывает UE_LOGF(LogD3D11RHI, Error, "\tSystem Budget:\t%7.2f MB", MemoryStats.BudgetSystem / (1024.0f * 1024))
199   Вызывает UE_LOGF(LogD3D11RHI, Error, "\tSystem Used:\t%7.2f MB", MemoryStats.UsedSystem / (1024.0f * 1024))
200   Записывает в OutVRAMBudgetBytes значение MemoryStats.BudgetLocal
201   Записывает в OutVRAMUsageBytes значение MemoryStats.UsedLocal
```

<a id="sym-1604279"></a>

## TerminateOnOutOfMemory

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 205 · function

```
void TerminateOnOutOfMemory(HRESULT D3DResult,bool bCreatingTextures)
```

AST · строки 205–237

```
207 Если (D3DResult == E_OUTOFMEMORY)
209   Объявляет — uint64 VRAMBudgetBytes = 0, VRAMUsageBytes = 0;
210   Вызывает GetAndLogMemoryStats(GD3D11RHI->GetAdapter(), VRAMBudgetBytes, VRAMUsageBytes)
211   Вызывает FPlatformMemory::DumpStats(*GLog)
212   Записывает в FPlatformMemory::bIsOOM значение true
214   Вызывает FCoreDelegates::GetGPUOutOfMemoryDelegate().Broadcast(VRAMBudgetBytes, VRAMUsageBytes)
216   Если (bCreatingTextures)
218     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *LOCTEXT("OutOfVideoMemoryTextures", "Out of video memory trying to allocate a texture! Make sure your video card has the minimum required memory, try lowering the resolution and/or closing other applications that are running. Exiting...").ToString(), TEXT("Error"))
220   Иначе
222     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *NSLOCTEXT("D3D11RHI", "OutOfMemory", "Out of video memory trying to allocate a rendering resource. Make sure your video card has the minimum required memory, try lowering the resolution and/or closing other applications that are running. Exiting...").ToString(), TEXT("Error"))
224   Ветка препроцессора — #if STATS
225     Вызывает GetRendererModule().DebugLogOnCrash()
227   Объявляет — static IConsoleVariable* GPUCrashOOM = IConsoleManager::Get().FindConsoleVariable(TEXT("r.GPUCrashOnOutOfMemory"));
228   Если (GPUCrashOOM && GPUCrashOOM->GetInt())
230     Вызывает UE_LOGF(LogD3D11RHI, Fatal, "Out of video memory trying to allocate a rendering resource")
232   Иначе
234     Вызывает FPlatformMisc::RequestExit(true, TEXT("TerminateOnOutOfMemory"))
```

<a id="sym-1604280"></a>

## VerifyD3D11ResultNoExit

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 239 · function

```
void VerifyD3D11ResultNoExit(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device)
```

AST · строки 239–246

```
241 Вызывает check(FAILED(D3DResult))
243 Объявляет — const FString& ErrorString = GetD3D11ErrorString(D3DResult, Device);
245 Вызывает UE_LOGF(LogD3D11RHI, Error, "%ls failed with error %ls\n at %ls:%u\n Error Code List: https://docs.microsoft.com/en-us/windows/desktop/direct3ddxgi/dxgi-error", ANSI_TO_TCHAR(Code), *ErrorString, ANSI_TO_TCHAR(Filename), Line)
```

<a id="sym-1604281"></a>

## VerifyD3D11Result

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 248 · function

```
void VerifyD3D11Result(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device)
```

AST · строки 248–260

```
250 Вызывает check(FAILED(D3DResult))
252 Объявляет — const FString& ErrorString = GetD3D11ErrorString(D3DResult, Device);
254 Вызывает UE_LOGF(LogD3D11RHI, Error, "%ls failed with error %ls\n at %ls:%u", ANSI_TO_TCHAR(Code), *ErrorString, ANSI_TO_TCHAR(Filename), Line)
256 Вызывает TerminateOnDeviceRemoved(D3DResult, Device)
257 Вызывает TerminateOnOutOfMemory(D3DResult, false)
259 Вызывает UE_LOGF(LogD3D11RHI, Fatal,"%ls failed with error %ls\n at %ls:%u",ANSI_TO_TCHAR(Code), *ErrorString, ANSI_TO_TCHAR(Filename), Line)
```

<a id="sym-1604282"></a>

## VerifyD3D11ShaderResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 262 · function

```
void VerifyD3D11ShaderResult(FRHIShader * Shader,HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device)
```

AST · строки 262–273

```
264 Вызывает check(FAILED(D3DResult))
266 Объявляет — const FString& ErrorString = GetD3D11ErrorString(D3DResult, Device);
268 Вызывает UE_LOGF(LogD3D11RHI, Error, "%ls failed trying to create shader '%ls' with error %ls\n at %ls:%u", ANSI_TO_TCHAR(Code), Shader->GetShaderName(), *ErrorString, ANSI_TO_TCHAR(Filename), Line)
269 Вызывает TerminateOnDeviceRemoved(D3DResult, Device)
270 Вызывает TerminateOnOutOfMemory(D3DResult, false)
272 Вызывает UE_LOGF(LogD3D11RHI, Fatal, "%ls failed trying to create shader '%ls' with error %ls\n at %ls:%u", ANSI_TO_TCHAR(Code), Shader->GetShaderName(), *ErrorString, ANSI_TO_TCHAR(Filename), Line)
```

<a id="sym-1604283"></a>

## VerifyD3D11CreateTextureResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 275 · function

```
void VerifyD3D11CreateTextureResult(HRESULT D3DResult,int32 UEFormat,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,uint32 SizeX,uint32 SizeY,uint32 SizeZ,uint8 D3DFormat,uint32 NumMips,uint32 Flags,D3D11_USAGE Usage,uint32 CPUAccessFlags,uint32 MiscFlags,uint32 SampleCount,uint32 SampleQuality,const void * SubResPtr,uint32 SubResPitch,uint32 SubResSlicePitch,ID3D11Device * Device,const TCHAR * DebugName)
```

AST · строки 275–341

```
279 Вызывает check(FAILED(D3DResult))
281 Объявляет — const FString ErrorString = GetD3D11ErrorString(D3DResult, 0);
282 Объявляет — const TCHAR* D3DFormatString = UE::DXGIUtilities::GetFormatString((DXGI_FORMAT)D3DFormat);
284 Объявляет — FString DebugInfoString;
286 Если (FScopedDebugInfo* DebugInfo = FScopedDebugInfo::GetDebugInfoStack())
288   Записывает в DebugInfoString значение DebugInfo->GetFunctionName()
291 Вызывает UE_LOGF(LogD3D11RHI, Error, "%ls failed with error %ls\n at %ls:%u\n Size=%ix%ix%i PF=%d D3DFormat=%ls(0x%08X), NumMips=%i, Flags=%ls, Usage:0x%x, CPUFlags:0x%x, MiscFlags:0x%x, SampleCount:0x%x, SampleQuality:0x%x, SubresPtr:0x%p, SubresPitch:%i, SubresSlicePitch:%i, Name:'%ls', DebugInfo: %ls", ANSI_TO_TCHAR(Code), *ErrorString, ANSI_TO_TCHAR(Filename), Line, SizeX, SizeY, SizeZ, UEFormat, D3DFormatString, D3DFormat, NumMips, *GetD3D11TextureFlagString(Flags), Usage, CPUAccessFlags, MiscFlags, SampleCount, SampleQuality, SubResPtr, SubResPitch, SubResSlicePitch, DebugName ? DebugName : TEXT(""), *DebugInfoString)
316 Вызывает TerminateOnDeviceRemoved(D3DResult, Device)
317 Вызывает TerminateOnOutOfMemory(D3DResult, true)
319 Вызывает UE_LOGF(LogD3D11RHI, Fatal, "%ls failed with error %ls\n at %ls:%u\n Size=%ix%ix%i PF=%d Format=%ls(0x%08X), NumMips=%i, Flags=%ls, Usage:0x%x, CPUFlags:0x%x, MiscFlags:0x%x, SampleCount:0x%x, SampleQuality:0x%x, SubresPtr:0x%p, SubresPitch:%i, SubresSlicePitch:%i", ANSI_TO_TCHAR(Code), *ErrorString, ANSI_TO_TCHAR(Filename), Line, SizeX, SizeY, SizeZ, UEFormat, D3DFormatString, D3DFormat, NumMips, *GetD3D11TextureFlagString(Flags), Usage, CPUAccessFlags, MiscFlags, SampleCount, SampleQuality, SubResPtr, SubResPitch, SubResSlicePitch)
```

<a id="sym-1604284"></a>

## VerifyD3D11ResizeViewportResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 343 · function

```
void VerifyD3D11ResizeViewportResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,const FD3D11ResizeViewportState & OldState,const FD3D11ResizeViewportState & NewState,ID3D11Device * Device)
```

AST · строки 343–394

```
352 Вызывает check(FAILED(D3DResult))
354 Объявляет — const FString ErrorString = GetD3D11ErrorString(D3DResult, 0);
355 Объявляет — const TCHAR* OldStateFormat = UE::DXGIUtilities::GetFormatString(OldState.Format);
356 Объявляет — const TCHAR* NewStateFormat = UE::DXGIUtilities::GetFormatString(NewState.Format);
358 Вызывает UE_LOGF(LogD3D11RHI, Error, "%ls failed with error %ls\n at %ls:%u\n (Size=%ix%i Fullscreen=%d Format=%ls(0x%08X)) -> (Size=%ix%i Fullscreen=%d Format=%ls(0x%08X))", ANSI_TO_TCHAR(Code), *ErrorString, ANSI_TO_TCHAR(Filename), Line, OldState.SizeX, OldState.SizeY, OldState.bIsFullscreen ? 1 : 0, OldStateFormat, OldState.Format, NewState.SizeX, NewState.SizeY, NewState.bIsFullscreen ? 1 : 0, NewStateFormat, NewState.Format)
375 Вызывает TerminateOnDeviceRemoved(D3DResult, Device)
376 Вызывает TerminateOnOutOfMemory(D3DResult, true)
378 Вызывает UE_LOGF(LogD3D11RHI, Fatal, "%ls failed with error %ls\n at %ls:%u\n (Size=%ix%i Fullscreen=%d Format=%ls(0x%08X)) -> (Size=%ix%i Fullscreen=%d Format=%ls(0x%08X))", ANSI_TO_TCHAR(Code), *ErrorString, ANSI_TO_TCHAR(Filename), Line, OldState.SizeX, OldState.SizeY, OldState.bIsFullscreen ? 1 : 0, OldStateFormat, OldState.Format, NewState.SizeX, NewState.SizeY, NewState.bIsFullscreen ? 1 : 0, NewStateFormat, NewState.Format)
```

<a id="sym-1604285"></a>

## VerifyD3D11CreateViewResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 396 · function

```
void VerifyD3D11CreateViewResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device,const FString & ResourceName,const D3D11_UNORDERED_ACCESS_VIEW_DESC & Desc)
```

AST · строки 396–424

```
398 Вызывает check(FAILED(D3DResult))
400 Объявляет — D3D11_FEATURE_DATA_FORMAT_SUPPORT FormatSupport{};
401 Записывает в FormatSupport.InFormat значение Desc.Format
402 Вызывает Device->CheckFeatureSupport(D3D11_FEATURE_FORMAT_SUPPORT, &FormatSupport, sizeof(FormatSupport))
404 Объявляет — D3D11_FEATURE_DATA_FORMAT_SUPPORT2 FormatSupport2{};
405 Записывает в FormatSupport2.InFormat значение Desc.Format
406 Вызывает Device->CheckFeatureSupport(D3D11_FEATURE_FORMAT_SUPPORT2, &FormatSupport2, sizeof(FormatSupport2))
408 Объявляет — const TCHAR* ViewFormat = UE::DXGIUtilities::GetFormatString(Desc.Format);
410 Объявляет — const FString& ErrorString = GetD3D11ErrorString(D3DResult, Device);
412 Вызывает UE_LOGF(LogD3D11RHI, Error, "%ls failed with error %ls (Name='%ls', Format='%ls' (0x%08X), FormatSupport=0x%08X, FormatSupport2=0x%08X)\n at %ls:%u", ANSI_TO_TCHAR(Code), *ErrorString, *ResourceName, ViewFormat, Desc.Format, FormatSupport.OutFormatSupport, FormatSupport2.OutFormatSupport2, ANSI_TO_TCHAR(Filename), Line)
417 Вызывает TerminateOnDeviceRemoved(D3DResult, Device)
418 Вызывает TerminateOnOutOfMemory(D3DResult, false)
420 Вызывает UE_LOGF(LogD3D11RHI, Fatal, "%ls failed with error %ls (Name='%ls', Format='%ls' (0x%08X), FormatSupport=0x%08X, FormatSupport2=0x%08X)\n at %ls:%u", ANSI_TO_TCHAR(Code), *ErrorString, *ResourceName, ViewFormat, Desc.Format, FormatSupport.OutFormatSupport, FormatSupport2.OutFormatSupport2, ANSI_TO_TCHAR(Filename), Line)
```

<a id="sym-1604286"></a>

## VerifyD3D11CreateViewResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 426 · function

```
void VerifyD3D11CreateViewResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device,FRHITexture * Texture,const D3D11_UNORDERED_ACCESS_VIEW_DESC & Desc)
```

AST · строки 426–430

```
428 Объявляет — const FString TextureName = Texture ? Texture->GetName().ToString() : FString("<Unknown>");
429 Вызывает VerifyD3D11CreateViewResult(D3DResult, Code, Filename, Line, Device, TextureName, Desc)
```

<a id="sym-1604287"></a>

## VerifyD3D11CreateViewResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 432 · function

```
void VerifyD3D11CreateViewResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device,FRHIBuffer * Buffer,const D3D11_UNORDERED_ACCESS_VIEW_DESC & Desc)
```

AST · строки 432–443

```
434 Объявляет — FString BufferName = FString("<Unknown>");
435 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
436   Если (Buffer)
438     Записывает в BufferName значение Buffer->GetDebugName()
442 Вызывает VerifyD3D11CreateViewResult(D3DResult, Code, Filename, Line, Device, BufferName, Desc)
```

<a id="sym-1604288"></a>

## VerifyComRefCount

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 445 · function

```
void VerifyComRefCount(IUnknown * Object,int32 ExpectedRefs,const TCHAR * Code,const TCHAR * Filename,int32 Line)
```

AST · строки 445–470

```
447 Объявляет — int32 NumRefs;
449 Если (Object)
451   Вызывает Object->AddRef()
452   Записывает в NumRefs значение Object->Release()
454   Вызывает checkSlow(NumRefs == ExpectedRefs)
456   Если (NumRefs != ExpectedRefs)
458     Вызывает UE_LOGF( LogD3D11RHI, Error, "%ls:(%d): %ls has %d refs, expected %d", Filename, Line, Code, NumRefs, ExpectedRefs )
```

<a id="sym-1604289"></a>

## FD3D11BoundRenderTargets::FD3D11BoundRenderTargets

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 472 · function

```
FD3D11BoundRenderTargets::FD3D11BoundRenderTargets(ID3D11DeviceContext * InDeviceContext)
```

AST · строки 472–491

```
474 Вызывает FMemory::Memzero(RenderTargetViews,sizeof(RenderTargetViews))
475 Записывает в DepthStencilView значение NULL
476 Вызывает InDeviceContext->OMGetRenderTargets( MaxSimultaneousRenderTargets, &RenderTargetViews[0], &DepthStencilView )
484 Цикл — for (NumActiveTargets = MaxSimultaneousRenderTargets; NumActiveTargets > 0; --NumActiveTargets)
486   Если (RenderTargetViews[NumActiveTargets-1] != NULL)
488     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1604290"></a>

## FD3D11BoundRenderTargets::~FD3D11BoundRenderTargets

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 493 · function

```
FD3D11BoundRenderTargets::~FD3D11BoundRenderTargets()
```

AST · строки 493–508

```
497 Цикл — for (int32 TargetIndex = 0; TargetIndex < NumActiveTargets; ++TargetIndex)
499   Если (RenderTargetViews[TargetIndex] != nullptr)
501     Вызывает RenderTargetViews[TargetIndex]->Release()
504 Если (DepthStencilView)
506   Вызывает DepthStencilView->Release()
```

<a id="sym-1604291"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 516 · prototype

```
DEFINE_STAT(STAT_D3D11PresentTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604292"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 517 · prototype

```
DEFINE_STAT(STAT_D3D11CustomPresentTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604293"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 518 · prototype

```
DEFINE_STAT(STAT_D3D11TexturesAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604294"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 519 · prototype

```
DEFINE_STAT(STAT_D3D11TexturesReleased)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604295"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 520 · prototype

```
DEFINE_STAT(STAT_D3D11ClearShaderResourceTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604296"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 521 · prototype

```
DEFINE_STAT(STAT_D3D11CreateTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604297"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 522 · prototype

```
DEFINE_STAT(STAT_D3D11LockTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604298"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 523 · prototype

```
DEFINE_STAT(STAT_D3D11UnlockTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604299"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 524 · prototype

```
DEFINE_STAT(STAT_D3D11CopyTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604300"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 525 · prototype

```
DEFINE_STAT(STAT_D3D11NewBoundShaderStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604301"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 526 · prototype

```
DEFINE_STAT(STAT_D3D11CreateBoundShaderStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604302"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 527 · prototype

```
DEFINE_STAT(STAT_D3D11CleanUniformBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604303"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 528 · prototype

```
DEFINE_STAT(STAT_D3D11UpdateUniformBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604304"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 529 · prototype

```
DEFINE_STAT(STAT_D3D11TexturePoolMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604305"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 530 · prototype

```
DEFINE_STAT(STAT_D3D11FreeUniformBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604306"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 531 · prototype

```
DEFINE_STAT(STAT_D3D11NumFreeUniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604307"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 532 · prototype

```
DEFINE_STAT(STAT_D3D11NumImmutableUniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604308"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 533 · prototype

```
DEFINE_STAT(STAT_D3D11NumBoundShaderState)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604309"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 534 · prototype

```
DEFINE_STAT(STAT_D3D11RenderTargetCommits)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604310"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Util.cpp, строка 535 · prototype

```
DEFINE_STAT(STAT_D3D11RenderTargetCommitsUAV)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604311"></a>

## FD3D11VertexDeclarationKey::FD3D11VertexDeclarationKey

Source/Runtime/Windows/D3D11RHI/Private/D3D11VertexDeclaration.cpp, строка 22 · function

```
FD3D11VertexDeclarationKey::FD3D11VertexDeclarationKey(const FVertexDeclarationElementList & InElements)
```

AST с фрагментами · строки 22–90

```
24 Объявляет — uint16 UsedStreamsMask = 0;
25 Вызывает FMemory::Memzero(StreamStrides)
27 Цикл — for(int32 ElementIndex = 0;ElementIndex < InElements.Num();ElementIndex++)
29   Объявляет — const FVertexElement& Element = InElements[ElementIndex];
30   Объявляет — D3D11_INPUT_ELEMENT_DESC D3DElement = {0};
31   Записывает в D3DElement.InputSlot значение Element.StreamIndex
32   Записывает в D3DElement.AlignedByteOffset значение Element.Offset
33   Выбор ветви — switch (Element.Type)
35     Ветка VET_Float1
35       Записывает в D3DElement.Format значение DXGI_FORMAT_R32_FLOAT
35       Выходит из ближайшего цикла или switch — break;
36     Ветка VET_Float2
36       Записывает в D3DElement.Format значение DXGI_FORMAT_R32G32_FLOAT
36       Выходит из ближайшего цикла или switch — break;
37     Ветка VET_Float3
37       Записывает в D3DElement.Format значение DXGI_FORMAT_R32G32B32_FLOAT
37       Выходит из ближайшего цикла или switch — break;
38     Ветка VET_Float4
38       Записывает в D3DElement.Format значение DXGI_FORMAT_R32G32B32A32_FLOAT
38       Выходит из ближайшего цикла или switch — break;
39     Ветка VET_PackedNormal
39       Записывает в D3DElement.Format значение DXGI_FORMAT_R8G8B8A8_SNORM
39       Выходит из ближайшего цикла или switch — break;
40     Ветка VET_UByte4
40       Записывает в D3DElement.Format значение DXGI_FORMAT_R8G8B8A8_UINT
40       Выходит из ближайшего цикла или switch — break;
41     Ветка VET_UByte4N
41       Записывает в D3DElement.Format значение DXGI_FORMAT_R8G8B8A8_UNORM
41       Выходит из ближайшего цикла или switch — break;
42     Ветка VET_Color
42       Записывает в D3DElement.Format значение DXGI_FORMAT_B8G8R8A8_UNORM
42       Выходит из ближайшего цикла или switch — break;
43     Ветка VET_Short2
43       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_SINT
43       Выходит из ближайшего цикла или switch — break;
44     Ветка VET_Short4
44       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_SINT
44       Выходит из ближайшего цикла или switch — break;
45     Ветка VET_Short2N
45       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_SNORM
45       Выходит из ближайшего цикла или switch — break;
46     Ветка VET_Half2
46       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_FLOAT
46       Выходит из ближайшего цикла или switch — break;
47     Ветка VET_Half4
47       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_FLOAT
47       Выходит из ближайшего цикла или switch — break;
48     Ветка VET_Short4N
48       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_SNORM
48       Выходит из ближайшего цикла или switch — break;
49     Ветка VET_UShort2
49       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_UINT
49       Выходит из ближайшего цикла или switch — break;
50     Ветка VET_UShort4
50       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_UINT
50       Выходит из ближайшего цикла или switch — break;
51     Ветка VET_UShort2N
51       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_UNORM
51       Выходит из ближайшего цикла или switch — break;
52     Ветка VET_UShort4N
52       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_UNORM
52       Выходит из ближайшего цикла или switch — break;
53     Ветка VET_URGB10A2N
53       Записывает в D3DElement.Format значение DXGI_FORMAT_R10G10B10A2_UNORM
53       Выходит из ближайшего цикла или switch — break;
54     Ветка VET_UInt
54       Записывает в D3DElement.Format значение DXGI_FORMAT_R32_UINT
54       Выходит из ближайшего цикла или switch — break;
55     Ветка default
55       Вызывает UE_LOGF(LogD3D11RHI, Fatal, "Unknown RHI vertex element type %u", (uint8)InElements[ElementIndex].Type)
56   Операция — ;
57   Записывает в D3DElement.SemanticName значение "ATTRIBUTE"
58   Записывает в D3DElement.SemanticIndex значение Element.AttributeIndex
59   Записывает в D3DElement.InputSlotClass значение Element.bUseInstanceIndex ? D3D11_INPUT_PER_INSTANCE_DATA : D3D11_INPUT_PER_VERTEX_DATA
62   Записывает в D3DElement.InstanceDataStepRate значение Element.bUseInstanceIndex ? 1 : 0
64   Если ((UsedStreamsMask & 1 << Element.StreamIndex) != 0)
66     Вызывает ensure(StreamStrides[Element.StreamIndex] == Element.Stride)
68   Иначе
70     Записывает в UsedStreamsMask значение UsedStreamsMask | (1 << Element.StreamIndex)
71     Записывает в StreamStrides[Element.StreamIndex] значение Element.Stride
74   Вызывает VertexElements.Add(D3DElement)
78 Операция — struct FCompareDesc { FORCEINLINE bool operator()( const D3D11_INPUT_ELEMENT_DESC& A, const D3D11_INPUT_ELEMENT_DESC &B ) const { return ((int32)A.AlignedByteOffset + A.InputSlot * MAX_uint16) < ((int32)B.AlignedByteOffset + B.InputSlot * MAX_uint16); } }
85 Вызывает Algo::Sort(VertexElements, FCompareDesc())
88 Записывает в Hash значение FCrc::MemCrc_DEPRECATED(VertexElements.GetData(),VertexElements.Num()*sizeof(D3D11_INPUT_ELEMENT_DESC))
89 Записывает в Hash значение FCrc::MemCrc_DEPRECATED(StreamStrides, sizeof(StreamStrides), Hash)
```

<a id="sym-1604312"></a>

## FD3D11VertexDeclarationKey::FD3D11VertexDeclarationKey::FCompareDesc::operator ()

Source/Runtime/Windows/D3D11RHI/Private/D3D11VertexDeclaration.cpp, строка 80 · function

```
bool FD3D11VertexDeclarationKey::FD3D11VertexDeclarationKey::FCompareDesc::operator ()(const D3D11_INPUT_ELEMENT_DESC & A,const D3D11_INPUT_ELEMENT_DESC & B) const
```

AST · строки 80–83

```
82 Возвращает ((int32)A.AlignedByteOffset + A.InputSlot * MAX_uint16) < ((int32)B.AlignedByteOffset + B.InputSlot * MAX_uint16)
```

<a id="sym-1604313"></a>

## GetTypeHash

Source/Runtime/Windows/D3D11RHI/Private/D3D11VertexDeclaration.cpp, строка 94 · function

```
uint32 GetTypeHash(const FD3D11VertexDeclarationKey & Key)
```

AST · строки 94–97

```
96 Возвращает Key.Hash
```

<a id="sym-1604314"></a>

## operator ==

Source/Runtime/Windows/D3D11RHI/Private/D3D11VertexDeclaration.cpp, строка 100 · function

```
bool operator ==(const FD3D11VertexDeclarationKey & A,const FD3D11VertexDeclarationKey & B)
```

AST · строки 100–104

```
102 Возвращает A.VertexElements == B.VertexElements && !FMemory::Memcmp(A.StreamStrides, B.StreamStrides, sizeof(A.StreamStrides))
```

<a id="sym-1604315"></a>

## FD3D11DynamicRHI::RHICreateVertexDeclaration

Source/Runtime/Windows/D3D11RHI/Private/D3D11VertexDeclaration.cpp, строка 109 · function

```
FVertexDeclarationRHIRef FD3D11DynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

AST · строки 109–129

```
112 Объявляет — FD3D11VertexDeclarationKey Key(Elements);
115 Объявляет — FVertexDeclarationRHIRef* VertexDeclarationRefPtr = GVertexDeclarationCache.Find(Key);
116 Если (VertexDeclarationRefPtr == NULL)
119   Записывает в VertexDeclarationRefPtr значение &GVertexDeclarationCache.Add(Key,new FD3D11VertexDeclaration(Key.VertexElements, Key.StreamStrides))
123 Вызывает check(VertexDeclarationRefPtr)
124 Вызывает check(IsValidRef(*VertexDeclarationRefPtr))
125 Объявляет — FD3D11VertexDeclaration* D3D11VertexDeclaration = (FD3D11VertexDeclaration*)VertexDeclarationRefPtr->GetReference();
126 Вызывает checkSlow(D3D11VertexDeclaration->VertexElements == Key.VertexElements)
128 Возвращает *VertexDeclarationRefPtr
```

<a id="sym-1604316"></a>

## FD3D11Viewport::GetSwapChainFlags

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 98 · function

```
uint32 FD3D11Viewport::GetSwapChainFlags()
```

AST · строки 98–109

```
100 Объявляет — uint32 SwapChainFlags = GSwapChainFlags;
103 Если (bAllowTearing != !!(SwapChainFlags & DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING))
105   Обновляет SwapChainFlags операцией ^= с DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING
108 Возвращает SwapChainFlags
```

<a id="sym-1604317"></a>

## FD3D11Viewport::GetSwapChainSurface

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 115 · function

```
FD3D11Texture * FD3D11Viewport::GetSwapChainSurface(FD3D11DynamicRHI * D3DRHI,EPixelFormat PixelFormat,uint32 SizeX,uint32 SizeY,IDXGISwapChain * SwapChain)
```

AST · строки 115–207

```
118 Объявляет — TRefCountPtr<ID3D11Texture2D> BackBufferResource;
119 Если (SwapChain)
121   Вызывает VERIFYD3D11RESULT_EX(SwapChain->GetBuffer(0, IID_ID3D11Texture2D, (void**)BackBufferResource.GetInitReference()), D3DRHI->GetDevice())
123 Иначе
126   Объявляет — DXGI_FORMAT TextureFormat = GetRenderTargetFormat(PixelFormat);
127   Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
128   Вызывает FMemory::Memzero(TextureDesc)
129   Записывает в TextureDesc.Width значение SizeX
130   Записывает в TextureDesc.Height значение SizeY
131   Записывает в TextureDesc.MipLevels значение 1
132   Записывает в TextureDesc.ArraySize значение 1
133   Записывает в TextureDesc.Format значение TextureFormat
134   Записывает в TextureDesc.SampleDesc.Count значение 1
135   Записывает в TextureDesc.SampleDesc.Quality значение 0
136   Записывает в TextureDesc.Usage значение D3D11_USAGE_DEFAULT
137   Записывает в TextureDesc.BindFlags значение D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE
138   Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDevice()->CreateTexture2D(&TextureDesc, NULL, BackBufferResource.GetInitReference()), D3DRHI->GetDevice())
142 Объявляет — TRefCountPtr<ID3D11RenderTargetView> BackBufferRenderTargetView;
143 Объявляет — TRefCountPtr<ID3D11RenderTargetView> BackBufferRenderTargetViewRight;
146 Объявляет — bool const bQuadBufferStereo = D3DRHI->IsQuadBufferStereoEnabled();
147 Если (bQuadBufferStereo)
150   Объявляет — CD3D11_RENDER_TARGET_VIEW_DESC RTVDescCD3D11_left(D3D11_RTV_DIMENSION_TEXTURE2DARRAY, DXGI_FORMAT_R10G10B10A2_UNORM, 0, 0, 1);
151   Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDevice()->CreateRenderTargetView(BackBufferResource, &RTVDescCD3D11_left, BackBufferRenderTargetView.GetInitReference()), D3DRHI->GetDevice())
154   Объявляет — CD3D11_RENDER_TARGET_VIEW_DESC renderTargetViewRightDesc_right(D3D11_RTV_DIMENSION_TEXTURE2DARRAY, DXGI_FORMAT_R10G10B10A2_UNORM, 0, 1, 1);
155   Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDevice()->CreateRenderTargetView(BackBufferResource, &renderTargetViewRightDesc_right, BackBufferRenderTargetViewRight.GetInitReference()), D3DRHI->GetDevice())
157 Иначе
159   Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
160   Записывает в RTVDesc.Format значение DXGI_FORMAT_UNKNOWN
161   Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2D
162   Записывает в RTVDesc.Texture2D.MipSlice значение 0
163   Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDevice()->CreateRenderTargetView(BackBufferResource, &RTVDesc, BackBufferRenderTargetView.GetInitReference()), D3DRHI->GetDevice())
166 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
167 Вызывает BackBufferResource->GetDesc(&TextureDesc)
169 Объявляет — TArray<TRefCountPtr<ID3D11RenderTargetView> > RenderTargetViews;
170 Вызывает RenderTargetViews.Add(BackBufferRenderTargetView)
173 Если (bQuadBufferStereo)
175   Вызывает RenderTargetViews.Add(BackBufferRenderTargetViewRight)
179 Объявляет — TRefCountPtr<ID3D11ShaderResourceView> BackBufferShaderResourceView;
180 Объявляет — D3D11_SHADER_RESOURCE_VIEW_DESC SRVDesc;
181 Записывает в SRVDesc.Format значение DXGI_FORMAT_UNKNOWN
182 Записывает в SRVDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2D
183 Записывает в SRVDesc.Texture2D.MostDetailedMip значение 0
184 Записывает в SRVDesc.Texture2D.MipLevels значение 1
185 Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDevice()->CreateShaderResourceView(BackBufferResource,&SRVDesc,BackBufferShaderResourceView.GetInitReference()), D3DRHI->GetDevice())
187 Объявляет — const FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create(TEXT("FD3D11Viewport::GetSwapChainSurface"), bQuadBufferStereo ? ETextureDimension::Texture2DArray : ETextureDimension::Texture2D) .SetArraySize(bQuadBufferStereo ? 2 : 1) .SetExtent(FIntPoint(TextureDesc.Width, TextureDesc.Height)) .SetFormat(PixelFormat) .SetFlags(ETextureCreateFlags::RenderTargetable) .DetermineInititialState();
196 Объявляет — FD3D11Texture* NewTexture = new FD3D11Texture( CreateDesc, BackBufferResource, BackBufferShaderResourceView, bQuadBufferStereo ? 2 : 1, false, RenderTargetViews, {} );
206 Возвращает NewTexture
```

<a id="sym-1604318"></a>

## FD3D11Viewport::~FD3D11Viewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 209 · function

```
FD3D11Viewport::~FD3D11Viewport()
```

AST · строки 209–228

```
211 Вызывает check(IsInRHIThread() || IsInRenderingThread())
213 Ветка препроцессора — #if UE_INPUT_LATENCY_TRACKING
214   Если (SwapChain.IsValid())
216     Вызывает FRHIFrameFlipStatTrackingRunnable::Release()
222 Если (SwapChain)
224   Вызывает VERIFYD3D11RESULT_EX(SwapChain->SetFullscreenState(false, NULL), D3DRHI->GetDevice())
227 Вызывает D3DRHI->Viewports.Remove(this)
```

<a id="sym-1604319"></a>

## FD3D11Viewport::SetupDXGI_MODE_DESC

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 230 · function

```
DXGI_MODE_DESC FD3D11Viewport::SetupDXGI_MODE_DESC() const
```

AST · строки 230–243

```
232 Объявляет — DXGI_MODE_DESC Ret;
234 Записывает в Ret.Width значение SizeX
235 Записывает в Ret.Height значение SizeY
236 Записывает в Ret.RefreshRate.Numerator значение 0
237 Записывает в Ret.RefreshRate.Denominator значение 0
238 Записывает в Ret.Format значение GetRenderTargetFormat(PixelFormat)
239 Записывает в Ret.ScanlineOrdering значение DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED
240 Записывает в Ret.Scaling значение DXGI_MODE_SCALING_UNSPECIFIED
242 Возвращает Ret
```

<a id="sym-1604320"></a>

## FD3D11Viewport::Resize

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 245 · function

```
void FD3D11Viewport::Resize(uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat PreferredPixelFormat)
```

AST с фрагментами · строки 245–368

```
247 Если (bResizeInProgress)
249   Завершает вызов без значения
252 Записывает в bResizeInProgress значение true
253 Операция — ON_SCOPE_EXIT { bResizeInProgress = false; }
259 Вызывает D3DRHI->SetRenderTargets(0, nullptr, nullptr)
260 Вызывает D3DRHI->ClearState()
261 Вызывает D3DRHI->GetDeviceContext()->Flush()
263 Если (IsValidRef(CustomPresent))
265   Вызывает CustomPresent->OnBackBufferResize()
269 Если (IsValidRef(BackBuffer))
271   Вызывает check(BackBuffer->GetRefCount() == 1)
273   Вызывает checkComRefCount(BackBuffer->GetResource(),1)
274   Вызывает checkComRefCount(BackBuffer->GetRenderTargetView(0, -1),1)
275   Вызывает checkComRefCount(BackBuffer->GetShaderResourceView(),1)
277 Вызывает BackBuffer.SafeRelease()
280 Вызывает FlushRenderingCommands()
283 Записывает в PreferredPixelFormat значение D3DRHI->GetDisplayFormat(PreferredPixelFormat)
285 Объявляет — const FD3D11ResizeViewportState OldState{ SizeX, SizeY, GetRenderTargetFormat(PixelFormat), bIsFullscreen };
286 Объявляет — const FD3D11ResizeViewportState NewState{ InSizeX, InSizeY, GetRenderTargetFormat(PreferredPixelFormat), bInIsFullscreen };
288 Если (SizeX != InSizeX || SizeY != InSizeY || PixelFormat != PreferredPixelFormat)
290   Записывает в SizeX значение InSizeX
291   Записывает в SizeY значение InSizeY
292   Записывает в PixelFormat значение PreferredPixelFormat
294   Вызывает check(SizeX > 0)
295   Вызывает check(SizeY > 0)
297   Если (bNeedSwapChain)
301     Объявляет — const UINT SwapChainFlags = GetSwapChainFlags();
302     Объявляет — const DXGI_FORMAT RenderTargetFormat = GetRenderTargetFormat(PixelFormat);
305     Вызывает VERIFYD3D11RESIZEVIEWPORTRESULT(SwapChain->ResizeBuffers(0, SizeX, SizeY, RenderTargetFormat, SwapChainFlags), OldState, NewState, D3DRHI->GetDevice())
307     Если (bInIsFullscreen)
309       Объявляет — DXGI_MODE_DESC BufferDesc = SetupDXGI_MODE_DESC();
311       Если (FAILED(SwapChain->ResizeTarget(&BufferDesc)))
313         Вызывает ResetSwapChainInternal(true)
314         Вызывает VERIFYD3D11RESIZEVIEWPORTRESULT(SwapChain->ResizeBuffers(0, SizeX, SizeY, RenderTargetFormat, SwapChainFlags), OldState, NewState, D3DRHI->GetDevice())
320 Если (bIsFullscreen != bInIsFullscreen)
322   Записывает в bIsFullscreen значение bInIsFullscreen
323   Записывает в ValidState значение VIEWPORT_INVALID
325   Если (bNeedSwapChain)
329     Вызывает ResetSwapChainInternal(true)
331     Если (!bIsFullscreen)
339       Объявляет — const DXGI_MODE_DESC BufferDesc = SetupDXGI_MODE_DESC();
340       Вызывает SwapChain->ResizeTarget(&BufferDesc)
343     Объявляет — DXGI_FORMAT RenderTargetFormat = GetRenderTargetFormat(PixelFormat);
344     Вызывает VERIFYD3D11RESIZEVIEWPORTRESULT(SwapChain->ResizeBuffers(0, SizeX, SizeY, RenderTargetFormat, GetSwapChainFlags()), OldState, NewState, D3DRHI->GetDevice())
348 Объявляет — RECT WindowRect = {};
349 Вызывает GetWindowRect(WindowHandle, &WindowRect)
351 Объявляет — FVector2D WindowTopLeft((float)WindowRect.left, (float)WindowRect.top);
352 Объявляет — FVector2D WindowBottomRight((float)WindowRect.right, (float)WindowRect.bottom);
353 Объявляет — bool bHDREnabled;
354 Вызывает HDRGetMetaData(DisplayOutputFormat, DisplayColorGamut, bHDREnabled, WindowTopLeft, WindowBottomRight, (void*)WindowHandle)
357 Если (bHDREnabled)
359   Вызывает EnableHDR()
361 Иначе
363   Вызывает ShutdownHDR()
367 Записывает в BackBuffer значение GetSwapChainSurface(D3DRHI, PixelFormat, SizeX, SizeY, SwapChain)
```

<a id="sym-1604321"></a>

## IsCompositionEnabled

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 371 · function

```
bool IsCompositionEnabled()
```

AST · строки 371–378

```
373 Объявляет — BOOL bDwmEnabled = false;
374 Ветка препроцессора — #if D3D11_WITH_DWMAPI
375   Вызывает DwmIsCompositionEnabled(&bDwmEnabled)
377 Возвращает !!bDwmEnabled
```

<a id="sym-1604322"></a>

## FD3D11Viewport::PresentChecked

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 381 · function

```
bool FD3D11Viewport::PresentChecked(IRHICommandContext & RHICmdContext,int32 SyncInterval)
```

AST · строки 381–513

```
383 Объявляет — HRESULT Result = S_OK;
384 Объявляет — bool bNeedNativePresent = true;
386 Если (IsValidRef(CustomPresent))
388   Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11CustomPresentTime)
389   Записывает в bNeedNativePresent значение CustomPresent->Present(this, RHICmdContext, SyncInterval)
392 Если (bNeedNativePresent)
394   Если (SwapChain.IsValid())
396     Если (PresentBeginLatencyCallback)
398       Вызывает PresentBeginLatencyCallback()
402     Объявляет — BOOL bSwapChainFullscreenState;
403     Объявляет — TRefCountPtr<IDXGIOutput> SwapChainOutput;
404     Вызывает SwapChain->GetFullscreenState(&bSwapChainFullscreenState, SwapChainOutput.GetInitReference())
406     Если ((!!bSwapChainFullscreenState) != bIsFullscreen)
408       Записывает в ValidState значение (VIEWPORT_INVALID | VIEWPORT_FULLSCREEN_LOST)
410     Иначе
413       Объявляет — uint32 Flags = 0;
414       Если ( (GetSwapChainFlags() & DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING) != 0 && !SyncInterval && !bIsFullscreen )
416         Обновляет Flags операцией |= с DXGI_PRESENT_ALLOW_TEARING
420       Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUPresent);
421       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D11_Present)
422       Записывает в Result значение SwapChain->Present(SyncInterval, Flags)
425       Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
426         Объявляет — extern int32 GLogDX11RTRebinds;
427         Объявляет — extern FThreadSafeCounter GDX11RTRebind;
428         Объявляет — extern FThreadSafeCounter GDX11CommitGraphicsResourceTables;
429         Если (GLogDX11RTRebinds)
431           Объявляет — static int Counter = 0;
432           Операция — Counter++
433           Если (Counter == 60)
435             Записывает в Counter значение 0
436             Объявляет — int32 RTRebinds = GDX11RTRebind.Set(0);
437             Объявляет — int32 CommitGraphicsResourceTables = GDX11CommitGraphicsResourceTables.Set(0);
438             Вызывает FGenericPlatformMisc::LowLevelOutputDebugStringf(TEXT("RT Rebind %6.2f Commit Graphics Resource Tables %6.2f\n"), RTRebinds / 60.f, CommitGraphicsResourceTables / 60.f)
445   Если (IsValidRef(CustomPresent))
447     Вызывает CustomPresent->PostPresent()
451 Если (PresentEndLatencyCallback)
453   Вызывает PresentEndLatencyCallback()
456 Вызывает FThreadHeartBeat::Get().PresentFrame()
457 Если (FAILED(Result))
459   Операция — PresentFailCount++
460   Вызывает UE_LOGF(LogRHI, Error, "Present Fail Count %i", PresentFailCount)
461   Объявляет — DXGI_SWAP_CHAIN_DESC Desc;
462   Вызывает UE_LOGF(LogRHI, Error, "SyncInterval %i", SyncInterval)
463   Если (SwapChain.IsValid())
465     Если (!FAILED(SwapChain->GetDesc(&Desc)))
467       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferDesc.Width %i", Desc.BufferDesc.Width)
468       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferDesc.Height %i", Desc.BufferDesc.Height)
469       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferDesc.RefreshRate.Numerator %i", Desc.BufferDesc.RefreshRate.Numerator)
470       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferDesc.RefreshRate.Denominator %i", Desc.BufferDesc.RefreshRate.Denominator)
471       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferDesc.Format %i", Desc.BufferDesc.Format)
472       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferDesc.ScanlineOrdering %i", Desc.BufferDesc.ScanlineOrdering)
473       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferDesc.Scaling %i", Desc.BufferDesc.Scaling)
474       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.SampleDesc.Count %i", Desc.SampleDesc.Count)
475       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.SampleDesc.Quality %i", Desc.SampleDesc.Quality)
476       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferUsage %i", Desc.BufferUsage)
477       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.BufferCount %i", Desc.BufferCount)
478       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.OutputWindow %p", Desc.OutputWindow)
479       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.Windowed %ls", Desc.Windowed ? TEXT("true") : TEXT("false"))
480       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.SwapEffect %u", Desc.SwapEffect)
481       Вызывает UE_LOGF(LogRHI, Error, "SwapChainDesc.Flags %u", Desc.Flags)
484   Если (PresentFailCount > 10)
486     Вызывает VERIFYD3D11RESULT_EX(Result, D3DRHI->GetDevice())
488   Иначе
490     Записывает в ValidState значение (VIEWPORT_INVALID | VIEWPORT_FULLSCREEN_LOST)
493 Иначе
495   Записывает в PresentFailCount значение 0
498 Вызывает FThreadHeartBeat::Get().PresentFrame()
500 Вызывает D3DRHI->GetDeviceContext()->OMSetRenderTargets(0,0,0)
502 Объявляет — UINT PresentID;
503 Если ( (SwapChain.IsValid()) && (SUCCEEDED(SwapChain->GetLastPresentCount(&PresentID))) )
505   Записывает в GRHIPresentCounter значение PresentID + 1
507 Иначе
509   Операция — GRHIPresentCounter++
512 Возвращает bNeedNativePresent
```

<a id="sym-1604323"></a>

## FD3D11Viewport::PresentWithVsyncDWM

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 516 · function

```
void FD3D11Viewport::PresentWithVsyncDWM(IRHICommandContext & RHICmdContext)
```

AST · строки 516–645

```
518 Ветка препроцессора — #if D3D11_WITH_DWMAPI
519   Объявляет — LARGE_INTEGER Cycles;
520   Объявляет — DWM_TIMING_INFO TimingInfo;
523   Вызывает QueryPerformanceCounter(&Cycles)
524   Вызывает FMemory::Memzero(TimingInfo)
525   Записывает в TimingInfo.cbSize значение sizeof(DWM_TIMING_INFO)
527   Вызывает DwmGetCompositionTimingInfo(nullptr, &TimingInfo)
529   Объявляет — uint64 QpcAtFlip = Cycles.QuadPart;
530   Объявляет — uint64 CyclesSinceLastFlip = Cycles.QuadPart - LastFlipTime;
531   Объявляет — float CPUTime = FPlatformTime::ToMilliseconds(CyclesSinceLastFlip);
532   Объявляет — float GPUTime = FPlatformTime::ToMilliseconds(TimingInfo.qpcFrameComplete - LastCompleteTime);
533   Объявляет — float DisplayRefreshPeriod = FPlatformTime::ToMilliseconds(TimingInfo.qpcRefreshPeriod);
536   Объявляет — float RefreshPeriod = DisplayRefreshPeriod;
537   Если (RHIConsoleVariables::TargetRefreshRate > 0 && RefreshPeriod > 1.0f)
539     Цикл с условием — while(RefreshPeriod - (1000.0f / RHIConsoleVariables::TargetRefreshRate) < -1.0f)
541       Обновляет RefreshPeriod операцией *= с 2.0f
547   Объявляет — bool bValidGPUTime = (TimingInfo.cFrameComplete > LastFrameComplete);
548   Если (bValidGPUTime)
550     Обновляет GPUTime операцией /= с (float)(TimingInfo.cFrameComplete - LastFrameComplete)
554   Объявляет — float FrameTime = FMath::Max<float>(CPUTime, GPUTime);
555   Если (FrameTime >= RHIConsoleVariables::SyncRefreshThreshold * RefreshPeriod)
557     Операция — SyncCounter--
559   Иначе
559     Если (bValidGPUTime)
561       Операция — SyncCounter++
563   Записывает в SyncCounter значение FMath::Clamp<int32>(SyncCounter, 0, RHIConsoleVariables::MaxSyncCounter)
566   Объявляет — bool bSync = (SyncCounter >= RHIConsoleVariables::SyncThreshold);
567   Если (bSync)
570     Вызывает D3DRHI->GetDeviceContext()->Flush()
571     Вызывает DwmFlush()
576     Объявляет — float MinFrameTime = RefreshPeriod * RHIConsoleVariables::RefreshPercentageBeforePresent;
577     Объявляет — float TimeToSleep;
578     Тело цикла — do
580       Вызывает QueryPerformanceCounter(&Cycles)
581       Объявляет — float TimeSinceFlip = FPlatformTime::ToMilliseconds(Cycles.QuadPart - LastFlipTime);
582       Записывает в TimeToSleep значение (MinFrameTime - TimeSinceFlip)
583       Если (TimeToSleep > 0.0f)
585         Вызывает FPlatformProcess::Sleep(TimeToSleep * 0.001f)
578     Условие продолжения — (TimeToSleep > 0.0f)
592   Вызывает PresentChecked(RHICmdContext, /*SyncInterval=*/ 0)
596   Если (bSync)
598     Объявляет — LARGE_INTEGER LocalCycles;
599     Объявляет — float TimeToSleep;
600     Объявляет — bool bSaveCycles = false;
601     Тело цикла — do
603       Вызывает QueryPerformanceCounter(&LocalCycles)
604       Объявляет — float TimeSinceFlip = FPlatformTime::ToMilliseconds(LocalCycles.QuadPart - LastFlipTime);
605       Записывает в TimeToSleep значение (RefreshPeriod - TimeSinceFlip)
606       Если (TimeToSleep > 0.0f)
608         Записывает в bSaveCycles значение true
609         Вызывает FPlatformProcess::Sleep(TimeToSleep * 0.001f)
601     Условие продолжения — (TimeToSleep > 0.0f)
614     Если (bSaveCycles)
616       Записывает в Cycles значение LocalCycles
622   Если (!bSync && bSyncedLastFrame)
624     Записывает в SyncCounter значение 0
627   Если (bSync != bSyncedLastFrame || UE_LOG_ACTIVE(LogRHI,VeryVerbose))
629     Вызывает UE_LOGF(LogRHI,Verbose,"BlockForVsync[%d]: CPUTime:%.2fms GPUTime[%d]:%.2fms Blocked:%.2fms Pending/Complete:%lld/%lld", bSync, CPUTime, bValidGPUTime, GPUTime, FPlatformTime::ToMilliseconds(Cycles.QuadPart - QpcAtFlip), TimingInfo.cFramePending, TimingInfo.cFrameComplete)
640   Записывает в bSyncedLastFrame значение bSync
641   Записывает в LastFlipTime значение Cycles.QuadPart
642   Записывает в LastFrameComplete значение TimingInfo.cFrameComplete
643   Записывает в LastCompleteTime значение TimingInfo.qpcFrameComplete
```

<a id="sym-1604324"></a>

## FD3D11Viewport::Present

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 647 · function

```
bool FD3D11Viewport::Present(IRHICommandContext & RHICmdContext,bool bLockToVsync)
```

AST с фрагментами · строки 647–693

```
649 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D11Viewport::Present)
651 Объявляет — bool bNativelyPresented = true;
652 Ветка препроцессора — #if D3D11_WITH_DWMAPI
654   Если (ValidState != 0 && SwapChain.IsValid())
657     Объявляет — BOOL bSwapChainFullscreenState;
658     Объявляет — TRefCountPtr<IDXGIOutput> SwapChainOutput;
659     Вызывает VERIFYD3D11RESULT_EX(SwapChain->GetFullscreenState(&bSwapChainFullscreenState,SwapChainOutput.GetInitReference()), D3DRHI->GetDevice())
661     Если ( (!!bSwapChainFullscreenState) != bIsFullscreen )
663       Записывает в ValidState значение VIEWPORT_INVALID
666   Если (MaximumFrameLatency != RHIConsoleVariables::MaximumFrameLatency)
668     Записывает в MaximumFrameLatency значение RHIConsoleVariables::MaximumFrameLatency
669     Объявляет — TRefCountPtr<IDXGIDevice1> DXGIDevice;
670     Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDevice()->QueryInterface(IID_IDXGIDevice, (void**)DXGIDevice.GetInitReference()), D3DRHI->GetDevice())
671     Вызывает DXGIDevice->SetMaximumFrameLatency(MaximumFrameLatency)
674   Если (0 != (ValidState & VIEWPORT_INVALID))
676     Возвращает false
681   Объявляет — const bool bSyncWithDWM = bLockToVsync && !bIsFullscreen && RHIConsoleVariables::bSyncWithDWM && IsCompositionEnabled();
682   Если (bSyncWithDWM)
684     Вызывает PresentWithVsyncDWM(RHICmdContext)
686   Фрагмент с неоднозначным синтаксисом — else
690 Записывает в bNativelyPresented значение PresentChecked(RHICmdContext, bLockToVsync ? RHIGetSyncInterval() : 0)
692 Возвращает bNativelyPresented
```

<a id="sym-1604325"></a>

## FD3D11Viewport::GetNativeSwapChain

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 695 · function

```
void * FD3D11Viewport::GetNativeSwapChain() const
```

Возвращает результат GetSwapChain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает GetSwapChain()
```

<a id="sym-1604326"></a>

## FD3D11Viewport::GetNativeBackBufferTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 700 · function

```
void * FD3D11Viewport::GetNativeBackBufferTexture() const
```

AST · строки 700–703

```
702 Возвращает GetBackBuffer()->GetD3D11Texture2D()
```

<a id="sym-1604327"></a>

## FD3D11Viewport::GetNativeBackBufferRT

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 705 · function

```
void * FD3D11Viewport::GetNativeBackBufferRT() const
```

AST · строки 705–708

```
707 Возвращает GetBackBuffer()->GetRenderTargetView(0, 0)
```

<a id="sym-1604328"></a>

## FD3D11Viewport::WaitForFrameEventCompletion

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 710 · function

```
void FD3D11Viewport::WaitForFrameEventCompletion()
```

AST · строки 710–717

```
712 Если (FrameSyncEvent.IsValid() && !FrameSyncEvent->IsComplete())
714   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForFrameEventCompletion)
715   Вызывает FD3D11Sync::PollSyncsUntil(FrameSyncEvent)
```

<a id="sym-1604329"></a>

## FD3D11Viewport::IssueFrameEvent

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 719 · function

```
void FD3D11Viewport::IssueFrameEvent()
```

AST · строки 719–723

```
721 Записывает в FrameSyncEvent значение FGraphEvent::CreateGraphEvent()
722 Вызывает FD3D11Sync::EnqueueSync(FrameSyncEvent)
```

<a id="sym-1604330"></a>

## FD3D11DynamicRHI::RHICreateViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 728 · function

```
FViewportRHIRef FD3D11DynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 728–732

```
730 Вызывает check(IsInGameThread())
731 Возвращает new FD3D11Viewport(this, (HWND)WindowHandle, SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1604331"></a>

## FD3D11DynamicRHI::RHIResizeViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 734 · function

```
void FD3D11DynamicRHI::RHIResizeViewport(FRHIViewport * ViewportRHI,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 734–738

```
736 Вызывает check(IsInGameThread())
737 Вызывает ResourceCast(ViewportRHI)->Resize(SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1604332"></a>

## FD3D11DynamicRHI::RHITick

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 740 · function

```
void FD3D11DynamicRHI::RHITick(float DeltaTime)
```

AST · строки 740–749

```
742 Вызывает check(IsInGameThread())
745 Цикл — for(int32 ViewportIndex = 0; ViewportIndex < Viewports.Num(); ViewportIndex++)
747   Вызывает Viewports[ViewportIndex]->ConditionalResetSwapChain(false)
```

<a id="sym-1604333"></a>

## FD3D11DynamicRHI::RHIEndDrawingViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 755 · function

```
void FD3D11DynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * ViewportRHI,const FRHIPresentArgs & PresentArgs)
```

AST · строки 755–833

```
761 Вызывает RHICmdList.EnqueueLambda(TEXT("RHIEndDrawingViewport"), [this, ViewportRHI, PresentArgs](FRHICommandListImmediate&) { FD3D11Viewport* Viewport = ResourceCast(ViewportRHI); SCOPE_CYCLE_COUNTER(STAT_D3D11PresentTime); // Not all platforms have control on the Present Counter, correlate the information FrameCounter -> PresentCounter before Presenting the frame RHIFrameInfoSetPresentCounter(PresentArgs.FrameCounter, GRHIPresentCounter); // Clear references the device might have to resources. CurrentDepthTexture = nullptr; CurrentDepthStencilTarget = nullptr; CurrentDSVAccessType = FExclusiveDepthStencil::DepthWrite_StencilWrite; CurrentRenderTargets[0] = nullptr; for (uint32 RenderTargetIndex = 1; RenderTargetIndex < D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT; ++RenderTargetIndex) { CurrentRenderTargets[RenderTargetIndex] = nullptr; } ClearAllShaderResources(); CommitRenderTargetsAndUAVs(); StateCache.SetVertexShader(nullptr); uint16 NullStreamStrides[MaxVertexElementCount] = {0}; StateCache.SetStreamStrides(NullStreamStrides); for (uint32 StreamIndex = 0; StreamIndex < MaxVertexElementCount; ++StreamIndex) { StateCache.SetStreamSource(nullptr, StreamIndex, 0, 0); } StateCache.SetIndexBuffer(nullptr, DXGI_FORMAT_R16_UINT, 0); CurrentResourceBoundAsIB = nullptr; FMemory::Memzero(CurrentResourcesBoundAsVBs, sizeof(CurrentResourcesBoundAsVBs)); MaxBoundVertexBufferIndex = INDEX_NONE; StateCache.SetPixelShader(nullptr); StateCache.SetGeometryShader(nullptr); // Compute Shader is set to nullptr after each Dispatch call, so no need to clear it here bool bNativelyPresented = true; if (PresentArgs.bPresent) { bNativelyPresented = Viewport->Present(*this, PresentArgs.bLockToVsync); } if (bNativelyPresented) { static const auto CFinishFrameVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FinishCurrentFrame")); int32 FinishCurrentFrame = CFinishFrameVar->GetValueOnRenderThread(); if (FinishCurrentFrame == 0) { // Wait for the GPU to finish rendering the previous frame before finishing this frame. Viewport->WaitForFrameEventCompletion(); Viewport->IssueFrameEvent(); } else if (FinishCurrentFrame > 0) { // Finish current frame immediately to reduce latency Viewport->IssueFrameEvent(); Viewport->WaitForFrameEventCompletion(); } else if (FinishCurrentFrame < 0) { //No frame wait } } })
```

<a id="sym-1604334"></a>

## FD3D11DynamicRHI::RHIEndDrawingViewport::__anon7510dd390102

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 762 · function

```
FD3D11DynamicRHI::RHIEndDrawingViewport::__anon7510dd390102(FRHICommandListImmediate&)
```

Лямбда AST · строки 762–832

```
761 Захват лямбды — [this, ViewportRHI, PresentArgs]
763 Объявляет — FD3D11Viewport* Viewport = ResourceCast(ViewportRHI);
765 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11PresentTime)
768 Вызывает RHIFrameInfoSetPresentCounter(PresentArgs.FrameCounter, GRHIPresentCounter)
771 Записывает в CurrentDepthTexture значение nullptr
772 Записывает в CurrentDepthStencilTarget значение nullptr
773 Записывает в CurrentDSVAccessType значение FExclusiveDepthStencil::DepthWrite_StencilWrite
774 Записывает в CurrentRenderTargets[0] значение nullptr
776 Цикл — for (uint32 RenderTargetIndex = 1; RenderTargetIndex < D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT; ++RenderTargetIndex)
778   Записывает в CurrentRenderTargets[RenderTargetIndex] значение nullptr
781 Вызывает ClearAllShaderResources()
783 Вызывает CommitRenderTargetsAndUAVs()
785 Вызывает StateCache.SetVertexShader(nullptr)
787 Объявляет — uint16 NullStreamStrides[MaxVertexElementCount] = {0};
788 Вызывает StateCache.SetStreamStrides(NullStreamStrides)
789 Цикл — for (uint32 StreamIndex = 0; StreamIndex < MaxVertexElementCount; ++StreamIndex)
791   Вызывает StateCache.SetStreamSource(nullptr, StreamIndex, 0, 0)
794 Вызывает StateCache.SetIndexBuffer(nullptr, DXGI_FORMAT_R16_UINT, 0)
796 Записывает в CurrentResourceBoundAsIB значение nullptr
797 Вызывает FMemory::Memzero(CurrentResourcesBoundAsVBs, sizeof(CurrentResourcesBoundAsVBs))
798 Записывает в MaxBoundVertexBufferIndex значение INDEX_NONE
800 Вызывает StateCache.SetPixelShader(nullptr)
801 Вызывает StateCache.SetGeometryShader(nullptr)
804 Объявляет — bool bNativelyPresented = true;
805 Если (PresentArgs.bPresent)
807   Записывает в bNativelyPresented значение Viewport->Present(*this, PresentArgs.bLockToVsync)
810 Если (bNativelyPresented)
812   Объявляет — static const auto CFinishFrameVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FinishCurrentFrame"));
813   Объявляет — int32 FinishCurrentFrame = CFinishFrameVar->GetValueOnRenderThread();
815   Если (FinishCurrentFrame == 0)
818     Вызывает Viewport->WaitForFrameEventCompletion()
819     Вызывает Viewport->IssueFrameEvent()
821   Иначе
821     Если (FinishCurrentFrame > 0)
824       Вызывает Viewport->IssueFrameEvent()
825       Вызывает Viewport->WaitForFrameEventCompletion()
827     Иначе
827       Если (FinishCurrentFrame < 0)
```

<a id="sym-1604335"></a>

## FD3D11DynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Viewport.cpp, строка 835 · function

```
FTextureRHIRef FD3D11DynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * ViewportRHI)
```

AST · строки 835–840

```
837 Объявляет — FD3D11Viewport* Viewport = ResourceCast(ViewportRHI);
839 Возвращает Viewport->GetBackBuffer()
```

<a id="sym-1604336"></a>

## FWinD3D11ConstantBuffer::InitRHI

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.cpp, строка 10 · function

```
void FWinD3D11ConstantBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 10–40

```
12 Объявляет — TRefCountPtr<ID3D11Buffer> CBuffer;
14 Объявляет — D3D11_BUFFER_DESC BufferDesc{};
17 Объявляет — constexpr uint32 MaxSize = GetMaxSize();
18 Вызывает check(MaxSize <= (D3D11_REQ_CONSTANT_BUFFER_ELEMENT_COUNT * 16) && (MaxSize % 16) == 0)
19 Записывает в BufferDesc.ByteWidth значение MaxSize
21 Записывает в BufferDesc.Usage значение D3D11_USAGE_DEFAULT
22 Записывает в BufferDesc.CPUAccessFlags значение 0
23 Записывает в BufferDesc.BindFlags значение D3D11_BIND_CONSTANT_BUFFER
24 Записывает в BufferDesc.MiscFlags значение 0
26 Записывает в CurrentSubBuffer значение 0
28 Цикл с условием — while (BufferDesc.ByteWidth >= MIN_GLOBAL_CONSTANT_BUFFER_BYTE_SIZE)
30   Объявляет — FSubBuffer& SubBuffer = SubBuffers.Emplace_GetRef(BufferDesc.ByteWidth);
32   Вызывает CA_SUPPRESS(6385)
33   Вызывает VERIFYD3D11RESULT_EX(D3DRHI->GetDevice()->CreateBuffer(&BufferDesc, nullptr, SubBuffer.Buffer.GetInitReference()), D3DRHI->GetDevice())
34   Вызывает D3D11BufferStats::UpdateUniformBufferStats(SubBuffer.Buffer, SubBuffer.Size, true)
36   Записывает в BufferDesc.ByteWidth значение Align(BufferDesc.ByteWidth / 2, 16)
39 Вызывает FD3D11ConstantBuffer::InitRHI(RHICmdList)
```

<a id="sym-1604337"></a>

## FWinD3D11ConstantBuffer::ReleaseRHI

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.cpp, строка 42 · function

```
void FWinD3D11ConstantBuffer::ReleaseRHI()
```

AST · строки 42–52

```
44 Вызывает FD3D11ConstantBuffer::ReleaseRHI()
46 Перебор — for (const FSubBuffer& SubBuffer : SubBuffers)
48   Вызывает D3D11BufferStats::UpdateUniformBufferStats(SubBuffer.Buffer, SubBuffer.Size, false)
51 Вызывает SubBuffers.Empty()
```

<a id="sym-1604338"></a>

## FWinD3D11ConstantBuffer::FindSubBufferForAllocationSize

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.cpp, строка 54 · function

```
uint32 FWinD3D11ConstantBuffer::FindSubBufferForAllocationSize(uint64 InSize) const
```

AST · строки 54–64

```
56 Цикл — for (uint32 Index = SubBuffers.Num() - 1; Index > 0; Index--)
58   Если (InSize <= SubBuffers[Index].Size)
60     Возвращает Index
63 Возвращает 0
```

<a id="sym-1604339"></a>

## FWinD3D11ConstantBuffer::CommitConstantsToDevice

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.cpp, строка 66 · function

```
bool FWinD3D11ConstantBuffer::CommitConstantsToDevice(bool bDiscardSharedConstants)
```

AST · строки 66–104

```
69 Если (CurrentUpdateSize == 0)
71   Возвращает false
74 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11GlobalConstantBufferUpdateTime)
76 Объявляет — uint32 TotalUpdateSize = 0;
78 Если ( bDiscardSharedConstants )
81   Записывает в TotalUpdateSize значение CurrentUpdateSize
83 Иначе
86   Записывает в TotalUpdateSize значение FMath::Max( CurrentUpdateSize, TotalUpdateSize )
92 Записывает в CurrentSubBuffer значение FindSubBufferForAllocationSize(TotalUpdateSize)
94 Вызывает check(IsAligned(ShadowData, 16))
96 Объявляет — const uint32 BufferSize = SubBuffers[CurrentSubBuffer].Size;
97 Объявляет — ID3D11Buffer* Buffer = SubBuffers[CurrentSubBuffer].Buffer.GetReference();
99 Вызывает D3DRHI->GetDeviceContext()->UpdateSubresource(Buffer, 0, nullptr, ShadowData, BufferSize, BufferSize)
101 Записывает в CurrentUpdateSize значение 0
103 Возвращает true
```

<a id="sym-1604340"></a>

## FD3D11DynamicRHI::InitConstantBuffers

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.cpp, строка 106 · function

```
void FD3D11DynamicRHI::InitConstantBuffers()
```

AST · строки 106–112

```
108 Записывает в VSConstantBuffer значение new FWinD3D11ConstantBuffer(this)
109 Записывает в PSConstantBuffer значение new FWinD3D11ConstantBuffer(this)
110 Записывает в GSConstantBuffer значение new FWinD3D11ConstantBuffer(this)
111 Записывает в CSConstantBuffer значение new FWinD3D11ConstantBuffer(this)
```

<a id="sym-1604341"></a>

## DEFINE_STAT

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.cpp, строка 114 · prototype

```
DEFINE_STAT(STAT_D3D11GlobalConstantBufferUpdateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1604342"></a>

## FWinD3D11ConstantBuffer::FWinD3D11ConstantBuffer

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.h, строка 15 · function

```
FWinD3D11ConstantBuffer::FWinD3D11ConstantBuffer(FD3D11DynamicRHI * InD3DRHI)
```

AST · строки 15–18

```
15 Инициализирует — : FD3D11ConstantBuffer(InD3DRHI)
17 Пустое тело функции.
```

<a id="sym-1604343"></a>

## FWinD3D11ConstantBuffer::InitRHI

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.h, строка 21 · prototype

```
void FWinD3D11ConstantBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604336)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1604344"></a>

## FWinD3D11ConstantBuffer::ReleaseRHI

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.h, строка 22 · prototype

```
void FWinD3D11ConstantBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604337)

<a id="sym-1604345"></a>

## FWinD3D11ConstantBuffer::GetConstantBuffer

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.h, строка 27 · function

```
ID3D11Buffer * FWinD3D11ConstantBuffer::GetConstantBuffer() const
```

AST · строки 27–30

```
29 Возвращает SubBuffers[CurrentSubBuffer].Buffer.GetReference()
```

<a id="sym-1604346"></a>

## FWinD3D11ConstantBuffer::FindSubBufferForAllocationSize

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.h, строка 32 · prototype

```
uint32 FWinD3D11ConstantBuffer::FindSubBufferForAllocationSize(uint64 InSize) const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604338)

<a id="sym-1604347"></a>

## FWinD3D11ConstantBuffer::CommitConstantsToDevice

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.h, строка 37 · prototype

```
bool FWinD3D11ConstantBuffer::CommitConstantsToDevice(bool bDiscardSharedConstants)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604339)

Комментарий исходника

```
Unlocks the constant buffer so the data can be transmitted to the device
```

<a id="sym-1604348"></a>

## FWinD3D11ConstantBuffer::FSubBuffer::FSubBuffer

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11ConstantBuffer.h, строка 42 · function

```
FWinD3D11ConstantBuffer::FSubBuffer::FSubBuffer(uint64 InSize)
```

AST · строки 42–42

```
42 Инициализирует — : Size(InSize)
42 Пустое тело функции.
```

<a id="sym-1604349"></a>

## D3D11RHI_ShouldAllowAsyncResourceCreation

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 35 · prototype

```
bool D3D11RHI_ShouldAllowAsyncResourceCreation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1604350"></a>

## D3D11_ShouldLogD3DDebugWarnings

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 57 · function

```
bool D3D11_ShouldLogD3DDebugWarnings()
```

AST · строки 57–60

```
59 Возвращает GD3D11DebugCvar.GetValueOnAnyThread() > 1
```

<a id="sym-1604351"></a>

## D3D11_ShouldBreakOnD3DDebugErrors

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 62 · function

```
bool D3D11_ShouldBreakOnD3DDebugErrors()
```

AST · строки 62–65

```
64 Возвращает GD3D11DebugCvar.GetValueOnAnyThread() > 0 && GD3D11DebugCvar.GetValueOnAnyThread() != 4
```

<a id="sym-1604352"></a>

## D3D11_ShouldBreakOnD3DDebugWarnings

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 67 · function

```
bool D3D11_ShouldBreakOnD3DDebugWarnings()
```

AST · строки 67–70

```
69 Возвращает GD3D11DebugCvar.GetValueOnAnyThread() > 3
```

<a id="sym-1604353"></a>

## FD3D11DumpLiveObjects

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 105 · function

```
void FD3D11DumpLiveObjects()
```

AST · строки 105–124

```
107 Если (GRHIGlobals.IsDebugLayerEnabled)
109   Объявляет — TRefCountPtr<ID3D11Debug> DebugDevice = nullptr;
110   Вызывает VERIFYD3D11RESULT_EX(GD3D11RHI->GetDevice()->QueryInterface(__uuidof(ID3D11Debug), (void**)DebugDevice.GetInitReference()), GD3D11RHI->GetDevice())
111   Если (DebugDevice)
113     Объявляет — HRESULT HR = DebugDevice->ReportLiveDeviceObjects(D3D11_RLDO_SUMMARY|D3D11_RLDO_DETAIL);
114     Если (HR != S_OK)
116       Вызывает UE_LOGF(LogD3D11RHI, Warning, "ReportLiveDeviceObjects failed with 0x%x", HR)
120 Иначе
122   Вызывает UE_LOGF(LogD3D11RHI, Warning, "Must run with -d3ddebug to report live objects")
```

<a id="sym-1604354"></a>

## CheckD3D11StoredMessages

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 133 · function

```
bool CheckD3D11StoredMessages()
```

AST · строки 133–208

```
135 Объявляет — bool bResult = false;
137 Объявляет — TRefCountPtr<ID3D11Debug> DebugDevice = nullptr;
138 Вызывает VERIFYD3D11RESULT_EX(GD3D11RHI->GetDevice()->QueryInterface(__uuidof(ID3D11Debug), (void**)DebugDevice.GetInitReference()), GD3D11RHI->GetDevice())
139 Если (DebugDevice)
141   Объявляет — TRefCountPtr<ID3D11InfoQueue> d3dInfoQueue;
142   Если (SUCCEEDED(GD3D11RHI->GetDevice()->QueryInterface(__uuidof(ID3D11InfoQueue), (void**)d3dInfoQueue.GetInitReference())))
144     Объявляет — D3D11_MESSAGE* d3dMessage = nullptr;
145     Объявляет — SIZE_T AllocateSize = 0;
147     Объявляет — static bool bBreakOnWarning = FParse::Param(FCommandLine::Get(), TEXT("d3dbreakonwarning"));
149     Объявляет — int StoredMessageCount = d3dInfoQueue->GetNumStoredMessagesAllowedByRetrievalFilter();
150     Цикл — for (int MessageIndex = 0; MessageIndex < StoredMessageCount; MessageIndex++)
152       Объявляет — SIZE_T MessageLength = 0;
153       Объявляет — HRESULT hr = d3dInfoQueue->GetMessage(MessageIndex, nullptr, &MessageLength);
156       Если (MessageLength > AllocateSize)
158         Если (d3dMessage)
160           Вызывает FMemory::Free(d3dMessage)
161           Записывает в d3dMessage значение nullptr
162           Записывает в AllocateSize значение 0
165         Записывает в d3dMessage значение (D3D11_MESSAGE*)FMemory::Malloc(MessageLength)
166         Записывает в AllocateSize значение MessageLength
169       Если (d3dMessage)
172         Записывает в hr значение d3dInfoQueue->GetMessage(MessageIndex, d3dMessage, &MessageLength)
174         Выбор ветви — switch (d3dMessage->Severity)
176           Ветка D3D11_MESSAGE_SEVERITY_CORRUPTION
177           Ветка D3D11_MESSAGE_SEVERITY_ERROR
179             Вызывает UE_LOGF(LogD3D11RHI, Error, "[D3DDebug] %ls", ANSI_TO_TCHAR(d3dMessage->pDescription))
180             Записывает в bResult значение true
181             Выходит из ближайшего цикла или switch — break;
183           Ветка D3D11_MESSAGE_SEVERITY_WARNING
185             Вызывает UE_LOGF(LogD3D11RHI, Warning, "[D3DDebug] %ls", ANSI_TO_TCHAR(d3dMessage->pDescription))
186             Если (bBreakOnWarning)
188               Записывает в bResult значение true
190             Выходит из ближайшего цикла или switch — break;
192           Ветка default
194             Вызывает UE_LOGF(LogD3D11RHI, Log, "[D3DDebug] %ls", ANSI_TO_TCHAR(d3dMessage->pDescription))
199     Вызывает d3dInfoQueue->ClearStoredMessages()
200     Если (AllocateSize > 0)
202       Вызывает FMemory::Free(d3dMessage)
207 Возвращает bResult
```

<a id="sym-1604355"></a>

## D3D11VectoredExceptionHandler

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 210 · function

```
LONG __stdcall D3D11VectoredExceptionHandler(EXCEPTION_POINTERS * InInfo)
```

AST · строки 210–231

```
213 Если (InInfo->ExceptionRecord->ExceptionCode == _FACDXGI)
215   Если (CheckD3D11StoredMessages())
217     Если (FPlatformMisc::IsDebuggerPresent())
221       Вызывает UE_DEBUG_BREAK()
226   Возвращает EXCEPTION_CONTINUE_EXECUTION
230 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1604356"></a>

## SafeCreateDXGIFactory

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 235 · function

```
void SafeCreateDXGIFactory(IDXGIFactory1 ** DXGIFactory1,bool bWithDebug)
```

AST · строки 235–241

```
237 Записывает в bIsQuadBufferStereoEnabled значение FParse::Param(FCommandLine::Get(), TEXT("quad_buffer_stereo"))
239 Объявляет — const uint32 Flags = bWithDebug ? DXGI_CREATE_FACTORY_DEBUG : 0;
240 Вызывает verify(SUCCEEDED(CreateDXGIFactory2(Flags, IID_PPV_ARGS(DXGIFactory1))))
```

<a id="sym-1604357"></a>

## GetMinAllowedD3DFeatureLevel

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 247 · function

```
D3D_FEATURE_LEVEL GetMinAllowedD3DFeatureLevel()
```

AST · строки 247–250

```
249 Возвращает D3D_FEATURE_LEVEL_11_0
```

<a id="sym-1604358"></a>

## GetMaxAllowedD3DFeatureLevel

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 256 · function

```
D3D_FEATURE_LEVEL GetMaxAllowedD3DFeatureLevel()
```

AST · строки 256–259

```
258 Возвращает D3D_FEATURE_LEVEL_11_1
```

<a id="sym-1604359"></a>

## IsDeviceUMA

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 261 · function

```
bool IsDeviceUMA(ID3D11Device * device)
```

AST · строки 261–275

```
263 Объявляет — ID3D11Device3* pDevice3 = nullptr;
264 Если (SUCCEEDED(device->QueryInterface(__uuidof(ID3D11Device3), (void**)&pDevice3)))
266   Объявляет — D3D11_FEATURE_DATA_D3D11_OPTIONS2 FeatureData = {};
267   Если (SUCCEEDED(pDevice3->CheckFeatureSupport(D3D11_FEATURE_D3D11_OPTIONS2, &FeatureData, sizeof(FeatureData))))
269     Вызывает pDevice3->Release()
270     Возвращает (bool)(FeatureData.UnifiedMemoryArchitecture)
272   Вызывает pDevice3->Release()
274 Возвращает false
```

<a id="sym-1604360"></a>

## SafeTestD3D11CreateDevice

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 281 · function

```
bool SafeTestD3D11CreateDevice(IDXGIAdapter * Adapter,const DXGI_ADAPTER_DESC & AdapterDesc,D3D_FEATURE_LEVEL MinFeatureLevel,D3D_FEATURE_LEVEL MaxFeatureLevel,FD3D11DeviceBasicInfo & OutInfo)
```

AST · строки 281–376

```
283 Объявляет — const uint64 Luid = BitCast<uint64>(AdapterDesc.AdapterLuid);
284 Объявляет — int32 CachedFeatureLevel;
285 Объявляет — ID3D11Device* D3DDevice = FWindowsD3D::FindCachedD3D11AdapterDevice(Luid, CachedFeatureLevel);
286 Если (D3DDevice)
288   Записывает в OutInfo.MaxFeatureLevel значение static_cast<D3D_FEATURE_LEVEL>(CachedFeatureLevel)
290 Иначе
292   Объявляет — uint32 DeviceFlags = D3D11_CREATE_DEVICE_SINGLETHREADED;
294   Если (GRHIGlobals.IsDebugLayerEnabled)
296     Обновляет DeviceFlags операцией |= с D3D11_CREATE_DEVICE_DEBUG
300   Обновляет DeviceFlags операцией |= с D3D11_CREATE_DEVICE_BGRA_SUPPORT
303   Объявляет — D3D_FEATURE_LEVEL RequestedFeatureLevels[] = { D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0, };
310   Объявляет — int32 FirstAllowedFeatureLevel = 0;
311   Объявляет — int32 NumAllowedFeatureLevels = UE_ARRAY_COUNT(RequestedFeatureLevels);
312   Объявляет — int32 LastAllowedFeatureLevel = NumAllowedFeatureLevels - 1;
314   Цикл с условием — while (FirstAllowedFeatureLevel < NumAllowedFeatureLevels)
316     Если (RequestedFeatureLevels[FirstAllowedFeatureLevel] == MaxFeatureLevel)
318       Выходит из ближайшего цикла или switch — break;
320     Операция — FirstAllowedFeatureLevel++
323   Цикл с условием — while (LastAllowedFeatureLevel > 0)
325     Если (RequestedFeatureLevels[LastAllowedFeatureLevel] >= MinFeatureLevel)
327       Выходит из ближайшего цикла или switch — break;
329     Операция — LastAllowedFeatureLevel--
332   Записывает в NumAllowedFeatureLevels значение LastAllowedFeatureLevel - FirstAllowedFeatureLevel + 1
333   Если (MaxFeatureLevel < MinFeatureLevel || NumAllowedFeatureLevels <= 0)
335     Возвращает false
341   Объявляет — D3D_FEATURE_LEVEL DeviceFeatureLevel = (D3D_FEATURE_LEVEL)0;
342   Объявляет — TRefCountPtr<ID3D11Device> DevicePtr;
343   Объявляет — HRESULT Result = D3D11CreateDevice( Adapter, D3D_DRIVER_TYPE_UNKNOWN, nullptr, DeviceFlags, &RequestedFeatureLevels[FirstAllowedFeatureLevel], NumAllowedFeatureLevels, D3D11_SDK_VERSION, DevicePtr.GetInitReference(), &DeviceFeatureLevel, nullptr);
355   Если (FAILED(Result))
358     Вызывает VERIFYD3D11RESULT_NOEXIT(Result)
361     Если (DXGI_ERROR_SDK_COMPONENT_MISSING == Result)
363       Вызывает UE_LOGF(LogD3D11RHI, Fatal, "-d3ddebug was used but optional Graphics Tools were not found. Install them through the Manage Optional Features in windows. See: https://docs.microsoft.com/en-us/windows/uwp/gaming/use-the-directx-runtime-and-visual-studio-graphics-diagnostic-features")
366     Возвращает false
369   Записывает в D3DDevice значение DevicePtr.GetReference()
370   Вызывает FWindowsD3D::CacheD3D11AdapterDevice(Luid, MoveTemp(DevicePtr), DeviceFeatureLevel)
371   Записывает в OutInfo.MaxFeatureLevel значение DeviceFeatureLevel
374 Записывает в OutInfo.bUMA значение IsDeviceUMA(D3DDevice)
375 Возвращает true
```

<a id="sym-1604361"></a>

## MakeColorSpaceFromDXGI

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 395 · function

```
UE::Color::FColorSpace MakeColorSpaceFromDXGI(const DXGI_OUTPUT_DESC1 & OutputDesc)
```

AST · строки 395–402

```
397 Возвращает UE::Color::FColorSpace( FVector2d(OutputDesc.RedPrimary[0], OutputDesc.RedPrimary[1]), FVector2d(OutputDesc.GreenPrimary[0], OutputDesc.GreenPrimary[1]), FVector2d(OutputDesc.BluePrimary[0], OutputDesc.BluePrimary[1]), FVector2d(OutputDesc.WhitePoint[0], OutputDesc.WhitePoint[1]))
```

<a id="sym-1604362"></a>

## FD3D11DynamicRHI::SetupDisplayHDRMetaData

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 404 · function

```
bool FD3D11DynamicRHI::SetupDisplayHDRMetaData()
```

AST · строки 404–511

```
406 Вызывает check(GetDevice())
408 Объявляет — TRefCountPtr<IDXGIAdapter> DXGIAdapter = Adapter.DXGIAdapter;
410 Если (DXGIFactory1.IsValid() && !DXGIFactory1->IsCurrent())
412   Если (!DXGIFactoryForDisplayList.IsValid() || !DXGIFactoryForDisplayList->IsCurrent())
414     Вызывает SafeCreateDXGIFactory(DXGIFactoryForDisplayList.GetInitReference(), GRHIGlobals.IsDebugLayerEnabled)
417   Если (DXGIFactoryForDisplayList.IsValid() && DXGIFactoryForDisplayList->IsCurrent())
419     Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
420     Объявляет — bool bMatchingAdapterFound = false;
421     Цикл — for (uint32 AdapterIndex = 0; DXGIFactoryForDisplayList->EnumAdapters(AdapterIndex, TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
423       Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
424       Если (!TempAdapter.IsValid() || FAILED(TempAdapter->GetDesc(&AdapterDesc)))
426         Переходит к следующей итерации — continue;
429       Если (AdapterDesc.AdapterLuid.LowPart != Adapter.DXGIAdapterDesc.AdapterLuid.LowPart)
431         Переходит к следующей итерации — continue;
434       Если (AdapterDesc.AdapterLuid.HighPart != Adapter.DXGIAdapterDesc.AdapterLuid.HighPart)
436         Переходит к следующей итерации — continue;
439       Записывает в bMatchingAdapterFound значение true
440       Выходит из ближайшего цикла или switch — break;
443     Если (bMatchingAdapterFound && ensure(TempAdapter.IsValid()))
445       Записывает в DXGIAdapter значение TempAdapter
450 Вызывает DisplayList.Empty()
453 Объявляет — bool bSupportsHDROutput = false;
455 Если (!DXGIAdapter)
457   Возвращает false
460 Цикл — for (uint32 DisplayIndex = 0; true; ++DisplayIndex)
462   Объявляет — TRefCountPtr<IDXGIOutput> DXGIOutput;
463   Если (S_OK != DXGIAdapter->EnumOutputs(DisplayIndex, DXGIOutput.GetInitReference()))
465     Выходит из ближайшего цикла или switch — break;
468   Объявляет — TRefCountPtr<IDXGIOutput6> Output6;
469   Если (SUCCEEDED(DXGIOutput->QueryInterface(IID_PPV_ARGS(Output6.GetInitReference()))))
471     Объявляет — DXGI_OUTPUT_DESC1 OutputDesc;
472     Вызывает VERIFYD3D11RESULT(Output6->GetDesc1(&OutputDesc))
475     Объявляет — const bool bDisplaySupportsHDROutput = (OutputDesc.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020);
476     Если (bDisplaySupportsHDROutput)
478       Вызывает UE_LOGF(LogD3D11RHI, Log, "HDR output is supported on adapter %i, display %u:", 0, DisplayIndex)
479       Вызывает UE_LOGF(LogD3D11RHI, Log, "\t\tMinLuminance = %f", OutputDesc.MinLuminance)
480       Вызывает UE_LOGF(LogD3D11RHI, Log, "\t\tMaxLuminance = %f", OutputDesc.MaxLuminance)
481       Вызывает UE_LOGF(LogD3D11RHI, Log, "\t\tMaxFullFrameLuminance = %f", OutputDesc.MaxFullFrameLuminance)
483       Записывает в bSupportsHDROutput значение true
486     Объявляет — FDisplayInformation& DisplayInformation = DisplayList.Emplace_GetRef();
487     Записывает в DisplayInformation.bHDRSupported значение bDisplaySupportsHDROutput
488     Объявляет — const RECT& DisplayCoords = OutputDesc.DesktopCoordinates;
489     Записывает в DisplayInformation.DesktopCoordinates значение FIntRect(DisplayCoords.left, DisplayCoords.top, DisplayCoords.right, DisplayCoords.bottom)
490     Записывает в DisplayInformation.MinimumLuminanceInNits значение OutputDesc.MinLuminance
491     Записывает в DisplayInformation.MaximumLuminanceInNits значение OutputDesc.MaxLuminance ? OutputDesc.MaxLuminance : (bDisplaySupportsHDROutput ? 1000.f : 100.f)
494     Записывает в DisplayInformation.MaximumFullFrameLuminanceInNits значение OutputDesc.MaxFullFrameLuminance ? OutputDesc.MaxFullFrameLuminance : (bDisplaySupportsHDROutput ? 600.f : 100.f)
497     Объявляет — const bool bIsGamutValid = OutputDesc.RedPrimary[0] && OutputDesc.RedPrimary[1] && OutputDesc.GreenPrimary[0] && OutputDesc.GreenPrimary[1] && OutputDesc.BluePrimary[0] && OutputDesc.BluePrimary[1] && OutputDesc.WhitePoint[0] && OutputDesc.WhitePoint[1];
501     Записывает в DisplayInformation.LimitingColorSpace значение bIsGamutValid ? MakeColorSpaceFromDXGI(OutputDesc) : (bDisplaySupportsHDROutput ? UE::Color::FColorSpace::GetP3D65() : UE::Color::FColorSpace::GetSRGB())
510 Возвращает bSupportsHDROutput
```

<a id="sym-1604363"></a>

## HDRSettingChangedSinkCallback

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 513 · prototype

```
void HDRSettingChangedSinkCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1604364"></a>

## FD3D11DynamicRHI::RHIHandleDisplayChange

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 514 · function

```
void FD3D11DynamicRHI::RHIHandleDisplayChange()
```

AST · строки 514–520

```
516 Вызывает RHIBlockUntilGPUIdle()
517 Записывает в GRHISupportsHDROutput значение SetupDisplayHDRMetaData()
519 Вызывает HDRSettingChangedSinkCallback()
```

<a id="sym-1604365"></a>

## IsDeviceOverclocked

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 522 · function

```
bool IsDeviceOverclocked()
```

AST · строки 522–597

```
524 Если (IsRHIDeviceNVIDIA())
526   Ветка препроцессора — #ifdef NVAPI_INTERFACE
527     Объявляет — NvAPI_Status Status;
528     Объявляет — NvU32 NumGPUs;
529     Объявляет — NvPhysicalGpuHandle GPUHandles[NVAPI_MAX_PHYSICAL_GPUS];
532     Записывает в Status значение NvAPI_EnumPhysicalGPUs(GPUHandles, &NumGPUs)
534     Если (Status != NVAPI_OK)
536       Возвращает false
539     Цикл — for (NvU32 GPU = 0; GPU < NumGPUs; ++GPU)
541       Объявляет — const NvPhysicalGpuHandle& GPUHandle = GPUHandles[GPU];
543       Объявляет — NV_GPU_PERF_PSTATES20_INFO PS20Info = {0};
544       Записывает в PS20Info.version значение NV_GPU_PERF_PSTATES20_INFO_VER
546       Записывает в Status значение NvAPI_GPU_GetPstates20(GPUHandle, &PS20Info)
549       Если (Status == NVAPI_INCOMPATIBLE_STRUCT_VERSION)
551         Записывает в PS20Info.version значение NV_GPU_PERF_PSTATES20_INFO_VER1
552         Записывает в Status значение NvAPI_GPU_GetPstates20(GPUHandle, &PS20Info)
556       Если (Status != NVAPI_OK)
558         Возвращает false
562       Если (PS20Info.bIsEditable == 0)
564         Переходит к следующей итерации — continue;
567       Объявляет — NvU32 PState, Clock, Voltage;
568       Цикл — for (PState = 0; PState < PS20Info.numPstates; PState++)
570         Если (PS20Info.pstates[PState].bIsEditable != 0)
573           Цикл — for (Clock = 0; Clock < PS20Info.numClocks; Clock++)
575             Если (PS20Info.pstates[PState].clocks[Clock].bIsEditable != 0 && PS20Info.pstates[PState].clocks[Clock].freqDelta_kHz.value != 0)
577               Возвращает true
582           Цикл — for (Voltage = 0; Voltage < PS20Info.numBaseVoltages; Voltage++)
584             Если (PS20Info.pstates[PState].baseVoltages[Voltage].bIsEditable != 0 && PS20Info.pstates[PState].baseVoltages[Voltage].voltDelta_uV.value != 0)
586               Возвращает true
596 Возвращает false
```

<a id="sym-1604366"></a>

## FD3D11DynamicRHIModule::IsSupported

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 599 · function

```
bool FD3D11DynamicRHIModule::IsSupported()
```

AST · строки 599–610

```
602 Если (!ChosenAdapter.IsValid())
604   Вызывает FindAdapter()
608 Возвращает ChosenAdapter.IsValid() && ChosenAdapter.MaxSupportedFeatureLevel >= D3D_FEATURE_LEVEL_11_0
```

<a id="sym-1604367"></a>

## FD3D11DynamicRHIModule::IsSupported

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 612 · function

```
bool FD3D11DynamicRHIModule::IsSupported(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

AST · строки 612–615

```
614 Возвращает RequestedFeatureLevel <= ERHIFeatureLevel::SM5 && IsSupported()
```

<a id="sym-1604368"></a>

## GetFeatureLevelString

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 617 · function

```
const TCHAR * GetFeatureLevelString(D3D_FEATURE_LEVEL FeatureLevel)
```

AST · строки 617–630

```
619 Выбор ветви — switch(FeatureLevel)
621   Ветка D3D_FEATURE_LEVEL_9_1
621     Возвращает TEXT("9_1")
622   Ветка D3D_FEATURE_LEVEL_9_2
622     Возвращает TEXT("9_2")
623   Ветка D3D_FEATURE_LEVEL_9_3
623     Возвращает TEXT("9_3")
624   Ветка D3D_FEATURE_LEVEL_10_0
624     Возвращает TEXT("10_0")
625   Ветка D3D_FEATURE_LEVEL_10_1
625     Возвращает TEXT("10_1")
626   Ветка D3D_FEATURE_LEVEL_11_0
626     Возвращает TEXT("11_0")
627   Ветка D3D_FEATURE_LEVEL_11_1
627     Возвращает TEXT("11_1")
629 Возвращает TEXT("X_X")
```

<a id="sym-1604369"></a>

## CountAdapterOutputs

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 632 · function

```
uint32 CountAdapterOutputs(TRefCountPtr<IDXGIAdapter> & Adapter)
```

AST · строки 632–647

```
634 Объявляет — uint32 OutputCount = 0;
635 Цикл — for(;;)
637   Объявляет — TRefCountPtr<IDXGIOutput> Output;
638   Объявляет — HRESULT hr = Adapter->EnumOutputs(OutputCount, Output.GetInitReference());
639   Если (FAILED(hr))
641     Выходит из ближайшего цикла или switch — break;
643   Операция — ++OutputCount
646 Возвращает OutputCount
```

<a id="sym-1604370"></a>

## LogDXGIAdapterDesc

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 649 · function

```
void LogDXGIAdapterDesc(const DXGI_ADAPTER_DESC & AdapterDesc)
```

AST · строки 649–660

```
651 Вызывает UE_LOGF(LogD3D11RHI, Log, "    Description : %ls", AdapterDesc.Description)
652 Вызывает UE_LOGF(LogD3D11RHI, Log, "    VendorId    : %04x", AdapterDesc.VendorId)
653 Вызывает UE_LOGF(LogD3D11RHI, Log, "    DeviceId    : %04x", AdapterDesc.DeviceId)
654 Вызывает UE_LOGF(LogD3D11RHI, Log, "    SubSysId    : %04x", AdapterDesc.SubSysId)
655 Вызывает UE_LOGF(LogD3D11RHI, Log, "    Revision    : %04x", AdapterDesc.Revision)
656 Вызывает UE_LOGF(LogD3D11RHI, Log, "    DedicatedVideoMemory : %zu bytes", AdapterDesc.DedicatedVideoMemory)
657 Вызывает UE_LOGF(LogD3D11RHI, Log, "    DedicatedSystemMemory : %zu bytes", AdapterDesc.DedicatedSystemMemory)
658 Вызывает UE_LOGF(LogD3D11RHI, Log, "    SharedSystemMemory : %zu bytes", AdapterDesc.SharedSystemMemory)
659 Вызывает UE_LOGF(LogD3D11RHI, Log, "    AdapterLuid : %lu %lu", AdapterDesc.AdapterLuid.HighPart, AdapterDesc.AdapterLuid.LowPart)
```

<a id="sym-1604371"></a>

## FD3D11DynamicRHIModule::FindAdapter

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 662 · function

```
void FD3D11DynamicRHIModule::FindAdapter()
```

AST · строки 662–783

```
665 Вызывает check(!ChosenAdapter.IsValid())
668 Объявляет — TRefCountPtr<IDXGIFactory1> DXGIFactory1;
669 Вызывает SafeCreateDXGIFactory(DXGIFactory1.GetInitReference(), GRHIGlobals.IsDebugLayerEnabled)
670 Если (!DXGIFactory1)
672   Завершает вызов без значения
675 Объявляет — TRefCountPtr<IDXGIFactory6> DXGIFactory6;
676 Вызывает DXGIFactory1->QueryInterface(IID_PPV_ARGS(DXGIFactory6.GetInitReference()))
679 Объявляет — const uint64 HmdGraphicsAdapterLuid = IHeadMountedDisplayModule::IsAvailable() ? IHeadMountedDisplayModule::Get().GetGraphicsAdapterLuid() : 0;
680 Объявляет — const uint64 AdapterLuid = FWindowsD3D::ChooseD3D11Adapter(HmdGraphicsAdapterLuid);
682 Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
683 Объявляет — D3D_FEATURE_LEVEL MinAllowedFeatureLevel = GetMinAllowedD3DFeatureLevel();
684 Объявляет — D3D_FEATURE_LEVEL MaxAllowedFeatureLevel = GetMaxAllowedD3DFeatureLevel();
686 Вызывает UE_LOGF(LogD3D11RHI, Log, "D3D11 min allowed feature level: %ls", GetFeatureLevelString(MinAllowedFeatureLevel))
687 Вызывает UE_LOGF(LogD3D11RHI, Log, "D3D11 max allowed feature level: %ls", GetFeatureLevelString(MaxAllowedFeatureLevel))
689 Вызывает UE_LOGF(LogD3D11RHI, Log, "D3D11 adapters:")
691 Объявляет — int GpuPreferenceInt = DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE;
692 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-gpupreference="), GpuPreferenceInt)
693 Объявляет — DXGI_GPU_PREFERENCE GpuPreference;
694 Выбор ветви — switch(GpuPreferenceInt)
696   Ветка 1
696     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_MINIMUM_POWER
696     Выходит из ближайшего цикла или switch — break;
697   Ветка 2
697     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE
697     Выходит из ближайшего цикла или switch — break;
698   Ветка default
698     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_UNSPECIFIED
698     Выходит из ближайшего цикла или switch — break;
701 Объявляет — auto LocalEnumAdapters = [&DXGIFactory6, &DXGIFactory1, GpuPreference](UINT AdapterIndex, IDXGIAdapter** Adapter) -> HRESULT { if(!DXGIFactory6 || GpuPreference == DXGI_GPU_PREFERENCE_UNSPECIFIED) { return DXGIFactory1->EnumAdapters(AdapterIndex, Adapter); } else { return DXGIFactory6->EnumAdapterByGpuPreference(AdapterIndex, GpuPreference, __uuidof(IDXGIAdapter), (void**)Adapter); } };
714 Цикл — for(uint32 AdapterIndex = 0; LocalEnumAdapters(AdapterIndex,TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
717   Если (TempAdapter)
719     Вызывает UE_LOGF(LogD3D11RHI, Log, "Testing D3D11 Adapter %u:", AdapterIndex)
720     Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
721     Если (HRESULT DescResult = TempAdapter->GetDesc(&AdapterDesc); SUCCEEDED(DescResult))
723       Вызывает LogDXGIAdapterDesc(AdapterDesc)
725       Объявляет — FD3D11DeviceBasicInfo DeviceInfo;
726       Если (SafeTestD3D11CreateDevice(TempAdapter, AdapterDesc, MinAllowedFeatureLevel, MaxAllowedFeatureLevel, DeviceInfo))
730         Объявляет — uint32 OutputCount = CountAdapterOutputs(TempAdapter);
732         Вызывает UE_LOGF(LogD3D11RHI, Log, "  %2u. '%ls' (Feature Level %ls)", AdapterIndex, AdapterDesc.Description, GetFeatureLevelString(DeviceInfo.MaxFeatureLevel) )
738         Вызывает UE_LOGF(LogD3D11RHI, Log, "      %u/%u/%u MB DedicatedVideo/DedicatedSystem/SharedSystem, Outputs:%d, VendorId:0x%x UMA:%ls", (uint32)(AdapterDesc.DedicatedVideoMemory / (1024*1024)), (uint32)(AdapterDesc.DedicatedSystemMemory / (1024*1024)), (uint32)(AdapterDesc.SharedSystemMemory / (1024*1024)), OutputCount, AdapterDesc.VendorId, DeviceInfo.bUMA ? TEXT("true") : TEXT("false") )
748         Объявляет — const bool bIsWARP = RHIConvertToGpuVendorId(AdapterDesc.VendorId) == EGpuVendorId::Microsoft;
750         Если (!FMemory::Memcmp(&AdapterLuid, &AdapterDesc.AdapterLuid, sizeof(LUID)))
752           Записывает в ChosenAdapter значение FD3D11Adapter(TempAdapter, bIsWARP, DeviceInfo)
757     Иначе
759       Вызывает UE_LOGF(LogD3D11RHI, Warning, "Failed to get description for adapter %u.", AdapterIndex)
764 Если (ChosenAdapter.IsValid())
766   Вызывает UE_LOGF(LogD3D11RHI, Log, "Chosen D3D11 Adapter:")
767   Вызывает LogDXGIAdapterDesc(ChosenAdapter.DXGIAdapterDesc)
769 Иначе
771   Вызывает UE_LOGF(LogD3D11RHI, Error, "Failed to choose a D3D11 Adapter.")
774 Записывает в GRHIAdapterName значение ChosenAdapter.DXGIAdapterDesc.Description
775 Записывает в GRHIVendorId значение ChosenAdapter.DXGIAdapterDesc.VendorId
776 Записывает в GRHIDeviceId значение ChosenAdapter.DXGIAdapterDesc.DeviceId
777 Записывает в GRHIDeviceRevision значение ChosenAdapter.DXGIAdapterDesc.Revision
778 Записывает в GRHIGlobals.GpuInfo.DedicatedVideoMemory значение ChosenAdapter.DXGIAdapterDesc.DedicatedVideoMemory
779 Записывает в GRHIDeviceIsIntegrated значение ChosenAdapter.bUMA
780 Записывает в GRHIDeviceIsUMASeparateVA значение ChosenAdapter.bUMA
782 Вызывает UE_LOGF(LogD3D11RHI, Log, "Integrated GPU (iGPU): %ls", GRHIDeviceIsIntegrated ? TEXT("true") : TEXT("false"))
```

<a id="sym-1604372"></a>

## FD3D11DynamicRHIModule::FindAdapter::__anon57883d8e0102

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 702 · function

```
HRESULT FD3D11DynamicRHIModule::FindAdapter::__anon57883d8e0102(UINT AdapterIndex, IDXGIAdapter** Adapter)
```

Лямбда AST · строки 702–711

```
701 Захват лямбды — [&DXGIFactory6, &DXGIFactory1, GpuPreference]
703 Если (!DXGIFactory6 || GpuPreference == DXGI_GPU_PREFERENCE_UNSPECIFIED)
705   Возвращает DXGIFactory1->EnumAdapters(AdapterIndex, Adapter)
707 Иначе
709   Возвращает DXGIFactory6->EnumAdapterByGpuPreference(AdapterIndex, GpuPreference, __uuidof(IDXGIAdapter), (void**)Adapter)
```

<a id="sym-1604373"></a>

## FD3D11DynamicRHIModule::CreateRHI

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 785 · function

```
FDynamicRHI * FD3D11DynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

AST · строки 785–828

```
787 Объявляет — IDXGIFactory1* DXGIFactory1;
788 Вызывает VERIFYD3D11RESULT(ChosenAdapter.DXGIAdapter->GetParent(__uuidof(DXGIFactory1), reinterpret_cast<void**>(&DXGIFactory1)))
790 Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_PCD3D_ES3_1
791 Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_PCD3D_SM5
793 Объявляет — ERHIFeatureLevel::Type PreviewFeatureLevel;
794 Если (RHIGetPreviewFeatureLevel(PreviewFeatureLevel))
797   Записывает в GMaxRHIFeatureLevel значение PreviewFeatureLevel
799 Иначе
801   Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::SM5
802   Если (RequestedFeatureLevel < ERHIFeatureLevel::SM6)
804     Записывает в GMaxRHIFeatureLevel значение RequestedFeatureLevel
808 Если (!ensure(GMaxRHIFeatureLevel < ERHIFeatureLevel::SM6))
810   Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::SM5
812 Записывает в GMaxRHIShaderPlatform значение GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]
813 Вызывает check(GMaxRHIShaderPlatform != SP_NumPlatforms)
815 Записывает в GD3D11RHI значение new FD3D11DynamicRHI(DXGIFactory1, ChosenAdapter.MaxSupportedFeatureLevel,ChosenAdapter)
816 Объявляет — FDynamicRHI* FinalRHI = GD3D11RHI;
818 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
819   Если (FParse::Param(FCommandLine::Get(), TEXT("RHIValidation")))
821     Записывает в FinalRHI значение new FValidationRHI(FinalRHI)
825 Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.IntegratedGPU"), ChosenAdapter.bUMA ? TEXT("true") : TEXT("false"))
827 Возвращает FinalRHI
```

<a id="sym-1604374"></a>

## FD3D11DynamicRHI::Init

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 830 · function

```
void FD3D11DynamicRHI::Init()
```

Передаёт управление InitD3DDevice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 830–833

```
832 Вызывает InitD3DDevice()
```

<a id="sym-1604375"></a>

## FD3D11DynamicRHI::IsQuadBufferStereoEnabled

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 835 · function

```
bool FD3D11DynamicRHI::IsQuadBufferStereoEnabled()
```

AST · строки 835–838

```
837 Возвращает bIsQuadBufferStereoEnabled
```

<a id="sym-1604376"></a>

## FD3D11DynamicRHI::DisableQuadBufferStereo

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 840 · function

```
void FD3D11DynamicRHI::DisableQuadBufferStereo()
```

Выполняет присваивание bIsQuadBufferStereoEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 840–843

```
842 Записывает в bIsQuadBufferStereoEnabled значение false
```

<a id="sym-1604377"></a>

## FD3D11DynamicRHI::FlushPendingLogs

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 845 · function

```
void FD3D11DynamicRHI::FlushPendingLogs()
```

AST · строки 845–881

```
847 Ветка препроцессора — #if !(UE_BUILD_SHIPPING && WITH_EDITOR)
849   Если (GRHIGlobals.IsDebugLayerEnabled)
851     Объявляет — TRefCountPtr<ID3D11InfoQueue> InfoQueue = nullptr;
852     Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->QueryInterface(IID_ID3D11InfoQueue, (void**)InfoQueue.GetInitReference()), Direct3DDevice)
853     Если (InfoQueue)
855       Объявляет — FString FullMessage;
856       Объявляет — uint64 NumMessages = InfoQueue->GetNumStoredMessagesAllowedByRetrievalFilter();
857       Цикл — for (uint64 Index = 0; Index < NumMessages; ++Index)
859         Объявляет — SIZE_T Length = 0;
860         Если (SUCCEEDED(InfoQueue->GetMessage(Index, nullptr, &Length)))
862           Объявляет — TArray<uint8> Bytes;
863           Вызывает Bytes.AddUninitialized((int32)Length)
864           Объявляет — D3D11_MESSAGE* Message = (D3D11_MESSAGE*)Bytes.GetData();
865           Если (SUCCEEDED(InfoQueue->GetMessage(Index, Message, &Length)))
867             Обновляет FullMessage операцией += с TEXT("\n\t")
868             Обновляет FullMessage операцией += с Message->pDescription
873       Если (FullMessage.Len() > 0)
875         Вызывает UE_LOGF(LogD3D11RHI, Warning, "d3debug warnings/errors found:%ls", *FullMessage)
877       Вызывает InfoQueue->ClearStoredMessages()
```

<a id="sym-1604378"></a>

## FD3D11DynamicRHI::StartIntelExtensions

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 884 · function

```
void FD3D11DynamicRHI::StartIntelExtensions()
```

AST · строки 884–986

```
886 Если (!UE::RHICore::AllowVendorDevice())
888   Завершает вызов без значения
891 Объявляет — const INTCExtensionVersion AtomicsRequiredVersion = { 3, 4, 1 };
892 Объявляет — const INTCExtensionVersion UAVOverlapRequiredVersion = { 1, 1, 0 };
894 Объявляет — INTCExtensionVersion* SupportedExtensionsVersions = nullptr;
895 Объявляет — uint32_t SupportedExtensionsVersionCount = 0;
896 Объявляет — INTCExtensionInfo INTCExtensionInfo = {};
898 Если (FAILED(INTC_LoadExtensionsLibrary(false)))
900   Вызывает UE_LOGF(LogD3D11RHI, Log, "Failed to load Intel Extensions Library")
903 Если (SUCCEEDED(INTC_D3D11_GetSupportedVersions(Direct3DDevice, nullptr, &SupportedExtensionsVersionCount)))
905   Записывает в SupportedExtensionsVersions значение new INTCExtensionVersion[SupportedExtensionsVersionCount]{}
909 Объявляет — uint32_t DummyCount = SupportedExtensionsVersionCount;
910 Если (SUCCEEDED(INTC_D3D11_GetSupportedVersions(Direct3DDevice, SupportedExtensionsVersions, &DummyCount)) && SupportedExtensionsVersions != nullptr)
912   Вызывает check(SupportedExtensionsVersionCount == DummyCount)
913   Цикл — for (uint32_t i = 0; i < SupportedExtensionsVersionCount; i++)
915     Если ((SupportedExtensionsVersions[i].HWFeatureLevel >= AtomicsRequiredVersion.HWFeatureLevel) && (SupportedExtensionsVersions[i].APIVersion >= AtomicsRequiredVersion.APIVersion) && (SupportedExtensionsVersions[i].Revision >= AtomicsRequiredVersion.Revision) && !GRHISupportsAtomicUInt64)
920       Вызывает UE_LOGF(LogD3D11RHI, Log, "Intel Extensions loaded requested version Atomics Version: %u.%u.%u", SupportedExtensionsVersions[i].HWFeatureLevel, SupportedExtensionsVersions[i].APIVersion, SupportedExtensionsVersions[i].Revision)
925       Записывает в INTCExtensionInfo.RequestedExtensionVersion значение SupportedExtensionsVersions[i]
926       Записывает в GRHISupportsAtomicUInt64 значение true
929     Если ((SupportedExtensionsVersions[i].HWFeatureLevel >= UAVOverlapRequiredVersion.HWFeatureLevel) && (SupportedExtensionsVersions[i].APIVersion >= UAVOverlapRequiredVersion.APIVersion) && (SupportedExtensionsVersions[i].Revision >= UAVOverlapRequiredVersion.Revision) && !bIntelSupportsUAVOverlap)
934       Вызывает UE_LOGF(LogD3D11RHI, Log, "Intel Extensions loaded requested version for UAVOverlap: %u.%u.%u", SupportedExtensionsVersions[i].HWFeatureLevel, SupportedExtensionsVersions[i].APIVersion, SupportedExtensionsVersions[i].Revision)
939       Если (SupportedExtensionsVersions[i].HWFeatureLevel >= INTCExtensionInfo.RequestedExtensionVersion.HWFeatureLevel && SupportedExtensionsVersions[i].APIVersion >= INTCExtensionInfo.RequestedExtensionVersion.APIVersion && SupportedExtensionsVersions[i].Revision >= INTCExtensionInfo.RequestedExtensionVersion.Revision)
943         Записывает в INTCExtensionInfo.RequestedExtensionVersion значение SupportedExtensionsVersions[i]
945       Записывает в bIntelSupportsUAVOverlap значение true
948     Если (GRHISupportsAtomicUInt64 && bIntelSupportsUAVOverlap)
950       Выходит из ближайшего цикла или switch — break;
955 Вызывает check(IntelExtensionContext == nullptr)
956 Объявляет — INTCExtensionAppInfo AppInfo = {};
957 Записывает в AppInfo.pEngineName значение TEXT("Unreal Engine")
958 Записывает в AppInfo.EngineVersion значение 5
960 Объявляет — HRESULT hr = INTC_D3D11_CreateDeviceExtensionContext(Direct3DDevice, &IntelExtensionContext, &INTCExtensionInfo, &AppInfo);
961 Объявляет — bool bEnabled = false;
962 Если (SUCCEEDED(hr))
964   Записывает в bEnabled значение true
965   Вызывает UE_LOGF(LogD3D11RHI, Log, "Intel Extensions Framework enabled")
967 Иначе
967   Если (hr == E_OUTOFMEMORY)
969     Вызывает UE_LOGF(LogD3D11RHI, Log, "Intel Extensions Framework not supported by driver")
971   Иначе
971     Если (hr == E_INVALIDARG)
973       Вызывает UE_LOGF(LogD3D11RHI, Log, "Intel Extensions Framework passed invalid creation arguments")
976 Если (!bEnabled)
978   Записывает в GRHISupportsAtomicUInt64 значение false
979   Вызывает StopIntelExtensions()
982 Если (SupportedExtensionsVersions != nullptr)
984   Операция — delete[] SupportedExtensionsVersions
```

<a id="sym-1604379"></a>

## FD3D11DynamicRHI::StopIntelExtensions

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 988 · function

```
void FD3D11DynamicRHI::StopIntelExtensions()
```

AST · строки 988–1005

```
990 Если (IntelExtensionContext && UE::RHICore::AllowVendorDevice())
992   Объявляет — HRESULT hr = INTC_DestroyDeviceExtensionContext(&IntelExtensionContext);
994   Если (hr == S_OK)
996     Вызывает UE_LOGF(LogD3D11RHI, Log, "Intel Extensions Framework unloaded")
998   Иначе
998     Если (hr == E_INVALIDARG)
1000       Вызывает UE_LOGF(LogD3D11RHI, Log, "Intel Extensions Framework error when unloading")
1003   Записывает в IntelExtensionContext значение nullptr
```

<a id="sym-1604380"></a>

## FD3D11DynamicRHI::InitializeDeviceAgnosticVendorAPI

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 1008 · function

```
void FD3D11DynamicRHI::InitializeDeviceAgnosticVendorAPI()
```

AST · строки 1008–1105

```
1013 Если (!UE::RHICore::AllowVendorDevice())
1015   Завершает вызов без значения
1018 Ветка препроцессора — #ifdef AMD_AGS_API
1019   Если (IsRHIDeviceAMD())
1021     Вызывает check(AmdAgsContext == nullptr)
1024     Если (agsInitialize(AGS_MAKE_VERSION(AMD_AGS_VERSION_MAJOR, AMD_AGS_VERSION_MINOR, AMD_AGS_VERSION_PATCH), nullptr, &AmdAgsContext, &AmdInfo.AmdGpuInfo) == AGS_SUCCESS)
1026       Записывает в AmdInfo.AmdAgsContext значение AmdAgsContext
1027       Цикл — for (int32 DeviceIndex = 0; DeviceIndex < AmdInfo.AmdGpuInfo.numDevices; DeviceIndex++)
1029         Объявляет — const AGSDeviceInfo& DeviceInfo = AmdInfo.AmdGpuInfo.devices[DeviceIndex];
1030         Если (Adapter.DXGIAdapterDesc.VendorId == DeviceInfo.vendorId && Adapter.DXGIAdapterDesc.DeviceId == DeviceInfo.deviceId)
1032           Объявляет — const uint32 AsicFamily = DeviceInfo.asicFamily;
1033           Вызывает UE_LOGF(LogD3D11RHI, Log, "AMD asicFamily=%u", AsicFamily)
1034           Записывает в GRHIDeviceIsAMDPreGCNArchitecture значение DeviceInfo.asicFamily == AGSDeviceInfo::AsicFamily_PreGCN
1035           Записывает в GRHIGlobals.GpuInfo.AdapterGeneration значение AsicFamily
1039       Если (GRHIDeviceIsAMDPreGCNArchitecture)
1041         Вызывает UE_LOGF(LogD3D11RHI, Log, "AMD Pre GCN architecture detected, some driver workarounds will be in place")
1044     Иначе
1046       Вызывает UE_LOGF(LogD3D11RHI, Warning, "Failed to initialize AMD AGS API")
1048       Вызывает FMemory::Memzero(&AmdInfo, sizeof(AmdInfo))
1051       Записывает в AmdAgsContext значение nullptr
1054   Иначе
1056     Вызывает FMemory::Memzero(&AmdInfo, sizeof(AmdInfo))
1060 Ветка препроцессора — #ifdef NVAPI_INTERFACE
1061   Если (IsRHIDeviceNVIDIA())
1063     Если (NvAPI_Initialize() == NVAPI_OK)
1065       Записывает в bNvAPIInitialized значение true
1067       Объявляет — NvPhysicalGpuHandle GPUHandles[NVAPI_MAX_PHYSICAL_GPUS];
1068       Объявляет — NvU32 NumGPUs = 0;
1069       Если (NvAPI_EnumPhysicalGPUs(GPUHandles, &NumGPUs) == NVAPI_OK)
1071         Цикл — for (NvU32 GPU = 0; GPU < NumGPUs; ++GPU)
1073           Объявляет — const NvPhysicalGpuHandle& GPUHandle = GPUHandles[GPU];
1075           Объявляет — NvU32 Unused = 0, SubsystemId = 0, RevisionId = 0, ExtDeviceId = 0;
1076           Если (NvAPI_GPU_GetPCIIdentifiers(GPUHandle, &Unused, &SubsystemId, &RevisionId, &ExtDeviceId) != NVAPI_OK)
1078             Переходит к следующей итерации — continue;
1081           Если (ExtDeviceId != Adapter.DXGIAdapterDesc.DeviceId || SubsystemId != Adapter.DXGIAdapterDesc.SubSysId || RevisionId != Adapter.DXGIAdapterDesc.Revision)
1083             Переходит к следующей итерации — continue;
1086           Объявляет — NV_GPU_ARCH_INFO ArchInfo;
1087           Записывает в ArchInfo.version значение NV_GPU_ARCH_INFO_VER_2
1088           Если (NvAPI_GPU_GetArchInfo(GPUHandle, &ArchInfo) != NVAPI_OK)
1090             Переходит к следующей итерации — continue;
1093           Объявляет — const uint32 Architecture = ArchInfo.architecture;
1094           Вызывает UE_LOGF(LogD3D11RHI, Log, "NVIDIA Architecture=%u", Architecture)
1095           Записывает в GRHIGlobals.GpuInfo.AdapterGeneration значение Architecture
1099     Иначе
1101       Вызывает UE_LOGF(LogD3D11RHI, Warning, "Failed to initialize NVAPI")
```

<a id="sym-1604381"></a>

## FD3D11DynamicRHI::InitD3DDevice

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 1107 · function

```
void FD3D11DynamicRHI::InitD3DDevice()
```

AST · строки 1107–1575

```
1109 Вызывает check( IsInGameThread() )
1114 Если (!Direct3DDevice)
1117   Вызывает FlushRenderingCommands()
1119   Вызывает UE_LOGF(LogD3D11RHI, Log, "Creating new Direct3DDevice")
1120   Вызывает check(!GIsRHIInitialized)
1123   Вызывает ClearState()
1128   Объявляет — D3D_DRIVER_TYPE DriverType = D3D_DRIVER_TYPE_UNKNOWN;
1130   Объявляет — uint32 DeviceFlags = D3D11RHI_ShouldAllowAsyncResourceCreation() ? 0 : D3D11_CREATE_DEVICE_SINGLETHREADED;
1133   Если (FParse::Param(FCommandLine::Get(), TEXT("d3ddebug")) || FParse::Param(FCommandLine::Get(), TEXT("d3debug")) || FParse::Param(FCommandLine::Get(), TEXT("dxdebug")))
1137     Вызывает GD3D11DebugCvar->Set(1, ECVF_SetByCommandline)
1139   Если (FParse::Param(FCommandLine::Get(), TEXT("d3dlogwarnings")))
1141     Вызывает GD3D11DebugCvar->Set(2, ECVF_SetByCommandline)
1143   Если (FParse::Param(FCommandLine::Get(), TEXT("d3dbreakonwarning")))
1145     Вызывает GD3D11DebugCvar->Set(3, ECVF_SetByCommandline)
1147   Если (FParse::Param(FCommandLine::Get(), TEXT("d3dcontinueonerrors")))
1149     Вызывает GD3D11DebugCvar->Set(4, ECVF_SetByCommandline)
1151   Записывает в GRHIGlobals.IsDebugLayerEnabled значение (GD3D11DebugCvar.GetValueOnAnyThread() > 0)
1153   Объявляет — const bool bWithD3DDebug = GRHIGlobals.IsDebugLayerEnabled;
1154   Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.D3DDebug"), bWithD3DDebug ? TEXT("true") : TEXT("false"))
1156   Если (bWithD3DDebug)
1158     Обновляет DeviceFlags операцией |= с D3D11_CREATE_DEVICE_DEBUG
1160     Вызывает UE_LOGF(LogD3D11RHI, Log, "InitD3DDevice: -D3DDebug = %ls", bWithD3DDebug ? TEXT("on") : TEXT("off"))
1164   Обновляет DeviceFlags операцией |= с D3D11_CREATE_DEVICE_BGRA_SUPPORT
1167   Записывает в GTexturePoolSize значение 0
1170   Записывает в GRHISupportsMultithreadedShaderCreation значение !IsRHIDeviceNVIDIA()
1171   Записывает в GRequiredRecursiveShaders значение ERecursiveShader::Resolve | ERecursiveShader::Clear
1173   Вызывает UE_LOGF(LogD3D11RHI, Log, "    GPU DeviceId: 0x%x (for the marketing name, search the web for \"GPU Device Id\")", Adapter.DXGIAdapterDesc.DeviceId)
1176   Записывает в FD3D11GlobalStats::GDedicatedVideoMemory значение int64(Adapter.DXGIAdapterDesc.DedicatedVideoMemory)
1177   Записывает в FD3D11GlobalStats::GDedicatedSystemMemory значение int64(Adapter.DXGIAdapterDesc.DedicatedSystemMemory)
1178   Записывает в FD3D11GlobalStats::GSharedSystemMemory значение int64(Adapter.DXGIAdapterDesc.SharedSystemMemory)
1181   Объявляет — int64 TotalPhysicalMemory = FMath::Min(int64(FPlatformMemory::GetConstants().TotalPhysicalGB), 8ll) * (1024ll * 1024ll * 1024ll);
1184   Объявляет — int64 ConsideredSharedSystemMemory = FMath::Min( FD3D11GlobalStats::GSharedSystemMemory / 2ll, TotalPhysicalMemory / 4ll );
1186   Объявляет — TRefCountPtr<IDXGIAdapter3> DxgiAdapter3;
1187   Объявляет — DXGI_QUERY_VIDEO_MEMORY_INFO LocalVideoMemoryInfo;
1188   Записывает в FD3D11GlobalStats::GTotalGraphicsMemory значение 0
1189   Если (Adapter.bUMA)
1192     Записывает в FD3D11GlobalStats::GTotalGraphicsMemory значение FD3D11GlobalStats::GDedicatedVideoMemory
1193     Обновляет FD3D11GlobalStats::GTotalGraphicsMemory операцией += с FD3D11GlobalStats::GDedicatedSystemMemory
1194     Обновляет FD3D11GlobalStats::GTotalGraphicsMemory операцией += с ConsideredSharedSystemMemory
1196   Иначе
1196     Если (IsRHIDeviceAMD() && SUCCEEDED(Adapter.DXGIAdapter->QueryInterface(_uuidof(IDXGIAdapter3), (void**)DxgiAdapter3.GetInitReference())) && DxgiAdapter3.IsValid() && SUCCEEDED(DxgiAdapter3->QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &LocalVideoMemoryInfo)))
1201       Записывает в FD3D11GlobalStats::GTotalGraphicsMemory значение LocalVideoMemoryInfo.Budget
1203     Иначе
1203       Если ( FD3D11GlobalStats::GDedicatedVideoMemory >= 200*1024*1024 )
1206         Записывает в FD3D11GlobalStats::GTotalGraphicsMemory значение FD3D11GlobalStats::GDedicatedVideoMemory
1208       Иначе
1208         Если ( FD3D11GlobalStats::GDedicatedSystemMemory >= 200*1024*1024 )
1211           Записывает в FD3D11GlobalStats::GTotalGraphicsMemory значение FD3D11GlobalStats::GDedicatedSystemMemory
1213         Иначе
1213           Если ( FD3D11GlobalStats::GSharedSystemMemory >= 400*1024*1024 )
1216             Записывает в FD3D11GlobalStats::GTotalGraphicsMemory значение ConsideredSharedSystemMemory
1218           Иначе
1221             Записывает в FD3D11GlobalStats::GTotalGraphicsMemory значение TotalPhysicalMemory / 4ll
1224   Если ( sizeof(SIZE_T) < 8 )
1227     Записывает в FD3D11GlobalStats::GTotalGraphicsMemory значение FMath::Min( FD3D11GlobalStats::GTotalGraphicsMemory, 1024ll * 1024ll * 1024ll )
1230   Если ( GPoolSizeVRAMPercentage > 0 )
1232     Объявляет — float PoolSize = float(GPoolSizeVRAMPercentage) * 0.01f * float(FD3D11GlobalStats::GTotalGraphicsMemory);
1235     Записывает в GTexturePoolSize значение int64(FGenericPlatformMath::TruncToFloat(PoolSize / 1024.0f / 1024.0f)) * 1024 * 1024
1237     Вызывает UE_LOGF(LogRHI,Log,"Texture pool is %llu MB (%d%% of %llu MB)", GTexturePoolSize / 1024 / 1024, GPoolSizeVRAMPercentage, FD3D11GlobalStats::GTotalGraphicsMemory / 1024 / 1024)
1243   Объявляет — const bool bIsPerfHUD = !FCString::Stricmp(Adapter.DXGIAdapterDesc.Description,TEXT("NVIDIA PerfHUD"));
1245   Если (bIsPerfHUD)
1247     Записывает в DriverType значение D3D_DRIVER_TYPE_REFERENCE
1250   Ветка препроцессора — #if NV_AFTERMATH
1251     Вызывает UE::RHICore::Nvidia::Aftermath::InitializeBeforeDeviceCreation()
1254   Объявляет — D3D_FEATURE_LEVEL ActualFeatureLevel = (D3D_FEATURE_LEVEL)0;
1256   Если (IsRHIDeviceAMD() && CVarAMDUseMultiThreadedDevice.GetValueOnAnyThread())
1258     Обновляет DeviceFlags операцией &= с ~D3D11_CREATE_DEVICE_SINGLETHREADED
1261   Объявляет — bool bDeviceCreated = false;
1262   Ветка препроцессора — #ifdef AMD_AGS_API
1263     Если (IsRHIDeviceAMD() && AmdAgsContext && UE::RHICore::AllowVendorDevice())
1265       Объявляет — uint32 AmdSupportedExtensionFlags = 0;
1267       Вызывает UE_LOGF(LogD3D11RHI, Log, "Creating D3DDevice with AMD AGS, using adapter:")
1268       Вызывает LogDXGIAdapterDesc(Adapter.DXGIAdapterDesc)
1270       Объявляет — AGSDX11DeviceCreationParams DeviceCreationParams = { Adapter.DXGIAdapter, DriverType, NULL, DeviceFlags, &FeatureLevel, 1, D3D11_SDK_VERSION, nullptr };
1283       Объявляет — auto* CVarDisableEngineAndAppRegistration = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DisableEngineAndAppRegistration"));
1284       Объявляет — const bool bDisableEngineRegistration = IsShaderDevelopmentModeEnabled() || (CVarDisableEngineAndAppRegistration && CVarDisableEngineAndAppRegistration->GetValueOnAnyThread() != 0);
1286       Объявляет — const bool bDisableAppRegistration = bDisableEngineRegistration || !FApp::HasProjectName();
1288       Объявляет — AGSDX11ExtensionParams AmdExtensionParams;
1289       Вызывает FMemory::Memzero(&AmdExtensionParams, sizeof(AmdExtensionParams))
1291       Записывает в AmdExtensionParams.uavSlot значение 7
1293       Записывает в AmdExtensionParams.crossfireMode значение AGS_CROSSFIRE_MODE_DISABLE
1297       Объявляет — FString EngineName = FApp::GetEpicProductIdentifier() + FEngineVersion::Current().ToString(EVersionComponent::Minor);
1298       Записывает в AmdExtensionParams.pEngineName значение bDisableEngineRegistration ? TEXT("") : *EngineName
1299       Записывает в AmdExtensionParams.engineVersion значение AGS_UNSPECIFIED_VERSION
1303       Записывает в AmdExtensionParams.pAppName значение bDisableAppRegistration ? TEXT("") : FApp::GetProjectName()
1304       Записывает в AmdExtensionParams.appVersion значение AGS_UNSPECIFIED_VERSION
1309       Объявляет — TRefCountPtr<ID3D11Device> D3DDevicePreload;
1310       Объявляет — TRefCountPtr<ID3D11DeviceContext> D3DDeviceContextPreload;
1312       Объявляет — int32 NumAllowedFeatureLevels = 1;
1313       Объявляет — HRESULT Result = D3D11CreateDevice( Adapter.DXGIAdapter, D3D_DRIVER_TYPE_UNKNOWN, nullptr, DeviceFlags, &FeatureLevel, NumAllowedFeatureLevels, D3D11_SDK_VERSION, D3DDevicePreload.GetInitReference(), &ActualFeatureLevel, D3DDeviceContextPreload.GetInitReference());
1324       Если (FAILED(Result))
1326         Вызывает UE_LOGF(LogD3D11RHI, Error, "Failed to load the AMD DriverStore library (0x%08X)", Result)
1329       Объявляет — AGSDX11ReturnedParams DeviceCreationReturnedParams;
1330       Вызывает FMemory::Memzero(&DeviceCreationReturnedParams, sizeof(DeviceCreationReturnedParams))
1331       Объявляет — AGSReturnCode DeviceCreation = agsDriverExtensionsDX11_CreateDevice( AmdAgsContext, &DeviceCreationParams, &AmdExtensionParams, &DeviceCreationReturnedParams);
1339       Вызывает D3DDevicePreload.SafeRelease()
1340       Вызывает D3DDeviceContextPreload.SafeRelease()
1342       Если (DeviceCreation == AGS_SUCCESS)
1344         Записывает в Direct3DDevice значение DeviceCreationReturnedParams.pDevice
1345         Записывает в ActualFeatureLevel значение DeviceCreationReturnedParams.featureLevel
1346         Записывает в Direct3DDeviceIMContext значение DeviceCreationReturnedParams.pImmediateContext
1347         Записывает в AmdSupportedExtensionFlags значение *(uint32*)&DeviceCreationReturnedParams.extensionsSupported
1348         Записывает в bDeviceCreated значение true
1349         Вызывает UE_LOGF(LogD3D11RHI, Log, "Created device via AGS, feature level %ls, supported extensions %x.", GetFeatureLevelString(ActualFeatureLevel), AmdSupportedExtensionFlags)
1351         Записывает в GRHISupportsAtomicUInt64 значение DeviceCreationReturnedParams.extensionsSupported.intrinsics19 != 0
1352         Записывает в GSupportsDepthBoundsTest значение DeviceCreationReturnedParams.extensionsSupported.depthBoundsTest != 0
1354       Иначе
1356         Вызывает agsDeInitialize(AmdAgsContext)
1357         Записывает в AmdAgsContext значение nullptr
1358         Записывает в AmdSupportedExtensionFlags значение 0
1359         Вызывает FMemory::Memzero(&AmdInfo, sizeof(AmdInfo))
1360         Записывает в GRHIDeviceIsAMDPreGCNArchitecture значение false
1361         Вызывает UE_LOGF(LogD3D11RHI, Warning, "Failed to create device via AGS, code %d.", DeviceCreation)
1366   Если (!bDeviceCreated)
1368     Вызывает UE_LOGF(LogD3D11RHI, Log, "Creating D3DDevice using adapter:")
1369     Вызывает LogDXGIAdapterDesc(Adapter.DXGIAdapterDesc)
1372     Вызывает VERIFYD3D11RESULT(D3D11CreateDevice( Adapter.DXGIAdapter, DriverType, NULL, DeviceFlags, &FeatureLevel, 1, D3D11_SDK_VERSION, Direct3DDevice.GetInitReference(), &ActualFeatureLevel, Direct3DDeviceIMContext.GetInitReference() ))
1387   Вызывает check(ActualFeatureLevel == FeatureLevel)
1389   Ветка препроцессора — #if WITH_DX_PERF
1390     Вызывает Direct3DDeviceIMContext->QueryInterface<ID3DUserDefinedAnnotation>(Direct3DDeviceIMAnnotation.GetInitReference())
1393   Ветка препроцессора — #if NV_AFTERMATH
1394     Записывает в AftermathHandle значение UE::RHICore::Nvidia::Aftermath::D3D11::InitializeDevice(Direct3DDevice, Direct3DDeviceIMContext)
1397   Если (bWithD3DDebug)
1399     Объявляет — TRefCountPtr<ID3D11InfoQueue> d3dInfoQueue;
1400     Если (SUCCEEDED(GD3D11RHI->GetDevice()->QueryInterface(__uuidof(ID3D11InfoQueue), (void**)d3dInfoQueue.GetInitReference())))
1403       Записывает в ExceptionHandlerHandle значение AddVectoredExceptionHandler(1, D3D11VectoredExceptionHandler)
1406       Объявляет — const bool bLogWarnings = D3D11_ShouldBreakOnD3DDebugWarnings() || D3D11_ShouldLogD3DDebugWarnings();
1407       Объявляет — D3D11_INFO_QUEUE_FILTER NewFilter;
1408       Вызывает FMemory::Memzero(&NewFilter, sizeof(NewFilter))
1410       Объявляет — D3D11_MESSAGE_SEVERITY DenySeverity[] = { D3D11_MESSAGE_SEVERITY_INFO, D3D11_MESSAGE_SEVERITY_WARNING };
1411       Записывает в NewFilter.DenyList.NumSeverities значение 1 + (bLogWarnings ? 0 : 1)
1412       Записывает в NewFilter.DenyList.pSeverityList значение DenySeverity
1416       Объявляет — D3D11_MESSAGE_ID DenyIds[] = { // OMSETRENDERTARGETS_INVALIDVIEW - d3d will complain if depth and color targets don't have the exact same dimensions, but actually
					//	if the color target is smaller then things are ok.  So turn off this error.  There is a manual check in FD3D11DynamicRHI::SetRenderTarget
					//	that tests for depth smaller than color and MSAA settings to match.
					D3D11_MESSAGE_ID_OMSETRENDERTARGETS_INVALIDVIEW, 

					// QUERY_BEGIN_ABANDONING_PREVIOUS_RESULTS - The RHI exposes the interface to make and issue queries and a separate interface to use that data.
					//		Currently there is a situation where queries are issued and the results may be ignored on purpose.  Filtering out this message so it doesn't // swarm the debug spew and mask other important warnings D3D11_MESSAGE_ID_QUERY_BEGIN_ABANDONING_PREVIOUS_RESULTS, D3D11_MESSAGE_ID_QUERY_END_ABANDONING_PREVIOUS_RESULTS, // D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_EMPTY_LAYOUT - This is a warning that gets triggered if you use a null vertex declaration, // which we want to do when the vertex shader is generating vertices based on ID. D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_EMPTY_LAYOUT, // D3D11_MESSAGE_ID_DEVICE_DRAW_INDEX_BUFFER_TOO_SMALL - This warning gets triggered by Slate draws which are actually using a valid index range. // The invalid warning seems to only happen when VS 2012 is installed. Reported to MS. // There is now an assert in DrawIndexedPrimitive to catch any valid errors reading from the index buffer outside of range. D3D11_MESSAGE_ID_DEVICE_DRAW_INDEX_BUFFER_TOO_SMALL, // D3D11_MESSAGE_ID_DEVICE_DRAW_RENDERTARGETVIEW_NOT_SET - This warning gets triggered by shadow depth rendering because the shader outputs // a color but we don't bind a color render target. That is safe as writes to unbound render targets are discarded. // Also, batched elements triggers it when rendering outside of scene rendering as it outputs to the GBuffer containing normals which is not bound. (D3D11_MESSAGE_ID)3146081, // D3D11_MESSAGE_ID_DEVICE_DRAW_RENDERTARGETVIEW_NOT_SET, // Spams constantly as we change the debug name on rendertargets that get reused. D3D11_MESSAGE_ID_SETPRIVATEDATA_CHANGINGPARAMS, };
1446       Записывает в NewFilter.DenyList.NumIDs значение sizeof(DenyIds)/sizeof(D3D11_MESSAGE_ID)
1447       Записывает в NewFilter.DenyList.pIDList значение (D3D11_MESSAGE_ID*)&DenyIds
1449       Вызывает d3dInfoQueue->PushStorageFilter(&NewFilter)
1452       Вызывает d3dInfoQueue->SetBreakOnSeverity(D3D11_MESSAGE_SEVERITY_CORRUPTION, D3D11_ShouldBreakOnD3DDebugErrors())
1453       Вызывает d3dInfoQueue->SetBreakOnSeverity(D3D11_MESSAGE_SEVERITY_ERROR, D3D11_ShouldBreakOnD3DDebugErrors())
1454       Если (bLogWarnings)
1456         Вызывает d3dInfoQueue->SetBreakOnSeverity(D3D11_MESSAGE_SEVERITY_WARNING, D3D11_ShouldBreakOnD3DDebugWarnings())
1461   Записывает в GRHIPersistentThreadGroupCount значение 1440
1463   Вызывает StateCache.Init(Direct3DDeviceIMContext)
1466   Объявляет — D3D11_FEATURE_DATA_THREADING ThreadingSupport = {0};
1467   Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CheckFeatureSupport(D3D11_FEATURE_THREADING, &ThreadingSupport, sizeof(ThreadingSupport)), Direct3DDevice)
1468   Записывает в GRHISupportsAsyncTextureCreation значение !!ThreadingSupport.DriverConcurrentCreates && (DeviceFlags & D3D11_CREATE_DEVICE_SINGLETHREADED) == 0
1471   Если (IsRHIDeviceAMD() && CVarAMDDisableAsyncTextureCreation.GetValueOnAnyThread())
1473     Записывает в GRHISupportsAsyncTextureCreation значение false
1476   Записывает в GRHISupportsMultithreadedResources значение GRHISupportsAsyncTextureCreation
1478   Ветка препроцессора — #ifdef NVAPI_INTERFACE
1479     Если (IsRHIDeviceNVIDIA() && UE::RHICore::AllowVendorDevice() && bNvAPIInitialized)
1481       Если (NvAPI_D3D11_IsNvShaderExtnOpCodeSupported(Direct3DDevice, NV_EXTN_OP_UINT64_ATOMIC, &GRHISupportsAtomicUInt64) != NVAPI_OK)
1483         Вызывает UE_LOGF(LogD3D11RHI, Warning, "Failed to query support for 64 bit atomics")
1487     Если ( IsRHIDeviceNVIDIA() && CVarNVidiaTimestampWorkaround.GetValueOnAnyThread() )
1491       Объявляет — bool bNVSHFLSupported = false;
1492       Если (NvAPI_D3D11_IsNvShaderExtnOpCodeSupported(Direct3DDevice, NV_EXTN_OP_SHFL, &bNVSHFLSupported) == NVAPI_OK && !bNVSHFLSupported)
1494         Вызывает UE_LOGF(LogD3D11RHI, Display, "Timestamp queries are currently disabled on this hardware due to instability. Realtime GPU stats will not be available. You can override this behaviour by setting r.NVIDIATimestampWorkaround to 0")
1495         Записывает в GSupportsTimestampRenderQueries значение false
1500   Объявляет — IUnknown* RenderDoc;
1501   Объявляет — IID RenderDocID;
1502   Если (SUCCEEDED(IIDFromString(L"{A7AA6116-9C8D-4BBA-9083-B4D816B71B78}", &RenderDocID)))
1504     Если (SUCCEEDED(Direct3DDevice->QueryInterface(RenderDocID, (void**)(&RenderDoc))))
1506       Записывает в bRenderDoc значение true
1509       Вызывает EnableIdealGPUCaptureOptions(true)
1513   Объявляет — IUnknown* IntelGPA;
1514   Объявляет — static const IID IntelGPAID = { 0xCCFFEF16, 0x7B69, 0x468F, {0xBC, 0xE3, 0xCD, 0x95, 0x33, 0x69, 0xA3, 0x9A} };
1516   Если (SUCCEEDED(Direct3DDevice->QueryInterface(IntelGPAID, (void**)(&IntelGPA))))
1519     Вызывает EnableIdealGPUCaptureOptions(true)
1522   Если (IsRHIDeviceNVIDIA())
1524     Записывает в GSupportsDepthBoundsTest значение true
1527   Ветка препроцессора — #if INTEL_EXTENSIONS
1528     Если (IsRHIDeviceIntel() && UE::RHICore::AllowVendorDevice())
1530       Вызывает StartIntelExtensions()
1534   Если (GRHISupportsAtomicUInt64)
1536     Вызывает UE_LOGF(LogD3D11RHI, Log, "RHI has support for 64 bit atomics")
1538   Иначе
1540     Вызывает UE_LOGF(LogD3D11RHI, Log, "RHI does not have support for 64 bit atomics")
1544   Если (FPlatformMisc::NumberOfCores() < 4)
1546     Записывает в GRHISupportsRHIThread значение false
1549   Вызывает SetupAfterDeviceCreation()
1550   Записывает в GRHISupportsHDROutput значение SetupDisplayHDRMetaData()
1552   Ветка препроцессора — #if WITH_EDITOR
1553     Записывает в GRHIHDRDisplayOutputFormat значение PF_FloatRGBA
1554     Ветка препроцессора — #else
1555       Записывает в GRHIHDRDisplayOutputFormat значение PF_A2B10G10R10
1559   Объявляет — const bool bIsGPUOverclocked = IsDeviceOverclocked();
1560   Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.IsGPUOverclocked"), bIsGPUOverclocked ? TEXT("true") : TEXT("false"))
1562   Вызывает FHardwareInfo::RegisterHardwareInfo( NAME_RHI, TEXT( "D3D11" ) )
1564   Записывает в GRHISupportsTextureStreaming значение true
1565   Записывает в GRHISupportsFirstInstance значение true
1566   Записывает в GRHINeedsExtraDeletionLatency значение false
1567   Записывает в GRHISupportsEfficientUploadOnResourceCreation значение true
1570   Вызывает EnableUAVOverlap()
1572   Вызывает FRenderResource::InitPreRHIResources()
1573   Записывает в GIsRHIInitialized значение true
```

<a id="sym-1604382"></a>

## GetAvailableResolutionsForOutput

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 1577 · function

```
void GetAvailableResolutionsForOutput(IDXGIOutput * Output,ID3D11Device * Device,int32 CurrentOutput,FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

AST · строки 1577–1702

```
1581 Объявляет — const DXGI_FORMAT DisplayFormats[] = { DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM };
1582 Объявляет — DXGI_FORMAT Format = DisplayFormats[0];
1583 Объявляет — bool bFoundValidResult = false;
1584 Объявляет — uint32 NumModes = 0;
1586 Перебор — for (DXGI_FORMAT CurrentFormat : DisplayFormats)
1588   Объявляет — const HRESULT HResult = Output->GetDisplayModeList(CurrentFormat, 0, &NumModes, NULL);
1590   Если (FAILED(HResult))
1592     Если (HResult == DXGI_ERROR_NOT_FOUND)
1594       Вызывает UE_LOGF(LogD3D11RHI, Warning, "RHIGetAvailableResolutions failed with generic error.")
1596     Иначе
1596       Если (HResult == DXGI_ERROR_NOT_CURRENTLY_AVAILABLE)
1598         Вызывает UE_LOGF(LogD3D11RHI, Warning, "RHIGetAvailableResolutions does not return results when running under remote desktop.")
1599         Завершает вызов без значения
1601       Иначе
1603         Вызывает UE_LOGF(LogD3D11RHI, Warning, "RHIGetAvailableResolutions failed with unknown error (0x%x).", HResult)
1604         Завершает вызов без значения
1607   Иначе
1609     Записывает в bFoundValidResult значение true
1610     Если (NumModes)
1612       Записывает в Format значение CurrentFormat
1613       Выходит из ближайшего цикла или switch — break;
1619 Если (!bFoundValidResult)
1622   Объявляет — DXGI_OUTPUT_DESC OutputDesc;
1623   Вызывает FMemory::Memzero(OutputDesc)
1624   Объявляет — HRESULT OutputDescRes = Output->GetDesc(&OutputDesc);
1626   Вызывает UE_LOGF(LogD3D11RHI, Warning, "RHIGetAvailableResolutions could not get any display modes from output %i (D:%i) (Res:'%ls'(0x%08X)", CurrentOutput, OutputDesc.AttachedToDesktop, *GetD3D11ErrorString(OutputDescRes, Device), OutputDescRes)
1632   Завершает вызов без значения
1635 Если (NumModes > 0)
1637   Объявляет — TArray<DXGI_MODE_DESC> ModeList;
1638   Объявляет — HRESULT HResult;
1639   Тело цикла — do
1641     Вызывает VERIFYD3D11RESULT(Output->GetDisplayModeList(Format, 0, &NumModes, nullptr))
1642     Вызывает ModeList.SetNum(NumModes)
1643     Записывает в HResult значение Output->GetDisplayModeList(Format, 0, &NumModes, ModeList.GetData())
1639   Условие продолжения — (HResult == DXGI_ERROR_MORE_DATA)
1645   Вызывает VERIFYD3D11RESULT(HResult)
1647   Объявляет — constexpr int32 MinAllowableResolutionX = 0;
1648   Объявляет — constexpr int32 MinAllowableResolutionY = 0;
1649   Объявляет — constexpr int32 MaxAllowableResolutionX = 10480;
1650   Объявляет — constexpr int32 MaxAllowableResolutionY = 10480;
1651   Объявляет — constexpr int32 MinAllowableRefreshRate = 0;
1652   Объявляет — constexpr int32 MaxAllowableRefreshRate = 10480;
1653   Цикл — for (uint32 m = 0; m < NumModes; m++)
1655     Вызывает CA_SUPPRESS(6385)
1656     Если (((int32)ModeList[m].Width >= MinAllowableResolutionX) && ((int32)ModeList[m].Width <= MaxAllowableResolutionX) && ((int32)ModeList[m].Height >= MinAllowableResolutionY) && ((int32)ModeList[m].Height <= MaxAllowableResolutionY) )
1662       Объявляет — bool bAddIt = true;
1663       Если (bIgnoreRefreshRate == false)
1665         Если (((int32)ModeList[m].RefreshRate.Numerator < MinAllowableRefreshRate * ModeList[m].RefreshRate.Denominator) || ((int32)ModeList[m].RefreshRate.Numerator > MaxAllowableRefreshRate * ModeList[m].RefreshRate.Denominator) )
1669           Переходит к следующей итерации — continue;
1672       Иначе
1675         Цикл — for (int32 CheckIndex = 0; CheckIndex < Resolutions.Num(); CheckIndex++)
1677           Объявляет — FScreenResolutionRHI& CheckResolution = Resolutions[CheckIndex];
1678           Если ((CheckResolution.Width == ModeList[m].Width) && (CheckResolution.Height == ModeList[m].Height))
1682             Записывает в bAddIt значение false
1683             Выходит из ближайшего цикла или switch — break;
1688       Если (bAddIt)
1690         Объявляет — FScreenResolutionRHI& ScreenResolution = Resolutions.Emplace_GetRef();
1691         Записывает в ScreenResolution.Width значение ModeList[m].Width
1692         Записывает в ScreenResolution.Height значение ModeList[m].Height
1693         Записывает в ScreenResolution.RefreshRate значение ModeList[m].RefreshRate.Numerator / ModeList[m].RefreshRate.Denominator
1698 Иначе
1700   Вызывает UE_LOGF(LogD3D11RHI, Warning, "No display modes found for the standard format DXGI_FORMAT_R8G8B8A8_UNORM!")
```

<a id="sym-1604383"></a>

## FD3D11DynamicRHI::RHIGetAvailableResolutions

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 1712 · function

```
bool FD3D11DynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

AST · строки 1712–1722

```
1715 Объявляет — TRefCountPtr<IDXGIOutput> Output;
1716 Объявляет — const HRESULT HResult = Adapter.DXGIAdapter->EnumOutputs(0, Output.GetInitReference());
1717 Если (SUCCEEDED(HResult))
1719   Вызывает GetAvailableResolutionsForOutput(Output, GetDevice(), 0, Resolutions, bIgnoreRefreshRate)
1721 Возвращает !Resolutions.IsEmpty()
```

<a id="sym-1604384"></a>

## FD3D11DynamicRHI::RHIGetAvailableResolutionsForDisplay

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Device.cpp, строка 1724 · function

```
bool FD3D11DynamicRHI::RHIGetAvailableResolutionsForDisplay(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate,void * NativeMonitorHandle)
```

AST · строки 1724–1784

```
1726 Объявляет — HMONITOR MonitorHandle = static_cast<HMONITOR>(NativeMonitorHandle);
1727 Если (MonitorHandle == NULL)
1729   Возвращает false
1732 Если (!DXGIFactoryForResolutions.IsValid() || !DXGIFactoryForResolutions->IsCurrent())
1734   Вызывает SafeCreateDXGIFactory(DXGIFactoryForResolutions.GetInitReference(), GRHIGlobals.IsDebugLayerEnabled)
1737 Объявляет — HRESULT HResult;
1738 Объявляет — TRefCountPtr<IDXGIAdapter> DXGIAdapter;
1739 Цикл — for (int32 CurrentAdapter = 0; (HResult = DXGIFactoryForResolutions->EnumAdapters(CurrentAdapter, DXGIAdapter.GetInitReference())) != DXGI_ERROR_NOT_FOUND; ++CurrentAdapter)
1741   Если (FAILED(HResult))
1743     Возвращает false
1746   Объявляет — TRefCountPtr<IDXGIOutput> Output;
1747   Цикл — for (int32 CurrentOutput = 0; (HResult = DXGIAdapter->EnumOutputs(CurrentOutput, Output.GetInitReference())) != DXGI_ERROR_NOT_FOUND; ++CurrentOutput)
1749     Если (FAILED(HResult))
1751       Возвращает false
1754     Объявляет — DXGI_OUTPUT_DESC OutputDesc{};
1755     Объявляет — HRESULT OutputDescRes = Output->GetDesc(&OutputDesc);
1756     Вызывает check(SUCCEEDED(OutputDescRes))
1757     Если (MonitorHandle == OutputDesc.Monitor)
1759       Вызывает GetAvailableResolutionsForOutput(Output, GetDevice(), CurrentOutput, Resolutions, bIgnoreRefreshRate)
1763       Если (OutputDesc.DesktopCoordinates.left != 0 || OutputDesc.DesktopCoordinates.top != 0)
1765         Объявляет — const FD3D11Adapter& ChosenAdapter = GetAdapter();
1766         Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
1767         Если (SUCCEEDED(DXGIAdapter->GetDesc(&AdapterDesc)) && FMemory::Memcmp(&ChosenAdapter.DXGIAdapterDesc.AdapterLuid, &AdapterDesc.AdapterLuid, sizeof(LUID)))
1770           Вызывает Resolutions.Reset(1)
1771           Объявляет — FScreenResolutionRHI& ScreenResolution = Resolutions.Emplace_GetRef();
1772           Записывает в ScreenResolution.Width значение OutputDesc.DesktopCoordinates.right - OutputDesc.DesktopCoordinates.left
1773           Записывает в ScreenResolution.Height значение OutputDesc.DesktopCoordinates.bottom - OutputDesc.DesktopCoordinates.top
1774           Записывает в ScreenResolution.RefreshRate значение 0
1778       Возвращает !Resolutions.IsEmpty()
1783 Возвращает false
```

<a id="sym-1604385"></a>

## FD3D11Viewport::FD3D11Viewport

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 35 · function

```
FD3D11Viewport::FD3D11Viewport(FD3D11DynamicRHI * InD3DRHI,HWND InWindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InPreferredPixelFormat)
```

AST · строки 35–284

```
36 Инициализирует — : D3DRHI (InD3DRHI) , WindowHandle (InWindowHandle) , PixelFormat (InD3DRHI->GetDisplayFormat(InPreferredPixelFormat)) , SizeX (InSizeX) , SizeY (InSizeY) , bIsFullscreen(bInIsFullscreen)
43 Вызывает check(IsInGameThread())
44 Вызывает D3DRHI->Viewports.Add(this)
47 Вызывает D3DRHI->InitD3DDevice()
49 Объявляет — TArray<IDXGISwapchainProvider*> DXGISwapchainProviderModules = IModularFeatures::Get().GetModularFeatureImplementations<IDXGISwapchainProvider>(IDXGISwapchainProvider::GetModularFeatureName());
50 Объявляет — IDXGISwapchainProvider* DXGISwapchainProvider = nullptr;
51 Перебор — for (IDXGISwapchainProvider* ProviderModule : DXGISwapchainProviderModules)
53   Если (ProviderModule->SupportsRHI(ERHIInterfaceType::D3D11))
55     Записывает в DXGISwapchainProvider значение ProviderModule
56     Выходит из ближайшего цикла или switch — break;
60 Если (DXGISwapchainProvider)
62   Объявляет — static bool bCustomSwapchainLogged = false;
63   Если (!bCustomSwapchainLogged)
65     Вызывает UE_LOGF(LogD3D11RHI, Log, "Found a custom swapchain provider: '%ls'.", DXGISwapchainProvider->GetProviderName())
66     Записывает в bCustomSwapchainLogged значение true
71 Объявляет — TRefCountPtr<IDXGIDevice> DXGIDevice;
72 Вызывает VERIFYD3D11RESULT_EX( D3DRHI->GetDevice()->QueryInterface(IID_PPV_ARGS(DXGIDevice.GetInitReference())), D3DRHI->GetDevice() )
75 Записывает в GSwapEffect значение DXGI_SWAP_EFFECT_DISCARD
76 Записывает в GSwapScaling значение DXGI_SCALING_STRETCH
77 Записывает в GSwapChainFlags значение DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH
78 Объявляет — IDXGIFactory1* Factory1 = D3DRHI->GetFactory();
79 Объявляет — TRefCountPtr<IDXGIFactory5> Factory5;
81 Если (GD3D11UseAllowTearing)
83   Если (S_OK == Factory1->QueryInterface(IID_PPV_ARGS(Factory5.GetInitReference())))
85     Объявляет — UINT AllowTearing = 0;
86     Если (S_OK == Factory5->CheckFeatureSupport(DXGI_FEATURE_PRESENT_ALLOW_TEARING, &AllowTearing, sizeof(UINT)) && AllowTearing != 0)
88       Записывает в GSwapEffect значение DXGI_SWAP_EFFECT_FLIP_DISCARD
89       Записывает в GSwapScaling значение DXGI_SCALING_NONE
90       Обновляет GSwapChainFlags операцией |= с DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING
91       Записывает в bAllowTearing значение true
92       Записывает в GSwapChainBufferCount значение 2
99 Объявляет — uint32 DisplayIndex = 0;
100 Записывает в bForcedFullscreenDisplay значение FParse::Value(FCommandLine::Get(), TEXT("FullscreenDisplay="), DisplayIndex)
102 Если (bForcedFullscreenDisplay)
104   Объявляет — TRefCountPtr<IDXGIAdapter> DXGIAdapter;
105   Вызывает DXGIDevice->GetAdapter(DXGIAdapter.GetInitReference())
107   Если (S_OK != DXGIAdapter->EnumOutputs(DisplayIndex, ForcedFullscreenOutput.GetInitReference()))
109     Вызывает UE_LOGF(LogD3D11RHI, Log, "Failed to find requested output display (%i).", DisplayIndex)
110     Записывает в ForcedFullscreenOutput значение nullptr
111     Записывает в bForcedFullscreenDisplay значение false
114 Иначе
116   Записывает в ForcedFullscreenOutput значение nullptr
119 Объявляет — DXGI_FORMAT SwapChainFormat = GetRenderTargetFormat(PixelFormat);
122 Записывает в bNeedSwapChain значение !FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen"))
123 Если (bNeedSwapChain)
125   Объявляет — TRefCountPtr<IDXGIFactory2> Factory2;
126   Объявляет — const bool bSupportsFactory2 = SUCCEEDED(D3DRHI->GetFactory()->QueryInterface(__uuidof(IDXGIFactory2), (void**)Factory2.GetInitReference()));
129   Если (InD3DRHI->IsQuadBufferStereoEnabled() && bSupportsFactory2)
131     Объявляет — BOOL stereoEnabled = Factory2->IsWindowedStereoEnabled();
132     Если (stereoEnabled)
134       Объявляет — DXGI_SWAP_CHAIN_DESC1 SwapChainDesc1;
135       Вызывает FMemory::Memzero(&SwapChainDesc1, sizeof(DXGI_SWAP_CHAIN_DESC1))
138       Записывает в SwapChainDesc1.Stereo значение true
140       Записывает в SwapChainDesc1.SampleDesc.Count значение 1
141       Записывает в SwapChainDesc1.SampleDesc.Quality значение 0
143       Записывает в SwapChainDesc1.Format значение SwapChainFormat
144       Записывает в SwapChainDesc1.BufferUsage значение DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_SHADER_INPUT
146       Записывает в SwapChainDesc1.BufferCount значение 2
147       Записывает в SwapChainDesc1.Scaling значение DXGI_SCALING_NONE
148       Записывает в SwapChainDesc1.SwapEffect значение DXGI_SWAP_EFFECT_FLIP_DISCARD
149       Записывает в SwapChainDesc1.Flags значение GSwapChainFlags
151       Объявляет — TRefCountPtr<IDXGISwapChain1> SwapChain1;
152       Объявляет — HRESULT CreateSwapChainForHwndResult = DXGISwapchainProvider ? DXGISwapchainProvider->CreateSwapChainForHwnd(Factory2, D3DRHI->GetDevice(), WindowHandle, &SwapChainDesc1, nullptr, nullptr, SwapChain1.GetInitReference()) : Factory2->CreateSwapChainForHwnd(D3DRHI->GetDevice(), WindowHandle, &SwapChainDesc1, nullptr, nullptr, SwapChain1.GetInitReference());
156       Вызывает VERIFYD3D11RESULT_EX(CreateSwapChainForHwndResult, D3DRHI->GetDevice())
157       Записывает в SwapChain значение SwapChain1
159     Иначе
161       Вызывает UE_LOGF(LogD3D11RHI, Log, "FD3D11Viewport::FD3D11Viewport was not able to create stereo SwapChain; Please enable stereo in driver settings.")
162       Вызывает InD3DRHI->DisableQuadBufferStereo()
167   Если ((SwapChain == nullptr) && InD3DRHI->bDXGISupportsHDR && bSupportsFactory2)
170     Объявляет — DXGI_SWAP_CHAIN_DESC1 SwapChainDesc;
171     Вызывает FMemory::Memzero(&SwapChainDesc, sizeof(DXGI_SWAP_CHAIN_DESC1))
172     Записывает в SwapChainDesc.Width значение SizeX
173     Записывает в SwapChainDesc.Height значение SizeY
174     Записывает в SwapChainDesc.SampleDesc.Count значение 1
175     Записывает в SwapChainDesc.SampleDesc.Quality значение 0
176     Записывает в SwapChainDesc.Format значение SwapChainFormat
177     Записывает в SwapChainDesc.BufferUsage значение DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_SHADER_INPUT
179     Объявляет — DXGI_SWAP_CHAIN_FULLSCREEN_DESC FSSwapChainDesc = {};
180     Записывает в FSSwapChainDesc.Windowed значение !bIsFullscreen
183     Записывает в BackBufferCount значение 2
184     Записывает в SwapChainDesc.SwapEffect значение GSwapEffect
185     Записывает в SwapChainDesc.BufferCount значение BackBufferCount
186     Записывает в SwapChainDesc.Flags значение GSwapChainFlags
187     Записывает в SwapChainDesc.Scaling значение GSwapScaling
189     Объявляет — TRefCountPtr<IDXGISwapChain1> SwapChain1;
190     Объявляет — HRESULT CreateSwapChainForHwndResult = DXGISwapchainProvider ? DXGISwapchainProvider->CreateSwapChainForHwnd(Factory2, D3DRHI->GetDevice(), WindowHandle, &SwapChainDesc, &FSSwapChainDesc, nullptr, SwapChain1.GetInitReference()) : Factory2->CreateSwapChainForHwnd(D3DRHI->GetDevice(), WindowHandle, &SwapChainDesc, &FSSwapChainDesc, nullptr, SwapChain1.GetInitReference());
193     Если (SUCCEEDED(CreateSwapChainForHwndResult))
195       Вызывает SwapChain1->QueryInterface(IID_PPV_ARGS(SwapChain.GetInitReference()))
197       Ветка препроцессора — #if UE_INPUT_LATENCY_TRACKING
198         Вызывает FRHIFrameFlipStatTrackingRunnable::Create(SwapChain1)
201       Объявляет — RECT WindowRect = {};
202       Вызывает GetWindowRect(WindowHandle, &WindowRect)
204       Объявляет — FVector2D WindowTopLeft((float)WindowRect.left, (float)WindowRect.top);
205       Объявляет — FVector2D WindowBottomRight((float)WindowRect.right, (float)WindowRect.bottom);
206       Объявляет — bool bHDREnabled = false;
207       Объявляет — EDisplayColorGamut LocalDisplayColorGamut = DisplayColorGamut;
208       Объявляет — EDisplayOutputFormat LocalDisplayOutputFormat = DisplayOutputFormat;
210       Вызывает HDRGetMetaData(LocalDisplayOutputFormat, LocalDisplayColorGamut, bHDREnabled, WindowTopLeft, WindowBottomRight, (void*)WindowHandle)
211       Если (bHDREnabled)
213         Записывает в DisplayOutputFormat значение LocalDisplayOutputFormat
214         Записывает в DisplayColorGamut значение LocalDisplayColorGamut
215         Вызывает EnableHDR()
218     Иначе
220       Вызывает UE_LOGF(LogD3D11RHI, Log, "CreateSwapChainForHwnd failed with result '%ls' (0x%08X), falling back to legacy CreateSwapChain.", *GetD3D11ErrorString(CreateSwapChainForHwndResult, D3DRHI->GetDevice()), CreateSwapChainForHwndResult)
226   Если (SwapChain == nullptr)
228     Записывает в BackBufferCount значение GSwapChainBufferCount
231     Объявляет — DXGI_SWAP_CHAIN_DESC SwapChainDesc;
232     Вызывает FMemory::Memzero(&SwapChainDesc, sizeof(DXGI_SWAP_CHAIN_DESC))
234     Записывает в SwapChainDesc.BufferDesc значение SetupDXGI_MODE_DESC()
236     Записывает в SwapChainDesc.SampleDesc.Count значение 1
237     Записывает в SwapChainDesc.SampleDesc.Quality значение 0
238     Записывает в SwapChainDesc.BufferUsage значение DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_SHADER_INPUT
240     Записывает в SwapChainDesc.BufferCount значение BackBufferCount
241     Записывает в SwapChainDesc.OutputWindow значение WindowHandle
242     Записывает в SwapChainDesc.Windowed значение !bIsFullscreen
244     Записывает в SwapChainDesc.SwapEffect значение GSwapEffect
245     Записывает в SwapChainDesc.Flags значение GSwapChainFlags
247     Объявляет — HRESULT CreateSwapChainResult = DXGISwapchainProvider ? DXGISwapchainProvider->CreateSwapChain(D3DRHI->GetFactory(), D3DRHI->GetDevice(), &SwapChainDesc, SwapChain.GetInitReference()) : D3DRHI->GetFactory()->CreateSwapChain(D3DRHI->GetDevice(), &SwapChainDesc, SwapChain.GetInitReference());
250     Если (CreateSwapChainResult == E_INVALIDARG)
252       Объявляет — const TCHAR* D3DFormatString = UE::DXGIUtilities::GetFormatString(SwapChainDesc.BufferDesc.Format);
254       Вызывает UE_LOGF(LogD3D11RHI, Error, "CreateSwapChain failed with E_INVALIDARG: \n" " Size:%ix%i Format:%ls(0x%08X) \n" " Windowed:%i SwapEffect:%i Flags: 0x%08X", SwapChainDesc.BufferDesc.Width, SwapChainDesc.BufferDesc.Height, D3DFormatString, SwapChainDesc.BufferDesc.Format, SwapChainDesc.Windowed, SwapChainDesc.SwapEffect, SwapChainDesc.Flags)
260       Объявляет — UINT FormatSupport = 0;
261       Объявляет — HRESULT FormatSupportResult = D3DRHI->GetDevice()->CheckFormatSupport(SwapChainDesc.BufferDesc.Format, &FormatSupport);
262       Если (SUCCEEDED(FormatSupportResult))
264         Вызывает UE_LOGF(LogD3D11RHI, Error, "CheckFormatSupport(%ls): 0x%08x", D3DFormatString, FormatSupport)
266       Иначе
268         Вызывает UE_LOGF(LogD3D11RHI, Error, "CheckFormatSupport(%ls) failed: 0x%08x", D3DFormatString, FormatSupportResult)
272     Вызывает VERIFYD3D11RESULT_EX(CreateSwapChainResult, D3DRHI->GetDevice())
276   Вызывает D3DRHI->GetFactory()->MakeWindowAssociation(WindowHandle,DXGI_MWA_NO_WINDOW_CHANGES)
279 Записывает в BackBuffer значение GetSwapChainSurface(D3DRHI, PixelFormat, SizeX, SizeY, SwapChain)
283 Вызывает ::PostMessageW( WindowHandle, WM_PAINT, 0, 0 )
```

<a id="sym-1604386"></a>

## GetDXGIColorSpaceString

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 286 · function

```
const FString GetDXGIColorSpaceString(DXGI_COLOR_SPACE_TYPE ColorSpace)
```

AST · строки 286–303

```
288 Выбор ветви — switch (ColorSpace)
290   Ветка DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
291     Возвращает TEXT("RGB_FULL_G22_NONE_P709")
292   Ветка DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709
293     Возвращает TEXT("RGB_FULL_G10_NONE_P709")
294   Ветка DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
295     Возвращает TEXT("RGB_FULL_G2084_NONE_P2020")
296   Ветка DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P2020
297     Возвращает TEXT("RGB_FULL_G22_NONE_P2020")
298   Ветка default
299     Выходит из ближайшего цикла или switch — break;
302 Возвращает FString::FromInt(ColorSpace)
```

<a id="sym-1604387"></a>

## EnsureColorSpace

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 305 · function

```
void EnsureColorSpace(IDXGISwapChain * SwapChain,DXGI_COLOR_SPACE_TYPE NewColorSpace)
```

AST · строки 305–332

```
307 Если (SwapChain == nullptr)
309   Завершает вызов без значения
312 Объявляет — TRefCountPtr<IDXGISwapChain3> swapChain3;
313 Если (FAILED(SwapChain->QueryInterface(IID_PPV_ARGS(swapChain3.GetInitReference()))))
315   Завершает вызов без значения
319 Объявляет — UINT ColorSpaceSupport = 0;
320 Объявляет — HRESULT hr = swapChain3->CheckColorSpaceSupport(NewColorSpace, &ColorSpaceSupport);
321 Объявляет — FString ColorSpaceName = GetDXGIColorSpaceString(NewColorSpace);
322 Если (SUCCEEDED(hr) && (ColorSpaceSupport & DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT))
324   Вызывает swapChain3->SetColorSpace1(NewColorSpace)
325   Вызывает UE_LOGF(LogD3D11RHI, Verbose, "Setting color space on swap chain: %ls", *ColorSpaceName)
327 Иначе
329   Вызывает UE_LOGF(LogD3D11RHI, Error, "Warning: unable to set color space %ls to the swapchain: verify EDisplayOutputFormat / swapchain format", *ColorSpaceName)
```

<a id="sym-1604388"></a>

## EnsureColorSpace

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 334 · function

```
void EnsureColorSpace(IDXGISwapChain * SwapChain,EDisplayColorGamut DisplayGamut,EDisplayOutputFormat OutputDevice,EPixelFormat PixelFormat)
```

AST · строки 334–366

```
336 Объявляет — DXGI_COLOR_SPACE_TYPE NewColorSpace = DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709;
337 Объявляет — const bool bPrimaries2020 = (DisplayGamut == EDisplayColorGamut::Rec2020_D65);
340 Выбор ветви — switch (OutputDevice)
343   Ветка EDisplayOutputFormat::SDR_sRGB
344   Ветка EDisplayOutputFormat::SDR_Rec709
345     Записывает в NewColorSpace значение bPrimaries2020 ? DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P2020 : DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
346     Выходит из ближайшего цикла или switch — break;
349   Ветка EDisplayOutputFormat::HDR_ACES_1000nit_ST2084
350   Ветка EDisplayOutputFormat::HDR_ACES_2000nit_ST2084
351     Записывает в NewColorSpace значение DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
352     Вызывает ensure(PixelFormat == PF_A2B10G10R10)
353     Выходит из ближайшего цикла или switch — break;
356   Ветка EDisplayOutputFormat::HDR_ACES_1000nit_ScRGB
357   Ветка EDisplayOutputFormat::HDR_ACES_2000nit_ScRGB
360     Записывает в NewColorSpace значение DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709
361     Вызывает ensure(PixelFormat == PF_FloatRGBA)
362     Выходит из ближайшего цикла или switch — break;
365 Вызывает EnsureColorSpace(SwapChain, NewColorSpace)
```

<a id="sym-1604389"></a>

## FD3D11Viewport::CheckHDRMonitorStatus

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 369 · function

```
void FD3D11Viewport::CheckHDRMonitorStatus()
```

AST · строки 369–371

```
370 Пустое тело функции.
```

<a id="sym-1604390"></a>

## FD3D11Viewport::EnableHDR

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 373 · function

```
void FD3D11Viewport::EnableHDR()
```

AST · строки 373–380

```
375 Если ( GRHISupportsHDROutput && IsHDREnabled() )
378   Вызывает EnsureColorSpace(SwapChain, DisplayColorGamut, DisplayOutputFormat, PixelFormat)
```

<a id="sym-1604391"></a>

## FD3D11Viewport::ShutdownHDR

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 382 · function

```
void FD3D11Viewport::ShutdownHDR()
```

AST · строки 382–397

```
386 Если (PixelFormat == PF_FloatRGBA)
390   Вызывает EnsureColorSpace(SwapChain, DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709)
392 Иначе
395   Вызывает EnsureColorSpace(SwapChain, EDisplayColorGamut::sRGB_D65, EDisplayOutputFormat::SDR_sRGB, PixelFormat)
```

<a id="sym-1604392"></a>

## FD3D11Viewport::ConditionalResetSwapChain

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 399 · function

```
void FD3D11Viewport::ConditionalResetSwapChain(bool bIgnoreFocus)
```

AST · строки 399–415

```
401 Объявляет — uint32 Valid = ValidState;
402 Если (0 != (Valid & VIEWPORT_INVALID))
404   Если (0 != (Valid & VIEWPORT_FULLSCREEN_LOST))
406     Вызывает FlushRenderingCommands()
407     Обновляет ValidState операцией &= с ~(VIEWPORT_FULLSCREEN_LOST)
408     Вызывает Resize(SizeX, SizeY, false, PixelFormat)
410   Иначе
412     Вызывает ResetSwapChainInternal(bIgnoreFocus)
```

<a id="sym-1604393"></a>

## FD3D11Viewport::ResetSwapChainInternal

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 417 · function

```
void FD3D11Viewport::ResetSwapChainInternal(bool bIgnoreFocus)
```

AST · строки 417–443

```
419 Если (0 != (ValidState & VIEWPORT_INVALID))
422   Объявляет — HWND FocusWindow = ::GetFocus();
423   Объявляет — const bool bIsFocused = FocusWindow == WindowHandle;
424   Объявляет — const bool bIsIconic = !!::IsIconic(WindowHandle);
425   Если (bIgnoreFocus || (bIsFocused && !bIsIconic))
427     Вызывает FlushRenderingCommands()
430     Объявляет — bool bNeedsForcedDisplay = bIsFullscreen && (bForcedFullscreenDisplay || PixelFormat == PF_FloatRGBA);
431     Объявляет — HRESULT Result = SwapChain->SetFullscreenState(bIsFullscreen, bNeedsForcedDisplay ? ForcedFullscreenOutput : nullptr);
433     Если (SUCCEEDED(Result))
435       Обновляет ValidState операцией &= с ~(VIEWPORT_INVALID)
437     Иначе
437       Если (Result != DXGI_ERROR_NOT_CURRENTLY_AVAILABLE && Result != DXGI_STATUS_MODE_CHANGE_IN_PROGRESS)
439         Вызывает UE_LOGF(LogD3D11RHI, Error, "IDXGISwapChain::SetFullscreenState returned %08x, unknown error status.", Result)
```

<a id="sym-1604394"></a>

## FD3D11DynamicRHI::RHIGetDisplaysInformation

Source/Runtime/Windows/D3D11RHI/Private/Windows/WindowsD3D11Viewport.cpp, строка 445 · function

```
void FD3D11DynamicRHI::RHIGetDisplaysInformation(FDisplayInformationArray & OutDisplayInformation)
```

Передаёт управление OutDisplayInformation.Append с аргументами DisplayList. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает OutDisplayInformation.Append(DisplayList)
```

<a id="sym-1604395"></a>

## FD3D11ConstantBuffer::FD3D11ConstantBuffer

Source/Runtime/Windows/D3D11RHI/Public/D3D11ConstantBuffer.h, строка 36 · prototype

```
FD3D11ConstantBuffer::FD3D11ConstantBuffer(FD3D11DynamicRHI * InD3DRHI)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603762)

Комментарий исходника

```
New circular buffer system for faster constant uploads.  Avoids CopyResource and speeds things up considerably
```

<a id="sym-1604396"></a>

## FD3D11ConstantBuffer::~FD3D11ConstantBuffer

Source/Runtime/Windows/D3D11RHI/Public/D3D11ConstantBuffer.h, строка 37 · prototype

```
FD3D11ConstantBuffer::~FD3D11ConstantBuffer()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603763)

<a id="sym-1604397"></a>

## FD3D11ConstantBuffer::InitRHI

Source/Runtime/Windows/D3D11RHI/Public/D3D11ConstantBuffer.h, строка 40 · prototype

```
void FD3D11ConstantBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603764)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1604398"></a>

## FD3D11ConstantBuffer::ReleaseRHI

Source/Runtime/Windows/D3D11RHI/Public/D3D11ConstantBuffer.h, строка 41 · prototype

```
void FD3D11ConstantBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603765)

<a id="sym-1604399"></a>

## FD3D11ConstantBuffer::GetMaxSize

Source/Runtime/Windows/D3D11RHI/Public/D3D11ConstantBuffer.h, строка 43 · function

```
uint32 FD3D11ConstantBuffer::GetMaxSize()
```

AST · строки 43–43

```
43 Возвращает (uint32)Align(MAX_GLOBAL_CONSTANT_BUFFER_BYTE_SIZE, 16)
```

<a id="sym-1604400"></a>

## FD3D11ConstantBuffer::UpdateConstant

Source/Runtime/Windows/D3D11RHI/Public/D3D11ConstantBuffer.h, строка 51 · function

```
void FD3D11ConstantBuffer::UpdateConstant(const uint8 * Data,uint16 Offset,uint16 InSize)
```

AST · строки 51–57

```
54 Вызывает check((uint32)Offset + (uint32)InSize <= GetMaxSize())
55 Вызывает FMemory::Memcpy(ShadowData+Offset, Data, InSize)
56 Записывает в CurrentUpdateSize значение FMath::Max((uint32)(Offset + InSize), CurrentUpdateSize)
```

<a id="sym-1604401"></a>

## FD3D11VertexDeclaration::FD3D11VertexDeclaration

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 35 · function

```
FD3D11VertexDeclaration::FD3D11VertexDeclaration(const FD3D11VertexElements & InElements,const uint16 * InStrides)
```

AST · строки 35–39

```
36 Инициализирует — : VertexElements(InElements)
38 Вызывает FMemory::Memcpy(StreamStrides, InStrides, sizeof(StreamStrides))
```

<a id="sym-1604402"></a>

## FD3D11BoundShaderState::FD3D11BoundShaderState

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 112 · prototype

```
FD3D11BoundShaderState::FD3D11BoundShaderState(FRHIVertexDeclaration * InVertexDeclarationRHI,FRHIVertexShader * InVertexShaderRHI,FRHIPixelShader * InPixelShaderRHI,FRHIGeometryShader * InGeometryShaderRHI,ID3D11Device * Direct3DDevice)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604131)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1604403"></a>

## FD3D11BoundShaderState::~FD3D11BoundShaderState

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 120 · prototype

```
FD3D11BoundShaderState::~FD3D11BoundShaderState()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604132)

<a id="sym-1604404"></a>

## FD3D11BoundShaderState::GetVertexShader

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 125 · function

```
FD3D11VertexShader * FD3D11BoundShaderState::GetVertexShader() const
```

AST · строки 125–125

```
125 Возвращает (FD3D11VertexShader*)CacheLink.GetVertexShader()
```

<a id="sym-1604405"></a>

## FD3D11BoundShaderState::GetPixelShader

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 126 · function

```
FD3D11PixelShader * FD3D11BoundShaderState::GetPixelShader() const
```

AST · строки 126–126

```
126 Возвращает (FD3D11PixelShader*)CacheLink.GetPixelShader()
```

<a id="sym-1604406"></a>

## FD3D11BoundShaderState::GetGeometryShader

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 127 · function

```
FD3D11GeometryShader * FD3D11BoundShaderState::GetGeometryShader() const
```

AST · строки 127–127

```
127 Возвращает (FD3D11GeometryShader*)CacheLink.GetGeometryShader()
```

<a id="sym-1604407"></a>

## FD3D11ViewableResource::~FD3D11ViewableResource

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 134 · function

```
FD3D11ViewableResource::~FD3D11ViewableResource()
```

AST · строки 134–137

```
136 Вызывает checkf(!HasLinkedViews(), TEXT("All linked views must have been removed before the underlying resource can be deleted."))
```

<a id="sym-1604408"></a>

## FD3D11ViewableResource::HasLinkedViews

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 139 · function

```
bool FD3D11ViewableResource::HasLinkedViews() const
```

Результат определяет оператор != для левого операнда LinkedViews и правого операнда nullptr.

AST · строки 139–142

```
141 Возвращает LinkedViews != nullptr
```

<a id="sym-1604409"></a>

## FD3D11ViewableResource::UpdateLinkedViews

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 144 · prototype

```
void FD3D11ViewableResource::UpdateLinkedViews()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604117)

<a id="sym-1604410"></a>

## FD3D11Texture::FD3D11Texture

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 156 · prototype

```
FD3D11Texture::FD3D11Texture(const FRHITextureCreateDesc & InDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604238)

<a id="sym-1604411"></a>

## FD3D11Texture::FinalizeCreation

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 157 · prototype

```
void FD3D11Texture::FinalizeCreation(ID3D11Resource * InResource,ID3D11ShaderResourceView * InShaderResourceView,int32 InRTVArraySize,bool bInCreatedRTVsPerSlice,TConstArrayView<TRefCountPtr<ID3D11RenderTargetView>> InRenderTargetViews,TConstArrayView<TRefCountPtr<ID3D11DepthStencilView>> InDepthStencilViews)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604239)

<a id="sym-1604412"></a>

## FD3D11Texture::FD3D11Texture

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 166 · function

```
FD3D11Texture::FD3D11Texture(const FRHITextureCreateDesc & InDesc,ID3D11Resource * InResource,ID3D11ShaderResourceView * InShaderResourceView,int32 InRTVArraySize,bool bInCreatedRTVsPerSlice,TConstArrayView<TRefCountPtr<ID3D11RenderTargetView>> InRenderTargetViews,TConstArrayView<TRefCountPtr<ID3D11DepthStencilView>> InDepthStencilViews)
```

AST · строки 166–177

```
174 Инициализирует — : FD3D11Texture(InDesc)
176 Вызывает FinalizeCreation(InResource, InShaderResourceView, InRTVArraySize, bInCreatedRTVsPerSlice, InRenderTargetViews, InDepthStencilViews)
```

<a id="sym-1604413"></a>

## FD3D11Texture::FD3D11Texture

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 180 · prototype

```
FD3D11Texture::FD3D11Texture(FD3D11Texture const & Other,const FString & Name,EAliasResourceParam)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604240)

<a id="sym-1604414"></a>

## FD3D11Texture::AliasResource

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 181 · prototype

```
void FD3D11Texture::AliasResource(FD3D11Texture const & Other)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604242)

<a id="sym-1604415"></a>

## FD3D11Texture::~FD3D11Texture

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 183 · prototype

```
FD3D11Texture::~FD3D11Texture()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604241)

<a id="sym-1604416"></a>

## FD3D11Texture::GetMemorySize

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 185 · function

```
uint64 FD3D11Texture::GetMemorySize() const
```

AST · строки 185–188

```
187 Возвращает RHICalcTexturePlatformSize(GetDesc()).Size
```

<a id="sym-1604417"></a>

## FD3D11Texture::GetResource

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 191 · function

```
ID3D11Resource * FD3D11Texture::GetResource() const
```

AST · строки 191–191

```
191 Возвращает Resource
```

<a id="sym-1604418"></a>

## FD3D11Texture::GetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 192 · function

```
ID3D11ShaderResourceView * FD3D11Texture::GetShaderResourceView() const
```

AST · строки 192–192

```
192 Возвращает ShaderResourceView
```

<a id="sym-1604419"></a>

## FD3D11Texture::IsCubemap

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 194 · function

```
bool FD3D11Texture::IsCubemap() const
```

AST · строки 194–198

```
196 Объявляет — FRHITextureDesc const& Desc = GetDesc();
197 Возвращает Desc.Dimension == ETextureDimension::TextureCube || Desc.Dimension == ETextureDimension::TextureCubeArray
```

<a id="sym-1604420"></a>

## FD3D11Texture::GetD3D11Texture2D

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 200 · function

```
ID3D11Texture2D * FD3D11Texture::GetD3D11Texture2D() const
```

AST · строки 200–209

```
202 Вызывает check(Resource)
203 Вызывает check(GetDesc().Dimension == ETextureDimension::Texture2D || GetDesc().Dimension == ETextureDimension::Texture2DArray || GetDesc().Dimension == ETextureDimension::TextureCube || GetDesc().Dimension == ETextureDimension::TextureCubeArray)
208 Возвращает static_cast<ID3D11Texture2D*>(Resource.GetReference())
```

<a id="sym-1604421"></a>

## FD3D11Texture::GetD3D11Texture3D

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 211 · function

```
ID3D11Texture3D * FD3D11Texture::GetD3D11Texture3D() const
```

AST · строки 211–217

```
213 Вызывает check(Resource)
214 Вызывает check(GetDesc().Dimension == ETextureDimension::Texture3D)
216 Возвращает static_cast<ID3D11Texture3D*>(Resource.GetReference())
```

<a id="sym-1604422"></a>

## FD3D11Texture::IsTexture3D

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 219 · function

```
bool FD3D11Texture::IsTexture3D() const
```

AST · строки 219–222

```
221 Возвращает GetDesc().Dimension == ETextureDimension::Texture3D
```

<a id="sym-1604423"></a>

## FD3D11Texture::GetNativeResource

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 224 · function

```
void * FD3D11Texture::GetNativeResource() const
```

Возвращает результат GetResource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает GetResource()
```

<a id="sym-1604424"></a>

## FD3D11Texture::GetNativeShaderResourceView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 229 · function

```
void * FD3D11Texture::GetNativeShaderResourceView() const
```

Возвращает результат GetShaderResourceView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает GetShaderResourceView()
```

<a id="sym-1604425"></a>

## FD3D11Texture::GetTextureBaseRHI

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 234 · function

```
void * FD3D11Texture::GetTextureBaseRHI()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 234–237

```
236 Возвращает this
```

<a id="sym-1604426"></a>

## FD3D11Texture::SetIHVResourceHandle

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 239 · function

```
void FD3D11Texture::SetIHVResourceHandle(void * InHandle)
```

Выполняет присваивание IHVResourceHandle из InHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в IHVResourceHandle значение InHandle
```

<a id="sym-1604427"></a>

## FD3D11Texture::GetIHVResourceHandle

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 244 · function

```
void * FD3D11Texture::GetIHVResourceHandle() const
```

AST · строки 244–247

```
246 Возвращает IHVResourceHandle
```

<a id="sym-1604428"></a>

## FD3D11Texture::GetRenderTargetView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 253 · function

```
ID3D11RenderTargetView * FD3D11Texture::GetRenderTargetView(int32 MipIndex,int32 ArraySliceIndex) const
```

AST · строки 253–273

```
255 Объявляет — int32 ArrayIndex = MipIndex;
257 Если (bCreatedRTVsPerSlice)
259   Вызывает check(ArraySliceIndex >= 0)
260   Записывает в ArrayIndex значение MipIndex * RTVArraySize + ArraySliceIndex
262 Иначе
265   Вызывает check(ArraySliceIndex == -1 || ArraySliceIndex == 0)
268 Если ((uint32)ArrayIndex < (uint32)RenderTargetViews.Num())
270   Возвращает RenderTargetViews[ArrayIndex]
272 Возвращает 0
```

<a id="sym-1604429"></a>

## FD3D11Texture::GetDepthStencilView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 275 · function

```
ID3D11DepthStencilView * FD3D11Texture::GetDepthStencilView(FExclusiveDepthStencil AccessType) const
```

AST · строки 275–278

```
277 Возвращает DepthStencilViews[AccessType.GetIndex()]
```

<a id="sym-1604430"></a>

## FD3D11Texture::GetResourceInfo

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 281 · function

```
bool FD3D11Texture::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

AST · строки 281–288

```
283 Записывает в OutResourceInfo значение FRHIResourceInfo{}
284 Записывает в OutResourceInfo.Name значение GetName()
285 Записывает в OutResourceInfo.Type значение GetType()
286 Записывает в OutResourceInfo.VRamAllocation.AllocationSize значение GetMemorySize()
287 Возвращает true
```

<a id="sym-1604431"></a>

## FD3D11Texture::Lock

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 295 · prototype

```
FRHILockTextureResult FD3D11Texture::Lock(FD3D11DynamicRHI * D3DRHI,const FRHILockTextureArgs & Arguments,bool bForceLockDeferred)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604222)

Комментарий исходника

```
Locks one of the texture's mip-maps.
@return A pointer to the specified texture data.
```

<a id="sym-1604432"></a>

## FD3D11Texture::Unlock

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 298 · prototype

```
void FD3D11Texture::Unlock(FD3D11DynamicRHI * D3DRHI,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604224)

Комментарий исходника

```
Unlocks a previously locked mip-map.
```

<a id="sym-1604433"></a>

## FD3D11RenderQuery::FD3D11RenderQuery

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 347 · prototype

```
FD3D11RenderQuery::FD3D11RenderQuery(EType Type)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603797)

<a id="sym-1604434"></a>

## FD3D11RenderQuery::~FD3D11RenderQuery

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 348 · prototype

```
FD3D11RenderQuery::~FD3D11RenderQuery()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603798)

<a id="sym-1604435"></a>

## FD3D11RenderQuery::CacheResult

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 350 · prototype

```
bool FD3D11RenderQuery::CacheResult(class FD3D11DynamicRHI & RHI,bool bWait)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603806)

<a id="sym-1604436"></a>

## FD3D11RenderQuery::Begin

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 352 · prototype

```
void FD3D11RenderQuery::Begin(ID3D11DeviceContext * Context)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603799)

<a id="sym-1604437"></a>

## FD3D11RenderQuery::End

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 353 · prototype

```
void FD3D11RenderQuery::End(ID3D11DeviceContext * Context,uint64 * Target)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603800)

<a id="sym-1604438"></a>

## FD3D11RenderQuery::IsLinked

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 355 · function

```
bool FD3D11RenderQuery::IsLinked() const
```

Результат определяет оператор != для левого операнда Prev и правого операнда nullptr.

AST · строки 355–355

```
355 Возвращает Prev != nullptr
```

<a id="sym-1604439"></a>

## FD3D11RenderQuery::Link

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 358 · prototype

```
void FD3D11RenderQuery::Link()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603807)

<a id="sym-1604440"></a>

## FD3D11RenderQuery::Unlink

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 359 · prototype

```
void FD3D11RenderQuery::Unlink()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603808)

<a id="sym-1604441"></a>

## FD3D11RenderQuery_RHI::FD3D11RenderQuery_RHI

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 368 · function

```
FD3D11RenderQuery_RHI::FD3D11RenderQuery_RHI(EType Type)
```

AST · строки 368–370

```
369 Инициализирует — : FD3D11RenderQuery(Type)
370 Пустое тело функции.
```

<a id="sym-1604442"></a>

## FRingAllocation::FRingAllocation

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 384 · function

```
FRingAllocation::FRingAllocation()
```

AST · строки 384–384

```
384 Инициализирует — : Buffer(NULL)
384 Пустое тело функции.
```

<a id="sym-1604443"></a>

## FRingAllocation::IsValid

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 385 · function

```
bool FRingAllocation::IsValid() const
```

Результат определяет оператор != для левого операнда Buffer и правого операнда NULL.

AST · строки 385–385

```
385 Возвращает Buffer != NULL
```

<a id="sym-1604444"></a>

## FD3D11UniformBuffer::FD3D11UniformBuffer

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 400 · function

```
FD3D11UniformBuffer::FD3D11UniformBuffer(class FD3D11DynamicRHI * InD3D11RHI,const FRHIUniformBufferLayout * InLayout,ID3D11Buffer * InResource,const FRingAllocation & InRingAllocation,bool bInAllocatedFromPool)
```

AST · строки 400–406

```
401 Инициализирует — : FRHIUniformBuffer(InLayout) , Resource(InResource) , RingAllocation(InRingAllocation) , D3D11RHI(InD3D11RHI) , bAllocatedFromPool(bInAllocatedFromPool)
406 Пустое тело функции.
```

<a id="sym-1604445"></a>

## FD3D11UniformBuffer::~FD3D11UniformBuffer

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 408 · prototype

```
FD3D11UniformBuffer::~FD3D11UniformBuffer()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604267)

<a id="sym-1604446"></a>

## FD3D11UniformBuffer::GetResourceTable

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 412 · function

```
TArray<TRefCountPtr<FRHIResource>> & FD3D11UniformBuffer::GetResourceTable()
```

Границы Ctags · строки 412–412

```
412 Возвращает ResourceTable
```

<a id="sym-1604447"></a>

## FD3D11Buffer::FD3D11Buffer

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 426 · function

```
FD3D11Buffer::FD3D11Buffer(ID3D11Buffer * InResource,const FRHIBufferCreateDesc & InCreateDesc)
```

AST · строки 426–429

```
427 Инициализирует — : FRHIBuffer(InCreateDesc) , Resource(InResource)
429 Пустое тело функции.
```

<a id="sym-1604448"></a>

## FD3D11Buffer::GetResourceInfo

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 433 · function

```
bool FD3D11Buffer::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

AST · строки 433–440

```
435 Записывает в OutResourceInfo значение FRHIResourceInfo{}
436 Записывает в OutResourceInfo.Name значение GetName()
437 Записывает в OutResourceInfo.Type значение GetType()
438 Записывает в OutResourceInfo.VRamAllocation.AllocationSize значение GetSize()
439 Возвращает true
```

<a id="sym-1604449"></a>

## FD3D11Buffer::~FD3D11Buffer

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 443 · prototype

```
FD3D11Buffer::~FD3D11Buffer()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603662)

<a id="sym-1604450"></a>

## FD3D11Buffer::TakeOwnership

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 445 · prototype

```
void FD3D11Buffer::TakeOwnership(FD3D11Buffer & Other)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603663)

<a id="sym-1604451"></a>

## FD3D11Buffer::ReleaseOwnership

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 446 · prototype

```
void FD3D11Buffer::ReleaseOwnership()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603664)

<a id="sym-1604452"></a>

## FD3D11Buffer::GetResource

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 448 · function

```
ID3D11Resource * FD3D11Buffer::GetResource() const
```

Возвращает результат Resource.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает Resource.GetReference()
```

<a id="sym-1604453"></a>

## FD3D11StagingBuffer::FD3D11StagingBuffer

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 458 · function

```
FD3D11StagingBuffer::FD3D11StagingBuffer()
```

AST · строки 458–460

```
459 Инициализирует — : FRHIStagingBuffer()
460 Пустое тело функции.
```

<a id="sym-1604454"></a>

## FD3D11StagingBuffer::Lock

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 464 · prototype

```
void * FD3D11StagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603745)

<a id="sym-1604455"></a>

## FD3D11StagingBuffer::Unlock

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 465 · prototype

```
void FD3D11StagingBuffer::Unlock()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603746)

<a id="sym-1604456"></a>

## FD3D11StagingBuffer::GetGPUSizeBytes

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 466 · function

```
uint64 FD3D11StagingBuffer::GetGPUSizeBytes() const
```

AST · строки 466–466

```
466 Возвращает ShadowBufferSize
```

<a id="sym-1604457"></a>

## FD3D11Sync::FD3D11Sync

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 482 · prototype

```
FD3D11Sync::FD3D11Sync()
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1604458"></a>

## FD3D11Sync::FD3D11Sync

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 483 · function

```
FD3D11Sync::FD3D11Sync(FGraphEventRef && Event,TRefCountPtr<ID3D11Query> && Query)
```

AST · строки 483–487

```
484 Инициализирует — : Event(MoveTemp(Event)) , Query(MoveTemp(Query))
486 Пустое тело функции.
```

<a id="sym-1604459"></a>

## FD3D11Sync::EnqueueSync

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 492 · prototype

```
void FD3D11Sync::EnqueueSync(FGraphEventRef Event)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603750)

<a id="sym-1604460"></a>

## FD3D11Sync::PollSyncsUntil

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 494 · prototype

```
void FD3D11Sync::PollSyncsUntil(FGraphEvent * Target)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603751)

<a id="sym-1604461"></a>

## FD3D11Sync::PollSyncs

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 496 · function

```
void FD3D11Sync::PollSyncs()
```

Передаёт управление PollSyncsUntil с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает PollSyncsUntil(nullptr)
```

<a id="sym-1604462"></a>

## FD3D11GPUFence::FD3D11GPUFence

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 508 · prototype

```
FD3D11GPUFence::FD3D11GPUFence(FName InName)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603752)

<a id="sym-1604463"></a>

## FD3D11GPUFence::Clear

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 510 · prototype

```
void FD3D11GPUFence::Clear()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603753)

<a id="sym-1604464"></a>

## FD3D11GPUFence::Poll

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 511 · prototype

```
bool FD3D11GPUFence::Poll() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603754)

<a id="sym-1604465"></a>

## FD3D11GPUFence::Wait

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 512 · prototype

```
void FD3D11GPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603755)

<a id="sym-1604466"></a>

## FD3D11GPUFence::WriteGPUFence_TopOfPipe

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 514 · prototype

```
void FD3D11GPUFence::WriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603757)

<a id="sym-1604467"></a>

## D3D11BufferStats::UpdateUniformBufferStats

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 519 · prototype

```
void D3D11BufferStats::UpdateUniformBufferStats(ID3D11Buffer * Buffer,int64 BufferSize,bool bAllocating)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603833)

<a id="sym-1604468"></a>

## D3D11BufferStats::UpdateBufferStats

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 520 · prototype

```
void D3D11BufferStats::UpdateBufferStats(FD3D11Buffer & Buffer,bool bAllocating)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603834)

<a id="sym-1604469"></a>

## FD3D11View::~FD3D11View

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 526 · function

```
FD3D11View::~FD3D11View()
```

Передаёт управление Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает Unlink()
```

<a id="sym-1604470"></a>

## FD3D11View::UpdateView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 531 · prototype

```
void FD3D11View::UpdateView()
```

Явное объявление · строки 531–531

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604471"></a>

## FD3D11ShaderResourceView::FD3D11ShaderResourceView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 540 · prototype

```
FD3D11ShaderResourceView::FD3D11ShaderResourceView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604118)

<a id="sym-1604472"></a>

## FD3D11ShaderResourceView::GetBaseResource

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 541 · prototype

```
FD3D11ViewableResource * FD3D11ShaderResourceView::GetBaseResource() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604121)

<a id="sym-1604473"></a>

## FD3D11ShaderResourceView::UpdateView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 543 · prototype

```
void FD3D11ShaderResourceView::UpdateView()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604120)

<a id="sym-1604474"></a>

## FD3D11UnorderedAccessView::FD3D11UnorderedAccessView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 552 · prototype

```
FD3D11UnorderedAccessView::FD3D11UnorderedAccessView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604247)

<a id="sym-1604475"></a>

## FD3D11UnorderedAccessView::GetBaseResource

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 553 · prototype

```
FD3D11ViewableResource * FD3D11UnorderedAccessView::GetBaseResource() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604250)

<a id="sym-1604476"></a>

## FD3D11UnorderedAccessView::UpdateView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Resources.h, строка 555 · prototype

```
void FD3D11UnorderedAccessView::UpdateView()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604249)

<a id="sym-1604477"></a>

## SetD3D11ObjectName

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 24 · prototype

```
void SetD3D11ObjectName(ID3D11DeviceChild * Object,FAnsiStringView Name)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604269)

<a id="sym-1604478"></a>

## SetD3D11ObjectName

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 25 · prototype

```
void SetD3D11ObjectName(ID3D11DeviceChild * Object,FStringView Name)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604270)

<a id="sym-1604479"></a>

## SetD3D11ResourceName

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 26 · prototype

```
void SetD3D11ResourceName(FD3D11Texture * Texture,FStringView Name)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604271)

<a id="sym-1604480"></a>

## SetD3D11ResourceName

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 27 · prototype

```
void SetD3D11ResourceName(FD3D11Buffer * Buffer,FStringView Name)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604272)

<a id="sym-1604481"></a>

## SetD3D11ResourceName

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 28 · prototype

```
void SetD3D11ResourceName(FD3D11UnorderedAccessView * UAV,FStringView Name)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604273)

<a id="sym-1604482"></a>

## VerifyD3D11ResultNoExit

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 37 · prototype

```
void VerifyD3D11ResultNoExit(HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604280)

Комментарий исходника

```
Checks that the given result isn't a failure.  If it is, the application does not exit and only logs an appropriate error message.
@param	Result - The result code to check.
@param	Code - The code which yielded the result.
@param	Filename - The filename of the source file containing Code.
@param	Line - The line number of Code within Filename.
```

<a id="sym-1604483"></a>

## VerifyD3D11Result

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 46 · prototype

```
void VerifyD3D11Result(HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604281)

Комментарий исходника

```
Checks that the given result isn't a failure.  If it is, the application exits with an appropriate error message.
@param	Result - The result code to check.
@param	Code - The code which yielded the result.
@param	Filename - The filename of the source file containing Code.
@param	Line - The line number of Code within Filename.
```

<a id="sym-1604484"></a>

## VerifyD3D11ShaderResult

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 57 · prototype

```
void VerifyD3D11ShaderResult(class FRHIShader * Shader,HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604282)

Комментарий исходника

```
Checks that the given result isn't a failure.  If it is, the application exits with an appropriate error message.
@param	Shader - The shader we are trying to create.
@param	Result - The result code to check.
@param	Code - The code which yielded the result.
@param	Filename - The filename of the source file containing Code.
@param	Line - The line number of Code within Filename.
@param	Device - The D3D device used to create the shader.
```

<a id="sym-1604485"></a>

## VerifyD3D11CreateTextureResult

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 66 · prototype

```
void VerifyD3D11CreateTextureResult(HRESULT D3DResult,int32 UEFormat,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,uint32 SizeX,uint32 SizeY,uint32 SizeZ,uint8 D3DFormat,uint32 NumMips,uint32 Flags,D3D11_USAGE Usage,uint32 CPUAccessFlags,uint32 MiscFlags,uint32 SampleCount,uint32 SampleQuality,const void * SubResPtr,uint32 SubResPitch,uint32 SubResSlicePitch,ID3D11Device * Device,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604283)

Комментарий исходника

```
Checks that the given result isn't a failure.  If it is, the application exits with an appropriate error message.
@param	Result - The result code to check
@param	Code - The code which yielded the result.
@param	Filename - The filename of the source file containing Code.
@param	Line - The line number of Code within Filename.
```

<a id="sym-1604486"></a>

## VerifyD3D11ResizeViewportResult

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 79 · prototype

```
void VerifyD3D11ResizeViewportResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,const FD3D11ResizeViewportState & OldState,const FD3D11ResizeViewportState & NewState,ID3D11Device * Device)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604284)

<a id="sym-1604487"></a>

## VerifyD3D11CreateViewResult

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 82 · prototype

```
void VerifyD3D11CreateViewResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device,FRHITexture * Texture,const D3D11_UNORDERED_ACCESS_VIEW_DESC & Desc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604286)

<a id="sym-1604488"></a>

## VerifyD3D11CreateViewResult

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 83 · prototype

```
void VerifyD3D11CreateViewResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D11Device * Device,FRHIBuffer * Buffer,const D3D11_UNORDERED_ACCESS_VIEW_DESC & Desc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604287)

<a id="sym-1604489"></a>

## VerifyComRefCount

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 100 · prototype

```
void VerifyComRefCount(IUnknown * Object,int32 ExpectedRefs,const TCHAR * Code,const TCHAR * Filename,int32 Line)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604288)

Комментарий исходника

```
Checks that a COM object has the expected number of references.
```

<a id="sym-1604490"></a>

## GetD3D11ErrorString

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 104 · prototype

```
FString GetD3D11ErrorString(HRESULT ErrorCode,ID3D11Device * Device)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604275)

Комментарий исходника

```
Returns a string for the provided error code, can include device removed information if the device is provided.
```

<a id="sym-1604491"></a>

## GetD3D11CubeFace

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 111 · function

```
uint32 GetD3D11CubeFace(ECubeFace Face)
```

AST · строки 111–129

```
113 Выбор ветви — switch(Face)
115   Ветка CubeFace_PosX
116   Ветка default
117     Возвращает 0
118   Ветка CubeFace_NegX
119     Возвращает 1
120   Ветка CubeFace_PosY
121     Возвращает 2
122   Ветка CubeFace_NegY
123     Возвращает 3
124   Ветка CubeFace_PosZ
125     Возвращает 4
126   Ветка CubeFace_NegZ
127     Возвращает 5
128 Операция — ;
```

<a id="sym-1604492"></a>

## FD3D11LockedKey::FD3D11LockedKey

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 140 · prototype

```
FD3D11LockedKey::FD3D11LockedKey()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1604493"></a>

## FD3D11LockedKey::FD3D11LockedKey

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 142 · function

```
FD3D11LockedKey::FD3D11LockedKey(ID3D11Resource * InSource,uint32 InSubresource=0)
```

AST · строки 142–145

```
143 Инициализирует — : SourceObject(InSource) , Subresource (InSubresource)
145 Пустое тело функции.
```

<a id="sym-1604494"></a>

## FD3D11LockedKey::operator ==

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 147 · function

```
bool FD3D11LockedKey::operator ==(const FD3D11LockedKey & Other) const
```

AST · строки 147–150

```
149 Возвращает SourceObject == Other.SourceObject && Subresource == Other.Subresource
```

<a id="sym-1604495"></a>

## FD3D11LockedKey::operator !=

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 152 · function

```
bool FD3D11LockedKey::operator !=(const FD3D11LockedKey & Other) const
```

AST · строки 152–155

```
154 Возвращает SourceObject != Other.SourceObject || Subresource != Other.Subresource
```

<a id="sym-1604496"></a>

## FD3D11LockedKey::GetHash

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 157 · function

```
uint32 FD3D11LockedKey::GetHash() const
```

Возвращает результат PointerHash с аргументами SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает PointerHash(SourceObject)
```

<a id="sym-1604497"></a>

## GetTypeHash

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 163 · function

```
uint32 GetTypeHash(const FD3D11LockedKey & K)
```

Возвращает результат K.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает K.GetHash()
```

<a id="sym-1604498"></a>

## FD3D11LockedData::FD3D11LockedData

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 177 · function

```
FD3D11LockedData::FD3D11LockedData()
```

AST · строки 177–181

```
178 Инициализирует — : bAllocDataWasUsed(false) , bLockDeferred(false)
180 Пустое тело функции.
```

<a id="sym-1604499"></a>

## FD3D11LockedData::AllocData

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 184 · function

```
void FD3D11LockedData::AllocData(uint32 Size)
```

AST · строки 184–188

```
186 Записывает в Data значение (uint8*)FMemory::Malloc(Size, 16)
187 Записывает в bAllocDataWasUsed значение true
```

<a id="sym-1604500"></a>

## FD3D11LockedData::SetData

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 191 · function

```
void FD3D11LockedData::SetData(void * InData)
```

AST · строки 191–194

```
193 Вызывает check(!bAllocDataWasUsed)
193 Записывает в Data значение (uint8*)InData
```

<a id="sym-1604501"></a>

## FD3D11LockedData::GetData

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 196 · function

```
uint8 * FD3D11LockedData::GetData() const
```

AST · строки 196–199

```
198 Возвращает Data
```

<a id="sym-1604502"></a>

## FD3D11LockedData::FreeData

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 202 · function

```
void FD3D11LockedData::FreeData()
```

AST · строки 202–207

```
204 Вызывает check(bAllocDataWasUsed)
205 Вызывает FMemory::Free(Data)
206 Записывает в Data значение 0
```

<a id="sym-1604503"></a>

## FD3D11BoundRenderTargets::FD3D11BoundRenderTargets

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 226 · prototype

```
FD3D11BoundRenderTargets::FD3D11BoundRenderTargets(ID3D11DeviceContext * InDeviceContext)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604289)

Комментарий исходника

```
Initialization constructor: requires the device context.
```

<a id="sym-1604504"></a>

## FD3D11BoundRenderTargets::~FD3D11BoundRenderTargets

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 229 · prototype

```
FD3D11BoundRenderTargets::~FD3D11BoundRenderTargets()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604290)

Комментарий исходника

```
Destructor.
```

<a id="sym-1604505"></a>

## FD3D11BoundRenderTargets::GetNumActiveTargets

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 232 · function

```
int32 FD3D11BoundRenderTargets::GetNumActiveTargets() const
```

AST · строки 232–232

```
232 Возвращает NumActiveTargets
```

<a id="sym-1604506"></a>

## FD3D11BoundRenderTargets::GetRenderTargetView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 233 · function

```
ID3D11RenderTargetView * FD3D11BoundRenderTargets::GetRenderTargetView(int32 TargetIndex)
```

Возвращает результат индексирования RenderTargetViews значением TargetIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RenderTargetViews.

AST · строки 233–233

```
233 Возвращает RenderTargetViews[TargetIndex]
```

<a id="sym-1604507"></a>

## FD3D11BoundRenderTargets::GetDepthStencilView

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 234 · function

```
ID3D11DepthStencilView * FD3D11BoundRenderTargets::GetDepthStencilView()
```

AST · строки 234–234

```
234 Возвращает DepthStencilView
```

<a id="sym-1604508"></a>

## FD3D11RHIGenericCommandString::TStr

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 247 · function

```
const TCHAR * FD3D11RHIGenericCommandString::TStr()
```

Возвращает результат TEXT с аргументами "FD3D11RHIGenericCommand". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает TEXT("FD3D11RHIGenericCommand")
```

<a id="sym-1604509"></a>

## TD3D11RHIGenericCommand::TD3D11RHIGenericCommand

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 259 · function

```
TD3D11RHIGenericCommand::TD3D11RHIGenericCommand(JobType && InRHIJob)
```

AST · строки 259–261

```
260 Инициализирует — : RHIJob(Forward<JobType>(InRHIJob))
261 Пустое тело функции.
```

<a id="sym-1604510"></a>

## TD3D11RHIGenericCommand::Execute

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 263 · function

```
void TD3D11RHIGenericCommand::Execute(FRHICommandListBase & RHICmdList)
```

Передаёт управление RHIJob без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает RHIJob()
```

<a id="sym-1604511"></a>

## RunOnRHIThread

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 273 · function

```
void RunOnRHIThread(JobType && InRHIJob)
```

AST · строки 273–279

```
276 Операция — typedef TD3D11RHIGenericCommand<JobType> CmdType;
277 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
278 Операция — new (RHICmdList.AllocCommand<CmdType>()) CmdType(Forward<JobType>(InRHIJob))
```

<a id="sym-1604512"></a>

## ShouldNotEnqueueRHICommand

Source/Runtime/Windows/D3D11RHI/Public/D3D11Util.h, строка 281 · function

```
bool ShouldNotEnqueueRHICommand()
```

AST · строки 281–285

```
283 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
284 Возвращает RHICmdList.Bypass() || (IsRunningRHIInSeparateThread() && IsInRHIThread()) || (!IsRunningRHIInSeparateThread() && IsInRenderingThread())
```

<a id="sym-1604513"></a>

## FD3D11Viewport::FD3D11Viewport

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 26 · prototype

```
FD3D11Viewport::FD3D11Viewport(class FD3D11DynamicRHI * InD3DRHI,HWND InWindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InPreferredPixelFormat)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604385)

<a id="sym-1604514"></a>

## FD3D11Viewport::~FD3D11Viewport

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 27 · prototype

```
FD3D11Viewport::~FD3D11Viewport()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604318)

<a id="sym-1604515"></a>

## FD3D11Viewport::Resize

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 29 · prototype

```
void FD3D11Viewport::Resize(uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat PreferredPixelFormat)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604320)

<a id="sym-1604516"></a>

## FD3D11Viewport::ConditionalResetSwapChain

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 36 · prototype

```
void FD3D11Viewport::ConditionalResetSwapChain(bool bIgnoreFocus)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604392)

Комментарий исходника

```
If the swap chain has been invalidated by DXGI, resets the swap chain to the expected state; otherwise, does nothing.
Called once/frame by the game thread on all viewports.
@param bIgnoreFocus - Whether the reset should happen regardless of whether the window is focused.
```

<a id="sym-1604517"></a>

## FD3D11Viewport::CheckHDRMonitorStatus

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 41 · prototype

```
void FD3D11Viewport::CheckHDRMonitorStatus()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604389)

Комментарий исходника

```
Called whenever the Viewport is moved to see if it has moved between HDR or LDR monitors
```

<a id="sym-1604518"></a>

## FD3D11Viewport::Present

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 47 · prototype

```
bool FD3D11Viewport::Present(IRHICommandContext & RHICmdContext,bool bLockToVsync)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604324)

Комментарий исходника

```
Presents the swap chain. 
Returns true if Present was done by Engine.
```

<a id="sym-1604519"></a>

## FD3D11Viewport::GetSizeXY

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 50 · function

```
FIntPoint FD3D11Viewport::GetSizeXY() const
```

Возвращает результат FIntPoint с аргументами SizeX, SizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает FIntPoint(SizeX, SizeY)
```

<a id="sym-1604520"></a>

## FD3D11Viewport::GetBackBuffer

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 51 · function

```
FD3D11Texture * FD3D11Viewport::GetBackBuffer() const
```

AST · строки 51–51

```
51 Возвращает BackBuffer
```

<a id="sym-1604521"></a>

## FD3D11Viewport::WaitForFrameEventCompletion

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 53 · prototype

```
void FD3D11Viewport::WaitForFrameEventCompletion()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604328)

<a id="sym-1604522"></a>

## FD3D11Viewport::IssueFrameEvent

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 54 · prototype

```
void FD3D11Viewport::IssueFrameEvent()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604329)

<a id="sym-1604523"></a>

## FD3D11Viewport::GetSwapChain

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 56 · function

```
IDXGISwapChain * FD3D11Viewport::GetSwapChain() const
```

AST · строки 56–56

```
56 Возвращает SwapChain
```

<a id="sym-1604524"></a>

## FD3D11Viewport::GetNativeSwapChain

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 58 · prototype

```
void * FD3D11Viewport::GetNativeSwapChain() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604325)

<a id="sym-1604525"></a>

## FD3D11Viewport::GetNativeBackBufferTexture

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 59 · prototype

```
void * FD3D11Viewport::GetNativeBackBufferTexture() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604326)

<a id="sym-1604526"></a>

## FD3D11Viewport::GetNativeBackBufferRT

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 60 · prototype

```
void * FD3D11Viewport::GetNativeBackBufferRT() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604327)

<a id="sym-1604527"></a>

## FD3D11Viewport::SetCustomPresent

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 62 · function

```
void FD3D11Viewport::SetCustomPresent(FRHICustomPresent * InCustomPresent)
```

Выполняет присваивание CustomPresent из InCustomPresent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в CustomPresent значение InCustomPresent
```

<a id="sym-1604528"></a>

## FD3D11Viewport::GetCustomPresent

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 66 · function

```
FRHICustomPresent * FD3D11Viewport::GetCustomPresent() const
```

AST · строки 66–66

```
66 Возвращает CustomPresent
```

<a id="sym-1604529"></a>

## FD3D11Viewport::GetNativeWindow

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 68 · function

```
void * FD3D11Viewport::GetNativeWindow(void ** AddParam=nullptr) const
```

AST · строки 68–68

```
68 Возвращает (void*)WindowHandle
```

<a id="sym-1604530"></a>

## FD3D11Viewport::GetSwapChainSurface

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 69 · prototype

```
FD3D11Texture * FD3D11Viewport::GetSwapChainSurface(FD3D11DynamicRHI * D3DRHI,EPixelFormat PixelFormat,uint32 SizeX,uint32 SizeY,IDXGISwapChain * SwapChain)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604317)

<a id="sym-1604531"></a>

## FD3D11Viewport::GetRenderTargetFormat

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 71 · function

```
DXGI_FORMAT FD3D11Viewport::GetRenderTargetFormat(EPixelFormat PixelFormat)
```

Возвращает результат UE::DXGIUtilities::GetSwapChainFormat с аргументами PixelFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает UE::DXGIUtilities::GetSwapChainFormat(PixelFormat)
```

<a id="sym-1604532"></a>

## FD3D11Viewport::ResetSwapChainInternal

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 78 · prototype

```
void FD3D11Viewport::ResetSwapChainInternal(bool bIgnoreFocus)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604393)

<a id="sym-1604533"></a>

## FD3D11Viewport::GetSwapChainFlags

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 81 · prototype

```
uint32 FD3D11Viewport::GetSwapChainFlags()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604316)

Комментарий исходника

```
Gets the swap chain flags
```

<a id="sym-1604534"></a>

## FD3D11Viewport::PresentWithVsyncDWM

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 84 · prototype

```
void FD3D11Viewport::PresentWithVsyncDWM(IRHICommandContext & RHICmdContext)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604323)

Комментарий исходника

```
Presents the frame synchronizing with DWM.
```

<a id="sym-1604535"></a>

## FD3D11Viewport::PresentChecked

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 90 · prototype

```
bool FD3D11Viewport::PresentChecked(IRHICommandContext & RHICmdContext,int32 SyncInterval)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604322)

Комментарий исходника

```
Presents the swap chain checking the return result. 
Returns true if Present was done by Engine.
```

<a id="sym-1604536"></a>

## FD3D11Viewport::EnableHDR

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 93 · prototype

```
void FD3D11Viewport::EnableHDR()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604390)

Комментарий исходника

```
Enable HDR meta data transmission and set the necessary color space.
```

<a id="sym-1604537"></a>

## FD3D11Viewport::ShutdownHDR

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 96 · prototype

```
void FD3D11Viewport::ShutdownHDR()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604391)

Комментарий исходника

```
Disable HDR meta data transmission and set the necessary color space.
```

<a id="sym-1604538"></a>

## FD3D11Viewport::SetupDXGI_MODE_DESC

Source/Runtime/Windows/D3D11RHI/Public/D3D11Viewport.h, строка 140 · prototype

```
DXGI_MODE_DESC FD3D11Viewport::SetupDXGI_MODE_DESC() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604319)

<a id="sym-1604539"></a>

## ID3D11DynamicRHI::GetInterfaceType

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 17 · function

```
ERHIInterfaceType ID3D11DynamicRHI::GetInterfaceType() const
```

AST · строки 17–17

```
17 Возвращает ERHIInterfaceType::D3D11
```

<a id="sym-1604540"></a>

## ID3D11DynamicRHI::RHIGetDevice

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 19 · prototype

```
ID3D11Device * ID3D11DynamicRHI::RHIGetDevice() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604541"></a>

## ID3D11DynamicRHI::RHIGetDeviceContext

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 20 · prototype

```
ID3D11DeviceContext * ID3D11DynamicRHI::RHIGetDeviceContext() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604542"></a>

## ID3D11DynamicRHI::RHIGetAdapter

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 21 · prototype

```
IDXGIAdapter * ID3D11DynamicRHI::RHIGetAdapter() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604543"></a>

## ID3D11DynamicRHI::RHIGetSwapChain

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 22 · prototype

```
IDXGISwapChain * ID3D11DynamicRHI::RHIGetSwapChain(FRHIViewport * InViewport) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604544"></a>

## ID3D11DynamicRHI::RHIGetSwapChainFormat

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 23 · prototype

```
DXGI_FORMAT ID3D11DynamicRHI::RHIGetSwapChainFormat(EPixelFormat InFormat) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604545"></a>

## ID3D11DynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 25 · prototype

```
FTextureRHIRef ID3D11DynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * Resource)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604546"></a>

## ID3D11DynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 26 · prototype

```
FTextureRHIRef ID3D11DynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * Resource)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604547"></a>

## ID3D11DynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 27 · prototype

```
FTextureRHIRef ID3D11DynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D11Texture2D * Resource)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604548"></a>

## ID3D11DynamicRHI::RHIGetResource

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 29 · prototype

```
ID3D11Buffer * ID3D11DynamicRHI::RHIGetResource(FRHIBuffer * InBuffer) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604549"></a>

## ID3D11DynamicRHI::RHIGetResource

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 30 · prototype

```
ID3D11Resource * ID3D11DynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604550"></a>

## ID3D11DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 31 · prototype

```
int64 ID3D11DynamicRHI::RHIGetResourceMemorySize(FRHITexture * InTexture) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604551"></a>

## ID3D11DynamicRHI::RHIGetRenderTargetView

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 33 · prototype

```
ID3D11RenderTargetView * ID3D11DynamicRHI::RHIGetRenderTargetView(FRHITexture * InTexture,int32 InMipIndex=0,int32 InArraySliceIndex=-1) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604552"></a>

## ID3D11DynamicRHI::RHIGetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 34 · prototype

```
ID3D11ShaderResourceView * ID3D11DynamicRHI::RHIGetShaderResourceView(FRHITexture * InTexture) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604553"></a>

## ID3D11DynamicRHI::RHIVerifyResult

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 36 · prototype

```
void ID3D11DynamicRHI::RHIVerifyResult(ID3D11Device * Device,HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604554"></a>

## ID3D11DynamicRHI::RHIGetSingletonViewport

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 39 · prototype

```
FRHIViewport * ID3D11DynamicRHI::RHIGetSingletonViewport() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604555"></a>

## ID3D11DynamicRHI::RHIRegisterWork

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 42 · function

```
void ID3D11DynamicRHI::RHIRegisterWork(uint32 NumPrimitives)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1604556"></a>

## IsRHID3D11

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 47 · function

```
bool IsRHID3D11()
```

AST · строки 47–50

```
49 Возвращает GDynamicRHI != nullptr && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D11
```

<a id="sym-1604557"></a>

## GetID3D11DynamicRHI

Source/Runtime/Windows/D3D11RHI/Public/ID3D11DynamicRHI.h, строка 52 · function

```
ID3D11DynamicRHI * GetID3D11DynamicRHI()
```

AST · строки 52–56

```
54 Вызывает check(GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D11)
55 Возвращает GetDynamicRHI<ID3D11DynamicRHI>()
```

<a id="sym-1604558"></a>

## FMSGameStorePlatformFeaturesModule::SetScreenshotEnableState

Source/Runtime/Windows/MSGaming/MSGameStorePlatformFeatures/Private/MSGameStorePlatformFeatures.cpp, строка 10 · function

```
void FMSGameStorePlatformFeaturesModule::SetScreenshotEnableState(bool bEnabled)
```

AST · строки 10–20

```
12 Если (bEnabled)
14   Вызывает XAppCaptureEnableRecord()
16 Иначе
18   Вызывает XAppCaptureDisableRecord()
```

<a id="sym-1604559"></a>

## FMSGameStorePlatformFeaturesModule::GetUniqueAppId

Source/Runtime/Windows/MSGaming/MSGameStorePlatformFeatures/Private/MSGameStorePlatformFeatures.cpp, строка 23 · function

```
FString FMSGameStorePlatformFeaturesModule::GetUniqueAppId()
```

AST · строки 23–34

```
25 Объявляет — uint32_t TitleId = 0;
26 Если (SUCCEEDED(XGameGetXboxTitleId(&TitleId)))
28   Возвращает FString::Printf(TEXT("%X"), TitleId)
30 Иначе
32   Возвращает FString()
```

<a id="sym-1604560"></a>

## IMPLEMENT_MODULE

Source/Runtime/Windows/MSGaming/MSGameStorePlatformFeatures/Private/MSGameStorePlatformFeatures.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(FMSGameStorePlatformFeaturesModule,MSGameStorePlatformFeatures)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1604561"></a>

## FMSGameStorePlatformFeaturesModule::GetUniqueAppId

Source/Runtime/Windows/MSGaming/MSGameStorePlatformFeatures/Public/MSGameStorePlatformFeatures.h, строка 9 · prototype

```
FString FMSGameStorePlatformFeaturesModule::GetUniqueAppId()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604559)

<a id="sym-1604562"></a>

## FMSGameStorePlatformFeaturesModule::SetScreenshotEnableState

Source/Runtime/Windows/MSGaming/MSGameStorePlatformFeatures/Public/MSGameStorePlatformFeatures.h, строка 10 · prototype

```
void FMSGameStorePlatformFeaturesModule::SetScreenshotEnableState(bool bEnabled)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604558)

<a id="sym-1604563"></a>

## GetIntelApplicationInfo

Source/Runtime/Windows/WindowsD3D/Internal/Windows/D3DIntelExtensions.h, строка 18 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END INTCExtensionAppInfo1 GetIntelApplicationInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1604564"></a>

## EnableIntelAppDiscovery

Source/Runtime/Windows/WindowsD3D/Internal/Windows/D3DIntelExtensions.h, строка 19 · prototype

```
void EnableIntelAppDiscovery(uint32 DeviceId)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604575)

<a id="sym-1604565"></a>

## FWindowsD3D::GetExpectedGPUInfo

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 23 · prototype

```
FWindowsGPUInfo FWindowsD3D::GetExpectedGPUInfo()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604580)

<a id="sym-1604566"></a>

## FWindowsD3D::GetGPUInfoByDedicatedMemory

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 24 · prototype

```
FWindowsGPUInfo FWindowsD3D::GetGPUInfoByDedicatedMemory()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604581)

<a id="sym-1604567"></a>

## FWindowsD3D::ChooseD3D11Adapter

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 25 · prototype

```
uint64 FWindowsD3D::ChooseD3D11Adapter(uint64 DesiredAdapterLuid)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604586)

<a id="sym-1604568"></a>

## FWindowsD3D::ChooseD3D12Adapter

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 26 · prototype

```
uint64 FWindowsD3D::ChooseD3D12Adapter(uint64 DesiredAdapterLuid)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604587)

<a id="sym-1604569"></a>

## FWindowsD3D::FindCachedD3D11AdapterDevice

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 28 · prototype

```
ID3D11Device * FWindowsD3D::FindCachedD3D11AdapterDevice(uint64 AdapterLuid,int32 & FeatureLevel)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604588)

<a id="sym-1604570"></a>

## FWindowsD3D::CacheD3D11AdapterDevice

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 29 · prototype

```
void FWindowsD3D::CacheD3D11AdapterDevice(uint64 AdapterLuid,TRefCountPtr<ID3D11Device> && Device,int32 FeatureLevel)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604589)

<a id="sym-1604571"></a>

## FWindowsD3D::FindCachedD3D12AdapterDevice

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 30 · prototype

```
ID3D12Device * FWindowsD3D::FindCachedD3D12AdapterDevice(uint64 AdapterLuid)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604590)

<a id="sym-1604572"></a>

## FWindowsD3D::CacheD3D12AdapterDevice

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 31 · prototype

```
void FWindowsD3D::CacheD3D12AdapterDevice(uint64 AdapterLuid,TRefCountPtr<ID3D12Device> && Device)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604591)

<a id="sym-1604573"></a>

## FWindowsD3D::ReleaseCachedAdapterDevices

Source/Runtime/Windows/WindowsD3D/Internal/Windows/WindowsD3D.h, строка 32 · prototype

```
void FWindowsD3D::ReleaseCachedAdapterDevices()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604592)

<a id="sym-1604574"></a>

## GetIntelApplicationInfo

Source/Runtime/Windows/WindowsD3D/Private/D3DIntelExtensions.cpp, строка 10 · function

```
INTCExtensionAppInfo1 GetIntelApplicationInfo()
```

AST · строки 10–29

```
13 Объявляет — static TConsoleVariableData<int32>* CVarDisableEngineAndAppRegistration = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DisableEngineAndAppRegistration"));
15 Объявляет — INTCExtensionAppInfo1 AppInfo{};
17 Если (!(CVarDisableEngineAndAppRegistration && CVarDisableEngineAndAppRegistration->GetValueOnAnyThread() != 0))
19   Записывает в AppInfo.pApplicationName значение FApp::HasProjectName() ? FApp::GetProjectName() : TEXT("")
22   Записывает в AppInfo.pEngineName значение TEXT("Unreal Engine")
23   Записывает в AppInfo.EngineVersion.major значение FEngineVersion::Current().GetMajor()
24   Записывает в AppInfo.EngineVersion.minor значение FEngineVersion::Current().GetMinor()
25   Записывает в AppInfo.EngineVersion.patch значение FEngineVersion::Current().GetPatch()
28 Возвращает AppInfo
```

<a id="sym-1604575"></a>

## EnableIntelAppDiscovery

Source/Runtime/Windows/WindowsD3D/Private/D3DIntelExtensions.cpp, строка 31 · function

```
void EnableIntelAppDiscovery(uint32 DeviceId)
```

AST · строки 31–45

```
33 Если (SUCCEEDED(INTC_LoadExtensionsLibrary(false, 0x8086, DeviceId)))
36   Объявляет — INTCExtensionAppInfo1 AppInfo = GetIntelApplicationInfo();
39   Вызывает INTC_D3D12_SetApplicationInfo(&AppInfo)
41 Иначе
43   Вызывает UE_LOGF(LogWindows, Log, "Failed to load Intel Extensions Library (App Discovery)")
```

<a id="sym-1604576"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogD3D,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1604577"></a>

## GetPreferredGpuVendor

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 42 · function

```
ED3DGpuVendorId GetPreferredGpuVendor()
```

AST · строки 42–65

```
44 Если (FParse::Param(FCommandLine::Get(), TEXT("preferAMD")))
46   Возвращает ED3DGpuVendorId::Amd
49 Если (FParse::Param(FCommandLine::Get(), TEXT("preferIntel")))
51   Возвращает ED3DGpuVendorId::Intel
54 Если (FParse::Param(FCommandLine::Get(), TEXT("preferNvidia")))
56   Возвращает ED3DGpuVendorId::Nvidia
59 Если (FParse::Param(FCommandLine::Get(), TEXT("preferMS")) || FParse::Param(FCommandLine::Get(), TEXT("preferMicrosoft")))
61   Возвращает ED3DGpuVendorId::Microsoft
64 Возвращает ED3DGpuVendorId::Unknown
```

<a id="sym-1604578"></a>

## ConvertToGpuVendorId

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 67 · function

```
ED3DGpuVendorId ConvertToGpuVendorId(uint32 VendorId)
```

AST · строки 67–95

```
69 Выбор ветви — switch ((ED3DGpuVendorId)VendorId)
71   Ветка ED3DGpuVendorId::NotQueried
72     Возвращает ED3DGpuVendorId::NotQueried
74   Ветка ED3DGpuVendorId::Amd
75   Ветка ED3DGpuVendorId::Kazan
76   Ветка ED3DGpuVendorId::Codeplay
77   Ветка ED3DGpuVendorId::Mesa
78   Ветка ED3DGpuVendorId::ImgTec
79   Ветка ED3DGpuVendorId::Nvidia
80   Ветка ED3DGpuVendorId::Arm
81   Ветка ED3DGpuVendorId::Broadcom
82   Ветка ED3DGpuVendorId::Qualcomm
83   Ветка ED3DGpuVendorId::Intel
84   Ветка ED3DGpuVendorId::Apple
85   Ветка ED3DGpuVendorId::Vivante
86   Ветка ED3DGpuVendorId::VeriSilicon
87   Ветка ED3DGpuVendorId::SamsungAMD
88   Ветка ED3DGpuVendorId::Microsoft
89     Возвращает (ED3DGpuVendorId)VendorId
91   Ветка ED3DGpuVendorId::Unknown
92   Ветка default
93     Возвращает ED3DGpuVendorId::Unknown
```

<a id="sym-1604579"></a>

## GetSpecificGPUInfo

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 97 · function

```
FWindowsGPUInfo GetSpecificGPUInfo(uint64 AdapterLuid)
```

AST · строки 97–129

```
99 Объявляет — TRefCountPtr<IDXGIFactory1> DXGIFactory1;
100 Если (FAILED(CreateDXGIFactory1(IID_PPV_ARGS(DXGIFactory1.GetInitReference()))) || !DXGIFactory1)
102   Возвращает {}
105 Объявляет — DXGI_ADAPTER_DESC BestDesc = {};
106 Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
107 Цикл — for (uint32 AdapterIndex = 0; DXGIFactory1->EnumAdapters(AdapterIndex, TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
109   Если (TempAdapter)
111     Объявляет — DXGI_ADAPTER_DESC Desc;
112     Если (SUCCEEDED(TempAdapter->GetDesc(&Desc)))
114       Если (!FMemory::Memcmp(&AdapterLuid, &Desc.AdapterLuid, sizeof(LUID)))
116         Записывает в BestDesc значение Desc
117         Выходит из ближайшего цикла или switch — break;
120       Если (AdapterIndex == 0)
122         Записывает в BestDesc значение Desc
128 Возвращает FWindowsGPUInfo{ BestDesc.VendorId, BestDesc.DeviceId, BestDesc.DedicatedVideoMemory, BestDesc.Description }
```

<a id="sym-1604580"></a>

## FWindowsD3D::GetExpectedGPUInfo

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 132 · function

```
FWindowsGPUInfo FWindowsD3D::GetExpectedGPUInfo()
```

AST · строки 132–144

```
135 Объявляет — const uint64 DesiredAdapaterLuid = 0;
137 Объявляет — uint64 Luid = ChooseD3D12Adapter(DesiredAdapaterLuid);
138 Если (!Luid)
140   Записывает в Luid значение ChooseD3D11Adapter(DesiredAdapaterLuid)
143 Возвращает Luid ? GetSpecificGPUInfo(Luid) : GetGPUInfoByDedicatedMemory()
```

<a id="sym-1604581"></a>

## FWindowsD3D::GetGPUInfoByDedicatedMemory

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 146 · function

```
FWindowsGPUInfo FWindowsD3D::GetGPUInfoByDedicatedMemory()
```

AST · строки 146–172

```
148 Объявляет — TRefCountPtr<IDXGIFactory1> DXGIFactory1;
149 Если (CreateDXGIFactory1(IID_PPV_ARGS(DXGIFactory1.GetInitReference())) != S_OK || !DXGIFactory1)
151   Возвращает {}
154 Объявляет — DXGI_ADAPTER_DESC BestDesc = {};
155 Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
156 Цикл — for (uint32 AdapterIndex = 0; DXGIFactory1->EnumAdapters(AdapterIndex, TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
158   Если (TempAdapter)
160     Объявляет — DXGI_ADAPTER_DESC Desc;
161     Если (SUCCEEDED(TempAdapter->GetDesc(&Desc)))
163       Если (Desc.DedicatedVideoMemory > BestDesc.DedicatedVideoMemory || AdapterIndex == 0)
165         Записывает в BestDesc значение Desc
171 Возвращает FWindowsGPUInfo{ BestDesc.VendorId, BestDesc.DeviceId, BestDesc.DedicatedVideoMemory, BestDesc.Description }
```

<a id="sym-1604582"></a>

## EnumAdapters

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 174 · function

```
HRESULT EnumAdapters(int32 AdapterIndex,DXGI_GPU_PREFERENCE GpuPreference,IDXGIFactory1 * DxgiFactory1,IDXGIFactory6 * DxgiFactory6,IDXGIAdapter ** TempAdapter)
```

AST · строки 174–184

```
176 Если (!DxgiFactory6 || GpuPreference == DXGI_GPU_PREFERENCE_UNSPECIFIED)
178   Возвращает DxgiFactory1->EnumAdapters(AdapterIndex, TempAdapter)
180 Иначе
182   Возвращает DxgiFactory6->EnumAdapterByGpuPreference(AdapterIndex, GpuPreference, IID_PPV_ARGS(TempAdapter))
```

<a id="sym-1604583"></a>

## SafeTestD3D12CreateDevice

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 190 · function

```
bool SafeTestD3D12CreateDevice(IDXGIAdapter * Adapter,const DXGI_ADAPTER_DESC & AdapterDesc,bool & bOutUMA)
```

AST · строки 190–215

```
192 Записывает в bOutUMA значение false
194 Объявляет — constexpr D3D_FEATURE_LEVEL MinFeatureLevel = D3D_FEATURE_LEVEL_11_0;
196 Объявляет — const uint64 Luid = BitCast<uint64>(AdapterDesc.AdapterLuid);
197 Объявляет — ID3D12Device* Device = FWindowsD3D::FindCachedD3D12AdapterDevice(Luid);
198 Если (!Device)
200   Объявляет — TRefCountPtr<ID3D12Device> DevicePtr;
201   Объявляет — const HRESULT D3D12CreateDeviceResult = D3D12CreateDevice(Adapter, MinFeatureLevel, IID_PPV_ARGS(DevicePtr.GetInitReference()));
202   Если (FAILED(D3D12CreateDeviceResult))
204     Вызывает UE_LOGF(LogD3D, Log, "D3D12CreateDevice failed with code 0x%08X", static_cast<int32>(D3D12CreateDeviceResult))
205     Возвращает false
208   Записывает в Device значение DevicePtr.GetReference()
209   Вызывает FWindowsD3D::CacheD3D12AdapterDevice(Luid, MoveTemp(DevicePtr))
212 Объявляет — D3D12_FEATURE_DATA_ARCHITECTURE data{};
213 Записывает в bOutUMA значение SUCCEEDED(Device->CheckFeatureSupport(D3D12_FEATURE_ARCHITECTURE, &data, sizeof(D3D12_FEATURE_DATA_ARCHITECTURE))) && data.UMA
214 Возвращает true
```

<a id="sym-1604584"></a>

## SafeTestD3D11CreateDevice

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 221 · function

```
bool SafeTestD3D11CreateDevice(IDXGIAdapter * Adapter,const DXGI_ADAPTER_DESC & AdapterDesc,D3D_FEATURE_LEVEL MinFeatureLevel,D3D_FEATURE_LEVEL MaxFeatureLevel,bool & bOutUMA)
```

AST · строки 221–318

```
223 Объявляет — uint32 DeviceFlags = D3D11_CREATE_DEVICE_SINGLETHREADED;
225 Если (FParse::Param(FCommandLine::Get(), TEXT("d3ddebug")) || FParse::Param(FCommandLine::Get(), TEXT("d3debug")) || FParse::Param(FCommandLine::Get(), TEXT("dxdebug")) || FParse::Param(FCommandLine::Get(), TEXT("d3dlogwarnings")) || FParse::Param(FCommandLine::Get(), TEXT("d3dbreakonwarning")) || FParse::Param(FCommandLine::Get(), TEXT("d3dcontinueonerrors")))
232   Обновляет DeviceFlags операцией |= с D3D11_CREATE_DEVICE_DEBUG
236 Обновляет DeviceFlags операцией |= с D3D11_CREATE_DEVICE_BGRA_SUPPORT
239 Объявляет — D3D_FEATURE_LEVEL RequestedFeatureLevels[] = { D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0, };
246 Объявляет — int32 FirstAllowedFeatureLevel = 0;
247 Объявляет — int32 NumAllowedFeatureLevels = UE_ARRAY_COUNT(RequestedFeatureLevels);
248 Объявляет — int32 LastAllowedFeatureLevel = NumAllowedFeatureLevels - 1;
250 Цикл с условием — while (FirstAllowedFeatureLevel < NumAllowedFeatureLevels)
252   Если (RequestedFeatureLevels[FirstAllowedFeatureLevel] == MaxFeatureLevel)
254     Выходит из ближайшего цикла или switch — break;
256   Операция — FirstAllowedFeatureLevel++
259 Цикл с условием — while (LastAllowedFeatureLevel > 0)
261   Если (RequestedFeatureLevels[LastAllowedFeatureLevel] >= MinFeatureLevel)
263     Выходит из ближайшего цикла или switch — break;
265   Операция — LastAllowedFeatureLevel--
268 Записывает в NumAllowedFeatureLevels значение LastAllowedFeatureLevel - FirstAllowedFeatureLevel + 1
269 Если (MaxFeatureLevel < MinFeatureLevel || NumAllowedFeatureLevels <= 0)
271   Возвращает false
274 Объявляет — const uint64 Luid = BitCast<uint64>(AdapterDesc.AdapterLuid);
275 Объявляет — int32 Unused;
276 Объявляет — ID3D11Device* D3DDevice = FWindowsD3D::FindCachedD3D11AdapterDevice(Luid, Unused);
277 Если (!D3DDevice)
282   Объявляет — D3D_FEATURE_LEVEL DeviceFeatureLevel = (D3D_FEATURE_LEVEL)0;
283   Объявляет — TRefCountPtr<ID3D11Device> DevicePtr;
284   Объявляет — HRESULT Result = D3D11CreateDevice( Adapter, D3D_DRIVER_TYPE_UNKNOWN, nullptr, DeviceFlags, &RequestedFeatureLevels[FirstAllowedFeatureLevel], NumAllowedFeatureLevels, D3D11_SDK_VERSION, DevicePtr.GetInitReference(), &DeviceFeatureLevel, nullptr);
296   Если (FAILED(Result))
299     Вызывает UE_LOGF(LogD3D, Log, "D3D11CreateDevice failed with code 0x%08X", static_cast<uint32>(Result))
302     Если (DXGI_ERROR_SDK_COMPONENT_MISSING == Result)
304       Вызывает UE_LOGF(LogD3D, Fatal, "-d3ddebug was used but optional Graphics Tools were not found. Install them through the Manage Optional Features in windows. See: https://docs.microsoft.com/en-us/windows/uwp/gaming/use-the-directx-runtime-and-visual-studio-graphics-diagnostic-features")
307     Возвращает false
310   Записывает в D3DDevice значение DevicePtr.GetReference()
311   Вызывает FWindowsD3D::CacheD3D11AdapterDevice(Luid, MoveTemp(DevicePtr), DeviceFeatureLevel)
314 Объявляет — D3D11_FEATURE_DATA_D3D11_OPTIONS2 FeatureData = {};
315 Записывает в bOutUMA значение SUCCEEDED(D3DDevice->CheckFeatureSupport(D3D11_FEATURE_D3D11_OPTIONS2, &FeatureData, sizeof(FeatureData))) && FeatureData.UnifiedMemoryArchitecture
317 Возвращает true
```

<a id="sym-1604585"></a>

## ConvertLuidToUint64

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 320 · function

```
uint64 ConvertLuidToUint64(LUID Luid)
```

AST · строки 320–323

```
322 Возвращает (uint64_t)Luid.LowPart | ((uint64_t)Luid.HighPart << 32)
```

<a id="sym-1604586"></a>

## FWindowsD3D::ChooseD3D11Adapter

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 325 · function

```
uint64 FWindowsD3D::ChooseD3D11Adapter(uint64 DesiredAdapterLuid)
```

AST · строки 325–478

```
327 Объявляет — static uint64 CachedAdapterLuid = 0;
328 Если (!DesiredAdapterLuid && CachedAdapterLuid)
330   Возвращает CachedAdapterLuid
333 Объявляет — TRefCountPtr<IDXGIFactory1> DXGIFactory1;
334 Вызывает CreateDXGIFactory1(IID_PPV_ARGS(DXGIFactory1.GetInitReference()))
335 Если (!DXGIFactory1)
337   Возвращает 0
340 Объявляет — TRefCountPtr<IDXGIFactory6> DXGIFactory6;
341 Вызывает DXGIFactory1->QueryInterface(IID_PPV_ARGS(DXGIFactory6.GetInitReference()))
343 Объявляет — bool bAllowPerfHUD = true;
345 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
346   Записывает в bAllowPerfHUD значение false
350 Объявляет — const TConsoleVariableData<int32>* const CVarGraphicsAdapter = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GraphicsAdapter"));
351 Объявляет — int32 CVarExplicitAdapterValue = DesiredAdapterLuid == 0 ? (CVarGraphicsAdapter ? CVarGraphicsAdapter->GetValueOnGameThread() : -1) : -2;
352 Вызывает FParse::Value(FCommandLine::Get(), TEXT("graphicsadapter="), CVarExplicitAdapterValue)
354 Объявляет — const bool bFavorDiscreteAdapter = CVarExplicitAdapterValue == -1;
356 Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
357 Объявляет — D3D_FEATURE_LEVEL MinAllowedFeatureLevel = D3D_FEATURE_LEVEL_11_0;
358 Объявляет — D3D_FEATURE_LEVEL MaxAllowedFeatureLevel = D3D_FEATURE_LEVEL_11_1;
360 Объявляет — TOptional<LUID> PreferredAdapterLuid;
361 Объявляет — TOptional<LUID> FirstDiscreteAdapterLuid;
362 Объявляет — TOptional<LUID> BestMemoryAdapterLuid;
363 Объявляет — TOptional<LUID> FirstAdapterLuid;
364 Объявляет — SIZE_T BestDedicatedVideoMemory = 0;
366 Объявляет — int GpuPreferenceInt = DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE;
367 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-gpupreference="), GpuPreferenceInt)
368 Объявляет — DXGI_GPU_PREFERENCE GpuPreference;
369 Выбор ветви — switch (GpuPreferenceInt)
371   Ветка 1
371     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_MINIMUM_POWER
371     Выходит из ближайшего цикла или switch — break;
372   Ветка 2
372     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE
372     Выходит из ближайшего цикла или switch — break;
373   Ветка default
373     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_UNSPECIFIED
373     Выходит из ближайшего цикла или switch — break;
376 Объявляет — const ED3DGpuVendorId PreferredVendor = GetPreferredGpuVendor();
377 Объявляет — const bool bAllowSoftwareFallback = FParse::Param(FCommandLine::Get(), TEXT("AllowSoftwareRendering"));
380 Цикл — for (uint32 AdapterIndex = 0; EnumAdapters(AdapterIndex, GpuPreference, DXGIFactory1, DXGIFactory6, TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
383   Если (TempAdapter)
385     Объявляет — DXGI_ADAPTER_DESC AdapterDesc{};
386     Объявляет — bool bUMA;
387     Если (SUCCEEDED(TempAdapter->GetDesc(&AdapterDesc)) && SafeTestD3D11CreateDevice(TempAdapter, AdapterDesc, MinAllowedFeatureLevel, MaxAllowedFeatureLevel, bUMA))
389       Объявляет — const bool bIsWARP = ConvertToGpuVendorId(AdapterDesc.VendorId) == ED3DGpuVendorId::Microsoft;
392       Объявляет — const bool bIsPerfHUD = !FCString::Stricmp(AdapterDesc.Description, TEXT("NVIDIA PerfHUD"));
398       Объявляет — const bool bSkipSoftwareAdapter = bIsWARP && !bAllowSoftwareFallback && CVarExplicitAdapterValue < 0 && DesiredAdapterLuid == 0;
401       Объявляет — const bool bSkipPerfHUDAdapter = bIsPerfHUD && !bAllowPerfHUD;
404       Объявляет — const bool bSkipDesiredAdapter = DesiredAdapterLuid != 0 && FMemory::Memcmp(&DesiredAdapterLuid, &AdapterDesc.AdapterLuid, sizeof(LUID)) != 0;
407       Объявляет — const bool bSkipExplicitAdapter = CVarExplicitAdapterValue >= 0 && AdapterIndex != CVarExplicitAdapterValue;
409       Объявляет — const bool bSkipAdapter = bSkipSoftwareAdapter || bSkipPerfHUDAdapter || bSkipDesiredAdapter || bSkipExplicitAdapter || FParse::Param(FCommandLine::Get(), TEXT("ForceZeroAdapters"));
411       Объявляет — const bool bIsIntegrated = bUMA;
413       Если (!bSkipAdapter)
415         Если (PreferredVendor != ED3DGpuVendorId::Unknown && PreferredVendor == ConvertToGpuVendorId(AdapterDesc.VendorId) && !PreferredAdapterLuid.IsSet())
417           Записывает в PreferredAdapterLuid значение AdapterDesc.AdapterLuid
420         Если (!bIsWARP && !bIsIntegrated)
422           Если (!FirstDiscreteAdapterLuid.IsSet())
424             Записывает в FirstDiscreteAdapterLuid значение AdapterDesc.AdapterLuid
427           Если (AdapterDesc.DedicatedVideoMemory > BestDedicatedVideoMemory)
429             Записывает в BestMemoryAdapterLuid значение AdapterDesc.AdapterLuid
430             Записывает в BestDedicatedVideoMemory значение AdapterDesc.DedicatedVideoMemory
431             Если (PreferredVendor != ED3DGpuVendorId::Unknown && PreferredVendor == ConvertToGpuVendorId(AdapterDesc.VendorId))
434               Записывает в PreferredAdapterLuid значение BestMemoryAdapterLuid
439         Если (!FirstAdapterLuid.IsSet())
441           Записывает в FirstAdapterLuid значение AdapterDesc.AdapterLuid
448 Объявляет — uint64 Luid = 0;
449 Если (bFavorDiscreteAdapter)
451   Если (PreferredAdapterLuid.IsSet())
453     Записывает в Luid значение ConvertLuidToUint64(PreferredAdapterLuid.GetValue())
455   Иначе
455     Если (BestMemoryAdapterLuid.IsSet())
457       Записывает в Luid значение ConvertLuidToUint64(BestMemoryAdapterLuid.GetValue())
459     Иначе
459       Если (FirstDiscreteAdapterLuid.IsSet())
461         Записывает в Luid значение ConvertLuidToUint64(FirstDiscreteAdapterLuid.GetValue())
463       Иначе
463         Если (FirstAdapterLuid.IsSet())
465           Записывает в Luid значение ConvertLuidToUint64(FirstAdapterLuid.GetValue())
468 Иначе
468   Если (FirstAdapterLuid.IsSet())
470     Записывает в Luid значение ConvertLuidToUint64(FirstAdapterLuid.GetValue())
473 Если (!DesiredAdapterLuid)
475   Записывает в CachedAdapterLuid значение Luid
477 Возвращает Luid
```

<a id="sym-1604587"></a>

## FWindowsD3D::ChooseD3D12Adapter

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 480 · function

```
uint64 FWindowsD3D::ChooseD3D12Adapter(uint64 DesiredAdapterLuid)
```

AST · строки 480–646

```
482 Объявляет — static uint64 CachedAdapterLuid = 0;
483 Если (!DesiredAdapterLuid && CachedAdapterLuid)
485   Возвращает CachedAdapterLuid
488 Объявляет — TRefCountPtr<IDXGIFactory1> DXGIFactory1;
489 Вызывает CreateDXGIFactory1(IID_PPV_ARGS(DXGIFactory1.GetInitReference()))
490 Если (!DXGIFactory1)
492   Возвращает 0
495 Объявляет — TRefCountPtr<IDXGIFactory6> DXGIFactory6;
496 Вызывает DXGIFactory1->QueryInterface(__uuidof(IDXGIFactory6), (void**)DXGIFactory6.GetInitReference())
498 Объявляет — bool bAllowPerfHUD = true;
500 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
501   Записывает в bAllowPerfHUD значение false
505 Объявляет — const TConsoleVariableData<int32>* const CVarGraphicsAdapter = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GraphicsAdapter"));
506 Объявляет — int32 CVarExplicitAdapterValue = DesiredAdapterLuid == 0 ? (CVarGraphicsAdapter ? CVarGraphicsAdapter->GetValueOnGameThread() : -1) : -2;
507 Вызывает FParse::Value(FCommandLine::Get(), TEXT("graphicsadapter="), CVarExplicitAdapterValue)
509 Объявляет — const bool bFavorDiscreteAdapter = CVarExplicitAdapterValue == -1;
511 Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
513 Объявляет — TOptional<LUID> PreferredAdapterLuid;
514 Объявляет — TOptional<LUID> FirstDiscreteAdapterLuid;
515 Объявляет — TOptional<LUID> BestMemoryAdapterLuid;
516 Объявляет — TOptional<LUID> FirstAdapterLuid;
517 Объявляет — SIZE_T BestDedicatedVideoMemory = 0;
519 Объявляет — static bool bRequestedWARP = FParse::Param(FCommandLine::Get(), TEXT("warp"));
520 Объявляет — static bool bAllowSoftwareRendering = FParse::Param(FCommandLine::Get(), TEXT("AllowSoftwareRendering"));
522 Объявляет — int GpuPreferenceInt = DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE;
523 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-gpupreference="), GpuPreferenceInt)
524 Объявляет — DXGI_GPU_PREFERENCE GpuPreference;
525 Выбор ветви — switch (GpuPreferenceInt)
527   Ветка 1
527     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_MINIMUM_POWER
527     Выходит из ближайшего цикла или switch — break;
528   Ветка 2
528     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE
528     Выходит из ближайшего цикла или switch — break;
529   Ветка default
529     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_UNSPECIFIED
529     Выходит из ближайшего цикла или switch — break;
532 Объявляет — const ED3DGpuVendorId PreferredVendor = GetPreferredGpuVendor();
535 Цикл — for (uint32 AdapterIndex = 0; EnumAdapters(AdapterIndex, GpuPreference, DXGIFactory1, DXGIFactory6, TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
538   Если (TempAdapter)
540     Объявляет — DXGI_ADAPTER_DESC AdapterDesc{};
541     Если (FAILED(TempAdapter->GetDesc(&AdapterDesc)))
543       Переходит к следующей итерации — continue;
546     Ветка препроцессора — #if INTEL_EXTENSIONS
548       Если (AdapterDesc.VendorId == (uint32)ED3DGpuVendorId::Intel)
552         Вызывает EnableIntelAppDiscovery(AdapterDesc.DeviceId)
556     Объявляет — bool bUMA{};
557     Если (SafeTestD3D12CreateDevice(TempAdapter, AdapterDesc, bUMA))
559       Объявляет — const bool bIsWARP = ConvertToGpuVendorId(AdapterDesc.VendorId) == ED3DGpuVendorId::Microsoft;
562       Объявляет — const bool bSkipWARP = (bRequestedWARP && !bIsWARP) || (!bRequestedWARP && bIsWARP && !bAllowSoftwareRendering);
565       Объявляет — const bool bIsPerfHUD = !FCString::Stricmp(AdapterDesc.Description, TEXT("NVIDIA PerfHUD"));
568       Объявляет — const bool bSkipPerfHUDAdapter = bIsPerfHUD && !bAllowPerfHUD;
571       Объявляет — const bool bSkipDesiredAdapter = DesiredAdapterLuid != 0 && FMemory::Memcmp(&DesiredAdapterLuid, &AdapterDesc.AdapterLuid, sizeof(LUID)) != 0;
574       Объявляет — const bool bSkipExplicitAdapter = CVarExplicitAdapterValue >= 0 && AdapterIndex != CVarExplicitAdapterValue;
576       Объявляет — const bool bSkipAdapter = bSkipWARP || bSkipPerfHUDAdapter || bSkipDesiredAdapter || bSkipExplicitAdapter || FParse::Param(FCommandLine::Get(), TEXT("ForceZeroAdapters"));
578       Объявляет — const bool bIsIntegrated = bUMA;
580       Если (!bSkipAdapter)
582         Если (PreferredVendor != ED3DGpuVendorId::Unknown && PreferredVendor == ConvertToGpuVendorId(AdapterDesc.VendorId) && !PreferredAdapterLuid.IsSet())
584           Записывает в PreferredAdapterLuid значение AdapterDesc.AdapterLuid
587         Если (!bIsWARP && !bIsIntegrated)
589           Если (!FirstDiscreteAdapterLuid.IsSet())
591             Записывает в FirstDiscreteAdapterLuid значение AdapterDesc.AdapterLuid
594           Если (AdapterDesc.DedicatedVideoMemory > BestDedicatedVideoMemory)
596             Записывает в BestMemoryAdapterLuid значение AdapterDesc.AdapterLuid
597             Записывает в BestDedicatedVideoMemory значение AdapterDesc.DedicatedVideoMemory
598             Если (PreferredVendor != ED3DGpuVendorId::Unknown && PreferredVendor == ConvertToGpuVendorId(AdapterDesc.VendorId))
601               Записывает в PreferredAdapterLuid значение BestMemoryAdapterLuid
606         Если (!FirstAdapterLuid.IsSet())
608           Записывает в FirstAdapterLuid значение AdapterDesc.AdapterLuid
615 Объявляет — uint64 Luid = 0;
616 Если (bFavorDiscreteAdapter)
619   Если (PreferredAdapterLuid.IsSet())
621     Записывает в Luid значение ConvertLuidToUint64(PreferredAdapterLuid.GetValue())
623   Иначе
623     Если (BestMemoryAdapterLuid.IsSet())
625       Записывает в Luid значение ConvertLuidToUint64(BestMemoryAdapterLuid.GetValue())
627     Иначе
627       Если (FirstDiscreteAdapterLuid.IsSet())
629         Записывает в Luid значение ConvertLuidToUint64(FirstDiscreteAdapterLuid.GetValue())
631       Иначе
631         Если (FirstAdapterLuid.IsSet())
633           Записывает в Luid значение ConvertLuidToUint64(FirstAdapterLuid.GetValue())
636 Иначе
636   Если (FirstAdapterLuid.IsSet())
638     Записывает в Luid значение ConvertLuidToUint64(FirstAdapterLuid.GetValue())
641 Если (!DesiredAdapterLuid)
643   Записывает в CachedAdapterLuid значение Luid
645 Возвращает Luid
```

<a id="sym-1604588"></a>

## FWindowsD3D::FindCachedD3D11AdapterDevice

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 648 · function

```
ID3D11Device * FWindowsD3D::FindCachedD3D11AdapterDevice(uint64 AdapterLuid,int32 & OutFeatureLevel)
```

AST · строки 648–660

```
650 Объявляет — ID3D11Device* Device = nullptr;
652 Объявляет — const TPair<TRefCountPtr<ID3D11Device>, int32>* const PairPtr = D3D11AdapterDevices.Find(AdapterLuid);
653 Если (PairPtr)
655   Записывает в OutFeatureLevel значение PairPtr->Value
656   Записывает в Device значение PairPtr->Key.GetReference()
659 Возвращает Device
```

<a id="sym-1604589"></a>

## FWindowsD3D::CacheD3D11AdapterDevice

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 662 · function

```
void FWindowsD3D::CacheD3D11AdapterDevice(uint64 AdapterLuid,TRefCountPtr<ID3D11Device> && Device,int32 FeatureLevel)
```

AST · строки 662–665

```
664 Вызывает D3D11AdapterDevices.Emplace(AdapterLuid, TPair<TRefCountPtr<ID3D11Device>, int32>(MoveTemp(Device), FeatureLevel))
```

<a id="sym-1604590"></a>

## FWindowsD3D::FindCachedD3D12AdapterDevice

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 667 · function

```
ID3D12Device * FWindowsD3D::FindCachedD3D12AdapterDevice(uint64 AdapterLuid)
```

AST · строки 667–671

```
669 Объявляет — TRefCountPtr<ID3D12Device>* DevicePtr = D3D12AdapterDevices.Find(AdapterLuid);
670 Возвращает DevicePtr ? DevicePtr->GetReference() : nullptr
```

<a id="sym-1604591"></a>

## FWindowsD3D::CacheD3D12AdapterDevice

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 673 · function

```
void FWindowsD3D::CacheD3D12AdapterDevice(uint64 AdapterLuid,TRefCountPtr<ID3D12Device> && Device)
```

AST · строки 673–676

```
675 Вызывает D3D12AdapterDevices.Emplace(AdapterLuid, MoveTemp(Device))
```

<a id="sym-1604592"></a>

## FWindowsD3D::ReleaseCachedAdapterDevices

Source/Runtime/Windows/WindowsD3D/Private/WindowsD3D.cpp, строка 678 · function

```
void FWindowsD3D::ReleaseCachedAdapterDevices()
```

AST · строки 678–682

```
680 Вызывает D3D11AdapterDevices.Reset()
681 Вызывает D3D12AdapterDevices.Reset()
```

<a id="sym-1604593"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(WMF)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1604594"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(HighlightRecorder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1604595"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 36 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(WindowsVideoRecordingSystem)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1604596"></a>

## FHighlightRecorder::FHighlightRecorder

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 40 · function

```
FHighlightRecorder::FHighlightRecorder()
```

Передаёт управление check с аргументами Singleton == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает check(Singleton == nullptr)
```

<a id="sym-1604597"></a>

## FHighlightRecorder::~FHighlightRecorder

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 45 · function

```
FHighlightRecorder::~FHighlightRecorder()
```

AST · строки 45–49

```
47 Вызывает Stop()
48 Вызывает UE_LOGF(HighlightRecorder, Log, "destroyed")
```

<a id="sym-1604598"></a>

## FHighlightRecorder::Start

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 51 · function

```
bool FHighlightRecorder::Start(double RingBufferDurationSecs)
```

AST с фрагментами · строки 51–81

```
53 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, HighlightRecorder_Start)
55 Если (State != EState::Stopped)
57   Вызывает UE_LOGF(HighlightRecorder, Error, "cannot start recording, invalid state: %d", static_cast<int32>(State.Load()))
58   Возвращает false
61 Вызывает RingBuffer.Reset()
62 Вызывает RingBuffer.SetMaxDuration(FTimespan::FromSeconds(RingBufferDurationSecs))
64 Записывает в RecordingStartTime значение FTimespan::FromSeconds(FPlatformTime::Seconds())
65 Записывает в PauseTimestamp значение 0
66 Записывает в TotalPausedDuration значение 0
67 Записывает в NumPushedFrames значение 0
69 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
76 Записывает в State значение EState::Recording
78 Вызывает UE_LOGF(HighlightRecorder, Log, "recording started, ring buffer %.2f secs", RingBufferDurationSecs)
80 Возвращает true
```

<a id="sym-1604599"></a>

## FHighlightRecorder::Pause

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 83 · function

```
bool FHighlightRecorder::Pause(bool bPause)
```

AST · строки 83–111

```
85 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, HighlightRecorder_Pause)
87 Если (State == EState::Stopped)
89   Вызывает UE_LOGF(HighlightRecorder, Error, "cannot pause/resume recording, recording is stopped")
90   Возвращает false
93 Если (bPause && PauseTimestamp == 0)
95   Записывает в PauseTimestamp значение GetRecordingTime()
96   Записывает в State значение EState::Paused
97   Вызывает UE_LOGF(HighlightRecorder, Log, "paused")
100 Иначе
100   Если (!bPause && (PauseTimestamp != 0 || PauseTimestamp == GetRecordingTime()))
102     Объявляет — FTimespan LastPausedDuration = GetRecordingTime() - PauseTimestamp;
103     Обновляет TotalPausedDuration операцией += с LastPausedDuration
104     Записывает в PauseTimestamp значение 0
105     Вызывает FPlatformMisc::MemoryBarrier()
106     Записывает в State значение EState::Recording
107     Вызывает UE_LOGF(HighlightRecorder, Log, "resumed after %.3f s", LastPausedDuration.GetTotalSeconds())
110 Возвращает true
```

<a id="sym-1604600"></a>

## FHighlightRecorder::Stop

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 113 · function

```
void FHighlightRecorder::Stop()
```

AST · строки 113–129

```
115 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, HighlightRecorder_Stop)
117 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayMediaEncoder::Get()->UnregisterListener(this);
119 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS State = EState::Stopped;
122 Если (BackgroundSaving)
124   Вызывает BackgroundSaving->Join()
125   Вызывает BackgroundSaving.Reset()
128 Вызывает UE_LOGF(HighlightRecorder, Log, "recording stopped")
```

<a id="sym-1604601"></a>

## FHighlightRecorder::GetRecordingTime

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 131 · function

```
FTimespan FHighlightRecorder::GetRecordingTime() const
```

AST · строки 131–134

```
133 Возвращает FTimespan::FromSeconds(FPlatformTime::Seconds()) - RecordingStartTime - TotalPausedDuration
```

<a id="sym-1604602"></a>

## FHighlightRecorder::OnMediaSample

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 137 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FHighlightRecorder::OnMediaSample(const AVEncoder::FMediaPacket & InSample)
```

AST · строки 137–172

```
140 Если (State != EState::Recording)
142   Завершает вызов без значения
146 Если (NumPushedFrames == 0 && InSample.Type == AVEncoder::EPacketType::Video)
148   Если (!InSample.IsVideoKeyFrame())
150     Завершает вызов без значения
153   Операция — ++NumPushedFrames
156 Объявляет — AVEncoder::FMediaPacket SampleCopy = InSample;
159 Объявляет — AVEncoder::FMediaPacket A = InSample;
160 Объявляет — AVEncoder::FMediaPacket B = MoveTemp(A);
161 Объявляет — AVEncoder::FMediaPacket C(AVEncoder::EPacketType::Video);
162 Записывает в C значение MoveTemp(B)
163 Объявляет — AVEncoder::FMediaPacket D(AVEncoder::EPacketType::Video);
164 Записывает в D значение C
166 Если (TotalPausedDuration != 0)
168   Записывает в SampleCopy.Timestamp значение SampleCopy.Timestamp - TotalPausedDuration
171 Вызывает RingBuffer.Push(MoveTemp(SampleCopy))
```

<a id="sym-1604603"></a>

## FHighlightRecorder::SaveHighlight

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 175 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FHighlightRecorder::SaveHighlight(const TCHAR * Filename,FDoneCallback InDoneCallback,double MaxDurationSecs)
```

AST · строки 175–213

```
177 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, HighlightRecorder_Save)
179 Если (State == EState::Stopped)
181   Вызывает UE_LOGF(HighlightRecorder, Error, "cannot save clip when recording is stopped")
182   Возвращает false
185 Если (bSaving)
187   Вызывает UE_LOGF(HighlightRecorder, Error, "saving is busy with the previous clip")
188   Возвращает false
191 Вызывает UE_LOGF(HighlightRecorder, Log, "start saving to %ls, max duration %.3f", Filename, MaxDurationSecs)
193 Объявляет — auto& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
194 Объявляет — FString FullFilename = PlatformFile.ConvertToAbsolutePathForExternalAppForWrite(*(FPaths::VideoCaptureDir() + Filename));
196 Записывает в bSaving значение true
197 Записывает в DoneCallback значение MoveTemp(InDoneCallback)
200 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, HighlightRecorder_SaveThreadCreation)
201 Если (BackgroundSaving && BackgroundSaving->IsJoinable())
203   Вызывает BackgroundSaving->Join()
206 Вызывает BackgroundSaving.Reset(new FThread(TEXT("Highlight Saving"), [this, FullFilename, MaxDurationSecs]() { SaveHighlightInBackground(FullFilename, MaxDurationSecs); }))
212 Возвращает true
```

<a id="sym-1604604"></a>

## FHighlightRecorder::SaveHighlight::__anon48a8e7790102

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 207 · function

```
FHighlightRecorder::SaveHighlight::__anon48a8e7790102()
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [this, FullFilename, MaxDurationSecs]
208 Вызывает SaveHighlightInBackground(FullFilename, MaxDurationSecs)
```

<a id="sym-1604605"></a>

## FHighlightRecorder::SaveHighlightInBackground

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 218 · function

```
bool FHighlightRecorder::SaveHighlightInBackground(const FString & Filename,double MaxDurationSecs)
```

AST · строки 218–233

```
220 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, HighlightRecorder_SaveInBackground)
222 Объявляет — double T0 = FPlatformTime::Seconds();
224 Объявляет — bool bRes = SaveHighlightInBackgroundImpl(Filename, MaxDurationSecs);
226 Объявляет — double PassedSecs = FPlatformTime::Seconds() - T0;
227 Вызывает UE_LOGF(HighlightRecorder, Log, "saving to %ls %ls, took %.3f secs", *Filename, bRes ? TEXT("succeeded") : TEXT("failed"), PassedSecs)
229 Вызывает DoneCallback(bRes, Filename)
230 Записывает в bSaving значение false
232 Возвращает bRes
```

<a id="sym-1604606"></a>

## FHighlightRecorder::SaveHighlightInBackgroundImpl

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 236 · function

```
bool FHighlightRecorder::SaveHighlightInBackgroundImpl(const FString & Filename,double MaxDurationSecs)
```

AST с фрагментами · строки 236–311

```
238 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<AVEncoder::FMediaPacket> Samples = RingBuffer.GetCopy();
240 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Samples.Num()==0)
245 Вызывает UE_LOGF(HighlightRecorder, Error, "no samples to save to .mp4")
246 Возвращает false
249 Объявляет — int FirstSampleIndex;
250 Объявляет — FTimespan StartTime;
251 Если (!GetSavingStart(Samples, FTimespan::FromSeconds(MaxDurationSecs), FirstSampleIndex, StartTime))
253   Возвращает false
257 Объявляет — bool bHasAudio = false;
258 Цикл — for (int Idx = FirstSampleIndex; Idx != Samples.Num(); ++Idx)
260   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
269 Если (!InitialiseMp4Writer(Filename, bHasAudio))
271   Возвращает false
274 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS checkf(Samples[FirstSampleIndex].IsVideoKeyFrame(), TEXT("t %.3f d %.3f"), Samples[FirstSampleIndex].Timestamp.GetTotalSeconds(), Samples[FirstSampleIndex].Duration.GetTotalSeconds());
276 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (FirstSampleIndex == Samples.Num())
280 Вызывает UE_LOGF(HighlightRecorder, Error, "no samples to save to .mp4")
281 Возвращает false
284 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_LOGF(HighlightRecorder, Verbose, "writting %d samples to .mp4, %.3f s, starting from %.3f s, index %d", Samples.Num() - FirstSampleIndex, (Samples.Last().Timestamp - StartTime + Samples.Last().Duration).GetTotalSeconds(), StartTime.GetTotalSeconds(), FirstSampleIndex);
290 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // get samples starting from `StartTime` and push them into Mp4Writer for (int Idx = FirstSampleIndex;
293 Операция — Idx != Samples.Num()
293 Фрагмент с неоднозначным синтаксисом — ++Idx)
295 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FMediaPacket
296 Записывает в & Sample значение Samples[Idx]
297 Записывает в Sample.Timestamp значение Sample.Timestamp - StartTime
298 Если (!Mp4Writer->Write(Sample, (Sample.Type==AVEncoder::EPacketType::Audio) ? AudioStreamIndex : VideoStreamIndex))
299   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { return false; }
305 Если (!Mp4Writer->Finalize())
307   Возвращает false
310 Возвращает true
```

<a id="sym-1604607"></a>

## FHighlightRecorder::InitialiseMp4Writer

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 314 · function

```
bool FHighlightRecorder::InitialiseMp4Writer(const FString & FullFilename,bool bHasAudio)
```

AST с фрагментами · строки 314–383

```
317 Объявляет — FString DirName = FPaths::GetPath(FullFilename);
318 Объявляет — auto& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
319 Если (!PlatformFile.DirectoryExists(*DirName))
321   Объявляет — bool bRes = PlatformFile.CreateDirectory(*DirName);
322   Если (!bRes)
324     Вызывает UE_LOGF(HighlightRecorder, Error, "Can't create directory %ls", *DirName)
325     Возвращает false
329 Вызывает Mp4Writer.Reset(new FWmfMp4Writer)
331 Если (!Mp4Writer->Initialize(*FullFilename))
333   Возвращает false
336 Если (bHasAudio)
338   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TPair<FString, AVEncoder::FAudioConfig> AudioConfig = TPair<FString, AVEncoder::FAudioConfig>( FGameplayMediaEncoder::Get()->GetAudioConfig().Codec, FGameplayMediaEncoder::Get()->GetAudioConfig());
340   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (AudioConfig.Key == "")
343   Вызывает UE_LOGF(HighlightRecorder, Error, "Could not get audio config")
344   Возвращает false
347   Объявляет — TOptional<DWORD> Res = Mp4Writer->CreateAudioStream(AudioConfig.Key, AudioConfig.Value);
348   Если (Res.IsSet())
350     Записывает в AudioStreamIndex значение Res.GetValue()
352   Иначе
354     Возвращает false
358 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TPair<FString, AVEncoder::FVideoConfig> VideoConfig = TPair<FString, AVEncoder::FVideoConfig>( FGameplayMediaEncoder::Get()->GetVideoConfig().Codec, FGameplayMediaEncoder::Get()->GetVideoConfig());
360 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (VideoConfig.Key == "")
363 Вызывает UE_LOGF(HighlightRecorder, Error, "Could not get video config")
364 Возвращает false
367 Объявляет — TOptional<DWORD> Res = Mp4Writer->CreateVideoStream(VideoConfig.Key, VideoConfig.Value);
368 Если (Res.IsSet())
370   Записывает в VideoStreamIndex значение Res.GetValue()
372 Иначе
374   Возвращает false
377 Если (!Mp4Writer->Start())
379   Возвращает false
382 Возвращает true
```

<a id="sym-1604608"></a>

## FHighlightRecorder::GetSavingStart

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.cpp, строка 387 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FHighlightRecorder::GetSavingStart(const TArray<AVEncoder::FMediaPacket> & Samples,FTimespan MaxDuration,int & StartIndex,FTimespan & StartTime) const
```

AST · строки 387–437

```
396 Записывает в StartTime значение GetRecordingTime() - MaxDuration
398 Если (Samples.Num() == 0)
400   Записывает в StartIndex значение 0
401   Вызывает UE_LOGF(HighlightRecorder, Error, "No samples to write to .mp4, max duration: %.3f", MaxDuration.GetTotalSeconds())
402   Возвращает false
405 Объявляет — FTimespan FirstTimestamp = Samples[0].Timestamp;
407 Если (FirstTimestamp > StartTime)
409   Записывает в StartTime значение FirstTimestamp
410   Записывает в StartIndex значение 0
411   Возвращает true
414 Объявляет — int i = 0;
415 Объявляет — bool bFound = false;
416 Цикл — for (; i != Samples.Num(); ++i)
418   Объявляет — FTimespan Time = Samples[i].Timestamp;
419   Если (Time >= StartTime && Samples[i].IsVideoKeyFrame())
422     Записывает в StartTime значение Time
423     Записывает в bFound значение true
424     Выходит из ближайшего цикла или switch — break;
428 Если (!bFound)
430   Вызывает UE_LOGF(HighlightRecorder, Error, "No samples found to write to .mp4, max duration: %.3f", MaxDuration.GetTotalSeconds())
431   Возвращает false
434 Записывает в StartIndex значение i
436 Возвращает true
```

<a id="sym-1604609"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(HighlightRecorder,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1604610"></a>

## FHighlightRecorder::FHighlightRecorder

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 25 · prototype

```
FHighlightRecorder::FHighlightRecorder()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604596)

<a id="sym-1604611"></a>

## FHighlightRecorder::~FHighlightRecorder

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 26 · prototype

```
FHighlightRecorder::~FHighlightRecorder()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604597)

<a id="sym-1604612"></a>

## FHighlightRecorder::GetState

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 30 · function

```
EState FHighlightRecorder::GetState() const
```

AST · строки 30–31

```
31 Возвращает State
```

<a id="sym-1604613"></a>

## FHighlightRecorder::Start

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 33 · prototype

```
bool FHighlightRecorder::Start(double RingBufferDurationSecs)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604598)

<a id="sym-1604614"></a>

## FHighlightRecorder::Pause

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 34 · prototype

```
bool FHighlightRecorder::Pause(bool bPause)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604599)

<a id="sym-1604615"></a>

## FHighlightRecorder::Stop

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 35 · prototype

```
void FHighlightRecorder::Stop()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604600)

<a id="sym-1604616"></a>

## FHighlightRecorder::IsSaving

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 36 · function

```
bool FHighlightRecorder::IsSaving() const
```

AST · строки 36–39

```
38 Возвращает bSaving
```

<a id="sym-1604617"></a>

## FHighlightRecorder::SaveHighlight

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 42 · prototype

```
bool FHighlightRecorder::SaveHighlight(const TCHAR * Filename,FDoneCallback DoneCallback,double MaxDurationSecs=1.0* 60* 60)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604603)

<a id="sym-1604618"></a>

## FHighlightRecorder::SaveHighlightInBackground

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 45 · prototype

```
bool FHighlightRecorder::SaveHighlightInBackground(const FString & Filename,double MaxDurationSecs)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604605)

<a id="sym-1604619"></a>

## FHighlightRecorder::SaveHighlightInBackgroundImpl

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 46 · prototype

```
bool FHighlightRecorder::SaveHighlightInBackgroundImpl(const FString & Filename,double MaxDurationSecs)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604606)

<a id="sym-1604620"></a>

## FHighlightRecorder::InitialiseMp4Writer

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 47 · prototype

```
bool FHighlightRecorder::InitialiseMp4Writer(const FString & Filename,bool bHasAudio)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604607)

<a id="sym-1604621"></a>

## FHighlightRecorder::GetSavingStart

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 49 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FHighlightRecorder::GetSavingStart(const TArray<AVEncoder::FMediaPacket> & Samples,FTimespan MaxDuration,int & OutStartIndex,FTimespan & OutStartTime) const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604608)

<a id="sym-1604622"></a>

## FHighlightRecorder::GetRecordingTime

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 54 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FTimespan FHighlightRecorder::GetRecordingTime() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604601)

Комментарий исходника

```
takes into account if we've been paused and shifts current time back to compensate paused state
so all timestamps are continuous even over paused pieces
```

<a id="sym-1604623"></a>

## FHighlightRecorder::OnMediaSample

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 60 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FHighlightRecorder::OnMediaSample(const AVEncoder::FMediaPacket & Sample)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604602)

<a id="sym-1604624"></a>

## FHighlightRecorder::Start

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 90 · function

```
void FHighlightRecorder::Start(const TArray<FString> & Args,UWorld *,FOutputDevice & Output)
```

AST · строки 90–111

```
94 Если (!Singleton)
96   Записывает в Singleton значение new FHighlightRecorder()
99 Если (Args.Num() > 1)
101   Вызывает Output.Logf(ELogVerbosity::Error, TEXT("zero or one parameter expected: Start [max_duration_secs=30.0]"))
102   Завершает вызов без значения
105 Объявляет — double MaxDurationSecs = 30;
106 Если (Args.Num() == 1)
108   Записывает в MaxDurationSecs значение FCString::Atod(*Args[0])
110 Вызывает Get()->Start(MaxDurationSecs)
```

<a id="sym-1604625"></a>

## FHighlightRecorder::StopCmd

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 113 · function

```
void FHighlightRecorder::StopCmd()
```

AST · строки 113–123

```
115 Если (!CheckSingleton())
117   Завершает вызов без значения
120 Вызывает Get()->Stop()
121 Операция — delete Singleton
122 Записывает в Singleton значение nullptr
```

<a id="sym-1604626"></a>

## FHighlightRecorder::PauseCmd

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 125 · function

```
void FHighlightRecorder::PauseCmd()
```

AST · строки 125–133

```
127 Если (!CheckSingleton())
129   Завершает вызов без значения
132 Вызывает Get()->Pause(true)
```

<a id="sym-1604627"></a>

## FHighlightRecorder::ResumeCmd

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 135 · function

```
void FHighlightRecorder::ResumeCmd()
```

AST · строки 135–143

```
137 Если (!CheckSingleton())
139   Завершает вызов без значения
142 Вызывает Get()->Pause(false)
```

<a id="sym-1604628"></a>

## FHighlightRecorder::SaveCmd

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 145 · function

```
void FHighlightRecorder::SaveCmd(const TArray<FString> & Args,UWorld *,FOutputDevice & Output)
```

AST · строки 145–178

```
147 Если (!CheckSingleton())
149   Завершает вызов без значения
152 Если (Args.Num() > 2)
154   Вызывает Output.Logf(ELogVerbosity::Error, TEXT("0-2 parameters expected: Save [filename=\"test.mp4\"] [max_duration_secs= ring buffer duration]"))
155   Завершает вызов без значения
158 Объявляет — FString Filename = "test.mp4";
159 Если (Args.Num() >= 1)
161   Записывает в Filename значение Args[0]
164 Объявляет — double MaxDurationSecs = 1 * 60 * 60;
165 Если (Args.Num() == 2)
167   Записывает в MaxDurationSecs значение FCString::Atod(*Args[1])
170 Вызывает Get()->SaveHighlight( *Filename, [](bool bRes, const FString& InFullPathToFile) { UE_LOGF(HighlightRecorder, Log, "saving done: %d", bRes); }, MaxDurationSecs )
```

<a id="sym-1604629"></a>

## FHighlightRecorder::SaveCmd::__anon9b37de5e0102

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 173 · function

```
FHighlightRecorder::SaveCmd::__anon9b37de5e0102(bool bRes, const FString& InFullPathToFile)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — []
174 Вызывает UE_LOGF(HighlightRecorder, Log, "saving done: %d", bRes)
```

<a id="sym-1604630"></a>

## FHighlightRecorder::CheckSingleton

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 182 · function

```
bool FHighlightRecorder::CheckSingleton()
```

AST · строки 182–193

```
184 Если (Singleton)
186   Возвращает true
188 Иначе
190   Вызывает UE_LOGF(HighlightRecorder, Error, "HighlightRecorder not initialized.")
191   Возвращает false
```

<a id="sym-1604631"></a>

## FHighlightRecorder::Get

Source/Runtime/Windows/WindowsPlatformFeatures/Private/HighlightRecorder.h, строка 195 · function

```
FHighlightRecorder * FHighlightRecorder::Get()
```

AST · строки 195–199

```
197 Вызывает check(Singleton)
198 Возвращает Singleton
```

<a id="sym-1604632"></a>

## IMPLEMENT_MODULE

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsPlatformFeatures.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FWindowsPlatformFeaturesModule,WindowsPlatformFeatures)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1604633"></a>

## FWindowsPlatformFeaturesModule::FWindowsPlatformFeaturesModule

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsPlatformFeatures.cpp, строка 12 · function

```
FWindowsPlatformFeaturesModule::FWindowsPlatformFeaturesModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1604634"></a>

## FWindowsPlatformFeaturesModule::GetVideoRecordingSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsPlatformFeatures.cpp, строка 16 · function

```
IVideoRecordingSystem * FWindowsPlatformFeaturesModule::GetVideoRecordingSystem()
```

AST · строки 16–24

```
18 Если (!VideoRecordingSystem)
20   Записывает в VideoRecordingSystem значение MakeShared<FWindowsVideoRecordingSystem>()
23 Возвращает VideoRecordingSystem.Get()
```

<a id="sym-1604635"></a>

## FWindowsPlatformFeaturesModule::RegisterVideoRecordingSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsPlatformFeatures.cpp, строка 26 · function

```
void FWindowsPlatformFeaturesModule::RegisterVideoRecordingSystem(TSharedPtr<IVideoRecordingSystem> InVideoRecordingSystem)
```

Выполняет присваивание VideoRecordingSystem из InVideoRecordingSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в VideoRecordingSystem значение InVideoRecordingSystem
```

<a id="sym-1604636"></a>

## FWindowsPlatformFeaturesModule::GetSaveGameSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsPlatformFeatures.cpp, строка 31 · function

```
ISaveGameSystem * FWindowsPlatformFeaturesModule::GetSaveGameSystem()
```

AST · строки 31–63

```
33 Объявляет — static ISaveGameSystem* SaveGameSystem = nullptr;
34 Объявляет — static bool bIniChecked = false;
35 Если (!SaveGameSystem || !bIniChecked)
37   Объявляет — ISaveGameSystemModule* SaveGameSystemModule = nullptr;
38   Если (!GEngineIni.IsEmpty())
40     Объявляет — FString SaveGameModule;
41     Вызывает GConfig->GetString(TEXT("PlatformFeatures"), TEXT("SaveGameSystemModule"), SaveGameModule, GEngineIni)
43     Если (!SaveGameModule.IsEmpty())
45       Записывает в SaveGameSystemModule значение FModuleManager::LoadModulePtr<ISaveGameSystemModule>(*SaveGameModule)
46       Если (SaveGameSystemModule != nullptr)
49         Записывает в SaveGameSystem значение SaveGameSystemModule->GetSaveGameSystem()
52     Записывает в bIniChecked значение true
55   Если (SaveGameSystem == nullptr)
58     Записывает в SaveGameSystem значение IPlatformFeaturesModule::GetSaveGameSystem()
62 Возвращает SaveGameSystem
```

<a id="sym-1604637"></a>

## FWindowsPlatformFeaturesModule::StartupModule

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsPlatformFeatures.cpp, строка 66 · function

```
void FWindowsPlatformFeaturesModule::StartupModule()
```

AST · строки 66–69

```
68 Вызывает FModuleManager::Get().LoadModule(TEXT("GameplayMediaEncoder"))
```

<a id="sym-1604638"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 20 · prototype

```
DEFINE_VIDEOSYSTEMRECORDING_STATS DEFINE_LOG_CATEGORY(WindowsVideoRecordingSystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1604639"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 21 · prototype

```
CSV_DEFINE_CATEGORY(WindowsVideoRecordingSystem,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1604640"></a>

## FWindowsVideoRecordingSystem::FWindowsScreenRecording::Disable

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 30 · function

```
bool FWindowsVideoRecordingSystem::FWindowsScreenRecording::Disable()
```

Возвращает результат DisableInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает DisableInternal()
```

<a id="sym-1604641"></a>

## FWindowsVideoRecordingSystem::FWindowsScreenRecording::Enable

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 35 · function

```
bool FWindowsVideoRecordingSystem::FWindowsScreenRecording::Enable()
```

Возвращает результат EnableInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает EnableInternal()
```

<a id="sym-1604642"></a>

## FWindowsVideoRecordingSystem::FWindowsScreenRecording::FWindowHandle::FWindowHandle

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 43 · function

```
FWindowsVideoRecordingSystem::FWindowsScreenRecording::FWindowHandle::FWindowHandle()
```

AST · строки 43–43

```
43 Инициализирует — : WindowsHandle(0), Affinity(0), bIsSupported(false), DisableCount(0)
43 Пустое тело функции.
```

<a id="sym-1604643"></a>

## FWindowsVideoRecordingSystem::FWindowsScreenRecording::DisableInternal

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 50 · function

```
bool FWindowsVideoRecordingSystem::FWindowsScreenRecording::DisableInternal()
```

AST · строки 50–70

```
52 Если (GetCurrentlyActiveHandle())
54   Вызывает check(CurrentHandle.IsValid())
55   Если (FPlatformAtomics::InterlockedIncrement(&CurrentHandle->DisableCount) == 1)
57     Если (SetWindowDisplayAffinity(CurrentHandle->WindowsHandle, WDA_MONITOR))
59       Возвращает true
61     Иначе
64       Возвращает false
67   Возвращает true
69 Возвращает false
```

<a id="sym-1604644"></a>

## FWindowsVideoRecordingSystem::FWindowsScreenRecording::EnableInternal

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 72 · function

```
bool FWindowsVideoRecordingSystem::FWindowsScreenRecording::EnableInternal()
```

AST · строки 72–99

```
74 Если (GetCurrentlyActiveHandle())
76   Вызывает check(CurrentHandle.IsValid())
80   Если (FPlatformAtomics::AtomicRead_Relaxed(&CurrentHandle->DisableCount) > 0)
82     Если (FPlatformAtomics::InterlockedDecrement(&CurrentHandle->DisableCount) == 0)
84       Если (SetWindowDisplayAffinity(CurrentHandle->WindowsHandle, CurrentHandle->Affinity))
86         Возвращает true
88       Иначе
91         Возвращает false
96   Возвращает true
98 Возвращает false
```

<a id="sym-1604645"></a>

## FWindowsVideoRecordingSystem::FWindowsScreenRecording::CreateCurrentHandle

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 101 · function

```
TUniquePtr<FWindowHandle> FWindowsVideoRecordingSystem::FWindowsScreenRecording::CreateCurrentHandle()
```

AST · строки 101–120

```
103 Объявляет — TUniquePtr<FWindowHandle> NewHandle(new FWindowHandle);
104 Объявляет — HRESULT res;
105 Записывает в res значение DwmIsCompositionEnabled(&NewHandle->bIsSupported)
106 Если (res == S_OK)
108   Если (NewHandle->bIsSupported)
110     Если ((NewHandle->WindowsHandle = GetWindowHandleInternal()) != 0)
112       Если ((NewHandle->bIsSupported = GetWindowDisplayAffinity(NewHandle->WindowsHandle, &NewHandle->Affinity)) != false)
114         Возвращает MoveTemp(NewHandle)
119 Возвращает nullptr
```

<a id="sym-1604646"></a>

## FWindowsVideoRecordingSystem::FWindowsScreenRecording::GetWindowHandleInternal

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 121 · function

```
HWND FWindowsVideoRecordingSystem::FWindowsScreenRecording::GetWindowHandleInternal()
```

Возвращает результат GetActiveWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–125

```
124 Возвращает GetActiveWindow()
```

<a id="sym-1604647"></a>

## FWindowsVideoRecordingSystem::FWindowsScreenRecording::GetCurrentlyActiveHandle

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 127 · function

```
bool FWindowsVideoRecordingSystem::FWindowsScreenRecording::GetCurrentlyActiveHandle()
```

AST · строки 127–151

```
129 Объявляет — TUniquePtr<FWindowHandle> Now = CreateCurrentHandle();
130 Если (Now.IsValid())
132   Если (CurrentHandle.IsValid() && CurrentHandle->WindowsHandle != Now->WindowsHandle)
137     Вызывает CurrentHandle.Reset()
139   Если (!CurrentHandle.IsValid())
141     Записывает в CurrentHandle значение MoveTemp(Now)
143   Возвращает true
145 Иначе
148   Вызывает CurrentHandle.Reset()
150 Возвращает false
```

<a id="sym-1604648"></a>

## FWindowsVideoRecordingSystem::FWindowsVideoRecordingSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 159 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FWindowsVideoRecordingSystem::FWindowsVideoRecordingSystem()
```

AST · строки 159–164

```
161 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
163 Вызывает EnableRecording(true)
```

<a id="sym-1604649"></a>

## FWindowsVideoRecordingSystem::~FWindowsVideoRecordingSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 168 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FWindowsVideoRecordingSystem::~FWindowsVideoRecordingSystem()
```

AST · строки 168–173

```
170 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
172 Вызывает EnableRecording(false)
```

<a id="sym-1604650"></a>

## FWindowsVideoRecordingSystem::EnableRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 176 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FWindowsVideoRecordingSystem::EnableRecording(bool bEnableRecording)
```

AST · строки 176–211

```
178 Вызывает SCOPE_CYCLE_COUNTER(STAT_VideoRecordingSystem_EnableRecording)
179 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, EnableRecording)
181 Если (!FApp::CanEverRender())
183   Вызывает UE_LOGF(WindowsVideoRecordingSystem, Warning, "Can't enable recording because this App can't render.")
184   Завершает вызов без значения
187 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
188 Если (bEnableRecording && !Recorder)
190   Вызывает Recorder.Reset(new FHighlightRecorder())
192 Иначе
192   Если (!bEnableRecording && Recorder)
194     Вызывает Recorder.Reset()
199 Если (!ScreenshotAndRecorderHandler.IsValid())
201   Вызывает ScreenshotAndRecorderHandler.Reset(new FWindowsScreenRecording)
203 Если (bEnableRecording)
205   Вызывает ScreenshotAndRecorderHandler->Enable()
207 Иначе
209   Вызывает ScreenshotAndRecorderHandler->Disable()
```

<a id="sym-1604651"></a>

## FWindowsVideoRecordingSystem::IsEnabled

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 213 · function

```
bool FWindowsVideoRecordingSystem::IsEnabled() const
```

AST · строки 213–217

```
215 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
216 Возвращает Recorder.Get()==nullptr ? false : true
```

<a id="sym-1604652"></a>

## FWindowsVideoRecordingSystem::NextRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 219 · function

```
void FWindowsVideoRecordingSystem::NextRecording()
```

AST с фрагментами · строки 219–229

```
221 Если (Parameters.bAutoContinue)
223   Записывает в CurrentFilename значение FString::Printf(TEXT("%s_%" UINT64_FMT ".mp4"), *BaseFilename, ++RecordingIndex)
225 Иначе
227   Записывает в CurrentFilename значение BaseFilename + TEXT(".mp4")
```

<a id="sym-1604653"></a>

## FWindowsVideoRecordingSystem::NewRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 231 · function

```
bool FWindowsVideoRecordingSystem::NewRecording(const TCHAR * DestinationFileName,FVideoRecordingParameters InParameters)
```

AST · строки 231–283

```
233 Вызывает SCOPE_CYCLE_COUNTER(STAT_VideoRecordingSystem_NewRecording)
234 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, NewRecording)
236 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
238 Если (!IsEnabled())
240   Вызывает UE_LOGF(WindowsVideoRecordingSystem, Warning, "%ls : can't open a new recording. Recording is disabled", __FUNCTIONW__)
241   Возвращает false
244 Если (RecordState != EVideoRecordingState::None)
246   Вызывает UE_LOGF(WindowsVideoRecordingSystem, Warning, "FWindowsVideoRecordingSystem::NewRecording: can't open a new recording, one is already in progress.")
247   Возвращает false
250 Записывает в Parameters значение InParameters
252 Записывает в RecordingIndex значение 0
253 Записывает в BaseFilename значение "recording"
254 Записывает в CyclesBeforePausing значение 0
255 Записывает в CurrentStartRecordingCycles значение 0
257 Если (DestinationFileName != nullptr)
259   Записывает в BaseFilename значение DestinationFileName
262 Вызывает NextRecording()
264 Если (Recorder->GetState() == FHighlightRecorder::EState::Stopped)
267   Если (Recorder->Start(double(Parameters.RecordingLengthSeconds)) == false)
270     Возвращает false
273 Объявляет — bool bPauseRet = Recorder->Pause(true);
274 Вызывает check(bPauseRet)
275 Записывает в RecordState значение EVideoRecordingState::Paused
277 Если (Parameters.bAutoStart)
279   Вызывает StartRecording()
282 Возвращает true
```

<a id="sym-1604654"></a>

## FWindowsVideoRecordingSystem::StartRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 285 · function

```
void FWindowsVideoRecordingSystem::StartRecording()
```

AST · строки 285–312

```
287 Вызывает SCOPE_CYCLE_COUNTER(STAT_VideoRecordingSystem_StartRecording)
288 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, StartRecording)
290 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
292 Если (RecordState != EVideoRecordingState::Paused)
294   Вызывает UE_LOGF(WindowsVideoRecordingSystem, Warning, "%ls: can't start recording, invalid state", __FUNCTIONW__)
295   Завершает вызов без значения
298 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Log, "%ls: starting a recording", __FUNCTIONW__)
300 Если (Recorder->GetState() == FHighlightRecorder::EState::Stopped)
302   Вызывает Recorder->Start(double(Parameters.RecordingLengthSeconds))
304 Если (Recorder->GetState() == FHighlightRecorder::EState::Paused)
306   Объявляет — bool bPauseRet = Recorder->Pause(false);
307   Вызывает check(bPauseRet)
310 Записывает в RecordState значение EVideoRecordingState::Recording
311 Записывает в CurrentStartRecordingCycles значение FPlatformTime::Cycles64()
```

<a id="sym-1604655"></a>

## FWindowsVideoRecordingSystem::PauseRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 314 · function

```
void FWindowsVideoRecordingSystem::PauseRecording()
```

AST · строки 314–335

```
316 Вызывает SCOPE_CYCLE_COUNTER(STAT_VideoRecordingSystem_PauseRecording)
317 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, PauseRecording)
319 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
321 Если (RecordState != EVideoRecordingState::Recording)
323   Вызывает UE_LOGF(WindowsVideoRecordingSystem, Warning, "%ls: can't pause recording, invalid state.", __FUNCTIONW__)
324   Завершает вызов без значения
327 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Log, "%ls: pausing a recording", __FUNCTIONW__)
329 Обновляет CyclesBeforePausing операцией += с FPlatformTime::Cycles64() - CurrentStartRecordingCycles
331 Объявляет — bool bPauseRet = Recorder->Pause(true);
332 Вызывает check(bPauseRet)
334 Записывает в RecordState значение EVideoRecordingState::Paused
```

<a id="sym-1604656"></a>

## FWindowsVideoRecordingSystem::GetMinimumRecordingSeconds

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 337 · function

```
uint64 FWindowsVideoRecordingSystem::GetMinimumRecordingSeconds() const
```

AST · строки 337–340

```
339 Возвращает 6
```

<a id="sym-1604657"></a>

## FWindowsVideoRecordingSystem::GetMaximumRecordingSeconds

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 342 · function

```
uint64 FWindowsVideoRecordingSystem::GetMaximumRecordingSeconds() const
```

AST · строки 342–345

```
344 Возвращает 900
```

<a id="sym-1604658"></a>

## FWindowsVideoRecordingSystem::GetCurrentRecordingSeconds

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 347 · function

```
float FWindowsVideoRecordingSystem::GetCurrentRecordingSeconds() const
```

AST · строки 347–352

```
349 Объявляет — float Ret = float((FPlatformTime::Cycles64() - CurrentStartRecordingCycles + CyclesBeforePausing) * FPlatformTime::GetSecondsPerCycle());
350 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls: reporting %f", __FUNCTIONW__, Ret)
351 Возвращает Ret
```

<a id="sym-1604659"></a>

## FWindowsVideoRecordingSystem::FinalizeRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 355 · function

```
void FWindowsVideoRecordingSystem::FinalizeRecording(const bool bSaveRecording,const FText & Title,const FText & Comment,const bool bStopAutoContinue)
```

AST · строки 355–393

```
357 Вызывает SCOPE_CYCLE_COUNTER(STAT_VideoRecordingSystem_FinalizeRecording)
358 Вызывает CSV_SCOPED_TIMING_STAT(WindowsVideoRecordingSystem, FinalizeRecording)
360 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
362 Если (RecordState == EVideoRecordingState::None)
364   Вызывает UE_LOGF(WindowsVideoRecordingSystem, Warning, "%ls: can't finalize recording, invalid state.", __FUNCTIONW__)
365   Завершает вызов без значения
368 Если (bSaveRecording)
370   Объявляет — bool bRet = Recorder->SaveHighlight(*CurrentFilename, [this, bStopAutoContinue](bool bRes, const FString& InFullPathToFile) { // Execute the Finalize event on the GameThread FGraphEventRef FinalizeEvent = FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateRaw(this, &FWindowsVideoRecordingSystem::FinalizeCallbackOnGameThread, bRes, Parameters.bAutoContinue && !bStopAutoContinue, InFullPathToFile, true), TStatId(), nullptr, ENamedThreads::GameThread); }, double(Parameters.RecordingLengthSeconds));
379   Если (!bRet)
381     Вызывает UE_LOGF(WindowsVideoRecordingSystem, Warning, "%ls: can't finalize recording.", __FUNCTIONW__)
382     Завершает вызов без значения
385   Записывает в RecordState значение EVideoRecordingState::Finalizing
387 Иначе
390   Вызывает FinalizeCallbackOnGameThread(false, Parameters.bAutoContinue && !bStopAutoContinue, CurrentFilename, false)
```

<a id="sym-1604660"></a>

## FWindowsVideoRecordingSystem::FinalizeRecording::__anon7b29b7af0102

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 371 · function

```
FWindowsVideoRecordingSystem::FinalizeRecording::__anon7b29b7af0102(bool bRes, const FString& InFullPathToFile)
```

Лямбда AST · строки 371–377

```
370 Захват лямбды — [this, bStopAutoContinue]
373 Объявляет — FGraphEventRef FinalizeEvent = FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateRaw(this, &FWindowsVideoRecordingSystem::FinalizeCallbackOnGameThread, bRes, Parameters.bAutoContinue && !bStopAutoContinue, InFullPathToFile, true), TStatId(), nullptr, ENamedThreads::GameThread);
```

<a id="sym-1604661"></a>

## FWindowsVideoRecordingSystem::FinalizeCallbackOnGameThread

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 395 · function

```
void FWindowsVideoRecordingSystem::FinalizeCallbackOnGameThread(bool bSaved,bool bAutoContinue,FString Path,bool bBroadcast)
```

AST с фрагментами · строки 395–417

```
397 Вызывает UE_LOGF(WindowsVideoRecordingSystem, Verbose, "%ls", __FUNCTIONW__)
398 Записывает в RecordState значение EVideoRecordingState::None
400 Если (bAutoContinue)
402   Вызывает NextRecording()
403   Записывает в RecordState значение EVideoRecordingState::Recording
405 Иначе
407   Вызывает Recorder->Stop()
410 Если (bBroadcast)
412   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnVideoRecordingFinalized.Broadcast(bSaved, Path);
414   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1604662"></a>

## FWindowsVideoRecordingSystem::GetRecordingState

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.cpp, строка 419 · function

```
EVideoRecordingState FWindowsVideoRecordingSystem::GetRecordingState() const
```

AST · строки 419–422

```
421 Возвращает RecordState
```

<a id="sym-1604663"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(WindowsVideoRecordingSystem,VeryVerbose,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1604664"></a>

## FWindowsVideoRecordingSystem::FWindowsVideoRecordingSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 26 · prototype

```
FWindowsVideoRecordingSystem::FWindowsVideoRecordingSystem()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается FWindowsVideoRecordingSystem(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1604665"></a>

## FWindowsVideoRecordingSystem::EnableRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 30 · prototype

```
void FWindowsVideoRecordingSystem::EnableRecording(const bool bEnableRecording)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604650)

Комментарий исходника

```
IVideoRecordingSystem interface
```

<a id="sym-1604666"></a>

## FWindowsVideoRecordingSystem::IsEnabled

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 31 · prototype

```
bool FWindowsVideoRecordingSystem::IsEnabled() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604651)

<a id="sym-1604667"></a>

## FWindowsVideoRecordingSystem::NewRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 32 · prototype

```
bool FWindowsVideoRecordingSystem::NewRecording(const TCHAR * DestinationFileName,FVideoRecordingParameters Parameters=FVideoRecordingParameters ())
```

[Разбор связанной реализации](symbols-1605.md#sym-1604653)

<a id="sym-1604668"></a>

## FWindowsVideoRecordingSystem::StartRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 33 · prototype

```
void FWindowsVideoRecordingSystem::StartRecording()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604654)

<a id="sym-1604669"></a>

## FWindowsVideoRecordingSystem::PauseRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 34 · prototype

```
void FWindowsVideoRecordingSystem::PauseRecording()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604655)

<a id="sym-1604670"></a>

## FWindowsVideoRecordingSystem::GetMinimumRecordingSeconds

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 35 · prototype

```
uint64 FWindowsVideoRecordingSystem::GetMinimumRecordingSeconds() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604656)

<a id="sym-1604671"></a>

## FWindowsVideoRecordingSystem::GetMaximumRecordingSeconds

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 36 · prototype

```
uint64 FWindowsVideoRecordingSystem::GetMaximumRecordingSeconds() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604657)

<a id="sym-1604672"></a>

## FWindowsVideoRecordingSystem::GetCurrentRecordingSeconds

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 37 · prototype

```
float FWindowsVideoRecordingSystem::GetCurrentRecordingSeconds() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604658)

<a id="sym-1604673"></a>

## FWindowsVideoRecordingSystem::FinalizeRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 38 · prototype

```
void FWindowsVideoRecordingSystem::FinalizeRecording(const bool bSaveRecording,const FText & Title,const FText & Comment,const bool bStopAutoContinue=true)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604659)

<a id="sym-1604674"></a>

## FWindowsVideoRecordingSystem::GetRecordingState

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 39 · prototype

```
EVideoRecordingState FWindowsVideoRecordingSystem::GetRecordingState() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604662)

<a id="sym-1604675"></a>

## FWindowsVideoRecordingSystem::NextRecording

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 42 · prototype

```
void FWindowsVideoRecordingSystem::NextRecording()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604652)

<a id="sym-1604676"></a>

## FWindowsVideoRecordingSystem::FinalizeCallbackOnGameThread

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WindowsVideoRecordingSystem.h, строка 43 · prototype

```
void FWindowsVideoRecordingSystem::FinalizeCallbackOnGameThread(bool bSaved,bool bAutoContinue,FString Path,bool bBroadcast)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604661)

<a id="sym-1604677"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.cpp, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(MP4,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1604678"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(MP4)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1604679"></a>

## FWmfMp4Writer::Initialize

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.cpp, строка 17 · function

```
bool FWmfMp4Writer::Initialize(const TCHAR * Filename)
```

AST · строки 17–22

```
19 Вызывает CHECK_HR(MFCreateSinkWriterFromURL(Filename, nullptr, nullptr, Writer.GetInitReference()))
20 Вызывает UE_LOGF(WMF, Verbose, "Initialised Mp4Writer for %ls", Filename)
21 Возвращает true
```

<a id="sym-1604680"></a>

## FWmfMp4Writer::CreateAudioStream

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.cpp, строка 25 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<DWORD> FWmfMp4Writer::CreateAudioStream(const FString & Codec,const AVEncoder::FAudioConfig & Config)
```

AST с фрагментами · строки 25–61

```
27 Объявляет — GUID Format;
28 Объявляет — int AudioBitsPerSample = 0;
29 Если (Codec=="aac")
31   Записывает в Format значение MFAudioFormat_AAC
32   Записывает в AudioBitsPerSample значение 16
34 Ветка препроцессора — #if 0
35   Объявляет — else if (Codec=="mp3")
37   Записывает в Format значение MFAudioFormat_MP3
38   Записывает в AudioBitsPerSample значение 16
41 Операция — else { UE_LOGF(WMF, Error, "FWmfMp4Writer doesn't support codec %ls", *Codec)
44 Возвращает {}
```

<a id="sym-1604681"></a>

## FWmfMp4Writer::CreateVideoStream

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.cpp, строка 65 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<DWORD> FWmfMp4Writer::CreateVideoStream(const FString & Codec,const AVEncoder::FVideoConfig & Config)
```

AST с фрагментами · строки 65–99

```
67 Объявляет — GUID Format;
68 Если (Codec == "h264")
70   Записывает в Format значение MFVideoFormat_H264
72 Ветка препроцессора — #if 0
73   Объявляет — else if (Codec == "h265")
75   Записывает в Format значение MFVideoFormat_H265
78 Операция — else { UE_LOGF(WMF, Error, "FWmfMp4Writer doesn't support codec %ls", *Codec)
81 Возвращает {}
```

<a id="sym-1604682"></a>

## FWmfMp4Writer::Start

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.cpp, строка 102 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FWmfMp4Writer::Start()
```

AST · строки 102–106

```
104 Вызывает CHECK_HR(Writer->BeginWriting())
105 Возвращает true
```

<a id="sym-1604683"></a>

## FWmfMp4Writer::Write

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.cpp, строка 109 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FWmfMp4Writer::Write(const AVEncoder::FMediaPacket & InSample,DWORD StreamIndex)
```

AST · строки 109–139

```
111 Объявляет — AVEncoder::FIMFSampleWrapper Sample { InSample.Type };
113 Если (!Sample.CreateSample())
115   Возвращает false
118 Объявляет — TRefCountPtr<IMFMediaBuffer> WmfBuffer;
119 Вызывает CHECK_HR_DEFAULT(MFCreateAlignedMemoryBuffer(InSample.Data.Num(), MF_1_BYTE_ALIGNMENT, WmfBuffer.GetInitReference()))
120 Объявляет — uint8* Dst = nullptr;
121 Вызывает CHECK_HR_DEFAULT(WmfBuffer->Lock(&Dst, nullptr, nullptr))
122 Вызывает FMemory::Memcpy(Dst, InSample.Data.GetData(), InSample.Data.Num())
123 Вызывает CHECK_HR_DEFAULT(WmfBuffer->Unlock())
125 Вызывает WmfBuffer->SetCurrentLength(InSample.Data.Num())
126 Вызывает Sample.GetSample()->AddBuffer(WmfBuffer)
127 Вызывает Sample.SetTime(InSample.Timestamp)
128 Вызывает Sample.SetDuration(InSample.Duration)
129 Если (InSample.IsVideoKeyFrame() || InSample.Type == AVEncoder::EPacketType::Audio)
131   Вызывает Sample.SetIsKeyFrame()
134 Вызывает CHECK_HR(Writer->WriteSample(StreamIndex, const_cast<IMFSample*>(Sample.GetSample())))
136 Вызывает UE_LOGF(MP4, VeryVerbose, "stream #%d: time %.3f, duration %.3f%ls", StreamIndex, Sample.GetTime().GetTotalSeconds(), Sample.GetDuration().GetTotalSeconds(), InSample.IsVideoKeyFrame() ? TEXT(", key-frame") : TEXT(""))
138 Возвращает true
```

<a id="sym-1604684"></a>

## FWmfMp4Writer::Finalize

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.cpp, строка 142 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FWmfMp4Writer::Finalize()
```

AST · строки 142–148

```
144 Вызывает CHECK_HR(Writer->Finalize())
145 Вызывает UE_LOGF(WMF, VeryVerbose, "Closed .mp4")
147 Возвращает true
```

<a id="sym-1604685"></a>

## FWmfMp4Writer::Initialize

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.h, строка 15 · prototype

```
bool FWmfMp4Writer::Initialize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604679)

<a id="sym-1604686"></a>

## FWmfMp4Writer::CreateAudioStream

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.h, строка 21 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<DWORD> FWmfMp4Writer::CreateAudioStream(const FString & Codec,const AVEncoder::FAudioConfig & Config)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604680)

<a id="sym-1604687"></a>

## FWmfMp4Writer::CreateVideoStream

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.h, строка 26 · prototype

```
TOptional<DWORD> FWmfMp4Writer::CreateVideoStream(const FString & Codec,const AVEncoder::FVideoConfig & Config)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604681)

Комментарий исходника

```
Create a video stream and return the its index on success
```

<a id="sym-1604688"></a>

## FWmfMp4Writer::Write

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.h, строка 28 · prototype

```
bool FWmfMp4Writer::Write(const AVEncoder::FMediaPacket & InSample,DWORD StreamIndex)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604683)

<a id="sym-1604689"></a>

## FWmfMp4Writer::Start

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.h, строка 31 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FWmfMp4Writer::Start()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604682)

<a id="sym-1604690"></a>

## FWmfMp4Writer::Finalize

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfMp4Writer.h, строка 32 · prototype

```
bool FWmfMp4Writer::Finalize()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604684)

<a id="sym-1604691"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfPrivate.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(WMF,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1604692"></a>

## GetComErrorDescription

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfPrivate.h, строка 24 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END const FString GetComErrorDescription(HRESULT Res)
```

AST · строки 24–42

```
26 Объявляет — const uint32 BufSize = 4096;
27 Объявляет — WIDECHAR buffer[4096];
28 Если (::FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM, nullptr, Res, MAKELANGID(LANG_NEUTRAL, SUBLANG_NEUTRAL), buffer, sizeof(buffer) / sizeof(*buffer), nullptr))
36   Возвращает buffer
38 Иначе
40   Возвращает TEXT("[cannot find error description]")
```

<a id="sym-1604693"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.cpp, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(WmfRingBuffer,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1604694"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(WmfRingBuffer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1604695"></a>

## FWmfRingBuffer::Push

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FWmfRingBuffer::Push(AVEncoder::FMediaPacket && Sample)
```

AST · строки 11–68

```
13 Вызывает check(MaxDuration != 0)
15 Объявляет — FScopeLock Lock(&Mutex);
18 Если (Samples.Num() == 0 && Sample.Type == AVEncoder::EPacketType::Audio)
22 Иначе
22   Если (Samples.Num() == 0)
24     Вызывает Samples.Add(MoveTemp(Sample))
26   Иначе
30     Объявляет — FTimespan TimestampToInsert = Sample.Timestamp;
32     Объявляет — bool bIsSampleVideoKeyFrame = Sample.IsVideoKeyFrame();
34     Объявляет — int i = Samples.Num() - 1;
35     Цикл с условием — while (true)
37       Если (Samples[i].Type == Sample.Type // don't change order of same stream cos video is not strictly timestamp-ordered (B-Frames) || TimestampToInsert >= Samples[i].Timestamp)
40         Вызывает Samples.Insert(MoveTemp(Sample), i + 1)
41         Выходит из ближайшего цикла или switch — break;
44       Если (i == 0)
46         Если (Sample.Type == AVEncoder::EPacketType::Video)
48           Вызывает Samples.Insert(MoveTemp(Sample), 0)
53         Выходит из ближайшего цикла или switch — break;
56       Операция — --i
60     Если (!bCleanupPaused && bIsSampleVideoKeyFrame)
62       Цикл с условием — while (GetDuration() > GetMaxDuration())
64         Вызывает Cleanup()
```

<a id="sym-1604696"></a>

## FWmfRingBuffer::Cleanup

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.cpp, строка 71 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FWmfRingBuffer::Cleanup()
```

AST с фрагментами · строки 71–111

```
74 Объявляет — FScopeLock Lock(&Mutex);
76 Вызывает check(Samples.Num() != 0)
78 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(Samples[0].IsVideoKeyFrame());
80 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // find the second key-frame int i = 1;
84 Объявляет — bool bFound = false;
85 Цикл — for (; i != Samples.Num(); ++i)
87   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
95 Вызывает check(bFound)
98 Вызывает Samples.RemoveAt(0, i, EAllowShrinking::No)
99 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(Samples[0].IsVideoKeyFrame());
101 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_LOGF(WmfRingBuffer, VeryVerbose, "%d samples, %.3f s, %.3f - %.3f:%.3f", Samples.Num(), GetDuration().GetTotalSeconds(), Samples[0].Timestamp.GetTotalSeconds(), Samples.Last().Timestamp.GetTotalSeconds(), Samples.Last().Duration.GetTotalSeconds());
110 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1604697"></a>

## FWmfRingBuffer::PauseCleanup

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.cpp, строка 113 · function

```
void FWmfRingBuffer::PauseCleanup(bool bPause)
```

Выполняет присваивание bCleanupPaused из bPause. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в bCleanupPaused значение bPause
```

<a id="sym-1604698"></a>

## FWmfRingBuffer::GetDuration

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.cpp, строка 118 · function

```
FTimespan FWmfRingBuffer::GetDuration() const
```

AST с фрагментами · строки 118–130

```
120 Если (Samples.Num() == 0)
122   Возвращает 0
127 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Samples.Last().Timestamp
128 Операция — + Samples.Last().Duration - Samples[0].Timestamp
129 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1604699"></a>

## FWmfRingBuffer::GetCopy

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.cpp, строка 133 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<AVEncoder::FMediaPacket> FWmfRingBuffer::GetCopy()
```

AST · строки 133–144

```
135 Объявляет — FScopeLock Lock(&Mutex);
137 Объявляет — TArray<AVEncoder::FMediaPacket> Copy;
141 Записывает в Copy значение Samples
143 Возвращает Copy
```

<a id="sym-1604700"></a>

## FWmfRingBuffer::Reset

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.cpp, строка 147 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FWmfRingBuffer::Reset()
```

AST · строки 147–151

```
149 Объявляет — FScopeLock Lock(&Mutex);
150 Вызывает Samples.Empty()
```

<a id="sym-1604701"></a>

## FWmfRingBuffer::GetMaxDuration

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.h, строка 13 · function

```
FTimespan FWmfRingBuffer::GetMaxDuration() const
```

AST · строки 13–16

```
15 Возвращает MaxDuration
```

<a id="sym-1604702"></a>

## FWmfRingBuffer::SetMaxDuration

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.h, строка 18 · function

```
void FWmfRingBuffer::SetMaxDuration(FTimespan InMaxDuration)
```

Выполняет присваивание MaxDuration из InMaxDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в MaxDuration значение InMaxDuration
```

<a id="sym-1604703"></a>

## FWmfRingBuffer::GetDuration

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.h, строка 23 · prototype

```
FTimespan FWmfRingBuffer::GetDuration() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604698)

<a id="sym-1604704"></a>

## FWmfRingBuffer::PauseCleanup

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.h, строка 25 · prototype

```
void FWmfRingBuffer::PauseCleanup(bool bPause)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604697)

<a id="sym-1604705"></a>

## FWmfRingBuffer::Push

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.h, строка 28 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FWmfRingBuffer::Push(AVEncoder::FMediaPacket && Sample)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604695)

<a id="sym-1604706"></a>

## FWmfRingBuffer::GetCopy

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.h, строка 30 · prototype

```
TArray<AVEncoder::FMediaPacket> FWmfRingBuffer::GetCopy()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604699)

<a id="sym-1604707"></a>

## FWmfRingBuffer::Reset

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.h, строка 33 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FWmfRingBuffer::Reset()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604700)

<a id="sym-1604708"></a>

## FWmfRingBuffer::Cleanup

Source/Runtime/Windows/WindowsPlatformFeatures/Private/WmfRingBuffer.h, строка 36 · prototype

```
void FWmfRingBuffer::Cleanup()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604696)

<a id="sym-1604709"></a>

## FWindowsPlatformFeaturesModule::FWindowsPlatformFeaturesModule

Source/Runtime/Windows/WindowsPlatformFeatures/Public/WindowsPlatformFeatures.h, строка 13 · prototype

```
FWindowsPlatformFeaturesModule::FWindowsPlatformFeaturesModule()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604633)

Комментарий исходника

```
Creates a new instance of the audio device implemented by the module.
```

<a id="sym-1604710"></a>

## FWindowsPlatformFeaturesModule::GetVideoRecordingSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Public/WindowsPlatformFeatures.h, строка 15 · prototype

```
IVideoRecordingSystem * FWindowsPlatformFeaturesModule::GetVideoRecordingSystem()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604634)

<a id="sym-1604711"></a>

## FWindowsPlatformFeaturesModule::GetSaveGameSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Public/WindowsPlatformFeatures.h, строка 16 · prototype

```
class:ISaveGameSystem * FWindowsPlatformFeaturesModule::GetSaveGameSystem()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604636)

<a id="sym-1604712"></a>

## FWindowsPlatformFeaturesModule::RegisterVideoRecordingSystem

Source/Runtime/Windows/WindowsPlatformFeatures/Public/WindowsPlatformFeatures.h, строка 18 · prototype

```
void FWindowsPlatformFeaturesModule::RegisterVideoRecordingSystem(TSharedPtr<IVideoRecordingSystem> VideoRecordingSystem)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604635)

<a id="sym-1604713"></a>

## FWindowsPlatformFeaturesModule::StartupModule

Source/Runtime/Windows/WindowsPlatformFeatures/Public/WindowsPlatformFeatures.h, строка 21 · prototype

```
void FWindowsPlatformFeaturesModule::StartupModule()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604637)

<a id="sym-1604714"></a>

## FFastXmlImpl::FFastXmlImpl

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 19 · function

```
FFastXmlImpl::FFastXmlImpl(IFastXmlCallback * InitCallback,TCHAR * InitXmlFileContents,const SIZE_T InitXmlFileContentsLength,FFeedbackContext * InitFeedbackContext)
```

AST · строки 19–40

```
20 Инициализирует — : Callback( InitCallback ), XmlFileContents( InitXmlFileContents ), XmlFileContentsLength( InitXmlFileContentsLength ), FeedbackContext( InitFeedbackContext )
27 Вызывает memset( CharacterTypeMap, (int)ECharType::Data, sizeof( CharacterTypeMap ) )
28 Записывает в CharacterTypeMap[ 0 ] значение ECharType::EndOfFile
29 Записывает в CharacterTypeMap[ L' ' ] значение CharacterTypeMap[ L'\t' ] = ECharType::Whitespace
30 Записывает в CharacterTypeMap[ L'/' ] значение CharacterTypeMap[ L'>' ] = CharacterTypeMap[ L'?' ] = ECharType::EndOfElement
31 Записывает в CharacterTypeMap[ L'\n' ] значение CharacterTypeMap[ L'\r' ] = ECharType::EndOfLine
34 Записывает в StackIndex значение 0
35 Цикл — for( uint32 StackLevel = 0; StackLevel < ( MaxStackDepth + 1 ); StackLevel++ )
37   Записывает в Stack[ StackLevel ] значение nullptr
38   Записывает в IsStackAllocated[ StackLevel ] значение false
```

<a id="sym-1604715"></a>

## FFastXmlImpl::~FFastXmlImpl

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 43 · function

```
FFastXmlImpl::~FFastXmlImpl(void)
```

AST · строки 43–56

```
45 Записывает в StackIndex значение 0
47 Цикл — for( uint32 StackLevel = 0; StackLevel < ( StackIndex + 1 ); StackLevel++ )
49   Если ( IsStackAllocated[ StackLevel ] )
51     Вызывает FMemory::Free( (void*)Stack[ StackLevel ] )
52     Записывает в IsStackAllocated[ StackLevel ] значение false
54   Записывает в Stack[ StackLevel ] значение nullptr
```

<a id="sym-1604716"></a>

## FFastXmlImpl::ProcessXmlFile

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 59 · function

```
bool FFastXmlImpl::ProcessXmlFile(FText & OutErrorMessage,int32 & OutErrorLineNumber)
```

AST · строки 59–69

```
62 Объявляет — bool bResult = ProcessXmlFileInternal() && ( FeedbackContext == nullptr || !FeedbackContext->ReceivedUserCancel() );
65 Записывает в OutErrorMessage значение ErrorMessage
66 Записывает в OutErrorLineNumber значение LineNumber
68 Возвращает bResult
```

<a id="sym-1604717"></a>

## FFastXmlImpl::ProcessClose

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 75 · function

```
TCHAR * FFastXmlImpl::ProcessClose(const TCHAR Char,const TCHAR * Element,TCHAR * Buffer,const int32 AttributeCount,const TCHAR ** Attributes)
```

AST · строки 75–246

```
77 Если ( FeedbackContext != nullptr )
79   Вызывает FeedbackContext->UpdateProgress(UE_PTRDIFF_TO_INT32(Buffer - &XmlFileContents[0]), IntCastChecked<int32>(XmlFileContentsLength) )
82 Если ( Char == L'/' || Char == L'?' )
84   Объявляет — TCHAR* Slash = (TCHAR*)FCString::Strchr( Element, Char );
85   Если ( Slash )
87     Записывает в *Slash значение 0
90   Если ( Char == L'?' && FCString::Strcmp( Element, TEXT( "xml" ) ) == 0 )
92     Если ( !Callback->ProcessXmlDeclaration( 0, LineNumber ) )
94       Возвращает nullptr
97   Иначе
99     Если ( !Callback->ProcessElement( Element, 0, LineNumber ) )
101       Записывает в ErrorMessage значение LOCTEXT( "UserAbortedOnElement", "User aborted the parsing process" )
102       Возвращает nullptr
105     Вызывает check( AttributeCount % 2 == 0 )
106     Цикл — for( int32 AttributeIndex = 0; AttributeIndex < AttributeCount / 2; ++AttributeIndex )
108       Если ( !Callback->ProcessAttribute( Attributes[ AttributeIndex * 2 ], Attributes[ AttributeIndex * 2 + 1 ] ) )
110         Записывает в ErrorMessage значение LOCTEXT( "UserAbortedOnAttribute", "User aborted the parsing process" )
111         Возвращает nullptr
115     Вызывает PushElement( Element )
117     Объявляет — const TCHAR* Close = PopElement();
118     Если ( !Callback->ProcessClose( Close ) )
120       Возвращает nullptr
124   Если ( !Slash )
126     Операция — ++Buffer
129 Иначе
131   Записывает в Buffer значение SkipNextData( Buffer )
132   Объявляет — TCHAR* Data = Buffer;
133   Объявляет — TCHAR* DestData = 0;
134   Цикл с условием — while( *Buffer && *Buffer != L'<' )
136     Если ( IsCharTypeEqual(*Buffer, ECharType::EndOfLine) )
138       Если ( *Buffer == L'\r' )
140         Операция — LineNumber++
142       Записывает в DestData значение Buffer
143       Записывает в *DestData++ значение L' '
144       Записывает в Buffer значение SkipNextData( Buffer )
145       Цикл с условием — while( *Buffer && *Buffer != L'<' )
147         Если ( IsCharTypeEqual(*Buffer, ECharType::EndOfLine) )
149           Если ( *Buffer == L'\r' )
151             Операция — LineNumber++
153           Записывает в *DestData++ значение L' '
154           Записывает в Buffer значение SkipNextData( Buffer )
156         Иначе
158           Записывает в *DestData++ значение *Buffer++
161       Выходит из ближайшего цикла или switch — break;
163     Иначе
165       Операция — ++Buffer
169   Если ( *Buffer == L'<' )
171     Если ( DestData )
173       Записывает в *DestData значение 0
175     Иначе
177       Записывает в *Buffer значение 0
180     Операция — Buffer++
182     Если ( *Data == 0 )
184       Записывает в Data значение 0
187     Если ( !Callback->ProcessElement( Element, Data, LineNumber ) )
189       Записывает в ErrorMessage значение LOCTEXT( "UserAbortedOnElement", "User aborted the parsing process" )
190       Возвращает nullptr
193     Вызывает check( AttributeCount % 2 == 0 )
194     Цикл — for( int32 AttributeIndex = 0; AttributeIndex < AttributeCount / 2; ++AttributeIndex )
196       Если ( !Callback->ProcessAttribute( Attributes[ AttributeIndex * 2 ], Attributes[ AttributeIndex * 2 + 1 ] ) )
198         Записывает в ErrorMessage значение LOCTEXT( "UserAbortedOnAttribute", "User aborted the parsing process" )
199         Возвращает nullptr
203     Вызывает PushElement( Element )
206     Если ( Buffer[ 0 ] == L'!' && Buffer[ 1 ] == L'-' && Buffer[ 2 ] == L'-' )
208       Обновляет Buffer операцией += с 3
209       Цикл с условием — while( *Buffer && *Buffer == L' ' )
211         Операция — ++Buffer
214       Объявляет — TCHAR* Comment = Buffer;
215       Объявляет — TCHAR* CommentEnd = FCString::Strstr( Buffer, TEXT( "-->" ) );
216       Если ( CommentEnd )
218         Записывает в *CommentEnd значение 0
219         Записывает в Buffer значение CommentEnd + 3
220         Если ( !Callback->ProcessComment( Comment ) )
222           Записывает в ErrorMessage значение LOCTEXT( "UserAbortedOnComment", "User aborted the parsing process" )
223           Возвращает nullptr
227     Иначе
227       Если ( *Buffer == L'/' )
229         Записывает в Buffer значение ProcessClose( Buffer )
232   Иначе
234     Записывает в ErrorMessage значение LOCTEXT( "ElementDataNotTerminated", "Data portion of an element wasn't terminated properly" )
235     Возвращает nullptr
239 Если ( FeedbackContext != nullptr && FeedbackContext->ReceivedUserCancel() )
241   Записывает в Buffer значение nullptr
242   Записывает в ErrorMessage значение LOCTEXT( "UserAbortedOnFile", "User cancelled processing of this file" )
245 Возвращает Buffer
```

<a id="sym-1604718"></a>

## FFastXmlImpl::ProcessClose

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 249 · function

```
TCHAR * FFastXmlImpl::ProcessClose(TCHAR * Buffer)
```

AST · строки 249–279

```
251 Объявляет — const TCHAR* Start = PopElement();
252 Объявляет — const TCHAR* Close = Start;
253 Если ( Buffer[ 1 ] != L'>' )
255   Операция — Buffer++
256   Записывает в Close значение Buffer
258   Цикл с условием — while( *Buffer && *Buffer != L'>' )
260     Операция — Buffer++
263   Записывает в *Buffer значение 0
266 Если ( 0 != FCString::Strcmp( Start, Close ) )
268   Записывает в ErrorMessage значение LOCTEXT( "OpenCloseTagsNotMatched", "Open and closing tags do not match" )
269   Возвращает nullptr
272 Если ( !Callback->ProcessClose( Close ) )
274   Возвращает nullptr
276 Операция — ++Buffer
278 Возвращает Buffer
```

<a id="sym-1604719"></a>

## FFastXmlImpl::ProcessXmlFileInternal

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 282 · function

```
bool FFastXmlImpl::ProcessXmlFileInternal()
```

AST · строки 282–493

```
284 Записывает в LineNumber значение 1
286 Цикл — for( uint32 StackLevel = 0; StackLevel < ( StackIndex + 1 ); StackLevel++ )
288   Если ( !IsStackAllocated[ StackLevel ] )
290     Объявляет — const TCHAR* Text = Stack[ StackLevel ];
291     Если ( Text )
293       Объявляет — uint32 TextLength = (uint32)FCString::Strlen( Text );
294       Записывает в Stack[ StackLevel ] значение (const TCHAR*)FMemory::Malloc( TextLength * sizeof( TCHAR ) + sizeof( TCHAR ) )
295       Вызывает memcpy( (void*)Stack[ StackLevel ], Text, TextLength * sizeof( TCHAR ) + sizeof( TCHAR ) )
296       Записывает в IsStackAllocated[ StackLevel ] значение true
301 Объявляет — TCHAR* Element;
302 Объявляет — TCHAR* Buffer = &XmlFileContents[ 0 ];
303 Объявляет — TCHAR* AttributeDelimiter;
305 Цикл с условием — while( *Buffer )
307   Записывает в Buffer значение SkipNextData( Buffer )
308   Если ( *Buffer == 0 )
310     Выходит из ближайшего цикла или switch — break;
313   Если ( *Buffer == L'<' )
315     Операция — Buffer++
316     Если ( *Buffer == L'?' )
318       Операция — Buffer++
320     Иначе
320       Если ( Buffer[ 0 ] == L'!' && Buffer[ 1 ] == L'-' && Buffer[ 2 ] == L'-' )
322         Обновляет Buffer операцией += с 3
323         Цикл с условием — while( *Buffer && *Buffer == L' ' )
325           Операция — Buffer++
328         Объявляет — TCHAR* Comment = Buffer;
329         Объявляет — TCHAR* CommentEnd = FCString::Strstr( Buffer, TEXT( "-->" ) );
330         Если ( CommentEnd )
332           Записывает в *CommentEnd значение 0
333           Записывает в Buffer значение CommentEnd + 3
334           Если ( !Callback->ProcessComment( Comment ) )
336             Записывает в ErrorMessage значение LOCTEXT( "UserAbortedOnComment", "User aborted the parsing process" )
337             Возвращает false
340         Переходит к следующей итерации — continue;
344   Если ( *Buffer == L'/' )
346     Записывает в Buffer значение ProcessClose( Buffer )
347     Если ( !Buffer )
349       Возвращает false
352   Иначе
354     Если ( *Buffer == L'?' )
356       Операция — Buffer++
359     Записывает в Element значение Buffer
360     Объявляет — int32 AttributeCount = 0;
361     Объявляет — const TCHAR* Attributes[ MaxAttributes ];
362     Объявляет — bool Close;
363     Записывает в Buffer значение NextWhitespaceOrClose( Buffer, Close )
364     Если ( Close )
366       Объявляет — TCHAR Char = *( Buffer - 1 );
367       Если ( Char != L'?' && Char != L'/' )
369         Записывает в Char значение L'>'
371       Записывает в *Buffer++ значение 0
372       Записывает в Buffer значение ProcessClose( Char, Element, Buffer, AttributeCount, Attributes )
373       Если ( !Buffer )
375         Возвращает false
378     Иначе
380       Если ( *Buffer == 0 )
382         Возвращает true
385       Записывает в *Buffer значение 0
386       Операция — Buffer++
388       Цикл с условием — while( *Buffer )
390         Записывает в Buffer значение SkipNextData( Buffer )
392         Если ( IsCharTypeEqual(*Buffer, ECharType::EndOfElement) )
394           Объявляет — TCHAR Char = *Buffer++;
395           Если ( L'?' == Char )
397             Если ( L'>' != *Buffer )
399               Вызывает check( 0 )
400               Возвращает false
403             Операция — Buffer++
405           Записывает в Buffer значение ProcessClose( Char, Element, Buffer, AttributeCount, Attributes )
406           Если ( !Buffer )
408             Возвращает false
410           Выходит из ближайшего цикла или switch — break;
412         Иначе
414           Если ( AttributeCount >= MaxAttributes )
416             Записывает в ErrorMessage значение LOCTEXT( "TooManyAttributes", "Encountered too many attributes in a single element for this parser to handle" )
417             Возвращает false
419           Вызывает check(AttributeCount >= 0)
420           Записывает в Attributes[ AttributeCount ] значение Buffer
421           Записывает в Buffer значение NextSeparator( Buffer )
422           Если ( *Buffer )
424             Если ( *Buffer != L'=' )
426               Записывает в *Buffer значение 0
427               Операция — Buffer++
428               Цикл с условием — while( *Buffer && *Buffer != L'=' )
430                 Операция — Buffer++
433               Если ( *Buffer == L'=' )
435                 Операция — Buffer++
438             Иначе
440               Записывает в *Buffer значение 0
441               Операция — Buffer++
444             Если ( *Buffer )
446               Записывает в Buffer значение SkipNextData( Buffer )
447               Если ( *Buffer == L'"' || *Buffer == L'\'' )
449                 Записывает в AttributeDelimiter значение Buffer
450                 Операция — Buffer++
451                 Операция — AttributeCount++
452                 Записывает в Attributes[ AttributeCount ] значение Buffer
453                 Операция — AttributeCount++
454                 Цикл с условием — while(*Buffer && *Buffer != *AttributeDelimiter)
456                   Операция — Buffer++
458                 Если (*Buffer == *AttributeDelimiter)
460                   Записывает в *Buffer значение 0
461                   Операция — Buffer++
463                 Иначе
465                   Записывает в ErrorMessage значение LOCTEXT( "NoClosingQuoteForAttribute", "Failed to find closing quote for attribute" )
466                   Возвращает false
469               Иначе
472                 Операция — AttributeCount--
473                 Цикл с условием — while( *Buffer != L'/' && *Buffer != L'>' && *Buffer != 0 )
475                   Операция — Buffer++
486 Если ( StackIndex )
488   Записывает в ErrorMessage значение LOCTEXT( "InvalidFileFormat", "Invalid file format" )
489   Возвращает false
492 Возвращает true
```

<a id="sym-1604720"></a>

## FFastXmlImpl::NextWhitespace

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 496 · function

```
TCHAR * FFastXmlImpl::NextWhitespace(TCHAR * Buffer)
```

AST · строки 496–504

```
498 Цикл с условием — while( *Buffer && !IsCharTypeEqual(*Buffer, ECharType::Whitespace))
500   Операция — Buffer++
503 Возвращает Buffer
```

<a id="sym-1604721"></a>

## FFastXmlImpl::NextWhitespaceOrClose

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 507 · function

```
TCHAR * FFastXmlImpl::NextWhitespaceOrClose(TCHAR * Buffer,bool & IsClose)
```

AST · строки 507–516

```
509 Цикл с условием — while( *Buffer && !IsCharTypeEqual(*Buffer, ECharType::Whitespace) && *Buffer != L'>' )
511   Операция — Buffer++
514 Записывает в IsClose значение *Buffer == L'>'
515 Возвращает Buffer
```

<a id="sym-1604722"></a>

## FFastXmlImpl::NextSeparator

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 519 · function

```
TCHAR * FFastXmlImpl::NextSeparator(TCHAR * Buffer)
```

AST · строки 519–527

```
521 Цикл с условием — while( *Buffer && !IsCharTypeEqual(*Buffer, ECharType::Whitespace) && *Buffer != L'=' )
523   Операция — Buffer++
526 Возвращает Buffer
```

<a id="sym-1604723"></a>

## FFastXmlImpl::SkipNextData

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 530 · function

```
TCHAR * FFastXmlImpl::SkipNextData(TCHAR * Buffer)
```

AST · строки 530–543

```
533 Цикл с условием — while( *Buffer && ( IsCharTypeEqual(*Buffer, ECharType::Whitespace) || IsCharTypeEqual(*Buffer, ECharType::EndOfLine) ) )
535   Если ( *Buffer == L'\n' )
537     Операция — LineNumber++
540   Операция — Buffer++
542 Возвращает Buffer
```

<a id="sym-1604724"></a>

## FFastXmlImpl::PushElement

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 546 · function

```
void FFastXmlImpl::PushElement(const TCHAR * Element)
```

AST · строки 546–558

```
548 Вызывает check( StackIndex < MaxStackDepth )
549 Если ( StackIndex < MaxStackDepth )
551   Если ( IsStackAllocated[ StackIndex ] )
553     Вызывает FMemory::Free( (void*)Stack[ StackIndex ] )
555   Записывает в IsStackAllocated[ StackIndex ] значение false
556   Записывает в Stack[ StackIndex++ ] значение Element
```

<a id="sym-1604725"></a>

## FFastXmlImpl::PopElement

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 560 · function

```
const TCHAR * FFastXmlImpl::PopElement(void)
```

AST · строки 560–569

```
562 Если ( IsStackAllocated[ StackIndex ] )
564   Вызывает FMemory::Free( (void*)Stack[ StackIndex ] )
565   Записывает в Stack[ StackIndex ] значение nullptr
566   Записывает в IsStackAllocated[ StackIndex ] значение false
568 Возвращает StackIndex ? Stack[ --StackIndex ] : nullptr
```

<a id="sym-1604726"></a>

## FFastXmlImpl::IsCharTypeEqual

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 597 · function

```
bool FFastXmlImpl::IsCharTypeEqual(TCHAR Character,ECharType Type)
```

AST · строки 597–604

```
599 Если (Character < 256)
601   Возвращает CharacterTypeMap[Character] == Type
603 Возвращает Type == ECharType::Data
```

<a id="sym-1604727"></a>

## FFastXml::ParseXmlFile

Source/Runtime/XmlParser/Private/FastXml.cpp, строка 630 · function

```
bool FFastXml::ParseXmlFile(IFastXmlCallback * Callback,const TCHAR * XmlFilePath,TCHAR * XmlFileContents,FFeedbackContext * FeedbackContext,const bool bShowSlowTaskDialog,const bool bShowCancelButton,FText & OutErrorMessage,int32 & OutErrorLineNumber)
```

AST · строки 630–711

```
632 Объявляет — bool bSuccess = true;
634 Объявляет — FString LoadedXmlFileContents;
635 Объявляет — SIZE_T XmlFileContentsLength = 0;
636 Если ( XmlFilePath != nullptr && FPlatformString::Strlen( XmlFilePath ) > 0 )
638   Если ( FPlatformFileManager::Get().GetPlatformFile().FileExists( XmlFilePath ) )
640     Если ( FeedbackContext != nullptr )
642       Вызывает FeedbackContext->BeginSlowTask( LOCTEXT( "LoadingXML", "Loading XML file..." ), bShowSlowTaskDialog, false /* Cannot support cancelling the loading part */ )
645     Если ( FFileHelper::LoadFileToString( LoadedXmlFileContents, XmlFilePath ) )
647       Записывает в XmlFileContentsLength значение LoadedXmlFileContents.Len()
648       Если ( XmlFileContentsLength > 0 )
651         Записывает в XmlFileContents значение &LoadedXmlFileContents[ 0 ]
653       Иначе
655         Записывает в bSuccess значение false
656         Записывает в OutErrorMessage значение LOCTEXT( "LoadedXMLFileWasEmpty", "The XML file is empty" )
657         Записывает в OutErrorLineNumber значение 1
660     Иначе
662       Записывает в bSuccess значение false
663       Записывает в OutErrorMessage значение LOCTEXT( "ErrorReadingFile", "Unable to load the XML file" )
664       Записывает в OutErrorLineNumber значение 1
667     Если ( FeedbackContext != nullptr )
669       Вызывает FeedbackContext->EndSlowTask()
672   Иначе
674     Записывает в bSuccess значение false
675     Записывает в OutErrorMessage значение LOCTEXT( "FileNotFound", "Couldn't find the specified XML file on disk" )
676     Записывает в OutErrorLineNumber значение 1
679 Иначе
681   Если ( ensure( XmlFileContents != nullptr && *XmlFileContents != 0 ) )
683     Записывает в XmlFileContentsLength значение FPlatformString::Strlen( XmlFileContents )
685   Иначе
687     Записывает в bSuccess значение false
688     Записывает в OutErrorMessage значение LOCTEXT( "NoFileNameOrContentsPassedIn", "ParseXmlFile() was called without either an XML file name or an XML file contents text buffer supplied.  Either XmlFilePath or XmlFileContents must be valid in order to call ParseXmlFile()" )
689     Записывает в OutErrorLineNumber значение 1
693 Если ( bSuccess )
695   Если ( FeedbackContext != nullptr )
697     Вызывает FeedbackContext->BeginSlowTask( LOCTEXT( "ProcessingXML", "Processing XML file..." ), bShowSlowTaskDialog, bShowCancelButton )
701   Объявляет — TUniquePtr< FFastXmlImpl > FastXmlImpl( new FFastXmlImpl( Callback, XmlFileContents, XmlFileContentsLength, FeedbackContext ) );
702   Записывает в bSuccess значение FastXmlImpl->ProcessXmlFile( OutErrorMessage, OutErrorLineNumber )
704   Если ( FeedbackContext != nullptr )
706     Вызывает FeedbackContext->EndSlowTask()
710 Возвращает bSuccess
```

<a id="sym-1604728"></a>

## FXmlFile::FXmlFile

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 8 · function

```
FXmlFile::FXmlFile(const FString & InFile,EConstructMethod::Type ConstructMethod)
```

AST · строки 8–12

```
9 Инициализирует — : RootNode(nullptr), bFileLoaded(false)
11 Вызывает LoadFile(InFile, ConstructMethod)
```

<a id="sym-1604729"></a>

## FXmlFile::LoadFile

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 14 · function

```
bool FXmlFile::LoadFile(const FString & InFile,EConstructMethod::Type ConstructMethod)
```

AST · строки 14–81

```
17 Вызывает Clear()
20 Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "LoadSuccess", "XmlFile was loaded successfully").ToString()
22 Объявляет — TArray<FString> Input;
23 Если (ConstructMethod == EConstructMethod::ConstructFromFile)
26   Если (!FFileHelper::LoadFileToStringArray(Input, *InFile))
28     Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "FileLoadFail", "Failed to load the file").ToString()
29     Обновляет ErrorMessage операцией += с TEXT("\"")
30     Обновляет ErrorMessage операцией += с InFile
31     Обновляет ErrorMessage операцией += с TEXT("\"")
32     Возвращает false
35 Иначе
38   Вызывает InFile.ParseIntoArrayLines(Input, /*bCullEmpty*/false)
42 Вызывает PreProcessInput(Input)
44 Если (bHackAttemptToPreserveWhitespace)
47   Перебор — for (FString& Line : Input)
49     Вызывает Line.AppendChar('\n')
54 Объявляет — TArray<FString> Tokens = Tokenize(Input);
57 Вызывает CreateNodes(Tokens)
60 Если (bFileLoaded == true)
62   Если (ConstructMethod == EConstructMethod::ConstructFromFile)
64     Записывает в LoadedFile значение InFile
67 Иначе
69   Записывает в LoadedFile значение TEXT("")
70   Записывает в RootNode значение nullptr
75 Если (bCreationFailed)
77   Вызывает Clear()
80 Возвращает bFileLoaded
```

<a id="sym-1604730"></a>

## FXmlFile::GetLastError

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 83 · function

```
FString FXmlFile::GetLastError() const
```

AST · строки 83–86

```
85 Возвращает ErrorMessage
```

<a id="sym-1604731"></a>

## FXmlFile::Clear

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 88 · function

```
void FXmlFile::Clear()
```

AST · строки 88–101

```
90 Если (bFileLoaded)
92   Вызывает check(RootNode != nullptr)
93   Вызывает RootNode->Delete()
94   Операция — delete RootNode
96   Записывает в RootNode значение nullptr
97   Записывает в bFileLoaded значение false
98   Записывает в LoadedFile значение TEXT("")
99   Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "ClearSuccess", "XmlFile was cleared successfully").ToString()
```

<a id="sym-1604732"></a>

## FXmlFile::IsValid

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 103 · function

```
bool FXmlFile::IsValid() const
```

AST · строки 103–107

```
105 Вызывает checkSlow(bFileLoaded ? RootNode != nullptr : RootNode == nullptr)
106 Возвращает bFileLoaded
```

<a id="sym-1604733"></a>

## FXmlFile::GetRootNode

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 109 · function

```
const FXmlNode * FXmlFile::GetRootNode() const
```

AST · строки 109–112

```
111 Возвращает RootNode
```

<a id="sym-1604734"></a>

## FXmlFile::GetRootNode

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 114 · function

```
FXmlNode * FXmlFile::GetRootNode()
```

AST · строки 114–117

```
116 Возвращает RootNode
```

<a id="sym-1604735"></a>

## FXmlFile::Save

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 119 · function

```
bool FXmlFile::Save(const FString & Path)
```

AST с фрагментами · строки 119–137

```
121 Объявляет — FString Xml = TEXT("<?xml version=\"1.0\" encoding=\"UTF-8\"?>")
121 Операция — LINE_TERMINATOR
123 Объявляет — const FXmlNode* CurrentNode = GetRootNode();
124 Если (CurrentNode != nullptr)
126   Вызывает WriteNodeHierarchy(*CurrentNode, FString(), Xml)
129 Если (!FFileHelper::SaveStringToFile(Xml, *Path, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
131   Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "FileSaveFail", "Failed to save the file").ToString()
132   Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\"%s\""), *Path)
133   Возвращает false
136 Возвращает true
```

<a id="sym-1604736"></a>

## IsWhiteSpace

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 140 · function

```
bool IsWhiteSpace(TCHAR Char)
```

AST · строки 140–150

```
143 Если (Char == TCHAR(' ') || Char == TCHAR('\t') || Char < 32 )
147   Возвращает true
149 Возвращает false
```

<a id="sym-1604737"></a>

## FXmlFile::PreProcessInput

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 152 · function

```
void FXmlFile::PreProcessInput(TArray<FString> & Input)
```

AST · строки 152–246

```
161 Цикл — for(int32 i = 0; i < Input.Num(); ++i)
163   Объявляет — int32 NumWhiteSpace = 0;
164   Цикл — for(int32 j = 0; j < Input[i].Len(); ++j)
166     Если (!IsWhiteSpace(Input[i][j]))
168       Выходит из ближайшего цикла или switch — break;
171     Операция — ++NumWhiteSpace
174   Если (NumWhiteSpace > 0)
176     Вызывает Input[i].MidInline(NumWhiteSpace, MAX_int32, EAllowShrinking::No)
181 Цикл — for(int32 i = 0; i < Input.Num(); ++i)
184   Если (Input[i].StartsWith(TEXT("<!DOCTYPE"), ESearchCase::IgnoreCase) || Input[i].StartsWith(TEXT("<?xml"), ESearchCase::IgnoreCase))
186     Записывает в Input[i] значение TEXT("")
191 Объявляет — bool bInComment = false;
192 Объявляет — int32 CommentLineStart = -1;
193 Объявляет — int32 CommentIndexStart = -1;
194 Цикл — for(int32 i = 0; i < Input.Num(); ++i)
196   Если (Input[i].Len() == 3)
198     Если (bInComment)
200       Если (Input[i][0] == TCHAR('-') && Input[i][1] == TCHAR('-') && Input[i][2] == TCHAR('>'))
203         Записывает в bInComment значение false
204         Объявляет — int32 CommentLineEnd = i;
205         Объявляет — int32 CommentIndexEnd = 2;
206         Вызывает WhiteOut(Input, CommentLineStart, CommentLineEnd, CommentIndexStart, CommentIndexEnd)
211   Если (Input[i].Len() < 3)
213     Переходит к следующей итерации — continue;
216   Объявляет — int32 Indx1 = 0, Indx2 = 1, Indx3 = 2, Indx4 = 3;
217   Цикл — for(; Indx4 < Input[i].Len(); ++Indx1, ++Indx2, ++Indx3, ++Indx4)
220     Если (!bInComment)
222       Если (Input[i][Indx1] == TCHAR('<') && Input[i][Indx2] == TCHAR('!') && Input[i][Indx3] == TCHAR('-') && Input[i][Indx4] == TCHAR('-'))
225         Записывает в bInComment значение true
226         Записывает в CommentLineStart значение i
227         Записывает в CommentIndexStart значение Indx1
232     Иначе
234       Если ( (Input[i][Indx2] == TCHAR('-') && Input[i][Indx3] == TCHAR('-') && Input[i][Indx4] == TCHAR('>')) || (Input[i][Indx1] == TCHAR('-') && Input[i][Indx2] == TCHAR('-') && Input[i][Indx3] == TCHAR('>')) )
238         Записывает в bInComment значение false
239         Объявляет — int32 CommentLineEnd = i;
240         Объявляет — int32 CommentIndexEnd = Indx4;
241         Вызывает WhiteOut(Input, CommentLineStart, CommentLineEnd, CommentIndexStart, CommentIndexEnd)
```

<a id="sym-1604738"></a>

## FXmlFile::WhiteOut

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 248 · function

```
void FXmlFile::WhiteOut(TArray<FString> & Input,int32 LineStart,int32 LineEnd,int32 IndexStart,int32 IndexEnd)
```

AST · строки 248–292

```
250 Если (LineEnd < LineStart)
256 Если (LineEnd - LineStart > 0)
258   Цикл — for(int32 i = IndexStart; i < Input[LineStart].Len(); ++i)
260     Записывает в Input[LineStart][i] значение TCHAR(' ')
265 Если (LineEnd - LineStart > 1)
267   Объявляет — int32 NumLines = LineEnd - LineStart - 1;
268   Объявляет — int32 MidStart = LineStart + 1;
269   Цикл — for(int32 i = MidStart; i < MidStart + NumLines; ++i)
271     Записывает в Input[i] значение TEXT("")
276 Если (LineEnd - LineStart > 0)
278   Цикл — for(int32 i = 0; i <= IndexEnd; ++i)
280     Записывает в Input[LineEnd][i] значение TCHAR(' ')
285 Если (LineStart == LineEnd)
287   Цикл — for(int32 i = IndexStart; i <= IndexEnd; ++i)
289     Записывает в Input[LineStart][i] значение TCHAR(' ')
```

<a id="sym-1604739"></a>

## CheckTagOperator

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 295 · function

```
bool CheckTagOperator(const TCHAR * PtrStart,const TCHAR * Ptr,const TCHAR * PtrEnd)
```

AST · строки 295–320

```
297 Вызывает checkSlow(PtrStart <= Ptr && Ptr < PtrEnd)
299 Объявляет — TCHAR Ch = *Ptr;
300 Если (Ch == TCHAR('/'))
302   Объявляет — const TCHAR* PtrNext = Ptr + 1;
303   Если (PtrNext != PtrEnd && *PtrNext == TCHAR('>'))
305     Возвращает true
309   Если (Ptr != PtrStart && *(Ptr - 1) == TCHAR('<'))
311     Возвращает true
314 Иначе
314   Если (Ch == TCHAR('<') || Ch == TCHAR('>'))
316     Возвращает true
319 Возвращает false
```

<a id="sym-1604740"></a>

## IsPartOfTagOperator

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 323 · function

```
bool IsPartOfTagOperator(TCHAR Char)
```

AST · строки 323–332

```
325 Если (Char == TCHAR('<') || Char == TCHAR('/') || Char == TCHAR('>'))
329   Возвращает true
331 Возвращает false
```

<a id="sym-1604741"></a>

## IsQuote

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 335 · function

```
bool IsQuote(TCHAR Char)
```

AST · строки 335–338

```
337 Возвращает Char == TCHAR('\"')
```

<a id="sym-1604742"></a>

## FXmlFile::Tokenize

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 340 · function

```
void FXmlFile::Tokenize(FStringView Input,TArray<FString> & Tokens)
```

AST с фрагментами · строки 340–458

```
342 Объявляет — FString WorkingToken;
343 Операция — ON_SCOPE_EXIT { // Add working token if it still exists if (WorkingToken.Len()) { Tokens.Add(MoveTemp(WorkingToken)); } }
352 Объявляет — enum TOKENTYPE { OPERATOR, STRING } Type = STRING;
353 Объявляет — bool bInQuote = false;
355 Объявляет — const TCHAR* PtrStart = GetData(Input);
356 Объявляет — const TCHAR* PtrEnd = PtrStart + GetNum(Input);
357 Цикл — for (const TCHAR* Ptr = PtrStart; Ptr != PtrEnd; ++Ptr)
359   Объявляет — TCHAR Ch = *Ptr;
361   Если (IsWhiteSpace(Ch) && !bInQuote && (!bHackAttemptToPreserveWhitespace || Ch != TEXT('\n')))
365     Если (WorkingToken.Len())
367       Вызывает Tokens.Add(MoveTemp(WorkingToken))
368       Вызывает checkSlow(WorkingToken.Len() == 0)
371     Переходит к следующей итерации — continue;
375   Если (!WorkingToken.Len())
377     Обновляет WorkingToken операцией += с Ch
378     Если (CheckTagOperator(PtrStart, Ptr, PtrEnd))
381       Если (Ch == TCHAR('>'))
383         Вызывает Tokens.Add(MoveTemp(WorkingToken))
384         Вызывает checkSlow(WorkingToken.Len() == 0)
386       Иначе
388         Записывает в Type значение OPERATOR
391     Иначе
393       Записывает в Type значение STRING
396     Переходит к следующей итерации — continue;
400   Если (Type == OPERATOR)
403     Если (CheckTagOperator(PtrStart, Ptr, PtrEnd))
405       Обновляет WorkingToken операцией += с Ch
408       Если (Ch == TCHAR('>'))
410         Вызывает Tokens.Add(MoveTemp(WorkingToken))
411         Вызывает checkSlow(WorkingToken.Len() == 0)
416     Иначе
418       Вызывает Tokens.Add(MoveTemp(WorkingToken))
419       Вызывает checkSlow(WorkingToken.Len() == 0)
420       Обновляет WorkingToken операцией += с Ch
421       Записывает в Type значение STRING
424   Иначе
426     Если (IsQuote(Ch))
428       Записывает в bInQuote значение !bInQuote
432     Если (!CheckTagOperator(PtrStart, Ptr, PtrEnd) || (bInQuote && Ch == TCHAR('>')))
434       Обновляет WorkingToken операцией += с Ch
438     Иначе
440       Вызывает Tokens.Add(MoveTemp(WorkingToken))
441       Вызывает checkSlow(WorkingToken.Len() == 0)
442       Обновляет WorkingToken операцией += с Ch
443       Записывает в bInQuote значение false
446       Если (Ch == TCHAR('>'))
448         Вызывает Tokens.Add(MoveTemp(WorkingToken))
449         Вызывает checkSlow(WorkingToken.Len() == 0)
451       Иначе
453         Записывает в Type значение OPERATOR
```

<a id="sym-1604743"></a>

## FXmlFile::Tokenize

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 460 · function

```
TArray<FString> FXmlFile::Tokenize(const TArray<FString> & Input)
```

AST · строки 460–469

```
462 Объявляет — TArray<FString> Tokens;
463 Вызывает Tokens.Reserve(Input.Num())
464 Перебор — for(const FString& Line : Input)
466   Вызывает Tokenize(Line, Tokens)
468 Возвращает Tokens
```

<a id="sym-1604744"></a>

## AddAttribute

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 471 · function

```
void AddAttribute(const FString & InToken,TArray<FXmlAttribute> & OutAttributes)
```

AST · строки 471–500

```
473 Объявляет — int32 EqualsIdx;
474 Если (InToken.FindChar(TEXT('='), EqualsIdx))
476   Объявляет — bool bQuotesRemoved = false;
477   Объявляет — FString Value = InToken.Mid(EqualsIdx + 1);
478   Вызывает Value.TrimQuotesInline(&bQuotesRemoved)
481   Если (!bQuotesRemoved)
483     Вызывает Value.TrimCharInline('\'', &bQuotesRemoved)
486   Если (bQuotesRemoved)
488     Объявляет — int32 AmpIdx;
489     Если (Value.FindChar(TEXT('&'), AmpIdx))
491       Вызывает Value.ReplaceInline(TEXT("&quot;"), TEXT("\""), ESearchCase::CaseSensitive)
492       Вызывает Value.ReplaceInline(TEXT("&amp;"), TEXT("&"), ESearchCase::CaseSensitive)
493       Вызывает Value.ReplaceInline(TEXT("&apos;"), TEXT("'"), ESearchCase::CaseSensitive)
494       Вызывает Value.ReplaceInline(TEXT("&lt;"), TEXT("<"), ESearchCase::CaseSensitive)
495       Вызывает Value.ReplaceInline(TEXT("&gt;"), TEXT(">"), ESearchCase::CaseSensitive)
497     Вызывает OutAttributes.Add(FXmlAttribute(InToken.Left(EqualsIdx), Value))
```

<a id="sym-1604745"></a>

## TryParseTag

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 512 · function

```
ETryParseTagResult TryParseTag(FString & OutTag,TArray<FXmlAttribute> & Attributes,const FString * & InOutToken,const FString * LastToken)
```

AST · строки 512–611

```
514 Объявляет — const FString* Token = InOutToken;
516 Если (Token == LastToken)
518   Возвращает ETryParseTagResult::None
521 Если (*Token == TEXT(">") || *Token == TEXT("/>"))
524   Возвращает ETryParseTagResult::Error
528 Если (*Token == TEXT("</"))
530   Операция — ++Token
532   Если (Token == LastToken || *Token == TEXT("<") || *Token == TEXT("</") || *Token == TEXT(">") || *Token == TEXT("/>"))
535     Возвращает ETryParseTagResult::Error
538   Записывает в OutTag значение *Token++
540   Цикл — for (;;)
542     Если (Token == LastToken || *Token == TEXT("<") || *Token == TEXT("</") || *Token == TEXT("/>"))
545       Возвращает ETryParseTagResult::Error
548     Если (*Token++ == TEXT(">"))
550       Записывает в InOutToken значение Token
551       Возвращает ETryParseTagResult::ParsedEndTag
558 Если (*Token != TEXT("<"))
562   Записывает в InOutToken значение Token
563   Возвращает ETryParseTagResult::NotATag
566 Операция — ++Token
568 Если (Token == LastToken || *Token == TEXT("<") || *Token == TEXT("</") || *Token == TEXT(">") || *Token == TEXT("/>"))
571   Возвращает ETryParseTagResult::Error
575 Записывает в OutTag значение *Token++
577 Цикл — for (;;)
579   Если (Token == LastToken)
582     Возвращает ETryParseTagResult::Error
585   Объявляет — const FString& TokenStr = *Token++;
588   Если (TokenStr == TEXT("/>"))
590     Записывает в InOutToken значение Token
591     Возвращает ETryParseTagResult::ParsedEmptyElementTag
595   Если (TokenStr == TEXT(">"))
597     Записывает в InOutToken значение Token
598     Возвращает ETryParseTagResult::ParsedStartTag
602   Если (TokenStr == TEXT("<") || TokenStr == TEXT("</"))
605     Возвращает ETryParseTagResult::Error
609   Вызывает AddAttribute(TokenStr, Attributes)
```

<a id="sym-1604746"></a>

## FXmlFile::CreateRootNode

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 613 · function

```
FXmlNode * FXmlFile::CreateRootNode(TArrayView<const FString> Tokens)
```

AST с фрагментами · строки 613–755

```
625 Объявляет — TArray<FXmlNode*> ParsingNodeStack;
626 Операция — ON_SCOPE_EXIT { // Clean up partially-parsed nodes - only the root node needs deletion because nested nodes // will have been added to the Children list of that node, and Delete already cleans those up. if (ParsingNodeStack.Num() != 0) { delete ParsingNodeStack[0]; } }
636 Объявляет — const FString* Token = Tokens.GetData();
637 Объявляет — const FString* LastToken = Token + Tokens.Num();
638 Цикл — for (;;)
640   Объявляет — FString Tag;
641   Объявляет — TArray<FXmlAttribute> Attributes;
643   Объявляет — ETryParseTagResult ParseResult = TryParseTag(Tag, Attributes, Token, LastToken);
644   Если (ParseResult == ETryParseTagResult::None)
648     Если (!ParsingNodeStack.IsEmpty())
650       Записывает в bCreationFailed значение true
651       Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "MalformedXMLFile", "Malformed Xml File").ToString()
652       Возвращает nullptr
657     Возвращает nullptr
660   Если (ParseResult == ETryParseTagResult::Error)
664     Записывает в bCreationFailed значение true
665     Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "MalformedXMLFile", "Malformed Xml File").ToString()
666     Возвращает nullptr
669   Если (ParseResult == ETryParseTagResult::ParsedEndTag)
673     Если (ParsingNodeStack.IsEmpty())
676       Записывает в bCreationFailed значение true
677       Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "MalformedXMLFile", "Malformed Xml File").ToString()
678       Возвращает nullptr
681     Если (ParsingNodeStack.Last()->Tag != Tag)
684       Записывает в bCreationFailed значение true
685       Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "MalformedXMLFile", "Malformed Xml File").ToString()
686       Возвращает nullptr
689     Объявляет — FXmlNode* FullyParsedNode = ParsingNodeStack.Pop();
691     Если (ParsingNodeStack.IsEmpty())
694       Возвращает FullyParsedNode
697     Переходит к следующей итерации — continue;
700   Если (ParseResult == ETryParseTagResult::NotATag)
704     Если (ParsingNodeStack.IsEmpty())
706       Если (bHackAttemptToPreserveWhitespace && Algo::AllOf(*Token, IsWhiteSpace))
709         Операция — ++Token
710         Переходит к следующей итерации — continue;
714       Записывает в bCreationFailed значение true
715       Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "MalformedXMLFile", "Malformed Xml File").ToString()
716       Возвращает nullptr
719     Объявляет — FString& Content = ParsingNodeStack.Last()->Content;
721     Если (Content.Len() > 0 && (!bHackAttemptToPreserveWhitespace || !Content.EndsWith(TEXT("\n"))))
724       Обновляет Content операцией += с TEXT(" ")
726     Обновляет Content операцией += с *Token++
728     Переходит к следующей итерации — continue;
733   Вызывает check(ParseResult == ETryParseTagResult::ParsedStartTag || ParseResult == ETryParseTagResult::ParsedEmptyElementTag)
735   Объявляет — FXmlNode* NewNode = new FXmlNode();
736   Записывает в NewNode->Tag значение MoveTemp(Tag)
737   Записывает в NewNode->Attributes значение MoveTemp(Attributes)
740   Если (!ParsingNodeStack.IsEmpty())
742     Вызывает ParsingNodeStack.Last()->Children.Add(NewNode)
744   Иначе
744     Если (ParseResult == ETryParseTagResult::ParsedEmptyElementTag)
747       Возвращает NewNode
750   Если (ParseResult == ETryParseTagResult::ParsedStartTag)
752     Вызывает ParsingNodeStack.Add(NewNode)
```

<a id="sym-1604747"></a>

## FXmlFile::HookUpNextPtrs

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 757 · function

```
void FXmlFile::HookUpNextPtrs(FXmlNode * Node)
```

AST · строки 757–773

```
759 Если (Node == nullptr)
761   Завершает вызов без значения
764 Цикл — for(int32 i = 0; i < Node->Children.Num(); ++i)
766   Вызывает HookUpNextPtrs(Node->Children[i])
768   Если (i != Node->Children.Num() - 1)
770     Записывает в Node->Children[i]->NextNode значение Node->Children[i + 1]
```

<a id="sym-1604748"></a>

## FXmlFile::CreateNodes

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 775 · function

```
void FXmlFile::CreateNodes(const TArray<FString> & Tokens)
```

AST · строки 775–796

```
778 Записывает в bCreationFailed значение false
779 Объявляет — FXmlNode* Root = CreateRootNode(Tokens);
781 Если (Root)
783   Записывает в bFileLoaded значение true
786   Вызывает HookUpNextPtrs(Root)
789   Записывает в RootNode значение Root
791 Иначе
793   Записывает в bFileLoaded значение false
794   Записывает в ErrorMessage значение NSLOCTEXT("XmlParser", "NodeCreateFail", "Failed to parse the loaded document").ToString()
```

<a id="sym-1604749"></a>

## FXmlFile::WriteNodeHierarchy

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 798 · function

```
void FXmlFile::WriteNodeHierarchy(const FXmlNode & Node,const FString & Indent,FString & Output)
```

AST с фрагментами · строки 798–836

```
801 Обновляет Output операцией += с Indent + FString::Printf(TEXT("<%s"), *Node.GetTag())
802 Перебор — for(const FXmlAttribute& Attribute: Node.GetAttributes())
804   Объявляет — FString EscapedValue = Attribute.GetValue();
805   Вызывает EscapedValue.ReplaceInline(TEXT("&"), TEXT("&amp;"), ESearchCase::CaseSensitive)
806   Вызывает EscapedValue.ReplaceInline(TEXT("\""), TEXT("&quot;"), ESearchCase::CaseSensitive)
807   Вызывает EscapedValue.ReplaceInline(TEXT("'"), TEXT("&apos;"), ESearchCase::CaseSensitive)
808   Вызывает EscapedValue.ReplaceInline(TEXT("<"), TEXT("&lt;"), ESearchCase::CaseSensitive)
809   Вызывает EscapedValue.ReplaceInline(TEXT(">"), TEXT("&gt;"), ESearchCase::CaseSensitive)
810   Обновляет Output операцией += с FString::Printf(TEXT(" %s=\"%s\""), *Attribute.GetTag(), *EscapedValue)
814 Объявляет — const FXmlNode* FirstChildNode = Node.GetFirstChildNode();
815 Если (FirstChildNode == nullptr)
817   Объявляет — const FString& Content = Node.GetContent();
818   Если (Content.Len() == 0)
820     Обновляет Output операцией += с TEXT(" />")
820     Операция — LINE_TERMINATOR
822   Иначе
824     Обновляет Output операцией += с TEXT(">") + Content + FString::Printf(TEXT("</%s>"), *Node.GetTag()) + LINE_TERMINATOR
827 Иначе
829   Обновляет Output операцией += TEXT(">") с LINE_TERMINATOR
830   Цикл — for(const FXmlNode* ChildNode = FirstChildNode; ChildNode != nullptr; ChildNode = ChildNode->GetNextNode())
832     Вызывает WriteNodeHierarchy(*ChildNode, Indent + TEXT("\t"), Output)
834   Обновляет Output операцией += с Indent + FString::Printf(TEXT("</%s>"), *Node.GetTag()) + LINE_TERMINATOR
```

<a id="sym-1604750"></a>

## FXmlFile::EnableAttemptToPreserveWhitespaceHack

Source/Runtime/XmlParser/Private/XmlFile.cpp, строка 838 · function

```
void FXmlFile::EnableAttemptToPreserveWhitespaceHack()
```

Выполняет присваивание bHackAttemptToPreserveWhitespace из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 838–841

```
840 Записывает в bHackAttemptToPreserveWhitespace значение true
```

<a id="sym-1604751"></a>

## END_DEFINE_SPEC

Source/Runtime/XmlParser/Private/XmlFile.spec.cpp, строка 7 · function

```
FXmlFileSpec,"System.Core.XmlFile",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter END_DEFINE_SPEC(FXmlFileSpec)
```

Границы Ctags · строки 7–74

```
11 Вызывает Describe("FXmlFileSpec", [this]() { It("Should return no root node for an empty file", [this]() { FXmlFile XmlFile(FString(), EConstructMethod::ConstructFromBuffer); FXmlNode* RootNode = XmlFile.GetRootNode(); TestNull("RootNode", RootNode); }); It("Should return error if the file does not contain a root node", [this]() { FXmlFile XmlFile(FString("SomeTextInHere"), EConstructMethod::ConstructFromBuffer); FXmlNode* RootNode = XmlFile.GetRootNode(); TestNull("RootNode", RootNode); TestFalse(TEXT("XmlFile.IsValid()"), XmlFile.IsValid()); TestEqual(TEXT("last error"), *XmlFile.GetLastError(), TEXT("Failed to parse the loaded document")); }); It("Should parse single and double quoted attributes", [this]() { /* The xml included here is technically invalid because attribute d and attribute e have quotes in them that * should make their value terminate early and the xml invalid, but I wanted to show the new behaviour with * single quotes matches the existing (incorrect) behaviour with double quotes. */ FXmlFile XmlFile(FString("<test a='aTest' b=\"bTest\" c=\"c'sTest\" d='d'sTest' e=\"e\"Test\"/>"), EConstructMethod::ConstructFromBuffer); FXmlNode* RootNode = XmlFile.GetRootNode(); TestNotNull("RootNode", RootNode); if (RootNode != nullptr) { TestEqual("RootNode->GetAttributes().Num()", RootNode->GetAttributes().Num(), 5); const FString aValue = RootNode->GetAttribute(FString("a")); const FString bValue = RootNode->GetAttribute(FString("b")); const FString cValue = RootNode->GetAttribute(FString("c")); const FString dValue = RootNode->GetAttribute(FString("d")); const FString eValue = RootNode->GetAttribute(FString("e")); TestFalse("aValue.IsEmpty()", aValue.IsEmpty()); TestEqual("aValue", aValue, FString("aTest")); TestFalse("bValue.IsEmpty()", bValue.IsEmpty()); TestEqual("bValue", bValue, FString("bTest")); TestFalse("cValue.IsEmpty()", cValue.IsEmpty()); TestEqual("cValue", cValue, FString("c'sTest")); TestFalse("dValue.IsEmpty()", dValue.IsEmpty()); TestEqual("dValue", dValue, FString("d'sTest")); TestFalse("eValue.IsEmpty()", eValue.IsEmpty()); TestEqual("eValue", eValue, FString("e\"Test")); } }); It("Should parse nested text and nodes inside a node", [this]() { FXmlFile XmlFile(FString("<root><container>Some Text<child></child></container></root>"), EConstructMethod::ConstructFromBuffer); FXmlNode* RootNode = XmlFile.GetRootNode(); TestNotNull("RootNode", RootNode); TestTrue(TEXT("XmlFile.IsValid()"), XmlFile.IsValid()); const FXmlNode* Container = RootNode->GetFirstChildNode(); TestEqual(TEXT("tag"), Container->GetTag(), TEXT("container")); TestEqual(TEXT("Content"), Container->GetContent(), TEXT("Some Text")); const FXmlNode* Child = Container->GetFirstChildNode(); TestEqual(TEXT("tag"), Child->GetTag(), TEXT("child")); }); })
```

<a id="sym-1604752"></a>

## END_DEFINE_SPEC::__anon1d017f0a0102

Source/Runtime/XmlParser/Private/XmlFile.spec.cpp, строка 12 · function

```
END_DEFINE_SPEC::__anon1d017f0a0102()
```

Лямбда AST · строки 12–73

```
11 Захват лямбды — [this]
13 Вызывает It("Should return no root node for an empty file", [this]() { FXmlFile XmlFile(FString(), EConstructMethod::ConstructFromBuffer); FXmlNode* RootNode = XmlFile.GetRootNode(); TestNull("RootNode", RootNode); })
20 Вызывает It("Should return error if the file does not contain a root node", [this]() { FXmlFile XmlFile(FString("SomeTextInHere"), EConstructMethod::ConstructFromBuffer); FXmlNode* RootNode = XmlFile.GetRootNode(); TestNull("RootNode", RootNode); TestFalse(TEXT("XmlFile.IsValid()"), XmlFile.IsValid()); TestEqual(TEXT("last error"), *XmlFile.GetLastError(), TEXT("Failed to parse the loaded document")); })
29 Вызывает It("Should parse single and double quoted attributes", [this]() { /* The xml included here is technically invalid because attribute d and attribute e have quotes in them that * should make their value terminate early and the xml invalid, but I wanted to show the new behaviour with * single quotes matches the existing (incorrect) behaviour with double quotes. */ FXmlFile XmlFile(FString("<test a='aTest' b=\"bTest\" c=\"c'sTest\" d='d'sTest' e=\"e\"Test\"/>"), EConstructMethod::ConstructFromBuffer); FXmlNode* RootNode = XmlFile.GetRootNode(); TestNotNull("RootNode", RootNode); if (RootNode != nullptr) { TestEqual("RootNode->GetAttributes().Num()", RootNode->GetAttributes().Num(), 5); const FString aValue = RootNode->GetAttribute(FString("a")); const FString bValue = RootNode->GetAttribute(FString("b")); const FString cValue = RootNode->GetAttribute(FString("c")); const FString dValue = RootNode->GetAttribute(FString("d")); const FString eValue = RootNode->GetAttribute(FString("e")); TestFalse("aValue.IsEmpty()", aValue.IsEmpty()); TestEqual("aValue", aValue, FString("aTest")); TestFalse("bValue.IsEmpty()", bValue.IsEmpty()); TestEqual("bValue", bValue, FString("bTest")); TestFalse("cValue.IsEmpty()", cValue.IsEmpty()); TestEqual("cValue", cValue, FString("c'sTest")); TestFalse("dValue.IsEmpty()", dValue.IsEmpty()); TestEqual("dValue", dValue, FString("d'sTest")); TestFalse("eValue.IsEmpty()", eValue.IsEmpty()); TestEqual("eValue", eValue, FString("e\"Test")); } })
59 Вызывает It("Should parse nested text and nodes inside a node", [this]() { FXmlFile XmlFile(FString("<root><container>Some Text<child></child></container></root>"), EConstructMethod::ConstructFromBuffer); FXmlNode* RootNode = XmlFile.GetRootNode(); TestNotNull("RootNode", RootNode); TestTrue(TEXT("XmlFile.IsValid()"), XmlFile.IsValid()); const FXmlNode* Container = RootNode->GetFirstChildNode(); TestEqual(TEXT("tag"), Container->GetTag(), TEXT("container")); TestEqual(TEXT("Content"), Container->GetContent(), TEXT("Some Text")); const FXmlNode* Child = Container->GetFirstChildNode(); TestEqual(TEXT("tag"), Child->GetTag(), TEXT("child")); })
```

<a id="sym-1604753"></a>

## END_DEFINE_SPEC::__anon1d017f0a0102::__anon1d017f0a0202

Source/Runtime/XmlParser/Private/XmlFile.spec.cpp, строка 14 · function

```
END_DEFINE_SPEC::__anon1d017f0a0102::__anon1d017f0a0202()
```

Лямбда AST · строки 14–18

```
13 Захват лямбды — [this]
15 Объявляет — FXmlFile XmlFile(FString(), EConstructMethod::ConstructFromBuffer);
16 Объявляет — FXmlNode* RootNode = XmlFile.GetRootNode();
17 Вызывает TestNull("RootNode", RootNode)
```

<a id="sym-1604754"></a>

## END_DEFINE_SPEC::__anon1d017f0a0102::__anon1d017f0a0302

Source/Runtime/XmlParser/Private/XmlFile.spec.cpp, строка 21 · function

```
END_DEFINE_SPEC::__anon1d017f0a0102::__anon1d017f0a0302()
```

Лямбда AST · строки 21–27

```
20 Захват лямбды — [this]
22 Объявляет — FXmlFile XmlFile(FString("SomeTextInHere"), EConstructMethod::ConstructFromBuffer);
23 Объявляет — FXmlNode* RootNode = XmlFile.GetRootNode();
24 Вызывает TestNull("RootNode", RootNode)
25 Вызывает TestFalse(TEXT("XmlFile.IsValid()"), XmlFile.IsValid())
26 Вызывает TestEqual(TEXT("last error"), *XmlFile.GetLastError(), TEXT("Failed to parse the loaded document"))
```

<a id="sym-1604755"></a>

## END_DEFINE_SPEC::__anon1d017f0a0102::__anon1d017f0a0402

Source/Runtime/XmlParser/Private/XmlFile.spec.cpp, строка 30 · function

```
END_DEFINE_SPEC::__anon1d017f0a0102::__anon1d017f0a0402()
```

Лямбда AST · строки 30–57

```
29 Захват лямбды — [this]
35 Объявляет — FXmlFile XmlFile(FString("<test a='aTest' b=\"bTest\" c=\"c'sTest\" d='d'sTest' e=\"e\"Test\"/>"), EConstructMethod::ConstructFromBuffer);
36 Объявляет — FXmlNode* RootNode = XmlFile.GetRootNode();
37 Вызывает TestNotNull("RootNode", RootNode)
38 Если (RootNode != nullptr)
40   Вызывает TestEqual("RootNode->GetAttributes().Num()", RootNode->GetAttributes().Num(), 5)
41   Объявляет — const FString aValue = RootNode->GetAttribute(FString("a"));
42   Объявляет — const FString bValue = RootNode->GetAttribute(FString("b"));
43   Объявляет — const FString cValue = RootNode->GetAttribute(FString("c"));
44   Объявляет — const FString dValue = RootNode->GetAttribute(FString("d"));
45   Объявляет — const FString eValue = RootNode->GetAttribute(FString("e"));
46   Вызывает TestFalse("aValue.IsEmpty()", aValue.IsEmpty())
47   Вызывает TestEqual("aValue", aValue, FString("aTest"))
48   Вызывает TestFalse("bValue.IsEmpty()", bValue.IsEmpty())
49   Вызывает TestEqual("bValue", bValue, FString("bTest"))
50   Вызывает TestFalse("cValue.IsEmpty()", cValue.IsEmpty())
51   Вызывает TestEqual("cValue", cValue, FString("c'sTest"))
52   Вызывает TestFalse("dValue.IsEmpty()", dValue.IsEmpty())
53   Вызывает TestEqual("dValue", dValue, FString("d'sTest"))
54   Вызывает TestFalse("eValue.IsEmpty()", eValue.IsEmpty())
55   Вызывает TestEqual("eValue", eValue, FString("e\"Test"))
```

<a id="sym-1604756"></a>

## END_DEFINE_SPEC::__anon1d017f0a0102::__anon1d017f0a0502

Source/Runtime/XmlParser/Private/XmlFile.spec.cpp, строка 60 · function

```
END_DEFINE_SPEC::__anon1d017f0a0102::__anon1d017f0a0502()
```

Лямбда AST · строки 60–72

```
59 Захват лямбды — [this]
61 Объявляет — FXmlFile XmlFile(FString("<root><container>Some Text<child></child></container></root>"), EConstructMethod::ConstructFromBuffer);
62 Объявляет — FXmlNode* RootNode = XmlFile.GetRootNode();
63 Вызывает TestNotNull("RootNode", RootNode)
64 Вызывает TestTrue(TEXT("XmlFile.IsValid()"), XmlFile.IsValid())
66 Объявляет — const FXmlNode* Container = RootNode->GetFirstChildNode();
67 Вызывает TestEqual(TEXT("tag"), Container->GetTag(), TEXT("container"))
69 Вызывает TestEqual(TEXT("Content"), Container->GetContent(), TEXT("Some Text"))
70 Объявляет — const FXmlNode* Child = Container->GetFirstChildNode();
71 Вызывает TestEqual(TEXT("tag"), Child->GetTag(), TEXT("child"))
```

<a id="sym-1604757"></a>

## FXmlAttribute::GetTag

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 6 · function

```
const FString & FXmlAttribute::GetTag() const
```

Границы Ctags · строки 6–9

```
8 Возвращает Tag
```

<a id="sym-1604758"></a>

## FXmlAttribute::GetValue

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 11 · function

```
const FString & FXmlAttribute::GetValue() const
```

Границы Ctags · строки 11–14

```
13 Возвращает Value
```

<a id="sym-1604759"></a>

## FXmlNode::Delete

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 16 · function

```
void FXmlNode::Delete()
```

AST · строки 16–32

```
18 Объявляет — TArray<FXmlNode*> ToDelete = MoveTemp(Children);
19 Вызывает check(Children.IsEmpty())
21 Цикл — for (int32 Index = 0; Index != ToDelete.Num(); ++Index)
23   Объявляет — FXmlNode* NodeToDelete = ToDelete[Index];
24   Вызывает ToDelete.Append(MoveTemp(NodeToDelete->Children))
25   Вызывает check(NodeToDelete->Children.IsEmpty())
28 Перебор — for (FXmlNode* Node : ToDelete)
30   Операция — delete Node
```

<a id="sym-1604760"></a>

## FXmlNode::GetNextNode

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 34 · function

```
const FXmlNode * FXmlNode::GetNextNode() const
```

AST · строки 34–37

```
36 Возвращает NextNode
```

<a id="sym-1604761"></a>

## FXmlNode::GetChildrenNodes

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 39 · function

```
const TArray<FXmlNode * > & FXmlNode::GetChildrenNodes() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Children
```

<a id="sym-1604762"></a>

## FXmlNode::GetFirstChildNode

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 44 · function

```
const FXmlNode * FXmlNode::GetFirstChildNode() const
```

AST · строки 44–54

```
46 Если (Children.Num() > 0)
48   Возвращает Children[0]
50 Иначе
52   Возвращает nullptr
```

<a id="sym-1604763"></a>

## FXmlNode::FindChildNode

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 56 · function

```
const FXmlNode * FXmlNode::FindChildNode(const FString & InTag) const
```

AST · строки 56–68

```
58 Объявляет — const int32 ChildCount = Children.Num();
59 Цикл — for(int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
61   Если (Children[ChildIndex] != nullptr && Children[ChildIndex]->GetTag() == InTag)
63     Возвращает Children[ChildIndex]
67 Возвращает nullptr
```

<a id="sym-1604764"></a>

## FXmlNode::FindChildNode

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 70 · function

```
FXmlNode * FXmlNode::FindChildNode(const FString & InTag)
```

AST · строки 70–73

```
72 Возвращает const_cast<FXmlNode*>(AsConst(*this).FindChildNode(InTag))
```

<a id="sym-1604765"></a>

## FXmlNode::GetTag

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 75 · function

```
const FString & FXmlNode::GetTag() const
```

Границы Ctags · строки 75–78

```
77 Возвращает Tag
```

<a id="sym-1604766"></a>

## FXmlNode::GetContent

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 80 · function

```
const FString & FXmlNode::GetContent() const
```

Границы Ctags · строки 80–83

```
82 Возвращает Content
```

<a id="sym-1604767"></a>

## FXmlNode::SetContent

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 85 · function

```
void FXmlNode::SetContent(const FString & InContent)
```

Выполняет присваивание Content из InContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в Content значение InContent
```

<a id="sym-1604768"></a>

## FXmlNode::SetAttributes

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 90 · function

```
void FXmlNode::SetAttributes(const TArray<FXmlAttribute> & InAttributes)
```

Выполняет присваивание Attributes из InAttributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в Attributes значение InAttributes
```

<a id="sym-1604769"></a>

## FXmlNode::GetAttribute

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 95 · function

```
FString FXmlNode::GetAttribute(const FString & InTag) const
```

AST · строки 95–105

```
97 Цикл — for(auto Iter(Attributes.CreateConstIterator()); Iter; Iter++)
99   Если (Iter->GetTag() == InTag)
101     Возвращает Iter->GetValue()
104 Возвращает FString()
```

<a id="sym-1604770"></a>

## FXmlNode::AppendChildNode

Source/Runtime/XmlParser/Private/XmlNode.cpp, строка 107 · function

```
void FXmlNode::AppendChildNode(const FString & InTag,const FString & InContent,const TArray<FXmlAttribute> & InAttributes)
```

AST · строки 107–120

```
109 Объявляет — auto NewNode = new FXmlNode;
110 Записывает в NewNode->Tag значение InTag
111 Записывает в NewNode->Content значение InContent
112 Записывает в NewNode->Attributes значение InAttributes
114 Объявляет — auto NumChildren = Children.Num();
115 Если (NumChildren != 0)
117   Записывает в Children[NumChildren - 1]->NextNode значение NewNode
119 Вызывает Children.Push(NewNode)
```

<a id="sym-1604771"></a>

## IMPLEMENT_MODULE

Source/Runtime/XmlParser/Private/XmlParser.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,XmlParser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1604772"></a>

## FFastXml::ParseXmlFile

Source/Runtime/XmlParser/Public/FastXml.h, строка 43 · prototype

```
bool FFastXml::ParseXmlFile(class IFastXmlCallback * Callback,const TCHAR * XmlFilePath,TCHAR * XmlFileContents,class FFeedbackContext * FeedbackContext,const bool bShowSlowTaskDialog,const bool bShowCancelButton,FText & OutErrorMessage,int32 & OutErrorLineNumber)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604727)

Комментарий исходника

```
Quickly parse an XML file.  Pass in your implementation of the IFastXmlCallback interface with code to handle parsed 
elements and attributes, along with either the full path to the XML file to load, or a string with the full XML file content.

@param	Callback			As the parser encounters XML elements or attributes, methods on this callback object will be called
@param	XmlFilePath			The path on disk to the XML file to load, or an empty string if you'll be passing the XML file content in directly using the XmlFileContents parameter.
@param	XmlFileContents		The full contents of the file to parse, or an empty string if you've passed a full path to the file to parse using the XmlFilePath parameter.  Note that this string will be modified during the parsing process, so make a copy of it first if you need it for something else (uncommon.)
@param	FeedbackContext		Optional feedback context for reporting warnings or progress (GWarn is typically passed in.)  You can pass nullptr if you don't want any progress reported.
@param	bShowSlowTaskDialog	True if we should display a 'please wait' dialog while we parse the file, if the feedback context supports that
@param	bShowCancelButton	Whether the user is allowed to cancel the load of this XML file while in progress.  If the user cancels loading, an appropriate error message will be returned.  Only applies when bShowSlowTaskDialog is also enabled, and for feedback contexts that support cancel buttons.
@param	OutErrorMessage		If anything went wrong or the user canceled the load, this error will contain a description of the problem
@param	OutErrorLineNumber	Line number that any error happened on

@return	Returns true if loading was successful, or false if anything went wrong or the user canceled.  When false is returned, an error message string will be set in the OutErrorMessage variable, along with the line number that parsing failed at in OutErrorLineNumber.
```

<a id="sym-1604773"></a>

## IFastXmlCallback::ProcessXmlDeclaration

Source/Runtime/XmlParser/Public/FastXml.h, строка 67 · prototype

```
bool IFastXmlCallback::ProcessXmlDeclaration(const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604774"></a>

## IFastXmlCallback::ProcessElement

Source/Runtime/XmlParser/Public/FastXml.h, строка 79 · prototype

```
bool IFastXmlCallback::ProcessElement(const TCHAR * ElementName,const TCHAR * ElementData,int32 XmlFileLineNumber)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604775"></a>

## IFastXmlCallback::ProcessAttribute

Source/Runtime/XmlParser/Public/FastXml.h, строка 89 · prototype

```
bool IFastXmlCallback::ProcessAttribute(const TCHAR * AttributeName,const TCHAR * AttributeValue)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604776"></a>

## IFastXmlCallback::ProcessClose

Source/Runtime/XmlParser/Public/FastXml.h, строка 98 · prototype

```
bool IFastXmlCallback::ProcessClose(const TCHAR * Element)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604777"></a>

## IFastXmlCallback::ProcessComment

Source/Runtime/XmlParser/Public/FastXml.h, строка 105 · prototype

```
bool IFastXmlCallback::ProcessComment(const TCHAR * Comment)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604778"></a>

## FXmlFile::FXmlFile

Source/Runtime/XmlParser/Public/XmlFile.h, строка 30 · function

```
FXmlFile::FXmlFile()
```

AST · строки 30–30

```
30 Инициализирует — : RootNode(nullptr), bFileLoaded(false)
30 Пустое тело функции.
```

<a id="sym-1604779"></a>

## FXmlFile::FXmlFile

Source/Runtime/XmlParser/Public/XmlFile.h, строка 37 · prototype

```
FXmlFile::FXmlFile(const FString & InFile,EConstructMethod::Type ConstructMethod=EConstructMethod::ConstructFromFile)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604728)

Комментарий исходника

```
Constructs the file with the passed path. InFile is either treated as a filename to open, or as a text
buffer to load.
@param	InFile				The path/text to use
@param	ConstructMethod		Whether to load a file of use the string as a buffer of xml data
```

<a id="sym-1604780"></a>

## FXmlFile::~FXmlFile

Source/Runtime/XmlParser/Public/XmlFile.h, строка 38 · function

```
FXmlFile::~FXmlFile()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает Clear()
```

<a id="sym-1604781"></a>

## FXmlFile::FXmlFile

Source/Runtime/XmlParser/Public/XmlFile.h, строка 40 · prototype

```
FXmlFile::FXmlFile(const FXmlFile & rhs)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1604782"></a>

## FXmlFile::operator =

Source/Runtime/XmlParser/Public/XmlFile.h, строка 41 · prototype

```
FXmlFile & FXmlFile::operator =(const FXmlFile & rhs)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1604783"></a>

## FXmlFile::LoadFile

Source/Runtime/XmlParser/Public/XmlFile.h, строка 49 · prototype

```
bool FXmlFile::LoadFile(const FString & Path,EConstructMethod::Type ConstructMethod=EConstructMethod::ConstructFromFile)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604729)

Комментарий исходника

```
Loads the file with the passed path. Path is either treated as a filename to open, or as a text
buffer to load.
@param	Path				The path/text to use
@param	ConstructMethod		Whether to load a file of use the string as a buffer of xml data
```

<a id="sym-1604784"></a>

## FXmlFile::GetLastError

Source/Runtime/XmlParser/Public/XmlFile.h, строка 51 · prototype

```
FString FXmlFile::GetLastError() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604730)

Комментарий исходника

```
Gets the last error message from the class
```

<a id="sym-1604785"></a>

## FXmlFile::Clear

Source/Runtime/XmlParser/Public/XmlFile.h, строка 53 · prototype

```
void FXmlFile::Clear()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604731)

Комментарий исходника

```
Clears the file of all internals. Note: Makes any existing pointers to FXmlNode's INVALID
```

<a id="sym-1604786"></a>

## FXmlFile::IsValid

Source/Runtime/XmlParser/Public/XmlFile.h, строка 55 · prototype

```
bool FXmlFile::IsValid() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604732)

Комментарий исходника

```
Checks to see if a file is loaded
```

<a id="sym-1604787"></a>

## FXmlFile::GetRootNode

Source/Runtime/XmlParser/Public/XmlFile.h, строка 62 · prototype

```
const FXmlNode * FXmlFile::GetRootNode() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604733)

Комментарий исходника

```
Returns the root node of the loaded file. nullptr if no file loaded. 
It is assumed that there will always be one and only one root node.
@return						Pointer to root node
```

<a id="sym-1604788"></a>

## FXmlFile::GetRootNode

Source/Runtime/XmlParser/Public/XmlFile.h, строка 69 · prototype

```
FXmlNode * FXmlFile::GetRootNode()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604734)

Комментарий исходника

```
Returns the root node of the loaded file. nullptr if no file loaded. 
It is assumed that there will always be one and only one root node.
@return						Pointer to root node
```

<a id="sym-1604789"></a>

## FXmlFile::Save

Source/Runtime/XmlParser/Public/XmlFile.h, строка 76 · prototype

```
bool FXmlFile::Save(const FString & Path)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604735)

Комментарий исходника

```
Write to disk, UTF-16 format only at the moment
@param	Path				File path to save to
@return						Whether writing the XML to a file succeeded
```

<a id="sym-1604790"></a>

## FXmlFile::EnableAttemptToPreserveWhitespaceHack

Source/Runtime/XmlParser/Public/XmlFile.h, строка 85 · prototype

```
void FXmlFile::EnableAttemptToPreserveWhitespaceHack()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604750)

Комментарий исходника

```
Turns on a specific hack that is only used by the crash report client in order
to retain newlines for callstacks. This is important on the server side when we 
display the callstacks to content creators. Without the content-whitespace,
they're bascially illegible. Neither version of the DOM we create is technically
true to the XML spec.
```

<a id="sym-1604791"></a>

## FXmlFile::PreProcessInput

Source/Runtime/XmlParser/Public/XmlFile.h, строка 90 · prototype

```
void FXmlFile::PreProcessInput(TArray<FString> & Input)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604737)

Комментарий исходника

```
Pre-processes the file doing anything necessary (such as removing comments)
```

<a id="sym-1604792"></a>

## FXmlFile::WhiteOut

Source/Runtime/XmlParser/Public/XmlFile.h, строка 92 · prototype

```
void FXmlFile::WhiteOut(TArray<FString> & Input,int32 LineStart,int32 LineEnd,int32 IndexStart,int32 IndexEnd)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604738)

Комментарий исходника

```
Whites of the text at the specified locations in a passed-in array
```

<a id="sym-1604793"></a>

## FXmlFile::Tokenize

Source/Runtime/XmlParser/Public/XmlFile.h, строка 94 · prototype

```
void FXmlFile::Tokenize(FStringView Input,TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604742)

Комментарий исходника

```
Converts the passed input into a list of tokens for parsing
```

<a id="sym-1604794"></a>

## FXmlFile::Tokenize

Source/Runtime/XmlParser/Public/XmlFile.h, строка 96 · prototype

```
TArray<FString> FXmlFile::Tokenize(const TArray<FString> & Input)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604743)

Комментарий исходника

```
Converts the passed input into a list of tokens for parsing
```

<a id="sym-1604795"></a>

## FXmlFile::AddAttribute

Source/Runtime/XmlParser/Public/XmlFile.h, строка 101 · prototype

```
void FXmlFile::AddAttribute(const FString & InToken,TArray<FXmlAttribute> & OutAttributes)
```

Комментарий исходника

```
Add an attribute to the passed-in array.
This makes the assumption that an attribute comes in as one 'token' (i.e. no spaces between tag="value").
```

<a id="sym-1604796"></a>

## FXmlFile::CreateRootNode

Source/Runtime/XmlParser/Public/XmlFile.h, строка 103 · prototype

```
FXmlNode * FXmlFile::CreateRootNode(TArrayView<const FString> Tokens)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604746)

Комментарий исходника

```
Recursively creates nodes from the list of tokens
```

<a id="sym-1604797"></a>

## FXmlFile::HookUpNextPtrs

Source/Runtime/XmlParser/Public/XmlFile.h, строка 105 · prototype

```
void FXmlFile::HookUpNextPtrs(FXmlNode * Node)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604747)

Комментарий исходника

```
Hook next ptrs up recursively
```

<a id="sym-1604798"></a>

## FXmlFile::CreateNodes

Source/Runtime/XmlParser/Public/XmlFile.h, строка 107 · prototype

```
void FXmlFile::CreateNodes(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604748)

Комментарий исходника

```
Creates the internal file representation as a bunch of FXmlNode's
```

<a id="sym-1604799"></a>

## FXmlFile::WriteNodeHierarchy

Source/Runtime/XmlParser/Public/XmlFile.h, строка 109 · prototype

```
void FXmlFile::WriteNodeHierarchy(const FXmlNode & Node,const FString & Indent,FString & Output)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604749)

Комментарий исходника

```
Writes a node hierarchy at the given root to a string
```

<a id="sym-1604800"></a>

## FXmlAttribute::FXmlAttribute

Source/Runtime/XmlParser/Public/XmlNode.h, строка 15 · function

```
FXmlAttribute::FXmlAttribute(const FString & InTag,const FString & InValue)
```

AST · строки 15–19

```
16 Инициализирует — : Tag(InTag) , Value(InValue)
18 Пустое тело функции.
```

<a id="sym-1604801"></a>

## FXmlAttribute::GetTag

Source/Runtime/XmlParser/Public/XmlNode.h, строка 22 · prototype

```
const FString & FXmlAttribute::GetTag() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604757)

Комментарий исходника

```
Gets the tag of the attribute
```

<a id="sym-1604802"></a>

## FXmlAttribute::GetValue

Source/Runtime/XmlParser/Public/XmlNode.h, строка 25 · prototype

```
const FString & FXmlAttribute::GetValue() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604758)

Комментарий исходника

```
Gets the value of the attribute
```

<a id="sym-1604803"></a>

## FXmlNode::FXmlNode

Source/Runtime/XmlParser/Public/XmlNode.h, строка 43 · function

```
FXmlNode::FXmlNode()
```

AST · строки 43–43

```
43 Инициализирует — : NextNode(nullptr)
43 Пустое тело функции.
```

<a id="sym-1604804"></a>

## FXmlNode::FXmlNode

Source/Runtime/XmlParser/Public/XmlNode.h, строка 45 · function

```
FXmlNode::FXmlNode(const FXmlNode & rhs)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1604805"></a>

## FXmlNode::~FXmlNode

Source/Runtime/XmlParser/Public/XmlNode.h, строка 47 · function

```
FXmlNode::~FXmlNode()
```

Передаёт управление Delete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает Delete()
```

<a id="sym-1604806"></a>

## FXmlNode::Delete

Source/Runtime/XmlParser/Public/XmlNode.h, строка 52 · prototype

```
void FXmlNode::Delete()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604759)

Комментарий исходника

```
Recursively deletes the nodes for cleanup
```

<a id="sym-1604807"></a>

## FXmlNode::GetNextNode

Source/Runtime/XmlParser/Public/XmlNode.h, строка 57 · prototype

```
const FXmlNode * FXmlNode::GetNextNode() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604760)

Комментарий исходника

```
Gets the next node in a list of nodes
```

<a id="sym-1604808"></a>

## FXmlNode::GetChildrenNodes

Source/Runtime/XmlParser/Public/XmlNode.h, строка 59 · prototype

```
const TArray<FXmlNode * > & FXmlNode::GetChildrenNodes() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604761)

Комментарий исходника

```
Gets a list of children nodes
```

<a id="sym-1604809"></a>

## FXmlNode::GetFirstChildNode

Source/Runtime/XmlParser/Public/XmlNode.h, строка 61 · prototype

```
const FXmlNode * FXmlNode::GetFirstChildNode() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604762)

Комментарий исходника

```
Gets the first child of this node which can be iterated into with GetNextNode
```

<a id="sym-1604810"></a>

## FXmlNode::FindChildNode

Source/Runtime/XmlParser/Public/XmlNode.h, строка 63 · prototype

```
const FXmlNode * FXmlNode::FindChildNode(const FString & InTag) const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604763)

Комментарий исходника

```
Finds the first child node that contains the specified tag
```

<a id="sym-1604811"></a>

## FXmlNode::FindChildNode

Source/Runtime/XmlParser/Public/XmlNode.h, строка 65 · prototype

```
FXmlNode * FXmlNode::FindChildNode(const FString & InTag)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604764)

Комментарий исходника

```
Finds the first child node that contains the specified tag
```

<a id="sym-1604812"></a>

## FXmlNode::GetTag

Source/Runtime/XmlParser/Public/XmlNode.h, строка 67 · prototype

```
const FString & FXmlNode::GetTag() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604765)

Комментарий исходника

```
Gets the tag of the node
```

<a id="sym-1604813"></a>

## FXmlNode::GetContent

Source/Runtime/XmlParser/Public/XmlNode.h, строка 69 · prototype

```
const FString & FXmlNode::GetContent() const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604766)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1604814"></a>

## FXmlNode::SetContent

Source/Runtime/XmlParser/Public/XmlNode.h, строка 71 · prototype

```
void FXmlNode::SetContent(const FString & InContent)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604767)

Комментарий исходника

```
Sets the new value of the node
```

<a id="sym-1604815"></a>

## FXmlNode::SetAttributes

Source/Runtime/XmlParser/Public/XmlNode.h, строка 73 · prototype

```
void FXmlNode::SetAttributes(const TArray<FXmlAttribute> & InAttributes)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604768)

Комментарий исходника

```
Sets the attributes of the node
```

<a id="sym-1604816"></a>

## FXmlNode::GetAttributes

Source/Runtime/XmlParser/Public/XmlNode.h, строка 80 · function

```
const TArray<FXmlAttribute> & FXmlNode::GetAttributes() const
```

Границы Ctags · строки 80–83

```
82 Возвращает Attributes
```

<a id="sym-1604817"></a>

## FXmlNode::GetAttribute

Source/Runtime/XmlParser/Public/XmlNode.h, строка 86 · prototype

```
FString FXmlNode::GetAttribute(const FString & InTag) const
```

[Разбор связанной реализации](symbols-1605.md#sym-1604769)

Комментарий исходника

```
Gets an attribute that corresponds with the passed-in tag
```

<a id="sym-1604818"></a>

## FXmlNode::AppendChildNode

Source/Runtime/XmlParser/Public/XmlNode.h, строка 94 · prototype

```
void FXmlNode::AppendChildNode(const FString & InTag,const FString & InContent=FString (),const TArray<FXmlAttribute> & InAttributes=TArray<FXmlAttribute> ())
```

[Разбор связанной реализации](symbols-1605.md#sym-1604770)

Комментарий исходника

```
Adds a child node to this node  
@param	InTag				The tag of the child node
@param	InContent			(optional) The content of the child node
@param	InAttributes		(optional) An array of attributes of the child node
```

<a id="sym-1604819"></a>

## agsCheckDriverVersion

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 377 · prototype

```
AGSDriverVersionResult agsCheckDriverVersion(const char * radeonSoftwareVersionReported,unsigned int radeonSoftwareVersionRequired)
```

Комментарий исходника

```

Helper function to check the installed software version against the required software version.

\param [in] radeonSoftwareVersionReported       The Radeon Software Version returned from \ref AGSGPUInfo::radeonSoftwareVersion.
\param [in] radeonSoftwareVersionRequired       The Radeon Software Version to check against.  This is specificed using \ref AGS_MAKE_VERSION.
\return                                         The result of the check.
```

<a id="sym-1604820"></a>

## agsGetVersionNumber

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 384 · prototype

```
int agsGetVersionNumber()
```

Комментарий исходника

```

Function to return the AGS version number.

\return                                         The version number made using AGS_MAKE_VERSION( AMD_AGS_VERSION_MAJOR, AMD_AGS_VERSION_MINOR, AMD_AGS_VERSION_PATCH ).
```

<a id="sym-1604821"></a>

## agsInitialize

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 400 · prototype

```
AGSReturnCode agsInitialize(int agsVersion,const AGSConfiguration * config,AGSContext ** context,AGSGPUInfo * gpuInfo)
```

Комментарий исходника

```

Function used to initialize the AGS library.
agsVersion must be specified as AGS_MAKE_VERSION( AMD_AGS_VERSION_MAJOR, AMD_AGS_VERSION_MINOR, AMD_AGS_VERSION_PATCH ) or the call will return \ref AGS_INVALID_ARGS.
Must be called prior to any of the subsequent AGS API calls.
Must be called prior to ID3D11Device or ID3D12Device creation.
\note The caller of this function should handle the possibility of the call failing in the cases below. One option is to do a vendor id check and only call \ref agsInitialize if there is an AMD GPU present.
\note This function will fail with \ref AGS_NO_AMD_DRIVER_INSTALLED if there is no AMD driver found on the system.
\note This function will fail with \ref AGS_LEGACY_DRIVER in Catalyst versions before 12.20.

\param [in] agsVersion                          The API version specified using the \ref AGS_MAKE_VERSION macro. If this does not match the version in the binary this initialization call will fail.
\param [in] config                              Optional pointer to a AGSConfiguration struct to override the default library configuration.
\param [out] context                            Address of a pointer to a context. This function allocates a context on the heap which is then required for all subsequent API calls.
\param [out] gpuInfo                            Optional pointer to a AGSGPUInfo struct which will get filled in for all the GPUs in the system.
```

<a id="sym-1604822"></a>

## agsDeInitialize

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 407 · prototype

```
AGSReturnCode agsDeInitialize(AGSContext * context)
```

Комментарий исходника

```

Function used to clean up the AGS library.

\param [in] context                             Pointer to a context. This function will deallocate the context from the heap.
```

<a id="sym-1604823"></a>

## agsSetDisplayMode

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 424 · prototype

```
AGSReturnCode agsSetDisplayMode(AGSContext * context,int deviceIndex,int displayIndex,const AGSDisplaySettings * settings)
```

Комментарий исходника

```

Function used to set a specific display into HDR mode
\note Setting all of the values apart from color space and transfer function to zero will cause the display to use defaults.
\note Call this function after each mode change (switch to fullscreen, any change in swapchain etc).
\note HDR10 PQ mode requires a 1010102 swapchain.
\note HDR10 scRGB mode requires an FP16 swapchain.
\note Freesync HDR scRGB mode requires an FP16 swapchain.
\note Freesync HDR Gamma 2.2 mode requires a 1010102 swapchain.
\note Dolby Vision requires a 8888 UNORM swapchain.

\param [in] context                             Pointer to a context. This is generated by \ref agsInitialize
\param [in] deviceIndex                         The index of the device listed in \ref AGSGPUInfo::devices.
\param [in] displayIndex                        The index of the display listed in \ref AGSDeviceInfo::displays.
\param [in] settings                            Pointer to the display settings to use.
```

<a id="sym-1604824"></a>

## agsDriverExtensionsDX12_CreateDevice

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 507 · prototype

```
AGSReturnCode agsDriverExtensionsDX12_CreateDevice(AGSContext * context,const AGSDX12DeviceCreationParams * creationParams,const AGSDX12ExtensionParams * extensionParams,AGSDX12ReturnedParams * returnedParams)
```

Комментарий исходника

```

Function used to create a D3D12 device with additional AMD-specific initialization parameters.

When using the HLSL shader extensions please note:
* The shader compiler should not use the D3DCOMPILE_SKIP_OPTIMIZATION (/Od) option, otherwise it will not work.
* The shader compiler needs D3DCOMPILE_ENABLE_STRICTNESS (/Ges) enabled.
* The intrinsic instructions require a 5.1 shader model.
* The Root Signature will need to reserve an extra UAV resource slot. This is not a real resource that requires allocating, it is just used to encode the intrinsic instructions.

The easiest way to set up the reserved UAV slot is to specify it at u0.  The register space id will automatically be assumed to be \ref AGS_DX12_SHADER_INSTRINSICS_SPACE_ID.
The HLSL expects this as default and the set up code would look similar to this:
\code{.cpp}
CD3DX12_DESCRIPTOR_RANGE range[];
...
range[ 0 ].Init( D3D12_DESCRIPTOR_RANGE_TYPE_UAV, 1, 0, AGS_DX12_SHADER_INSTRINSICS_SPACE_ID ); // u0 at driver-reserved space id
\endcode

Newer drivers also support a user-specified slot in which case the register space id is assumed to be 0.  It is important that the \ref AGSDX12ReturnedParams::ExtensionsSupported::UAVBindSlot bit is set.
to ensure the driver can support this.  If not, then u0 and \ref AGS_DX12_SHADER_INSTRINSICS_SPACE_ID must be used.
If the driver does support this feature and a non zero slot is required, then the HLSL must also define AMD_EXT_SHADER_INTRINSIC_UAV_OVERRIDE as the matching slot value.

\param [in] context                             Pointer to a context. This is generated by \ref agsInitialize
\param [in] creationParams                      Pointer to the struct to specify the existing DX12 device creation parameters.
\param [in] extensionParams                     Optional pointer to the struct to specify DX12 additional device creation parameters.
\param [out] returnedParams                     Pointer to struct to hold all the returned parameters from the call.
```

<a id="sym-1604825"></a>

## agsDriverExtensionsDX12_DestroyDevice

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 517 · prototype

```
AGSReturnCode agsDriverExtensionsDX12_DestroyDevice(AGSContext * context,ID3D12Device * device,unsigned int * deviceReferences)
```

Комментарий исходника

```

Function to destroy the D3D12 device.
This call will also cleanup any AMD-specific driver extensions for D3D12.

\param [in] context                             Pointer to a context.
\param [in] device                              Pointer to the D3D12 device.
\param [out] deviceReferences                   Optional pointer to an unsigned int that will be set to the value returned from device->Release().
```

<a id="sym-1604826"></a>

## agsDriverExtensionsDX12_PushMarker

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 533 · prototype

```
AGSReturnCode agsDriverExtensionsDX12_PushMarker(AGSContext * context,ID3D12GraphicsCommandList * commandList,const char * data)
```

Комментарий исходника

```

Function used to push an AMD user marker onto the command list.
This is only has an effect if \ref AGSDX12ReturnedParams::ExtensionsSupported::userMarkers is present.
Supported in Radeon Software Version 17.9.1 onwards.

\param [in] context                             Pointer to a context.
\param [in] commandList                         Pointer to the command list.
\param [in] data                                The marker string.
```

<a id="sym-1604827"></a>

## agsDriverExtensionsDX12_PopMarker

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 542 · prototype

```
AGSReturnCode agsDriverExtensionsDX12_PopMarker(AGSContext * context,ID3D12GraphicsCommandList * commandList)
```

Комментарий исходника

```

Function used to pop an AMD user marker on the command list.
Supported in Radeon Software Version 17.9.1 onwards.

\param [in] context                             Pointer to a context.
\param [in] commandList                         Pointer to the command list.
```

<a id="sym-1604828"></a>

## agsDriverExtensionsDX12_SetMarker

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 552 · prototype

```
AGSReturnCode agsDriverExtensionsDX12_SetMarker(AGSContext * context,ID3D12GraphicsCommandList * commandList,const char * data)
```

Комментарий исходника

```

Function used to insert an single event AMD user marker onto the command list.
Supported in Radeon Software Version 17.9.1 onwards.

\param [in] context                             Pointer to a context.
\param [in] commandList                         Pointer to the command list.
\param [in] data                                The marker string.
```

<a id="sym-1604829"></a>

## agsDriverExtensionsDX11_CreateDevice

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 650 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_CreateDevice(AGSContext * context,const AGSDX11DeviceCreationParams * creationParams,const AGSDX11ExtensionParams * extensionParams,AGSDX11ReturnedParams * returnedParams)
```

Комментарий исходника

```

Function used to create a D3D11 device with additional AMD-specific initialization parameters.

When using the HLSL shader extensions please note:
* The shader compiler should not use the D3DCOMPILE_SKIP_OPTIMIZATION (/Od) option, otherwise it will not work.
* The shader compiler needs D3DCOMPILE_ENABLE_STRICTNESS (/Ges) enabled.

\param [in] context                             Pointer to a context. This is generated by \ref agsInitialize
\param [in] creationParams                      Pointer to the struct to specify the existing DX11 device creation parameters.
\param [in] extensionParams                     Optional pointer to the struct to specify DX11 additional device creation parameters.
\param [out] returnedParams                     Pointer to struct to hold all the returned parameters from the call.
```

<a id="sym-1604830"></a>

## agsDriverExtensionsDX11_DestroyDevice

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 662 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_DestroyDevice(AGSContext * context,ID3D11Device * device,unsigned int * deviceReferences,ID3D11DeviceContext * immediateContext,unsigned int * immediateContextReferences)
```

Комментарий исходника

```

Function to destroy the D3D11 device and its immediate context.
This call will also cleanup any AMD-specific driver extensions for D3D11.

\param [in] context                             Pointer to a context.
\param [in] device                              Pointer to the D3D11 device.
\param [out] deviceReferences                   Optional pointer to an unsigned int that will be set to the value returned from device->Release().
\param [in] immediateContext                    Pointer to the D3D11 immediate device context.
\param [out] immediateContextReferences         Optional pointer to an unsigned int that will be set to the value returned from immediateContext->Release().
```

<a id="sym-1604831"></a>

## agsDriverExtensionsDX11_WriteBreadcrumb

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 901 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_WriteBreadcrumb(AGSContext * context,const AGSBreadcrumbMarker * marker)
```

Комментарий исходника

```

Function to write a breadcrumb marker.

This method inserts a write marker operation in the GPU command stream. In the case where the GPU is hanging the write
command will never be reached and the marker will never get written to memory.

In order to use this function, \ref AGSDX11ExtensionParams::numBreadcrumbMarkers must be set to a non zero value.

\param [in] context                             Pointer to a context.
\param [in] marker                              Pointer to a marker.
```

<a id="sym-1604832"></a>

## agsDriverExtensionsDX11_IASetPrimitiveTopology

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 933 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_IASetPrimitiveTopology(AGSContext * context,D3D_PRIMITIVE_TOPOLOGY topology)
```

Комментарий исходника

```

Function used to set the primitive topology. If you are using any of the extended topology types, then this function should
be called to set ALL topology types.

The Quad List extension is a convenient way to submit quads without using an index buffer. Note that this still submits two triangles at the driver level.
In order to use this function, AGS must already be initialized and agsDriverExtensionsDX11_Init must have been called successfully.

The Screen Rect extension, which is only available on GCN hardware, allows the user to pass in three of the four corners of a rectangle.
The hardware then uses the bounding box of the vertices to rasterize the rectangle primitive (i.e. as a rectangle rather than two triangles).
\note Note that this will not return valid interpolated values, only valid SV_Position values.
\note If either the Quad List or Screen Rect extension are used, then agsDriverExtensionsDX11_IASetPrimitiveTopology should be called in place of the native DirectX11 equivalent all the time.

\param [in] context                             Pointer to a context.
\param [in] topology                            The topology to set on the D3D11 device. This can be either an AGS-defined topology such as AGS_PRIMITIVE_TOPOLOGY_QUADLIST
or a standard D3D-defined topology such as D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP.
NB. the AGS-defined types will require casting to a D3D_PRIMITIVE_TOPOLOGY type.
```

<a id="sym-1604833"></a>

## agsDriverExtensionsDX11_BeginUAVOverlap

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 966 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_BeginUAVOverlap(AGSContext * context,ID3D11DeviceContext * dxContext)
```

Комментарий исходника

```

Function used indicate to the driver that it doesn't need to sync the UAVs bound for the subsequent set of back-to-back dispatches.
When calling back-to-back draw calls or dispatch calls that write to the same UAV, the AMD DX11 driver will automatically insert a barrier to ensure there are no write after write (WAW) hazards.
If the app can guarantee there is no overlap between the writes between these calls, then this extension will remove those barriers allowing the work to run in parallel on the GPU.

Usage would be as follows:
\code{.cpp}
m_device->Dispatch( ... );  // First call that writes to the UAV

// Disable automatic WAW syncs
agsDriverExtensionsDX11_BeginUAVOverlap( m_agsContext );

// Submit other dispatches that write to the same UAV concurrently
m_device->Dispatch( ... );
m_device->Dispatch( ... );
m_device->Dispatch( ... );

// Reenable automatic WAW syncs
agsDriverExtensionsDX11_EndUAVOverlap( m_agsContext );
\endcode

\param [in] context                             Pointer to a context.
\param [in] dxContext                           Pointer to the DirectX device context.  If this is to work using the non-immediate context, then you need to check support.  If nullptr is specified, then the immediate context is assumed.
with the AGS_DX11_EXTENSION_DEFERRED_CONTEXTS bit.
```

<a id="sym-1604834"></a>

## agsDriverExtensionsDX11_EndUAVOverlap

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 975 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_EndUAVOverlap(AGSContext * context,ID3D11DeviceContext * dxContext)
```

Комментарий исходника

```

Function used indicate to the driver it can no longer overlap the batch of back-to-back dispatches that has been submitted.

\param [in] context                             Pointer to a context.
\param [in] dxContext                           Pointer to the DirectX device context.  If this is to work using the non-immediate context, then you need to check support.  If nullptr is specified, then the immediate context is assumed.
with the AGS_DX11_EXTENSION_DEFERRED_CONTEXTS bit.
```

<a id="sym-1604835"></a>

## agsDriverExtensionsDX11_SetDepthBounds

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 992 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_SetDepthBounds(AGSContext * context,ID3D11DeviceContext * dxContext,bool enabled,float minDepth,float maxDepth)
```

Комментарий исходника

```

Function used to set the depth bounds test extension

\param [in] context                             Pointer to a context
\param [in] dxContext                           Pointer to the DirectX device context.  If this is to work using the non-immediate context, then you need to check support.  If nullptr is specified, then the immediate context is assumed.
\param [in] enabled                             Whether to enable or disable the depth bounds testing. If disabled, the next two args are ignored.
\param [in] minDepth                            The near depth range to clip against.
\param [in] maxDepth                            The far depth range to clip against.
```

<a id="sym-1604836"></a>

## agsDriverExtensionsDX11_MultiDrawInstancedIndirect

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1049 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_MultiDrawInstancedIndirect(AGSContext * context,ID3D11DeviceContext * dxContext,unsigned int drawCount,ID3D11Buffer * pBufferForArgs,unsigned int alignedByteOffsetForArgs,unsigned int byteStrideForArgs)
```

Комментарий исходника

```

Function used to submit a batch of draws via MultiDrawIndirect

\param [in] context                             Pointer to a context.
\param [in] dxContext                           Pointer to the DirectX device context.  If this is to work using the non-immediate context, then you need to check support.  If nullptr is specified, then the immediate context is assumed.
\param [in] drawCount                           The number of draws.
\param [in] pBufferForArgs                      The args buffer.
\param [in] alignedByteOffsetForArgs            The offset into the args buffer.
\param [in] byteStrideForArgs                   The per element stride of the args buffer.
```

<a id="sym-1604837"></a>

## agsDriverExtensionsDX11_MultiDrawIndexedInstancedIndirect

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1061 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_MultiDrawIndexedInstancedIndirect(AGSContext * context,ID3D11DeviceContext * dxContext,unsigned int drawCount,ID3D11Buffer * pBufferForArgs,unsigned int alignedByteOffsetForArgs,unsigned int byteStrideForArgs)
```

Комментарий исходника

```

Function used to submit a batch of draws via MultiDrawIndirect

\param [in] context                             Pointer to a context.
\param [in] dxContext                           Pointer to the DirectX device context.  If this is to work using the non-immediate context, then you need to check support.  If nullptr is specified, then the immediate context is assumed.
\param [in] drawCount                           The number of draws.
\param [in] pBufferForArgs                      The args buffer.
\param [in] alignedByteOffsetForArgs            The offset into the args buffer.
\param [in] byteStrideForArgs                   The per element stride of the args buffer.
```

<a id="sym-1604838"></a>

## agsDriverExtensionsDX11_MultiDrawInstancedIndirectCountIndirect

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1074 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_MultiDrawInstancedIndirectCountIndirect(AGSContext * context,ID3D11DeviceContext * dxContext,ID3D11Buffer * pBufferForDrawCount,unsigned int alignedByteOffsetForDrawCount,ID3D11Buffer * pBufferForArgs,unsigned int alignedByteOffsetForArgs,unsigned int byteStrideForArgs)
```

Комментарий исходника

```

Function used to submit a batch of draws via MultiDrawIndirect

\param [in] context                             Pointer to a context.
\param [in] dxContext                           Pointer to the DirectX device context.  If this is to work using the non-immediate context, then you need to check support.  If nullptr is specified, then the immediate context is assumed.
\param [in] pBufferForDrawCount                 The draw count buffer.
\param [in] alignedByteOffsetForDrawCount       The offset into the draw count buffer.
\param [in] pBufferForArgs                      The args buffer.
\param [in] alignedByteOffsetForArgs            The offset into the args buffer.
\param [in] byteStrideForArgs                   The per element stride of the args buffer.
```

<a id="sym-1604839"></a>

## agsDriverExtensionsDX11_MultiDrawIndexedInstancedIndirectCountIndirect

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1087 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_MultiDrawIndexedInstancedIndirectCountIndirect(AGSContext * context,ID3D11DeviceContext * dxContext,ID3D11Buffer * pBufferForDrawCount,unsigned int alignedByteOffsetForDrawCount,ID3D11Buffer * pBufferForArgs,unsigned int alignedByteOffsetForArgs,unsigned int byteStrideForArgs)
```

Комментарий исходника

```

Function used to submit a batch of draws via MultiDrawIndirect

\param [in] context                             Pointer to a context.
\param [in] dxContext                           Pointer to the DirectX device context.  If this is to work using the non-immediate context, then you need to check support.  If nullptr is specified, then the immediate context is assumed.
\param [in] pBufferForDrawCount                 The draw count buffer.
\param [in] alignedByteOffsetForDrawCount       The offset into the draw count buffer.
\param [in] pBufferForArgs                      The args buffer.
\param [in] alignedByteOffsetForArgs            The offset into the args buffer.
\param [in] byteStrideForArgs                   The per element stride of the args buffer.
```

<a id="sym-1604840"></a>

## agsDriverExtensionsDX11_SetMaxAsyncCompileThreadCount

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1108 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_SetMaxAsyncCompileThreadCount(AGSContext * context,unsigned int numberOfThreads)
```

Комментарий исходника

```

This method can be used to limit the maximum number of threads the driver uses for asynchronous shader compilation.
Setting it to 0 will disable asynchronous compilation completely and force the shaders to be compiled "inline" on the threads that call Create*Shader.

This method can only be called before any shaders are created and being compiled by the driver.
If this method is called after shaders have been created the function will return AGS_FAILURE.
This function only sets an upper limit.The driver may create fewer threads than allowed by this function.

\param [in] context                             Pointer to a context.
\param [in] numberOfThreads                     The maximum number of threads to use.
```

<a id="sym-1604841"></a>

## agsDriverExtensionsDX11_NumPendingAsyncCompileJobs

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1118 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_NumPendingAsyncCompileJobs(AGSContext * context,unsigned int * numberOfJobs)
```

Комментарий исходника

```

This method can be used to determine the total number of asynchronous shader compile jobs that are either
queued for waiting for compilation or being compiled by the driver's asynchronous compilation threads.
This method can be called at any during the lifetime of the driver.

\param [in] context                             Pointer to a context.
\param [out] numberOfJobs                       Pointer to the number of jobs in flight currently.
```

<a id="sym-1604842"></a>

## agsDriverExtensionsDX11_SetDiskShaderCacheEnabled

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1130 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_SetDiskShaderCacheEnabled(AGSContext * context,int enable)
```

Комментарий исходника

```

This method can be used to enable or disable the disk based shader cache.
Enabling/disabling the disk cache is not supported if is it disabled explicitly via Radeon Settings or by an app profile.
Calling this method under these conditions will result in AGS_FAILURE being returned.
It is recommended that this method be called before any shaders are created by the application and being compiled by the driver.
Doing so at any other time may result in the cache being left in an inconsistent state.

\param [in] context                             Pointer to a context.
\param [in] enable                              Whether to enable the disk cache. 0 to disable, 1 to enable.
```

<a id="sym-1604843"></a>

## agsDriverExtensionsDX11_SetViewBroadcastMasks

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1149 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_SetViewBroadcastMasks(AGSContext * context,unsigned long long vpMask,unsigned long long rtSliceMask,int vpMaskPerRtSliceEnabled)
```

Комментарий исходника

```

Function to control draw calls replication to multiple viewports and RT slices.
Setting any mask to 0 disables draw replication.

\param [in] context                             Pointer to a context.
\param [in] vpMask                              Viewport control bit mask.
\param [in] rtSliceMask                         RT slice control bit mask.
\param [in] vpMaskPerRtSliceEnabled             If 0, 16 lower bits of vpMask apply to all RT slices; if 1 each 16 bits of 64-bit mask apply to corresponding 4 RT slices.
```

<a id="sym-1604844"></a>

## agsDriverExtensionsDX11_GetMaxClipRects

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1157 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_GetMaxClipRects(AGSContext * context,unsigned int * maxRectCount)
```

Комментарий исходника

```

Function returns max number of supported clip rectangles.

\param [in] context                             Pointer to a context.
\param [out] maxRectCount                       Returned max number of clip rectangles.
```

<a id="sym-1604845"></a>

## agsDriverExtensionsDX11_SetClipRects

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1180 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_SetClipRects(AGSContext * context,unsigned int clipRectCount,const AGSClipRect * clipRects)
```

Комментарий исходника

```

Function sets clip rectangles.

\param [in] context                             Pointer to a context.
\param [in] clipRectCount                       Number of specified clip rectangles. Use 0 to disable clip rectangles.
\param [in] clipRects                           Array of clip rectangles.
```

<a id="sym-1604846"></a>

## agsDriverExtensionsDX11_CreateBuffer

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1216 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_CreateBuffer(AGSContext * context,const D3D11_BUFFER_DESC * desc,const D3D11_SUBRESOURCE_DATA * initialData,ID3D11Buffer ** buffer,AGSAfrTransferType transferType,AGSAfrTransferEngine transferEngine)
```

Комментарий исходника

```

Function to create a Direct3D11 resource with the specified AFR transfer type and specified transfer engine.

\param [in] context                             Pointer to a context.
\param [in] desc                                Pointer to the D3D11 resource description.
\param [in] initialData                         Optional pointer to the initializing data for the resource.
\param [out] buffer                             Returned pointer to the resource.
\param [in] transferType                        The transfer behavior.
\param [in] transferEngine                      The transfer engine to use.
```

<a id="sym-1604847"></a>

## agsDriverExtensionsDX11_CreateTexture1D

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1228 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_CreateTexture1D(AGSContext * context,const D3D11_TEXTURE1D_DESC * desc,const D3D11_SUBRESOURCE_DATA * initialData,ID3D11Texture1D ** texture1D,AGSAfrTransferType transferType,AGSAfrTransferEngine transferEngine)
```

Комментарий исходника

```

Function to create a Direct3D11 resource with the specified AFR transfer type and specified transfer engine.

\param [in] context                             Pointer to a context.
\param [in] desc                                Pointer to the D3D11 resource description.
\param [in] initialData                         Optional pointer to the initializing data for the resource.
\param [out] texture1D                          Returned pointer to the resource.
\param [in] transferType                        The transfer behavior.
\param [in] transferEngine                      The transfer engine to use.
```

<a id="sym-1604848"></a>

## agsDriverExtensionsDX11_CreateTexture2D

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1240 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_CreateTexture2D(AGSContext * context,const D3D11_TEXTURE2D_DESC * desc,const D3D11_SUBRESOURCE_DATA * initialData,ID3D11Texture2D ** texture2D,AGSAfrTransferType transferType,AGSAfrTransferEngine transferEngine)
```

Комментарий исходника

```

Function to create a Direct3D11 resource with the specified AFR transfer type and specified transfer engine.

\param [in] context                             Pointer to a context.
\param [in] desc                                Pointer to the D3D11 resource description.
\param [in] initialData                         Optional pointer to the initializing data for the resource.
\param [out] texture2D                          Returned pointer to the resource.
\param [in] transferType                        The transfer behavior.
\param [in] transferEngine                      The transfer engine to use.
```

<a id="sym-1604849"></a>

## agsDriverExtensionsDX11_CreateTexture3D

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1252 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_CreateTexture3D(AGSContext * context,const D3D11_TEXTURE3D_DESC * desc,const D3D11_SUBRESOURCE_DATA * initialData,ID3D11Texture3D ** texture3D,AGSAfrTransferType transferType,AGSAfrTransferEngine transferEngine)
```

Комментарий исходника

```

Function to create a Direct3D11 resource with the specified AFR transfer type and specified transfer engine.

\param [in] context                             Pointer to a context.
\param [in] desc                                Pointer to the D3D11 resource description.
\param [in] initialData                         Optional pointer to the initializing data for the resource.
\param [out] texture3D                          Returned pointer to the resource.
\param [in] transferType                        The transfer behavior.
\param [in] transferEngine                      The transfer engine to use.
```

<a id="sym-1604850"></a>

## agsDriverExtensionsDX11_NotifyResourceEndWrites

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1265 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_NotifyResourceEndWrites(AGSContext * context,ID3D11Resource * resource,const D3D11_RECT * transferRegions,const unsigned int * subresourceArray,unsigned int numSubresources)
```

Комментарий исходника

```

Function to notify the driver that we have finished writing to the resource this frame.
This will initiate a transfer for AGS_AFR_TRANSFER_1STEP_P2P,
AGS_AFR_TRANSFER_2STEP_NO_BROADCAST, and AGS_AFR_TRANSFER_2STEP_WITH_BROADCAST.

\param [in] context                             Pointer to a context.
\param [in] resource                            Pointer to the resource.
\param [in] transferRegions                     An array of transfer regions (can be null to specify the whole area).
\param [in] subresourceArray                    An array of subresource indices (can be null to specify all subresources).
\param [in] numSubresources                     The number of subresources in subresourceArray OR number of transferRegions. Use 0 to specify ALL subresources and one transferRegion (which may be null if specifying the whole area).
```

<a id="sym-1604851"></a>

## agsDriverExtensionsDX11_NotifyResourceBeginAllAccess

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1273 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_NotifyResourceBeginAllAccess(AGSContext * context,ID3D11Resource * resource)
```

Комментарий исходника

```

This will notify the driver that the app will begin read/write access to the resource.

\param [in] context                             Pointer to a context.
\param [in] resource                            Pointer to the resource.
```

<a id="sym-1604852"></a>

## agsDriverExtensionsDX11_NotifyResourceEndAllAccess

Source/ThirdParty/AMD/AMD_AGS/inc/amd_ags.h, строка 1283 · prototype

```
AGSReturnCode agsDriverExtensionsDX11_NotifyResourceEndAllAccess(AGSContext * context,ID3D11Resource * resource)
```

Комментарий исходника

```

This is used for AGS_AFR_TRANSFER_1STEP_P2P to notify when it is safe to initiate a transfer.
This call in frame N-(NumGpus-1) allows a 1 step P2P in frame N to start.
This should be called after agsDriverExtensionsDX11_NotifyResourceEndWrites.

\param [in] context                             Pointer to a context.
\param [in] resource                            Pointer to the resource.
```

<a id="sym-1604853"></a>

## AMFCreateComponentAmbisonic

Source/ThirdParty/AMD/Amf/components/Ambisonic2SRenderer.h, строка 77 · prototype

```
AMF_RESULT AMF_CDECL_CALL AMFCreateComponentAmbisonic(amf::AMFContext * pContext,void * reserved,amf::AMFComponent ** ppComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604854"></a>

## AMFCreateComponentAudioCapture

Source/ThirdParty/AMD/Amf/components/AudioCapture.h, строка 81 · prototype

```
AMF_RESULT AMF_CDECL_CALL AMFCreateComponentAudioCapture(amf::AMFContext * pContext,amf::AMFComponent ** ppComponent)
```

Комментарий исходника

```
Component that allows the recording of inputs such as microphones or the audio that is being
rendered.  The direction that is captured is controlled by the AUDIOCAPTURE_CAPTURE property
```

<a id="sym-1604855"></a>

## amf::AMFCaptureDevice::Start

Source/ThirdParty/AMD/Amf/components/Capture.h, строка 71 · prototype

```
amf::AMFCaptureDevice::Start()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604856"></a>

## amf::AMFCaptureDevice::Stop

Source/ThirdParty/AMD/Amf/components/Capture.h, строка 72 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFCaptureDevice::Stop()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604857"></a>

## amf::AMFCaptureManager::Update

Source/ThirdParty/AMD/Amf/components/Capture.h, строка 156 · prototype

```
amf::AMFCaptureManager::Update()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604858"></a>

## amf::AMFCaptureManager::GetDeviceCount

Source/ThirdParty/AMD/Amf/components/Capture.h, строка 157 · prototype

```
amf_int32 AMF_STD_CALL amf::AMFCaptureManager::GetDeviceCount()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604859"></a>

## amf::AMFCaptureManager::GetDevice

Source/ThirdParty/AMD/Amf/components/Capture.h, строка 158 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFCaptureManager::GetDevice(amf_int32 index,AMFCaptureDevice ** pDevice)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604860"></a>

## amf::AMFCaptureManagerVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Capture.h, строка 172 · prototype

```
amf::AMFCaptureManagerVtbl::amf_long(AMF_STD_CALL * Acquire)
```

Комментарий исходника

```
AMFInterface interface
```

<a id="sym-1604861"></a>

## amf::AMFCaptureManagerVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Capture.h, строка 173 · prototype

```
amf::AMFCaptureManagerVtbl::amf_long(AMF_STD_CALL * Release)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604862"></a>

## amf::AMFCaptureManagerVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Capture.h, строка 174 · prototype

```
meta:enum amf::AMFCaptureManagerVtbl::AMF_RESULT(AMF_STD_CALL * QueryInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604863"></a>

## AMFCreateComponentChromaKey

Source/ThirdParty/AMD/Amf/components/ChromaKey.h, строка 74 · prototype

```
AMF_RESULT AMF_CDECL_CALL AMFCreateComponentChromaKey(amf::AMFContext * pContext,amf::AMFComponentEx ** ppComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604864"></a>

## amf::AMFDataAllocatorCB::AllocBuffer

Source/ThirdParty/AMD/Amf/components/Component.h, строка 62 · prototype

```
amf::AMFDataAllocatorCB::AllocBuffer(AMF_MEMORY_TYPE type,amf_size size,AMFBuffer ** ppBuffer)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604865"></a>

## amf::AMFDataAllocatorCB::AllocSurface

Source/ThirdParty/AMD/Amf/components/Component.h, строка 63 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFDataAllocatorCB::AllocSurface(AMF_MEMORY_TYPE type,AMF_SURFACE_FORMAT format,amf_int32 width,amf_int32 height,amf_int32 hPitch,amf_int32 vPitch,AMFSurface ** ppSurface)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604866"></a>

## amf::AMFComponentOptimizationCallback::OnComponentOptimizationProgress

Source/ThirdParty/AMD/Amf/components/Component.h, строка 97 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponentOptimizationCallback::OnComponentOptimizationProgress(amf_uint percent)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604867"></a>

## amf::AMFComponentOptimizationCallbackVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 104 · prototype

```
amf::AMFComponentOptimizationCallbackVtbl::AMF_RESULT(AMF_STD_CALL * OnComponentOptimizationProgress)
```

Комментарий исходника

```
AMFDataAllocatorCB interface
```

<a id="sym-1604868"></a>

## amf::AMFComponent::Init

Source/ThirdParty/AMD/Amf/components/Component.h, строка 122 · prototype

```
amf::AMFComponent::Init(AMF_SURFACE_FORMAT format,amf_int32 width,amf_int32 height)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604869"></a>

## amf::AMFComponent::ReInit

Source/ThirdParty/AMD/Amf/components/Component.h, строка 123 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::ReInit(amf_int32 width,amf_int32 height)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604870"></a>

## amf::AMFComponent::Terminate

Source/ThirdParty/AMD/Amf/components/Component.h, строка 124 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::Terminate()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604871"></a>

## amf::AMFComponent::Drain

Source/ThirdParty/AMD/Amf/components/Component.h, строка 125 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::Drain()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604872"></a>

## amf::AMFComponent::Flush

Source/ThirdParty/AMD/Amf/components/Component.h, строка 126 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::Flush()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604873"></a>

## amf::AMFComponent::SubmitInput

Source/ThirdParty/AMD/Amf/components/Component.h, строка 128 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::SubmitInput(AMFData * pData)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604874"></a>

## amf::AMFComponent::QueryOutput

Source/ThirdParty/AMD/Amf/components/Component.h, строка 129 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::QueryOutput(AMFData ** ppData)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604875"></a>

## amf::AMFComponent::GetContext

Source/ThirdParty/AMD/Amf/components/Component.h, строка 130 · prototype

```
AMFContext * AMF_STD_CALL amf::AMFComponent::GetContext()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604876"></a>

## amf::AMFComponent::SetOutputDataAllocatorCB

Source/ThirdParty/AMD/Amf/components/Component.h, строка 131 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::SetOutputDataAllocatorCB(AMFDataAllocatorCB * callback)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604877"></a>

## amf::AMFComponent::GetCaps

Source/ThirdParty/AMD/Amf/components/Component.h, строка 133 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::GetCaps(AMFCaps ** ppCaps)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604878"></a>

## amf::AMFComponent::Optimize

Source/ThirdParty/AMD/Amf/components/Component.h, строка 134 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponent::Optimize(AMFComponentOptimizationCallback * pCallback)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604879"></a>

## amf::AMFComponentVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Component.h, строка 147 · prototype

```
amf::AMFComponentVtbl::amf_long(AMF_STD_CALL * Acquire)
```

Комментарий исходника

```
AMFInterface interface
```

<a id="sym-1604880"></a>

## amf::AMFComponentVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Component.h, строка 148 · prototype

```
amf::AMFComponentVtbl::amf_long(AMF_STD_CALL * Release)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604881"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 149 · prototype

```
meta:enum amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * QueryInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604882"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 152 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * SetProperty)
```

Комментарий исходника

```
AMFPropertyStorage interface
```

<a id="sym-1604883"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 153 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * GetProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604884"></a>

## amf::AMFComponentVtbl::amf_bool

Source/ThirdParty/AMD/Amf/components/Component.h, строка 154 · prototype

```
amf::AMFComponentVtbl::amf_bool(AMF_STD_CALL * HasProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604885"></a>

## amf::AMFComponentVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/Component.h, строка 155 · prototype

```
amf::AMFComponentVtbl::amf_size(AMF_STD_CALL * GetPropertyCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604886"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 156 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604887"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 157 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * Clear)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604888"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 158 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * AddTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604889"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 159 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * CopyTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604890"></a>

## amf::AMFComponentVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/Component.h, строка 165 · prototype

```
amf::AMFComponentVtbl::amf_size(AMF_STD_CALL * GetPropertiesInfoCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604891"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 166 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyInfoAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604892"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 167 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604893"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 168 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * ValidateProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604894"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 172 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * Init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604895"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 173 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * ReInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604896"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 174 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * Terminate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604897"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 175 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * Drain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604898"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 176 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * Flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604899"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 178 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * SubmitInput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604900"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 179 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * QueryOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604901"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 181 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * SetOutputDataAllocatorCB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604902"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 183 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * GetCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604903"></a>

## amf::AMFComponentVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 184 · prototype

```
amf::AMFComponentVtbl::AMF_RESULT(AMF_STD_CALL * Optimize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604904"></a>

## amf::AMFInput::SubmitInput

Source/ThirdParty/AMD/Amf/components/Component.h, строка 202 · prototype

```
amf::AMFInput::SubmitInput(AMFData * pData)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604905"></a>

## amf::AMFInputVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Component.h, строка 215 · prototype

```
amf::AMFInputVtbl::amf_long(AMF_STD_CALL * Acquire)
```

Комментарий исходника

```
AMFInterface interface
```

<a id="sym-1604906"></a>

## amf::AMFInputVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Component.h, строка 216 · prototype

```
amf::AMFInputVtbl::amf_long(AMF_STD_CALL * Release)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604907"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 217 · prototype

```
meta:enum amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * QueryInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604908"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 220 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * SetProperty)
```

Комментарий исходника

```
AMFPropertyStorage interface
```

<a id="sym-1604909"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 221 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * GetProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604910"></a>

## amf::AMFInputVtbl::amf_bool

Source/ThirdParty/AMD/Amf/components/Component.h, строка 222 · prototype

```
amf::AMFInputVtbl::amf_bool(AMF_STD_CALL * HasProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604911"></a>

## amf::AMFInputVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/Component.h, строка 223 · prototype

```
amf::AMFInputVtbl::amf_size(AMF_STD_CALL * GetPropertyCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604912"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 224 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604913"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 225 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * Clear)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604914"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 226 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * AddTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604915"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 227 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * CopyTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604916"></a>

## amf::AMFInputVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/Component.h, строка 233 · prototype

```
amf::AMFInputVtbl::amf_size(AMF_STD_CALL * GetPropertiesInfoCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604917"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 234 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyInfoAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604918"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 235 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604919"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 236 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * ValidateProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604920"></a>

## amf::AMFInputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 239 · prototype

```
amf::AMFInputVtbl::AMF_RESULT(AMF_STD_CALL * SubmitInput)
```

Комментарий исходника

```
AMFInput interface
```

<a id="sym-1604921"></a>

## amf::AMFOutput::QueryOutput

Source/ThirdParty/AMD/Amf/components/Component.h, строка 258 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFOutput::QueryOutput(AMFData ** ppData)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604922"></a>

## amf::AMFOutputVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Component.h, строка 271 · prototype

```
amf::AMFOutputVtbl::amf_long(AMF_STD_CALL * Acquire)
```

Комментарий исходника

```
AMFInterface interface
```

<a id="sym-1604923"></a>

## amf::AMFOutputVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Component.h, строка 272 · prototype

```
amf::AMFOutputVtbl::amf_long(AMF_STD_CALL * Release)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604924"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 273 · prototype

```
meta:enum amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * QueryInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604925"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 276 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * SetProperty)
```

Комментарий исходника

```
AMFPropertyStorage interface
```

<a id="sym-1604926"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 277 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * GetProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604927"></a>

## amf::AMFOutputVtbl::amf_bool

Source/ThirdParty/AMD/Amf/components/Component.h, строка 278 · prototype

```
amf::AMFOutputVtbl::amf_bool(AMF_STD_CALL * HasProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604928"></a>

## amf::AMFOutputVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/Component.h, строка 279 · prototype

```
amf::AMFOutputVtbl::amf_size(AMF_STD_CALL * GetPropertyCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604929"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 280 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604930"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 281 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * Clear)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604931"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 282 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * AddTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604932"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 283 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * CopyTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604933"></a>

## amf::AMFOutputVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/Component.h, строка 289 · prototype

```
amf::AMFOutputVtbl::amf_size(AMF_STD_CALL * GetPropertiesInfoCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604934"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 290 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyInfoAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604935"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 291 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604936"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 292 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * ValidateProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604937"></a>

## amf::AMFOutputVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 295 · prototype

```
amf::AMFOutputVtbl::AMF_RESULT(AMF_STD_CALL * QueryOutput)
```

Комментарий исходника

```
AMFOutput interface
```

<a id="sym-1604938"></a>

## amf::AMFComponentEx::GetInputCount

Source/ThirdParty/AMD/Amf/components/Component.h, строка 314 · prototype

```
amf::AMFComponentEx::GetInputCount()
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604939"></a>

## amf::AMFComponentEx::GetOutputCount

Source/ThirdParty/AMD/Amf/components/Component.h, строка 315 · prototype

```
amf_int32 AMF_STD_CALL amf::AMFComponentEx::GetOutputCount()
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604940"></a>

## amf::AMFComponentEx::GetInput

Source/ThirdParty/AMD/Amf/components/Component.h, строка 317 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponentEx::GetInput(amf_int32 index,AMFInput ** ppInput)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604941"></a>

## amf::AMFComponentEx::GetOutput

Source/ThirdParty/AMD/Amf/components/Component.h, строка 318 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFComponentEx::GetOutput(amf_int32 index,AMFOutput ** ppOutput)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604942"></a>

## amf::AMFComponentExVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Component.h, строка 332 · prototype

```
amf::AMFComponentExVtbl::amf_long(AMF_STD_CALL * Acquire)
```

Комментарий исходника

```
AMFInterface interface
```

<a id="sym-1604943"></a>

## amf::AMFComponentExVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/Component.h, строка 333 · prototype

```
amf::AMFComponentExVtbl::amf_long(AMF_STD_CALL * Release)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604944"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 334 · prototype

```
meta:enum amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * QueryInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604945"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 337 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * SetProperty)
```

Комментарий исходника

```
AMFPropertyStorage interface
```

<a id="sym-1604946"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 338 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * GetProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604947"></a>

## amf::AMFComponentExVtbl::amf_bool

Source/ThirdParty/AMD/Amf/components/Component.h, строка 339 · prototype

```
amf::AMFComponentExVtbl::amf_bool(AMF_STD_CALL * HasProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604948"></a>

## amf::AMFComponentExVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/Component.h, строка 340 · prototype

```
amf::AMFComponentExVtbl::amf_size(AMF_STD_CALL * GetPropertyCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604949"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 341 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604950"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 342 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * Clear)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604951"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 343 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * AddTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604952"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 344 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * CopyTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604953"></a>

## amf::AMFComponentExVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/Component.h, строка 350 · prototype

```
amf::AMFComponentExVtbl::amf_size(AMF_STD_CALL * GetPropertiesInfoCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604954"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 351 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyInfoAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604955"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 352 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604956"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 353 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * ValidateProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604957"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 357 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * Init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604958"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 358 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * ReInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604959"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 359 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * Terminate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604960"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 360 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * Drain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604961"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 361 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * Flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604962"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 363 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * SubmitInput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604963"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 364 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * QueryOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604964"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 366 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * SetOutputDataAllocatorCB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604965"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 368 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * GetCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604966"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 369 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * Optimize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604967"></a>

## amf::AMFComponentExVtbl::amf_int32

Source/ThirdParty/AMD/Amf/components/Component.h, строка 373 · prototype

```
amf::AMFComponentExVtbl::amf_int32(AMF_STD_CALL * GetInputCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604968"></a>

## amf::AMFComponentExVtbl::amf_int32

Source/ThirdParty/AMD/Amf/components/Component.h, строка 374 · prototype

```
amf::AMFComponentExVtbl::amf_int32(AMF_STD_CALL * GetOutputCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604969"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 376 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * GetInput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604970"></a>

## amf::AMFComponentExVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/Component.h, строка 377 · prototype

```
amf::AMFComponentExVtbl::AMF_RESULT(AMF_STD_CALL * GetOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604971"></a>

## amf::AMFIOCaps::GetWidthRange

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 61 · prototype

```
void AMF_STD_CALL amf::AMFIOCaps::GetWidthRange(amf_int32 * minWidth,amf_int32 * maxWidth) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604972"></a>

## amf::AMFIOCaps::GetHeightRange

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 62 · prototype

```
void AMF_STD_CALL amf::AMFIOCaps::GetHeightRange(amf_int32 * minHeight,amf_int32 * maxHeight) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604973"></a>

## amf::AMFIOCaps::GetVertAlign

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 65 · prototype

```
amf_int32 AMF_STD_CALL amf::AMFIOCaps::GetVertAlign() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604974"></a>

## amf::AMFIOCaps::GetNumOfFormats

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 68 · prototype

```
amf_int32 AMF_STD_CALL amf::AMFIOCaps::GetNumOfFormats() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604975"></a>

## amf::AMFIOCaps::GetFormatAt

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 69 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFIOCaps::GetFormatAt(amf_int32 index,AMF_SURFACE_FORMAT * format,amf_bool * native) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604976"></a>

## amf::AMFIOCaps::GetNumOfMemoryTypes

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 72 · prototype

```
amf_int32 AMF_STD_CALL amf::AMFIOCaps::GetNumOfMemoryTypes() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604977"></a>

## amf::AMFIOCaps::GetMemoryTypeAt

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 73 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFIOCaps::GetMemoryTypeAt(amf_int32 index,AMF_MEMORY_TYPE * memType,amf_bool * native) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604978"></a>

## amf::AMFIOCaps::IsInterlacedSupported

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 75 · prototype

```
amf_bool AMF_STD_CALL amf::AMFIOCaps::IsInterlacedSupported() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604979"></a>

## amf::AMFIOCapsVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 87 · prototype

```
amf::AMFIOCapsVtbl::amf_long(AMF_STD_CALL * Acquire)
```

Комментарий исходника

```
AMFInterface interface
```

<a id="sym-1604980"></a>

## amf::AMFIOCapsVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 88 · prototype

```
amf::AMFIOCapsVtbl::amf_long(AMF_STD_CALL * Release)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604981"></a>

## amf::AMFIOCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 89 · prototype

```
meta:enum amf::AMFIOCapsVtbl::AMF_RESULT(AMF_STD_CALL * QueryInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604982"></a>

## amf::AMFIOCapsVtbl::amf_int32

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 97 · prototype

```
amf::AMFIOCapsVtbl::amf_int32(AMF_STD_CALL * GetVertAlign)
```

Комментарий исходника

```
Get memory alignment in lines: Vertical aligmnent should be multiples of this number
```

<a id="sym-1604983"></a>

## amf::AMFIOCapsVtbl::amf_int32

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 100 · prototype

```
amf::AMFIOCapsVtbl::amf_int32(AMF_STD_CALL * GetNumOfFormats)
```

Комментарий исходника

```
Enumerate supported surface pixel formats
```

<a id="sym-1604984"></a>

## amf::AMFIOCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 101 · prototype

```
amf::AMFIOCapsVtbl::AMF_RESULT(AMF_STD_CALL * GetFormatAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604985"></a>

## amf::AMFIOCapsVtbl::amf_int32

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 104 · prototype

```
amf::AMFIOCapsVtbl::amf_int32(AMF_STD_CALL * GetNumOfMemoryTypes)
```

Комментарий исходника

```
Enumerate supported memory types
```

<a id="sym-1604986"></a>

## amf::AMFIOCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 105 · prototype

```
amf::AMFIOCapsVtbl::AMF_RESULT(AMF_STD_CALL * GetMemoryTypeAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604987"></a>

## amf::AMFIOCapsVtbl::amf_bool

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 107 · prototype

```
amf::AMFIOCapsVtbl::amf_bool(AMF_STD_CALL * IsInterlacedSupported)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604988"></a>

## amf::AMFCaps::GetAccelerationType

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 124 · prototype

```
AMF_ACCELERATION_TYPE AMF_STD_CALL amf::AMFCaps::GetAccelerationType() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604989"></a>

## amf::AMFCaps::GetInputCaps

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 125 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFCaps::GetInputCaps(AMFIOCaps ** input)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604990"></a>

## amf::AMFCaps::GetOutputCaps

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 126 · prototype

```
AMF_RESULT AMF_STD_CALL amf::AMFCaps::GetOutputCaps(AMFIOCaps ** output)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1604991"></a>

## amf::AMFCapsVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 138 · prototype

```
amf::AMFCapsVtbl::amf_long(AMF_STD_CALL * Acquire)
```

Комментарий исходника

```
AMFInterface interface
```

<a id="sym-1604992"></a>

## amf::AMFCapsVtbl::amf_long

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 139 · prototype

```
amf::AMFCapsVtbl::amf_long(AMF_STD_CALL * Release)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604993"></a>

## amf::AMFCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 140 · prototype

```
meta:enum amf::AMFCapsVtbl::AMF_RESULT(AMF_STD_CALL * QueryInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604994"></a>

## amf::AMFCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 143 · prototype

```
amf::AMFCapsVtbl::AMF_RESULT(AMF_STD_CALL * SetProperty)
```

Комментарий исходника

```
AMFPropertyStorage interface
```

<a id="sym-1604995"></a>

## amf::AMFCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 144 · prototype

```
amf::AMFCapsVtbl::AMF_RESULT(AMF_STD_CALL * GetProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604996"></a>

## amf::AMFCapsVtbl::amf_bool

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 145 · prototype

```
amf::AMFCapsVtbl::amf_bool(AMF_STD_CALL * HasProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604997"></a>

## amf::AMFCapsVtbl::amf_size

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 146 · prototype

```
amf::AMFCapsVtbl::amf_size(AMF_STD_CALL * GetPropertyCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604998"></a>

## amf::AMFCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 147 · prototype

```
amf::AMFCapsVtbl::AMF_RESULT(AMF_STD_CALL * GetPropertyAt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1604999"></a>

## amf::AMFCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 148 · prototype

```
amf::AMFCapsVtbl::AMF_RESULT(AMF_STD_CALL * Clear)
```

Реализация для этой записи пока не установлена.

<a id="sym-1605000"></a>

## amf::AMFCapsVtbl::AMF_RESULT

Source/ThirdParty/AMD/Amf/components/ComponentCaps.h, строка 149 · prototype

```
amf::AMFCapsVtbl::AMF_RESULT(AMF_STD_CALL * AddTo)
```

Реализация для этой записи пока не установлена.

