# Записи 1574001–1575000

[По модулям](README.md) · [Предыдущий том](symbols-1574.md) · [Следующий том](symbols-1576.md)

<a id="sym-1574001"></a>

## USlateFXSubsystem::GetSlatePostProcessor

Source/Runtime/SlateRHIRenderer/Public/FX/SlateFXSubsystem.h, строка 31 · prototype

```
UE_API USlatePostBufferProcessor * USlateFXSubsystem::GetSlatePostProcessor(ESlatePostRT InPostBufferBit)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573200)

Комментарий исходника

```
Get post processor for a particular post buffer index, if it exists
```

<a id="sym-1574002"></a>

## USlateFXSubsystem::OnInitProcessors

Source/Runtime/SlateRHIRenderer/Public/FX/SlateFXSubsystem.h, строка 35 · prototype

```
void USlateFXSubsystem::OnInitProcessors()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573202)

<a id="sym-1574003"></a>

## USlateFXSubsystem::OnCleanupProcessors

Source/Runtime/SlateRHIRenderer/Public/FX/SlateFXSubsystem.h, строка 36 · prototype

```
void USlateFXSubsystem::OnCleanupProcessors()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573203)

<a id="sym-1574004"></a>

## USlateFXSubsystem::CreatePostBufferProcessorProxy

Source/Runtime/SlateRHIRenderer/Public/FX/SlateFXSubsystem.h, строка 40 · prototype

```
TSharedPtr<FSlateRHIPostBufferProcessorProxy> USlateFXSubsystem::CreatePostBufferProcessorProxy(TSubclassOf<USlatePostBufferProcessor> PostProcessorClass)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573201)

<a id="sym-1574005"></a>

## FSlatePostBufferBlurProxy::PostProcess_Renderthread

Source/Runtime/SlateRHIRenderer/Public/FX/SlateRHIPostBufferBlur.h, строка 20 · prototype

```
UE_API void FSlatePostBufferBlurProxy::PostProcess_Renderthread(FRDGBuilder & GraphBuilder,const FScreenPassTexture & InputTexture,const FScreenPassTexture & OutputTexture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573204)

Комментарий исходника

```
~ Begin FSlateRHIPostBufferProcessorProxy Interface
```

<a id="sym-1574006"></a>

## FSlatePostBufferBlurProxy::OnUpdateValuesRenderThread

Source/Runtime/SlateRHIRenderer/Public/FX/SlateRHIPostBufferBlur.h, строка 21 · prototype

```
UE_API void FSlatePostBufferBlurProxy::OnUpdateValuesRenderThread()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573205)

<a id="sym-1574007"></a>

## FSlateRHIPostBufferProcessorProxy::~FSlateRHIPostBufferProcessorProxy

Source/Runtime/SlateRHIRenderer/Public/FX/SlateRHIPostBufferProcessor.h, строка 27 · prototype

```
FSlateRHIPostBufferProcessorProxy::~FSlateRHIPostBufferProcessorProxy()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574008"></a>

## FSlateRHIPostBufferProcessorProxy::PostProcess_Renderthread

Source/Runtime/SlateRHIRenderer/Public/FX/SlateRHIPostBufferProcessor.h, строка 30 · function

```
void FSlateRHIPostBufferProcessorProxy::PostProcess_Renderthread(FRDGBuilder & GraphBuilder,const FScreenPassTexture & InputTexture,const FScreenPassTexture & OutputTexture)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1574009"></a>

## FSlateRHIPostBufferProcessorProxy::OnUpdateValuesRenderThread

Source/Runtime/SlateRHIRenderer/Public/FX/SlateRHIPostBufferProcessor.h, строка 39 · function

```
void FSlateRHIPostBufferProcessorProxy::OnUpdateValuesRenderThread()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1574010"></a>

## FSlateRHIPostBufferProcessorProxy::SetOwningProcessorObject

Source/Runtime/SlateRHIRenderer/Public/FX/SlateRHIPostBufferProcessor.h, строка 46 · function

```
void FSlateRHIPostBufferProcessorProxy::SetOwningProcessorObject(USlatePostBufferProcessor * InParentObject)
```

Выполняет присваивание ParentObject из InParentObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в ParentObject значение InParentObject
```

<a id="sym-1574011"></a>

## USlateRHIPostBufferProcessor::~USlateRHIPostBufferProcessor

Source/Runtime/SlateRHIRenderer/Public/FX/SlateRHIPostBufferProcessor.h, строка 68 · prototype

```
USlateRHIPostBufferProcessor::~USlateRHIPostBufferProcessor()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574012"></a>

## USlateRHIPostBufferProcessor::GetRenderThreadProxy

Source/Runtime/SlateRHIRenderer/Public/FX/SlateRHIPostBufferProcessor.h, строка 73 · function

```
TSharedPtr<FSlateRHIPostBufferProcessorProxy> USlateRHIPostBufferProcessor::GetRenderThreadProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 73–76

```
75 Возвращает nullptr
```

<a id="sym-1574013"></a>

## ISlate3DRenderer::~ISlate3DRenderer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 15 · prototype

```
ISlate3DRenderer::~ISlate3DRenderer()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574014"></a>

## ISlate3DRenderer::FScopedAcquireDrawBuffer::FScopedAcquireDrawBuffer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 21 · function

```
ISlate3DRenderer::FScopedAcquireDrawBuffer::FScopedAcquireDrawBuffer(ISlate3DRenderer & InSlateRenderer,bool bInDeferRenderTargetUpdate=false)
```

AST · строки 21–26

```
22 Инициализирует — : SlateRenderer(InSlateRenderer) , DrawBuffer(InSlateRenderer.AcquireDrawBuffer()) , bDeferRenderTargetUpdate(bInDeferRenderTargetUpdate)
25 Пустое тело функции.
```

<a id="sym-1574015"></a>

## ISlate3DRenderer::FScopedAcquireDrawBuffer::~FScopedAcquireDrawBuffer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 27 · function

```
ISlate3DRenderer::FScopedAcquireDrawBuffer::~FScopedAcquireDrawBuffer()
```

AST · строки 27–33

```
29 Если (!bDeferRenderTargetUpdate)
31   Вызывает SlateRenderer.ReleaseDrawBuffer(DrawBuffer)
```

<a id="sym-1574016"></a>

## ISlate3DRenderer::FScopedAcquireDrawBuffer::FScopedAcquireDrawBuffer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 34 · prototype

```
ISlate3DRenderer::FScopedAcquireDrawBuffer::FScopedAcquireDrawBuffer(const FScopedAcquireDrawBuffer &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1574017"></a>

## ISlate3DRenderer::FScopedAcquireDrawBuffer::operator =

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 35 · prototype

```
FScopedAcquireDrawBuffer & ISlate3DRenderer::FScopedAcquireDrawBuffer::operator =(const FScopedAcquireDrawBuffer &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1574018"></a>

## ISlate3DRenderer::FScopedAcquireDrawBuffer::GetDrawBuffer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 37 · function

```
FSlateDrawBuffer & ISlate3DRenderer::FScopedAcquireDrawBuffer::GetDrawBuffer()
```

Границы Ctags · строки 37–40

```
39 Возвращает DrawBuffer
```

<a id="sym-1574019"></a>

## ISlate3DRenderer::SetUseGammaCorrection

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 49 · prototype

```
void ISlate3DRenderer::SetUseGammaCorrection(bool bUseGammaCorrection)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574020"></a>

## ISlate3DRenderer::SetApplyColorDeficiencyCorrection

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 50 · prototype

```
void ISlate3DRenderer::SetApplyColorDeficiencyCorrection(bool bApplyColorCorrection)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574021"></a>

## ISlate3DRenderer::GetDrawBuffer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 54 · function

```
FSlateDrawBuffer & ISlate3DRenderer::GetDrawBuffer()
```

Возвращает результат AcquireDrawBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–57

```
56 Возвращает AcquireDrawBuffer()
```

<a id="sym-1574022"></a>

## ISlate3DRenderer::AcquireDrawBuffer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 60 · prototype

```
FSlateDrawBuffer & ISlate3DRenderer::AcquireDrawBuffer()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574023"></a>

## ISlate3DRenderer::ReleaseDrawBuffer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 63 · prototype

```
void ISlate3DRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574024"></a>

## ISlate3DRenderer::DrawWindow_GameThread

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 71 · prototype

```
void ISlate3DRenderer::DrawWindow_GameThread(FSlateDrawBuffer & DrawBuffer)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574025"></a>

## ISlate3DRenderer::DrawWindowToTarget_RenderThread

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 80 · prototype

```
void ISlate3DRenderer::DrawWindowToTarget_RenderThread(FRDGBuilder & GraphBuilder,const struct FRenderThreadUpdateContext & Context)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574026"></a>

## ISlate3DRenderer::DrawWindowToTarget_RenderThread

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlate3DRenderer.h, строка 83 · function

```
void ISlate3DRenderer::DrawWindowToTarget_RenderThread(FRHICommandListImmediate & RHICmdList,const struct FRenderThreadUpdateContext & Context)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1574027"></a>

## ISlateRHIRendererModule::CreateSlateRHIRenderer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlateRHIRendererModule.h, строка 31 · prototype

```
TSharedRef<FSlateRenderer> ISlateRHIRendererModule::CreateSlateRHIRenderer()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574028"></a>

## ISlateRHIRendererModule::CreateSlate3DRenderer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlateRHIRendererModule.h, строка 33 · prototype

```
TSharedRef<ISlate3DRenderer,ESPMode::ThreadSafe> ISlateRHIRendererModule::CreateSlate3DRenderer(bool bUseGammaCorrection)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574029"></a>

## ISlateRHIRendererModule::CreateSlateFontAtlasFactory

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlateRHIRendererModule.h, строка 35 · prototype

```
TSharedRef<ISlateFontAtlasFactory> ISlateRHIRendererModule::CreateSlateFontAtlasFactory()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574030"></a>

## ISlateRHIRendererModule::CreateInstanceBuffer

Source/Runtime/SlateRHIRenderer/Public/Interfaces/ISlateRHIRendererModule.h, строка 37 · prototype

```
TSharedRef<ISlateUpdatableInstanceBuffer> ISlateRHIRendererModule::CreateInstanceBuffer(int32 InitialInstanceCount)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574031"></a>

## AddSlatePostProcessCopy

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 14 · prototype

```
void AddSlatePostProcessCopy(FRDGBuilder & GraphBuilder,FScreenPassTexture Input,FScreenPassTexture Output)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573402)

<a id="sym-1574032"></a>

## AddSlatePostProcessBlurPass

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 15 · prototype

```
void AddSlatePostProcessBlurPass(FRDGBuilder & GraphBuilder,const FSlatePostProcessSimpleBlurPassInputs & Inputs)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573403)

<a id="sym-1574033"></a>

## FSlateRHIRenderingPolicyInterface::FSlateRHIRenderingPolicyInterface

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 30 · function

```
FSlateRHIRenderingPolicyInterface::FSlateRHIRenderingPolicyInterface(const class FSlateRHIRenderingPolicy * InRenderingPolicy)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1574034"></a>

## FSlateRHIRenderingPolicyInterface::GetProcessSlatePostBuffers

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 32 · function

```
int32 FSlateRHIRenderingPolicyInterface::GetProcessSlatePostBuffers()
```

AST · строки 32–32

```
32 Возвращает 0
```

<a id="sym-1574035"></a>

## FSlateRHIRenderingPolicyInterface::IsValid

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 34 · function

```
bool FSlateRHIRenderingPolicyInterface::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-1574036"></a>

## FSlateRHIRenderingPolicyInterface::IsVertexColorInLinearSpace

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 35 · function

```
bool FSlateRHIRenderingPolicyInterface::IsVertexColorInLinearSpace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-1574037"></a>

## FSlateRHIRenderingPolicyInterface::GetApplyColorDeficiencyCorrection

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 36 · function

```
bool FSlateRHIRenderingPolicyInterface::GetApplyColorDeficiencyCorrection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1574038"></a>

## FSlateRHIRenderingPolicyInterface::BlurRectExternal

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 37 · function

```
void FSlateRHIRenderingPolicyInterface::BlurRectExternal(FRHICommandListImmediate & RHICmdList,FRHITexture * BlurSrc,FRHITexture * BlurDst,FIntRect SrcRect,FIntRect DstRect,float BlurStrength) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1574039"></a>

## ICustomSlateElementRHI::Draw_RHIRenderThread

Source/Runtime/SlateRHIRenderer/Public/Interfaces/SlateRHIRenderingPolicyInterface.h, строка 45 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void ICustomSlateElementRHI::Draw_RHIRenderThread(FRHICommandListImmediate & RHICmdList,const FTextureRHIRef & RenderTarget,const FSlateCustomDrawParams & Params,FSlateRHIRenderingPolicyInterface RenderingPolicyInterface)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1574040"></a>

## FSlatePostSettings::FSlatePostSettings

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 44 · prototype

```
UE_API FSlatePostSettings::FSlatePostSettings()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573652)

<a id="sym-1574041"></a>

## FSlatePostSettings::GetPathToSlatePostRT

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 72 · function

```
const FString & FSlatePostSettings::GetPathToSlatePostRT() const
```

Границы Ctags · строки 72–72

```
72 Возвращает PathToSlatePostRT
```

<a id="sym-1574042"></a>

## USlateRHIRendererSettings::Get

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 93 · function

```
const USlateRHIRendererSettings * USlateRHIRendererSettings::Get()
```

AST · строки 93–100

```
95 Если (!IsClassLoaded<USlateRHIRendererSettings>())
97   Возвращает nullptr
99 Возвращает GetDefault<USlateRHIRendererSettings>()
```

<a id="sym-1574043"></a>

## USlateRHIRendererSettings::GetMutable

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 102 · function

```
USlateRHIRendererSettings * USlateRHIRendererSettings::GetMutable()
```

AST · строки 102–109

```
104 Если (!IsClassLoaded<USlateRHIRendererSettings>())
106   Возвращает nullptr
108 Возвращает GetMutableDefault<USlateRHIRendererSettings>()
```

<a id="sym-1574044"></a>

## USlateRHIRendererSettings::USlateRHIRendererSettings

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 113 · prototype

```
UE_API USlateRHIRendererSettings::USlateRHIRendererSettings()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573653)

<a id="sym-1574045"></a>

## USlateRHIRendererSettings::~USlateRHIRendererSettings

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 114 · prototype

```
UE_API USlateRHIRendererSettings::~USlateRHIRendererSettings()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573654)

<a id="sym-1574046"></a>

## USlateRHIRendererSettings::BeginDestroy

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 117 · prototype

```
UE_API void USlateRHIRendererSettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573655)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1574047"></a>

## USlateRHIRendererSettings::GetMutableSlatePostSetting

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 124 · prototype

```
UE_API FSlatePostSettings & USlateRHIRendererSettings::GetMutableSlatePostSetting(ESlatePostRT InPostBufferBit)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573656)

Комментарий исходника

```
Get settings struct for a particular post buffer index
```

<a id="sym-1574048"></a>

## USlateRHIRendererSettings::GetSlatePostSetting

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 128 · prototype

```
UE_API const FSlatePostSettings & USlateRHIRendererSettings::GetSlatePostSetting(ESlatePostRT InPostBufferBit) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573657)

Комментарий исходника

```
Get settings struct for a particular post buffer index
```

<a id="sym-1574049"></a>

## USlateRHIRendererSettings::TryGetPostBufferRT

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 133 · prototype

```
UE_API UTextureRenderTarget2D * USlateRHIRendererSettings::TryGetPostBufferRT(ESlatePostRT InPostBufferBit) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573658)

Комментарий исходника

```
Try to get post RT asset, returns nullptr if not already loaded
```

<a id="sym-1574050"></a>

## USlateRHIRendererSettings::LoadGetPostBufferRT

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 136 · prototype

```
UE_API UTextureRenderTarget2D * USlateRHIRendererSettings::LoadGetPostBufferRT(ESlatePostRT InPostBufferBit)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573659)

Комментарий исходника

```
Get post RT asset, loading if not already loaded
```

<a id="sym-1574051"></a>

## USlateRHIRendererSettings::GetSlatePostSettings

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 139 · prototype

```
UE_API const TMap<ESlatePostRT,FSlatePostSettings> & USlateRHIRendererSettings::GetSlatePostSettings() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573660)

Комментарий исходника

```
Get slate post settings map, non mutable
```

<a id="sym-1574052"></a>

## USlateRHIRendererSettings::GetSlatePostBufferDownscaleFactor

Source/Runtime/SlateRHIRenderer/Public/SlateRHIRendererSettings.h, строка 142 · prototype

```
UE_API int32 USlateRHIRendererSettings::GetSlatePostBufferDownscaleFactor(ESlatePostRT InPostBufferBit) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573661)

Комментарий исходника

```
Get Slate post buffer downscale factor based on its Resolution (ESlatePostResolution, Full -> 1, Half -> 2)
```

<a id="sym-1574053"></a>

## CreateSocketSubsystem

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 17 · function

```
FName CreateSocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 17–33

```
19 Объявляет — FName SubsystemName("ANDROID");
21 Объявляет — FSocketSubsystemAndroid* SocketSubsystem = FSocketSubsystemAndroid::Create();
22 Объявляет — FString Error;
23 Если (SocketSubsystem->Init(Error))
25   Вызывает SocketSubsystemModule.RegisterSocketSubsystem(SubsystemName, SocketSubsystem)
26   Возвращает SubsystemName
28 Иначе
30   Вызывает FSocketSubsystemAndroid::Destroy()
31   Возвращает NAME_None
```

<a id="sym-1574054"></a>

## DestroySocketSubsystem

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 35 · function

```
void DestroySocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 35–39

```
37 Вызывает SocketSubsystemModule.UnregisterSocketSubsystem(FName("ANDROID"))
38 Вызывает FSocketSubsystemAndroid::Destroy()
```

<a id="sym-1574055"></a>

## FSocketSubsystemAndroid::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 44 · function

```
FSocketBSD * FSocketSubsystemAndroid::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

AST · строки 44–48

```
47 Возвращает new FSocketAndroid(Socket, SocketType, SocketDescription, SocketProtocol, this)
```

<a id="sym-1574056"></a>

## FSocketSubsystemAndroid::Create

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 54 · function

```
FSocketSubsystemAndroid * FSocketSubsystemAndroid::Create()
```

AST · строки 54–62

```
56 Если (SocketSingleton == NULL)
58   Записывает в SocketSingleton значение new FSocketSubsystemAndroid()
61 Возвращает SocketSingleton
```

<a id="sym-1574057"></a>

## FSocketSubsystemAndroid::Destroy

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 67 · function

```
void FSocketSubsystemAndroid::Destroy()
```

AST · строки 67–75

```
69 Если (SocketSingleton != NULL)
71   Вызывает SocketSingleton->Shutdown()
72   Операция — delete SocketSingleton
73   Записывает в SocketSingleton значение NULL
```

<a id="sym-1574058"></a>

## FSocketSubsystemAndroid::Init

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 84 · function

```
bool FSocketSubsystemAndroid::Init(FString & Error)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-1574059"></a>

## FSocketSubsystemAndroid::Shutdown

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 92 · function

```
void FSocketSubsystemAndroid::Shutdown(void)
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-1574060"></a>

## FSocketSubsystemAndroid::HasNetworkDevice

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 100 · function

```
bool FSocketSubsystemAndroid::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–103

```
102 Возвращает true
```

<a id="sym-1574061"></a>

## FSocketSubsystemAndroid::GetSocketAPIName

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 109 · function

```
const TCHAR * FSocketSubsystemAndroid::GetSocketAPIName() const
```

Возвращает результат TEXT с аргументами "BSD_Android". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает TEXT("BSD_Android")
```

<a id="sym-1574062"></a>

## FSocketSubsystemAndroid::CreateSocket

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 119 · function

```
FSocket * FSocketSubsystemAndroid::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

AST · строки 119–131

```
121 Объявляет — FSocketBSD* NewSocket = (FSocketBSD*)FSocketSubsystemBSD::CreateSocket(SocketType, SocketDescription, ProtocolType);
122 Если (NewSocket != nullptr)
124   Вызывает NewSocket->SetIPv6Only(false)
126 Иначе
128   Вызывает UE_LOGF(LogSockets, Warning, "Failed to create socket %ls [%ls]", *SocketType.ToString(), *SocketDescription)
130 Возвращает NewSocket
```

<a id="sym-1574063"></a>

## FSortedPriorityAddresses::FSortedPriorityAddresses

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 145 · function

```
FSortedPriorityAddresses::FSortedPriorityAddresses(FSocketSubsystemAndroid * SocketSub)
```

AST · строки 145–149

```
145 Инициализирует — : Priority(EAdapterPriorityValues::None)
148 Записывает в Address значение StaticCastSharedRef<FInternetAddrBSD>(SocketSub->CreateInternetAddr())
```

<a id="sym-1574064"></a>

## FSortedPriorityAddresses::operator <

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 154 · function

```
bool FSortedPriorityAddresses::operator <(const FSortedPriorityAddresses & Other) const
```

Результат определяет оператор < для левого операнда Priority и правого операнда Other.Priority.

AST · строки 154–157

```
156 Возвращает Priority < Other.Priority
```

<a id="sym-1574065"></a>

## FSortedPriorityAddresses::ToString

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 159 · function

```
FString FSortedPriorityAddresses::ToString() const
```

AST · строки 159–180

```
161 Объявляет — FString AdapterPriorityValue;
162 Выбор ветви — switch (Priority)
164   Ветка default
165   Ветка EAdapterPriorityValues::None
166     Записывает в AdapterPriorityValue значение TEXT("Invalid/None")
167     Выходит из ближайшего цикла или switch — break;
168   Ветка EAdapterPriorityValues::Wifi
169     Записывает в AdapterPriorityValue значение TEXT("Wifi")
170     Выходит из ближайшего цикла или switch — break;
171   Ветка EAdapterPriorityValues::Cell
172     Записывает в AdapterPriorityValue значение TEXT("Cell")
173     Выходит из ближайшего цикла или switch — break;
174   Ветка EAdapterPriorityValues::Alternative
175     Записывает в AdapterPriorityValue значение TEXT("Alternative")
176     Выходит из ближайшего цикла или switch — break;
179 Возвращает FString::Printf(TEXT("%s %s (%d)"), *Address->ToString(true), *AdapterPriorityValue, (int32)Priority)
```

<a id="sym-1574066"></a>

## FSocketSubsystemAndroid::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 183 · function

```
bool FSocketSubsystemAndroid::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

AST · строки 183–270

```
185 Объявляет — bool bSuccess = false;
187 Объявляет — TArray<FSortedPriorityAddresses> SortedAddresses;
193 Объявляет — int TempSocket = socket(PF_INET, SOCK_STREAM, 0);
194 Если (TempSocket)
196   Объявляет — ifreq IfReqs[8];
198   Объявляет — ifconf IfConfig;
199   Вызывает FMemory::Memzero(IfConfig)
200   Записывает в IfConfig.ifc_req значение IfReqs
201   Записывает в IfConfig.ifc_len значение sizeof(IfReqs)
203   Объявляет — int Result = ioctl(TempSocket, SIOCGIFCONF, &IfConfig);
204   Если (Result == 0)
207     Объявляет — sockaddr_storage TemporaryAddress;
210     Объявляет — const uint32 NumInterfaces = UE_ARRAY_COUNT(IfReqs);
211     Вызывает SortedAddresses.Reserve(NumInterfaces)
213     Цикл — for (int32 IdxReq = 0; IdxReq < NumInterfaces; ++IdxReq)
216       Вызывает FMemory::Memzero(&TemporaryAddress, sizeof(sockaddr_storage))
220       Вызывает FMemory::Memcpy((void*)&TemporaryAddress, (void*)(&IfReqs[IdxReq].ifr_addr), sizeof(sockaddr_in))
223       Если (ioctl(TempSocket, SIOCGIFFLAGS, &IfReqs[IdxReq]) == 0 && (IfReqs[IdxReq].ifr_flags & IFF_UP) && (IfReqs[IdxReq].ifr_flags & IFF_LOOPBACK) == 0 && TemporaryAddress.ss_family != AF_UNSPEC)
228         Объявляет — FSortedPriorityAddresses NewPriorityAddress(this);
229         Вызывает NewPriorityAddress.Address->SetIp(TemporaryAddress)
231         Если (strcmp(IfReqs[IdxReq].ifr_name, "wlan0") == 0)
233           Записывает в NewPriorityAddress.Priority значение EAdapterPriorityValues::Wifi
235         Иначе
235           Если (strcmp(IfReqs[IdxReq].ifr_name, "rmnet0") == 0)
237             Записывает в NewPriorityAddress.Priority значение EAdapterPriorityValues::Cell
239           Иначе
239             Если (TemporaryAddress.ss_family != AF_UNSPEC)
241               Записывает в NewPriorityAddress.Priority значение EAdapterPriorityValues::Alternative
244         Вызывает SortedAddresses.Add(NewPriorityAddress)
249     Вызывает SortedAddresses.Sort()
252     Перебор — for (const auto& SortedAddress : SortedAddresses)
254       Вызывает OutAddresses.Add(SortedAddress.Address)
255       Вызывает UE_LOGF(LogSockets, Log, "(%ls) Address %ls", GetSocketAPIName(), *SortedAddress.ToString())
257     Записывает в bSuccess значение true
259   Иначе
261     Объявляет — int ErrNo = errno;
262     Вызывает UE_LOGF(LogSockets, Warning, "ioctl( ,SIOGCIFCONF, ) failed, errno=%d (%ls)", ErrNo, ANSI_TO_TCHAR(strerror(ErrNo)))
263     Записывает в bSuccess значение false
266   Вызывает close(TempSocket)
269 Возвращает bSuccess
```

<a id="sym-1574067"></a>

## FSocketSubsystemAndroid::GetAddressInfoHintFlag

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.cpp, строка 275 · function

```
int32 FSocketSubsystemAndroid::GetAddressInfoHintFlag(EAddressInfoFlags InFlags) const
```

AST · строки 275–282

```
280 Объявляет — EAddressInfoFlags ModifiedInFlags = (InFlags & ~EAddressInfoFlags::AllResultsWithMapping);
281 Возвращает FSocketSubsystemBSD::GetAddressInfoHintFlag(ModifiedInFlags)
```

<a id="sym-1574068"></a>

## FSocketSubsystemAndroid::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 25 · prototype

```
class:FSocketBSD * FSocketSubsystemAndroid::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574055)

Комментарий исходника

```
Create a FSocketBSD sub class capable of acquiring WifiManager.MulticastLock if needed.
```

<a id="sym-1574069"></a>

## FSocketSubsystemAndroid::Create

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 35 · prototype

```
FSocketSubsystemAndroid * FSocketSubsystemAndroid::Create()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574056)

Комментарий исходника

```
Singleton interface for this subsystem 
@return the only instance of this subsystem
```

<a id="sym-1574070"></a>

## FSocketSubsystemAndroid::Destroy

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 40 · prototype

```
void FSocketSubsystemAndroid::Destroy()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574057)

Комментарий исходника

```
Performs Android specific socket clean up
```

<a id="sym-1574071"></a>

## FSocketSubsystemAndroid::FSocketSubsystemAndroid

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 44 · function

```
FSocketSubsystemAndroid::FSocketSubsystemAndroid()
```

AST · строки 44–47

```
45 Инициализирует — : bTriedToInit(false)
46 Пустое тело функции.
```

<a id="sym-1574072"></a>

## FSocketSubsystemAndroid::~FSocketSubsystemAndroid

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 49 · prototype

```
FSocketSubsystemAndroid::~FSocketSubsystemAndroid()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574073"></a>

## FSocketSubsystemAndroid::Init

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 58 · prototype

```
bool FSocketSubsystemAndroid::Init(FString & Error)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574058)

Комментарий исходника

```
Does Android platform initialization of the sockets library

@param Error a string that is filled with error information

@return TRUE if initialized ok, FALSE otherwise
```

<a id="sym-1574074"></a>

## FSocketSubsystemAndroid::Shutdown

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 63 · prototype

```
void FSocketSubsystemAndroid::Shutdown()
```

Комментарий исходника

```
Performs platform specific socket clean up
```

<a id="sym-1574075"></a>

## FSocketSubsystemAndroid::HasNetworkDevice

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 68 · prototype

```
bool FSocketSubsystemAndroid::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574060)

Комментарий исходника

```
@return Whether the device has a properly configured network device or not
```

<a id="sym-1574076"></a>

## FSocketSubsystemAndroid::GetSocketAPIName

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 74 · prototype

```
const TCHAR * FSocketSubsystemAndroid::GetSocketAPIName() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574061)

Комментарий исходника

```
Get the name of the socket subsystem
@return a string naming this subsystem
```

<a id="sym-1574077"></a>

## FSocketSubsystemAndroid::GetAddressInfoHintFlag

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 80 · prototype

```
int32 FSocketSubsystemAndroid::GetAddressInfoHintFlag(EAddressInfoFlags InFlags) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574067)

<a id="sym-1574078"></a>

## FSocketSubsystemAndroid::CreateSocket

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 82 · prototype

```
FSocket * FSocketSubsystemAndroid::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574062)

<a id="sym-1574079"></a>

## FSocketSubsystemAndroid::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 84 · prototype

```
bool FSocketSubsystemAndroid::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574066)

<a id="sym-1574080"></a>

## FSocketSubsystemAndroid::GetDefaultSocketProtocolFamily

Source/Runtime/Sockets/Private/Android/SocketSubsystemAndroid.h, строка 86 · function

```
FName FSocketSubsystemAndroid::GetDefaultSocketProtocolFamily() const
```

AST · строки 86–89

```
88 Возвращает FNetworkProtocolTypes::IPv4
```

<a id="sym-1574081"></a>

## FSocketAndroid::~FSocketAndroid

Source/Runtime/Sockets/Private/Android/SocketsAndroid.cpp, строка 5 · function

```
FSocketAndroid::~FSocketAndroid()
```

Передаёт управление ReleaseMulticastLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает ReleaseMulticastLock()
```

<a id="sym-1574082"></a>

## FSocketAndroid::SetBroadcast

Source/Runtime/Sockets/Private/Android/SocketsAndroid.cpp, строка 10 · function

```
bool FSocketAndroid::SetBroadcast(bool bAllowBroadcast)
```

AST · строки 10–18

```
12 Объявляет — bool bSucceeded = FSocketBSD::SetBroadcast(bAllowBroadcast);
13 Если (bSucceeded && bAllowBroadcast && !bIsMulticastLockAcquired)
15   Вызывает AcquireMulticastLock()
17 Возвращает bSucceeded
```

<a id="sym-1574083"></a>

## FSocketAndroid::JoinMulticastGroup

Source/Runtime/Sockets/Private/Android/SocketsAndroid.cpp, строка 20 · function

```
bool FSocketAndroid::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 20–33

```
22 Объявляет — bool bShouldReleaseLockOnFailure = !bIsMulticastLockAcquired;
23 Если (bShouldReleaseLockOnFailure)
25   Вызывает AcquireMulticastLock()
27 Объявляет — bool bSucceeded = FSocketBSD::JoinMulticastGroup(GroupAddress);
28 Если (!bSucceeded && bShouldReleaseLockOnFailure)
30   Вызывает ReleaseMulticastLock()
32 Возвращает bSucceeded
```

<a id="sym-1574084"></a>

## FSocketAndroid::JoinMulticastGroup

Source/Runtime/Sockets/Private/Android/SocketsAndroid.cpp, строка 35 · function

```
bool FSocketAndroid::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 35–48

```
37 Объявляет — bool bShouldReleaseLockOnFailure = !bIsMulticastLockAcquired;
38 Если (bShouldReleaseLockOnFailure)
40   Вызывает AcquireMulticastLock()
42 Объявляет — bool bSucceeded = FSocketBSD::JoinMulticastGroup(GroupAddress, InterfaceAddress);
43 Если (!bSucceeded && bShouldReleaseLockOnFailure)
45   Вызывает ReleaseMulticastLock()
47 Возвращает bSucceeded
```

<a id="sym-1574085"></a>

## FSocketAndroid::AcquireMulticastLock

Source/Runtime/Sockets/Private/Android/SocketsAndroid.cpp, строка 50 · function

```
void FSocketAndroid::AcquireMulticastLock()
```

AST с фрагментами · строки 50–69

```
52 Ветка препроцессора — #if USE_ANDROID_JNI
53   Объявляет — extern bool AndroidThunkCpp_AcquireWifiManagerMulticastLock();
54   Если (AndroidThunkCpp_AcquireWifiManagerMulticastLock())
56     Записывает в bIsMulticastLockAcquired значение true
57     Вызывает UE_LOGF(LogSockets, VeryVerbose, "WifiManager.MulticastLock succesfully aquired")
59   Фрагмент с неоднозначным синтаксисом — else
62 Объявляет — static bool bAlreadyLoggedFailure = false;
63 Если (!bAlreadyLoggedFailure)
65   Записывает в bAlreadyLoggedFailure значение true
66   Вызывает UE_LOGF(LogSockets, Warning, "Failed to acquire WifiManager.MulticastLock. Is multicast/broadcast support for Android enabled in AndroidRuntimeSettings?")
```

<a id="sym-1574086"></a>

## FSocketAndroid::ReleaseMulticastLock

Source/Runtime/Sockets/Private/Android/SocketsAndroid.cpp, строка 71 · function

```
void FSocketAndroid::ReleaseMulticastLock()
```

AST · строки 71–82

```
73 Ветка препроцессора — #if USE_ANDROID_JNI
74   Если (bIsMulticastLockAcquired)
76     Вызывает UE_LOGF(LogSockets, VeryVerbose, "Releasing WifiManager.MulticastLock")
77     Объявляет — extern void AndroidThunkCpp_ReleaseWifiManagerMulticastLock();
78     Вызывает AndroidThunkCpp_ReleaseWifiManagerMulticastLock()
79     Записывает в bIsMulticastLockAcquired значение false
```

<a id="sym-1574087"></a>

## FSocketAndroid::SetBroadcast

Source/Runtime/Sockets/Private/Android/SocketsAndroid.h, строка 17 · prototype

```
bool FSocketAndroid::SetBroadcast(bool bAllowBroadcast=true)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574082)

Комментарий исходника

```
FSocket overrides already overriden by FSocketBSD
Those will wrap the FSocketBSD implementation and acquire the multicast lock if needed
```

<a id="sym-1574088"></a>

## FSocketAndroid::JoinMulticastGroup

Source/Runtime/Sockets/Private/Android/SocketsAndroid.h, строка 18 · prototype

```
bool FSocketAndroid::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574083)

<a id="sym-1574089"></a>

## FSocketAndroid::JoinMulticastGroup

Source/Runtime/Sockets/Private/Android/SocketsAndroid.h, строка 19 · prototype

```
bool FSocketAndroid::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574084)

<a id="sym-1574090"></a>

## FSocketAndroid::AcquireMulticastLock

Source/Runtime/Sockets/Private/Android/SocketsAndroid.h, строка 22 · prototype

```
void FSocketAndroid::AcquireMulticastLock()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574085)

<a id="sym-1574091"></a>

## FSocketAndroid::ReleaseMulticastLock

Source/Runtime/Sockets/Private/Android/SocketsAndroid.h, строка 23 · prototype

```
void FSocketAndroid::ReleaseMulticastLock()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574086)

<a id="sym-1574092"></a>

## MapIPv4ToIPv6

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 12 · function

```
void MapIPv4ToIPv6(const uint32 & InAddress,in6_addr & OutStructure)
```

AST · строки 12–21

```
14 Вызывает FMemory::Memzero(OutStructure)
15 Записывает в OutStructure.s6_addr[10] значение 0xff
16 Записывает в OutStructure.s6_addr[11] значение 0xff
17 Записывает в OutStructure.s6_addr[12] значение (static_cast<uint32>(InAddress) & 0xFF)
18 Записывает в OutStructure.s6_addr[13] значение ((static_cast<uint32>(InAddress) >> 8) & 0xFF)
19 Записывает в OutStructure.s6_addr[14] значение ((static_cast<uint32>(InAddress) >> 16) & 0xFF)
20 Записывает в OutStructure.s6_addr[15] значение ((static_cast<uint32>(InAddress) >> 24) & 0xFF)
```

<a id="sym-1574093"></a>

## FInternetAddrBSD::FInternetAddrBSD

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 24 · function

```
FInternetAddrBSD::FInternetAddrBSD()
```

AST · строки 24–28

```
26 Записывает в SocketSubsystem значение nullptr
27 Вызывает Clear()
```

<a id="sym-1574094"></a>

## FInternetAddrBSD::FInternetAddrBSD

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 30 · function

```
FInternetAddrBSD::FInternetAddrBSD(FSocketSubsystemBSD * InSocketSubsystem,FName RequestedProtocol)
```

AST с фрагментами · строки 30–54

```
30 Инициализирует — : SocketSubsystem(InSocketSubsystem)
33 Вызывает Clear()
35 Если (RequestedProtocol.IsNone() && InSocketSubsystem)
37   Записывает в RequestedProtocol значение InSocketSubsystem->GetDefaultSocketProtocolFamily()
40 Если (RequestedProtocol == FNetworkProtocolTypes::IPv4)
42   Записывает в Addr.ss_family значение AF_INET
44 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
45   Объявляет — else if (RequestedProtocol == FNetworkProtocolTypes::IPv6)
47   Записывает в Addr.ss_family значение AF_INET6
50 Операция — else { Addr.ss_family = AF_UNSPEC; }
```

<a id="sym-1574095"></a>

## FInternetAddrBSD::CompareEndpoints

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 56 · function

```
bool FInternetAddrBSD::CompareEndpoints(const FInternetAddr & InAddr) const
```

AST · строки 56–103

```
58 Объявляет — const FInternetAddrBSD& OtherBSD = static_cast<const FInternetAddrBSD&>(InAddr);
59 Если (GetPort() != OtherBSD.GetPort())
61   Возвращает false
65 Если (Addr.ss_family == OtherBSD.Addr.ss_family)
67   Возвращает *this == InAddr
69 Иначе
69   Если (Addr.ss_family == AF_INET || OtherBSD.Addr.ss_family == AF_INET)
71     Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
73       Объявляет — const in6_addr* IPv6Addr = (Addr.ss_family == AF_INET6) ? &((sockaddr_in6*)&Addr)->sin6_addr : &((sockaddr_in6*)&(OtherBSD.Addr))->sin6_addr;
77       Объявляет — const in_addr* IPv4Addr = (Addr.ss_family == AF_INET) ? &((sockaddr_in*)&Addr)->sin_addr : &((sockaddr_in*)&(OtherBSD.Addr))->sin_addr;
81       Если ((IN6_IS_ADDR_MC_LINKLOCAL(IPv6Addr) && IN_MULTICAST(IPv4Addr->s_addr)) || (IN6_IS_ADDR_UNSPECIFIED(IPv6Addr) && IPv4Addr->s_addr == INADDR_ANY) || (IN6_IS_ADDR_LOOPBACK(IPv6Addr) && IPv4Addr->s_addr == INADDR_LOOPBACK))
85         Возвращает true
90       Если (!IN6_IS_ADDR_V4MAPPED(IPv6Addr))
92         Возвращает false
95       Объявляет — in6_addr ConvertedAddrData;
96       Вызывает MapIPv4ToIPv6(IPv4Addr->s_addr, ConvertedAddrData)
97       Возвращает memcmp(&(ConvertedAddrData), IPv6Addr, sizeof(in6_addr)) == 0
98       Ветка препроцессора — #else
99         Возвращает false
102 Возвращает false
```

<a id="sym-1574096"></a>

## FInternetAddrBSD::Clear

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 105 · function

```
void FInternetAddrBSD::Clear()
```

AST · строки 105–109

```
107 Вызывает FMemory::Memzero(&Addr, sizeof(Addr))
108 Записывает в Addr.ss_family значение AF_UNSPEC
```

<a id="sym-1574097"></a>

## FInternetAddrBSD::ResetScopeId

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 111 · function

```
void FInternetAddrBSD::ResetScopeId()
```

AST · строки 111–119

```
113 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
114   Если (Addr.ss_family == AF_INET6)
116     Записывает в ((sockaddr_in6*)&Addr)->sin6_scope_id значение 0
```

<a id="sym-1574098"></a>

## FInternetAddrBSD::GetScopeId

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 121 · function

```
uint32 FInternetAddrBSD::GetScopeId() const
```

AST · строки 121–130

```
123 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
124   Если (Addr.ss_family == AF_INET6)
126     Возвращает ntohl(((sockaddr_in6*)&Addr)->sin6_scope_id)
129 Возвращает 0
```

<a id="sym-1574099"></a>

## FInternetAddrBSD::SetScopeId

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 132 · function

```
void FInternetAddrBSD::SetScopeId(uint32 NewScopeId)
```

AST · строки 132–140

```
134 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
135   Если (Addr.ss_family == AF_INET6)
137     Записывает в ((sockaddr_in6*)&Addr)->sin6_scope_id значение htonl(NewScopeId)
```

<a id="sym-1574100"></a>

## FInternetAddrBSD::SetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 142 · function

```
void FInternetAddrBSD::SetIp(const sockaddr_storage & IpAddr)
```

AST · строки 142–161

```
146 Если (IpAddr.ss_family == AF_INET)
148   Объявляет — const sockaddr_in* SockAddr = (const sockaddr_in*)&IpAddr;
149   Вызывает SetIp(SockAddr->sin_addr)
152 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
153   Если (IpAddr.ss_family == AF_INET6)
155     Объявляет — const sockaddr_in6* SockAddr = (const sockaddr_in6*)&IpAddr;
156     Вызывает SetIp(SockAddr->sin6_addr)
158     Записывает в ((sockaddr_in6*)&Addr)->sin6_scope_id значение SockAddr->sin6_scope_id
```

<a id="sym-1574101"></a>

## FInternetAddrBSD::SetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 163 · function

```
void FInternetAddrBSD::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

AST · строки 163–202

```
165 Записывает в bIsValid значение false
166 Объявляет — FString AddressString(InAddr);
167 Объявляет — FString Port;
170 Объявляет — const int32 FirstColonIndex = AddressString.Find(":", ESearchCase::IgnoreCase, ESearchDir::FromStart);
171 Объявляет — const int32 LastColonIndex = AddressString.Find(":", ESearchCase::IgnoreCase, ESearchDir::FromEnd);
175 Если (AddressString.Contains("]:") || (FirstColonIndex == LastColonIndex && LastColonIndex != INDEX_NONE))
177   Записывает в Port значение AddressString.RightChop(LastColonIndex + 1)
178   Вызывает AddressString.LeftInline(LastColonIndex, EAllowShrinking::No)
182 Вызывает AddressString.RemoveFromStart("[")
183 Вызывает AddressString.RemoveFromEnd("]")
185 Если (SocketSubsystem != nullptr)
187   Объявляет — TSharedPtr<FInternetAddr> NewAddr = SocketSubsystem->GetAddressFromString(AddressString);
188   Если (NewAddr.IsValid())
190     Записывает в bIsValid значение true
191     Вызывает SetRawIp(NewAddr->GetRawIp())
192     Если (!Port.IsEmpty())
194       Вызывает SetPort(FCString::Atoi(*Port))
198 Иначе
200   Вызывает UE_LOGF(LogSockets, Verbose, "SocketSubsystem pointer is null, cannot resolve the stringed address")
```

<a id="sym-1574102"></a>

## FInternetAddrBSD::SetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 204 · function

```
void FInternetAddrBSD::SetIp(uint32 InAddr)
```

AST · строки 204–229

```
206 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
207   Если (GetProtocolType() == FNetworkProtocolTypes::IPv6)
209     Если (InAddr == 0)
211       Вызывает SetAnyIPv6Address()
213     Иначе
213       Если (InAddr == INADDR_BROADCAST)
215         Вызывает SetIPv6BroadcastAddress()
217       Иначе
219         Объявляет — in6_addr ConvertedAddrData;
220         Вызывает MapIPv4ToIPv6(htonl(InAddr), ConvertedAddrData)
221         Вызывает SetIp(ConvertedAddrData)
223     Завершает вызов без значения
227 Записывает в ((sockaddr_in*)&Addr)->sin_addr.s_addr значение htonl(InAddr)
228 Записывает в Addr.ss_family значение AF_INET
```

<a id="sym-1574103"></a>

## FInternetAddrBSD::Set

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 231 · function

```
void FInternetAddrBSD::Set(const sockaddr_storage & AddrData)
```

Выполняет присваивание Addr из AddrData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–234

```
233 Записывает в Addr значение AddrData
```

<a id="sym-1574104"></a>

## FInternetAddrBSD::Set

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 236 · function

```
void FInternetAddrBSD::Set(const sockaddr_storage & AddrData,SOCKLEN AddrLen)
```

AST · строки 236–240

```
238 Вызывает Clear()
239 Вызывает FMemory::Memcpy(&Addr, &AddrData, (size_t)AddrLen)
```

<a id="sym-1574105"></a>

## FInternetAddrBSD::GetRawIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 242 · function

```
TArray<uint8> FInternetAddrBSD::GetRawIp() const
```

AST с фрагментами · строки 242–266

```
244 Объявляет — TArray<uint8> RawAddressArray;
245 Если (Addr.ss_family == AF_INET)
247   Объявляет — const sockaddr_in* IPv4Addr = ((const sockaddr_in*)&Addr);
248   Объявляет — uint32 IntAddr = IPv4Addr->sin_addr.s_addr;
249   Вызывает RawAddressArray.Add((IntAddr >> 0) & 0xFF)
250   Вызывает RawAddressArray.Add((IntAddr >> 8) & 0xFF)
251   Вызывает RawAddressArray.Add((IntAddr >> 16) & 0xFF)
252   Вызывает RawAddressArray.Add((IntAddr >> 24) & 0xFF)
254 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
255   Объявляет — else if (Addr.ss_family == AF_INET6)
257   Объявляет — const sockaddr_in6* IPv6Addr = ((const sockaddr_in6*)&Addr);
258   Цикл — for (int i = 0; i < 16; ++i)
260     Вызывает RawAddressArray.Add(IPv6Addr->sin6_addr.s6_addr[i])
265 Возвращает RawAddressArray
```

<a id="sym-1574106"></a>

## FInternetAddrBSD::SetRawIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 268 · function

```
void FInternetAddrBSD::SetRawIp(const TArray<uint8> & RawAddr)
```

AST с фрагментами · строки 268–292

```
270 Если (RawAddr.Num() == 4)
272   Записывает в Addr.ss_family значение AF_INET
273   Объявляет — sockaddr_in* IPv4Addr = ((sockaddr_in*)&Addr);
274   Записывает в IPv4Addr->sin_addr.s_addr значение (RawAddr[0] << 0) | (RawAddr[1] << 8) | (RawAddr[2] << 16) | (RawAddr[3] << 24)
276 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
277   Объявляет — else if(RawAddr.Num() >= 16) // We are IPv6
279   Объявляет — sockaddr_in6* IPv6Addr = ((sockaddr_in6*)&Addr);
280   Цикл — for (int i = 0; i < 16; ++i)
282     Записывает в IPv6Addr->sin6_addr.s6_addr[i] значение RawAddr[i]
285   Записывает в Addr.ss_family значение AF_INET6
288 Операция — else { Clear(); }
```

<a id="sym-1574107"></a>

## FInternetAddrBSD::GetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 294 · function

```
void FInternetAddrBSD::GetIp(uint32 & OutAddr) const
```

AST · строки 294–315

```
296 Если (GetProtocolType() == FNetworkProtocolTypes::IPv6)
298   Записывает в OutAddr значение 0
300   Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
301     Объявляет — sockaddr_in6* IPv6Addr = ((sockaddr_in6*)&Addr);
302     Если (IN6_IS_ADDR_V4MAPPED(&IPv6Addr->sin6_addr))
304       Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
305         Записывает в OutAddr значение (IPv6Addr->sin6_addr.s6_addr[12] << 24) | (IPv6Addr->sin6_addr.s6_addr[13] << 16) | (IPv6Addr->sin6_addr.s6_addr[14] << 8) | (IPv6Addr->sin6_addr.s6_addr[15])
306         Ветка препроцессора — #else
307           Записывает в OutAddr значение (IPv6Addr->sin6_addr.s6_addr[15] << 24) | (IPv6Addr->sin6_addr.s6_addr[14] << 16) | (IPv6Addr->sin6_addr.s6_addr[13] << 8) | (IPv6Addr->sin6_addr.s6_addr[12])
311   Завершает вызов без значения
314 Записывает в OutAddr значение ntohl(((sockaddr_in*)&Addr)->sin_addr.s_addr)
```

<a id="sym-1574108"></a>

## FInternetAddrBSD::SetPort

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 317 · function

```
void FInternetAddrBSD::SetPort(int32 InPort)
```

AST · строки 317–328

```
319 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
320   Если (GetProtocolType() == FNetworkProtocolTypes::IPv6)
322     Записывает в ((sockaddr_in6*)&Addr)->sin6_port значение htons(IntCastChecked<uint16>(InPort))
323     Завершает вызов без значения
327 Записывает в ((sockaddr_in*)&Addr)->sin_port значение htons(IntCastChecked<uint16>(InPort))
```

<a id="sym-1574109"></a>

## FInternetAddrBSD::IsPortValid

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 331 · function

```
bool FInternetAddrBSD::IsPortValid(int32 InPort) const
```

AST · строки 331–334

```
333 Возвращает 0 <= InPort && InPort <= MAX_uint16
```

<a id="sym-1574110"></a>

## FInternetAddrBSD::GetPort

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 337 · function

```
int32 FInternetAddrBSD::GetPort() const
```

AST · строки 337–347

```
339 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
340   Если (GetProtocolType() == FNetworkProtocolTypes::IPv6)
342     Возвращает ntohs(((sockaddr_in6*)&Addr)->sin6_port)
346 Возвращает ntohs(((sockaddr_in*)&Addr)->sin_port)
```

<a id="sym-1574111"></a>

## FInternetAddrBSD::SetAnyAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 349 · function

```
void FInternetAddrBSD::SetAnyAddress()
```

AST · строки 349–366

```
351 Если (SocketSubsystem != nullptr)
353   Если (GetProtocolType() == FNetworkProtocolTypes::IPv6)
355     Вызывает SetAnyIPv6Address()
357   Иначе
359     Вызывает SetAnyIPv4Address()
362 Иначе
364   Вызывает UE_LOGF(LogSockets, Warning, "Could not determine the default protocol to use in SetAnyAddress!")
```

<a id="sym-1574112"></a>

## FInternetAddrBSD::SetAnyIPv4Address

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 368 · function

```
void FInternetAddrBSD::SetAnyIPv4Address()
```

AST · строки 368–373

```
370 Вызывает Clear()
371 Записывает в ((sockaddr_in*)&Addr)->sin_addr.s_addr значение htonl(INADDR_ANY)
372 Записывает в Addr.ss_family значение AF_INET
```

<a id="sym-1574113"></a>

## FInternetAddrBSD::SetAnyIPv6Address

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 375 · function

```
void FInternetAddrBSD::SetAnyIPv6Address()
```

AST · строки 375–381

```
377 Вызывает Clear()
378 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
379   Вызывает SetIp(in6addr_any)
```

<a id="sym-1574114"></a>

## FInternetAddrBSD::SetBroadcastAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 383 · function

```
void FInternetAddrBSD::SetBroadcastAddress()
```

AST · строки 383–400

```
385 Если (SocketSubsystem)
387   Если (GetProtocolType() == FNetworkProtocolTypes::IPv6)
389     Вызывает SetIPv6BroadcastAddress()
391   Иначе
393     Вызывает SetIPv4BroadcastAddress()
396 Иначе
398   Вызывает UE_LOGF(LogSockets, Warning, "Could not determine the default protocol to use in SetBroadcastAddress!")
```

<a id="sym-1574115"></a>

## FInternetAddrBSD::SetIPv4BroadcastAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 402 · function

```
void FInternetAddrBSD::SetIPv4BroadcastAddress()
```

AST · строки 402–407

```
404 Вызывает Clear()
405 Записывает в ((sockaddr_in*)&Addr)->sin_addr.s_addr значение htonl(INADDR_BROADCAST)
406 Записывает в Addr.ss_family значение AF_INET
```

<a id="sym-1574116"></a>

## FInternetAddrBSD::SetIPv6BroadcastAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 409 · function

```
void FInternetAddrBSD::SetIPv6BroadcastAddress()
```

AST · строки 409–423

```
411 Вызывает Clear()
412 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
414   Ветка препроцессора — #if !defined(in6addr_allnodesonlink) && !PLATFORM_MICROSOFT
416     Объявляет — static in6_addr in6addr_allnodesonlink = { { { 0xff, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01 } } };
421   Вызывает SetIp(in6addr_allnodesonlink)
```

<a id="sym-1574117"></a>

## FInternetAddrBSD::SetLoopbackAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 425 · function

```
void FInternetAddrBSD::SetLoopbackAddress()
```

AST · строки 425–442

```
427 Если (SocketSubsystem)
429   Если (GetProtocolType() == FNetworkProtocolTypes::IPv6)
431     Вызывает SetIPv6LoopbackAddress()
433   Иначе
435     Вызывает SetIPv4LoopbackAddress()
438 Иначе
440   Вызывает UE_LOGF(LogSockets, Warning, "Could not determine the default protocol to use in SetLoopbackAddress!")
```

<a id="sym-1574118"></a>

## FInternetAddrBSD::SetIPv4LoopbackAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 444 · function

```
void FInternetAddrBSD::SetIPv4LoopbackAddress()
```

AST · строки 444–449

```
446 Вызывает Clear()
447 Записывает в ((sockaddr_in*)&Addr)->sin_addr.s_addr значение htonl(INADDR_LOOPBACK)
448 Записывает в Addr.ss_family значение AF_INET
```

<a id="sym-1574119"></a>

## FInternetAddrBSD::SetIPv6LoopbackAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 451 · function

```
void FInternetAddrBSD::SetIPv6LoopbackAddress()
```

AST · строки 451–457

```
453 Вызывает Clear()
454 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
455   Вызывает SetIp(in6addr_loopback)
```

<a id="sym-1574120"></a>

## FInternetAddrBSD::ToString

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 459 · function

```
FString FInternetAddrBSD::ToString(bool bAppendPort) const
```

AST · строки 459–497

```
461 Возвращает AutoRTFM::Open([&] { FString ReturnVal; #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETNAMEINFO char IPStr[NI_MAXHOST]; if (getnameinfo((const sockaddr*)&Addr, GetStorageSize(), IPStr, NI_MAXHOST, nullptr, 0, NI_NUMERICHOST) == 0) { if (GetProtocolType() == FNetworkProtocolTypes::IPv6) { FString IPv6Str(ANSI_TO_TCHAR(IPStr)); // Remove the scope interface if it exists. const int32 InterfaceMarkerIndex = IPv6Str.Find("%", ESearchCase::CaseSensitive, ESearchDir::FromEnd); if (InterfaceMarkerIndex != INDEX_NONE) { IPv6Str.LeftInline(InterfaceMarkerIndex, EAllowShrinking::No); } // Using dynamic formatting strings are deprecated. ReturnVal = bAppendPort ? FString::Printf(TEXT("[%s]"), *IPv6Str) : FString::Printf(TEXT("%s"), *IPv6Str); } else { ReturnVal = IPStr; } if (bAppendPort) { ReturnVal += FString::Printf(TEXT(":%d"), GetPort()); } } #else UE_LOGF(LogSockets, Error, "Platform has no getnameinfo(), but did not override FInternetAddrBSD::ToString()"); #endif return ReturnVal; })
```

<a id="sym-1574121"></a>

## FInternetAddrBSD::ToString::__anonda098a7a0102

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 462 · function

```
FInternetAddrBSD::ToString::__anonda098a7a0102
```

Лямбда AST · строки 462–496

```
461 Захват лямбды — [&]
463 Объявляет — FString ReturnVal;
464 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETNAMEINFO
465   Объявляет — char IPStr[NI_MAXHOST];
466   Если (getnameinfo((const sockaddr*)&Addr, GetStorageSize(), IPStr, NI_MAXHOST, nullptr, 0, NI_NUMERICHOST) == 0)
468     Если (GetProtocolType() == FNetworkProtocolTypes::IPv6)
470       Объявляет — FString IPv6Str(ANSI_TO_TCHAR(IPStr));
472       Объявляет — const int32 InterfaceMarkerIndex = IPv6Str.Find("%", ESearchCase::CaseSensitive, ESearchDir::FromEnd);
473       Если (InterfaceMarkerIndex != INDEX_NONE)
475         Вызывает IPv6Str.LeftInline(InterfaceMarkerIndex, EAllowShrinking::No)
479       Записывает в ReturnVal значение bAppendPort ? FString::Printf(TEXT("[%s]"), *IPv6Str) : FString::Printf(TEXT("%s"), *IPv6Str)
482     Иначе
484       Записывает в ReturnVal значение IPStr
487     Если (bAppendPort)
489       Обновляет ReturnVal операцией += с FString::Printf(TEXT(":%d"), GetPort())
492   Ветка препроцессора — #else
493     Вызывает UE_LOGF(LogSockets, Error, "Platform has no getnameinfo(), but did not override FInternetAddrBSD::ToString()")
495 Возвращает ReturnVal
```

<a id="sym-1574122"></a>

## FInternetAddrBSD::operator ==

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 499 · function

```
bool FInternetAddrBSD::operator ==(const FInternetAddr & Other) const
```

AST · строки 499–533

```
501 Объявляет — const FInternetAddrBSD& OtherBSD = static_cast<const FInternetAddrBSD&>(Other);
502 Объявляет — FName CurrentFamily = GetProtocolType();
505 Если (OtherBSD.GetProtocolType() != CurrentFamily)
507   Возвращает false
511 Если (GetPort() != OtherBSD.GetPort())
513   Возвращает false
516 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
517   Если (CurrentFamily == FNetworkProtocolTypes::IPv6)
519     Объявляет — const sockaddr_in6* OtherBSDAddr = (sockaddr_in6*)&(OtherBSD.Addr);
520     Объявляет — const sockaddr_in6* ThisBSDAddr = ((sockaddr_in6*)&Addr);
521     Возвращает memcmp(&(ThisBSDAddr->sin6_addr), &(OtherBSDAddr->sin6_addr), sizeof(in6_addr)) == 0
525 Если (CurrentFamily == FNetworkProtocolTypes::IPv4)
527   Объявляет — const sockaddr_in* OtherBSDAddr = (sockaddr_in*)&(OtherBSD.Addr);
528   Объявляет — const sockaddr_in* ThisBSDAddr = ((sockaddr_in*)&Addr);
529   Возвращает ThisBSDAddr->sin_addr.s_addr == OtherBSDAddr->sin_addr.s_addr
532 Возвращает false
```

<a id="sym-1574123"></a>

## FInternetAddrBSD::IsValid

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 535 · function

```
bool FInternetAddrBSD::IsValid() const
```

AST · строки 535–556

```
537 Объявляет — FName CurrentFamily = GetProtocolType();
539 Если (CurrentFamily == FNetworkProtocolTypes::IPv4)
541   Возвращает ((sockaddr_in*)&Addr)->sin_addr.s_addr != 0
544 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
545   Если (CurrentFamily == FNetworkProtocolTypes::IPv6)
547     Объявляет — in6_addr EmptyAddr;
548     Вызывает FMemory::Memzero(EmptyAddr)
550     Объявляет — sockaddr_in6* ThisBSDAddr = ((sockaddr_in6*)&Addr);
551     Возвращает memcmp(&(ThisBSDAddr->sin6_addr), &EmptyAddr, sizeof(in6_addr)) != 0
555 Возвращает false
```

<a id="sym-1574124"></a>

## FInternetAddrBSD::Clone

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 558 · function

```
TSharedRef<FInternetAddr> FInternetAddrBSD::Clone() const
```

AST · строки 558–563

```
560 Объявляет — TSharedRef<FInternetAddrBSD> NewAddress = MakeShareable(new FInternetAddrBSD(SocketSubsystem, GetProtocolType()));
561 Записывает в NewAddress->Addr значение Addr
562 Возвращает NewAddress
```

<a id="sym-1574125"></a>

## FInternetAddrBSD::GetProtocolType

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 565 · function

```
FName FInternetAddrBSD::GetProtocolType() const
```

AST · строки 565–576

```
567 Выбор ветви — switch (Addr.ss_family)
569   Ветка AF_INET
570     Возвращает FNetworkProtocolTypes::IPv4
571   Ветка AF_INET6
572     Возвращает FNetworkProtocolTypes::IPv6
573   Ветка default
574     Возвращает NAME_None
```

<a id="sym-1574126"></a>

## FInternetAddrBSD::GetStorageSize

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 578 · function

```
SOCKLEN FInternetAddrBSD::GetStorageSize() const
```

AST · строки 578–590

```
580 Если (GetProtocolType() == FNetworkProtocolTypes::IPv4)
582   Возвращает sizeof(sockaddr_in)
585 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
586   Возвращает sizeof(sockaddr_in6)
587   Ветка препроцессора — #else
588     Возвращает sizeof(sockaddr_storage)
```

<a id="sym-1574127"></a>

## FInternetAddrBSD::GetTypeHash

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.cpp, строка 592 · function

```
uint32 FInternetAddrBSD::GetTypeHash() const
```

AST · строки 592–606

```
594 Объявляет — FName CurrentFamily = GetProtocolType();
596 Если (CurrentFamily == FNetworkProtocolTypes::IPv4)
598   Возвращает ntohl(((sockaddr_in*)&Addr)->sin_addr.s_addr) + (GetPort() * 23)
600 Иначе
600   Если (CurrentFamily == FNetworkProtocolTypes::IPv6)
602     Возвращает FCrc::Strihash_DEPRECATED(*ToString(true))
605 Возвращает 0
```

<a id="sym-1574128"></a>

## FInternetAddrBSD::Clear

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 28 · prototype

```
void FInternetAddrBSD::Clear()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574096)

<a id="sym-1574129"></a>

## FInternetAddrBSD::ResetScopeId

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 29 · prototype

```
void FInternetAddrBSD::ResetScopeId()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574097)

<a id="sym-1574130"></a>

## FInternetAddrBSD::SetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 50 · function

```
void FInternetAddrBSD::SetIp(const in6_addr & IPv6Addr)
```

AST · строки 50–54

```
52 Записывает в ((sockaddr_in6*)&Addr)->sin6_addr значение IPv6Addr
53 Записывает в Addr.ss_family значение AF_INET6
```

<a id="sym-1574131"></a>

## FInternetAddrBSD::FInternetAddrBSD

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 61 · prototype

```
FInternetAddrBSD::FInternetAddrBSD()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574093)

Комментарий исходника

```
Constructor. Sets address to default state
```

<a id="sym-1574132"></a>

## FInternetAddrBSD::FInternetAddrBSD

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 63 · prototype

```
FInternetAddrBSD::FInternetAddrBSD(FSocketSubsystemBSD * InSocketSubsystem,FName RequestedProtocol=NAME_None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574094)

<a id="sym-1574133"></a>

## FInternetAddrBSD::CompareEndpoints

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 73 · prototype

```
bool FInternetAddrBSD::CompareEndpoints(const FInternetAddr & InAddr) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574095)

Комментарий исходника

```
Compares FInternetAddrs together, comparing the logical net addresses (endpoints)
of the data stored, rather than doing a memory comparison like the equality operator does.

@Param InAddr The address to compare with.

@return true if the endpoint stored in this FInternetAddr is the same as the input.
```

<a id="sym-1574134"></a>

## FInternetAddrBSD::SetRawIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 80 · prototype

```
void FInternetAddrBSD::SetRawIp(const TArray<uint8> & RawAddr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574106)

Комментарий исходника

```
Sets the ip address from a raw network byte order array.

@param RawAddr the new address to use (must be converted to network byte order)
```

<a id="sym-1574135"></a>

## FInternetAddrBSD::GetRawIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 87 · prototype

```
TArray<uint8> FInternetAddrBSD::GetRawIp() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574105)

Комментарий исходника

```
Gets the ip address in a raw array stored in network byte order.

@return The raw address stored in an array
```

<a id="sym-1574136"></a>

## FInternetAddrBSD::SetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 95 · prototype

```
void FInternetAddrBSD::SetIp(uint32 InAddr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574102)

Комментарий исходника

```
Sets the ip address from a host byte order uint32.
Will attempt to determine platform compatibility for best way to store address

@param InAddr the new address to use (must convert to network byte order)
```

<a id="sym-1574137"></a>

## FInternetAddrBSD::SetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 107 · prototype

```
void FInternetAddrBSD::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574101)

Комментарий исходника

```
Sets the ip address from a string IPv6 or IPv4 address.
Ports may be included using the form Address:Port, or excluded and set manually.

IPv6 - [1111:2222:3333:4444:5555:6666:7777:8888]:PORT || [1111:2222:3333::]:PORT || [::ffff:IPv4]:PORT || any of these without the brackets and port
IPv4 - aaa.bbb.ccc.ddd:PORT || 127.0.0.1:PORT

@param InAddr the string containing the new ip address to use
@param bIsValid will be set to true if InAddr was a valid IPv6 or IPv4 address, false if not.
```

<a id="sym-1574138"></a>

## FInternetAddrBSD::SetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 114 · prototype

```
void FInternetAddrBSD::SetIp(const sockaddr_storage & IpAddr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574100)

Комментарий исходника

```
Sets the ip address using a generic sockaddr_storage

@param IpAddr the new ip address to use (assumes already in the correct byte order).
```

<a id="sym-1574139"></a>

## FInternetAddrBSD::Set

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 122 · prototype

```
void FInternetAddrBSD::Set(const sockaddr_storage & AddrData)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574103)

Комментарий исходника

```
Sets the address data via a sockaddr_storage
Can only really safely set with a sockaddr_storage

@param AddrData the new data to use
```

<a id="sym-1574140"></a>

## FInternetAddrBSD::Set

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 131 · prototype

```
void FInternetAddrBSD::Set(const sockaddr_storage & AddrData,SOCKLEN AddrSize)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574104)

Комментарий исходника

```
Sets the address data via a sockaddr_storage.
Uses memcpy to assign the data.

@param AddrData the new data to use
@param AddrSize size of the addr data being passed in.
```

<a id="sym-1574141"></a>

## FInternetAddrBSD::GetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 139 · function

```
void FInternetAddrBSD::GetIp(in6_addr & OutAddr) const
```

AST · строки 139–147

```
141 Если (GetProtocolType() != FNetworkProtocolTypes::IPv6)
143   Завершает вызов без значения
146 Записывает в OutAddr значение ((sockaddr_in6*)&Addr)->sin6_addr
```

<a id="sym-1574142"></a>

## FInternetAddrBSD::GetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 155 · function

```
void FInternetAddrBSD::GetIp(in_addr & OutAddr) const
```

AST · строки 155–163

```
157 Если (GetProtocolType() != FNetworkProtocolTypes::IPv4)
159   Завершает вызов без значения
162 Записывает в OutAddr значение ((sockaddr_in*)&Addr)->sin_addr
```

<a id="sym-1574143"></a>

## FInternetAddrBSD::GetIp

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 171 · prototype

```
void FInternetAddrBSD::GetIp(uint32 & OutAddr) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574107)

Комментарий исходника

```
Copies the network byte order ip address to a host byte order dword.
Does nothing if we are currently not storing an ipv4 addr in some capacity

@param OutAddr the out param receiving the ip address
```

<a id="sym-1574144"></a>

## FInternetAddrBSD::GetRawAddr

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 173 · function

```
sockaddr_storage * FInternetAddrBSD::GetRawAddr()
```

Применяет унарный оператор & к Addr и возвращает результат.

AST · строки 173–176

```
175 Возвращает &Addr
```

<a id="sym-1574145"></a>

## FInternetAddrBSD::SetPort

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 183 · prototype

```
void FInternetAddrBSD::SetPort(int32 InPort)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574108)

Комментарий исходника

```
Sets the port number from a host byte order int

@param InPort the new port to use (must convert to network byte order)
```

<a id="sym-1574146"></a>

## FInternetAddrBSD::IsPortValid

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 186 · prototype

```
bool FInternetAddrBSD::IsPortValid(int32 InPort) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574109)

Комментарий исходника

```
Report whether the port is in a valid range for SetPort.
```

<a id="sym-1574147"></a>

## FInternetAddrBSD::GetPort

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 189 · prototype

```
int32 FInternetAddrBSD::GetPort() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574110)

Комментарий исходника

```
Returns the port number from this address in host byte order
```

<a id="sym-1574148"></a>

## FInternetAddrBSD::SetAnyAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 198 · prototype

```
void FInternetAddrBSD::SetAnyAddress()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574111)

Комментарий исходника

```
Sets the address structure to be bindable to any IP address.
Uses the protocol the address structure was created with (or currently set to) to
determine the address protocol type used.

To skip assumptions, you can call the designated version explicitly below.
```

<a id="sym-1574149"></a>

## FInternetAddrBSD::SetAnyIPv4Address

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 201 · prototype

```
void FInternetAddrBSD::SetAnyIPv4Address()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574112)

Комментарий исходника

```
Explicit set to any IPv4 address
```

<a id="sym-1574150"></a>

## FInternetAddrBSD::SetAnyIPv6Address

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 204 · prototype

```
void FInternetAddrBSD::SetAnyIPv6Address()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574113)

Комментарий исходника

```
Explicit set to any IPv6 address
```

<a id="sym-1574151"></a>

## FInternetAddrBSD::SetBroadcastAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 213 · prototype

```
void FInternetAddrBSD::SetBroadcastAddress()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574114)

Комментарий исходника

```
Sets the address structure to be bound to the multicast ip address.
Uses the protocol the address structure was created with (or currently set to) to
determine the address protocol type used.

To skip assumptions, you can call the designated version explicitly below.
```

<a id="sym-1574152"></a>

## FInternetAddrBSD::SetIPv4BroadcastAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 216 · prototype

```
void FInternetAddrBSD::SetIPv4BroadcastAddress()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574115)

Комментарий исходника

```
Explicit set to multicast IPv4 address
```

<a id="sym-1574153"></a>

## FInternetAddrBSD::SetIPv6BroadcastAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 219 · prototype

```
void FInternetAddrBSD::SetIPv6BroadcastAddress()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574116)

Комментарий исходника

```
Explicit set to multicast IPv6 address
```

<a id="sym-1574154"></a>

## FInternetAddrBSD::SetLoopbackAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 228 · prototype

```
void FInternetAddrBSD::SetLoopbackAddress()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574117)

Комментарий исходника

```
Sets the address structure to be bound to the loopback ip address.
Uses the protocol the address structure was created with (or currently set to) to
determine the address protocol type used.

To skip assumptions, you can call the designated version explicitly below.
```

<a id="sym-1574155"></a>

## FInternetAddrBSD::SetIPv4LoopbackAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 231 · prototype

```
void FInternetAddrBSD::SetIPv4LoopbackAddress()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574118)

Комментарий исходника

```
Explicit set to loopback IPv4 address
```

<a id="sym-1574156"></a>

## FInternetAddrBSD::SetIPv6LoopbackAddress

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 234 · prototype

```
void FInternetAddrBSD::SetIPv6LoopbackAddress()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574119)

Комментарий исходника

```
Explicit set to loopback IPv6 address
```

<a id="sym-1574157"></a>

## FInternetAddrBSD::ToString

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 241 · prototype

```
FString FInternetAddrBSD::ToString(bool bAppendPort) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574120)

Комментарий исходника

```
Converts this internet ip address to string form. String will be enclosed in square braces.

@param bAppendPort whether to append the port information or not
```

<a id="sym-1574158"></a>

## FInternetAddrBSD::operator ==

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 248 · prototype

```
bool FInternetAddrBSD::operator ==(const FInternetAddr & Other) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574122)

Комментарий исходника

```
Compares two internet ip addresses for equality

@param Other the address to compare against
```

<a id="sym-1574159"></a>

## FInternetAddrBSD::IsValid

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 255 · prototype

```
bool FInternetAddrBSD::IsValid() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574123)

Комментарий исходника

```
Is this a well formed internet address, the only criteria being non-zero

@return true if a valid IP, false otherwise
```

<a id="sym-1574160"></a>

## FInternetAddrBSD::Clone

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 262 · prototype

```
TSharedRef<FInternetAddr> FInternetAddrBSD::Clone() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574124)

Комментарий исходника

```
Creates a new structure with the same data as this structure

@return The new structure
```

<a id="sym-1574161"></a>

## FInternetAddrBSD::GetProtocolType

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 269 · prototype

```
FName FInternetAddrBSD::GetProtocolType() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574125)

Комментарий исходника

```
Returns the protocol family of the address data currently stored in this struct

@return The type of the address. If it's not known or overridden, the address passes None.
```

<a id="sym-1574162"></a>

## FInternetAddrBSD::GetStorageSize

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 277 · prototype

```
SOCKLEN FInternetAddrBSD::GetStorageSize() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574126)

Комментарий исходника

```
Returns the size of the amount of data that is being used
to hold the address information. Useful for functions like bind/connect

@return size of addr
```

<a id="sym-1574163"></a>

## FInternetAddrBSD::SetScopeId

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 286 · prototype

```
void FInternetAddrBSD::SetScopeId(uint32 NewScopeId)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574099)

Комментарий исходника

```
Sets the scope interface id of the currently held address if this address
is an IPv6 address internally. If it is not, no data will be assigned.
The NewScopeId must be in host byte order.

@param NewScopeId the new scope interface id to set this address to
```

<a id="sym-1574164"></a>

## FInternetAddrBSD::GetScopeId

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 294 · prototype

```
uint32 FInternetAddrBSD::GetScopeId() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574098)

Комментарий исходника

```
Returns the IPv6 scope interface id of the currently held address
if the address is an IPv6 address.

@return the scope interface id
```

<a id="sym-1574165"></a>

## FInternetAddrBSD::GetTypeHash

Source/Runtime/Sockets/Private/BSDSockets/IPAddressBSD.h, строка 296 · prototype

```
uint32 FInternetAddrBSD::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574127)

<a id="sym-1574166"></a>

## FSocketSubsystemBSD::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 17 · function

```
FSocketBSD * FSocketSubsystemBSD::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

AST · строки 17–21

```
20 Возвращает new FSocketBSD(Socket, SocketType, SocketDescription, SocketProtocol, this)
```

<a id="sym-1574167"></a>

## FSocketSubsystemBSD::CreateSocket

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 23 · function

```
FSocket * FSocketSubsystemBSD::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

AST · строки 23–62

```
25 Объявляет — SOCKET Socket = INVALID_SOCKET;
26 Объявляет — FSocket* NewSocket = nullptr;
27 Объявляет — int PlatformSpecificTypeFlags = 0;
29 Объявляет — FName SocketProtocolType = ProtocolType;
34 Если (ProtocolType != FNetworkProtocolTypes::IPv4 && ProtocolType != FNetworkProtocolTypes::IPv6)
36   Записывает в SocketProtocolType значение GetDefaultSocketProtocolFamily()
38   Если (SocketProtocolType != FNetworkProtocolTypes::IPv4 && SocketProtocolType != FNetworkProtocolTypes::IPv6)
40     Вызывает UE_LOGF(LogSockets, Warning, "Provided socket protocol type is unsupported! Returning null socket")
41     Возвращает nullptr
45 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_CLOSE_ON_EXEC
46   Записывает в PlatformSpecificTypeFlags значение SOCK_CLOEXEC
49 Объявляет — bool bIsUDP = SocketType.GetComparisonIndex() == NAME_DGram;
50 Объявляет — int32 SocketTypeFlag = (bIsUDP) ? SOCK_DGRAM : SOCK_STREAM;
52 Записывает в Socket значение socket(GetProtocolFamilyValue(SocketProtocolType), SocketTypeFlag | PlatformSpecificTypeFlags, ((bIsUDP) ? IPPROTO_UDP : IPPROTO_TCP))
54 Записывает в NewSocket значение (Socket != INVALID_SOCKET) ? InternalBSDSocketFactory(Socket, ((bIsUDP) ? SOCKTYPE_Datagram : SOCKTYPE_Streaming), SocketDescription, SocketProtocolType) : nullptr
56 Если (!NewSocket)
58   Вызывает UE_LOGF(LogSockets, Warning, "Failed to create socket %ls [%ls]", *SocketType.ToString(), *SocketDescription)
61 Возвращает NewSocket
```

<a id="sym-1574168"></a>

## FSocketSubsystemBSD::DestroySocket

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 64 · function

```
void FSocketSubsystemBSD::DestroySocket(FSocket * Socket)
```

AST · строки 64–67

```
66 Операция — delete Socket
```

<a id="sym-1574169"></a>

## FSocketSubsystemBSD::GetAddressInfo

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 69 · function

```
FAddressInfoResult FSocketSubsystemBSD::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName,EAddressInfoFlags QueryFlags,const FName ProtocolTypeName,ESocketType SocketType)
```

AST с фрагментами · строки 69–192

```
72 Объявляет — FAddressInfoResult AddrQueryResult = FAddressInfoResult(HostName, ServiceName);
74 Если (HostName == nullptr && ServiceName == nullptr)
76   Вызывает UE_LOGF(LogSockets, Warning, "GetAddressInfo was passed with both a null host and service, returning empty result")
77   Возвращает AddrQueryResult
80 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETADDRINFO
81   Объявляет — addrinfo* AddrInfo = nullptr;
84   Объявляет — const bool bCanUseIPv6 = (CVarDisableIPv6.GetValueOnAnyThread() == 0 && PLATFORM_HAS_BSD_IPV6_SOCKETS);
87   Если (ServiceName != nullptr && FString(ServiceName).IsNumeric())
89     Обновляет QueryFlags операцией |= с EAddressInfoFlags::NoResolveService
92   Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETNAMEINFO
95     Объявляет — bool bTryGetFQDN = EnumHasAnyFlags(QueryFlags, EAddressInfoFlags::FQDomainName);
98   Объявляет — addrinfo HintAddrInfo;
99   Вызывает FMemory::Memzero(&HintAddrInfo, sizeof(HintAddrInfo))
100   Записывает в HintAddrInfo.ai_family значение GetProtocolFamilyValue(ProtocolTypeName)
101   Записывает в HintAddrInfo.ai_flags значение GetAddressInfoHintFlag(QueryFlags)
103   Если (SocketType != ESocketType::SOCKTYPE_Unknown)
105     Объявляет — bool bIsUDP = (SocketType == ESocketType::SOCKTYPE_Datagram);
106     Записывает в HintAddrInfo.ai_protocol значение bIsUDP ? IPPROTO_UDP : IPPROTO_TCP
107     Записывает в HintAddrInfo.ai_socktype значение bIsUDP ? SOCK_DGRAM : SOCK_STREAM
110   Объявляет — int32 ErrorCode = getaddrinfo(TCHAR_TO_UTF8(HostName), TCHAR_TO_UTF8(ServiceName), &HintAddrInfo, &AddrInfo);
111   Записывает в AddrQueryResult.ReturnCode значение TranslateGAIErrorCode(ErrorCode)
113   Вызывает UE_LOGF(LogSockets, Verbose, "Executed getaddrinfo with HostName: %ls ServiceName: %ls Return: %d", HostName ? HostName : TEXT("null"), ServiceName ? ServiceName : TEXT("null"), ErrorCode)
114   Если (AddrQueryResult.ReturnCode == SE_NO_ERROR)
116     Объявляет — addrinfo* AddrInfoHead = AddrInfo;
118     Если (AddrInfo != nullptr && AddrInfo->ai_canonname != nullptr)
120       Записывает в AddrQueryResult.CanonicalNameResult значение UTF8_TO_TCHAR(AddrInfo->ai_canonname)
121       Вызывает UE_LOGF(LogSockets, Verbose, "getaddrinfo ai_canonname returns: %ls", *AddrQueryResult.CanonicalNameResult)
123       Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETNAMEINFO
125         Объявляет — int32 DotPosition;
126         Если (AddrQueryResult.CanonicalNameResult.FindChar(TEXT('.'), DotPosition))
128           Записывает в bTryGetFQDN значение false
133     Цикл — for (; AddrInfo != nullptr; AddrInfo = AddrInfo->ai_next)
135       Если (AddrInfo->ai_family == AF_INET || (AddrInfo->ai_family == AF_INET6 && bCanUseIPv6))
137         Объявляет — sockaddr_storage* AddrData = reinterpret_cast<sockaddr_storage*>(AddrInfo->ai_addr);
138         Если (AddrData != nullptr)
140           Объявляет — TSharedRef<FInternetAddrBSD> NewAddress = MakeShareable(new FInternetAddrBSD(this));
141           Вызывает NewAddress->Set(*AddrData, AddrInfo->ai_addrlen)
143           Объявляет — FAddressInfoResultData NewAddressData(NewAddress, AddrInfo->ai_addrlen, GetProtocolFamilyTypeName(AddrInfo->ai_family), GetSocketType(AddrInfo->ai_protocol));
146           Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewAddressData.AddressProtocol = GetProtocolFamilyType(AddrInfo->ai_family);
148           Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (AddrQueryResult.Results.Add(NewAddressData) != INDEX_NONE)
152           Объявляет — sockaddr_in6* IPv6AddrData = reinterpret_cast<sockaddr_in6*>(AddrInfo->ai_addr);
153           Вызывает UE_LOGF(LogSockets, Verbose, "# Family: %ls Address: %ls And scope %d", ((AddrInfo->ai_family == AF_INET) ? TEXT("IPv4") : TEXT("IPv6")), *(NewAddress->ToString(true)), ((AddrInfo->ai_family == AF_INET) ? -1 : IPv6AddrData->sin6_scope_id))
155           Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETNAMEINFO
157             Если (bTryGetFQDN && (AddrData->ss_family == AF_INET || AddrData->ss_family == AF_INET6))
159               Объявляет — char HostBuffer[NI_MAXHOST];
160               Если (getnameinfo( reinterpret_cast<const sockaddr*>(AddrData), AddrInfo->ai_addrlen, HostBuffer, sizeof(HostBuffer), nullptr, 0, NI_NAMEREQD) == 0)
167                 Объявляет — int32 DotPosition;
168                 Если (FAnsiStringView(HostBuffer).FindChar(TEXT('.'), DotPosition))
170                   Записывает в AddrQueryResult.CanonicalNameResult значение StringCast<TCHAR>(HostBuffer)
171                   Записывает в bTryGetFQDN значение false
173                   Вызывает UE_LOGF(LogSockets, Verbose, "Using getnameinfo hostname '%ls'", *AddrQueryResult.CanonicalNameResult)
182     Вызывает freeaddrinfo(AddrInfoHead)
184   Иначе
186     Вызывает UE_LOGF(LogSockets, Warning, "GetAddressInfo failed to resolve host with error %ls [%d]", GetSocketError(AddrQueryResult.ReturnCode), ErrorCode)
188   Ветка препроцессора — #else
189     Вызывает UE_LOGF(LogSockets, Error, "Platform has no getaddrinfo(), but did not override FSocketSubsystem::GetAddressInfo()")
191 Возвращает AddrQueryResult
```

<a id="sym-1574170"></a>

## FSocketSubsystemBSD::GetAddressFromString

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 194 · function

```
TSharedPtr<FInternetAddr> FSocketSubsystemBSD::GetAddressFromString(const FString & InAddress)
```

AST с фрагментами · строки 194–228

```
196 Объявляет — sockaddr_storage NetworkBuffer;
197 Вызывает FMemory::Memzero(NetworkBuffer)
199 Объявляет — void* UniversalNetBufferPtr = nullptr;
200 Объявляет — int32 AddrFamily = AF_INET;
202 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
203   Объявляет — int32 ColonIndex;
204   Если (InAddress.FindChar(TEXT(':'), ColonIndex))
206     Записывает в AddrFamily значение AF_INET6
207     Записывает в UniversalNetBufferPtr значение &(((sockaddr_in6*)&NetworkBuffer)->sin6_addr)
209   Фрагмент с неоднозначным синтаксисом — else
212 Записывает в UniversalNetBufferPtr значение &(((sockaddr_in*)&NetworkBuffer)->sin_addr)
216 Записывает в NetworkBuffer.ss_family значение IntCastChecked<decltype(NetworkBuffer.ss_family)>(AddrFamily)
218 Если (inet_pton(AddrFamily, TCHAR_TO_ANSI(*InAddress), UniversalNetBufferPtr))
220   Объявляет — TSharedRef<FInternetAddrBSD> ReturnAddress = StaticCastSharedRef<FInternetAddrBSD>(CreateInternetAddr());
221   Вызывает ReturnAddress->Set(NetworkBuffer)
222   Возвращает ReturnAddress
225 Объявляет — ESocketErrors LastError = GetLastErrorCode();
226 Вызывает UE_LOGF(LogSockets, Warning, "Could not serialize %ls, got error code %ls [%d]", *InAddress, GetSocketError(LastError), LastError)
227 Возвращает nullptr
```

<a id="sym-1574171"></a>

## FSocketSubsystemBSD::GetMultihomeAddress

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 230 · function

```
bool FSocketSubsystemBSD::GetMultihomeAddress(TSharedRef<FInternetAddr> & Addr)
```

AST · строки 230–260

```
234 Если (ISocketSubsystem::GetMultihomeAddress(Addr))
237   Если (Addr->GetProtocolType() == FNetworkProtocolTypes::IPv6)
239     Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
240     Если (GetLocalAdapterAddresses(AdapterAddresses))
242       Объявляет — uint32 ScopeId = 0;
243       Перебор — for (const TSharedPtr<FInternetAddr>& AdapterAddress : AdapterAddresses)
246         Если (Addr->CompareEndpoints(*AdapterAddress))
248           Записывает в ScopeId значение StaticCastSharedPtr<FInternetAddrBSD>(AdapterAddress)->GetScopeId()
249           Выходит из ближайшего цикла или switch — break;
253       Вызывает StaticCastSharedRef<FInternetAddrBSD>(Addr)->SetScopeId(ScopeId)
256   Возвращает true
259 Возвращает false
```

<a id="sym-1574172"></a>

## FSocketSubsystemBSD::GetHostName

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 262 · function

```
bool FSocketSubsystemBSD::GetHostName(FString & HostName)
```

AST · строки 262–276

```
264 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETHOSTNAME
265   Объявляет — ANSICHAR Buffer[256];
266   Объявляет — bool bRead = gethostname(Buffer,256) == 0;
267   Если (bRead == true)
269     Записывает в HostName значение UTF8_TO_TCHAR(Buffer)
271   Возвращает bRead
272   Ветка препроцессора — #else
273     Вызывает UE_LOGF(LogSockets, Error, "Platform has no gethostname(), but did not override FSocketSubsystem::GetHostName()")
274     Возвращает false
```

<a id="sym-1574173"></a>

## FSocketSubsystemBSD::GetSocketAPIName

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 278 · function

```
const TCHAR * FSocketSubsystemBSD::GetSocketAPIName() const
```

Возвращает результат TEXT с аргументами "BSD IPv4/6". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает TEXT("BSD IPv4/6")
```

<a id="sym-1574174"></a>

## FSocketSubsystemBSD::CreateInternetAddr

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 283 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemBSD::CreateInternetAddr()
```

AST · строки 283–286

```
285 Возвращает MakeShareable(new FInternetAddrBSD(this))
```

<a id="sym-1574175"></a>

## FSocketSubsystemBSD::CreateInternetAddr

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 288 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemBSD::CreateInternetAddr(const FName ProtocolType)
```

AST · строки 288–291

```
290 Возвращает MakeShareable(new FInternetAddrBSD(this, ProtocolType))
```

<a id="sym-1574176"></a>

## FSocketSubsystemBSD::IsSocketWaitSupported

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 293 · function

```
bool FSocketSubsystemBSD::IsSocketWaitSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 293–296

```
295 Возвращает true
```

<a id="sym-1574177"></a>

## FSocketSubsystemBSD::GetLastErrorCode

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 298 · function

```
ESocketErrors FSocketSubsystemBSD::GetLastErrorCode()
```

Возвращает результат TranslateErrorCode с аргументами errno. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает TranslateErrorCode(errno)
```

<a id="sym-1574178"></a>

## FSocketSubsystemBSD::TranslateErrorCode

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 303 · function

```
ESocketErrors FSocketSubsystemBSD::TranslateErrorCode(int32 Code)
```

AST · строки 303–383

```
307 Ветка препроцессора — #if !PLATFORM_HAS_BSD_SOCKET_FEATURE_WINSOCKETS
310   Если (Code == SOCKET_ERROR)
312     Возвращает GetLastErrorCode()
315   Выбор ветви — switch (Code)
317     Ветка 0
317       Возвращает SE_NO_ERROR
318     Ветка EINTR
318       Возвращает SE_EINTR
319     Ветка EBADF
319       Возвращает SE_EBADF
320     Ветка EACCES
320       Возвращает SE_EACCES
321     Ветка EFAULT
321       Возвращает SE_EFAULT
322     Ветка EINVAL
322       Возвращает SE_EINVAL
323     Ветка EMFILE
323       Возвращает SE_EMFILE
324     Ветка EWOULDBLOCK
324       Возвращает SE_EWOULDBLOCK
325     Ветка EINPROGRESS
325       Возвращает SE_EINPROGRESS
326     Ветка EALREADY
326       Возвращает SE_EALREADY
327     Ветка ENOTSOCK
327       Возвращает SE_ENOTSOCK
328     Ветка EDESTADDRREQ
328       Возвращает SE_EDESTADDRREQ
329     Ветка EMSGSIZE
329       Возвращает SE_EMSGSIZE
330     Ветка EPROTOTYPE
330       Возвращает SE_EPROTOTYPE
331     Ветка ENOPROTOOPT
331       Возвращает SE_ENOPROTOOPT
332     Ветка EPROTONOSUPPORT
332       Возвращает SE_EPROTONOSUPPORT
333     Ветка ESOCKTNOSUPPORT
333       Возвращает SE_ESOCKTNOSUPPORT
334     Ветка EOPNOTSUPP
334       Возвращает SE_EOPNOTSUPP
335     Ветка EPFNOSUPPORT
335       Возвращает SE_EPFNOSUPPORT
336     Ветка EAFNOSUPPORT
336       Возвращает SE_EAFNOSUPPORT
337     Ветка EADDRINUSE
337       Возвращает SE_EADDRINUSE
338     Ветка EADDRNOTAVAIL
338       Возвращает SE_EADDRNOTAVAIL
339     Ветка ENETDOWN
339       Возвращает SE_ENETDOWN
340     Ветка ENETUNREACH
340       Возвращает SE_ENETUNREACH
341     Ветка ENETRESET
341       Возвращает SE_ENETRESET
342     Ветка ECONNABORTED
342       Возвращает SE_ECONNABORTED
343     Ветка ECONNRESET
343       Возвращает SE_ECONNRESET
344     Ветка ENOBUFS
344       Возвращает SE_ENOBUFS
345     Ветка EISCONN
345       Возвращает SE_EISCONN
346     Ветка ENOTCONN
346       Возвращает SE_ENOTCONN
347     Ветка ESHUTDOWN
347       Возвращает SE_ESHUTDOWN
348     Ветка ETOOMANYREFS
348       Возвращает SE_ETOOMANYREFS
349     Ветка ETIMEDOUT
349       Возвращает SE_ETIMEDOUT
350     Ветка ECONNREFUSED
350       Возвращает SE_ECONNREFUSED
351     Ветка ELOOP
351       Возвращает SE_ELOOP
352     Ветка ENAMETOOLONG
352       Возвращает SE_ENAMETOOLONG
353     Ветка EHOSTDOWN
353       Возвращает SE_EHOSTDOWN
354     Ветка EHOSTUNREACH
354       Возвращает SE_EHOSTUNREACH
355     Ветка ENOTEMPTY
355       Возвращает SE_ENOTEMPTY
356     Ветка EUSERS
356       Возвращает SE_EUSERS
357     Ветка EDQUOT
357       Возвращает SE_EDQUOT
358     Ветка ESTALE
358       Возвращает SE_ESTALE
359     Ветка EREMOTE
359       Возвращает SE_EREMOTE
360     Ветка ENODEV
360       Возвращает SE_NODEV
361     Ветка препроцессора — #if !PLATFORM_HAS_NO_EPROCLIM
362       Ветка EPROCLIM
362         Возвращает SE_EPROCLIM
364     Ветка EPIPE
364       Возвращает SE_ECONNRESET
367   Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETHOSTNAME
368     Выбор ветви — switch (Code)
373       Ветка HOST_NOT_FOUND
373         Возвращает SE_HOST_NOT_FOUND
374       Ветка TRY_AGAIN
374         Возвращает SE_TRY_AGAIN
375       Ветка NO_RECOVERY
375         Возвращает SE_NO_RECOVERY
381 Вызывает UE_LOGF(LogSockets, Warning, "Unhandled socket error! Error Code: %d. Returning SE_EINVAL!", Code)
382 Возвращает SE_EINVAL
```

<a id="sym-1574179"></a>

## FSocketSubsystemBSD::TranslateGAIErrorCode

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 385 · function

```
ESocketErrors FSocketSubsystemBSD::TranslateGAIErrorCode(int32 Code) const
```

AST · строки 385–415

```
387 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETADDRINFO
388   Выбор ветви — switch (Code)
391     Ветка EAI_AGAIN
391       Возвращает SE_TRY_AGAIN
392     Ветка EAI_BADFLAGS
392       Возвращает SE_EINVAL
393     Ветка EAI_FAIL
393       Возвращает SE_NO_RECOVERY
394     Ветка EAI_FAMILY
394       Возвращает SE_EAFNOSUPPORT
395     Ветка EAI_MEMORY
395       Возвращает SE_ENOBUFS
396     Ветка EAI_NONAME
396       Возвращает SE_HOST_NOT_FOUND
397     Ветка EAI_SERVICE
397       Возвращает SE_EPFNOSUPPORT
398     Ветка EAI_SOCKTYPE
398       Возвращает SE_ESOCKTNOSUPPORT
399     Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_WINSOCKETS
400       Ветка WSANO_DATA
400         Возвращает SE_NO_DATA
401       Ветка WSANOTINITIALISED
401         Возвращает SE_NOTINITIALISED
402       Ветка препроцессора — #else
403         Ветка EAI_NODATA
403           Возвращает SE_NO_DATA
404         Ветка EAI_ADDRFAMILY
404           Возвращает SE_ADDRFAMILY
405         Ветка EAI_SYSTEM
405           Возвращает SE_SYSTEM
407     Ветка 0
407       Выходит из ближайшего цикла или switch — break;
408     Ветка default
409       Вызывает UE_LOGF(LogSockets, Warning, "Unhandled getaddrinfo() socket error! Code: %d", Code)
410       Возвращает SE_EINVAL
414 Возвращает SE_NO_ERROR
```

<a id="sym-1574180"></a>

## FSocketSubsystemBSD::GetProtocolFamilyValue

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 417 · function

```
int32 FSocketSubsystemBSD::GetProtocolFamilyValue(const FName & InProtocol) const
```

AST · строки 417–429

```
419 Если (InProtocol == FNetworkProtocolTypes::IPv4)
421   Возвращает AF_INET
423 Иначе
423   Если (InProtocol == FNetworkProtocolTypes::IPv6)
425     Возвращает AF_INET6
428 Возвращает AF_UNSPEC
```

<a id="sym-1574181"></a>

## FSocketSubsystemBSD::GetProtocolFamilyTypeName

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 431 · function

```
const FName FSocketSubsystemBSD::GetProtocolFamilyTypeName(int32 InProtocol) const
```

AST · строки 431–440

```
433 Выбор ветви — switch (InProtocol)
435   Ветка default
436   Ветка AF_UNSPEC
436     Возвращает NAME_None
437   Ветка AF_INET
437     Возвращает FNetworkProtocolTypes::IPv4
438   Ветка AF_INET6
438     Возвращает FNetworkProtocolTypes::IPv6
```

<a id="sym-1574182"></a>

## FSocketSubsystemBSD::GetProtocolFamilyValue

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 443 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 FSocketSubsystemBSD::GetProtocolFamilyValue(ESocketProtocolFamily InProtocol) const
```

AST · строки 443–452

```
445 Выбор ветви — switch (InProtocol)
447   Ветка default
448   Ветка ESocketProtocolFamily::None
448     Возвращает AF_UNSPEC
449   Ветка ESocketProtocolFamily::IPv4
449     Возвращает AF_INET
450   Ветка ESocketProtocolFamily::IPv6
450     Возвращает AF_INET6
```

<a id="sym-1574183"></a>

## FSocketSubsystemBSD::GetProtocolFamilyType

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 454 · function

```
ESocketProtocolFamily FSocketSubsystemBSD::GetProtocolFamilyType(int32 InProtocol) const
```

AST · строки 454–463

```
456 Выбор ветви — switch (InProtocol)
458   Ветка default
459   Ветка AF_UNSPEC
459     Возвращает ESocketProtocolFamily::None
460   Ветка AF_INET
460     Возвращает ESocketProtocolFamily::IPv4
461   Ветка AF_INET6
461     Возвращает ESocketProtocolFamily::IPv6
```

<a id="sym-1574184"></a>

## FSocketSubsystemBSD::GetSocketType

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 466 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ESocketType FSocketSubsystemBSD::GetSocketType(int32 InSocketType) const
```

AST · строки 466–476

```
468 Выбор ветви — switch (InSocketType)
470   Ветка SOCK_STREAM
471   Ветка IPPROTO_TCP
471     Возвращает ESocketType::SOCKTYPE_Streaming
472   Ветка SOCK_DGRAM
473   Ветка IPPROTO_UDP
473     Возвращает ESocketType::SOCKTYPE_Datagram
474   Ветка default
474     Возвращает SOCKTYPE_Unknown
```

<a id="sym-1574185"></a>

## FSocketSubsystemBSD::GetAddressInfoHintFlag

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 478 · function

```
int32 FSocketSubsystemBSD::GetAddressInfoHintFlag(EAddressInfoFlags InFlags) const
```

AST · строки 478–535

```
480 Объявляет — int32 ReturnFlagsCode = 0;
482 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_GETADDRINFO
483   Если (InFlags == EAddressInfoFlags::Default)
485     Возвращает ReturnFlagsCode
488   Если (EnumHasAnyFlags(InFlags, EAddressInfoFlags::NoResolveHost))
490     Обновляет ReturnFlagsCode операцией |= с AI_NUMERICHOST
493   Если (EnumHasAnyFlags(InFlags, EAddressInfoFlags::NoResolveService))
495     Обновляет ReturnFlagsCode операцией |= с AI_NUMERICSERV
498   Если (EnumHasAnyFlags(InFlags, EAddressInfoFlags::OnlyUsableAddresses))
500     Обновляет ReturnFlagsCode операцией |= с AI_ADDRCONFIG
503   Если (EnumHasAnyFlags(InFlags, EAddressInfoFlags::BindableAddress))
505     Обновляет ReturnFlagsCode операцией |= с AI_PASSIVE
509   Если (EnumHasAnyFlags(InFlags, EAddressInfoFlags::AllowV4MappedAddresses))
511     Обновляет ReturnFlagsCode операцией |= с AI_V4MAPPED
514   Если (EnumHasAnyFlags(InFlags, EAddressInfoFlags::AllResults))
516     Обновляет ReturnFlagsCode операцией |= с AI_ALL
519   Если (EnumHasAnyFlags(InFlags, EAddressInfoFlags::CanonicalName))
521     Обновляет ReturnFlagsCode операцией |= с AI_CANONNAME
524   Если (EnumHasAnyFlags(InFlags, EAddressInfoFlags::FQDomainName))
526     Ветка препроцессора — #ifdef AI_FQDN
527       Обновляет ReturnFlagsCode операцией |= с AI_FQDN
528       Ветка препроцессора — #else
529         Обновляет ReturnFlagsCode операцией |= с AI_CANONNAME
534 Возвращает ReturnFlagsCode
```

<a id="sym-1574186"></a>

## FSocketSubsystemBSD::GetLocalHostAddr

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 537 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemBSD::GetLocalHostAddr(FOutputDevice & Out,bool & bCanBindAll)
```

AST · строки 537–568

```
539 Объявляет — TSharedRef<FInternetAddr> HostAddr = CreateInternetAddr();
540 Записывает в bCanBindAll значение false
542 Если (!GetMultihomeAddress(HostAddr))
545   Если (!GetLocalHostAddrViaConnect(HostAddr))
547     Записывает в bCanBindAll значение true
549     Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
550     Если (!GetLocalAdapterAddresses(AdapterAddresses) || (AdapterAddresses.Num() == 0))
552       Вызывает Out.Logf(TEXT("Could not fetch the local adapter addresses"))
553       Вызывает HostAddr->SetAnyAddress()
555     Иначе
557       Если (AdapterAddresses.Num() > 0)
559         Записывает в HostAddr значение AdapterAddresses[0]->Clone()
565 Вызывает UE_LOGF(LogSockets, VeryVerbose, "GetLocalHostAddr: %ls", *HostAddr->ToString(true))
567 Возвращает HostAddr
```

<a id="sym-1574187"></a>

## FSocketSubsystemBSD::GetLocalHostAddrViaConnect

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 570 · function

```
bool FSocketSubsystemBSD::GetLocalHostAddrViaConnect(TSharedRef<FInternetAddr> & HostAddr)
```

AST · строки 570–612

```
572 Объявляет — bool bReturnValue = false;
574 Объявляет — const bool bDisableIPv6 = CVarDisableIPv6.GetValueOnAnyThread() == 1;
576 Объявляет — TSharedRef<FInternetAddr> ConnectAddr = bDisableIPv6 ? CreateInternetAddr(FNetworkProtocolTypes::IPv4) : CreateInternetAddr();
578 Объявляет — bool bIsValid = false;
580 Если (ConnectAddr->GetProtocolType() == FNetworkProtocolTypes::IPv6)
582   Вызывает ConnectAddr->SetIp(TEXT("::ffff:172.31.255.255"), bIsValid)
584 Иначе
584   Если (ConnectAddr->GetProtocolType() == FNetworkProtocolTypes::IPv4)
586     Вызывает ConnectAddr->SetIp(TEXT("172.31.255.255"), bIsValid)
589 Если (bIsValid)
591   Вызывает ConnectAddr->SetPort(256)
593   Объявляет — FUniqueSocket TestSocket = CreateUniqueSocket(NAME_DGram, TEXT("GetLocalHostAddrViaConnect"), ConnectAddr->GetProtocolType());
595   Если (TestSocket.IsValid())
597     Если (TestSocket->Connect(*ConnectAddr))
599       Вызывает TestSocket->GetAddress(*HostAddr)
601       Вызывает HostAddr->SetPort(0)
602       Записывает в bReturnValue значение true
604       Вызывает UE_LOGF(LogSockets, VeryVerbose, "GetLocalHostAddrViaConnect: %ls", *HostAddr->ToString(true))
607     Вызывает TestSocket->Close()
611 Возвращает bReturnValue
```

<a id="sym-1574188"></a>

## FSocketSubsystemBSD::QuerySocketStateMany

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.cpp, строка 614 · function

```
void FSocketSubsystemBSD::QuerySocketStateMany(TArrayView<FSocket * > Sockets,TArray<ESocketStateFlags> & InOutSocketStates,FTimespan WaitTime) const
```

AST · строки 614–776

```
616 Вызывает check(IsSocketWaitSupported())
617 Вызывает check(InOutSocketStates.Num() == Sockets.Num())
619 Если (Sockets.Num() == 0)
621   Завершает вызов без значения
624 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_POLL && USE_SOCKET_FEATURE_POLL
626   Объявляет — TArray<struct pollfd> FDSet;
627   Вызывает FDSet.SetNum(Sockets.Num())
629   Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); SocketIndex++)
631     Объявляет — uint8 Request = (uint8)InOutSocketStates[SocketIndex];
632     Объявляет — FSocket* Socket = Sockets[SocketIndex];
634     Объявляет — struct pollfd FD;
635     Записывает в FD.fd значение static_cast<FSocketBSD*>(Socket)->GetNativeSocket()
636     Записывает в FD.events значение 0
637     Записывает в FD.revents значение 0
639     Если (Request & (uint8)ESocketStateFlags::Readable)
641       Обновляет FD.events операцией |= с POLLIN
644     Если (Request & (uint8)ESocketStateFlags::Writable)
646       Обновляет FD.events операцией |= с POLLOUT
651     Записывает в FDSet[SocketIndex] значение FD
654   Объявляет — int PollResult = ::poll(&FDSet[0], FDSet.Num(), WaitTime.GetTicks() >= 0 ? (int)WaitTime.GetTotalMilliseconds() : -1);
656   Если (PollResult >= 0)
658     Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); SocketIndex++)
660       Объявляет — uint8 Request = (uint8)InOutSocketStates[SocketIndex];
661       Объявляет — uint8 Result = 0;
663       Объявляет — struct pollfd FD = FDSet[SocketIndex];
665       Если ((Request & (uint8)ESocketStateFlags::Readable) && (FD.revents & (POLLIN | POLLHUP)))
667         Обновляет Result операцией |= с (uint8)ESocketStateFlags::Readable
670       Если ((Request & (uint8)ESocketStateFlags::Writable) && (FD.revents & POLLOUT))
672         Обновляет Result операцией |= с (uint8)ESocketStateFlags::Writable
675       Если ((Request & (uint8)ESocketStateFlags::Error) && (FD.revents & (POLLERR | POLLNVAL)))
677         Обновляет Result операцией |= с (uint8)ESocketStateFlags::Error
680       Записывает в InOutSocketStates[SocketIndex] значение (ESocketStateFlags)Result
683   Иначе
685     Цикл — for (int32 SocketIndex = 0; SocketIndex < InOutSocketStates.Num(); SocketIndex++)
687       Записывает в InOutSocketStates[SocketIndex] значение (ESocketStateFlags)0
691   Ветка препроцессора — #elif PLATFORM_HAS_BSD_SOCKET_FEATURE_SELECT
693     Вызывает check(Sockets.Num() <= FD_SETSIZE)
696     Объявляет — timeval Time;
697     Записывает в Time.tv_sec значение (int32)WaitTime.GetTotalSeconds()
698     Записывает в Time.tv_usec значение WaitTime.GetFractionMicro()
700     Объявляет — fd_set SocketSetRead;
701     Объявляет — fd_set SocketSetWrite;
702     Объявляет — fd_set SocketSetError;
704     Вызывает FD_ZERO(&SocketSetRead)
705     Вызывает FD_ZERO(&SocketSetWrite)
706     Вызывает FD_ZERO(&SocketSetError)
708     Объявляет — int MaxFd = 0;
709     Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); SocketIndex++)
711       Объявляет — uint8 Request = (uint8)InOutSocketStates[SocketIndex];
713       Объявляет — FSocket* Socket = Sockets[SocketIndex];
714       Объявляет — SOCKET PlatformSocket = static_cast<FSocketBSD*>(Socket)->GetNativeSocket();
716       Если (Request & (uint8)ESocketStateFlags::Readable)
718         Вызывает FD_SET(PlatformSocket, &SocketSetRead)
721       Если (Request & (uint8)ESocketStateFlags::Writable)
723         Вызывает FD_SET(PlatformSocket, &SocketSetWrite)
726       Если (Request & (uint8)ESocketStateFlags::Error)
728         Вызывает FD_SET(PlatformSocket, &SocketSetError)
731       Записывает в MaxFd значение FMath::Max(MaxFd, (int)PlatformSocket)
734     Объявляет — timeval* TimePointer = WaitTime.GetTicks() >= 0 ? &Time : nullptr;
737     Объявляет — int32 SelectStatus = select(MaxFd+1, &SocketSetRead, &SocketSetWrite, &SocketSetError, TimePointer);
739     Если (SelectStatus >= 0)
741       Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); SocketIndex++)
743         Объявляет — uint8 Result = 0;
745         Объявляет — FSocket* Socket = Sockets[SocketIndex];
746         Объявляет — SOCKET PlatformSocket = static_cast<FSocketBSD*>(Socket)->GetNativeSocket();
748         Если (FD_ISSET(PlatformSocket, &SocketSetRead))
750           Обновляет Result операцией |= с (uint8)ESocketStateFlags::Readable
753         Если (FD_ISSET(PlatformSocket, &SocketSetWrite))
755           Обновляет Result операцией |= с (uint8)ESocketStateFlags::Writable
758         Если (FD_ISSET(PlatformSocket, &SocketSetError))
760           Обновляет Result операцией |= с (uint8)ESocketStateFlags::Error
763         Записывает в InOutSocketStates[SocketIndex] значение (ESocketStateFlags)Result
766     Иначе
768       Цикл — for (int32 SocketIndex = 0; SocketIndex < InOutSocketStates.Num(); SocketIndex++)
770         Записывает в InOutSocketStates[SocketIndex] значение (ESocketStateFlags)0
773     Ветка препроцессора — #else
774       Вызывает UE_LOGF(LogSockets, Fatal, "This platform doesn't support poll() or select(), but FSocketSubsystemBSD::QuerySocketStateMany was not implemented")
```

<a id="sym-1574189"></a>

## FSocketSubsystemBSD::GetDefaultSocketProtocolFamily

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 35 · function

```
FName FSocketSubsystemBSD::GetDefaultSocketProtocolFamily() const
```

AST · строки 35–38

```
37 Возвращает FNetworkProtocolTypes::IPv4
```

<a id="sym-1574190"></a>

## FSocketSubsystemBSD::CreateInternetAddr

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 42 · prototype

```
TSharedRef<FInternetAddr> FSocketSubsystemBSD::CreateInternetAddr()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574174)

Комментарий исходника

```
ISocketSubsystem interface
```

<a id="sym-1574191"></a>

## FSocketSubsystemBSD::CreateInternetAddr

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 43 · prototype

```
TSharedRef<FInternetAddr> FSocketSubsystemBSD::CreateInternetAddr(const FName ProtocolType)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574175)

<a id="sym-1574192"></a>

## FSocketSubsystemBSD::CreateSocket

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 45 · function

```
class:FSocket * FSocketSubsystemBSD::CreateSocket(const FName & SocketType,const FString & SocketDescription,bool bForceUDP=false)
```

AST · строки 45–48

```
47 Возвращает CreateSocket(SocketType, SocketDescription, GetDefaultSocketProtocolFamily())
```

<a id="sym-1574193"></a>

## FSocketSubsystemBSD::CreateSocket

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 50 · prototype

```
class:FSocket * FSocketSubsystemBSD::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574167)

<a id="sym-1574194"></a>

## FSocketSubsystemBSD::DestroySocket

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 52 · prototype

```
void FSocketSubsystemBSD::DestroySocket(class FSocket * Socket)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574168)

<a id="sym-1574195"></a>

## FSocketSubsystemBSD::GetAddressInfo

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 54 · prototype

```
FAddressInfoResult FSocketSubsystemBSD::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName=nullptr,EAddressInfoFlags QueryFlags=EAddressInfoFlags::Default,const FName ProtocolTypeName=NAME_None,ESocketType SocketType=ESocketType::SOCKTYPE_Unknown)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574169)

<a id="sym-1574196"></a>

## FSocketSubsystemBSD::GetAddressFromString

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 59 · prototype

```
TSharedPtr<FInternetAddr> FSocketSubsystemBSD::GetAddressFromString(const FString & InAddress)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574170)

<a id="sym-1574197"></a>

## FSocketSubsystemBSD::GetMultihomeAddress

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 61 · prototype

```
bool FSocketSubsystemBSD::GetMultihomeAddress(TSharedRef<FInternetAddr> & Addr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574171)

<a id="sym-1574198"></a>

## FSocketSubsystemBSD::GetHostName

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 63 · prototype

```
bool FSocketSubsystemBSD::GetHostName(FString & HostName)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574172)

<a id="sym-1574199"></a>

## FSocketSubsystemBSD::GetLastErrorCode

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 64 · prototype

```
ESocketErrors FSocketSubsystemBSD::GetLastErrorCode()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574177)

<a id="sym-1574200"></a>

## FSocketSubsystemBSD::GetSocketAPIName

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 66 · prototype

```
const TCHAR * FSocketSubsystemBSD::GetSocketAPIName() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574173)

<a id="sym-1574201"></a>

## FSocketSubsystemBSD::RequiresChatDataBeSeparate

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 68 · function

```
bool FSocketSubsystemBSD::RequiresChatDataBeSeparate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–71

```
70 Возвращает false
```

<a id="sym-1574202"></a>

## FSocketSubsystemBSD::RequiresEncryptedPackets

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 73 · function

```
bool FSocketSubsystemBSD::RequiresEncryptedPackets()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-1574203"></a>

## FSocketSubsystemBSD::TranslateErrorCode

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 78 · prototype

```
ESocketErrors FSocketSubsystemBSD::TranslateErrorCode(int32 Code)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574178)

<a id="sym-1574204"></a>

## FSocketSubsystemBSD::IsSocketWaitSupported

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 80 · prototype

```
bool FSocketSubsystemBSD::IsSocketWaitSupported() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574176)

<a id="sym-1574205"></a>

## FSocketSubsystemBSD::GetLocalHostAddr

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 82 · prototype

```
TSharedRef<FInternetAddr> FSocketSubsystemBSD::GetLocalHostAddr(FOutputDevice & Out,bool & bCanBindAll)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574186)

<a id="sym-1574206"></a>

## FSocketSubsystemBSD::GetProtocolFamilyValue

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 88 · prototype

```
int32 FSocketSubsystemBSD::GetProtocolFamilyValue(ESocketProtocolFamily InProtocol) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574182)

Комментарий исходника

```
Translates an ESocketProtocolFamily code into a value usable by raw socket apis.
```

<a id="sym-1574207"></a>

## FSocketSubsystemBSD::GetProtocolFamilyValue

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 89 · prototype

```
int32 FSocketSubsystemBSD::GetProtocolFamilyValue(const FName & InProtocol) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574180)

<a id="sym-1574208"></a>

## FSocketSubsystemBSD::GetProtocolFamilyTypeName

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 94 · prototype

```
const FName FSocketSubsystemBSD::GetProtocolFamilyTypeName(int32 InProtocol) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574181)

Комментарий исходника

```
Translates an raw socket family type value into a protocol name that can be used by the network layer.
```

<a id="sym-1574209"></a>

## FSocketSubsystemBSD::GetProtocolFamilyType

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 97 · prototype

```
ESocketProtocolFamily FSocketSubsystemBSD::GetProtocolFamilyType(int32 InProtocol) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574183)

<a id="sym-1574210"></a>

## FSocketSubsystemBSD::GetSocketType

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 103 · prototype

```
ESocketType FSocketSubsystemBSD::GetSocketType(int32 InSocketType) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574184)

Комментарий исходника

```
Translates an raw socket protocol type value into an enum that can be used by the network layer.
```

<a id="sym-1574211"></a>

## FSocketSubsystemBSD::GetAddressInfoHintFlag

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 108 · prototype

```
int32 FSocketSubsystemBSD::GetAddressInfoHintFlag(EAddressInfoFlags InFlags) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574185)

Комментарий исходника

```
Translates an ESocketAddressInfoFlags into a value usable by getaddrinfo
```

<a id="sym-1574212"></a>

## FSocketSubsystemBSD::QuerySocketStateMany

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 113 · prototype

```
void FSocketSubsystemBSD::QuerySocketStateMany(TArrayView<FSocket * > Sockets,TArray<ESocketStateFlags> & InOutSocketStates,FTimespan WaitTime) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574188)

Комментарий исходника

```
Polls multiple sockets for readability, writability, and error states using poll() or select().
 InOutSocketStates is used as both input (requested flags) and output (resulting flags).
```

<a id="sym-1574213"></a>

## FSocketSubsystemBSD::TranslateGAIErrorCode

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 119 · prototype

```
ESocketErrors FSocketSubsystemBSD::TranslateGAIErrorCode(int32 Code) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574179)

Комментарий исходника

```
Translates return values of getaddrinfo() to socket error enum
```

<a id="sym-1574214"></a>

## FSocketSubsystemBSD::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 124 · prototype

```
class:FSocketBSD * FSocketSubsystemBSD::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574166)

Комментарий исходника

```
Allows a subsystem subclass to create a FSocketBSD sub class.
```

<a id="sym-1574215"></a>

## FSocketSubsystemBSD::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 130 · function

```
class:FSocketBSD * FSocketSubsystemBSD::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription)
```

AST · строки 130–133

```
132 Возвращает InternalBSDSocketFactory(Socket, SocketType, SocketDescription, GetDefaultSocketProtocolFamily())
```

<a id="sym-1574216"></a>

## FSocketSubsystemBSD::GetLocalHostAddrViaConnect

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSD.h, строка 141 · prototype

```
bool FSocketSubsystemBSD::GetLocalHostAddrViaConnect(TSharedRef<FInternetAddr> & HostAddr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574187)

Комментарий исходника

```
Helper function that attempts to determine the host address via socket connect

@param HostAddr The address if successful
@return true if successful, false otherwise
```

<a id="sym-1574217"></a>

## closesocket

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSDPrivate.h, строка 54 · function

```
int32 closesocket(SOCKET Socket)
```

AST · строки 54–58

```
56 Вызывает shutdown(Socket, SHUT_RDWR)
57 Возвращает close(Socket)
```

<a id="sym-1574218"></a>

## TranslateFlags

Source/Runtime/Sockets/Private/BSDSockets/SocketSubsystemBSDPrivate.h, строка 64 · function

```
int TranslateFlags(ESocketReceiveFlags::Type Flags)
```

AST · строки 64–82

```
66 Объявляет — int TranslatedFlags = 0;
68 Если (Flags & ESocketReceiveFlags::Peek)
70   Обновляет TranslatedFlags операцией |= с MSG_PEEK
71   Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_MSG_DONTWAIT
72     Обновляет TranslatedFlags операцией |= с MSG_DONTWAIT
76 Если (Flags & ESocketReceiveFlags::WaitAll)
78   Обновляет TranslatedFlags операцией |= с MSG_WAITALL
81 Возвращает TranslatedFlags
```

<a id="sym-1574219"></a>

## FSocketBSD::Shutdown

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 14 · function

```
bool FSocketBSD::Shutdown(ESocketShutdownMode Mode)
```

AST · строки 14–33

```
16 Объявляет — int InternalMode = 0;
18 Ветка препроцессора — #if !PLATFORM_HAS_BSD_SOCKET_FEATURE_WINSOCKETS
19   Выбор ветви — switch (Mode)
21     Ветка ESocketShutdownMode::Read
22       Записывает в InternalMode значение SHUT_RD
23       Выходит из ближайшего цикла или switch — break;
24     Ветка ESocketShutdownMode::Write
25       Записывает в InternalMode значение SHUT_WR
26       Выходит из ближайшего цикла или switch — break;
27     Ветка ESocketShutdownMode::ReadWrite
28       Записывает в InternalMode значение SHUT_RDWR
29       Выходит из ближайшего цикла или switch — break;
32 Возвращает shutdown(Socket, InternalMode) == 0
```

<a id="sym-1574220"></a>

## FSocketBSD::ReleaseNativeSocket

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 35 · function

```
UPTRINT FSocketBSD::ReleaseNativeSocket()
```

AST · строки 35–41

```
37 Объявляет — UPTRINT NativeSocket = Socket;
38 Записывает в Socket значение INVALID_SOCKET
40 Возвращает NativeSocket
```

<a id="sym-1574221"></a>

## FSocketBSD::Close

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 43 · function

```
bool FSocketBSD::Close(void)
```

AST · строки 43–52

```
45 Если (Socket != INVALID_SOCKET)
47   Объявляет — int32 error = closesocket(Socket);
48   Записывает в Socket значение INVALID_SOCKET
49   Возвращает error == 0
51 Возвращает false
```

<a id="sym-1574222"></a>

## FSocketBSD::Bind

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 54 · function

```
bool FSocketBSD::Bind(const FInternetAddr & Addr)
```

AST · строки 54–65

```
56 Если (Addr.GetProtocolType() != GetProtocol())
58   Вызывает UE_LOGF(LogSockets, Warning, "Tried to bind address with protocol %ls to a socket with protocol %ls", *Addr.GetProtocolType().ToString(), *GetProtocol().ToString())
60   Возвращает false
63 Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(Addr);
64 Возвращает bind(Socket, (const sockaddr*)&(BSDAddr.Addr), BSDAddr.GetStorageSize()) == 0
```

<a id="sym-1574223"></a>

## FSocketBSD::Connect

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 67 · function

```
bool FSocketBSD::Connect(const FInternetAddr & Addr)
```

AST · строки 67–84

```
69 Если (Addr.GetProtocolType() != GetProtocol())
71   Вызывает UE_LOGF(LogSockets, Warning, "Tried to connect with an address with protocol %ls using a socket with protocol %ls", *Addr.GetProtocolType().ToString(), *GetProtocol().ToString())
73   Возвращает false
76 Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(Addr);
77 Объявляет — int32 Return = connect(Socket, (const sockaddr*)&(BSDAddr.Addr), BSDAddr.GetStorageSize());
79 Вызывает check(SocketSubsystem)
80 Объявляет — ESocketErrors Error = SocketSubsystem->TranslateErrorCode(Return);
83 Возвращает ((Error == SE_NO_ERROR) || (Error == SE_EWOULDBLOCK) || (Error == SE_EINPROGRESS))
```

<a id="sym-1574224"></a>

## FSocketBSD::Listen

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 87 · function

```
bool FSocketBSD::Listen(int32 MaxBacklog)
```

AST · строки 87–90

```
89 Возвращает listen(Socket, MaxBacklog) == 0
```

<a id="sym-1574225"></a>

## FSocketBSD::WaitForPendingConnection

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 92 · function

```
bool FSocketBSD::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

AST · строки 92–109

```
94 Объявляет — bool bHasSucceeded = false;
95 Записывает в bHasPendingConnection значение false
98 Если (HasState(ESocketBSDParam::HasError) == ESocketBSDReturn::No)
101   Объявляет — ESocketBSDReturn State = HasState(ESocketBSDParam::CanRead, WaitTime);
104   Записывает в bHasSucceeded значение State != ESocketBSDReturn::EncounteredError
105   Записывает в bHasPendingConnection значение State == ESocketBSDReturn::Yes
108 Возвращает bHasSucceeded
```

<a id="sym-1574226"></a>

## FSocketBSD::HasPendingData

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 111 · function

```
bool FSocketBSD::HasPendingData(uint32 & PendingDataSize)
```

AST с фрагментами · строки 111–128

```
113 Записывает в PendingDataSize значение 0
116 Если (HasState(ESocketBSDParam::CanRead) == ESocketBSDReturn::Yes)
118   Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_IOCTL
120     Если (ioctlsocket(Socket, FIONREAD, (u_long*)(&PendingDataSize)) == 0)
120       Операция — 
123   Возвращает (PendingDataSize > 0)
127 Возвращает false
```

<a id="sym-1574227"></a>

## FSocketBSD::Accept

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 130 · function

```
FSocket * FSocketBSD::Accept(const FString & InSocketDescription)
```

AST · строки 130–143

```
132 Объявляет — SOCKET NewSocket = accept(Socket, NULL, NULL);
134 Если (NewSocket != INVALID_SOCKET)
137   Вызывает check(SocketSubsystem)
138   Объявляет — FSocketSubsystemBSD* BSDSystem = static_cast<FSocketSubsystemBSD*>(SocketSubsystem);
139   Возвращает BSDSystem->InternalBSDSocketFactory(NewSocket, SocketType, InSocketDescription, SocketProtocol)
142 Возвращает NULL
```

<a id="sym-1574228"></a>

## FSocketBSD::Accept

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 145 · function

```
FSocket * FSocketBSD::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

AST · строки 145–160

```
147 Объявляет — FInternetAddrBSD& BSDAddr = static_cast<FInternetAddrBSD&>(OutAddr);
148 Объявляет — SOCKLEN SizeOf = sizeof(sockaddr_storage);
149 Объявляет — SOCKET NewSocket = accept(Socket, (sockaddr*)&(BSDAddr.Addr), &SizeOf);
151 Если (NewSocket != INVALID_SOCKET)
154   Вызывает check(SocketSubsystem)
155   Объявляет — FSocketSubsystemBSD* BSDSystem = static_cast<FSocketSubsystemBSD*>(SocketSubsystem);
156   Возвращает BSDSystem->InternalBSDSocketFactory(NewSocket, SocketType, InSocketDescription, BSDAddr.GetProtocolType())
159 Возвращает NULL
```

<a id="sym-1574229"></a>

## FSocketBSD::SendTo

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 162 · function

```
bool FSocketBSD::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

AST · строки 162–184

```
165 Если (Destination.GetProtocolType() != GetProtocol())
167   Вызывает UE_LOGF(LogSockets, Warning, "Destination protocol of '%ls' does not match protocol: '%ls' for address: '%ls'", *Destination.GetProtocolType().ToString(), *GetProtocol().ToString(), *Destination.ToString(true))
169   Возвращает false
172 Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(Destination);
174 Записывает в BytesSent значение sendto(Socket, (const char*)Data, Count, SendFlags, (const sockaddr*)&(BSDAddr.Addr), BSDAddr.GetStorageSize())
178 Объявляет — bool Result = BytesSent >= 0;
179 Если (Result)
181   Записывает в LastActivityTime значение FPlatformTime::Seconds()
183 Возвращает Result
```

<a id="sym-1574230"></a>

## FSocketBSD::Send

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 186 · function

```
bool FSocketBSD::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

AST · строки 186–198

```
188 Записывает в BytesSent значение send(Socket,(const char*)Data,Count,SendFlags)
192 Объявляет — bool Result = BytesSent >= 0;
193 Если (Result)
195   Записывает в LastActivityTime значение FPlatformTime::Seconds()
197 Возвращает Result
```

<a id="sym-1574231"></a>

## FSocketBSD::RecvFrom

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 200 · function

```
bool FSocketBSD::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags)
```

AST · строки 200–231

```
202 Объявляет — bool bSuccess = false;
203 Объявляет — const bool bStreamSocket = (SocketType == SOCKTYPE_Streaming);
204 Объявляет — const int TranslatedFlags = TranslateFlags(Flags);
205 Объявляет — FInternetAddrBSD& BSDAddr = static_cast<FInternetAddrBSD&>(Source);
206 Объявляет — SOCKLEN Size = sizeof(sockaddr_storage);
207 Объявляет — sockaddr* Addr = (sockaddr*)&(BSDAddr.Addr);
210 Записывает в BytesRead значение recvfrom(Socket, (char*)Data, BufferSize, TranslatedFlags, Addr, &Size)
213 Если (BytesRead >= 0)
216   Записывает в bSuccess значение !bStreamSocket || (BytesRead > 0)
218 Иначе
221   Записывает в bSuccess значение bStreamSocket && (SocketSubsystem->TranslateErrorCode(BytesRead) == SE_EWOULDBLOCK)
222   Записывает в BytesRead значение 0
225 Если (bSuccess)
227   Записывает в LastActivityTime значение FPlatformTime::Seconds()
230 Возвращает bSuccess
```

<a id="sym-1574232"></a>

## FSocketBSD::RecvFromWithPktInfo

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 233 · function

```
bool FSocketBSD::RecvFromWithPktInfo(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,FInternetAddr & Destination,ESocketReceiveFlags::Type Flags)
```

AST с фрагментами · строки 233–319

```
235 Ветка препроцессора — #if defined(IP_PKTINFO) && (PLATFORM_LINUX || PLATFORM_MAC)
236   Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
237     Если (GetProtocol() == FNetworkProtocolTypes::IPv6)
240       Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(Destination);
241       Если (BSDAddr.GetProtocolType() != FNetworkProtocolTypes::IPv6)
243         Возвращает false
247   Объявляет — bool bSuccess = false;
248   Объявляет — const bool bStreamSocket = (SocketType == SOCKTYPE_Streaming);
249   Объявляет — const int TranslatedFlags = TranslateFlags(Flags);
250   Объявляет — FInternetAddrBSD& BSDAddr = static_cast<FInternetAddrBSD&>(Source);
251   Объявляет — const SOCKLEN Size = sizeof(sockaddr_storage);
252   Объявляет — sockaddr* Addr = (sockaddr*)BSDAddr.GetRawAddr();
253   Объявляет — constexpr int32 ControlMsgSize = 1024;
254   Объявляет — char ControlMsg[ControlMsgSize];
255   Объявляет — iovec IOBuf;
256   Записывает в IOBuf.iov_base значение Data
257   Записывает в IOBuf.iov_len значение static_cast<size_t>(BufferSize)
258   Объявляет — msghdr Msg = {};
259   Записывает в Msg.msg_name значение Addr
260   Записывает в Msg.msg_namelen значение Size
261   Записывает в Msg.msg_iov значение &IOBuf
262   Записывает в Msg.msg_iovlen значение 1
263   Записывает в Msg.msg_control значение ControlMsg
264   Записывает в Msg.msg_controllen значение ControlMsgSize
265   Объявляет — const ssize_t Result = recvmsg(Socket, &Msg, TranslatedFlags);
266   Если (Result >= 0)
268     Записывает в BytesRead значение static_cast<int32>(Result)
270     Цикл — for (cmsghdr* CMsg = CMSG_FIRSTHDR(&Msg); CMsg != nullptr; CMsg = CMSG_NXTHDR(&Msg, CMsg))
272       Если (CMsg->cmsg_type != IP_PKTINFO)
274         Переходит к следующей итерации — continue;
276       Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
277         Если (GetProtocol() == FNetworkProtocolTypes::IPv6)
279           Объявляет — in6_pktinfo* PktInfo = (in6_pktinfo*)CMSG_DATA(CMsg);
280           Объявляет — uint8* DestinationAddr = (uint8*)&PktInfo->ipi6_addr;
281           Объявляет — constexpr int32 DestinationAddrSize = 16;
282           Объявляет — TArray<uint8> DestinationAddrRaw;
283           Вызывает DestinationAddrRaw.AddUninitialized(DestinationAddrSize)
284           Цикл — for (int32 ByteIndex = 0; ByteIndex < DestinationAddrSize; ++ByteIndex)
286             Записывает в DestinationAddrRaw[ByteIndex] значение DestinationAddr[ByteIndex]
288           Вызывает Destination.SetRawIp(DestinationAddrRaw)
290         Иначе
292           Операция — #endif // PLATFORM_HAS_BSD_IPV6_SOCKETS
293           Объявляет — in_pktinfo* PktInfo = (in_pktinfo*)CMSG_DATA(CMsg);
294           Объявляет — uint8* DestinationAddr = (uint8*)&PktInfo->ipi_addr;
295           Объявляет — TArray<uint8> DestinationAddrRaw = { DestinationAddr[0], DestinationAddr[1], DestinationAddr[2], DestinationAddr[3] };
296           Вызывает Destination.SetRawIp(DestinationAddrRaw)
297           Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
300       Выходит из ближайшего цикла или switch — break;
303     Записывает в bSuccess значение !bStreamSocket || (BytesRead > 0)
305   Иначе
308     Записывает в bSuccess значение bStreamSocket && (SocketSubsystem->TranslateErrorCode(Result) == SE_EWOULDBLOCK)
309     Записывает в BytesRead значение 0
311   Если (bSuccess)
313     Записывает в LastActivityTime значение FPlatformTime::Seconds()
315   Возвращает bSuccess
316   Ветка препроцессора — #else
317     Возвращает false
```

<a id="sym-1574233"></a>

## FSocketBSD::Recv

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 321 · function

```
bool FSocketBSD::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags)
```

AST · строки 321–348

```
323 Объявляет — bool bSuccess = false;
324 Объявляет — const bool bStreamSocket = (SocketType == SOCKTYPE_Streaming);
325 Объявляет — const int TranslatedFlags = TranslateFlags(Flags);
326 Записывает в BytesRead значение recv(Socket, (char*)Data, BufferSize, TranslatedFlags)
330 Если (BytesRead >= 0)
333   Записывает в bSuccess значение !bStreamSocket || (BytesRead > 0)
335 Иначе
338   Записывает в bSuccess значение bStreamSocket && (SocketSubsystem->TranslateErrorCode(BytesRead) == SE_EWOULDBLOCK)
339   Записывает в BytesRead значение 0
342 Если (bSuccess)
344   Записывает в LastActivityTime значение FPlatformTime::Seconds()
347 Возвращает bSuccess
```

<a id="sym-1574234"></a>

## FSocketBSD::Wait

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 350 · function

```
bool FSocketBSD::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

AST · строки 350–369

```
352 Если ((Condition == ESocketWaitConditions::WaitForRead) || (Condition == ESocketWaitConditions::WaitForReadOrWrite))
354   Если (HasState(ESocketBSDParam::CanRead, WaitTime) == ESocketBSDReturn::Yes)
356     Возвращает true
360 Если ((Condition == ESocketWaitConditions::WaitForWrite) || (Condition == ESocketWaitConditions::WaitForReadOrWrite))
362   Если (HasState(ESocketBSDParam::CanWrite, WaitTime) == ESocketBSDReturn::Yes)
364     Возвращает true
368 Возвращает false
```

<a id="sym-1574235"></a>

## FSocketBSD::GetConnectionState

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 371 · function

```
ESocketConnectionState FSocketBSD::GetConnectionState(void)
```

AST · строки 371–402

```
373 Объявляет — ESocketConnectionState CurrentState = SCS_ConnectionError;
376 Если (Socket != INVALID_SOCKET && HasState(ESocketBSDParam::HasError) == ESocketBSDReturn::No)
378   Если (FPlatformTime::Seconds() - LastActivityTime > 5.0)
381     Объявляет — ESocketBSDReturn WriteState = HasState(ESocketBSDParam::CanWrite, FTimespan::FromMilliseconds(1));
382     Объявляет — ESocketBSDReturn ReadState = HasState(ESocketBSDParam::CanRead, FTimespan::FromMilliseconds(1));
385     Если (WriteState == ESocketBSDReturn::Yes || ReadState == ESocketBSDReturn::Yes)
387       Записывает в CurrentState значение SCS_Connected
388       Записывает в LastActivityTime значение FPlatformTime::Seconds()
390     Иначе
390       Если (WriteState == ESocketBSDReturn::No && ReadState == ESocketBSDReturn::No)
392         Записывает в CurrentState значение SCS_NotConnected
395   Иначе
397     Записывает в CurrentState значение SCS_Connected
401 Возвращает CurrentState
```

<a id="sym-1574236"></a>

## FSocketBSD::GetAddress

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 404 · function

```
void FSocketBSD::GetAddress(FInternetAddr & OutAddr)
```

AST · строки 404–417

```
406 Объявляет — FInternetAddrBSD& BSDAddr = static_cast<FInternetAddrBSD&>(OutAddr);
407 Объявляет — SOCKLEN Size = sizeof(sockaddr_storage);
410 Объявляет — bool bOk = getsockname(Socket, (sockaddr*)&BSDAddr.Addr, &Size) == 0;
412 Если (bOk == false)
414   Вызывает check(SocketSubsystem)
415   Вызывает UE_LOGF(LogSockets, Error, "Failed to read address for socket (%ls)", SocketSubsystem->GetSocketError())
```

<a id="sym-1574237"></a>

## FSocketBSD::GetPeerAddress

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 419 · function

```
bool FSocketBSD::GetPeerAddress(FInternetAddr & OutAddr)
```

AST · строки 419–433

```
421 Объявляет — FInternetAddrBSD& BSDAddr = static_cast<FInternetAddrBSD&>(OutAddr);
422 Объявляет — SOCKLEN Size = sizeof(sockaddr_storage);
425 Объявляет — int Result = getpeername(Socket, (sockaddr*)&BSDAddr.Addr, &Size);
427 Если (Result != 0)
429   Вызывает check(SocketSubsystem)
430   Вызывает UE_LOGF(LogSockets, Warning, "Failed to read address for socket (%ls) with error %d", SocketSubsystem->GetSocketError(), Result)
432 Возвращает Result == 0
```

<a id="sym-1574238"></a>

## FSocketBSD::SetNonBlocking

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 435 · function

```
bool FSocketBSD::SetNonBlocking(bool bIsNonBlocking)
```

AST · строки 435–447

```
437 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_WINSOCKETS
438   Объявляет — u_long Value = bIsNonBlocking ? true : false;
439   Возвращает ioctlsocket(Socket,FIONBIO,&Value) == 0
440   Ветка препроцессора — #else
441     Объявляет — int Flags = fcntl(Socket, F_GETFL, 0);
443     Записывает в Flags значение bIsNonBlocking ? Flags | O_NONBLOCK : Flags ^ (Flags & O_NONBLOCK)
444     Объявляет — int err = fcntl(Socket, F_SETFL, Flags);
445     Возвращает (err == 0 ? true : false)
```

<a id="sym-1574239"></a>

## FSocketBSD::SetNoDelay

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 449 · function

```
bool FSocketBSD::SetNoDelay(bool bIsNoDelay)
```

AST · строки 449–461

```
452 Если (GetSocketType() == SOCKTYPE_Streaming)
454   Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_NODELAY
455     Объявляет — int Param = bIsNoDelay ? 1 : 0;
456     Возвращает setsockopt(Socket, IPPROTO_TCP, TCP_NODELAY, (char*)&Param, sizeof(Param)) == 0
460 Возвращает true
```

<a id="sym-1574240"></a>

## FSocketBSD::SetBroadcast

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 463 · function

```
bool FSocketBSD::SetBroadcast(bool bAllowBroadcast)
```

AST · строки 463–467

```
465 Объявляет — int Param = bAllowBroadcast ? 1 : 0;
466 Возвращает setsockopt(Socket,SOL_SOCKET,SO_BROADCAST,(char*)&Param,sizeof(Param)) == 0
```

<a id="sym-1574241"></a>

## FSocketBSD::JoinMulticastGroup

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 469 · function

```
bool FSocketBSD::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 469–487

```
471 Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(GroupAddress);
473 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
474   Если (BSDAddr.GetProtocolType() == FNetworkProtocolTypes::IPv6)
476     Объявляет — ipv6_mreq imr;
477     Записывает в imr.ipv6mr_interface значение htonl(BSDAddr.GetScopeId())
478     Записывает в imr.ipv6mr_multiaddr значение ((sockaddr_in6*)&(BSDAddr.Addr))->sin6_addr
479     Возвращает (setsockopt(Socket, IPPROTO_IPV6, IPV6_JOIN_GROUP, (char*)&imr, sizeof(imr)) == 0)
483 Объявляет — ip_mreq imr;
484 Записывает в imr.imr_interface.s_addr значение INADDR_ANY
485 Записывает в imr.imr_multiaddr значение ((sockaddr_in*)&(BSDAddr.Addr))->sin_addr
486 Возвращает (setsockopt(Socket, IPPROTO_IP, IP_ADD_MEMBERSHIP, (char*)&imr, sizeof(imr)) == 0)
```

<a id="sym-1574242"></a>

## FSocketBSD::JoinMulticastGroup

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 489 · function

```
bool FSocketBSD::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 489–508

```
491 Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(GroupAddress);
492 Объявляет — const FInternetAddrBSD& BSDIFAddr = static_cast<const FInternetAddrBSD&>(InterfaceAddress);
494 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
495   Если (BSDAddr.GetProtocolType() == FNetworkProtocolTypes::IPv6)
497     Объявляет — ipv6_mreq imr;
498     Записывает в imr.ipv6mr_interface значение htonl(BSDIFAddr.GetScopeId())
499     Записывает в imr.ipv6mr_multiaddr значение ((sockaddr_in6*)&(BSDAddr.Addr))->sin6_addr
500     Возвращает (setsockopt(Socket, IPPROTO_IPV6, IPV6_JOIN_GROUP, (char*)&imr, sizeof(imr)) == 0)
504 Объявляет — ip_mreq imr;
505 Записывает в imr.imr_interface.s_addr значение ((sockaddr_in*)&(BSDIFAddr.Addr))->sin_addr.s_addr
506 Записывает в imr.imr_multiaddr значение ((sockaddr_in*)&(BSDAddr.Addr))->sin_addr
507 Возвращает (setsockopt(Socket, IPPROTO_IP, IP_ADD_MEMBERSHIP, (char*)&imr, sizeof(imr)) == 0)
```

<a id="sym-1574243"></a>

## FSocketBSD::LeaveMulticastGroup

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 510 · function

```
bool FSocketBSD::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 510–528

```
512 Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(GroupAddress);
514 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
515   Если (BSDAddr.GetProtocolType() == FNetworkProtocolTypes::IPv6)
517     Объявляет — ipv6_mreq imr;
518     Записывает в imr.ipv6mr_interface значение htonl(BSDAddr.GetScopeId())
519     Записывает в imr.ipv6mr_multiaddr значение ((sockaddr_in6*)&(BSDAddr.Addr))->sin6_addr
520     Возвращает (setsockopt(Socket, IPPROTO_IPV6, IPV6_LEAVE_GROUP, (char*)&imr, sizeof(imr)) == 0)
524 Объявляет — ip_mreq imr;
525 Записывает в imr.imr_interface.s_addr значение INADDR_ANY
526 Записывает в imr.imr_multiaddr значение ((sockaddr_in*)&(BSDAddr.Addr))->sin_addr
527 Возвращает (setsockopt(Socket, IPPROTO_IP, IP_DROP_MEMBERSHIP, (char*)&imr, sizeof(imr)) == 0)
```

<a id="sym-1574244"></a>

## FSocketBSD::LeaveMulticastGroup

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 530 · function

```
bool FSocketBSD::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 530–549

```
532 Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(GroupAddress);
533 Объявляет — const FInternetAddrBSD& BSDIFAddr = static_cast<const FInternetAddrBSD&>(InterfaceAddress);
535 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
536   Если (BSDAddr.GetProtocolType() == FNetworkProtocolTypes::IPv6)
538     Объявляет — ipv6_mreq imr;
539     Записывает в imr.ipv6mr_interface значение htonl(BSDIFAddr.GetScopeId())
540     Записывает в imr.ipv6mr_multiaddr значение ((sockaddr_in6*)&(BSDAddr.Addr))->sin6_addr
541     Возвращает (setsockopt(Socket, IPPROTO_IPV6, IPV6_LEAVE_GROUP, (char*)&imr, sizeof(imr)) == 0)
545 Объявляет — ip_mreq imr;
546 Записывает в imr.imr_interface.s_addr значение ((sockaddr_in*)&(BSDIFAddr.Addr))->sin_addr.s_addr
547 Записывает в imr.imr_multiaddr значение ((sockaddr_in*)&(BSDAddr.Addr))->sin_addr
548 Возвращает (setsockopt(Socket, IPPROTO_IP, IP_DROP_MEMBERSHIP, (char*)&imr, sizeof(imr)) == 0)
```

<a id="sym-1574245"></a>

## FSocketBSD::SetMulticastLoopback

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 551 · function

```
bool FSocketBSD::SetMulticastLoopback(bool bLoopback)
```

AST · строки 551–562

```
553 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
554   Если (SocketProtocol == FNetworkProtocolTypes::IPv6)
556     Объявляет — uint32 ShouldLoopback = bLoopback ? 1 : 0;
557     Возвращает (setsockopt(Socket, IPPROTO_IPV6, IP_MULTICAST_LOOP, (char*)&ShouldLoopback, sizeof(ShouldLoopback)) == 0)
561 Возвращает (setsockopt(Socket, IPPROTO_IP, IP_MULTICAST_LOOP, (char*)&bLoopback, sizeof(bLoopback)) == 0)
```

<a id="sym-1574246"></a>

## FSocketBSD::SetMulticastTtl

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 564 · function

```
bool FSocketBSD::SetMulticastTtl(uint8 TimeToLive)
```

AST · строки 564–575

```
566 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
567   Если (SocketProtocol == FNetworkProtocolTypes::IPv6)
569     Объявляет — uint32 RealTimeToLive = TimeToLive;
570     Возвращает (setsockopt(Socket, IPPROTO_IPV6, IPV6_MULTICAST_HOPS, (char*)&RealTimeToLive, sizeof(RealTimeToLive)) == 0)
574 Возвращает (setsockopt(Socket, IPPROTO_IP, IP_MULTICAST_TTL, (char*)&TimeToLive, sizeof(TimeToLive)) == 0)
```

<a id="sym-1574247"></a>

## FSocketBSD::SetMulticastInterface

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 577 · function

```
bool FSocketBSD::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

AST · строки 577–591

```
579 Объявляет — const FInternetAddrBSD& BSDIFAddr = static_cast<const FInternetAddrBSD&>(InterfaceAddress);
581 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
582   Если (BSDIFAddr.GetProtocolType() == FNetworkProtocolTypes::IPv6)
584     Объявляет — uint32 InterfaceIndex = htonl(BSDIFAddr.GetScopeId());
585     Возвращает (setsockopt(Socket, IPPROTO_IPV6, IPV6_MULTICAST_IF, (char*)&InterfaceIndex, sizeof(InterfaceIndex)) == 0)
589 Объявляет — in_addr InterfaceAddr = ((sockaddr_in*)&(BSDIFAddr.Addr))->sin_addr;
590 Возвращает (setsockopt(Socket, IPPROTO_IP, IP_MULTICAST_IF, (char*)&InterfaceAddr, sizeof(InterfaceAddr)) == 0)
```

<a id="sym-1574248"></a>

## FSocketBSD::SetReuseAddr

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 593 · function

```
bool FSocketBSD::SetReuseAddr(bool bAllowReuse)
```

AST · строки 593–604

```
595 Объявляет — int Param = bAllowReuse ? 1 : 0;
596 Объявляет — int ReuseAddrResult = setsockopt(Socket, SOL_SOCKET, SO_REUSEADDR, (char*)&Param, sizeof(Param));
597 Ветка препроцессора — #ifdef SO_REUSEPORT // Linux kernel 3.9+ and FreeBSD define this separately
598   Если (ReuseAddrResult == 0)
600     Возвращает setsockopt(Socket, SOL_SOCKET, SO_REUSEPORT, (char *)&Param, sizeof(Param)) == 0
603 Возвращает ReuseAddrResult == 0
```

<a id="sym-1574249"></a>

## FSocketBSD::SetLinger

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 606 · function

```
bool FSocketBSD::SetLinger(bool bShouldLinger,int32 Timeout)
```

AST · строки 606–615

```
608 Объявляет — linger ling;
610 Записывает в ling.l_onoff значение bShouldLinger
612 Записывает в ling.l_linger значение IntCastChecked<decltype(ling.l_linger)>(Timeout)
614 Возвращает setsockopt(Socket,SOL_SOCKET,SO_LINGER,(char*)&ling,sizeof(ling)) == 0
```

<a id="sym-1574250"></a>

## FSocketBSD::SetRecvErr

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 617 · function

```
bool FSocketBSD::SetRecvErr(bool bUseErrorQueue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 617–621

```
620 Возвращает true
```

<a id="sym-1574251"></a>

## FSocketBSD::SetSendBufferSize

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 623 · function

```
bool FSocketBSD::SetSendBufferSize(int32 Size,int32 & NewSize)
```

AST · строки 623–632

```
625 Объявляет — SOCKLEN SizeSize = sizeof(int32);
626 Объявляет — bool bOk = setsockopt(Socket,SOL_SOCKET,SO_SNDBUF,(char*)&Size,sizeof(int32)) == 0;
629 Вызывает getsockopt(Socket,SOL_SOCKET,SO_SNDBUF,(char*)&NewSize, &SizeSize)
631 Возвращает bOk
```

<a id="sym-1574252"></a>

## FSocketBSD::SetReceiveBufferSize

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 634 · function

```
bool FSocketBSD::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

AST · строки 634–643

```
636 Объявляет — SOCKLEN SizeSize = sizeof(int32);
637 Объявляет — bool bOk = setsockopt(Socket,SOL_SOCKET,SO_RCVBUF,(char*)&Size,sizeof(int32)) == 0;
640 Вызывает getsockopt(Socket,SOL_SOCKET,SO_RCVBUF,(char*)&NewSize, &SizeSize)
642 Возвращает bOk
```

<a id="sym-1574253"></a>

## FSocketBSD::SetSendSegmentationOffloadSize

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 645 · function

```
bool FSocketBSD::SetSendSegmentationOffloadSize(uint16 InSegmentPayloadBytes)
```

AST · строки 645–653

```
647 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_WINSOCKETS
648   Объявляет — uint32 OptSegmentSize = InSegmentPayloadBytes;
649   Возвращает 0 == setsockopt(Socket, IPPROTO_UDP, UDP_SEND_MSG_SIZE, (char*)&OptSegmentSize, sizeof(OptSegmentSize))
650   Ветка препроцессора — #else
651     Возвращает false
```

<a id="sym-1574254"></a>

## FSocketBSD::GetPortNo

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 655 · function

```
int32 FSocketBSD::GetPortNo(void)
```

AST · строки 655–680

```
657 Объявляет — sockaddr_storage Addr;
658 Объявляет — SOCKLEN Size = sizeof(sockaddr_storage);
661 Объявляет — bool bOk = getsockname(Socket, (sockaddr*)&Addr, &Size) == 0;
663 Если (bOk == false)
665   Вызывает check(SocketSubsystem)
666   Вызывает UE_LOGF(LogSockets, Error, "Failed to read address for socket (%ls)", SocketSubsystem->GetSocketError())
668   Возвращает 0
671 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
672   Если (Addr.ss_family == AF_INET6)
674     Возвращает ntohs(((sockaddr_in6&)Addr).sin6_port)
679 Возвращает ntohs(((sockaddr_in&)Addr).sin_port)
```

<a id="sym-1574255"></a>

## FSocketBSD::SetIpPktInfo

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 682 · function

```
bool FSocketBSD::SetIpPktInfo(bool bEnable)
```

AST · строки 682–695

```
684 Ветка препроцессора — #ifdef IP_PKTINFO
685   Объявляет — int Opt = bEnable ? 1 : 0;
686   Если (setsockopt(Socket, IPPROTO_IP, IP_PKTINFO, (char*)&Opt, sizeof(Opt)) != 0)
688     Вызывает UE_LOGF(LogSockets, Error, "Failed to set sock IP_PKTINFO for socket (%ls)", SocketSubsystem->GetSocketError())
689     Возвращает false
691   Возвращает true
692   Ветка препроцессора — #else
693     Возвращает false
```

<a id="sym-1574256"></a>

## FSocketBSD::SetIPv6Only

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 697 · function

```
bool FSocketBSD::SetIPv6Only(bool bIPv6Only)
```

AST · строки 697–720

```
699 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
700   Если (GetProtocol() == FNetworkProtocolTypes::IPv6)
702     Объявляет — int v6only = bIPv6Only ? 1 : 0;
703     Объявляет — bool bOk = (setsockopt(Socket, IPPROTO_IPV6, IPV6_V6ONLY, (char*)&v6only, sizeof(v6only)) == 0);
705     Если (bOk == false)
707       Вызывает check(SocketSubsystem)
708       Вызывает UE_LOGF(LogSockets, Error, "Failed to set sock opt for socket (%ls)", SocketSubsystem->GetSocketError())
711     Возвращает bOk
713   Иначе
715     Возвращает true
717   Ветка препроцессора — #else
718     Возвращает false
```

<a id="sym-1574257"></a>

## FSocketBSD::HasState

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.cpp, строка 726 · function

```
ESocketBSDReturn FSocketBSD::HasState(ESocketBSDParam State,FTimespan WaitTime)
```

AST · строки 726–803

```
728 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_POLL && USE_SOCKET_FEATURE_POLL
729   Объявляет — struct pollfd FDSet;
730   Записывает в FDSet.fd значение Socket
731   Записывает в FDSet.revents значение 0
733   Выбор ветви — switch (State)
735     Ветка ESocketBSDParam::CanRead
736       Записывает в FDSet.events значение POLLIN
737       Выходит из ближайшего цикла или switch — break;
739     Ветка ESocketBSDParam::CanWrite
740       Записывает в FDSet.events значение POLLOUT
741       Выходит из ближайшего цикла или switch — break;
743     Ветка ESocketBSDParam::HasError
744       Записывает в FDSet.events значение POLLERR | POLLPRI
745       Выходит из ближайшего цикла или switch — break;
747   Объявляет — int Result = ::poll(&FDSet, 1, (int)WaitTime.GetTotalMilliseconds());
748   Если (Result >= 0)
750     Если ((FDSet.revents & FDSet.events) > 0)
752       Возвращает ESocketBSDReturn::Yes
754     Иначе
756       Возвращает ESocketBSDReturn::No
759   Иначе
761     Возвращает ESocketBSDReturn::EncounteredError
764   Ветка препроцессора — #elif PLATFORM_HAS_BSD_SOCKET_FEATURE_SELECT
766     Объявляет — timeval Time;
767     Записывает в Time.tv_sec значение (int32)WaitTime.GetTotalSeconds()
768     Записывает в Time.tv_usec значение WaitTime.GetFractionMicro()
770     Объявляет — fd_set SocketSet;
773     Вызывает FD_ZERO(&SocketSet)
774     Вызывает FD_SET(Socket, &SocketSet)
776     Объявляет — timeval* TimePointer = WaitTime.GetTicks() >= 0 ? &Time : nullptr;
779     Объявляет — int32 SelectStatus = 0;
780     Выбор ветви — switch (State)
782       Ветка ESocketBSDParam::CanRead
783         Записывает в SelectStatus значение select(IntCastChecked<int>(Socket + 1), &SocketSet, NULL, NULL, TimePointer)
784         Выходит из ближайшего цикла или switch — break;
786       Ветка ESocketBSDParam::CanWrite
787         Записывает в SelectStatus значение select(IntCastChecked<int>(Socket + 1), NULL, &SocketSet, NULL, TimePointer)
788         Выходит из ближайшего цикла или switch — break;
790       Ветка ESocketBSDParam::HasError
791         Записывает в SelectStatus значение select(IntCastChecked<int>(Socket + 1), NULL, NULL, &SocketSet, TimePointer)
792         Выходит из ближайшего цикла или switch — break;
796     Возвращает SelectStatus > 0 ? ESocketBSDReturn::Yes : SelectStatus == 0 ? ESocketBSDReturn::No : ESocketBSDReturn::EncounteredError
799     Ветка препроцессора — #else
800       Вызывает UE_LOGF(LogSockets, Fatal, "This platform doesn't support poll() or select(), but FSocketBSD::HasState was not overridden")
801       Возвращает ESocketBSDReturn::EncounteredError
```

<a id="sym-1574258"></a>

## FSocketBSD::FSocketBSD

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 56 · function

```
FSocketBSD::FSocketBSD(SOCKET InSocket,ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol,ISocketSubsystem * InSubsystem)
```

AST · строки 56–61

```
57 Инициализирует — : FSocket(InSocketType, InSocketDescription, InSocketProtocol) , Socket(InSocket) , LastActivityTime(0.0) , SocketSubsystem(InSubsystem)
61 Пустое тело функции.
```

<a id="sym-1574259"></a>

## FSocketBSD::~FSocketBSD

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 68 · function

```
FSocketBSD::~FSocketBSD()
```

Передаёт управление FSocketBSD::Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает FSocketBSD::Close()
```

<a id="sym-1574260"></a>

## FSocketBSD::GetNativeSocket

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 80 · function

```
SOCKET FSocketBSD::GetNativeSocket()
```

AST · строки 80–83

```
82 Возвращает Socket
```

<a id="sym-1574261"></a>

## FSocketBSD::Shutdown

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 89 · prototype

```
bool FSocketBSD::Shutdown(ESocketShutdownMode Mode)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574219)

<a id="sym-1574262"></a>

## FSocketBSD::Close

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 90 · prototype

```
bool FSocketBSD::Close()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 70](symbols-1575.md#sym-1574259) · [строка 28](symbols-1575.md#sym-1574334)

<a id="sym-1574263"></a>

## FSocketBSD::Bind

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 91 · prototype

```
bool FSocketBSD::Bind(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574222)

<a id="sym-1574264"></a>

## FSocketBSD::Connect

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 92 · prototype

```
bool FSocketBSD::Connect(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574223)

<a id="sym-1574265"></a>

## FSocketBSD::Listen

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 93 · prototype

```
bool FSocketBSD::Listen(int32 MaxBacklog)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574224)

<a id="sym-1574266"></a>

## FSocketBSD::WaitForPendingConnection

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 94 · prototype

```
bool FSocketBSD::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574225)

<a id="sym-1574267"></a>

## FSocketBSD::HasPendingData

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 95 · prototype

```
bool FSocketBSD::HasPendingData(uint32 & PendingDataSize)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574226)

<a id="sym-1574268"></a>

## FSocketBSD::Accept

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 96 · prototype

```
class:FSocket * FSocketBSD::Accept(const FString & SocketDescription)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574227)

<a id="sym-1574269"></a>

## FSocketBSD::Accept

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 97 · prototype

```
class:FSocket * FSocketBSD::Accept(FInternetAddr & OutAddr,const FString & SocketDescription)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574228)

<a id="sym-1574270"></a>

## FSocketBSD::SendTo

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 98 · prototype

```
bool FSocketBSD::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574229)

<a id="sym-1574271"></a>

## FSocketBSD::Send

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 99 · prototype

```
bool FSocketBSD::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574230)

<a id="sym-1574272"></a>

## FSocketBSD::RecvFrom

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 100 · prototype

```
bool FSocketBSD::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574231)

<a id="sym-1574273"></a>

## FSocketBSD::Recv

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 101 · prototype

```
bool FSocketBSD::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574233)

<a id="sym-1574274"></a>

## FSocketBSD::Wait

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 102 · prototype

```
bool FSocketBSD::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574234)

<a id="sym-1574275"></a>

## FSocketBSD::GetConnectionState

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 103 · prototype

```
ESocketConnectionState FSocketBSD::GetConnectionState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1574276"></a>

## FSocketBSD::GetAddress

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 104 · prototype

```
void FSocketBSD::GetAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574236)

<a id="sym-1574277"></a>

## FSocketBSD::GetPeerAddress

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 105 · prototype

```
bool FSocketBSD::GetPeerAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574237)

<a id="sym-1574278"></a>

## FSocketBSD::SetNonBlocking

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 106 · prototype

```
bool FSocketBSD::SetNonBlocking(bool bIsNonBlocking=true)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574238)

<a id="sym-1574279"></a>

## FSocketBSD::SetNoDelay

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 107 · prototype

```
bool FSocketBSD::SetNoDelay(bool bIsNoDelay=true)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574239)

<a id="sym-1574280"></a>

## FSocketBSD::SetBroadcast

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 108 · prototype

```
bool FSocketBSD::SetBroadcast(bool bAllowBroadcast=true)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574240)

<a id="sym-1574281"></a>

## FSocketBSD::JoinMulticastGroup

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 109 · prototype

```
bool FSocketBSD::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574241)

<a id="sym-1574282"></a>

## FSocketBSD::JoinMulticastGroup

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 110 · prototype

```
bool FSocketBSD::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574242)

<a id="sym-1574283"></a>

## FSocketBSD::LeaveMulticastGroup

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 111 · prototype

```
bool FSocketBSD::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574243)

<a id="sym-1574284"></a>

## FSocketBSD::LeaveMulticastGroup

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 112 · prototype

```
bool FSocketBSD::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574244)

<a id="sym-1574285"></a>

## FSocketBSD::SetMulticastLoopback

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 113 · prototype

```
bool FSocketBSD::SetMulticastLoopback(bool bLoopback)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574245)

<a id="sym-1574286"></a>

## FSocketBSD::SetMulticastTtl

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 114 · prototype

```
bool FSocketBSD::SetMulticastTtl(uint8 TimeToLive)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574246)

<a id="sym-1574287"></a>

## FSocketBSD::SetMulticastInterface

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 115 · prototype

```
bool FSocketBSD::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574247)

<a id="sym-1574288"></a>

## FSocketBSD::SetReuseAddr

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 116 · prototype

```
bool FSocketBSD::SetReuseAddr(bool bAllowReuse=true)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574248)

<a id="sym-1574289"></a>

## FSocketBSD::SetLinger

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 117 · prototype

```
bool FSocketBSD::SetLinger(bool bShouldLinger=true,int32 Timeout=0)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574249)

<a id="sym-1574290"></a>

## FSocketBSD::SetRecvErr

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 118 · prototype

```
bool FSocketBSD::SetRecvErr(bool bUseErrorQueue=true)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574250)

<a id="sym-1574291"></a>

## FSocketBSD::SetSendBufferSize

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 119 · prototype

```
bool FSocketBSD::SetSendBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574251)

<a id="sym-1574292"></a>

## FSocketBSD::SetReceiveBufferSize

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 120 · prototype

```
bool FSocketBSD::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574252)

<a id="sym-1574293"></a>

## FSocketBSD::SetSendSegmentationOffloadSize

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 121 · prototype

```
bool FSocketBSD::SetSendSegmentationOffloadSize(uint16 InSegmentPayloadBytes)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574253)

<a id="sym-1574294"></a>

## FSocketBSD::GetPortNo

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 122 · prototype

```
int32 FSocketBSD::GetPortNo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1574295"></a>

## FSocketBSD::SetIpPktInfo

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 123 · prototype

```
bool FSocketBSD::SetIpPktInfo(bool bEnable)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574255)

<a id="sym-1574296"></a>

## FSocketBSD::RecvFromWithPktInfo

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 124 · prototype

```
bool FSocketBSD::RecvFromWithPktInfo(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,FInternetAddr & Destination,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574232)

<a id="sym-1574297"></a>

## FSocketBSD::ReleaseNativeSocket

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 125 · prototype

```
UPTRINT FSocketBSD::ReleaseNativeSocket()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574220)

<a id="sym-1574298"></a>

## FSocketBSD::SetIPv6Only

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 127 · prototype

```
bool FSocketBSD::SetIPv6Only(bool bIPv6Only)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574256)

<a id="sym-1574299"></a>

## FSocketBSD::HasState

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 132 · prototype

```
ESocketBSDReturn FSocketBSD::HasState(ESocketBSDParam State,FTimespan WaitTime=FTimespan::Zero ())
```

[Разбор связанной реализации](symbols-1575.md#sym-1574257)

Комментарий исходника

```
This is generally select(), but makes it easier for platforms without select to replace it.
```

<a id="sym-1574300"></a>

## FSocketBSD::UpdateActivity

Source/Runtime/Sockets/Private/BSDSockets/SocketsBSD.h, строка 135 · function

```
void FSocketBSD::UpdateActivity()
```

AST · строки 135–138

```
137 Записывает в LastActivityTime значение FPlatformTime::Seconds()
```

<a id="sym-1574301"></a>

## FInternetAddrBSDIOS::FInternetAddrBSDIOS

Source/Runtime/Sockets/Private/IOS/IPAddressBSDIOS.h, строка 16 · function

```
FInternetAddrBSDIOS::FInternetAddrBSDIOS(FSocketSubsystemBSD * InSocketSubsystem,FName RequestedProtocol=NAME_None)
```

AST · строки 16–19

```
16 Инициализирует — : FInternetAddrBSD(InSocketSubsystem, RequestedProtocol)
18 Пустое тело функции.
```

<a id="sym-1574302"></a>

## FInternetAddrBSDIOS::SetIPv6BroadcastAddress

Source/Runtime/Sockets/Private/IOS/IPAddressBSDIOS.h, строка 22 · function

```
void FInternetAddrBSDIOS::SetIPv6BroadcastAddress()
```

AST · строки 22–64

```
24 Объявляет — FSocketSubsystemIOS* SocketSubsystemIOS = static_cast<FSocketSubsystemIOS*>(SocketSubsystem);
25 Если (SocketSubsystemIOS)
27   Объявляет — TSharedPtr<FInternetAddrBSDIOS> MultiCastAddr = StaticCastSharedPtr<FInternetAddrBSDIOS>(SocketSubsystemIOS->GetAddressFromString(TEXT("ff02::1")));
28   Если (!MultiCastAddr.IsValid())
30     Вызывает UE_LOGF(LogSockets, Warning, "Could not resolve the broadcast address for iOS, this address will just be blank")
32   Иначе
35     Вызывает SetRawIp(MultiCastAddr->GetRawIp())
40     Объявляет — TArray<TSharedRef<FInternetAddr>> BindingAddresses = SocketSubsystemIOS->GetLocalBindAddresses();
41     Если (BindingAddresses.Num() > 0)
43       Перебор — for (const auto& BindAddress : BindingAddresses)
45         Если (BindAddress->GetProtocolType() == FNetworkProtocolTypes::IPv6)
47           Объявляет — uint32 ScopeId = StaticCastSharedRef<FInternetAddrBSDIOS>(BindAddress)->GetScopeId();
48           Вызывает SetScopeId(ScopeId)
49           Выходит из ближайшего цикла или switch — break;
53     Иначе
55       Вызывает UE_LOGF(LogSockets, Warning, "Could not get binding addresses to set the internal scope id for the broadcast address")
59 Иначе
61   Вызывает UE_LOGF(LogSockets, Warning, "Could not get the socketsubsystem for querying the scope id of the broadcast address")
63 Вызывает SetPort(0)
```

<a id="sym-1574303"></a>

## FSocketSubsystemIOS::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 13 · function

```
class:FSocketBSD * FSocketSubsystemIOS::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

AST · строки 13–17

```
15 Вызывает UE_LOGF(LogIOS, Log, " FSocketSubsystemIOS::InternalBSDSocketFactory")
16 Возвращает new FSocketBSDIOS(Socket, SocketType, SocketDescription, SocketProtocol, this)
```

<a id="sym-1574304"></a>

## CreateSocketSubsystem

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 19 · function

```
FName CreateSocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 19–35

```
21 Объявляет — FName SubsystemName("IOS");
23 Объявляет — FSocketSubsystemIOS* SocketSubsystem = FSocketSubsystemIOS::Create();
24 Объявляет — FString Error;
25 Если (SocketSubsystem->Init(Error))
27   Вызывает SocketSubsystemModule.RegisterSocketSubsystem(SubsystemName, SocketSubsystem)
28   Возвращает SubsystemName
30 Иначе
32   Вызывает FSocketSubsystemIOS::Destroy()
33   Возвращает NAME_None
```

<a id="sym-1574305"></a>

## DestroySocketSubsystem

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 37 · function

```
void DestroySocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 37–41

```
39 Вызывает SocketSubsystemModule.UnregisterSocketSubsystem(FName("IOS"))
40 Вызывает FSocketSubsystemIOS::Destroy()
```

<a id="sym-1574306"></a>

## FSocketSubsystemIOS::Create

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 43 · function

```
FSocketSubsystemIOS * FSocketSubsystemIOS::Create()
```

AST · строки 43–51

```
45 Если (SocketSingleton == NULL)
47   Записывает в SocketSingleton значение new FSocketSubsystemIOS()
50 Возвращает SocketSingleton
```

<a id="sym-1574307"></a>

## FSocketSubsystemIOS::Destroy

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 53 · function

```
void FSocketSubsystemIOS::Destroy()
```

AST · строки 53–61

```
55 Если (SocketSingleton != NULL)
57   Вызывает SocketSingleton->Shutdown()
58   Операция — delete SocketSingleton
59   Записывает в SocketSingleton значение NULL
```

<a id="sym-1574308"></a>

## FSocketSubsystemIOS::Init

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 63 · function

```
bool FSocketSubsystemIOS::Init(FString & Error)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-1574309"></a>

## FSocketSubsystemIOS::Shutdown

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 68 · function

```
void FSocketSubsystemIOS::Shutdown(void)
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1574310"></a>

## FSocketSubsystemIOS::HasNetworkDevice

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 73 · function

```
bool FSocketSubsystemIOS::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-1574311"></a>

## FSocketSubsystemIOS::CreateSocket

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 78 · function

```
FSocket * FSocketSubsystemIOS::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

AST · строки 78–90

```
80 Объявляет — FSocketBSD* NewSocket = (FSocketBSD*)FSocketSubsystemBSD::CreateSocket(SocketType, SocketDescription, ProtocolType);
81 Если (NewSocket)
83   Вызывает NewSocket->SetIPv6Only(false)
86   Объявляет — int bAllow = 1;
87   Вызывает setsockopt(NewSocket->GetNativeSocket(), SOL_SOCKET, SO_NOSIGPIPE, &bAllow, sizeof(bAllow))
89 Возвращает NewSocket
```

<a id="sym-1574312"></a>

## FSortedPriorityAddresses::FSortedPriorityAddresses

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 105 · function

```
FSortedPriorityAddresses::FSortedPriorityAddresses(FSocketSubsystemIOS * SocketSub)
```

AST · строки 105–109

```
105 Инициализирует — : Priority(EAdapterPriorityValues::None)
108 Записывает в Address значение StaticCastSharedRef<FInternetAddrBSDIOS>(SocketSub->CreateInternetAddr())
```

<a id="sym-1574313"></a>

## FSortedPriorityAddresses::operator <

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 115 · function

```
bool FSortedPriorityAddresses::operator <(const FSortedPriorityAddresses & Other) const
```

Результат определяет оператор < для левого операнда Priority и правого операнда Other.Priority.

AST · строки 115–119

```
118 Возвращает Priority < Other.Priority
```

<a id="sym-1574314"></a>

## FSortedPriorityAddresses::ToString

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 121 · function

```
FString FSortedPriorityAddresses::ToString() const
```

AST · строки 121–145

```
123 Объявляет — FString AdapterPriorityValue;
124 Выбор ветви — switch (Priority)
126   Ветка default
127   Ветка EAdapterPriorityValues::None
128     Записывает в AdapterPriorityValue значение TEXT("Invalid/Any")
129     Выходит из ближайшего цикла или switch — break;
130   Ветка EAdapterPriorityValues::IPv6Wifi
131     Записывает в AdapterPriorityValue значение TEXT("IPv6 Wifi")
132     Выходит из ближайшего цикла или switch — break;
133   Ветка EAdapterPriorityValues::IPv6Cell
134     Записывает в AdapterPriorityValue значение TEXT("IPv6 Cell")
135     Выходит из ближайшего цикла или switch — break;
136   Ветка EAdapterPriorityValues::IPv4Wifi
137     Записывает в AdapterPriorityValue значение TEXT("IPv4 Wifi")
138     Выходит из ближайшего цикла или switch — break;
139   Ветка EAdapterPriorityValues::IPv4Cell
140     Записывает в AdapterPriorityValue значение TEXT("IPv4 Cell")
141     Выходит из ближайшего цикла или switch — break;
144 Возвращает FString::Printf(TEXT("%s [Interface: %s] %s (%d)"), *Address->ToString(true), *InterfaceName, *AdapterPriorityValue, (int32)Priority)
```

<a id="sym-1574315"></a>

## FSocketSubsystemIOS::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 148 · function

```
bool FSocketSubsystemIOS::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

AST · строки 148–228

```
152 Объявляет — TArray<FSortedPriorityAddresses> SortedAddresses;
155 Вызывает SortedAddresses.Reserve(12)
158 Объявляет — ifaddrs* Interfaces = nullptr;
159 Если (getifaddrs(&Interfaces) == 0)
162   Цикл — for (ifaddrs* Travel = Interfaces; Travel != nullptr; Travel = Travel->ifa_next)
165     Если (Travel->ifa_addr == nullptr || (Travel->ifa_flags & (IFF_LOOPBACK)) != 0 || (Travel->ifa_flags & (IFF_RUNNING | IFF_UP)) == 0)
167       Переходит к следующей итерации — continue;
171     Объявляет — bool bIsWifi = strncmp(Travel->ifa_name, "en", 2) == 0;
172     Объявляет — bool bIsMobile = strncmp(Travel->ifa_name, "pdp_ip", 6) == 0;
173     Если (!bIsWifi && !bIsMobile)
175       Переходит к следующей итерации — continue;
179     Объявляет — FSortedPriorityAddresses NewAddress(this);
180     Объявляет — sockaddr_storage* AddrData = reinterpret_cast<sockaddr_storage*>(Travel->ifa_addr);
183     Вызывает NewAddress.Address->SetIp(*AddrData)
185     Вызывает NewAddress.Address->SetScopeId(ntohl(if_nametoindex(Travel->ifa_name)))
188     Если (NewAddress.Address->IsValid())
191       Если (Travel->ifa_addr->sa_family == AF_INET6)
193         Записывает в NewAddress.Priority значение (bIsWifi) ? EAdapterPriorityValues::IPv6Wifi : EAdapterPriorityValues::IPv6Cell
196       Иначе
196         Если (Travel->ifa_addr->sa_family == AF_INET)
198           Записывает в NewAddress.Priority значение (bIsWifi) ? EAdapterPriorityValues::IPv4Wifi : EAdapterPriorityValues::IPv4Cell
201         Иначе
203           Переходит к следующей итерации — continue;
206       Записывает в NewAddress.InterfaceName значение ANSI_TO_TCHAR(Travel->ifa_name)
207       Вызывает UE_LOGF(LogIOS, Verbose, "Added address %ls with interface %ls", *NewAddress.ToString(), *NewAddress.InterfaceName)
208       Вызывает SortedAddresses.Add(NewAddress)
213   Вызывает freeifaddrs(Interfaces)
216   Вызывает SortedAddresses.Sort()
219   Перебор — for (const auto& AddressInterface : SortedAddresses)
221     Вызывает UE_LOGF(LogIOS, Verbose, "Ordered Address: %ls", *AddressInterface.ToString())
222     Вызывает OutAddresses.Add(AddressInterface.Address)
225   Возвращает OutAddresses.Num() > 0
227 Возвращает false
```

<a id="sym-1574316"></a>

## FSocketSubsystemIOS::GetLocalBindAddresses

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 230 · function

```
TArray<TSharedRef<FInternetAddr>> FSocketSubsystemIOS::GetLocalBindAddresses()
```

AST · строки 230–262

```
232 Объявляет — TArray<TSharedRef<FInternetAddr>> BindingAddresses = FSocketSubsystemBSD::GetLocalBindAddresses();
234 Объявляет — uint32 AdapterScopeId = 0;
235 Объявляет — TSharedRef<FInternetAddr> MultihomeAddr = CreateInternetAddr();
236 Если (!GetMultihomeAddress(MultihomeAddr))
238   Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
239   Если (GetLocalAdapterAddresses(AdapterAddresses))
241     Записывает в AdapterScopeId значение StaticCastSharedPtr<FInternetAddrBSDIOS>(AdapterAddresses[0])->GetScopeId()
243   Иначе
245     Вызывает UE_LOGF(LogIOS, Warning, "Unable to grab the local adapters on this device in order to write scope id on binding addreesses!")
248 Иначе
250   Записывает в AdapterScopeId значение StaticCastSharedRef<FInternetAddrBSDIOS>(MultihomeAddr)->GetScopeId()
253 Вызывает UE_LOGF(LogIOS, Verbose, "Using scope id %u for binding addresses", AdapterScopeId)
256 Перебор — for (auto& BindAddress : BindingAddresses)
258   Вызывает StaticCastSharedRef<FInternetAddrBSDIOS>(BindAddress)->SetScopeId(AdapterScopeId)
261 Возвращает BindingAddresses
```

<a id="sym-1574317"></a>

## FSocketSubsystemIOS::CreateInternetAddr

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 264 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemIOS::CreateInternetAddr()
```

AST · строки 264–267

```
266 Возвращает MakeShareable(new FInternetAddrBSDIOS(this))
```

<a id="sym-1574318"></a>

## FSocketSubsystemIOS::CreateInternetAddr

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.cpp, строка 269 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemIOS::CreateInternetAddr(const FName RequiredProtocol)
```

AST · строки 269–272

```
271 Возвращает MakeShareable(new FInternetAddrBSDIOS(this, RequiredProtocol))
```

<a id="sym-1574319"></a>

## FSocketSubsystemIOS::Create

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 29 · prototype

```
FSocketSubsystemIOS * FSocketSubsystemIOS::Create()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574306)

Комментарий исходника

```
Singleton interface for this subsystem 
@return the only instance of this subsystem
```

<a id="sym-1574320"></a>

## FSocketSubsystemIOS::Destroy

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 34 · prototype

```
void FSocketSubsystemIOS::Destroy()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574307)

Комментарий исходника

```
Performs iOS specific socket clean up
```

<a id="sym-1574321"></a>

## FSocketSubsystemIOS::GetDefaultSocketProtocolFamily

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 37 · function

```
FName FSocketSubsystemIOS::GetDefaultSocketProtocolFamily() const
```

AST · строки 37–40

```
39 Возвращает FNetworkProtocolTypes::IPv6
```

<a id="sym-1574322"></a>

## FSocketSubsystemIOS::FSocketSubsystemIOS

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 44 · function

```
FSocketSubsystemIOS::FSocketSubsystemIOS()
```

AST · строки 44–47

```
45 Инициализирует — : bTriedToInit(false)
46 Пустое тело функции.
```

<a id="sym-1574323"></a>

## FSocketSubsystemIOS::~FSocketSubsystemIOS

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 49 · function

```
FSocketSubsystemIOS::~FSocketSubsystemIOS()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1574324"></a>

## FSocketSubsystemIOS::Init

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 53 · prototype

```
bool FSocketSubsystemIOS::Init(FString & Error)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574308)

<a id="sym-1574325"></a>

## FSocketSubsystemIOS::Shutdown

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 54 · prototype

```
void FSocketSubsystemIOS::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1574326"></a>

## FSocketSubsystemIOS::HasNetworkDevice

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 55 · prototype

```
bool FSocketSubsystemIOS::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574310)

<a id="sym-1574327"></a>

## FSocketSubsystemIOS::CreateSocket

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 56 · prototype

```
FSocket * FSocketSubsystemIOS::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574311)

<a id="sym-1574328"></a>

## FSocketSubsystemIOS::CreateInternetAddr

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 57 · prototype

```
TSharedRef<FInternetAddr> FSocketSubsystemIOS::CreateInternetAddr()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574317)

<a id="sym-1574329"></a>

## FSocketSubsystemIOS::CreateInternetAddr

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 58 · prototype

```
TSharedRef<FInternetAddr> FSocketSubsystemIOS::CreateInternetAddr(const FName RequiredProtocol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574318)

<a id="sym-1574330"></a>

## FSocketSubsystemIOS::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 59 · prototype

```
bool FSocketSubsystemIOS::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574315)

<a id="sym-1574331"></a>

## FSocketSubsystemIOS::GetLocalBindAddresses

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 60 · prototype

```
TArray<TSharedRef<FInternetAddr>> FSocketSubsystemIOS::GetLocalBindAddresses()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574316)

<a id="sym-1574332"></a>

## FSocketSubsystemIOS::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/IOS/SocketSubsystemIOS.h, строка 61 · prototype

```
class:FSocketBSD * FSocketSubsystemIOS::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574303)

<a id="sym-1574333"></a>

## FSocketBSDIOS::FSocketBSDIOS

Source/Runtime/Sockets/Private/IOS/SocketsBSDIOS.h, строка 21 · function

```
FSocketBSDIOS::FSocketBSDIOS(SOCKET InSocket,ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol,ISocketSubsystem * InSubsystem)
```

AST · строки 21–24

```
22 Инициализирует — :FSocketBSD(InSocket, InSocketType, InSocketDescription, InSocketProtocol, InSubsystem)
23 Пустое тело функции.
```

<a id="sym-1574334"></a>

## FSocketBSDIOS::~FSocketBSDIOS

Source/Runtime/Sockets/Private/IOS/SocketsBSDIOS.h, строка 26 · function

```
FSocketBSDIOS::~FSocketBSDIOS()
```

Передаёт управление FSocketBSD::Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FSocketBSD::Close()
```

<a id="sym-1574335"></a>

## FSocketBSDIOS::JoinMulticastGroup

Source/Runtime/Sockets/Private/IOS/SocketsBSDIOS.h, строка 31 · function

```
bool FSocketBSDIOS::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 31–41

```
33 Объявляет — const FInternetAddrBSDIOS& IOSInterfaceAddr = static_cast<const FInternetAddrBSDIOS&>(InterfaceAddress);
35 Если (GroupAddress.GetProtocolType() == FNetworkProtocolTypes::IPv6 && IOSInterfaceAddr.GetScopeId() == 0)
37   Возвращает FSocketBSD::JoinMulticastGroup(GroupAddress)
40 Возвращает FSocketBSD::JoinMulticastGroup(GroupAddress, InterfaceAddress)
```

<a id="sym-1574336"></a>

## FSocketBSDIOS::LeaveMulticastGroup

Source/Runtime/Sockets/Private/IOS/SocketsBSDIOS.h, строка 43 · function

```
bool FSocketBSDIOS::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 43–52

```
45 Объявляет — const FInternetAddrBSDIOS& IOSInterfaceAddr = static_cast<const FInternetAddrBSDIOS&>(InterfaceAddress);
46 Если (GroupAddress.GetProtocolType() == FNetworkProtocolTypes::IPv6 && IOSInterfaceAddr.GetScopeId() == 0)
48   Возвращает FSocketBSD::LeaveMulticastGroup(GroupAddress)
51 Возвращает FSocketBSD::LeaveMulticastGroup(GroupAddress, InterfaceAddress)
```

<a id="sym-1574337"></a>

## FInternetAddr::DumpAddrData

Source/Runtime/Sockets/Private/IPAddress.cpp, строка 8 · function

```
void FInternetAddr::DumpAddrData() const
```

AST · строки 8–11

```
10 Вызывает UE_LOGF(LogSockets, Log, "Dumping Addr Data : Addr = %ls Protocol = %ls Port = %i PlatformPort = %i", *ToString(true), *GetProtocolType().ToString(), GetPort(), GetPlatformPort())
```

<a id="sym-1574338"></a>

## FResolveInfoCached::FResolveInfoCached

Source/Runtime/Sockets/Private/IPAddress.cpp, строка 18 · function

```
FResolveInfoCached::FResolveInfoCached(const FInternetAddr & InAddr)
```

AST · строки 18–21

```
20 Записывает в Addr значение InAddr.Clone()
```

<a id="sym-1574339"></a>

## FResolveInfoAsync::FResolveInfoAsync

Source/Runtime/Sockets/Private/IPAddress.cpp, строка 28 · function

```
FResolveInfoAsync::FResolveInfoAsync(const ANSICHAR * InHostName)
```

AST · строки 28–34

```
28 Инициализирует — : ErrorCode(SE_NO_ERROR), bShouldAbandon(false), AsyncTask(this)
33 Вызывает FCStringAnsi::Strncpy(HostName,InHostName,256)
```

<a id="sym-1574340"></a>

## FResolveInfoAsync::DoWork

Source/Runtime/Sockets/Private/IPAddress.cpp, строка 39 · function

```
void FResolveInfoAsync::DoWork()
```

AST · строки 39–77

```
41 Объявляет — int32 AttemptCount = 0;
43 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
46 Тело цикла — do
48   Объявляет — FAddressInfoResult GAIResults = SocketSubsystem->GetAddressInfo(ANSI_TO_TCHAR(HostName), nullptr, EAddressInfoFlags::Default, NAME_None);
49   Записывает в ErrorCode значение GAIResults.ReturnCode
50   Если (ErrorCode != SE_NO_ERROR)
52     Если (ErrorCode == SE_HOST_NOT_FOUND || ErrorCode == SE_NO_DATA || ErrorCode == SE_ETIMEDOUT)
55       Записывает в AttemptCount значение 3
58   Иначе
58     Если (GAIResults.Results.Num() > 0)
62       Записывает в Addr значение GAIResults.Results[0].Address
65       Вызывает SocketSubsystem->AddHostNameToCache(HostName, Addr)
67       Завершает вызов без значения
69     Иначе
71       Записывает в ErrorCode значение SE_NO_DATA
74   Операция — AttemptCount++
46 Условие продолжения — (ErrorCode != SE_NO_ERROR && AttemptCount < 3 && bShouldAbandon == false)
```

<a id="sym-1574341"></a>

## CreateSocketSubsystem

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 13 · function

```
FName CreateSocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 13–29

```
15 Объявляет — FName SubsystemName("MAC");
17 Объявляет — FSocketSubsystemMac* SocketSubsystem = FSocketSubsystemMac::Create();
18 Объявляет — FString Error;
19 Если (SocketSubsystem->Init(Error))
21   Вызывает SocketSubsystemModule.RegisterSocketSubsystem(SubsystemName, SocketSubsystem)
22   Возвращает SubsystemName
24 Иначе
26   Вызывает FSocketSubsystemMac::Destroy()
27   Возвращает NAME_None
```

<a id="sym-1574342"></a>

## DestroySocketSubsystem

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 31 · function

```
void DestroySocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 31–35

```
33 Вызывает SocketSubsystemModule.UnregisterSocketSubsystem(FName("MAC"))
34 Вызывает FSocketSubsystemMac::Destroy()
```

<a id="sym-1574343"></a>

## FSocketSubsystemMac::Create

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 37 · function

```
FSocketSubsystemMac * FSocketSubsystemMac::Create()
```

AST · строки 37–45

```
39 Если (SocketSingleton == NULL)
41   Записывает в SocketSingleton значение new FSocketSubsystemMac()
44 Возвращает SocketSingleton
```

<a id="sym-1574344"></a>

## FSocketSubsystemMac::Destroy

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 47 · function

```
void FSocketSubsystemMac::Destroy()
```

AST · строки 47–55

```
49 Если (SocketSingleton != NULL)
51   Вызывает SocketSingleton->Shutdown()
52   Операция — delete SocketSingleton
53   Записывает в SocketSingleton значение NULL
```

<a id="sym-1574345"></a>

## FSocketSubsystemMac::Init

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 57 · function

```
bool FSocketSubsystemMac::Init(FString & Error)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-1574346"></a>

## FSocketSubsystemMac::Shutdown

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 62 · function

```
void FSocketSubsystemMac::Shutdown(void)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1574347"></a>

## FSocketSubsystemMac::HasNetworkDevice

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 67 · function

```
bool FSocketSubsystemMac::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-1574348"></a>

## FSocketSubsystemMac::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 72 · function

```
class:FSocketBSD * FSocketSubsystemMac::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

AST · строки 72–83

```
75 Объявляет — FSocketMac* MacSock = new FSocketMac(Socket, SocketType, SocketDescription, SocketProtocol, this);
76 Если (MacSock)
79   Объявляет — int bAllow = 1;
80   Вызывает setsockopt(Socket, SOL_SOCKET, SO_NOSIGPIPE, &bAllow, sizeof(bAllow))
82 Возвращает MacSock
```

<a id="sym-1574349"></a>

## FSocketSubsystemMac::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.cpp, строка 85 · function

```
bool FSocketSubsystemMac::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

AST · строки 85–127

```
87 Объявляет — ifaddrs* Interfaces = NULL;
88 Объявляет — int InterfaceQueryRet = getifaddrs(&Interfaces);
89 Вызывает UE_LOGF(LogSockets, Verbose, "Querying net interfaces returned: %d", InterfaceQueryRet)
90 Объявляет — const bool bDisableIPv6 = CVarDisableIPv6.GetValueOnAnyThread() == 1;
91 Если (InterfaceQueryRet == 0)
94   Цикл — for (ifaddrs* Travel = Interfaces; Travel != NULL; Travel = Travel->ifa_next)
97     Если (Travel->ifa_addr == NULL)
99       Переходит к следующей итерации — continue;
102     Объявляет — uint16 AddrFamily = Travel->ifa_addr->sa_family;
104     Если ((Travel->ifa_flags & IFF_UP) != 0 && (Travel->ifa_flags & IFF_LOOPBACK) == 0 && (AddrFamily == AF_INET || (!bDisableIPv6 && AddrFamily == AF_INET6)))
108       Объявляет — TSharedRef<FInternetAddrBSD> NewAddress = MakeShareable(new FInternetAddrBSD(this));
109       Вызывает NewAddress->SetIp(*((sockaddr_storage*)Travel->ifa_addr))
110       Объявляет — uint32 AddressInterface = ntohl(if_nametoindex(Travel->ifa_name));
112       Вызывает NewAddress->SetScopeId(AddressInterface)
113       Вызывает OutAddresses.Add(NewAddress)
114       Вызывает UE_LOGF(LogSockets, Verbose, "Added address %ls on interface %d", *(NewAddress->ToString(false)), AddressInterface)
118   Вызывает freeifaddrs(Interfaces)
120 Иначе
122   Вызывает UE_LOGF(LogSockets, Warning, "getifaddrs returned result %d", InterfaceQueryRet)
123   Возвращает false
126 Возвращает (OutAddresses.Num() > 0)
```

<a id="sym-1574350"></a>

## FSocketSubsystemMac::Destroy

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 34 · prototype

```
void FSocketSubsystemMac::Destroy()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574344)

Комментарий исходника

```
Performs Mac specific socket clean up
```

<a id="sym-1574351"></a>

## FSocketSubsystemMac::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 39 · prototype

```
class:FSocketBSD * FSocketSubsystemMac::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574348)

Комментарий исходника

```
Allows a subsystem subclass to create a FSocketBSD sub class
```

<a id="sym-1574352"></a>

## FSocketSubsystemMac::FSocketSubsystemMac

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 43 · function

```
FSocketSubsystemMac::FSocketSubsystemMac()
```

AST · строки 43–46

```
44 Инициализирует — : bTriedToInit(false)
45 Пустое тело функции.
```

<a id="sym-1574353"></a>

## FSocketSubsystemMac::~FSocketSubsystemMac

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 48 · function

```
FSocketSubsystemMac::~FSocketSubsystemMac()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1574354"></a>

## FSocketSubsystemMac::Init

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 59 · prototype

```
bool FSocketSubsystemMac::Init(FString & Error)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574345)

Комментарий исходника

```
Does Mac platform initialization of the sockets library

@param Error a string that is filled with error information

@return true if initialized ok, false otherwise
```

<a id="sym-1574355"></a>

## FSocketSubsystemMac::Shutdown

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 64 · prototype

```
void FSocketSubsystemMac::Shutdown()
```

Комментарий исходника

```
Performs platform specific socket clean up
```

<a id="sym-1574356"></a>

## FSocketSubsystemMac::HasNetworkDevice

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 69 · prototype

```
bool FSocketSubsystemMac::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574347)

Комментарий исходника

```
@return Whether the machine has a properly configured network device or not
```

<a id="sym-1574357"></a>

## FSocketSubsystemMac::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 71 · prototype

```
bool FSocketSubsystemMac::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574349)

<a id="sym-1574358"></a>

## FSocketMac::FSocketMac

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 88 · function

```
FSocketMac::FSocketMac(SOCKET InSocket,ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol,ISocketSubsystem * InSubsystem)
```

AST · строки 88–91

```
89 Инициализирует — : FSocketBSD(InSocket, InSocketType, InSocketDescription, InSocketProtocol, InSubsystem)
90 Пустое тело функции.
```

<a id="sym-1574359"></a>

## FSocketMac::~FSocketMac

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 93 · function

```
FSocketMac::~FSocketMac()
```

Передаёт управление FSocketMac::Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FSocketMac::Close()
```

<a id="sym-1574360"></a>

## FSocketMac::SetReuseAddr

Source/Runtime/Sockets/Private/Mac/SocketSubsystemMac.h, строка 98 · function

```
bool FSocketMac::SetReuseAddr(bool bAllowReuse)
```

AST · строки 98–102

```
100 Объявляет — int Param = bAllowReuse ? 1 : 0;
101 Возвращает (setsockopt(Socket,SOL_SOCKET,SO_REUSEADDR,(char*)&Param,sizeof(Param)) == 0) && (setsockopt(Socket,SOL_SOCKET,SO_REUSEPORT,(char*)&Param,sizeof(Param)) == 0)
```

<a id="sym-1574361"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Sockets/Private/MultichannelTcpGlobals.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMultichannelTCP)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1574362"></a>

## FSimpleAbstractSocket_FSocket::Receive

Source/Runtime/Sockets/Private/NetworkMessage.cpp, строка 8 · function

```
bool FSimpleAbstractSocket_FSocket::Receive(uint8 * Results,int32 Size) const
```

AST · строки 8–32

```
10 Объявляет — int32 Offset = 0;
12 Если (Size < 0)
14   Возвращает false
17 Цикл с условием — while (Size > 0)
19   Объявляет — int32 NumRead = 0;
20   Вызывает Socket->Recv(Results + Offset, Size, NumRead)
21   Вызывает check(NumRead <= Size)
23   Если (NumRead <= 0)
25     Возвращает false
28   Обновляет Offset операцией += с NumRead
29   Обновляет Size операцией -= с NumRead
31 Возвращает true
```

<a id="sym-1574363"></a>

## FSimpleAbstractSocket_FSocket::Send

Source/Runtime/Sockets/Private/NetworkMessage.cpp, строка 34 · function

```
bool FSimpleAbstractSocket_FSocket::Send(const uint8 * Buffer,int32 Size) const
```

AST · строки 34–49

```
36 Цикл с условием — while (Size > 0)
38   Объявляет — int32 BytesSent = 0;
39   Если (!Socket->Send(Buffer, Size, BytesSent))
41     Возвращает false
44   Обновляет Size операцией -= с BytesSent
45   Обновляет Buffer операцией += с BytesSent
48 Возвращает true
```

<a id="sym-1574364"></a>

## FSimpleAbstractSocket_FMultichannelTCPSocket::Receive

Source/Runtime/Sockets/Private/NetworkMessage.cpp, строка 51 · function

```
bool FSimpleAbstractSocket_FMultichannelTCPSocket::Receive(uint8 * Results,int32 Size) const
```

AST · строки 51–61

```
53 Объявляет — int32 NumRead = Socket->BlockingReceive(Results, Size, ReceiveChannel);
55 Вызывает check(NumRead <= Size)
56 Если (NumRead <= 0)
58   Возвращает false
60 Возвращает true
```

<a id="sym-1574365"></a>

## FSimpleAbstractSocket_FMultichannelTCPSocket::Send

Source/Runtime/Sockets/Private/NetworkMessage.cpp, строка 63 · function

```
bool FSimpleAbstractSocket_FMultichannelTCPSocket::Send(const uint8 * Buffer,int32 Size) const
```

AST · строки 63–67

```
65 Вызывает Socket->Send(Buffer, Size, SendChannel)
66 Возвращает true
```

<a id="sym-1574366"></a>

## FNFSMessageHeader::WrapAndSendPayload

Source/Runtime/Sockets/Private/NetworkMessage.cpp, строка 69 · function

```
bool FNFSMessageHeader::WrapAndSendPayload(const TArray<uint8> & Payload,const FSimpleAbstractSocket & Socket)
```

AST · строки 69–88

```
72 Объявляет — FNFSMessageHeader Header(Socket, Payload);
75 Объявляет — FBufferArchive Ar;
76 Операция — Ar << Header
79 Вызывает Ar.Append(Payload)
82 Если (!Socket.Send(Ar.GetData(), Ar.Num()))
84   Вызывает UE_LOGF(LogSockets, Error, "Unable to send.")
85   Возвращает false
87 Возвращает true
```

<a id="sym-1574367"></a>

## FNFSMessageHeader::ReceivePayload

Source/Runtime/Sockets/Private/NetworkMessage.cpp, строка 90 · function

```
bool FNFSMessageHeader::ReceivePayload(FArrayReader & OutPayload,const FSimpleAbstractSocket & Socket)
```

AST · строки 90–146

```
93 Объявляет — TArray<uint8> HeaderBytes;
94 Объявляет — int32 Size = sizeof(FNFSMessageHeader);
95 Вызывает HeaderBytes.AddZeroed(Size)
97 Если (!Socket.Receive(HeaderBytes.GetData(), Size))
99   Вызывает UE_LOGF(LogSockets, Error, "Unable to read full network header")
100   Возвращает false
104 Объявляет — FMemoryReader Reader(HeaderBytes);
105 Объявляет — FNFSMessageHeader Header(Socket);
106 Операция — Reader << Header
109 Если (Header.Magic != Socket.GetMagic())
111   Вызывает UE_LOGF(LogSockets, Error, "Bad network header magic")
112   Возвращает false
114 Если (!Header.PayloadSize)
116   Вызывает UE_LOGF(LogSockets, Error, "Empty payload")
117   Возвращает false
121 Вызывает OutPayload.SetByteSwapping(Reader.ForceByteSwapping())
124 Объявляет — int32 PayloadOffset = OutPayload.AddUninitialized(Header.PayloadSize);
127 Вызывает OutPayload.Seek(PayloadOffset)
130 Если (!Socket.Receive(OutPayload.GetData() + PayloadOffset, Header.PayloadSize))
132   Вызывает UE_LOGF(LogSockets, Error, "Unable to read full payload")
133   Возвращает false
137 Объявляет — uint32 ActualPayloadCrc = FCrc::MemCrc_DEPRECATED(OutPayload.GetData() + PayloadOffset, Header.PayloadSize);
138 Если (Header.PayloadCrc != ActualPayloadCrc)
140   Вызывает UE_LOGF(LogSockets, Error, "Payload Crc failure.")
141   Возвращает false
145 Возвращает true
```

<a id="sym-1574368"></a>

## FNFSMessageHeader::SendPayloadAndReceiveResponse

Source/Runtime/Sockets/Private/NetworkMessage.cpp, строка 148 · function

```
bool FNFSMessageHeader::SendPayloadAndReceiveResponse(const TArray<uint8> & Payload,FArrayReader & Response,const FSimpleAbstractSocket & Socket)
```

AST · строки 148–159

```
152 Если (WrapAndSendPayload(Payload, Socket) == false)
154   Возвращает false
158 Возвращает ReceivePayload(Response, Socket)
```

<a id="sym-1574369"></a>

## FServerTOC::~FServerTOC

Source/Runtime/Sockets/Private/ServerTOC.cpp, строка 5 · function

```
FServerTOC::~FServerTOC()
```

AST · строки 5–12

```
7 Цикл — for (TMap<FString, FDirectory*>::TIterator DirIt(Directories); DirIt; ++DirIt)
9   Операция — delete DirIt.Value()
11 Вызывает Directories.Empty()
```

<a id="sym-1574370"></a>

## FServerTOC::AddFileOrDirectory

Source/Runtime/Sockets/Private/ServerTOC.cpp, строка 14 · function

```
void FServerTOC::AddFileOrDirectory(const FString & Filename,const FDateTime & Timestamp)
```

AST · строки 14–35

```
17 Объявляет — const FString Path = FPaths::GetPath(Filename);
18 Объявляет — FDirectory* ServerPathDirectory = FindDirectory(Path);
19 Если (ServerPathDirectory == NULL)
21   Записывает в ServerPathDirectory значение new FDirectory()
22   Вызывает Directories.Add(Path, ServerPathDirectory)
25 Если (Timestamp == 0)
27   Объявляет — FDirectory* ServerFilenameDirectory = FindDirectory(Filename);
28   Если (ServerFilenameDirectory == NULL)
30     Вызывает Directories.Add(Filename, new FDirectory())
34 Вызывает ServerPathDirectory->Add(Filename, Timestamp)
```

<a id="sym-1574371"></a>

## FServerTOC::RemoveFileOrDirectory

Source/Runtime/Sockets/Private/ServerTOC.cpp, строка 37 · function

```
int32 FServerTOC::RemoveFileOrDirectory(const FString & Filename)
```

AST · строки 37–46

```
39 Объявляет — const FString Path = FPaths::GetPath( Filename );
40 Объявляет — FDirectory* ServerPathDirectory = FindDirectory(Path);
41 Если ( ServerPathDirectory != NULL )
43   Возвращает ServerPathDirectory->Remove(Filename)
45 Возвращает 0
```

<a id="sym-1574372"></a>

## FServerTOC::FindFile

Source/Runtime/Sockets/Private/ServerTOC.cpp, строка 49 · function

```
const FDateTime * FServerTOC::FindFile(const FString & Filename) const
```

AST · строки 49–62

```
51 Объявляет — const FDateTime* Result = NULL;
53 Объявляет — const FString Path = FPaths::GetPath(Filename);
54 Объявляет — const FDirectory*const* FoundDirectory = Directories.Find(Path);
55 Если (FoundDirectory != NULL)
58   Объявляет — const FDirectory* Directory = *FoundDirectory;
59   Записывает в Result значение Directory->Find(Filename)
61 Возвращает Result
```

<a id="sym-1574373"></a>

## FServerTOC::FindDirectory

Source/Runtime/Sockets/Private/ServerTOC.cpp, строка 64 · function

```
FServerTOC::FDirectory * FServerTOC::FindDirectory(const FString & Directory)
```

AST · строки 64–75

```
66 Объявляет — FDirectory** FoundDirectory = Directories.Find(Directory);
67 Если (FoundDirectory != NULL)
69   Возвращает *FoundDirectory
71 Иначе
73   Возвращает NULL
```

<a id="sym-1574374"></a>

## FServerTOC::FindDirectory

Source/Runtime/Sockets/Private/ServerTOC.cpp, строка 77 · function

```
const FServerTOC::FDirectory * FServerTOC::FindDirectory(const FString & Directory) const
```

AST · строки 77–88

```
79 Объявляет — const FDirectory*const* FoundDirectory = Directories.Find(Directory);
80 Если (FoundDirectory != NULL)
82   Возвращает *FoundDirectory
84 Иначе
86   Возвращает NULL
```

<a id="sym-1574375"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogSockets)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1574376"></a>

## ISocketSubsystem::ISocketSubsystem

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 24 · prototype

```
ISocketSubsystem::ISocketSubsystem()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574377"></a>

## ISocketSubsystem::~ISocketSubsystem

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 25 · prototype

```
ISocketSubsystem::~ISocketSubsystem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574378"></a>

## ISocketSubsystem::CreateUniqueSocket

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 27 · function

```
FUniqueSocket ISocketSubsystem::CreateUniqueSocket(const FName & SocketType,const FString & SocketDescription,bool bForceUDP)
```

AST · строки 27–30

```
29 Возвращает FUniqueSocket(CreateSocket(SocketType, SocketDescription, bForceUDP), FSocketDeleter(this))
```

<a id="sym-1574379"></a>

## ISocketSubsystem::CreateUniqueSocket

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 32 · function

```
FUniqueSocket ISocketSubsystem::CreateUniqueSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolName)
```

AST · строки 32–35

```
34 Возвращает FUniqueSocket(CreateSocket(SocketType, SocketDescription, ProtocolName), FSocketDeleter(this))
```

<a id="sym-1574380"></a>

## ISocketSubsystem::ShutdownAllSystems

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 40 · function

```
void ISocketSubsystem::ShutdownAllSystems()
```

AST · строки 40–48

```
42 Если (IsInGameThread() && FModuleManager::Get().IsModuleLoaded(TEXT("Sockets")))
45   Объявляет — const bool bIsShutdown = true;
46   Вызывает FModuleManager::Get().UnloadModule(TEXT("Sockets"), bIsShutdown)
```

<a id="sym-1574381"></a>

## ISocketSubsystem::Get

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 54 · function

```
ISocketSubsystem * ISocketSubsystem::Get(const FName & SubsystemName)
```

AST · строки 54–76

```
60 Операция — struct FStatic { FSocketSubsystemModule& SSSModule; FStatic() : SSSModule( FModuleManager::LoadModuleChecked<FSocketSubsystemModule>("Sockets") ) {} ~FStatic() { ISocketSubsystem::ShutdownAllSystems(); } }
74 Объявляет — static FStatic StaticSockets;
75 Возвращает StaticSockets.SSSModule.GetSocketSubsystem(SubsystemName)
```

<a id="sym-1574382"></a>

## ISocketSubsystem::Get::FStatic::FStatic

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 64 · function

```
ISocketSubsystem::Get::FStatic::FStatic()
```

AST · строки 64–66

```
65 Инициализирует — : SSSModule( FModuleManager::LoadModuleChecked<FSocketSubsystemModule>("Sockets") )
66 Пустое тело функции.
```

<a id="sym-1574383"></a>

## ISocketSubsystem::Get::FStatic::~FStatic

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 68 · function

```
ISocketSubsystem::Get::FStatic::~FStatic()
```

Передаёт управление ISocketSubsystem::ShutdownAllSystems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ISocketSubsystem::ShutdownAllSystems()
```

<a id="sym-1574384"></a>

## ISocketSubsystem::BindNextPort

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 78 · function

```
int32 ISocketSubsystem::BindNextPort(FSocket * Socket,FInternetAddr & Addr,int32 PortCount,int32 PortIncrement)
```

AST · строки 78–107

```
81 Цикл — for (int32 Index = 0; Index < PortCount; Index++)
84   Если (Socket->Bind(Addr) == true)
87     Если (Addr.GetPort() != 0)
89       Возвращает Addr.GetPort()
91     Иначе
93       Возвращает Socket->GetPortNo()
97   Если ( Addr.GetPort() == 0 )
99     Выходит из ближайшего цикла или switch — break;
103   Вызывает Addr.SetPort(Addr.GetPort() + PortIncrement)
106 Возвращает 0
```

<a id="sym-1574385"></a>

## FGetAddressInfoTask::FGetAddressInfoTask

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 115 · function

```
FGetAddressInfoTask::FGetAddressInfoTask(class ISocketSubsystem * InSocketSubsystem,const FString & InQueryHost,const FString & InQueryService,EAddressInfoFlags InQueryFlags,const FName & InQueryProtocol,ESocketType InQuerySocketType,FAsyncGetAddressInfoCallback InCallbackFunction)
```

AST · строки 115–128

```
117 Инициализирует — : SocketSubsystem(InSocketSubsystem), QueryHost(InQueryHost), QueryService(InQueryService), QueryFlags(InQueryFlags), QueryProtocol(InQueryProtocol), QuerySocketType(InQuerySocketType), CallbackFunction(InCallbackFunction)
126 Пустое тело функции.
```

<a id="sym-1574386"></a>

## FGetAddressInfoTask::DoWork

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 130 · function

```
void FGetAddressInfoTask::DoWork()
```

AST · строки 130–133

```
132 Вызывает CallbackFunction(SocketSubsystem->GetAddressInfo(*QueryHost, *QueryService, QueryFlags, QueryProtocol, QuerySocketType))
```

<a id="sym-1574387"></a>

## FGetAddressInfoTask::GetStatId

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 135 · function

```
TStatId FGetAddressInfoTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FGetAddressInfoTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FGetAddressInfoTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1574388"></a>

## ISocketSubsystem::GetAddressInfoAsync

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 150 · function

```
void ISocketSubsystem::GetAddressInfoAsync(FAsyncGetAddressInfoCallback Callback,const TCHAR * HostName,const TCHAR * ServiceName,EAddressInfoFlags QueryFlags,const FName ProtocolTypeName,ESocketType SocketType)
```

AST · строки 150–154

```
153 Вызывает (new FAutoDeleteAsyncTask<FGetAddressInfoTask>(this, HostName, ServiceName, QueryFlags, ProtocolTypeName, SocketType, Callback))->StartBackgroundTask()
```

<a id="sym-1574389"></a>

## ISocketSubsystem::GetLocalBindAddresses

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 156 · function

```
TArray<TSharedRef<FInternetAddr>> ISocketSubsystem::GetLocalBindAddresses()
```

AST · строки 156–190

```
158 Объявляет — TArray<TSharedRef<FInternetAddr>> BindingAddresses;
161 Объявляет — TSharedRef<FInternetAddr> MultihomeAddr = CreateInternetAddr();
162 Если (GetMultihomeAddress(MultihomeAddr))
164   Вызывает BindingAddresses.Add(MultihomeAddr)
165   Возвращает BindingAddresses
173 Объявляет — FAddressInfoResult BindableAddresses = GetAddressInfo(nullptr, TEXT("0"), EAddressInfoFlags::AllResultsWithMapping | EAddressInfoFlags::BindableAddress | EAddressInfoFlags::OnlyUsableAddresses, NAME_None);
176 Если (BindableAddresses.ReturnCode == SE_NO_ERROR)
179   Перебор — for (const FAddressInfoResultData& BindAddresses : BindableAddresses.Results)
182     Если (!BindingAddresses.ContainsByPredicate([&](const TSharedRef<FInternetAddr>& A) { return *A == *BindAddresses.Address; }))
184       Вызывает BindingAddresses.Add(BindAddresses.Address)
189 Возвращает BindingAddresses
```

<a id="sym-1574390"></a>

## ISocketSubsystem::GetLocalBindAddresses::__anonbab940160102

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 182 · function

```
ISocketSubsystem::GetLocalBindAddresses::__anonbab940160102(const TSharedRef<FInternetAddr>& A)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [&]
182 Возвращает *A == *BindAddresses.Address
```

<a id="sym-1574391"></a>

## ISocketSubsystem::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 192 · function

```
bool ISocketSubsystem::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

AST · строки 192–223

```
194 Объявляет — FString HostName;
196 Вызывает UE_LOGF(LogSockets, Warning, "Falling back to generic GetLocalAdapterAddresses implementation. Consider implementing a Platform specific version.")
201 Если (GetHostName(HostName))
205   Объявляет — FAddressInfoResult GAIRequest = GetAddressInfo(*HostName, nullptr, EAddressInfoFlags::AllResultsWithMapping | EAddressInfoFlags::OnlyUsableAddresses, NAME_None);
210   Если (GAIRequest.ReturnCode == SE_NO_ERROR)
213     Перебор — for (const auto& AddressResult : GAIRequest.Results)
215       Вызывает OutAddresses.Add(AddressResult.Address)
219   Возвращает true
222 Возвращает false
```

<a id="sym-1574392"></a>

## ISocketSubsystem::GetHostByName

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 225 · function

```
FResolveInfo * ISocketSubsystem::GetHostByName(const ANSICHAR * HostName)
```

AST · строки 225–242

```
227 Объявляет — FResolveInfo* Result = NULL;
228 Объявляет — TSharedPtr<FInternetAddr> Addr;
230 Если (GetHostByNameFromCache(HostName, Addr))
232   Записывает в Result значение CreateResolveInfoCached(Addr)
234 Иначе
237   Объявляет — FResolveInfoAsync* AsyncResolve = new FResolveInfoAsync(HostName);
238   Вызывает AsyncResolve->StartAsyncTask()
239   Записывает в Result значение AsyncResolve
241 Возвращает Result
```

<a id="sym-1574393"></a>

## ISocketSubsystem::GetLocalHostAddr

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 244 · function

```
TSharedRef<FInternetAddr> ISocketSubsystem::GetLocalHostAddr(FOutputDevice & Out,bool & bCanBindAll)
```

AST · строки 244–269

```
246 Объявляет — TSharedRef<FInternetAddr> HostAddr = CreateInternetAddr();
247 Записывает в bCanBindAll значение false
249 Если (!GetMultihomeAddress(HostAddr))
251   Записывает в bCanBindAll значение true
253   Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
254   Если (!GetLocalAdapterAddresses(AdapterAddresses) || (AdapterAddresses.Num() == 0))
256     Вызывает Out.Logf(TEXT("Could not fetch the local adapter addresses"))
257     Вызывает HostAddr->SetAnyAddress()
259   Иначе
261     Если (AdapterAddresses.Num() > 0)
263       Записывает в HostAddr значение AdapterAddresses[0]->Clone()
268 Возвращает HostAddr
```

<a id="sym-1574394"></a>

## ISocketSubsystem::GetLocalBindAddr

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 271 · function

```
TSharedRef<FInternetAddr> ISocketSubsystem::GetLocalBindAddr(FOutputDevice & Out)
```

AST · строки 271–282

```
273 Объявляет — TArray<TSharedRef<FInternetAddr>> BindingAddresses = GetLocalBindAddresses();
274 Если (BindingAddresses.Num() == 0)
276   Объявляет — TSharedRef<FInternetAddr> AnyAddress = CreateInternetAddr();
277   Вызывает AnyAddress->SetAnyAddress()
278   Возвращает AnyAddress
281 Возвращает BindingAddresses[0]
```

<a id="sym-1574395"></a>

## ISocketSubsystem::GetMultihomeAddress

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 284 · function

```
bool ISocketSubsystem::GetMultihomeAddress(TSharedRef<FInternetAddr> & Addr)
```

AST · строки 284–303

```
286 Объявляет — TCHAR Home[256] = {};
287 Если (FParse::Value(FCommandLine::Get(), TEXT("MULTIHOME="), Home, UE_ARRAY_COUNT(Home)))
289   Объявляет — TSharedPtr<FInternetAddr> MultiHomeQuery = GetAddressFromString(Home);
290   Если (Home == NULL || !MultiHomeQuery.IsValid())
292     Вызывает UE_LOGF(LogSockets, Log, "Invalid multihome IP address %ls", Home)
293     Возвращает false
295   Иначе
297     Записывает в Addr значение MultiHomeQuery.ToSharedRef()
300   Возвращает true
302 Возвращает false
```

<a id="sym-1574396"></a>

## ISocketSubsystem::GetHostByNameFromCache

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 305 · function

```
bool ISocketSubsystem::GetHostByNameFromCache(const ANSICHAR * HostName,TSharedPtr<FInternetAddr> & Addr)
```

AST · строки 305–316

```
308 Объявляет — FScopeLock sl(&HostNameCacheSync);
310 Объявляет — TSharedPtr<FInternetAddr>* FoundAddr = HostNameCache.Find(FString(HostName));
311 Если (FoundAddr)
313   Записывает в Addr значение *FoundAddr
315 Возвращает FoundAddr != NULL
```

<a id="sym-1574397"></a>

## ISocketSubsystem::AddHostNameToCache

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 318 · function

```
void ISocketSubsystem::AddHostNameToCache(const ANSICHAR * HostName,TSharedPtr<FInternetAddr> Addr)
```

AST · строки 318–323

```
321 Объявляет — FScopeLock sl(&HostNameCacheSync);
322 Вызывает HostNameCache.Add(FString(HostName), Addr)
```

<a id="sym-1574398"></a>

## ISocketSubsystem::RemoveHostNameFromCache

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 325 · function

```
void ISocketSubsystem::RemoveHostNameFromCache(const ANSICHAR * HostName)
```

AST · строки 325–330

```
328 Объявляет — FScopeLock sl(&HostNameCacheSync);
329 Вызывает HostNameCache.Remove(FString(HostName))
```

<a id="sym-1574399"></a>

## ISocketSubsystem::GetProtocolFamilyFromName

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 332 · function

```
ESocketProtocolFamily ISocketSubsystem::GetProtocolFamilyFromName(const FName & InProtocolName) const
```

AST · строки 332–344

```
334 Если (InProtocolName == FNetworkProtocolTypes::IPv6)
336   Возвращает ESocketProtocolFamily::IPv6
338 Иначе
338   Если (InProtocolName == FNetworkProtocolTypes::IPv4)
340     Возвращает ESocketProtocolFamily::IPv4
343 Возвращает ESocketProtocolFamily::None
```

<a id="sym-1574400"></a>

## ISocketSubsystem::GetProtocolNameFromFamily

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 346 · function

```
FName ISocketSubsystem::GetProtocolNameFromFamily(ESocketProtocolFamily InProtocolFamily) const
```

AST · строки 346–357

```
348 Выбор ветви — switch (InProtocolFamily)
350   Ветка default
351     Возвращает NAME_None
352   Ветка ESocketProtocolFamily::IPv4
353     Возвращает FNetworkProtocolTypes::IPv4
354   Ветка ESocketProtocolFamily::IPv6
355     Возвращает FNetworkProtocolTypes::IPv6
```

<a id="sym-1574401"></a>

## ISocketSubsystem::CreateResolveInfoCached

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 359 · function

```
FResolveInfoCached * ISocketSubsystem::CreateResolveInfoCached(TSharedPtr<FInternetAddr> Addr) const
```

AST · строки 359–362

```
361 Возвращает new FResolveInfoCached(*Addr)
```

<a id="sym-1574402"></a>

## ISocketSubsystem::GetSocketError

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 369 · function

```
const TCHAR * ISocketSubsystem::GetSocketError(ESocketErrors Code)
```

AST · строки 369–435

```
371 Если (Code == SE_GET_LAST_ERROR_CODE)
373   Записывает в Code значение GetLastErrorCode()
375 Выбор ветви — switch (Code)
377   Ветка SE_NO_ERROR
377     Возвращает TEXT("SE_NO_ERROR")
378   Ветка SE_EINTR
378     Возвращает TEXT("SE_EINTR")
379   Ветка SE_EBADF
379     Возвращает TEXT("SE_EBADF")
380   Ветка SE_EACCES
380     Возвращает TEXT("SE_EACCES")
381   Ветка SE_EFAULT
381     Возвращает TEXT("SE_EFAULT")
382   Ветка SE_EINVAL
382     Возвращает TEXT("SE_EINVAL")
383   Ветка SE_EMFILE
383     Возвращает TEXT("SE_EMFILE")
384   Ветка SE_EWOULDBLOCK
384     Возвращает TEXT("SE_EWOULDBLOCK")
385   Ветка SE_EINPROGRESS
385     Возвращает TEXT("SE_EINPROGRESS")
386   Ветка SE_EALREADY
386     Возвращает TEXT("SE_EALREADY")
387   Ветка SE_ENOTSOCK
387     Возвращает TEXT("SE_ENOTSOCK")
388   Ветка SE_EDESTADDRREQ
388     Возвращает TEXT("SE_EDESTADDRREQ")
389   Ветка SE_EMSGSIZE
389     Возвращает TEXT("SE_EMSGSIZE")
390   Ветка SE_EPROTOTYPE
390     Возвращает TEXT("SE_EPROTOTYPE")
391   Ветка SE_ENOPROTOOPT
391     Возвращает TEXT("SE_ENOPROTOOPT")
392   Ветка SE_EPROTONOSUPPORT
392     Возвращает TEXT("SE_EPROTONOSUPPORT")
393   Ветка SE_ESOCKTNOSUPPORT
393     Возвращает TEXT("SE_ESOCKTNOSUPPORT")
394   Ветка SE_EOPNOTSUPP
394     Возвращает TEXT("SE_EOPNOTSUPP")
395   Ветка SE_EPFNOSUPPORT
395     Возвращает TEXT("SE_EPFNOSUPPORT")
396   Ветка SE_EAFNOSUPPORT
396     Возвращает TEXT("SE_EAFNOSUPPORT")
397   Ветка SE_EADDRINUSE
397     Возвращает TEXT("SE_EADDRINUSE")
398   Ветка SE_EADDRNOTAVAIL
398     Возвращает TEXT("SE_EADDRNOTAVAIL")
399   Ветка SE_ENETDOWN
399     Возвращает TEXT("SE_ENETDOWN")
400   Ветка SE_ENETUNREACH
400     Возвращает TEXT("SE_ENETUNREACH")
401   Ветка SE_ENETRESET
401     Возвращает TEXT("SE_ENETRESET")
402   Ветка SE_ECONNABORTED
402     Возвращает TEXT("SE_ECONNABORTED")
403   Ветка SE_ECONNRESET
403     Возвращает TEXT("SE_ECONNRESET")
404   Ветка SE_ENOBUFS
404     Возвращает TEXT("SE_ENOBUFS")
405   Ветка SE_EISCONN
405     Возвращает TEXT("SE_EISCONN")
406   Ветка SE_ENOTCONN
406     Возвращает TEXT("SE_ENOTCONN")
407   Ветка SE_ESHUTDOWN
407     Возвращает TEXT("SE_ESHUTDOWN")
408   Ветка SE_ETOOMANYREFS
408     Возвращает TEXT("SE_ETOOMANYREFS")
409   Ветка SE_ETIMEDOUT
409     Возвращает TEXT("SE_ETIMEDOUT")
410   Ветка SE_ECONNREFUSED
410     Возвращает TEXT("SE_ECONNREFUSED")
411   Ветка SE_ELOOP
411     Возвращает TEXT("SE_ELOOP")
412   Ветка SE_ENAMETOOLONG
412     Возвращает TEXT("SE_ENAMETOOLONG")
413   Ветка SE_EHOSTDOWN
413     Возвращает TEXT("SE_EHOSTDOWN")
414   Ветка SE_EHOSTUNREACH
414     Возвращает TEXT("SE_EHOSTUNREACH")
415   Ветка SE_ENOTEMPTY
415     Возвращает TEXT("SE_ENOTEMPTY")
416   Ветка SE_EPROCLIM
416     Возвращает TEXT("SE_EPROCLIM")
417   Ветка SE_EUSERS
417     Возвращает TEXT("SE_EUSERS")
418   Ветка SE_EDQUOT
418     Возвращает TEXT("SE_EDQUOT")
419   Ветка SE_ESTALE
419     Возвращает TEXT("SE_ESTALE")
420   Ветка SE_EREMOTE
420     Возвращает TEXT("SE_EREMOTE")
421   Ветка SE_EDISCON
421     Возвращает TEXT("SE_EDISCON")
422   Ветка SE_SYSNOTREADY
422     Возвращает TEXT("SE_SYSNOTREADY")
423   Ветка SE_VERNOTSUPPORTED
423     Возвращает TEXT("SE_VERNOTSUPPORTED")
424   Ветка SE_NOTINITIALISED
424     Возвращает TEXT("SE_NOTINITIALISED")
425   Ветка SE_HOST_NOT_FOUND
425     Возвращает TEXT("SE_HOST_NOT_FOUND")
426   Ветка SE_TRY_AGAIN
426     Возвращает TEXT("SE_TRY_AGAIN")
427   Ветка SE_NO_RECOVERY
427     Возвращает TEXT("SE_NO_RECOVERY")
428   Ветка SE_NO_DATA
428     Возвращает TEXT("SE_NO_DATA")
429   Ветка SE_UDP_ERR_PORT_UNREACH
429     Возвращает TEXT("SE_UDP_ERR_PORT_UNREACH")
430   Ветка SE_ADDRFAMILY
430     Возвращает TEXT("SE_ADDRFAMILY")
431   Ветка SE_SYSTEM
431     Возвращает TEXT("SE_SYSTEM")
432   Ветка SE_NODEV
432     Возвращает TEXT("SE_NODEV")
433   Ветка default
433     Возвращает TEXT("Unknown Error")
434 Операция — ;
```

<a id="sym-1574403"></a>

## ISocketSubsystem::CreateRecvMulti

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 437 · function

```
TUniquePtr<FRecvMulti> ISocketSubsystem::CreateRecvMulti(int32 MaxNumPackets,int32 MaxPacketSize,ERecvMultiFlags Flags)
```

AST · строки 437–443

```
440 Вызывает UE_LOGF(LogSockets, Warning, "RecvMulti is not supported by current socket subsystem.")
442 Возвращает nullptr
```

<a id="sym-1574404"></a>

## ISocketSubsystem::IsSocketRecvMultiSupported

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 445 · function

```
bool ISocketSubsystem::IsSocketRecvMultiSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 445–448

```
447 Возвращает false
```

<a id="sym-1574405"></a>

## ISocketSubsystem::TranslatePacketTimestamp

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 450 · function

```
double ISocketSubsystem::TranslatePacketTimestamp(const FPacketTimestamp & Timestamp,ETimestampTranslation Translation)
```

AST · строки 450–456

```
453 Вызывает UE_LOGF(LogSockets, Warning, "TranslatePacketTimestamp is not supported by current socket subsystem.")
455 Возвращает 0.0
```

<a id="sym-1574406"></a>

## ISocketSubsystem::IsRecvFromWithPktInfoSupported

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 458 · function

```
bool ISocketSubsystem::IsRecvFromWithPktInfoSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 458–461

```
460 Возвращает false
```

<a id="sym-1574407"></a>

## ISocketSubsystem::QuerySocketStateMany

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 463 · function

```
void ISocketSubsystem::QuerySocketStateMany(TArrayView<FSocket * > Sockets,TArray<ESocketStateFlags> & InOutSocketStates,FTimespan WaitTime) const
```

AST · строки 463–474

```
465 Вызывает check(!IsSocketWaitSupported())
467 Вызывает InOutSocketStates.SetNum(Sockets.Num())
470 Цикл — for (int i = 0; i < InOutSocketStates.Num(); i++)
472   Записывает в InOutSocketStates[i] значение (ESocketStateFlags)0
```

<a id="sym-1574408"></a>

## DebugPrintGaiResults

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 481 · function

```
void DebugPrintGaiResults(ISocketSubsystem * SocketSub,const FAddressInfoResult & GAIResult)
```

AST · строки 481–491

```
483 Вызывает UE_LOGF(LogSockets, Log, "Got %d GAI Results for hostname %ls. Error Code: %ls [%d]", GAIResult.Results.Num(), *GAIResult.QueryHostName, SocketSub->GetSocketError(GAIResult.ReturnCode), GAIResult.ReturnCode)
486 Цикл — for (int i = 0; i < GAIResult.Results.Num(); ++i)
488   Вызывает UE_LOGF(LogSockets, Log, "Result #%d Address: %ls Type: %ls", i, *GAIResult.Results[i].Address->ToString(false), *GAIResult.Results[i].Address->GetProtocolType().ToString())
```

<a id="sym-1574409"></a>

## RunGAIQuery

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 493 · function

```
void RunGAIQuery(const FString & HostStr)
```

AST · строки 493–517

```
495 Если (HostStr.IsEmpty())
497   Вызывает UE_LOGF(LogSockets, Warning, "SOCKETSUB GAI requires an input string to test with.")
498   Завершает вызов без значения
501 Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get();
502 Если (SocketSub)
504   Объявляет — FAddressInfoResult GAIResult = SocketSub->GetAddressInfo(*HostStr, nullptr, EAddressInfoFlags::AllResultsWithMapping | EAddressInfoFlags::OnlyUsableAddresses, NAME_None);
505   Если (GAIResult.Results.Num() > 0)
507     Вызывает DebugPrintGaiResults(SocketSub, GAIResult)
509   Иначе
511     Вызывает UE_LOGF(LogSockets, Warning, "Did not get results!")
513   Завершает вызов без значения
516 Вызывает UE_LOGF(LogSockets, Warning, "Failed to get socket subsystem!")
```

<a id="sym-1574410"></a>

## RunAsyncGAIQuery

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 519 · function

```
void RunAsyncGAIQuery(const FString & HostStr)
```

AST · строки 519–541

```
521 Если (HostStr.IsEmpty())
523   Вызывает UE_LOGF(LogSockets, Warning, "SOCKETSUB ASYNCGAI requires an input string to test with.")
524   Завершает вызов без значения
527 Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get();
528 Если (SocketSub)
530   Объявляет — double AsyncRequestStartTime = FPlatformTime::Seconds();
531   Объявляет — FAsyncGetAddressInfoCallback CallbackFunc = [SocketSub, AsyncRequestStartTime](FAddressInfoResult Results) { UE_LOGF(LogSockets, Log, "Async GAI Request returned after %f seconds, started at %f", FPlatformTime::Seconds() - AsyncRequestStartTime, AsyncRequestStartTime); DebugPrintGaiResults(SocketSub, Results); };
536   Вызывает SocketSub->GetAddressInfoAsync(CallbackFunc, *HostStr, nullptr, EAddressInfoFlags::Default, NAME_None)
537   Завершает вызов без значения
540 Вызывает UE_LOGF(LogSockets, Warning, "Failed to get socket subsystem!")
```

<a id="sym-1574411"></a>

## RunAsyncGAIQuery::__anonbab940160202

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 532 · function

```
RunAsyncGAIQuery::__anonbab940160202(FAddressInfoResult Results)
```

Лямбда AST · строки 532–535

```
531 Захват лямбды — [SocketSub, AsyncRequestStartTime]
533 Вызывает UE_LOGF(LogSockets, Log, "Async GAI Request returned after %f seconds, started at %f", FPlatformTime::Seconds() - AsyncRequestStartTime, AsyncRequestStartTime)
534 Вызывает DebugPrintGaiResults(SocketSub, Results)
```

<a id="sym-1574412"></a>

## RunAddressSerialize

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 543 · function

```
void RunAddressSerialize(const FString & InputStr)
```

AST · строки 543–567

```
545 Если (InputStr.IsEmpty())
547   Вызывает UE_LOGF(LogSockets, Warning, "SOCKETSUB Serialize requires an ip address to test with.")
548   Завершает вызов без значения
551 Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get();
552 Если (SocketSub)
554   Объявляет — TSharedPtr<FInternetAddr> NewAddr = SocketSub->GetAddressFromString(InputStr);
555   Если (NewAddr.IsValid())
557     Вызывает UE_LOGF(LogSockets, Log, "Result Address: %ls Type: %ls", *NewAddr->ToString(false), *NewAddr->GetProtocolType().ToString())
559   Иначе
561     Вызывает UE_LOGF(LogSockets, Warning, "Did not get results!")
563   Завершает вызов без значения
566 Вызывает UE_LOGF(LogSockets, Warning, "Failed to get socket subsystem!")
```

<a id="sym-1574413"></a>

## SocketSubsystemCommandHandler

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 569 · function

```
bool SocketSubsystemCommandHandler(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 569–632

```
571 Если (FParse::Command(&Cmd, TEXT("SOCKETSUB")))
573   Если (FParse::Command(&Cmd, TEXT("GAI")))
575     Вызывает RunGAIQuery(FParse::Token(Cmd, true))
577   Иначе
577     Если (FParse::Command(&Cmd, TEXT("SERIALIZE")))
579       Вызывает RunAddressSerialize(FParse::Token(Cmd, true))
581     Иначе
581       Если (FParse::Command(&Cmd, TEXT("ASYNCGAI")))
583         Вызывает RunAsyncGAIQuery(FParse::Token(Cmd, true))
585       Иначе
587         Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get();
588         Вызывает check(SocketSub)
590         Если (FParse::Command(&Cmd, TEXT("GETBINDADDRESSES")))
592           Объявляет — TArray<TSharedRef<FInternetAddr>> BindAddresses = SocketSub->GetLocalBindAddresses();
593           Вызывает UE_LOGF(LogSockets, Log, "Got Binding Addresses:")
594           Перебор — for (const auto& BindAddress : BindAddresses)
596             Вызывает UE_LOGF(LogSockets, Log, "# Bind Address: %ls", *BindAddress->ToString(false))
599         Иначе
599           Если (FParse::Command(&Cmd, TEXT("GETADAPTERS")))
601             Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
602             Если (SocketSub->GetLocalAdapterAddresses(AdapterAddresses))
604               Вызывает UE_LOGF(LogSockets, Log, "Got Local Adapter Addresses:")
605               Перебор — for (const auto& AdapterAddress : AdapterAddresses)
607                 Вызывает UE_LOGF(LogSockets, Log, "# Adapter Address: %ls", *AdapterAddress->ToString(false))
610             Иначе
612               Вызывает UE_LOGF(LogSockets, Warning, "Could not get the local adapter addresses!")
615           Иначе
615             Если (FParse::Command(&Cmd, TEXT("GETLOCALHOST")))
617               Объявляет — bool bCanBindAll = false;
618               Объявляет — TSharedRef<FInternetAddr> LocalHostAddr = SocketSub->GetLocalHostAddr(Ar, bCanBindAll);
619               Вызывает UE_LOGF(LogSockets, Log, "LocalHostAddr is %ls (this function auto adds multihome) Bind all: %d", *LocalHostAddr->ToString(false), bCanBindAll)
621             Иначе
621               Если (FParse::Command(&Cmd, TEXT("GETBINDADDR")))
623                 Объявляет — TSharedRef<FInternetAddr> BindAddr = SocketSub->GetLocalBindAddr(Ar);
624                 Вызывает UE_LOGF(LogSockets, Log, "The Local binding addr is %ls", *BindAddr->ToString(false))
628   Возвращает true
631 Возвращает false
```

<a id="sym-1574414"></a>

## FSocketSubsystemExecs

Source/Runtime/Sockets/Private/SocketSubsystem.cpp, строка 634 · prototype

```
FStaticSelfRegisteringExec FSocketSubsystemExecs(SocketSubsystemCommandHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1574415"></a>

## IMPLEMENT_MODULE

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FSocketSubsystemModule,Sockets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1574416"></a>

## CreateSocketSubsystem

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 12 · prototype

```
FName CreateSocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

Комментарий исходника

```
Each platform will implement these functions to construct/destroy socket implementations
```

<a id="sym-1574417"></a>

## DestroySocketSubsystem

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 13 · prototype

```
void DestroySocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1574418"></a>

## GetSocketModuleName

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 16 · function

```
FName GetSocketModuleName(const FString & SubsystemName)
```

AST · строки 16–31

```
18 Объявляет — FName ModuleName;
19 Объявляет — FString SocketBaseName("Sockets");
21 Если (!SubsystemName.StartsWith(SocketBaseName, ESearchCase::CaseSensitive))
23   Записывает в ModuleName значение FName(*(SocketBaseName + SubsystemName))
25 Иначе
27   Записывает в ModuleName значение FName(*SubsystemName)
30 Возвращает ModuleName
```

<a id="sym-1574419"></a>

## LoadSubsystemModule

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 39 · function

```
IModuleInterface * LoadSubsystemModule(const FString & SubsystemName)
```

AST с фрагментами · строки 39–63

```
41 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_SHIPPING_WITH_EDITOR
43   Объявляет — bool bAttemptLoadModule = !FParse::Param(FCommandLine::Get(), *FString::Printf(TEXT("no%s"), *SubsystemName));
44   Если (bAttemptLoadModule)
44     Операция — 
47 Объявляет — FName ModuleName;
48 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
50 Записывает в ModuleName значение GetSocketModuleName(SubsystemName)
51 Если (!ModuleManager.IsModuleLoaded(ModuleName))
54   Вызывает ModuleManager.LoadModule(ModuleName)
57 Возвращает ModuleManager.GetModule(ModuleName)
60 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_SHIPPING_WITH_EDITOR
61   Возвращает nullptr
```

<a id="sym-1574420"></a>

## FSocketSubsystemModule::GetSocketSubsystem

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 65 · function

```
ISocketSubsystem * FSocketSubsystemModule::GetSocketSubsystem(const FName InSubsystemName)
```

AST · строки 65–91

```
67 Объявляет — FName SubsystemName = InSubsystemName;
68 Если (SubsystemName == NAME_None)
70   Записывает в SubsystemName значение DefaultSocketSubsystem
73 Объявляет — ISocketSubsystem** SocketSubsystemFactory = SocketSubsystems.Find(SubsystemName);
74 Если (SocketSubsystemFactory == nullptr)
77   Объявляет — IModuleInterface* NewModule = LoadSubsystemModule(SubsystemName.ToString());
78   Если (NewModule)
81     Записывает в SocketSubsystemFactory значение SocketSubsystems.Find(SubsystemName)
84   Если (SocketSubsystemFactory == nullptr)
86     Вызывает UE_LOGF(LogSockets, Warning, "Unable to load SocketSubsystem module %ls", *InSubsystemName.ToString())
90 Возвращает (SocketSubsystemFactory == nullptr) ? nullptr : *SocketSubsystemFactory
```

<a id="sym-1574421"></a>

## FSocketSubsystemModule::RegisterSocketSubsystem

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 93 · function

```
void FSocketSubsystemModule::RegisterSocketSubsystem(const FName FactoryName,ISocketSubsystem * Factory,bool bMakeDefault)
```

AST · строки 93–104

```
95 Если (!SocketSubsystems.Contains(FactoryName))
97   Вызывает SocketSubsystems.Add(FactoryName, Factory)
100 Если (bMakeDefault)
102   Записывает в DefaultSocketSubsystem значение FactoryName
```

<a id="sym-1574422"></a>

## FSocketSubsystemModule::UnregisterSocketSubsystem

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 106 · function

```
void FSocketSubsystemModule::UnregisterSocketSubsystem(const FName FactoryName)
```

AST · строки 106–112

```
108 Если (SocketSubsystems.Contains(FactoryName))
110   Вызывает SocketSubsystems.Remove(FactoryName)
```

<a id="sym-1574423"></a>

## FSocketSubsystemModule::StartupModule

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 114 · function

```
void FSocketSubsystemModule::StartupModule()
```

AST · строки 114–120

```
116 Объявляет — FString InterfaceString;
119 Записывает в DefaultSocketSubsystem значение CreateSocketSubsystem( *this )
```

<a id="sym-1574424"></a>

## FSocketSubsystemModule::ShutdownModule

Source/Runtime/Sockets/Private/SocketSubsystemModule.cpp, строка 122 · function

```
void FSocketSubsystemModule::ShutdownModule()
```

AST · строки 122–138

```
125 Вызывает DestroySocketSubsystem( *this )
127 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
129 Цикл — for (TMap<FName, ISocketSubsystem*>::TIterator It(SocketSubsystems); It; ++It)
131   Вызывает It.Value()->Shutdown()
133   Объявляет — FName ModuleName = GetSocketModuleName(It.Key().ToString());
135   Объявляет — const bool bIsShutdown = true;
136   Вызывает ModuleManager.UnloadModule(ModuleName, bIsShutdown)
```

<a id="sym-1574425"></a>

## FRecvMulti::FRecvMulti

Source/Runtime/Sockets/Private/Sockets.cpp, строка 12 · function

```
FRecvMulti::FRecvMulti(ISocketSubsystem * SocketSubsystem,int32 InMaxNumPackets,int32 InMaxPacketSize,ERecvMultiFlags InitFlags)
```

AST · строки 12–18

```
13 Инициализирует — : Packets(MakeUnique<FRecvData[]>(InMaxNumPackets)) , NumPackets(0) , MaxNumPackets(InMaxNumPackets) , MaxPacketSize(InMaxPacketSize)
17 Пустое тело функции.
```

<a id="sym-1574426"></a>

## FRecvMulti::CountBytes

Source/Runtime/Sockets/Private/Sockets.cpp, строка 20 · function

```
void FRecvMulti::CountBytes(FArchive & Ar) const
```

AST · строки 20–26

```
22 Вызывает Ar.CountBytes(sizeof(*this), sizeof(*this))
25 Вызывает Ar.CountBytes(MaxNumPackets * sizeof(FRecvData), MaxNumPackets * sizeof(FRecvData))
```

<a id="sym-1574427"></a>

## FSocket::FSocket

Source/Runtime/Sockets/Private/Sockets.cpp, строка 32 · function

```
FSocket::FSocket()
```

AST · строки 32–36

```
32 Инициализирует — : SocketType(SOCKTYPE_Unknown), SocketDescription(TEXT("")), SocketProtocol(NAME_None)
36 Пустое тело функции.
```

<a id="sym-1574428"></a>

## FSocket::FSocket

Source/Runtime/Sockets/Private/Sockets.cpp, строка 38 · function

```
FSocket::FSocket(ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol)
```

AST · строки 38–42

```
38 Инициализирует — : SocketType(InSocketType), SocketDescription(InSocketDescription), SocketProtocol(InSocketProtocol)
42 Пустое тело функции.
```

<a id="sym-1574429"></a>

## FSocket::~FSocket

Source/Runtime/Sockets/Private/Sockets.cpp, строка 45 · prototype

```
FSocket::~FSocket()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574430"></a>

## FSocket::SendTo

Source/Runtime/Sockets/Private/Sockets.cpp, строка 47 · function

```
bool FSocket::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

AST · строки 47–52

```
50 Вызывает UE_LOGF(LogSockets, Verbose, "Socket '%ls' SendTo %i Bytes", *SocketDescription, BytesSent )
51 Возвращает true
```

<a id="sym-1574431"></a>

## FSocket::Send

Source/Runtime/Sockets/Private/Sockets.cpp, строка 55 · function

```
bool FSocket::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

AST · строки 55–60

```
58 Вызывает UE_LOGF(LogSockets, Verbose, "Socket '%ls' Send %i Bytes", *SocketDescription, BytesSent )
59 Возвращает true
```

<a id="sym-1574432"></a>

## FSocket::RecvFrom

Source/Runtime/Sockets/Private/Sockets.cpp, строка 63 · function

```
bool FSocket::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags)
```

AST · строки 63–70

```
65 Если ( BytesRead > 0 )
67   Вызывает UE_LOGF(LogSockets, Verbose, "Socket '%ls' RecvFrom %i Bytes", *SocketDescription, BytesRead )
69 Возвращает true
```

<a id="sym-1574433"></a>

## FSocket::Recv

Source/Runtime/Sockets/Private/Sockets.cpp, строка 73 · function

```
bool FSocket::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags)
```

AST · строки 73–80

```
75 Если ( BytesRead > 0 )
77   Вызывает UE_LOGF(LogSockets, Verbose, "Socket '%ls' Recv %i Bytes", *SocketDescription, BytesRead )
79 Возвращает true
```

<a id="sym-1574434"></a>

## FSocket::RecvMulti

Source/Runtime/Sockets/Private/Sockets.cpp, строка 82 · function

```
bool FSocket::RecvMulti(FRecvMulti & MultiData,ESocketReceiveFlags::Type Flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-1574435"></a>

## FSocket::SetRetrieveTimestamp

Source/Runtime/Sockets/Private/Sockets.cpp, строка 87 · function

```
bool FSocket::SetRetrieveTimestamp(bool bRetrieveTimestamp)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-1574436"></a>

## FSocket::SetSendSegmentationOffloadSize

Source/Runtime/Sockets/Private/Sockets.cpp, строка 92 · function

```
bool FSocket::SetSendSegmentationOffloadSize(uint16 InSegmentPayloadBytes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-1574437"></a>

## FSocket::SetIpPktInfo

Source/Runtime/Sockets/Private/Sockets.cpp, строка 97 · function

```
bool FSocket::SetIpPktInfo(bool bEnable)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-1574438"></a>

## FSocket::RecvFromWithPktInfo

Source/Runtime/Sockets/Private/Sockets.cpp, строка 102 · function

```
bool FSocket::RecvFromWithPktInfo(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,FInternetAddr & Destination,ESocketReceiveFlags::Type Flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–105

```
104 Возвращает false
```

<a id="sym-1574439"></a>

## CreateSocketSubsystem

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 14 · function

```
FName CreateSocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 14–30

```
16 Объявляет — FName SubsystemName("UNIX");
18 Объявляет — FSocketSubsystemUnix* SocketSubsystem = FSocketSubsystemUnix::Create();
19 Объявляет — FString Error;
20 Если (SocketSubsystem->Init(Error))
22   Вызывает SocketSubsystemModule.RegisterSocketSubsystem(SubsystemName, SocketSubsystem)
23   Возвращает SubsystemName
25 Иначе
27   Вызывает FSocketSubsystemUnix::Destroy()
28   Возвращает NAME_None
```

<a id="sym-1574440"></a>

## DestroySocketSubsystem

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 32 · function

```
void DestroySocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 32–36

```
34 Вызывает SocketSubsystemModule.UnregisterSocketSubsystem(FName("UNIX"))
35 Вызывает FSocketSubsystemUnix::Destroy()
```

<a id="sym-1574441"></a>

## FSocketSubsystemUnix::Create

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 42 · function

```
FSocketSubsystemUnix * FSocketSubsystemUnix::Create()
```

AST · строки 42–50

```
44 Если (SocketSingleton == NULL)
46   Записывает в SocketSingleton значение new FSocketSubsystemUnix()
49 Возвращает SocketSingleton
```

<a id="sym-1574442"></a>

## FSocketSubsystemUnix::Destroy

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 55 · function

```
void FSocketSubsystemUnix::Destroy()
```

AST · строки 55–63

```
57 Если (SocketSingleton != NULL)
59   Вызывает SocketSingleton->Shutdown()
60   Операция — delete SocketSingleton
61   Записывает в SocketSingleton значение NULL
```

<a id="sym-1574443"></a>

## FSocketSubsystemUnix::Init

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 72 · function

```
bool FSocketSubsystemUnix::Init(FString & Error)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–75

```
74 Возвращает true
```

<a id="sym-1574444"></a>

## FSocketSubsystemUnix::Shutdown

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 80 · function

```
void FSocketSubsystemUnix::Shutdown(void)
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-1574445"></a>

## FSocketSubsystemUnix::HasNetworkDevice

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 88 · function

```
bool FSocketSubsystemUnix::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–92

```
91 Возвращает true
```

<a id="sym-1574446"></a>

## FSocketSubsystemUnix::CreateSocket

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 94 · function

```
FSocket * FSocketSubsystemUnix::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

AST · строки 94–108

```
96 Объявляет — FSocketBSD* NewSocket = (FSocketBSD*)FSocketSubsystemBSD::CreateSocket(SocketType, SocketDescription, ProtocolType);
98 Если (NewSocket != nullptr)
100   Вызывает NewSocket->SetIPv6Only(false)
102 Иначе
104   Вызывает UE_LOGF(LogSockets, Warning, "Failed to create socket %ls [%ls]", *SocketType.ToString(), *SocketDescription)
107 Возвращает NewSocket
```

<a id="sym-1574447"></a>

## FSocketSubsystemUnix::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 110 · function

```
bool FSocketSubsystemUnix::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

AST · строки 110–152

```
112 Объявляет — ifaddrs* Interfaces = NULL;
113 Объявляет — int InterfaceQueryRet = getifaddrs(&Interfaces);
114 Вызывает UE_LOGF(LogSockets, Verbose, "Querying net interfaces returned: %d", InterfaceQueryRet)
115 Объявляет — const bool bDisableIPv6 = CVarDisableIPv6.GetValueOnAnyThread() == 1;
116 Если (InterfaceQueryRet == 0)
119   Цикл — for (ifaddrs* Travel = Interfaces; Travel != NULL; Travel = Travel->ifa_next)
122     Если (Travel->ifa_addr == NULL)
124       Переходит к следующей итерации — continue;
127     Объявляет — uint16 AddrFamily = Travel->ifa_addr->sa_family;
129     Если ((Travel->ifa_flags & IFF_UP) != 0 && (Travel->ifa_flags & IFF_LOOPBACK) == 0 && (AddrFamily == AF_INET || (!bDisableIPv6 && AddrFamily == AF_INET6)))
133       Объявляет — TSharedRef<FInternetAddrBSD> NewAddress = MakeShareable(new FInternetAddrBSD(this));
134       Вызывает NewAddress->SetIp(*((sockaddr_storage*)Travel->ifa_addr))
135       Объявляет — uint32 AddressInterface = ntohl(if_nametoindex(Travel->ifa_name));
137       Вызывает NewAddress->SetScopeId(AddressInterface)
138       Вызывает OutAddresses.Add(NewAddress)
139       Вызывает UE_LOGF(LogSockets, Verbose, "Added address %ls on interface %d", *(NewAddress->ToString(false)), AddressInterface)
143   Вызывает freeifaddrs(Interfaces)
145 Иначе
147   Вызывает UE_LOGF(LogSockets, Warning, "getifaddrs returned result %d", InterfaceQueryRet)
148   Возвращает false
151 Возвращает (OutAddresses.Num() > 0)
```

<a id="sym-1574448"></a>

## FSocketSubsystemUnix::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 154 · function

```
FSocketBSD * FSocketSubsystemUnix::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

AST · строки 154–157

```
156 Возвращает new FSocketUnix(Socket, SocketType, SocketDescription, SocketProtocol, this)
```

<a id="sym-1574449"></a>

## FSocketSubsystemUnix::CreateRecvMulti

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 159 · function

```
TUniquePtr<FRecvMulti> FSocketSubsystemUnix::CreateRecvMulti(int32 MaxNumPackets,int32 MaxPacketSize,ERecvMultiFlags Flags)
```

AST · строки 159–166

```
161 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_RECVMMSG
162   Возвращает MakeUnique<FUnixRecvMulti>(this, MaxNumPackets, MaxPacketSize, Flags)
163   Ветка препроцессора — #else
164     Возвращает nullptr
```

<a id="sym-1574450"></a>

## FSocketSubsystemUnix::IsSocketRecvMultiSupported

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 168 · function

```
bool FSocketSubsystemUnix::IsSocketRecvMultiSupported() const
```

AST · строки 168–175

```
170 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_RECVMMSG
171   Возвращает true
172   Ветка препроцессора — #else
173     Возвращает false
```

<a id="sym-1574451"></a>

## FSocketSubsystemUnix::TranslatePacketTimestamp

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.cpp, строка 177 · function

```
double FSocketSubsystemUnix::TranslatePacketTimestamp(const FPacketTimestamp & Timestamp,ETimestampTranslation Translation)
```

AST · строки 177–207

```
179 Объявляет — double ReturnVal = 0.0;
180 Объявляет — const bool bDeltaOnly = Translation == ETimestampTranslation::TimeDelta;
182 Если (Translation == ETimestampTranslation::LocalTimestamp || bDeltaOnly)
187   Объявляет — struct timespec CurPlatformTime;
189   Вызывает clock_gettime(CLOCK_REALTIME, &CurPlatformTime)
191   Объявляет — FTimespan CurPlatformTimespan((CurPlatformTime.tv_sec * ETimespan::TicksPerSecond) + (CurPlatformTime.tv_nsec / ETimespan::NanosecondsPerTick));
194   Записывает в ReturnVal значение (CurPlatformTimespan - Timestamp.Timestamp).GetTotalSeconds()
196   Если (!bDeltaOnly)
198     Записывает в ReturnVal значение FPlatformTime::Seconds() - ReturnVal
201 Иначе
203   Вызывает UE_LOGF(LogSockets, Warning, "TranslatePacketTimestamp: Unknown ETimestampTranslation type: %i", (uint32)Translation)
206 Возвращает ReturnVal
```

<a id="sym-1574452"></a>

## FSocketSubsystemUnix::Destroy

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 36 · prototype

```
void FSocketSubsystemUnix::Destroy()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574442)

Комментарий исходника

```
Performs Unix specific socket clean up
```

<a id="sym-1574453"></a>

## FSocketSubsystemUnix::FSocketSubsystemUnix

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 40 · function

```
FSocketSubsystemUnix::FSocketSubsystemUnix()
```

AST · строки 40–43

```
41 Инициализирует — : bTriedToInit(false)
42 Пустое тело функции.
```

<a id="sym-1574454"></a>

## FSocketSubsystemUnix::~FSocketSubsystemUnix

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 45 · prototype

```
FSocketSubsystemUnix::~FSocketSubsystemUnix()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574455"></a>

## FSocketSubsystemUnix::Init

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 48 · prototype

```
bool FSocketSubsystemUnix::Init(FString & Error)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574443)

Комментарий исходника

```
ISocketSubsystem
```

<a id="sym-1574456"></a>

## FSocketSubsystemUnix::Shutdown

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 49 · prototype

```
void FSocketSubsystemUnix::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1574457"></a>

## FSocketSubsystemUnix::HasNetworkDevice

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 50 · prototype

```
bool FSocketSubsystemUnix::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574445)

<a id="sym-1574458"></a>

## FSocketSubsystemUnix::CreateSocket

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 51 · prototype

```
class:FSocket * FSocketSubsystemUnix::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574446)

<a id="sym-1574459"></a>

## FSocketSubsystemUnix::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 52 · prototype

```
bool FSocketSubsystemUnix::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574447)

<a id="sym-1574460"></a>

## FSocketSubsystemUnix::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 53 · prototype

```
class:FSocketBSD * FSocketSubsystemUnix::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574448)

<a id="sym-1574461"></a>

## FSocketSubsystemUnix::CreateRecvMulti

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 54 · prototype

```
TUniquePtr<FRecvMulti> FSocketSubsystemUnix::CreateRecvMulti(int32 MaxNumPackets,int32 MaxPacketSize,ERecvMultiFlags Flags)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574449)

<a id="sym-1574462"></a>

## FSocketSubsystemUnix::IsSocketRecvMultiSupported

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 55 · prototype

```
bool FSocketSubsystemUnix::IsSocketRecvMultiSupported() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574450)

<a id="sym-1574463"></a>

## FSocketSubsystemUnix::TranslatePacketTimestamp

Source/Runtime/Sockets/Private/Unix/SocketSubsystemUnix.h, строка 56 · prototype

```
double FSocketSubsystemUnix::TranslatePacketTimestamp(const FPacketTimestamp & Timestamp,ETimestampTranslation Translation)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574451)

<a id="sym-1574464"></a>

## FUnixRecvMulti::FUnixRecvMulti

Source/Runtime/Sockets/Private/Unix/SocketsUnix.cpp, строка 20 · function

```
FUnixRecvMulti::FUnixRecvMulti(ISocketSubsystem * SocketSubsystem,int32 InMaxNumPackets,int32 InMaxPacketSize,ERecvMultiFlags InitFlags)
```

AST · строки 20–55

```
22 Инициализирует — : FRecvMulti(SocketSubsystem, InMaxNumPackets, InMaxPacketSize, InitFlags) , Headers(MakeUnique<mmsghdr[]>(MaxNumPackets)) , BufferMaps(MakeUnique<iovec[]>(MaxNumPackets)) , DataBuffer(MakeUnique<uint8[]>(MaxNumPackets * MaxPacketSize))
27 Объявляет — bool bRetrieveTimestamps = EnumHasAnyFlags(InitFlags, ERecvMultiFlags::RetrieveTimestamps);
28 Записывает в RawTimestampData значение (bRetrieveTimestamps ? MakeUnique<uint8[]>(TimestampControlMsgSize * MaxNumPackets) : nullptr)
30 Цикл — for (int32 i=0; i<MaxNumPackets; i++)
32   Объявляет — mmsghdr& CurHeader = Headers[i];
33   Объявляет — msghdr& CurInnerHeader = CurHeader.msg_hdr;
34   Объявляет — iovec& CurBufferMap = BufferMaps[i];
35   Объявляет — FRecvMulti::FRecvData& CurPacket = Packets[i];
37   Записывает в CurPacket.Data значение &DataBuffer[MaxPacketSize*i]
38   Записывает в CurPacket.Source значение SocketSubsystem->CreateInternetAddr()
39   Записывает в CurPacket.BytesReadPtr значение &CurHeader.msg_len
42   Объявляет — FInternetAddrBSD* CurBSDAddr = (FInternetAddrBSD*)CurPacket.Source.Get();
44   Записывает в CurInnerHeader.msg_name значение CurBSDAddr->GetRawAddr()
45   Записывает в CurInnerHeader.msg_namelen значение CurBSDAddr->GetStorageSize()
46   Записывает в CurInnerHeader.msg_iov значение &CurBufferMap
47   Записывает в CurInnerHeader.msg_iovlen значение 1
48   Записывает в CurInnerHeader.msg_control значение (bRetrieveTimestamps ? &RawTimestampData[i * TimestampControlMsgSize] : nullptr)
48   Операция — ;
49   Записывает в CurInnerHeader.msg_controllen значение (bRetrieveTimestamps ? TimestampControlMsgSize : 0)
50   Записывает в CurInnerHeader.msg_flags значение 0
52   Записывает в CurBufferMap.iov_base значение (void*)CurPacket.Data
53   Записывает в CurBufferMap.iov_len значение MaxPacketSize
```

<a id="sym-1574465"></a>

## FUnixRecvMulti::GetPacketTimestamp

Source/Runtime/Sockets/Private/Unix/SocketsUnix.cpp, строка 57 · function

```
bool FUnixRecvMulti::GetPacketTimestamp(int32 PacketIdx,FPacketTimestamp & OutTimestamp) const
```

AST · строки 57–82

```
59 Объявляет — bool bSuccess = false;
61 Если (RawTimestampData.IsValid())
63   Объявляет — msghdr& CurInnerHeader = Headers[PacketIdx].msg_hdr;
64   Объявляет — const cmsghdr* TimestampMsg = CMSG_FIRSTHDR(&CurInnerHeader);
66   Если (TimestampMsg != nullptr && TimestampMsg->cmsg_level == SOL_SOCKET && TimestampMsg->cmsg_type == SCM_TIMESTAMP && TimestampMsg->cmsg_len == TimestampControlReturnSize)
69     Объявляет — timeval* CurTimestampData = (timeval*)CMSG_DATA(TimestampMsg);
71     Если (CurTimestampData != nullptr)
73       Записывает в OutTimestamp.Timestamp значение FTimespan((CurTimestampData->tv_sec * ETimespan::TicksPerSecond) + (CurTimestampData->tv_usec * ETimespan::TicksPerMicrosecond))
76       Записывает в bSuccess значение true
81 Возвращает bSuccess
```

<a id="sym-1574466"></a>

## FUnixRecvMulti::CountBytes

Source/Runtime/Sockets/Private/Unix/SocketsUnix.cpp, строка 84 · function

```
void FUnixRecvMulti::CountBytes(FArchive & Ar) const
```

AST · строки 84–114

```
86 Вызывает FRecvMulti::CountBytes(Ar)
88 Объявляет — int32 CurSize = sizeof(*this) - sizeof(FRecvMulti);
90 Вызывает Ar.CountBytes(CurSize, CurSize)
93 Записывает в CurSize значение sizeof(mmsghdr) * MaxNumPackets
95 Вызывает Ar.CountBytes(CurSize, CurSize)
98 Записывает в CurSize значение (RawTimestampData.IsValid() ? (TimestampControlMsgSize * MaxNumPackets) : 0)
100 Вызывает Ar.CountBytes(CurSize, CurSize)
103 Записывает в CurSize значение sizeof(iovec) * MaxNumPackets
105 Вызывает Ar.CountBytes(CurSize, CurSize)
108 Записывает в CurSize значение sizeof(FInternetAddrBSD) * MaxNumPackets
110 Вызывает Ar.CountBytes(CurSize, CurSize)
113 Вызывает Ar.CountBytes(MaxNumPackets, MaxNumPackets)
```

<a id="sym-1574467"></a>

## FSocketUnix::RecvMulti

Source/Runtime/Sockets/Private/Unix/SocketsUnix.cpp, строка 123 · function

```
bool FSocketUnix::RecvMulti(FRecvMulti & MultiData,ESocketReceiveFlags::Type Flags)
```

AST · строки 123–143

```
125 Объявляет — bool bSuccess = false;
127 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_RECVMMSG
128   Объявляет — FUnixRecvMulti& UnixMultiData = (FUnixRecvMulti&)MultiData;
129   Объявляет — mmsghdr* Headers = UnixMultiData.Headers.Get();
130   Объявляет — const int TranslatedFlags = TranslateFlags(Flags);
131   Объявляет — int NumPacketsRead = recvmmsg(Socket, Headers, UnixMultiData.MaxNumPackets, TranslatedFlags, nullptr);
133   Записывает в bSuccess значение NumPacketsRead > 0
134   Записывает в UnixMultiData.NumPackets значение FMath::Max(0, NumPacketsRead)
136   Если (bSuccess)
138     Записывает в LastActivityTime значение FPlatformTime::Seconds()
142 Возвращает bSuccess
```

<a id="sym-1574468"></a>

## FSocketUnix::SetRetrieveTimestamp

Source/Runtime/Sockets/Private/Unix/SocketsUnix.cpp, строка 145 · function

```
bool FSocketUnix::SetRetrieveTimestamp(bool bRetrieveTimestamp)
```

AST · строки 145–156

```
147 Объявляет — bool bSuccess = false;
149 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_TIMESTAMP
150   Объявляет — int32 Timestamp = (int)bRetrieveTimestamp;
152   Записывает в bSuccess значение setsockopt(Socket, SOL_SOCKET, SO_TIMESTAMP, (char*)&Timestamp, sizeof(Timestamp)) == 0
155 Возвращает bSuccess
```

<a id="sym-1574469"></a>

## FUnixRecvMulti::FUnixRecvMulti

Source/Runtime/Sockets/Private/Unix/SocketsUnix.h, строка 34 · prototype

```
FUnixRecvMulti::FUnixRecvMulti(ISocketSubsystem * SocketSubsystem,int32 InMaxNumPackets,int32 InMaxPacketSize,ERecvMultiFlags InitFlags)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574464)

<a id="sym-1574470"></a>

## FUnixRecvMulti::GetPacketTimestamp

Source/Runtime/Sockets/Private/Unix/SocketsUnix.h, строка 36 · prototype

```
bool FUnixRecvMulti::GetPacketTimestamp(int32 PacketIdx,FPacketTimestamp & OutTimestamp) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574465)

<a id="sym-1574471"></a>

## FUnixRecvMulti::CountBytes

Source/Runtime/Sockets/Private/Unix/SocketsUnix.h, строка 37 · prototype

```
void FUnixRecvMulti::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574466)

<a id="sym-1574472"></a>

## FSocketUnix::FSocketUnix

Source/Runtime/Sockets/Private/Unix/SocketsUnix.h, строка 51 · function

```
FSocketUnix::FSocketUnix(SOCKET InSocket,ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol,ISocketSubsystem * InSubsystem)
```

AST · строки 51–55

```
53 Инициализирует — : FSocketBSD(InSocket, InSocketType, InSocketDescription, InSocketProtocol, InSubsystem)
54 Пустое тело функции.
```

<a id="sym-1574473"></a>

## FSocketUnix::RecvMulti

Source/Runtime/Sockets/Private/Unix/SocketsUnix.h, строка 57 · prototype

```
bool FSocketUnix::RecvMulti(FRecvMulti & MultiData,ESocketReceiveFlags::Type Flags)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574467)

<a id="sym-1574474"></a>

## FSocketUnix::SetRetrieveTimestamp

Source/Runtime/Sockets/Private/Unix/SocketsUnix.h, строка 58 · prototype

```
bool FSocketUnix::SetRetrieveTimestamp(bool bRetrieveTimestamp)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574468)

<a id="sym-1574475"></a>

## CreateSocketSubsystem

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 18 · function

```
FName CreateSocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 18–36

```
20 Объявляет — FName SubsystemName("WINDOWS");
23 Объявляет — FSocketSubsystemWindows* SocketSubsystem = FSocketSubsystemWindows::Create();
24 Объявляет — FString Error;
26 Если (SocketSubsystem->Init(Error))
28   Вызывает SocketSubsystemModule.RegisterSocketSubsystem(SubsystemName, SocketSubsystem)
30   Возвращает SubsystemName
33 Вызывает FSocketSubsystemWindows::Destroy()
35 Возвращает NAME_None
```

<a id="sym-1574476"></a>

## DestroySocketSubsystem

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 39 · function

```
void DestroySocketSubsystem(FSocketSubsystemModule & SocketSubsystemModule)
```

AST · строки 39–43

```
41 Вызывает SocketSubsystemModule.UnregisterSocketSubsystem(FName("WINDOWS"))
42 Вызывает FSocketSubsystemWindows::Destroy()
```

<a id="sym-1574477"></a>

## FSocketSubsystemWindows::Create

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 49 · function

```
FSocketSubsystemWindows * FSocketSubsystemWindows::Create()
```

AST · строки 49–57

```
51 Если (SocketSingleton == nullptr)
53   Записывает в SocketSingleton значение new FSocketSubsystemWindows()
56 Возвращает SocketSingleton
```

<a id="sym-1574478"></a>

## FSocketSubsystemWindows::Destroy

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 60 · function

```
void FSocketSubsystemWindows::Destroy()
```

AST · строки 60–68

```
62 Если (SocketSingleton != nullptr)
64   Вызывает SocketSingleton->Shutdown()
65   Операция — delete SocketSingleton
66   Записывает в SocketSingleton значение nullptr
```

<a id="sym-1574479"></a>

## FSocketSubsystemWindows::CreateSocket

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 74 · function

```
FSocket * FSocketSubsystemWindows::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

AST · строки 74–89

```
76 Объявляет — FSocketWindows* NewSocket = (FSocketWindows*)FSocketSubsystemBSD::CreateSocket(SocketType, SocketDescription, ProtocolType);
78 Если (NewSocket != nullptr)
80   Вызывает ::SetHandleInformation((HANDLE)NewSocket->GetNativeSocket(), HANDLE_FLAG_INHERIT, 0)
81   Вызывает NewSocket->SetIPv6Only(false)
83 Иначе
85   Вызывает UE_LOGF(LogSockets, Warning, "Failed to create socket %ls [%ls]", *SocketType.ToString(), *SocketDescription)
88 Возвращает NewSocket
```

<a id="sym-1574480"></a>

## FSocketSubsystemWindows::Init

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 92 · function

```
bool FSocketSubsystemWindows::Init(FString & Error)
```

AST · строки 92–120

```
94 Объявляет — bool bSuccess = false;
96 Если (bTriedToInit == false)
98   Записывает в bTriedToInit значение true
99   Объявляет — WSADATA WSAData;
102   Объявляет — int32 Code = WSAStartup(0x0101, &WSAData);
104   Если (Code == 0)
106     Записывает в bSuccess значение true
107     Вызывает UE_LOGF(LogInit, Log, "%ls: version %i.%i (%i.%i), MaxSocks=%i, MaxUdp=%i", GetSocketAPIName(), WSAData.wVersion >> 8, WSAData.wVersion & 0xFF, WSAData.wHighVersion >> 8, WSAData.wHighVersion & 0xFF, WSAData.iMaxSockets, WSAData.iMaxUdpDg)
113   Иначе
115     Записывает в Error значение FString::Printf(TEXT("WSAStartup failed (%s)"), GetSocketError(TranslateErrorCode(Code)))
119 Возвращает bSuccess
```

<a id="sym-1574481"></a>

## FSocketSubsystemWindows::Shutdown

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 123 · function

```
void FSocketSubsystemWindows::Shutdown(void)
```

Передаёт управление WSACleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает WSACleanup()
```

<a id="sym-1574482"></a>

## FSocketSubsystemWindows::GetLastErrorCode

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 129 · function

```
ESocketErrors FSocketSubsystemWindows::GetLastErrorCode()
```

AST · строки 129–132

```
131 Возвращает TranslateErrorCode(WSAGetLastError())
```

<a id="sym-1574483"></a>

## FSocketSubsystemWindows::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 135 · function

```
bool FSocketSubsystemWindows::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

AST · строки 135–185

```
137 Объявляет — ULONG Flags = GAA_FLAG_INCLUDE_PREFIX | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_DNS_SERVER | GAA_FLAG_SKIP_FRIENDLY_NAME;
138 Объявляет — ULONG Result;
139 Объявляет — ULONG Size = 0;
140 Объявляет — ULONG Family = (PLATFORM_HAS_BSD_IPV6_SOCKETS && CVarDisableIPv6.GetValueOnAnyThread() == 0) ? AF_UNSPEC : AF_INET;
143 Записывает в Result значение GetAdaptersAddresses(Family, Flags, NULL, NULL, &Size)
145 Если (Result != ERROR_BUFFER_OVERFLOW)
147   Возвращает false
150 Объявляет — PIP_ADAPTER_ADDRESSES AdapterAddresses = (PIP_ADAPTER_ADDRESSES)FMemory::Malloc(Size);
153 Записывает в Result значение GetAdaptersAddresses(Family, Flags, NULL, AdapterAddresses, &Size)
155 Если (Result != ERROR_SUCCESS)
157   Вызывает FMemory::Free(AdapterAddresses)
158   Возвращает false
162 Цикл — for (PIP_ADAPTER_ADDRESSES AdapterAddress = AdapterAddresses; AdapterAddress != NULL; AdapterAddress = AdapterAddress->Next)
164   Если ((AdapterAddress->IfType == IF_TYPE_ETHERNET_CSMACD || AdapterAddress->IfType == IF_TYPE_IEEE80211) && AdapterAddress->OperStatus == IfOperStatusUp)
168     Цикл — for (PIP_ADAPTER_UNICAST_ADDRESS UnicastAddress = AdapterAddress->FirstUnicastAddress; UnicastAddress != NULL; UnicastAddress = UnicastAddress->Next)
170       Если ((UnicastAddress->Flags & IP_ADAPTER_ADDRESS_DNS_ELIGIBLE) != 0)
172         Объявляет — const sockaddr_storage* RawAddress = (const sockaddr_storage*)(UnicastAddress->Address.lpSockaddr);
173         Объявляет — TSharedRef<FInternetAddrBSD> NewAddress = MakeShareable(new FInternetAddrBSD(this));
174         Вызывает NewAddress->SetIp(*RawAddress)
175         Вызывает NewAddress->SetScopeId((RawAddress->ss_family == AF_INET) ? ntohl(AdapterAddress->IfIndex) : ntohl(AdapterAddress->Ipv6IfIndex))
176         Вызывает UE_LOGF(LogSockets, Verbose, "Adapter address added: %ls", *NewAddress->ToString(false))
177         Вызывает OutAddresses.Add(NewAddress)
183 Вызывает FMemory::Free(AdapterAddresses)
184 Возвращает true
```

<a id="sym-1574484"></a>

## FSocketSubsystemWindows::TranslateErrorCode

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 188 · function

```
ESocketErrors FSocketSubsystemWindows::TranslateErrorCode(int32 Code)
```

AST · строки 188–258

```
191 Если (Code == SOCKET_ERROR)
193   Возвращает GetLastErrorCode()
196 Выбор ветви — switch (Code)
198   Ветка 0
198     Возвращает SE_NO_ERROR
199   Ветка ERROR_INVALID_HANDLE
199     Возвращает SE_ECONNRESET
200   Ветка WSAEINTR
200     Возвращает SE_EINTR
201   Ветка WSAEBADF
201     Возвращает SE_EBADF
202   Ветка WSAEACCES
202     Возвращает SE_EACCES
203   Ветка WSAEFAULT
203     Возвращает SE_EFAULT
204   Ветка WSAEINVAL
204     Возвращает SE_EINVAL
205   Ветка WSAEMFILE
205     Возвращает SE_EMFILE
206   Ветка WSAEWOULDBLOCK
206     Возвращает SE_EWOULDBLOCK
207   Ветка WSAEINPROGRESS
207     Возвращает SE_EINPROGRESS
208   Ветка WSAEALREADY
208     Возвращает SE_EALREADY
209   Ветка WSAENOTSOCK
209     Возвращает SE_ENOTSOCK
210   Ветка WSAEDESTADDRREQ
210     Возвращает SE_EDESTADDRREQ
211   Ветка WSAEMSGSIZE
211     Возвращает SE_EMSGSIZE
212   Ветка WSAEPROTOTYPE
212     Возвращает SE_EPROTOTYPE
213   Ветка WSAENOPROTOOPT
213     Возвращает SE_ENOPROTOOPT
214   Ветка WSAEPROTONOSUPPORT
214     Возвращает SE_EPROTONOSUPPORT
215   Ветка WSAESOCKTNOSUPPORT
215     Возвращает SE_ESOCKTNOSUPPORT
216   Ветка WSAEOPNOTSUPP
216     Возвращает SE_EOPNOTSUPP
217   Ветка WSAEPFNOSUPPORT
217     Возвращает SE_EPFNOSUPPORT
218   Ветка WSAEAFNOSUPPORT
218     Возвращает SE_EAFNOSUPPORT
219   Ветка WSAEADDRINUSE
219     Возвращает SE_EADDRINUSE
220   Ветка WSAEADDRNOTAVAIL
220     Возвращает SE_EADDRNOTAVAIL
221   Ветка WSAENETDOWN
221     Возвращает SE_ENETDOWN
222   Ветка WSAENETUNREACH
222     Возвращает SE_ENETUNREACH
223   Ветка WSAENETRESET
223     Возвращает SE_ENETRESET
224   Ветка WSAECONNABORTED
224     Возвращает SE_ECONNABORTED
225   Ветка WSAECONNRESET
225     Возвращает SE_ECONNRESET
226   Ветка WSAENOBUFS
226     Возвращает SE_ENOBUFS
227   Ветка WSAEISCONN
227     Возвращает SE_EISCONN
228   Ветка WSAENOTCONN
228     Возвращает SE_ENOTCONN
229   Ветка WSAESHUTDOWN
229     Возвращает SE_ESHUTDOWN
230   Ветка WSAETOOMANYREFS
230     Возвращает SE_ETOOMANYREFS
231   Ветка WSAETIMEDOUT
231     Возвращает SE_ETIMEDOUT
232   Ветка WSAECONNREFUSED
232     Возвращает SE_ECONNREFUSED
233   Ветка WSAELOOP
233     Возвращает SE_ELOOP
234   Ветка WSAENAMETOOLONG
234     Возвращает SE_ENAMETOOLONG
235   Ветка WSAEHOSTDOWN
235     Возвращает SE_EHOSTDOWN
236   Ветка WSAEHOSTUNREACH
236     Возвращает SE_EHOSTUNREACH
237   Ветка WSAENOTEMPTY
237     Возвращает SE_ENOTEMPTY
238   Ветка WSAEPROCLIM
238     Возвращает SE_EPROCLIM
239   Ветка WSAEUSERS
239     Возвращает SE_EUSERS
240   Ветка WSAEDQUOT
240     Возвращает SE_EDQUOT
241   Ветка WSAESTALE
241     Возвращает SE_ESTALE
242   Ветка WSAEREMOTE
242     Возвращает SE_EREMOTE
243   Ветка WSAEDISCON
243     Возвращает SE_EDISCON
244   Ветка WSASYSNOTREADY
244     Возвращает SE_SYSNOTREADY
245   Ветка WSAVERNOTSUPPORTED
245     Возвращает SE_VERNOTSUPPORTED
246   Ветка WSANOTINITIALISED
246     Возвращает SE_NOTINITIALISED
247   Ветка WSAHOST_NOT_FOUND
247     Возвращает SE_HOST_NOT_FOUND
248   Ветка WSATRY_AGAIN
248     Возвращает SE_TRY_AGAIN
249   Ветка WSANO_RECOVERY
249     Возвращает SE_NO_RECOVERY
250   Ветка WSANO_DATA
250     Возвращает SE_NO_DATA
254 Вызывает UE_LOGF(LogSockets, Warning, "Unhandled socket error! Error Code: %d", Code)
255 Вызывает check(0)
257 Возвращает SE_NO_ERROR
```

<a id="sym-1574485"></a>

## FSocketSubsystemWindows::HasNetworkDevice

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 261 · function

```
bool FSocketSubsystemWindows::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 261–264

```
263 Возвращает true
```

<a id="sym-1574486"></a>

## FSocketSubsystemWindows::GetSocketAPIName

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 267 · function

```
const TCHAR * FSocketSubsystemWindows::GetSocketAPIName() const
```

Возвращает результат TEXT с аргументами "WinSock". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает TEXT("WinSock")
```

<a id="sym-1574487"></a>

## FSocketSubsystemWindows::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.cpp, строка 272 · function

```
FSocketBSD * FSocketSubsystemWindows::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

AST · строки 272–276

```
275 Возвращает new FSocketWindows(Socket, SocketType, SocketDescription, SocketProtocol, this)
```

<a id="sym-1574488"></a>

## FSocketSubsystemWindows::FSocketSubsystemWindows

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 19 · function

```
FSocketSubsystemWindows::FSocketSubsystemWindows()
```

AST · строки 19–21

```
19 Инициализирует — : bTriedToInit(false)
21 Пустое тело функции.
```

<a id="sym-1574489"></a>

## FSocketSubsystemWindows::~FSocketSubsystemWindows

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 24 · prototype

```
FSocketSubsystemWindows::~FSocketSubsystemWindows()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574490"></a>

## FSocketSubsystemWindows::CreateSocket

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 30 · prototype

```
class:FSocket * FSocketSubsystemWindows::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574479)

<a id="sym-1574491"></a>

## FSocketSubsystemWindows::HasNetworkDevice

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 31 · prototype

```
bool FSocketSubsystemWindows::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574485)

<a id="sym-1574492"></a>

## FSocketSubsystemWindows::GetLastErrorCode

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 32 · prototype

```
ESocketErrors FSocketSubsystemWindows::GetLastErrorCode()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574482)

<a id="sym-1574493"></a>

## FSocketSubsystemWindows::GetLocalAdapterAddresses

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 33 · prototype

```
bool FSocketSubsystemWindows::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAdresses)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574483)

<a id="sym-1574494"></a>

## FSocketSubsystemWindows::GetSocketAPIName

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 34 · prototype

```
const TCHAR * FSocketSubsystemWindows::GetSocketAPIName() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574486)

<a id="sym-1574495"></a>

## FSocketSubsystemWindows::Init

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 35 · prototype

```
bool FSocketSubsystemWindows::Init(FString & Error)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574480)

<a id="sym-1574496"></a>

## FSocketSubsystemWindows::Shutdown

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 36 · prototype

```
void FSocketSubsystemWindows::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1574497"></a>

## FSocketSubsystemWindows::TranslateErrorCode

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 37 · prototype

```
ESocketErrors FSocketSubsystemWindows::TranslateErrorCode(int32 Code)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574484)

<a id="sym-1574498"></a>

## FSocketSubsystemWindows::Destroy

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 49 · prototype

```
void FSocketSubsystemWindows::Destroy()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574478)

Комментарий исходника

```
Performs Windows specific socket clean up.
```

<a id="sym-1574499"></a>

## FSocketSubsystemWindows::InternalBSDSocketFactory

Source/Runtime/Sockets/Private/Windows/SocketSubsystemWindows.h, строка 53 · prototype

```
FSocketBSD * FSocketSubsystemWindows::InternalBSDSocketFactory(SOCKET Socket,ESocketType SocketType,const FString & SocketDescription,const FName & SocketProtocol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574487)

<a id="sym-1574500"></a>

## FSocketWindows::Shutdown

Source/Runtime/Sockets/Private/Windows/SocketsWindows.cpp, строка 12 · function

```
bool FSocketWindows::Shutdown(ESocketShutdownMode Mode)
```

AST · строки 12–32

```
14 Объявляет — int InternalMode = 0;
16 Выбор ветви — switch (Mode)
18   Ветка ESocketShutdownMode::Read
19     Записывает в InternalMode значение SD_RECEIVE
20     Выходит из ближайшего цикла или switch — break;
21   Ветка ESocketShutdownMode::Write
22     Записывает в InternalMode значение SD_SEND
23     Выходит из ближайшего цикла или switch — break;
24   Ветка ESocketShutdownMode::ReadWrite
25     Записывает в InternalMode значение SD_BOTH
26     Выходит из ближайшего цикла или switch — break;
27   Ветка default
28     Возвращает false
31 Возвращает shutdown(Socket, InternalMode) == 0
```

<a id="sym-1574501"></a>

## FSocketWindows::RecvFromWithPktInfo

Source/Runtime/Sockets/Private/Windows/SocketsWindows.cpp, строка 34 · function

```
bool FSocketWindows::RecvFromWithPktInfo(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,FInternetAddr & Destination,ESocketReceiveFlags::Type Flags)
```

AST с фрагментами · строки 34–132

```
36 Если (!WSARecvMsg)
38   Возвращает false
41 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
42   Если (GetProtocol() == FNetworkProtocolTypes::IPv6)
45     Объявляет — const FInternetAddrBSD& BSDAddr = static_cast<const FInternetAddrBSD&>(Destination);
46     Если (BSDAddr.GetProtocolType() != FNetworkProtocolTypes::IPv6)
48       Возвращает false
53 Объявляет — bool bSuccess = false;
54 Объявляет — const bool bStreamSocket = (SocketType == SOCKTYPE_Streaming);
55 Объявляет — const int TranslatedFlags = TranslateFlags(Flags);
56 Объявляет — FInternetAddrBSD& BSDAddr = static_cast<FInternetAddrBSD&>(Source);
57 Объявляет — SOCKLEN Size = sizeof(sockaddr_storage);
58 Объявляет — sockaddr* Addr = (sockaddr*)BSDAddr.GetRawAddr();
60 Объявляет — constexpr int32 ControlMsgSize = 1024;
62 Объявляет — char ControlMsg[ControlMsgSize];
64 Объявляет — WSABUF WSABuf;
65 Записывает в WSABuf.buf значение (char*)Data
66 Записывает в WSABuf.len значение BufferSize
68 Объявляет — WSAMSG Msg = {};
69 Записывает в Msg.name значение Addr
70 Записывает в Msg.namelen значение Size
71 Записывает в Msg.lpBuffers значение &WSABuf
72 Записывает в Msg.dwBufferCount значение 1
73 Записывает в Msg.Control.buf значение ControlMsg
74 Записывает в Msg.Control.len значение ControlMsgSize
76 Объявляет — DWORD BytesRecvd = 0;
78 Объявляет — int Result = WSARecvMsg(Socket, &Msg, &BytesRecvd, nullptr, nullptr);
79 Если (Result == 0)
81   Записывает в BytesRead значение BytesRecvd
83   Цикл — for (cmsghdr* CMsg = CMSG_FIRSTHDR(&Msg); CMsg != nullptr; CMsg = CMSG_NXTHDR(&Msg, CMsg))
85     Если (CMsg->cmsg_type != IP_PKTINFO)
87       Переходит к следующей итерации — continue;
89     Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
90       Если (GetProtocol() == FNetworkProtocolTypes::IPv6)
92         Объявляет — in6_pktinfo* PktInfo = (in6_pktinfo*)WSA_CMSG_DATA(CMsg);
93         Объявляет — uint8* DestinationAddr = (uint8*)&PktInfo->ipi6_addr;
94         Объявляет — constexpr int32 DestinationAddrSize = 16;
95         Объявляет — TArray<uint8> DestinationAddrRaw;
96         Вызывает DestinationAddrRaw.AddUninitialized(DestinationAddrSize)
97         Цикл — for (int32 ByteIndex = 0; ByteIndex < DestinationAddrSize; ++ByteIndex)
99           Записывает в DestinationAddrRaw[ByteIndex] значение DestinationAddr[ByteIndex]
101         Вызывает Destination.SetRawIp(DestinationAddrRaw)
103       Иначе
105         Операция — #endif
106         Объявляет — in_pktinfo* PktInfo = (in_pktinfo*)WSA_CMSG_DATA(CMsg);
107         Объявляет — uint8* DestinationAddr = (uint8*)&PktInfo->ipi_addr;
109         Объявляет — TArray<uint8> DestinationAddrRaw = { DestinationAddr[0], DestinationAddr[1], DestinationAddr[2], DestinationAddr[3] };
110         Вызывает Destination.SetRawIp(DestinationAddrRaw)
111         Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
114     Выходит из ближайшего цикла или switch — break;
117   Записывает в bSuccess значение !bStreamSocket || (BytesRead > 0)
119 Иначе
122   Записывает в bSuccess значение bStreamSocket && (SocketSubsystem->TranslateErrorCode(Result) == SE_EWOULDBLOCK)
123   Записывает в BytesRead значение 0
126 Если (bSuccess)
128   Записывает в LastActivityTime значение FPlatformTime::Seconds()
131 Возвращает bSuccess
```

<a id="sym-1574502"></a>

## FSocketWindows::SetIpPktInfo

Source/Runtime/Sockets/Private/Windows/SocketsWindows.cpp, строка 134 · function

```
bool FSocketWindows::SetIpPktInfo(bool bEnable)
```

AST · строки 134–152

```
136 Если (FSocketBSD::SetIpPktInfo(bEnable))
138   Если (!WSARecvMsg)
140     Объявляет — GUID WSARecvMsg_GUID = WSAID_WSARECVMSG;
141     Объявляет — DWORD NumberOfBytes;
142     Вызывает WSAIoctl(Socket, SIO_GET_EXTENSION_FUNCTION_POINTER, &WSARecvMsg_GUID, sizeof WSARecvMsg_GUID, &WSARecvMsg, sizeof WSARecvMsg, &NumberOfBytes, NULL, NULL)
148   Возвращает WSARecvMsg != nullptr
151 Возвращает false
```

<a id="sym-1574503"></a>

## FSocketWindows::FSocketWindows

Source/Runtime/Sockets/Private/Windows/SocketsWindows.h, строка 21 · function

```
FSocketWindows::FSocketWindows(SOCKET InSocket,ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol,ISocketSubsystem * InSubsystem)
```

AST · строки 21–23

```
22 Инициализирует — : FSocketBSD(InSocket, InSocketType, InSocketDescription, InSocketProtocol, InSubsystem)
23 Пустое тело функции.
```

<a id="sym-1574504"></a>

## FSocketWindows::Shutdown

Source/Runtime/Sockets/Private/Windows/SocketsWindows.h, строка 27 · prototype

```
bool FSocketWindows::Shutdown(ESocketShutdownMode Mode)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574500)

<a id="sym-1574505"></a>

## FSocketWindows::SetIpPktInfo

Source/Runtime/Sockets/Private/Windows/SocketsWindows.h, строка 28 · prototype

```
bool FSocketWindows::SetIpPktInfo(bool bEnable)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574502)

<a id="sym-1574506"></a>

## FSocketWindows::RecvFromWithPktInfo

Source/Runtime/Sockets/Private/Windows/SocketsWindows.h, строка 29 · prototype

```
bool FSocketWindows::RecvFromWithPktInfo(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,FInternetAddr & Destination,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574501)

<a id="sym-1574507"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Sockets/Public/AddressInfoTypes.h, строка 40 · prototype

```
ENUM_CLASS_FLAGS(EAddressInfoFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1574508"></a>

## FAddressInfoResultData::FAddressInfoResultData

Source/Runtime/Sockets/Public/AddressInfoTypes.h, строка 45 · function

```
FAddressInfoResultData::FAddressInfoResultData(TSharedRef<FInternetAddr> InAddr,SIZE_T InAddrLen,ESocketProtocolFamily InProtocol,ESocketType InSocketConfiguration)
```

AST · строки 45–52

```
45 Инициализирует — : AddressProtocol(InProtocol), AddressProtocolName(NAME_None), SocketConfiguration(InSocketConfiguration), AddressLen(InAddrLen), Address(InAddr)
51 Пустое тело функции.
```

<a id="sym-1574509"></a>

## FAddressInfoResultData::FAddressInfoResultData

Source/Runtime/Sockets/Public/AddressInfoTypes.h, строка 54 · function

```
FAddressInfoResultData::FAddressInfoResultData(TSharedRef<FInternetAddr> InAddr,SIZE_T InAddrLen,const FName InProtocol,ESocketType InSocketConfiguration)
```

AST · строки 54–61

```
54 Инициализирует — : AddressProtocol(ESocketProtocolFamily::None), AddressProtocolName(InProtocol), SocketConfiguration(InSocketConfiguration), AddressLen(InAddrLen), Address(InAddr)
60 Пустое тело функции.
```

<a id="sym-1574510"></a>

## FAddressInfoResultData::GetSocketTypeName

Source/Runtime/Sockets/Public/AddressInfoTypes.h, строка 63 · function

```
FName FAddressInfoResultData::GetSocketTypeName() const
```

AST · строки 63–78

```
65 Выбор ветви — switch (SocketConfiguration)
67   Ветка SOCKTYPE_Datagram
68     Возвращает NAME_DGram
69     Выходит из ближайшего цикла или switch — break;
70   Ветка SOCKTYPE_Streaming
71     Возвращает NAME_Stream
72     Выходит из ближайшего цикла или switch — break;
73   Ветка default
74   Ветка SOCKTYPE_Unknown
75     Возвращает NAME_None
76     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1574511"></a>

## FAddressInfoResultData::operator ==

Source/Runtime/Sockets/Public/AddressInfoTypes.h, строка 80 · function

```
bool FAddressInfoResultData::operator ==(const FAddressInfoResultData & rhs) const
```

AST · строки 80–85

```
82 Возвращает SocketConfiguration == rhs.SocketConfiguration && AddressProtocolName == rhs.AddressProtocolName && *Address == *(rhs.Address)
```

<a id="sym-1574512"></a>

## FAddressInfoResult::FAddressInfoResult

Source/Runtime/Sockets/Public/AddressInfoTypes.h, строка 101 · function

```
FAddressInfoResult::FAddressInfoResult(const TCHAR * InHostName,const TCHAR * InServiceName)
```

AST · строки 101–106

```
101 Инициализирует — : QueryHostName(InHostName), QueryServiceName(InServiceName), ReturnCode(SE_NO_DATA)
105 Пустое тело функции.
```

<a id="sym-1574513"></a>

## FInternetAddr::FInternetAddr

Source/Runtime/Sockets/Public/IPAddress.h, строка 25 · function

```
FInternetAddr::FInternetAddr()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1574514"></a>

## FInternetAddr::~FInternetAddr

Source/Runtime/Sockets/Public/IPAddress.h, строка 31 · prototype

```
FInternetAddr::~FInternetAddr()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574515"></a>

## FInternetAddr::CompareEndpoints

Source/Runtime/Sockets/Public/IPAddress.h, строка 43 · function

```
bool FInternetAddr::CompareEndpoints(const FInternetAddr & InAddr) const
```

AST · строки 43–46

```
45 Возвращает *this == InAddr
```

<a id="sym-1574516"></a>

## FInternetAddr::SetIp

Source/Runtime/Sockets/Public/IPAddress.h, строка 53 · prototype

```
void FInternetAddr::SetIp(uint32 InAddr)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574517"></a>

## FInternetAddr::SetIp

Source/Runtime/Sockets/Public/IPAddress.h, строка 60 · prototype

```
void FInternetAddr::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574518"></a>

## FInternetAddr::GetIp

Source/Runtime/Sockets/Public/IPAddress.h, строка 67 · prototype

```
void FInternetAddr::GetIp(uint32 & OutAddr) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574519"></a>

## FInternetAddr::SetPort

Source/Runtime/Sockets/Public/IPAddress.h, строка 74 · prototype

```
void FInternetAddr::SetPort(int32 InPort)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574520"></a>

## FInternetAddr::IsPortValid

Source/Runtime/Sockets/Public/IPAddress.h, строка 77 · function

```
bool FInternetAddr::IsPortValid(int32 InPort) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-1574521"></a>

## FInternetAddr::GetPort

Source/Runtime/Sockets/Public/IPAddress.h, строка 84 · function

```
void FInternetAddr::GetPort(int32 & OutPort) const
```

AST · строки 84–87

```
86 Записывает в OutPort значение GetPort()
```

<a id="sym-1574522"></a>

## FInternetAddr::GetPort

Source/Runtime/Sockets/Public/IPAddress.h, строка 92 · prototype

```
int32 FInternetAddr::GetPort() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574523"></a>

## FInternetAddr::SetPlatformPort

Source/Runtime/Sockets/Public/IPAddress.h, строка 97 · function

```
void FInternetAddr::SetPlatformPort(int32 InPort)
```

Передаёт управление SetPort с аргументами InPort. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает SetPort(InPort)
```

<a id="sym-1574524"></a>

## FInternetAddr::GetPlatformPort

Source/Runtime/Sockets/Public/IPAddress.h, строка 105 · function

```
int32 FInternetAddr::GetPlatformPort() const
```

Возвращает результат GetPort без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает GetPort()
```

<a id="sym-1574525"></a>

## FInternetAddr::SetRawIp

Source/Runtime/Sockets/Public/IPAddress.h, строка 115 · prototype

```
void FInternetAddr::SetRawIp(const TArray<uint8> & RawAddr)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574526"></a>

## FInternetAddr::GetRawIp

Source/Runtime/Sockets/Public/IPAddress.h, строка 122 · prototype

```
TArray<uint8> FInternetAddr::GetRawIp() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574527"></a>

## FInternetAddr::SetAnyAddress

Source/Runtime/Sockets/Public/IPAddress.h, строка 125 · prototype

```
void FInternetAddr::SetAnyAddress()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574528"></a>

## FInternetAddr::SetBroadcastAddress

Source/Runtime/Sockets/Public/IPAddress.h, строка 128 · prototype

```
void FInternetAddr::SetBroadcastAddress()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574529"></a>

## FInternetAddr::SetLoopbackAddress

Source/Runtime/Sockets/Public/IPAddress.h, строка 131 · prototype

```
void FInternetAddr::SetLoopbackAddress()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574530"></a>

## FInternetAddr::ToString

Source/Runtime/Sockets/Public/IPAddress.h, строка 138 · prototype

```
FString FInternetAddr::ToString(bool bAppendPort) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574531"></a>

## FInternetAddr::operator ==

Source/Runtime/Sockets/Public/IPAddress.h, строка 145 · function

```
bool FInternetAddr::operator ==(const FInternetAddr & Other) const
```

AST · строки 145–150

```
147 Объявляет — TArray<uint8> ThisIP = GetRawIp();
148 Объявляет — TArray<uint8> OtherIP = Other.GetRawIp();
149 Возвращает ThisIP == OtherIP && GetPort() == Other.GetPort()
```

<a id="sym-1574532"></a>

## FInternetAddr::GetTypeHash

Source/Runtime/Sockets/Public/IPAddress.h, строка 157 · prototype

```
uint32 FInternetAddr::GetTypeHash() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574533"></a>

## FInternetAddr::IsValid

Source/Runtime/Sockets/Public/IPAddress.h, строка 164 · prototype

```
bool FInternetAddr::IsValid() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574534"></a>

## FInternetAddr::Clone

Source/Runtime/Sockets/Public/IPAddress.h, строка 171 · prototype

```
TSharedRef<FInternetAddr> FInternetAddr::Clone() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574535"></a>

## FInternetAddr::GetProtocolType

Source/Runtime/Sockets/Public/IPAddress.h, строка 179 · function

```
FName FInternetAddr::GetProtocolType() const
```

AST · строки 179–182

```
181 Возвращает NAME_None
```

<a id="sym-1574536"></a>

## FInternetAddr::DumpAddrData

Source/Runtime/Sockets/Public/IPAddress.h, строка 184 · prototype

```
void FInternetAddr::DumpAddrData() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574337)

<a id="sym-1574537"></a>

## GetTypeHash

Source/Runtime/Sockets/Public/IPAddress.h, строка 186 · function

```
uint32 GetTypeHash(const FInternetAddr & InAddr)
```

Возвращает результат InAddr.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает InAddr.GetTypeHash()
```

<a id="sym-1574538"></a>

## FInternetAddrKeyMapFuncs::GetSetKey

Source/Runtime/Sockets/Public/IPAddress.h, строка 201 · function

```
const TSharedRef<FInternetAddr> & FInternetAddrKeyMapFuncs::GetSetKey(const TPair<TSharedRef<FInternetAddr>,ValueType> & Element)
```

Границы Ctags · строки 201–204

```
203 Возвращает Element.Key
```

<a id="sym-1574539"></a>

## FInternetAddrKeyMapFuncs::Matches

Source/Runtime/Sockets/Public/IPAddress.h, строка 206 · function

```
bool FInternetAddrKeyMapFuncs::Matches(const TSharedRef<FInternetAddr> & A,const TSharedRef<FInternetAddr> & B)
```

AST · строки 206–209

```
208 Возвращает *A == *B
```

<a id="sym-1574540"></a>

## FInternetAddrKeyMapFuncs::GetKeyHash

Source/Runtime/Sockets/Public/IPAddress.h, строка 211 · function

```
uint32 FInternetAddrKeyMapFuncs::GetKeyHash(const TSharedRef<FInternetAddr> & Key)
```

Возвращает результат Key->GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Key->GetTypeHash()
```

<a id="sym-1574541"></a>

## FInternetAddrConstKeyMapFuncs::GetSetKey

Source/Runtime/Sockets/Public/IPAddress.h, строка 220 · function

```
const TSharedRef<const FInternetAddr> & FInternetAddrConstKeyMapFuncs::GetSetKey(const TPair<TSharedRef<const FInternetAddr>,ValueType> & Element)
```

Границы Ctags · строки 220–223

```
222 Возвращает Element.Key
```

<a id="sym-1574542"></a>

## FInternetAddrConstKeyMapFuncs::Matches

Source/Runtime/Sockets/Public/IPAddress.h, строка 225 · function

```
bool FInternetAddrConstKeyMapFuncs::Matches(const TSharedRef<const FInternetAddr> & A,const TSharedRef<const FInternetAddr> & B)
```

AST · строки 225–228

```
227 Возвращает *A == *B
```

<a id="sym-1574543"></a>

## FInternetAddrConstKeyMapFuncs::GetKeyHash

Source/Runtime/Sockets/Public/IPAddress.h, строка 230 · function

```
uint32 FInternetAddrConstKeyMapFuncs::GetKeyHash(const TSharedRef<const FInternetAddr> & Key)
```

Возвращает результат Key->GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает Key->GetTypeHash()
```

<a id="sym-1574544"></a>

## FResolveInfo::FResolveInfo

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 17 · function

```
FResolveInfo::FResolveInfo()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1574545"></a>

## FResolveInfo::~FResolveInfo

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 23 · prototype

```
FResolveInfo::~FResolveInfo()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574546"></a>

## FResolveInfo::IsComplete

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 30 · prototype

```
bool FResolveInfo::IsComplete() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574547"></a>

## FResolveInfo::GetErrorCode

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 37 · prototype

```
int32 FResolveInfo::GetErrorCode() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574548"></a>

## FResolveInfo::GetResolvedAddress

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 44 · prototype

```
const FInternetAddr & FResolveInfo::GetResolvedAddress() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574549"></a>

## FResolveInfoCached::FResolveInfoCached

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 55 · function

```
FResolveInfoCached::FResolveInfoCached()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1574550"></a>

## FResolveInfoCached::FResolveInfoCached

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 63 · prototype

```
FResolveInfoCached::FResolveInfoCached(const FInternetAddr & InAddr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574338)

Комментарий исходника

```
Sets the address to return to the caller

@param InAddr the address that is being cached
```

<a id="sym-1574551"></a>

## FResolveInfoCached::IsComplete

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 72 · function

```
bool FResolveInfoCached::IsComplete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–75

```
74 Возвращает true
```

<a id="sym-1574552"></a>

## FResolveInfoCached::GetErrorCode

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 82 · function

```
int32 FResolveInfoCached::GetErrorCode() const
```

AST · строки 82–85

```
84 Возвращает 0
```

<a id="sym-1574553"></a>

## FResolveInfoCached::GetResolvedAddress

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 92 · function

```
const FInternetAddr & FResolveInfoCached::GetResolvedAddress() const
```

Границы Ctags · строки 92–95

```
94 Возвращает *Addr
```

<a id="sym-1574554"></a>

## FResolveInfoAsync::FResolveInfoAsyncWorker::FResolveInfoAsyncWorker

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 116 · function

```
FResolveInfoAsync::FResolveInfoAsyncWorker::FResolveInfoAsyncWorker(FResolveInfoAsync * InParent)
```

AST · строки 116–119

```
117 Инициализирует — : Parent(InParent)
118 Пустое тело функции.
```

<a id="sym-1574555"></a>

## FResolveInfoAsync::FResolveInfoAsyncWorker::DoWork

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 122 · function

```
void FResolveInfoAsync::FResolveInfoAsyncWorker::DoWork()
```

Передаёт управление Parent->DoWork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Parent->DoWork()
```

<a id="sym-1574556"></a>

## FResolveInfoAsync::FResolveInfoAsyncWorker::GetStatId

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 127 · function

```
TStatId FResolveInfoAsync::FResolveInfoAsyncWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FResolveInfoAsyncWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FResolveInfoAsyncWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1574557"></a>

## FResolveInfoAsync::FResolveInfoAsyncWorker::CanAbandon

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 133 · function

```
bool FResolveInfoAsync::FResolveInfoAsyncWorker::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–136

```
135 Возвращает true
```

<a id="sym-1574558"></a>

## FResolveInfoAsync::FResolveInfoAsyncWorker::Abandon

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 139 · function

```
void FResolveInfoAsync::FResolveInfoAsyncWorker::Abandon()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &Parent->bShouldAbandon, true. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает FPlatformAtomics::InterlockedExchange(&Parent->bShouldAbandon, true)
```

<a id="sym-1574559"></a>

## FResolveInfoAsync::FResolveInfoAsync

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 160 · prototype

```
FResolveInfoAsync::FResolveInfoAsync(const ANSICHAR * InHostName)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574339)

Комментарий исходника

```
Copies the host name for async resolution

@param InHostName the host name to resolve
```

<a id="sym-1574560"></a>

## FResolveInfoAsync::StartAsyncTask

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 165 · function

```
void FResolveInfoAsync::StartAsyncTask()
```

AST · строки 165–169

```
167 Вызывает check(AsyncTask.GetTask().Parent == this)
168 Вызывает AsyncTask.StartBackgroundTask()
```

<a id="sym-1574561"></a>

## FResolveInfoAsync::DoWork

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 174 · prototype

```
void FResolveInfoAsync::DoWork()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574340)

Комментарий исходника

```
Resolves the specified host name
```

<a id="sym-1574562"></a>

## FResolveInfoAsync::IsComplete

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 183 · function

```
bool FResolveInfoAsync::IsComplete() const
```

AST · строки 183–187

```
186 Возвращает const_cast<FAsyncTask<FResolveInfoAsyncWorker> &>(AsyncTask).IsDone()
```

<a id="sym-1574563"></a>

## FResolveInfoAsync::GetErrorCode

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 194 · function

```
int32 FResolveInfoAsync::GetErrorCode() const
```

AST · строки 194–197

```
196 Возвращает ErrorCode
```

<a id="sym-1574564"></a>

## FResolveInfoAsync::GetResolvedAddress

Source/Runtime/Sockets/Public/IPAddressAsyncResolve.h, строка 204 · function

```
const FInternetAddr & FResolveInfoAsync::GetResolvedAddress() const
```

Границы Ctags · строки 204–207

```
206 Возвращает *Addr
```

<a id="sym-1574565"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Sockets/Public/MultichannelTcpGlobals.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMultichannelTCP,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1574566"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Sockets/Public/MultichannelTcpReceiver.h, строка 21 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnMultichannelTcpReceive,const TArray<uint8> &,uint32,bool)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMultichannelTcpReceive,const TArray<uint8> &,uint32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1574567"></a>

## FMultichannelTcpReceiver::FMultichannelTcpReceiver

Source/Runtime/Sockets/Public/MultichannelTcpReceiver.h, строка 38 · function

```
FMultichannelTcpReceiver::FMultichannelTcpReceiver(FSocket * InSocket,const FOnMultichannelTcpReceive & InReceiveDelegate)
```

AST · строки 38–43

```
39 Инициализирует — : Socket(InSocket) , ReceiveDelegate(InReceiveDelegate)
42 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FMultichannelTCPReceiver"), 8 * 1024, TPri_AboveNormal)
```

<a id="sym-1574568"></a>

## FMultichannelTcpReceiver::~FMultichannelTcpReceiver

Source/Runtime/Sockets/Public/MultichannelTcpReceiver.h, строка 46 · function

```
FMultichannelTcpReceiver::~FMultichannelTcpReceiver()
```

AST · строки 46–53

```
48 Если (Thread)
50   Вызывает Thread->Kill(true)
51   Операция — delete Thread
```

<a id="sym-1574569"></a>

## FMultichannelTcpReceiver::GetBytesReceived

Source/Runtime/Sockets/Public/MultichannelTcpReceiver.h, строка 60 · function

```
int32 FMultichannelTcpReceiver::GetBytesReceived()
```

AST · строки 60–63

```
62 Возвращает BytesReceived
```

<a id="sym-1574570"></a>

## FMultichannelTcpReceiver::Init

Source/Runtime/Sockets/Public/MultichannelTcpReceiver.h, строка 69 · function

```
bool FMultichannelTcpReceiver::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–72

```
71 Возвращает true
```

<a id="sym-1574571"></a>

## FMultichannelTcpReceiver::Run

Source/Runtime/Sockets/Public/MultichannelTcpReceiver.h, строка 74 · function

```
uint32 FMultichannelTcpReceiver::Run()
```

AST · строки 74–111

```
76 Цикл с условием — while (1)
79   Объявляет — FArrayReader Payload;
81   Если (FNFSMessageHeader::ReceivePayload(Payload, FSimpleAbstractSocket_FSocket(Socket)) == false)
85     Выходит из ближайшего цикла или switch — break;
88   Объявляет — uint32 Magic;
90   Операция — Payload << Magic
92   Если (Magic != MultichannelMagic)
94     Вызывает UE_LOGF(LogMultichannelTCP, Error, "Wrong magic.")
96     Выходит из ближайшего цикла или switch — break;
99   Объявляет — uint32 Channel;
100   Операция — Payload << Channel
102   Объявляет — TArray<uint8> InnerPayload;
103   Операция — Payload << InnerPayload
105   Вызывает ReceiveDelegate.Execute(InnerPayload, Channel, Payload.ForceByteSwapping())
107   Вызывает FPlatformAtomics::InterlockedAdd(&BytesReceived, InnerPayload.Num())
110 Возвращает 0
```

<a id="sym-1574572"></a>

## FMultichannelTcpReceiver::Stop

Source/Runtime/Sockets/Public/MultichannelTcpReceiver.h, строка 113 · function

```
void FMultichannelTcpReceiver::Stop()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1574573"></a>

## FMultichannelTcpReceiver::Exit

Source/Runtime/Sockets/Public/MultichannelTcpReceiver.h, строка 114 · function

```
void FMultichannelTcpReceiver::Exit()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1574574"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnMultichannelTcpOkToSend,int32,uint32)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnMultichannelTcpOkToSend,int32,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1574575"></a>

## FMultichannelTcpSender::FMultichannelTcpSender

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 46 · function

```
FMultichannelTcpSender::FMultichannelTcpSender(FSocket * InSocket,const FOnMultichannelTcpOkToSend & InOkToSendDelegate)
```

AST · строки 46–52

```
47 Инициализирует — : BytesSent(0) , Socket(InSocket) , OkToSendDelegate(InOkToSendDelegate)
51 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FMultichannelTCPSender"), 8 * 1024, TPri_AboveNormal)
```

<a id="sym-1574576"></a>

## FMultichannelTcpSender::~FMultichannelTcpSender

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 55 · function

```
FMultichannelTcpSender::~FMultichannelTcpSender()
```

AST · строки 55–62

```
57 Если (Thread)
59   Вызывает Thread->Kill(true)
60   Операция — delete Thread
```

<a id="sym-1574577"></a>

## FMultichannelTcpSender::AttemptResumeSending

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 67 · function

```
void FMultichannelTcpSender::AttemptResumeSending()
```

AST · строки 67–71

```
69 Объявляет — FScopeLock ScopeLock(&SendBuffersCriticalSection);
70 Вызывает AttemptResumeSendingInternal()
```

<a id="sym-1574578"></a>

## FMultichannelTcpSender::GetBytesSent

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 76 · function

```
int32 FMultichannelTcpSender::GetBytesSent()
```

AST · строки 76–79

```
78 Возвращает BytesSent
```

<a id="sym-1574579"></a>

## FMultichannelTcpSender::Send

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 89 · function

```
void FMultichannelTcpSender::Send(const uint8 * Data,int32 Count,uint32 Channel)
```

AST · строки 89–109

```
91 Объявляет — FScopeLock ScopeLock(&SendBuffersCriticalSection);
92 Вызывает check(Count)
94 Объявляет — TArray<uint8>* SendBuffer = SendBuffers.FindRef(Channel);
96 Если (!SendBuffer)
98   Записывает в SendBuffer значение new TArray<uint8>()
99   Вызывает SendBuffers.Add(Channel, SendBuffer)
102 Объявляет — int32 OldCount = SendBuffer->Num();
104 Вызывает SendBuffer->AddUninitialized(Count)
106 Вызывает FMemory::Memcpy(SendBuffer->GetData() + OldCount, Data, Count)
108 Вызывает AttemptResumeSendingInternal()
```

<a id="sym-1574580"></a>

## FMultichannelTcpSender::Init

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 115 · function

```
bool FMultichannelTcpSender::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–118

```
117 Возвращает true
```

<a id="sym-1574581"></a>

## FMultichannelTcpSender::Run

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 120 · function

```
uint32 FMultichannelTcpSender::Run()
```

AST · строки 120–201

```
122 Цикл с условием — while (1)
124   Объявляет — TArray<uint8> Data;
125   Объявляет — uint32 Channel = 0;
127   Объявляет — FScopedEvent* LocalEventToRestart = NULL;
129   Объявляет — FScopeLock ScopeLock(&SendBuffersCriticalSection);
131   Объявляет — TArray<uint8>* SendBuffer = NULL;
133   Цикл — for (TMap<uint32, TArray<uint8>*>::TIterator It(SendBuffers); It; ++It)
135     Вызывает check(It.Value()->Num())
137     Если (!SendBuffer || It.Key() < Channel)
139       Записывает в Channel значение It.Key()
140       Записывает в SendBuffer значение It.Value()
144   Если (SendBuffer)
146     Объявляет — int32 Num = SendBuffer->Num();
147     Вызывает check(Num > 0)
149     Объявляет — int32 Size = FMath::Min<int32>(Num, MaxPacket);
151     Если (OkToSendDelegate.Execute(Size, Channel))
153       Вызывает Data.AddUninitialized(Size)
154       Вызывает FMemory::Memcpy(Data.GetData(), SendBuffer->GetData(), Size)
156       Если (Size < Num)
158         Вызывает SendBuffer->RemoveAt(0, Size)
160       Иначе
162         Операция — delete SendBuffer
164         Вызывает SendBuffers.Remove(Channel)
167       Вызывает check(Data.Num())
170   Иначе
172     Записывает в LocalEventToRestart значение new FScopedEvent()
173     Записывает в EventToRestart значение LocalEventToRestart
177   Если (Data.Num())
179     Объявляет — FBufferArchive Ar;
181     Объявляет — uint32 Magic = MultichannelMagic;
183     Операция — Ar << Magic
184     Операция — Ar << Channel
185     Операция — Ar << Data
187     Если (!FNFSMessageHeader::WrapAndSendPayload(Ar, FSimpleAbstractSocket_FSocket(Socket)))
189       Вызывает UE_LOGF(LogMultichannelTCP, Error, "Failed to send payload.")
191       Выходит из ближайшего цикла или switch — break;
194     Вызывает FPlatformAtomics::InterlockedAdd(&BytesSent, Data.Num())
197   Операция — delete LocalEventToRestart
200 Возвращает 0
```

<a id="sym-1574582"></a>

## FMultichannelTcpSender::Stop

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 203 · function

```
void FMultichannelTcpSender::Stop()
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1574583"></a>

## FMultichannelTcpSender::Exit

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 205 · function

```
void FMultichannelTcpSender::Exit()
```

AST · строки 205–213

```
207 Объявляет — FScopeLock ScopeLock(&SendBuffersCriticalSection);
209 Цикл — for (TMap<uint32, TArray<uint8>*>::TIterator It(SendBuffers); It; ++It)
211   Операция — delete It.Value()
```

<a id="sym-1574584"></a>

## FMultichannelTcpSender::AttemptResumeSendingInternal

Source/Runtime/Sockets/Public/MultichannelTcpSender.h, строка 218 · function

```
void FMultichannelTcpSender::AttemptResumeSendingInternal()
```

AST · строки 218–226

```
220 Если (EventToRestart)
222   Объявляет — FScopedEvent* LocalEventToRestart = EventToRestart;
223   Записывает в EventToRestart значение NULL
224   Вызывает LocalEventToRestart->Trigger()
```

<a id="sym-1574585"></a>

## FMultichannelTcpSocket::FMultichannelTcpSocket

Source/Runtime/Sockets/Public/MultichannelTcpSocket.h, строка 42 · function

```
FMultichannelTcpSocket::FMultichannelTcpSocket(FSocket * InSocket,uint64 InBandwidthLatencyProduct)
```

AST · строки 42–48

```
43 Инициализирует — : BandwidthLatencyProduct(InBandwidthLatencyProduct) , RemoteReceiverBytesReceived(0) , Receiver(InSocket, FOnMultichannelTcpReceive::CreateRaw(this, &FMultichannelTcpSocket::HandleReceiverReceive)) , Sender(InSocket, FOnMultichannelTcpOkToSend::CreateRaw(this, &FMultichannelTcpSocket::HandleSenderOkToSend)) , Socket(InSocket)
48 Пустое тело функции.
```

<a id="sym-1574586"></a>

## FMultichannelTcpSocket::BlockingReceive

Source/Runtime/Sockets/Public/MultichannelTcpSocket.h, строка 61 · function

```
int32 FMultichannelTcpSocket::BlockingReceive(uint8 * Data,int32 Count,uint32 Channel)
```

AST · строки 61–115

```
63 Вызывает check((Channel != ControlChannel) && Data)
65 Если (Count > 0)
67   Цикл — for (int32 Attempt = 0; Attempt < 2; Attempt++)
69     Объявляет — FScopedEvent* LocalEventToRestart = NULL;
71     Объявляет — FScopeLock ScopeLock(&ReceiveBuffersCriticalSection);
73     Объявляет — FReceiveBuffer* ChannelBuffer = ReceiveBuffers.FindRef(Channel);
75     Если (!ChannelBuffer)
77       Записывает в ChannelBuffer значение new FReceiveBuffer()
79       Вызывает ReceiveBuffers.Add(Channel, ChannelBuffer)
83     Вызывает check(!ChannelBuffer->EventToResumeWhenDataIsReady && !ChannelBuffer->BytesRequiredToResume)
85     Если (ChannelBuffer->Buffer.Num() >= Count)
87       Вызывает FMemory::Memcpy(Data, ChannelBuffer->Buffer.GetData(), Count)
89       Если (ChannelBuffer->Buffer.Num() == Count)
91         Вызывает ReceiveBuffers.Remove(Channel)
93       Иначе
95         Вызывает ChannelBuffer->Buffer.RemoveAt(0, Count)
98       Возвращает Count
101     Если (!Attempt)
103       Записывает в LocalEventToRestart значение new FScopedEvent()
105       Записывает в ChannelBuffer->EventToResumeWhenDataIsReady значение LocalEventToRestart
106       Записывает в ChannelBuffer->BytesRequiredToResume значение Count
110     Операция — delete LocalEventToRestart
114 Возвращает 0
```

<a id="sym-1574587"></a>

## FMultichannelTcpSocket::DataAvailable

Source/Runtime/Sockets/Public/MultichannelTcpSocket.h, строка 125 · function

```
int32 FMultichannelTcpSocket::DataAvailable(uint32 Channel)
```

AST · строки 125–132

```
127 Объявляет — FScopeLock ScopeLock(&ReceiveBuffersCriticalSection);
129 Объявляет — FReceiveBuffer* ChannelBuffer = ReceiveBuffers.FindRef(Channel);
131 Возвращает ChannelBuffer ? ChannelBuffer->Buffer.Num() : 0
```

<a id="sym-1574588"></a>

## FMultichannelTcpSocket::PollingReceive

Source/Runtime/Sockets/Public/MultichannelTcpSocket.h, строка 145 · function

```
int32 FMultichannelTcpSocket::PollingReceive(uint8 * Data,int32 MaxCount,uint32 Channel)
```

AST · строки 145–174

```
147 Вызывает check(Channel != ControlChannel && Data && MaxCount > 0)
149 Объявляет — FScopeLock ScopeLock(&ReceiveBuffersCriticalSection);
151 Объявляет — FReceiveBuffer* ChannelBuffer = ReceiveBuffers.FindRef(Channel);
153 Если (!ChannelBuffer)
155   Возвращает 0
158 Вызывает check(!ChannelBuffer->EventToResumeWhenDataIsReady && !ChannelBuffer->BytesRequiredToResume && ChannelBuffer->Buffer.Num())
160 Объявляет — int32 Count = FMath::Min<int32>(ChannelBuffer->Buffer.Num(), MaxCount);
162 Вызывает FMemory::Memcpy(Data, ChannelBuffer->Buffer.GetData(), Count)
164 Если (ChannelBuffer->Buffer.Num() == Count)
166   Вызывает ReceiveBuffers.Remove(Channel)
168 Иначе
170   Вызывает ChannelBuffer->Buffer.RemoveAt(0, Count)
173 Возвращает Count
```

<a id="sym-1574589"></a>

## FMultichannelTcpSocket::Send

Source/Runtime/Sockets/Public/MultichannelTcpSocket.h, строка 186 · function

```
void FMultichannelTcpSocket::Send(const uint8 * Data,int32 Count,uint32 Channel)
```

AST · строки 186–190

```
188 Вызывает check((Channel != ControlChannel) && Data && Count)
189 Вызывает Sender.Send(Data, Count, Channel)
```

<a id="sym-1574590"></a>

## FMultichannelTcpSocket::FReceiveBuffer::FReceiveBuffer

Source/Runtime/Sockets/Public/MultichannelTcpSocket.h, строка 207 · function

```
FMultichannelTcpSocket::FReceiveBuffer::FReceiveBuffer()
```

AST · строки 207–210

```
208 Инициализирует — : BytesRequiredToResume(0) , EventToResumeWhenDataIsReady(NULL)
210 Пустое тело функции.
```

<a id="sym-1574591"></a>

## FMultichannelTcpSocket::HandleReceiverReceive

Source/Runtime/Sockets/Public/MultichannelTcpSocket.h, строка 214 · function

```
void FMultichannelTcpSocket::HandleReceiverReceive(const TArray<uint8> & Payload,uint32 Channel,bool bForceByteswapping)
```

AST · строки 214–260

```
216 Если (Channel == ControlChannel)
218   Объявляет — FMemoryReader Ar(Payload);
220   Вызывает Ar.SetByteSwapping(bForceByteswapping)
222   Объявляет — uint64 RemoteBytesReceived;
223   Операция — Ar << RemoteBytesReceived
225   Записывает в RemoteReceiverBytesReceived значение RemoteBytesReceived
227   Вызывает Sender.AttemptResumeSending()
229   Завершает вызов без значения
234 Объявляет — FScopeLock ScopeLock(&ReceiveBuffersCriticalSection);
235 Объявляет — FReceiveBuffer* ChannelBuffer = ReceiveBuffers.FindRef(Channel);
237 Если (!ChannelBuffer)
239   Записывает в ChannelBuffer значение new FReceiveBuffer()
240   Вызывает ReceiveBuffers.Add(Channel, ChannelBuffer)
243 Обновляет ChannelBuffer->Buffer операцией += с Payload
245 Если (ChannelBuffer->Buffer.Num() >= ChannelBuffer->BytesRequiredToResume && ChannelBuffer->EventToResumeWhenDataIsReady)
247   Вызывает ChannelBuffer->EventToResumeWhenDataIsReady->Trigger()
248   Записывает в ChannelBuffer->EventToResumeWhenDataIsReady значение NULL
249   Записывает в ChannelBuffer->BytesRequiredToResume значение 0
255 Объявляет — FBufferArchive Ar;
256 Объявляет — uint64 BytesReceived = Receiver.GetBytesReceived();
257 Операция — Ar << BytesReceived
258 Вызывает Sender.Send(Ar.GetData(), Ar.Num(), ControlChannel)
```

<a id="sym-1574592"></a>

## FMultichannelTcpSocket::HandleSenderOkToSend

Source/Runtime/Sockets/Public/MultichannelTcpSocket.h, строка 263 · function

```
bool FMultichannelTcpSocket::HandleSenderOkToSend(int32 PayloadSize,uint32 Channel)
```

AST · строки 263–273

```
265 Если (Channel == ControlChannel)
267   Возвращает true
270 Объявляет — bool Result = (Sender.GetBytesSent() + PayloadSize) < (RemoteReceiverBytesReceived + BandwidthLatencyProduct);
272 Возвращает Result
```

<a id="sym-1574593"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 82 · prototype

```
ENUM_CLASS_FLAGS(EConnectionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1574594"></a>

## FSimpleAbstractSocket::Receive

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 98 · prototype

```
bool FSimpleAbstractSocket::Receive(uint8 * Results,int32 Size) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574595"></a>

## FSimpleAbstractSocket::Send

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 105 · prototype

```
bool FSimpleAbstractSocket::Send(const uint8 * Buffer,int32 Size) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574596"></a>

## FSimpleAbstractSocket::GetMagic

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 107 · prototype

```
uint32 FSimpleAbstractSocket::GetMagic() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574597"></a>

## FSimpleAbstractSocket::~FSimpleAbstractSocket

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 109 · prototype

```
FSimpleAbstractSocket::~FSimpleAbstractSocket()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574598"></a>

## FSimpleAbstractSocket_FSocket::FSimpleAbstractSocket_FSocket

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 124 · function

```
FSimpleAbstractSocket_FSocket::FSimpleAbstractSocket_FSocket(class FSocket * InSocket)
```

AST · строки 124–127

```
125 Инициализирует — : Socket(InSocket)
126 Пустое тело функции.
```

<a id="sym-1574599"></a>

## FSimpleAbstractSocket_FSocket::Receive

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 128 · prototype

```
bool FSimpleAbstractSocket_FSocket::Receive(uint8 * Results,int32 Size) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574362)

<a id="sym-1574600"></a>

## FSimpleAbstractSocket_FSocket::Send

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 129 · prototype

```
bool FSimpleAbstractSocket_FSocket::Send(const uint8 * Buffer,int32 Size) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574363)

<a id="sym-1574601"></a>

## FSimpleAbstractSocket_FSocket::GetMagic

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 130 · function

```
uint32 FSimpleAbstractSocket_FSocket::GetMagic() const
```

AST · строки 130–133

```
132 Возвращает 0x9E2B83C1
```

<a id="sym-1574602"></a>

## FSimpleAbstractSocket_FMultichannelTCPSocket::FSimpleAbstractSocket_FMultichannelTCPSocket

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 154 · function

```
FSimpleAbstractSocket_FMultichannelTCPSocket::FSimpleAbstractSocket_FMultichannelTCPSocket(class FMultichannelTcpSocket * InSocket,uint32 InSendChannel,uint32 InReceiveChannel=0)
```

AST · строки 154–161

```
155 Инициализирует — : Socket(InSocket) , SendChannel(InSendChannel) , ReceiveChannel(InReceiveChannel ? InReceiveChannel : InSendChannel)
159 Вызывает check(SendChannel)
160 Вызывает check(ReceiveChannel)
```

<a id="sym-1574603"></a>

## FSimpleAbstractSocket_FMultichannelTCPSocket::Receive

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 162 · prototype

```
bool FSimpleAbstractSocket_FMultichannelTCPSocket::Receive(uint8 * Results,int32 Size) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574364)

<a id="sym-1574604"></a>

## FSimpleAbstractSocket_FMultichannelTCPSocket::Send

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 163 · prototype

```
bool FSimpleAbstractSocket_FMultichannelTCPSocket::Send(const uint8 * Buffer,int32 Size) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574365)

<a id="sym-1574605"></a>

## FSimpleAbstractSocket_FMultichannelTCPSocket::GetMagic

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 164 · function

```
uint32 FSimpleAbstractSocket_FMultichannelTCPSocket::GetMagic() const
```

AST · строки 164–167

```
166 Возвращает 0x9E2B83C2
```

<a id="sym-1574606"></a>

## FNFSMessageHeader::FNFSMessageHeader

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 183 · function

```
FNFSMessageHeader::FNFSMessageHeader(const FSimpleAbstractSocket & InSocket)
```

AST · строки 183–188

```
184 Инициализирует — : Magic(InSocket.GetMagic()) , PayloadSize(0) , PayloadCrc(0)
187 Пустое тело функции.
```

<a id="sym-1574607"></a>

## FNFSMessageHeader::FNFSMessageHeader

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 191 · function

```
FNFSMessageHeader::FNFSMessageHeader(const FSimpleAbstractSocket & InSocket,const TArray<uint8> & Payload)
```

AST · строки 191–198

```
192 Инициализирует — : Magic(InSocket.GetMagic())
195 Записывает в PayloadSize значение Payload.Num()
196 Вызывает check(PayloadSize)
197 Записывает в PayloadCrc значение FCrc::MemCrc_DEPRECATED(Payload.GetData(), Payload.Num())
```

<a id="sym-1574608"></a>

## operator <<

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 201 · function

```
FArchive & operator <<(FArchive & Ar,FNFSMessageHeader & Header)
```

Границы Ctags · строки 201–225

```
203 Объявляет — uint32 DesiredMagic = Header.Magic;
204 Операция — Ar << Header.Magic
205 Если (Ar.IsLoading())
207   Вызывает check(DesiredMagic)
208   Если (Header.Magic != DesiredMagic)
210     Объявляет — uint32 DesiredMagicSwapped = BYTESWAP_ORDER32(DesiredMagic);
211     Вызывает check(DesiredMagic != DesiredMagicSwapped)
212     Если (Header.Magic == DesiredMagicSwapped)
214       Вызывает Ar.SetByteSwapping(!Ar.ForceByteSwapping())
215       Записывает в Header.Magic значение DesiredMagic
219 Если (Header.Magic == DesiredMagic)
221   Операция — Ar << Header.PayloadSize
222   Операция — Ar << Header.PayloadCrc
224 Возвращает Ar
```

<a id="sym-1574609"></a>

## FNFSMessageHeader::WrapAndSendPayload

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 237 · prototype

```
bool FNFSMessageHeader::WrapAndSendPayload(const TArray<uint8> & Payload,const FSimpleAbstractSocket & Socket)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574366)

Комментарий исходника

```
This function will create a header for the payload, then send the header and 
payload over the network

@param Payload Bytes to send over the network
@param Socket Connection to send the header and payload 

@return true if successful
```

<a id="sym-1574610"></a>

## FNFSMessageHeader::ReceivePayload

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 247 · prototype

```
bool FNFSMessageHeader::ReceivePayload(FArrayReader & OutPayload,const FSimpleAbstractSocket & Socket)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574367)

Комментарий исходника

```
This function will receive a header, and then the payload array from the network

@param OutPayload The archive to read into (the response is APPENDed to any data in the archive already, and the archive will be seeked to the start of new data)
@param Socket The socket to read from

@return true if successful
```

<a id="sym-1574611"></a>

## FNFSMessageHeader::SendPayloadAndReceiveResponse

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 259 · prototype

```
bool FNFSMessageHeader::SendPayloadAndReceiveResponse(const TArray<uint8> & Payload,class FArrayReader & Response,const FSimpleAbstractSocket & Socket)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574368)

Комментарий исходника

```
This function will send a payload data (with header) and wait for a response, serializing
the response to a FBufferArchive

@param Payload Bytes to send over the network
@param Response The archive to read the response into
@param Socket Connection to send the header and payload 

@return true if successful
```

<a id="sym-1574612"></a>

## FFileInfo::FFileInfo

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 275 · function

```
FFileInfo::FFileInfo()
```

AST · строки 275–282

```
276 Инициализирует — : FileExists(false) , ReadOnly(false) , TimeStamp(FDateTime::MinValue()) , AccessTimeStamp(FDateTime::MinValue()) , Size(-1)
281 Пустое тело функции.
```

<a id="sym-1574613"></a>

## FNetworkFileArchive::FNetworkFileArchive

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 291 · function

```
FNetworkFileArchive::FNetworkFileArchive(uint32 Command)
```

AST · строки 291–295

```
294 Операция — *this << Command
```

<a id="sym-1574614"></a>

## operator <<

Source/Runtime/Sockets/Public/NetworkMessage.h, строка 298 · function

```
FNetworkFileArchive & operator <<(FNetworkFileArchive & Ar,const TCHAR * & Str)
```

Границы Ctags · строки 298–303

```
300 Объявляет — FString Temp(Str);
301 Операция — Ar << Temp
302 Возвращает Ar
```

<a id="sym-1574615"></a>

## FServerTOC::~FServerTOC

Source/Runtime/Sockets/Public/ServerTOC.h, строка 23 · prototype

```
FServerTOC::~FServerTOC()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574369)

Комментарий исходника

```
Destructor. Destroys directories.
```

<a id="sym-1574616"></a>

## FServerTOC::AddFileOrDirectory

Source/Runtime/Sockets/Public/ServerTOC.h, строка 31 · prototype

```
void FServerTOC::AddFileOrDirectory(const FString & Filename,const FDateTime & Timestamp)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574370)

Комментарий исходника

```
Adds a file or directory to TOC.

@param Filename File name or directory name to add.
@param Timestamp File timestamp. Directories should have this set to 0.
```

<a id="sym-1574617"></a>

## FServerTOC::FindFile

Source/Runtime/Sockets/Public/ServerTOC.h, строка 39 · prototype

```
const FDateTime * FServerTOC::FindFile(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574372)

Комментарий исходника

```
Finds a file in TOC.

@param Filename File name to find.
@return Pointer to a timestamp if the file was found, NULL otherwise.
```

<a id="sym-1574618"></a>

## FServerTOC::FindDirectory

Source/Runtime/Sockets/Public/ServerTOC.h, строка 47 · prototype

```
const FDirectory * FServerTOC::FindDirectory(const FString & Directory) const
```

Комментарий исходника

```
Finds a directory in TOC.

@param Directory Directory to find.
@return Pointer to a FDirectory if the directory was found, NULL otherwise.
```

<a id="sym-1574619"></a>

## FServerTOC::FindDirectory

Source/Runtime/Sockets/Public/ServerTOC.h, строка 56 · prototype

```
FDirectory * FServerTOC::FindDirectory(const FString & Directory)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574373)

Комментарий исходника

```
Finds a directory in TOC non const version used internally 
see FindDirectory

@param Directory Directory to find
@return pointer to a FDirectory if the directory was found, null otherwise
```

<a id="sym-1574620"></a>

## FServerTOC::RemoveFileOrDirectory

Source/Runtime/Sockets/Public/ServerTOC.h, строка 59 · prototype

```
int32 FServerTOC::RemoveFileOrDirectory(const FString & Filename)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574371)

<a id="sym-1574621"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSockets,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1574622"></a>

## ISocketSubsystem::Get

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 64 · prototype

```
ISocketSubsystem * ISocketSubsystem::Get(const FName & SubsystemName=NAME_None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574381)

Комментарий исходника

```
Get the singleton socket subsystem for the given named subsystem
```

<a id="sym-1574623"></a>

## ISocketSubsystem::ShutdownAllSystems

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 69 · prototype

```
void ISocketSubsystem::ShutdownAllSystems()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574380)

Комментарий исходника

```
Shutdown all registered subsystems
```

<a id="sym-1574624"></a>

## ISocketSubsystem::ISocketSubsystem

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 72 · prototype

```
ISocketSubsystem::ISocketSubsystem()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574376)

<a id="sym-1574625"></a>

## ISocketSubsystem::~ISocketSubsystem

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 73 · prototype

```
ISocketSubsystem::~ISocketSubsystem()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574377)

<a id="sym-1574626"></a>

## ISocketSubsystem::Init

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 82 · prototype

```
bool ISocketSubsystem::Init(FString & Error)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574627"></a>

## ISocketSubsystem::Shutdown

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 87 · prototype

```
void ISocketSubsystem::Shutdown()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574628"></a>

## ISocketSubsystem::CreateSocket

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 98 · function

```
FSocket * ISocketSubsystem::CreateSocket(const FName & SocketType,const FString & SocketDescription,bool bForceUDP=false)
```

AST · строки 98–102

```
100 Объявляет — const FName NoProtocolTypeName(NAME_None);
101 Возвращает CreateSocket(SocketType, SocketDescription, NoProtocolTypeName)
```

<a id="sym-1574629"></a>

## ISocketSubsystem::CreateSocket

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 114 · function

```
FSocket * ISocketSubsystem::CreateSocket(const FName & SocketType,const FString & SocketDescription,ESocketProtocolFamily ProtocolType)
```

AST · строки 114–117

```
116 Возвращает CreateSocket(SocketType, SocketDescription, GetProtocolNameFromFamily(ProtocolType))
```

<a id="sym-1574630"></a>

## ISocketSubsystem::CreateSocket

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 128 · prototype

```
FSocket * ISocketSubsystem::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolName)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574631"></a>

## ISocketSubsystem::CreateUniqueSocket

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 140 · prototype

```
FUniqueSocket ISocketSubsystem::CreateUniqueSocket(const FName & SocketType,const FString & SocketDescription,bool bForceUDP=false)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574378)

Комментарий исходника

```
Creates a socket wrapped in a unique pointer that will call DestroySocket automatically - do not call it explicitly!
This SocketSubsystem must also outlive the sockets it creates.

@Param SocketType type of socket to create (DGram, Stream, etc)
@param SocketDescription debug description
@param bForceUDP overrides any platform specific protocol with UDP instead

@return the new socket or NULL if failed
```

<a id="sym-1574632"></a>

## ISocketSubsystem::CreateUniqueSocket

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 152 · prototype

```
FUniqueSocket ISocketSubsystem::CreateUniqueSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolName)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574379)

Комментарий исходника

```
Creates a socket using the given protocol name,  wrapped in a unique pointer that will call DestroySocket automatically - do not call it explicitly!
This SocketSubsystem must also outlive the sockets it creates.

@Param SocketType type of socket to create (DGram, Stream, etc)
@param SocketDescription debug description
@param ProtocolName the name of the internet protocol to use for this socket. None should be handled.

@return the new socket or NULL if failed
```

<a id="sym-1574633"></a>

## ISocketSubsystem::CreateResolveInfoCached

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 161 · prototype

```
class:FResolveInfoCached * ISocketSubsystem::CreateResolveInfoCached(TSharedPtr<FInternetAddr> Addr) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574401)

Комментарий исходника

```
Creates a resolve info cached struct to hold the resolved address

@Param Addr address to resolve for the socket subsystem

@return the new resolved address or NULL if failed
```

<a id="sym-1574634"></a>

## ISocketSubsystem::DestroySocket

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 168 · prototype

```
void ISocketSubsystem::DestroySocket(FSocket * Socket)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574635"></a>

## ISocketSubsystem::GetAddressInfo

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 187 · function

```
FAddressInfoResult ISocketSubsystem::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName=nullptr,EAddressInfoFlags QueryFlags=EAddressInfoFlags::Default,ESocketProtocolFamily ProtocolType=ESocketProtocolFamily::None,ESocketType SocketType=ESocketType::SOCKTYPE_Unknown)
```

AST · строки 187–193

```
192 Возвращает GetAddressInfo(HostName, ServiceName, QueryFlags, GetProtocolNameFromFamily(ProtocolType), SocketType)
```

<a id="sym-1574636"></a>

## ISocketSubsystem::GetAddressInfo

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 214 · prototype

```
FAddressInfoResult ISocketSubsystem::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName=nullptr,EAddressInfoFlags QueryFlags=EAddressInfoFlags::Default,const FName ProtocolTypeName=NAME_None,ESocketType SocketType=ESocketType::SOCKTYPE_Unknown)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574637"></a>

## ISocketSubsystem::GetAddressInfoAsync

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 242 · prototype

```
void ISocketSubsystem::GetAddressInfoAsync(FAsyncGetAddressInfoCallback Callback,const TCHAR * HostName,const TCHAR * ServiceName=nullptr,EAddressInfoFlags QueryFlags=EAddressInfoFlags::Default,const FName ProtocolTypeName=NAME_None,ESocketType SocketType=ESocketType::SOCKTYPE_Unknown)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574388)

Комментарий исходника

```
Async variant of GetAddressInfo that fetches the data from the above function in an 
asynchronous task executed on an available background thread.

On Completion, this fires a callback function that will be executed on the same thread as
the task's execution. The caller is responsible for either dispatching the result to the thread of their choosing
or to allow the result callback execute on the task's thread.

This function allows for specifying FNames for the protocol type, allowing for support of other
platform protocols

@param Callback the callback function to fire when this query completes. Contains the FAddressInfoResult structure.
@param HostName string version of the queryable hostname or ip address
@param ServiceName string version of a service name ("http") or a port number ("80")
@param QueryFlags What flags are used in making the getaddrinfo call. Several flags can be used at once by
                  bitwise OR-ing the flags together.
                  Platforms are required to translate this value into a the correct flag representation.
@param ProtocolTypeName Used to limit results from the call. Specifying None will search all valid protocols.
				   Callers will find they rarely have to specify this flag.
@param SocketType What socket type should the results be formatted for. This typically does not change any
                  formatting results and can be safely left to the default value.
```

<a id="sym-1574638"></a>

## ISocketSubsystem::GetAddressFromString

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 258 · prototype

```
TSharedPtr<FInternetAddr> ISocketSubsystem::GetAddressFromString(const FString & InAddress)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574639"></a>

## ISocketSubsystem::GetHostByName

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 268 · function

```
ESocketErrors ISocketSubsystem::GetHostByName(const ANSICHAR * HostName,FInternetAddr & OutAddr)
```

AST · строки 268–278

```
270 Объявляет — FAddressInfoResult GAIResult = GetAddressInfo(ANSI_TO_TCHAR(HostName), nullptr, EAddressInfoFlags::Default, NAME_None);
271 Если (GAIResult.Results.Num() > 0)
273   Вызывает OutAddr.SetRawIp(GAIResult.Results[0].Address->GetRawIp())
274   Возвращает SE_NO_ERROR
277 Возвращает SE_HOST_NOT_FOUND
```

<a id="sym-1574640"></a>

## ISocketSubsystem::GetHostByName

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 287 · prototype

```
class:FResolveInfo * ISocketSubsystem::GetHostByName(const ANSICHAR * HostName)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574392)

Комментарий исходника

```
Creates a platform specific async hostname resolution object

@param HostName the name of the host to look up

@return the resolve info to query for the address
```

<a id="sym-1574641"></a>

## ISocketSubsystem::RequiresChatDataBeSeparate

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 294 · prototype

```
bool ISocketSubsystem::RequiresChatDataBeSeparate()
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574642"></a>

## ISocketSubsystem::RequiresEncryptedPackets

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 300 · prototype

```
bool ISocketSubsystem::RequiresEncryptedPackets()
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574643"></a>

## ISocketSubsystem::GetHostName

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 309 · prototype

```
bool ISocketSubsystem::GetHostName(FString & HostName)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574644"></a>

## ISocketSubsystem::CreateInternetAddr

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 317 · function

```
TSharedRef<FInternetAddr> ISocketSubsystem::CreateInternetAddr(uint32 Address,uint32 Port=0)
```

AST с фрагментами · строки 317–325

```
319 Объявляет — TSharedRef<FInternetAddr> ReturnAddr = CreateInternetAddr();
320 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ReturnAddr->SetIp(Address);
322 Вызывает ReturnAddr->SetPort(Port)
323 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return ReturnAddr;
```

<a id="sym-1574645"></a>

## ISocketSubsystem::CreateInternetAddr

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 330 · prototype

```
TSharedRef<FInternetAddr> ISocketSubsystem::CreateInternetAddr()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574646"></a>

## ISocketSubsystem::CreateInternetAddr

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 335 · function

```
TSharedRef<FInternetAddr> ISocketSubsystem::CreateInternetAddr(const FName ProtocolType)
```

Возвращает результат CreateInternetAddr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–339

```
338 Возвращает CreateInternetAddr()
```

<a id="sym-1574647"></a>

## ISocketSubsystem::CreateRecvMulti

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 349 · prototype

```
TUniquePtr<FRecvMulti> ISocketSubsystem::CreateRecvMulti(int32 MaxNumPackets,int32 MaxPacketSize,ERecvMultiFlags Flags=ERecvMultiFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574403)

Комментарий исходника

```
Create a platform specific FRecvMulti representation

@param MaxNumPackets			The maximum number of packet receives supported
@param MaxPacketSize			The maximum supported packet size
@param Flags					Flags for specifying how FRecvMulti should be initialized (for e.g. retrieving timestamps)
@return						Returns the platform specific FRecvMulti instance
```

<a id="sym-1574648"></a>

## ISocketSubsystem::HasNetworkDevice

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 355 · prototype

```
bool ISocketSubsystem::HasNetworkDevice()
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574649"></a>

## ISocketSubsystem::GetSocketAPIName

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 361 · prototype

```
const TCHAR * ISocketSubsystem::GetSocketAPIName() const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574650"></a>

## ISocketSubsystem::GetLastErrorCode

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 366 · prototype

```
ESocketErrors ISocketSubsystem::GetLastErrorCode()
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574651"></a>

## ISocketSubsystem::TranslateErrorCode

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 371 · prototype

```
ESocketErrors ISocketSubsystem::TranslateErrorCode(int32 Code)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574652"></a>

## ISocketSubsystem::GetSocketError

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 381 · prototype

```
const TCHAR * ISocketSubsystem::GetSocketError(ESocketErrors Code=SE_GET_LAST_ERROR_CODE)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574402)

Комментарий исходника

```
Returns a human readable string from an error code

@param Code the error code to check
```

<a id="sym-1574653"></a>

## ISocketSubsystem::GetLocalAdapterAddresses

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 392 · prototype

```
bool ISocketSubsystem::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574391)

Комментарий исходника

```
Gets the list of addresses associated with the adapters on the local computer.
Unlike GetLocalHostAddr, this function does not give preferential treatment to multihome options in results.
It's encouraged that users check for multihome before using the results of this function.

@param OutAddresses - Will hold the address list.

@return true on success, false otherwise.
```

<a id="sym-1574654"></a>

## ISocketSubsystem::GetLocalBindAddr

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 400 · prototype

```
TSharedRef<FInternetAddr> ISocketSubsystem::GetLocalBindAddr(FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574394)

Комментарий исходника

```
Get a local IP to bind to.

Typically, it is better to use GetLocalBindAddresses as it better supports hybrid network functionality
and less chances for connections to fail due to mismatched protocols.
```

<a id="sym-1574655"></a>

## ISocketSubsystem::GetLocalBindAddresses

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 409 · prototype

```
TArray<TSharedRef<FInternetAddr>> ISocketSubsystem::GetLocalBindAddresses()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574389)

Комментарий исходника

```
Get bindable addresses that this machine can use as reported by GetAddressInfo with the BindableAddress flag.
This will return the various any address for usage. If multihome has been specified, only the multihome address
will be returned in the array.

@return If GetAddressInfo succeeded or multihome is specified, an array of addresses that can be binded on. Failure returns an empty array.
```

<a id="sym-1574656"></a>

## ISocketSubsystem::BindNextPort

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 421 · prototype

```
int32 ISocketSubsystem::BindNextPort(FSocket * Socket,FInternetAddr & Addr,int32 PortCount,int32 PortIncrement)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574384)

Комментарий исходника

```
Bind to next available port.

@param Socket The socket that that will bind to the port
@param Addr The local address and port that is being bound to (usually the result of GetLocalBindAddr()). This addresses port number will be modified in place
@param PortCount How many ports to try
@param PortIncrement The amount to increase the port number by on each attempt

@return The bound port number, or 0 on failure
```

<a id="sym-1574657"></a>

## ISocketSubsystem::GetLocalHostAddr

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 435 · prototype

```
TSharedRef<FInternetAddr> ISocketSubsystem::GetLocalHostAddr(FOutputDevice & Out,bool & bCanBindAll)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574393)

Комментарий исходника

```
Uses the platform specific look up to determine the host address

To better support multiple network interfaces and remove ambiguity between address protocols, 
it is encouraged to use GetLocalAdapterAddresses to determine machine addresses. 
Be sure to check GetMultihomeAddress ahead of time.

@param Out the output device to log messages to
@param bCanBindAll true if all can be bound (no primarynet), false otherwise

@return The local host address
```

<a id="sym-1574658"></a>

## ISocketSubsystem::GetMultihomeAddress

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 445 · prototype

```
bool ISocketSubsystem::GetMultihomeAddress(TSharedRef<FInternetAddr> & Addr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574395)

Комментарий исходника

```
Returns the multihome address if the flag is present and valid. For ease of use, 
this function will check validity of the address for the caller.

@param Addr the address structure which will have the Multihome address in it if set.

@return If the multihome address was set and valid
```

<a id="sym-1574659"></a>

## ISocketSubsystem::GetHostByNameFromCache

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 455 · prototype

```
bool ISocketSubsystem::GetHostByNameFromCache(const ANSICHAR * HostName,TSharedPtr<class FInternetAddr> & Addr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574396)

Комментарий исходника

```
Checks the host name cache for an existing entry (faster than resolving again)

@param HostName the host name to search for
@param Addr the out param that the IP will be copied to

@return true if the host was found, false otherwise
```

<a id="sym-1574660"></a>

## ISocketSubsystem::AddHostNameToCache

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 463 · prototype

```
void ISocketSubsystem::AddHostNameToCache(const ANSICHAR * HostName,TSharedPtr<class FInternetAddr> Addr)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574397)

Комментарий исходника

```
Stores the ip address with the matching host name

@param HostName the host name to search for
@param Addr the IP that will be copied from
```

<a id="sym-1574661"></a>

## ISocketSubsystem::RemoveHostNameFromCache

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 470 · prototype

```
void ISocketSubsystem::RemoveHostNameFromCache(const ANSICHAR * HostName)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574398)

Комментарий исходника

```
Removes the host name to ip mapping from the cache

@param HostName the host name to search for
```

<a id="sym-1574662"></a>

## ISocketSubsystem::IsSocketRecvMultiSupported

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 475 · prototype

```
bool ISocketSubsystem::IsSocketRecvMultiSupported() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574404)

Комментарий исходника

```
Returns true if FSocket::RecvMulti is supported by this socket subsystem
```

<a id="sym-1574663"></a>

## ISocketSubsystem::IsSocketWaitSupported

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 481 · prototype

```
bool ISocketSubsystem::IsSocketWaitSupported() const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574664"></a>

## ISocketSubsystem::TranslatePacketTimestamp

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 491 · prototype

```
double ISocketSubsystem::TranslatePacketTimestamp(const FPacketTimestamp & Timestamp,ETimestampTranslation Translation=ETimestampTranslation::LocalTimestamp)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574405)

Комментарий исходника

```
Converts a platform packet timestamp, into a local timestamp, or into a time delta etc.

@param Timestamp		The timestamp to translate
@param Translation	The type of translation to perform on the timestamp (time delta is usually faster than local timestamp)
@return				Returns the translated timestamp or delta
```

<a id="sym-1574665"></a>

## ISocketSubsystem::IsRecvFromWithPktInfoSupported

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 497 · prototype

```
bool ISocketSubsystem::IsRecvFromWithPktInfoSupported() const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574406)

Комментарий исходника

```
Returns true if FSocket::RecvFromWithPktInfo is supported by this socket subsystem.
```

<a id="sym-1574666"></a>

## ISocketSubsystem::QuerySocketStateMany

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 516 · prototype

```
void ISocketSubsystem::QuerySocketStateMany(TArrayView<FSocket * > Sockets,TArray<ESocketStateFlags> & InOutSocketStates,FTimespan WaitTime) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574407)

Комментарий исходника

```
Queries the state of multiple sockets in a single call (equivalent to poll/select).
Not supported on all platforms: check IsSocketWaitSupported() before calling.

@param Sockets            The sockets to query.
@param InOutSocketStates  On input, the flags to query per socket (Readable, Writable, Error).
                          On output, the flags that are actually set. Must be the same length as Sockets.
@param WaitTime           Maximum time to block waiting for any socket to become ready.
                          Pass FTimespan(-1) to block indefinitely, or FTimespan::Zero() to poll without blocking.
```

<a id="sym-1574667"></a>

## ISocketSubsystem::GetProtocolFamilyFromName

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 524 · prototype

```
ESocketProtocolFamily ISocketSubsystem::GetProtocolFamilyFromName(const FName & InProtocolName) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574399)

Комментарий исходника

```
Conversion functions from the SocketProtocolFamily enum to the new FName system.
For now, both are supported, but it's better to use the FName when possible.
```

<a id="sym-1574668"></a>

## ISocketSubsystem::GetProtocolNameFromFamily

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 525 · prototype

```
FName ISocketSubsystem::GetProtocolNameFromFamily(ESocketProtocolFamily InProtocolFamily) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574400)

<a id="sym-1574669"></a>

## FSocketDeleter::FSocketDeleter

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 540 · function

```
FSocketDeleter::FSocketDeleter()
```

AST · строки 540–543

```
541 Инициализирует — : Subsystem(nullptr)
542 Пустое тело функции.
```

<a id="sym-1574670"></a>

## FSocketDeleter::FSocketDeleter

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 545 · function

```
FSocketDeleter::FSocketDeleter(ISocketSubsystem * InSubsystem)
```

AST · строки 545–548

```
546 Инициализирует — : Subsystem(InSubsystem)
547 Пустое тело функции.
```

<a id="sym-1574671"></a>

## FSocketDeleter::operator ()

Source/Runtime/Sockets/Public/SocketSubsystem.h, строка 550 · function

```
void FSocketDeleter::operator ()(FSocket * Socket) const
```

AST · строки 550–556

```
552 Если (Subsystem && Socket)
554   Вызывает Subsystem->DestroySocket(Socket)
```

<a id="sym-1574672"></a>

## FSocketSubsystemModule::FSocketSubsystemModule

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 24 · function

```
FSocketSubsystemModule::FSocketSubsystemModule()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1574673"></a>

## FSocketSubsystemModule::~FSocketSubsystemModule

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 25 · prototype

```
FSocketSubsystemModule::~FSocketSubsystemModule()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1574674"></a>

## FSocketSubsystemModule::GetSocketSubsystem

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 35 · prototype

```
class:ISocketSubsystem * FSocketSubsystemModule::GetSocketSubsystem(const FName InSubsystemName=NAME_None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574420)

Комментарий исходника

```
Main entry point for accessing a socket subsystem by name
Will load the appropriate module if the subsystem isn't currently loaded
It's possible that the subsystem doesn't exist and therefore can return NULL

@param SubsystemName - name of subsystem as referenced by consumers
@return Requested socket subsystem, or NULL if that subsystem was unable to load or doesn't exist
```

<a id="sym-1574675"></a>

## FSocketSubsystemModule::RegisterSocketSubsystem

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 43 · prototype

```
void FSocketSubsystemModule::RegisterSocketSubsystem(const FName FactoryName,class ISocketSubsystem * Factory,bool bMakeDefault=false)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574421)

Комментарий исходника

```
Register a new socket subsystem interface with the base level factory provider
@param FactoryName - name of subsystem as referenced by consumers
@param Factory - instantiation of the socket subsystem interface, this will take ownership
@param bMakeDefault - make this subsystem the default
```

<a id="sym-1574676"></a>

## FSocketSubsystemModule::UnregisterSocketSubsystem

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 49 · prototype

```
void FSocketSubsystemModule::UnregisterSocketSubsystem(const FName FactoryName)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574422)

Комментарий исходника

```
Unregister an existing online subsystem interface from the base level factory provider
@param FactoryName - name of subsystem as referenced by consumers
```

<a id="sym-1574677"></a>

## FSocketSubsystemModule::StartupModule

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 58 · prototype

```
void FSocketSubsystemModule::StartupModule()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574423)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
Overloaded to allow the default subsystem a chance to load
```

<a id="sym-1574678"></a>

## FSocketSubsystemModule::ShutdownModule

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 64 · prototype

```
void FSocketSubsystemModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574424)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
Overloaded to shut down all loaded online subsystems
```

<a id="sym-1574679"></a>

## FSocketSubsystemModule::SupportsDynamicReloading

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 71 · function

```
bool FSocketSubsystemModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1574680"></a>

## FSocketSubsystemModule::SupportsAutomaticShutdown

Source/Runtime/Sockets/Public/SocketSubsystemModule.h, строка 81 · function

```
bool FSocketSubsystemModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-1574681"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Sockets/Public/SocketTypes.h, строка 158 · prototype

```
ENUM_CLASS_FLAGS(ERecvMultiFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1574682"></a>

## FRecvMulti::FRecvData::FRecvData

Source/Runtime/Sockets/Public/SocketTypes.h, строка 186 · function

```
FRecvMulti::FRecvData::FRecvData()
```

AST · строки 186–191

```
187 Инициализирует — : Source() , Data(nullptr) , BytesReadPtr(nullptr)
190 Пустое тело функции.
```

<a id="sym-1574683"></a>

## FRecvMulti::FRecvMulti

Source/Runtime/Sockets/Public/SocketTypes.h, строка 219 · prototype

```
FRecvMulti::FRecvMulti(ISocketSubsystem * SocketSubsystem,int32 InMaxNumPackets,int32 InMaxPacketSize,ERecvMultiFlags InitFlags=ERecvMultiFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574425)

Комментарий исходника

```
Initialize an FRecvMulti instance, supporting the specified maximum packet count/sizes

@param SocketSubsystem		The socket subsystem initializing this FRecvMulti instance
@param InMaxNumPackets		The maximum number of packet receives supported
@param InMaxPacketSize		The maximum supported packet size
@param bRetrieveTimestamps	Whether or not to support retrieving timestamps
```

<a id="sym-1574684"></a>

## FRecvMulti::GetPacket

Source/Runtime/Sockets/Public/SocketTypes.h, строка 230 · function

```
void FRecvMulti::GetPacket(int32 PacketIdx,FReceivedPacketView & OutPacket)
```

AST · строки 230–240

```
232 Вызывает check(PacketIdx >= 0)
233 Вызывает check(PacketIdx < NumPackets)
235 Объявляет — FRecvData& CurData = Packets.Get()[PacketIdx];
237 Записывает в OutPacket.DataView значение {CurData.Data, (int32)*CurData.BytesReadPtr, ECountUnits::Bytes}
238 Записывает в OutPacket.Address значение CurData.Source
239 Записывает в OutPacket.Error значение ESocketErrors::SE_NO_ERROR
```

<a id="sym-1574685"></a>

## FRecvMulti::GetPacketTimestamp

Source/Runtime/Sockets/Public/SocketTypes.h, строка 249 · prototype

```
bool FRecvMulti::GetPacketTimestamp(int32 PacketIdx,FPacketTimestamp & OutTimestamp) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574686"></a>

## FRecvMulti::GetNumPackets

Source/Runtime/Sockets/Public/SocketTypes.h, строка 254 · function

```
int32 FRecvMulti::GetNumPackets() const
```

AST · строки 254–257

```
256 Возвращает NumPackets
```

<a id="sym-1574687"></a>

## FRecvMulti::CountBytes

Source/Runtime/Sockets/Public/SocketTypes.h, строка 265 · prototype

```
void FRecvMulti::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574426)

Комментарий исходника

```
Calculates the total memory consumption of this FRecvMulti instance, including platform-specific data

@param Ar	The archive being used to count the memory consumption
```

<a id="sym-1574688"></a>

## FSocket::FSocket

Source/Runtime/Sockets/Public/Sockets.h, строка 34 · prototype

```
FSocket::FSocket()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574427)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1574689"></a>

## FSocket::FSocket

Source/Runtime/Sockets/Public/Sockets.h, строка 43 · function

```
FSocket::FSocket(ESocketType InSocketType,const FString & InSocketDescription)
```

AST · строки 43–47

```
43 Инициализирует — : SocketType(InSocketType), SocketDescription(InSocketDescription), SocketProtocol(NAME_None)
47 Пустое тело функции.
```

<a id="sym-1574690"></a>

## FSocket::FSocket

Source/Runtime/Sockets/Public/Sockets.h, строка 50 · function

```
FSocket::FSocket(ESocketType InSocketType,const FString & InSocketDescription,ESocketProtocolFamily InSocketProtocol)
```

AST · строки 50–66

```
50 Инициализирует — : SocketType(InSocketType), SocketDescription(InSocketDescription)
54 Если (InSocketProtocol == ESocketProtocolFamily::IPv4)
56   Записывает в SocketProtocol значение FNetworkProtocolTypes::IPv4
58 Иначе
58   Если (InSocketProtocol == ESocketProtocolFamily::IPv6)
60     Записывает в SocketProtocol значение FNetworkProtocolTypes::IPv6
62   Иначе
64     Записывает в SocketProtocol значение NAME_None
```

<a id="sym-1574691"></a>

## FSocket::FSocket

Source/Runtime/Sockets/Public/Sockets.h, строка 75 · prototype

```
FSocket::FSocket(ESocketType InSocketType,const FString & InSocketDescription,const FName & InSocketProtocol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574428)

Комментарий исходника

```
Specifies the type of socket being created

@param InSocketType The type of socket being created
@param InSocketDescription The debug description of the socket
@param InSocketProtocol the protocol stack this socket should be created on.
```

<a id="sym-1574692"></a>

## FSocket::~FSocket

Source/Runtime/Sockets/Public/Sockets.h, строка 78 · prototype

```
FSocket::~FSocket()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574429)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1574693"></a>

## FSocket::Shutdown

Source/Runtime/Sockets/Public/Sockets.h, строка 86 · prototype

```
bool FSocket::Shutdown(ESocketShutdownMode Mode)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574694"></a>

## FSocket::Close

Source/Runtime/Sockets/Public/Sockets.h, строка 93 · prototype

```
bool FSocket::Close()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574695"></a>

## FSocket::ReleaseNativeSocket

Source/Runtime/Sockets/Public/Sockets.h, строка 101 · function

```
UPTRINT FSocket::ReleaseNativeSocket()
```

AST · строки 101–101

```
101 Возвращает 0
```

<a id="sym-1574696"></a>

## FSocket::Bind

Source/Runtime/Sockets/Public/Sockets.h, строка 109 · prototype

```
bool FSocket::Bind(const FInternetAddr & Addr)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574697"></a>

## FSocket::Connect

Source/Runtime/Sockets/Public/Sockets.h, строка 117 · prototype

```
bool FSocket::Connect(const FInternetAddr & Addr)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574698"></a>

## FSocket::Listen

Source/Runtime/Sockets/Public/Sockets.h, строка 125 · prototype

```
bool FSocket::Listen(int32 MaxBacklog)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574699"></a>

## FSocket::WaitForPendingConnection

Source/Runtime/Sockets/Public/Sockets.h, строка 135 · prototype

```
bool FSocket::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574700"></a>

## FSocket::HasPendingConnection

Source/Runtime/Sockets/Public/Sockets.h, строка 143 · function

```
bool FSocket::HasPendingConnection(bool & bHasPendingConnection)
```

AST · строки 143–146

```
145 Возвращает WaitForPendingConnection(bHasPendingConnection, FTimespan::Zero())
```

<a id="sym-1574701"></a>

## FSocket::HasPendingData

Source/Runtime/Sockets/Public/Sockets.h, строка 154 · prototype

```
bool FSocket::HasPendingData(uint32 & PendingDataSize)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574702"></a>

## FSocket::Accept

Source/Runtime/Sockets/Public/Sockets.h, строка 162 · prototype

```
class:FSocket * FSocket::Accept(const FString & InSocketDescription)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574703"></a>

## FSocket::Accept

Source/Runtime/Sockets/Public/Sockets.h, строка 171 · prototype

```
class:FSocket * FSocket::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574704"></a>

## FSocket::SendTo

Source/Runtime/Sockets/Public/Sockets.h, строка 181 · prototype

```
bool FSocket::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574430)

Комментарий исходника

```
Sends a buffer to a network byte ordered address.

@param Data The buffer to send.
@param Count The size of the data to send.
@param BytesSent Will indicate how much was sent.
@param Destination The network byte ordered address to send to.
```

<a id="sym-1574705"></a>

## FSocket::Send

Source/Runtime/Sockets/Public/Sockets.h, строка 190 · prototype

```
bool FSocket::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574431)

Комментарий исходника

```
Sends a buffer on a connected socket.

@param Data The buffer to send.
@param Count The size of the data to send.
@param BytesSent Will indicate how much was sent.
```

<a id="sym-1574706"></a>

## FSocket::RecvFrom

Source/Runtime/Sockets/Public/Sockets.h, строка 206 · prototype

```
bool FSocket::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574432)

Комментарий исходника

```
Reads a chunk of data from the socket and gathers the source address.

A return value of 'true' does not necessarily mean that data was returned.
Callers must check the 'BytesRead' parameter for the actual amount of data
returned. A value of zero indicates that there was no data available for reading.

@param Data The buffer to read into.
@param BufferSize The max size of the buffer.
@param BytesRead Will indicate how many bytes were read from the socket.
@param Source Will contain the receiving the address of the sender of the data.
@param Flags The receive flags.
@return true on success, false in case of a closed socket or an unrecoverable error.
```

<a id="sym-1574707"></a>

## FSocket::Recv

Source/Runtime/Sockets/Public/Sockets.h, строка 221 · prototype

```
bool FSocket::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574433)

Комментарий исходника

```
Reads a chunk of data from a connected socket

A return value of 'true' does not necessarily mean that data was returned.
Callers must check the 'BytesRead' parameter for the actual amount of data
returned. A value of zero indicates that there was no data available for reading.

@param Data The buffer to read into
@param BufferSize The max size of the buffer
@param BytesRead Will indicate how many bytes were read from the socket
@param Flags the receive flags
@return true on success, false in case of a closed socket or an unrecoverable error.
```

<a id="sym-1574708"></a>

## FSocket::RecvMulti

Source/Runtime/Sockets/Public/Sockets.h, строка 232 · prototype

```
bool FSocket::RecvMulti(FRecvMulti & MultiData,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574434)

Комментарий исходника

```
Reads multiple packets from the socket at once, gathering the source address and other optional platform specific data.
Use ISocketSubsystem::IsSocketRecvMultiSupported to check if the current socket platform supports this.
NOTE: For optimal performance, one FRecvMulti instance should be used, for the lifetime of the socket.

@param MultiData		The FRecvMulti instance that receives packet data and holds platform specific buffers for receiving data.
@param Flags			The receive flags.
@return				Whether or not data was successfully received
```

<a id="sym-1574709"></a>

## FSocket::Wait

Source/Runtime/Sockets/Public/Sockets.h, строка 241 · prototype

```
bool FSocket::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574710"></a>

## FSocket::GetConnectionState

Source/Runtime/Sockets/Public/Sockets.h, строка 248 · prototype

```
ESocketConnectionState FSocket::GetConnectionState()
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574711"></a>

## FSocket::GetAddress

Source/Runtime/Sockets/Public/Sockets.h, строка 255 · prototype

```
void FSocket::GetAddress(FInternetAddr & OutAddr)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574712"></a>

## FSocket::GetPeerAddress

Source/Runtime/Sockets/Public/Sockets.h, строка 263 · prototype

```
bool FSocket::GetPeerAddress(FInternetAddr & OutAddr)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574713"></a>

## FSocket::SetNonBlocking

Source/Runtime/Sockets/Public/Sockets.h, строка 271 · prototype

```
bool FSocket::SetNonBlocking(bool bIsNonBlocking=true)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574714"></a>

## FSocket::SetBroadcast

Source/Runtime/Sockets/Public/Sockets.h, строка 279 · prototype

```
bool FSocket::SetBroadcast(bool bAllowBroadcast=true)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574715"></a>

## FSocket::SetNoDelay

Source/Runtime/Sockets/Public/Sockets.h, строка 287 · prototype

```
bool FSocket::SetNoDelay(bool bIsNoDelay=true)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574716"></a>

## FSocket::JoinMulticastGroup

Source/Runtime/Sockets/Public/Sockets.h, строка 298 · prototype

```
bool FSocket::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574717"></a>

## FSocket::JoinMulticastGroup

Source/Runtime/Sockets/Public/Sockets.h, строка 310 · prototype

```
bool FSocket::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574718"></a>

## FSocket::LeaveMulticastGroup

Source/Runtime/Sockets/Public/Sockets.h, строка 319 · prototype

```
bool FSocket::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574719"></a>

## FSocket::LeaveMulticastGroup

Source/Runtime/Sockets/Public/Sockets.h, строка 329 · prototype

```
bool FSocket::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574720"></a>

## FSocket::SetMulticastLoopback

Source/Runtime/Sockets/Public/Sockets.h, строка 342 · prototype

```
bool FSocket::SetMulticastLoopback(bool bLoopback)
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574721"></a>

## FSocket::SetMulticastTtl

Source/Runtime/Sockets/Public/Sockets.h, строка 355 · prototype

```
bool FSocket::SetMulticastTtl(uint8 TimeToLive)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574722"></a>

## FSocket::SetMulticastInterface

Source/Runtime/Sockets/Public/Sockets.h, строка 366 · prototype

```
bool FSocket::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574723"></a>

## FSocket::SetReuseAddr

Source/Runtime/Sockets/Public/Sockets.h, строка 374 · prototype

```
bool FSocket::SetReuseAddr(bool bAllowReuse=true)
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574724"></a>

## FSocket::SetLinger

Source/Runtime/Sockets/Public/Sockets.h, строка 383 · prototype

```
bool FSocket::SetLinger(bool bShouldLinger=true,int32 Timeout=0)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574725"></a>

## FSocket::SetRecvErr

Source/Runtime/Sockets/Public/Sockets.h, строка 391 · prototype

```
bool FSocket::SetRecvErr(bool bUseErrorQueue=true)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574726"></a>

## FSocket::SetSendBufferSize

Source/Runtime/Sockets/Public/Sockets.h, строка 400 · prototype

```
bool FSocket::SetSendBufferSize(int32 Size,int32 & NewSize)
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574727"></a>

## FSocket::SetReceiveBufferSize

Source/Runtime/Sockets/Public/Sockets.h, строка 409 · prototype

```
bool FSocket::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574728"></a>

## FSocket::SetRetrieveTimestamp

Source/Runtime/Sockets/Public/Sockets.h, строка 417 · prototype

```
bool FSocket::SetRetrieveTimestamp(bool bRetrieveTimestamp=true)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574435)

Комментарий исходника

```
Sets whether to retrieve the system-level receive timestamp, for sockets

@param bRetrieveTimestamp	Whether to retrieve the timestamp upon receive
@return						True if the call succeeded, false otherwise.
```

<a id="sym-1574729"></a>

## FSocket::SetSendSegmentationOffloadSize

Source/Runtime/Sockets/Public/Sockets.h, строка 427 · prototype

```
bool FSocket::SetSendSegmentationOffloadSize(uint16 InSegmentPayloadBytes)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574436)

Комментарий исходника

```
Attempt to enable UDP segmentation offload (USO). Where supported, this
reduces overhead by automatically splitting "superpackets" which exceed
the specified segment size into multiple datagrams.

@param InSegmentPayloadBytes Number of payload bytes for each split segment.
@return True if the call succeeded, false otherwise.
```

<a id="sym-1574730"></a>

## FSocket::GetPortNo

Source/Runtime/Sockets/Public/Sockets.h, строка 435 · prototype

```
int32 FSocket::GetPortNo()
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1574731"></a>

## FSocket::SetIpPktInfo

Source/Runtime/Sockets/Public/Sockets.h, строка 443 · prototype

```
bool FSocket::SetIpPktInfo(bool bEnable)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574437)

Комментарий исходника

```
Sets whether to enable IP_PKTINFO support

@param bEnable	Whether to enable/disable
@return True if the call succeeded, false otherwise.
```

<a id="sym-1574732"></a>

## FSocket::RecvFromWithPktInfo

Source/Runtime/Sockets/Public/Sockets.h, строка 460 · prototype

```
bool FSocket::RecvFromWithPktInfo(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,FInternetAddr & Destination,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574438)

Комментарий исходника

```
Reads a chunk of data from the socket and gathers the source address and the destination using IP_PKTINFO

A return value of 'true' does not necessarily mean that data was returned.
Callers must check the 'BytesRead' parameter for the actual amount of data
returned. A value of zero indicates that there was no data available for reading.

@param Data The buffer to read into.
@param BufferSize The max size of the buffer.
@param BytesRead Will indicate how many bytes were read from the socket.
@param Source Will contain the receiving the address of the sender of the data.
@param Destination Will contain the destination address used by the sender of the data.
@param Flags The receive flags.
@return true on success, false in case of a closed socket or an unrecoverable error.
```

<a id="sym-1574733"></a>

## FSocket::GetSocketType

Source/Runtime/Sockets/Public/Sockets.h, строка 468 · function

```
ESocketType FSocket::GetSocketType() const
```

AST · строки 468–471

```
470 Возвращает SocketType
```

<a id="sym-1574734"></a>

## FSocket::GetDescription

Source/Runtime/Sockets/Public/Sockets.h, строка 479 · function

```
FString FSocket::GetDescription() const
```

AST · строки 479–482

```
481 Возвращает SocketDescription
```

<a id="sym-1574735"></a>

## FSocket::GetProtocol

Source/Runtime/Sockets/Public/Sockets.h, строка 490 · function

```
FName FSocket::GetProtocol() const
```

AST · строки 490–493

```
492 Возвращает SocketProtocol
```

<a id="sym-1574736"></a>

## uLang::__anonf60ae9950102

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Common.cpp, строка 12 · function

```
void * uLang::__anonf60ae9950102(const CAllocatorInstance *, size_t NumBytes)
```

Лямбда AST · строки 12–12

```
12 Захват лямбды — []
12 Возвращает GSystemParams._HeapMalloc(NumBytes)
```

<a id="sym-1574737"></a>

## uLang::__anonf60ae9950202

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Common.cpp, строка 13 · function

```
void * uLang::__anonf60ae9950202(const CAllocatorInstance *, void * Memory, size_t NumBytes)
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — []
13 Возвращает GSystemParams._HeapRealloc(Memory, NumBytes)
```

<a id="sym-1574738"></a>

## uLang::__anonf60ae9950302

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Common.cpp, строка 14 · function

```
uLang::__anonf60ae9950302(const CAllocatorInstance *, void * Memory)
```

Лямбда AST · строки 14–14

```
14 Захват лямбды — []
14 Вызывает GSystemParams._HeapFree(Memory)
```

<a id="sym-1574739"></a>

## uLang::operator ==

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Common.cpp, строка 17 · function

```
bool uLang::operator ==(const SSystemParams & Lhs,const SSystemParams & Rhs)
```

AST · строки 17–24

```
19 Возвращает Lhs._APIVersion == Rhs._APIVersion && Lhs._HeapMalloc == Rhs._HeapMalloc && Lhs._HeapFree == Rhs._HeapFree && Lhs._HeapRealloc == Rhs._HeapRealloc && Lhs._AssertFailed == Rhs._AssertFailed
```

<a id="sym-1574740"></a>

## uLang::Initialize

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Common.cpp, строка 26 · function

```
EResult uLang::Initialize(const SSystemParams & Params)
```

AST · строки 26–33

```
28 Записывает в GSystemParams значение Params
30 Вызывает ULANG_ASSERTF(GSystemParams._APIVersion == ULANG_API_VERSION, "Version mismatch (expected %d, got %d)! Are you linking with a stale DLL?", int32_t(ULANG_API_VERSION), GSystemParams._APIVersion)
32 Возвращает EResult::OK
```

<a id="sym-1574741"></a>

## uLang::IsInitialized

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Common.cpp, строка 35 · function

```
bool uLang::IsInitialized()
```

Результат определяет оператор != для левого операнда GSystemParams._APIVersion и правого операнда 0.

AST · строки 35–38

```
37 Возвращает GSystemParams._APIVersion != 0
```

<a id="sym-1574742"></a>

## uLang::DeInitialize

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Common.cpp, строка 40 · function

```
EResult uLang::DeInitialize()
```

AST · строки 40–43

```
42 Возвращает EResult::OK
```

<a id="sym-1574743"></a>

## uLang::SetGlobalVerbosity

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Common.cpp, строка 45 · function

```
void uLang::SetGlobalVerbosity(const uLang::ELogVerbosity GlobalVerbosity)
```

Выполняет присваивание GSystemParams._Verbosity из GlobalVerbosity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в GSystemParams._Verbosity значение GlobalVerbosity
```

<a id="sym-1574744"></a>

## uLang::CSharedMix::~CSharedMix

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Containers/SharedPointer.cpp, строка 8 · function

```
uLang::CSharedMix::~CSharedMix()
```

Передаёт управление ULANG_ASSERTF с аргументами _RefCount == 0, "Shared pointer being destructed still has references!". Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает ULANG_ASSERTF(_RefCount == 0, "Shared pointer being destructed still has references!")
```

<a id="sym-1574745"></a>

## uLang::CArenaAllocator::CArenaAllocator

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Memory/ArenaAllocator.cpp, строка 8 · function

```
uLang::CArenaAllocator::CArenaAllocator(uint32_t ArenaSize)
```

AST · строки 8–20

```
9 Инициализирует — : CAllocatorInstance(Allocate, Reallocate, Deallocate) , _First(nullptr) , _ArenaSize(ArenaSize) , _BytesLeftInFirstArena(0) #if ULANG_DO_CHECK , _NumAllocations(0) , _MatchDeallocations(false) , _NumArenas(0) , _BytesAllocatedTotal(0)
19 Пустое тело функции.
```

<a id="sym-1574746"></a>

## uLang::CArenaAllocator::~CArenaAllocator

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Memory/ArenaAllocator.cpp, строка 22 · function

```
uLang::CArenaAllocator::~CArenaAllocator()
```

Передаёт управление DeallocateAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает DeallocateAll()
```

<a id="sym-1574747"></a>

## uLang::CArenaAllocator::Merge

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Memory/ArenaAllocator.cpp, строка 27 · function

```
void uLang::CArenaAllocator::Merge(CArenaAllocator && Other)
```

AST · строки 27–49

```
30 Объявляет — SArenaHeader ** Tail = &_First;
31 Цикл с условием — while (*Tail)
33   Записывает в Tail значение &(*Tail)->_Next
35 Записывает в *Tail значение Other._First
38 Записывает в Other._First значение nullptr
39 Записывает в Other._BytesLeftInFirstArena значение 0
41 Ветка препроцессора — #if ULANG_DO_CHECK
42   Обновляет _NumAllocations операцией += с Other._NumAllocations
43   Обновляет _NumArenas операцией += с Other._NumArenas
44   Обновляет _BytesAllocatedTotal операцией += с Other._BytesAllocatedTotal
45   Записывает в Other._NumAllocations значение 0
46   Записывает в Other._NumArenas значение 0
47   Записывает в Other._BytesAllocatedTotal значение 0
```

<a id="sym-1574748"></a>

## uLang::CArenaAllocator::Allocate

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Memory/ArenaAllocator.cpp, строка 51 · function

```
void * uLang::CArenaAllocator::Allocate(const CAllocatorInstance * This,size_t NumBytes)
```

AST · строки 51–55

```
53 Объявляет — CArenaAllocator * Allocator = const_cast<CArenaAllocator *>(static_cast<const CArenaAllocator *>(This));
54 Возвращает Allocator->Allocate(uint32_t(NumBytes))
```

<a id="sym-1574749"></a>

## uLang::CArenaAllocator::DeallocateAll

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Memory/ArenaAllocator.cpp, строка 57 · function

```
void uLang::CArenaAllocator::DeallocateAll()
```

AST · строки 57–80

```
59 Ветка препроцессора — #if ULANG_DO_CHECK
60   Вызывает ULANG_VERIFYF(!_MatchDeallocations || _NumAllocations == 0, "CArenaAllocator: Number of allocations and deallocations don't match!")
64 Объявляет — SArenaHeader * NextArena;
65 Цикл — for (SArenaHeader * Arena = _First; Arena; Arena = NextArena)
67   Записывает в NextArena значение Arena->_Next
68   Вызывает GetSystemParams()._HeapFree(Arena)
71 Записывает в _First значение nullptr
72 Записывает в _BytesLeftInFirstArena значение 0
74 Ветка препроцессора — #if ULANG_DO_CHECK
75   Записывает в _NumAllocations значение 0
76   Записывает в _MatchDeallocations значение false
77   Записывает в _NumArenas значение 0
78   Записывает в _BytesAllocatedTotal значение 0
```

<a id="sym-1574750"></a>

## uLang::CArenaAllocator::Reallocate

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Memory/ArenaAllocator.cpp, строка 82 · function

```
void * uLang::CArenaAllocator::Reallocate(const CAllocatorInstance * This,void * Memory,size_t NumBytes)
```

AST · строки 82–87

```
85 Вызывает ULANG_ERRORF("Must not reallocate from an arena allocator!")
86 Возвращает nullptr
```

<a id="sym-1574751"></a>

## uLang::CArenaAllocator::Deallocate

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Memory/ArenaAllocator.cpp, строка 89 · function

```
void uLang::CArenaAllocator::Deallocate(const CAllocatorInstance * This,void * Memory)
```

AST · строки 89–98

```
93 Ветка препроцессора — #if ULANG_DO_CHECK
94   Объявляет — CArenaAllocator * Allocator = const_cast<CArenaAllocator *>(static_cast<const CArenaAllocator *>(This));
95   Операция — --Allocator->_NumAllocations
96   Записывает в Allocator->_MatchDeallocations значение true
```

<a id="sym-1574752"></a>

## uLang::CArenaAllocator::AllocateNewArena

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Memory/ArenaAllocator.cpp, строка 100 · function

```
void uLang::CArenaAllocator::AllocateNewArena()
```

AST · строки 100–110

```
102 Объявляет — SArenaHeader * NewArena = (SArenaHeader *)GetSystemParams()._HeapMalloc(sizeof(SArenaHeader) + _ArenaSize);
103 Записывает в NewArena->_Next значение _First
104 Записывает в _First значение NewArena
105 Записывает в _BytesLeftInFirstArena значение _ArenaSize
107 Ветка препроцессора — #if ULANG_DO_CHECK
108   Операция — ++_NumArenas
```

<a id="sym-1574753"></a>

## uLang::__anon4c38e63f0111::CCRC16Table::CCRC16Table

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/CRC.cpp, строка 18 · function

```
uLang::__anon4c38e63f0111::CCRC16Table::CCRC16Table()
```

AST · строки 18–37

```
20 Объявляет — static constexpr uint32_t ReversedCrcPoly = 0x8408u;
21 Цикл — for (uint32_t Index = 0; Index < 256; ++Index)
23   Объявляет — uint32_t CRC = Index;
24   Цикл — for (uint32_t Bit = 8; Bit; --Bit)
26     Если (CRC & 1)
28       Записывает в CRC значение (CRC >> 1) ^ ReversedCrcPoly
30     Иначе
32       Обновляет CRC операцией >>= с 1
35   Записывает в _Table[Index] значение uint16_t(CRC)
```

<a id="sym-1574754"></a>

## uLang::__anon4c38e63f0111::CCRC16Table::GetTable

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/CRC.cpp, строка 39 · function

```
const uint16_t * uLang::__anon4c38e63f0111::CCRC16Table::GetTable() const
```

AST · строки 39–39

```
39 Возвращает _Table
```

<a id="sym-1574755"></a>

## uLang::__anon4c38e63f0111::CCRC32Table::CCRC32Table

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/CRC.cpp, строка 55 · function

```
uLang::__anon4c38e63f0111::CCRC32Table::CCRC32Table()
```

AST · строки 55–74

```
57 Объявляет — static constexpr uint32_t ReversedCrcPoly = 0xedb88320u;
58 Цикл — for (uint32_t Index = 0; Index < 256; ++Index)
60   Объявляет — uint32_t CRC = Index;
61   Цикл — for (uint32_t Bit = 8; Bit; --Bit)
63     Если (CRC & 1)
65       Записывает в CRC значение (CRC >> 1) ^ ReversedCrcPoly
67     Иначе
69       Обновляет CRC операцией >>= с 1
72   Записывает в _Table[Index] значение CRC
```

<a id="sym-1574756"></a>

## uLang::__anon4c38e63f0111::CCRC32Table::GetTable

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/CRC.cpp, строка 76 · function

```
const uint32_t * uLang::__anon4c38e63f0111::CCRC32Table::GetTable() const
```

AST · строки 76–76

```
76 Возвращает _Table
```

<a id="sym-1574757"></a>

## uLang::CCRC64::GenerateSlow

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/CRC.cpp, строка 90 · function

```
uint64_t uLang::CCRC64::GenerateSlow(const uint8_t * Begin,const uint8_t * End,uint64_t PrevCRC)
```

AST · строки 90–104

```
92 Объявляет — static constexpr uint64_t ReversedCrcPoly = 0xC96C5795D7870F42u;
94 Объявляет — uint64_t CRC = PrevCRC;
95 Цикл с условием — while (Begin < End)
97   Обновляет CRC операцией ^= с *Begin++
98   Цикл — for (uint32_t Bit = 8; Bit; --Bit)
100     Записывает в CRC значение (CRC >> 1) ^ (ReversedCrcPoly & -int64_t(CRC & 1))
103 Возвращает CRC
```

<a id="sym-1574758"></a>

## ReadFloatingPointState

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 16 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32_t ReadFloatingPointState()
```

Возвращает результат _mm_getcsr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает _mm_getcsr()
```

<a id="sym-1574759"></a>

## WriteFloatingPointState

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 22 · function

```
UE_AUTORTFM_ALWAYS_OPEN void WriteFloatingPointState(uint32_t State)
```

Передаёт управление _mm_setcsr с аргументами State. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает _mm_setcsr(State)
```

<a id="sym-1574760"></a>

## ReadFloatingPointState

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 42 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32_t ReadFloatingPointState()
```

AST · строки 42–48

```
47 Возвращает (uint32_t)_ReadStatusReg(ARM64_FPCR)
```

<a id="sym-1574761"></a>

## WriteFloatingPointState

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 51 · function

```
UE_AUTORTFM_ALWAYS_OPEN void WriteFloatingPointState(uint32_t State)
```

Передаёт управление _WriteStatusReg с аргументами ARM64_FPCR, State. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает _WriteStatusReg(ARM64_FPCR, State)
```

<a id="sym-1574762"></a>

## ReadFloatingPointState

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 59 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32_t ReadFloatingPointState()
```

AST · строки 59–67

```
61 Объявляет — uint64_t Value;
65 Операция — __asm__ volatile("mrs %0, fpcr" : "=r"(Value))
66 Возвращает (uint32_t)Value
```

<a id="sym-1574763"></a>

## WriteFloatingPointState

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 70 · function

```
UE_AUTORTFM_ALWAYS_OPEN void WriteFloatingPointState(uint32_t State)
```

AST · строки 70–74

```
72 Объявляет — uint64_t State64 = State;
73 Операция — __asm__ volatile("msr fpcr, %0" : : "r"(State64))
```

<a id="sym-1574764"></a>

## uLang::AssertExpectedFloatingPointState

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 98 · function

```
void uLang::AssertExpectedFloatingPointState()
```

AST · строки 98–104

```
100 Объявляет — const uint32_t CurrentState = ReadFloatingPointState();
101 Объявляет — const uint32_t CurrentStateMasked = CurrentState & FloatingPointStateCheckMask;
102 Объявляет — const uint32_t DesiredStateMasked = DesiredFloatingPointState & FloatingPointStateCheckMask;
103 Вызывает ULANG_ASSERTF(CurrentStateMasked == DesiredStateMasked, "Unsupported floating-point state set")
```

<a id="sym-1574765"></a>

## uLang::SetProblematicFloatingPointStateForTesting

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 107 · function

```
UE_AUTORTFM_NOAUTORTFM void uLang::SetProblematicFloatingPointStateForTesting()
```

Передаёт управление WriteFloatingPointState с аргументами ProblematicFloatingPointState. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает WriteFloatingPointState(ProblematicFloatingPointState)
```

<a id="sym-1574766"></a>

## uLang::CFloatStateSaveRestore::CFloatStateSaveRestore

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 112 · function

```
uLang::CFloatStateSaveRestore::CFloatStateSaveRestore()
```

AST · строки 112–122

```
114 Записывает в _SavedState значение ReadFloatingPointState()
116 Вызывает WriteFloatingPointState(DesiredFloatingPointState)
118 Вызывает AutoRTFM::PushOnAbortHandler(this, [SavedState = _SavedState] { WriteFloatingPointState(SavedState); })
```

<a id="sym-1574767"></a>

## uLang::CFloatStateSaveRestore::CFloatStateSaveRestore::__anon584a46a60102

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 119 · function

```
uLang::CFloatStateSaveRestore::CFloatStateSaveRestore::__anon584a46a60102
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [SavedState = _SavedState]
120 Вызывает WriteFloatingPointState(SavedState)
```

<a id="sym-1574768"></a>

## uLang::CFloatStateSaveRestore::~CFloatStateSaveRestore

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/FloatingPointState.cpp, строка 124 · function

```
uLang::CFloatStateSaveRestore::~CFloatStateSaveRestore()
```

AST · строки 124–129

```
126 Вызывает WriteFloatingPointState(_SavedState)
128 Вызывает AutoRTFM::PopOnAbortHandler(this)
```

<a id="sym-1574769"></a>

## uLang::CMath::Extensionalize

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 69 · function

```
double uLang::CMath::Extensionalize(double Value)
```

AST · строки 69–72

```
71 Возвращает Value + 0.0
```

<a id="sym-1574770"></a>

## uLang::CMath::ToFloat

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 74 · function

```
double uLang::CMath::ToFloat(int64_t Value)
```

AST · строки 74–77

```
76 Возвращает (double)Value
```

<a id="sym-1574771"></a>

## uLang::CMath::FloatAdd

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 80 · function

```
double uLang::CMath::FloatAdd(double Left,double Right)
```

AST · строки 80–83

```
82 Возвращает Left + Right
```

<a id="sym-1574772"></a>

## uLang::CMath::FloatSubtract

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 85 · function

```
double uLang::CMath::FloatSubtract(double Left,double Right)
```

AST · строки 85–88

```
87 Возвращает Left - Right
```

<a id="sym-1574773"></a>

## uLang::CMath::FloatMultiply

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 90 · function

```
double uLang::CMath::FloatMultiply(double Left,double Right)
```

AST · строки 90–93

```
92 Возвращает Left * Right
```

<a id="sym-1574774"></a>

## uLang::CMath::FloatDivide

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 95 · function

```
double uLang::CMath::FloatDivide(double Left,double Right)
```

AST · строки 95–100

```
99 Возвращает Left / Extensionalize(Right)
```

<a id="sym-1574775"></a>

## uLang::CMath::FloatIsFinite

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 102 · function

```
bool uLang::CMath::FloatIsFinite(double Value)
```

AST · строки 102–105

```
104 Возвращает Value >= -DBL_MAX && Value <= DBL_MAX
```

<a id="sym-1574776"></a>

## uLang::CMath::FloatIsInfinite

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 107 · function

```
bool uLang::CMath::FloatIsInfinite(double Value)
```

AST · строки 107–110

```
109 Возвращает Value == FloatInfinity() || Value == -FloatInfinity()
```

<a id="sym-1574777"></a>

## uLang::CMath::FloatIsNaN

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 116 · function

```
bool uLang::CMath::FloatIsNaN(double Value)
```

Результат определяет оператор != для левого операнда Value и правого операнда Value.

AST · строки 116–120

```
119 Возвращает Value != Value
```

<a id="sym-1574778"></a>

## uLang::CMath::FloatEqual

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 131 · function

```
bool uLang::CMath::FloatEqual(double Left,double Right)
```

AST · строки 131–142

```
133 Если (FloatIsNaN(Left))
135   Возвращает FloatIsNaN(Right)
141 Возвращает Left == Right
```

<a id="sym-1574779"></a>

## uLang::CMath::FloatLess

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 144 · function

```
bool uLang::CMath::FloatLess(double Left,double Right)
```

Результат определяет оператор < для левого операнда Left и правого операнда Right.

AST · строки 144–150

```
149 Возвращает Left < Right
```

<a id="sym-1574780"></a>

## uLang::CMath::FloatLessEqual

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 152 · function

```
bool uLang::CMath::FloatLessEqual(double Left,double Right)
```

AST · строки 152–166

```
156 Если (FloatIsNaN(Left))
158   Возвращает FloatIsNaN(Right)
165 Возвращает Left <= Right
```

<a id="sym-1574781"></a>

## uLang::CMath::FloatRanking

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Misc/MathUtils.cpp, строка 168 · function

```
int64_t uLang::CMath::FloatRanking(double Value)
```

AST · строки 168–194

```
171 Если (FloatIsNaN(Value))
173   Возвращает INT64_MAX
177 Объявляет — int64_t FloatBits;
178 Операция — static_assert(sizeof(Value) == sizeof(FloatBits), "Double size should match int64_t");
179 Вызывает memcpy(&FloatBits, &Value, sizeof(Value))
184 Если (FloatBits >= 0)
186   Возвращает FloatBits
188 Иначе
192   Возвращает (FloatBits ^ 0x7fff'ffff'ffff'ffff) + 1
```

<a id="sym-1574782"></a>

## uLang::CppMangling::Mangle

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/CppMangling.cpp, строка 9 · function

```
uLang::CUTF8String uLang::CppMangling::Mangle(const uLang::CUTF8StringView & StringView)
```

Границы Ctags · строки 9–52

```
11 Объявляет — uLang::CUTF8StringBuilder ResultBuilder;
13 Объявляет — CUTF8StringView ResidualUnmangledName = StringView;
14 Объявляет — bool bIsFirstChar = true;
15 Цикл с условием — while(ResidualUnmangledName.IsFilled())
17   Объявляет — const UTF8Char Char = ResidualUnmangledName.PopFirstByte();
19   Если ( (Char >= 'a' && Char <= 'z') || (Char >= 'A' && Char <= 'Z') || (Char >= '0' && Char <= '9' && !bIsFirstChar))
23     Вызывает ResultBuilder.Append(Char)
25   Иначе
25     Если (Char == '[' && ResidualUnmangledName.IsFilled() && ResidualUnmangledName[0] == ']')
27       Вызывает ResidualUnmangledName.PopFirstByte()
28       Вызывает ResultBuilder.Append("_K")
30     Иначе
30       Если (Char == '-' && ResidualUnmangledName.IsFilled() &&ResidualUnmangledName[0] == '>')
32         Вызывает ResidualUnmangledName.PopFirstByte()
33         Вызывает ResultBuilder.Append("_T")
35       Иначе
35         Если (Char == '_')
35           Вызывает ResultBuilder.Append("__")
36         Иначе
36           Если (Char == '(')
36             Вызывает ResultBuilder.Append("_L")
37           Иначе
37             Если (Char == ',')
37               Вызывает ResultBuilder.Append("_M")
38             Иначе
38               Если (Char == ':')
38                 Вызывает ResultBuilder.Append("_N")
39               Иначе
39                 Если (Char == '^')
39                   Вызывает ResultBuilder.Append("_P")
40                 Иначе
40                   Если (Char == '?')
40                     Вызывает ResultBuilder.Append("_Q")
41                   Иначе
41                     Если (Char == ')')
41                       Вызывает ResultBuilder.Append("_R")
42                     Иначе
42                       Если (Char == '\'')
42                         Вызывает ResultBuilder.Append("_U")
43                       Иначе
45                         Вызывает ResultBuilder.AppendFormat("_%.2x", uint8_t(Char))
48   Записывает в bIsFirstChar значение false
51 Возвращает ResultBuilder.MoveToString()
```

<a id="sym-1574783"></a>

## uLang::CppMangling::Demangle

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/CppMangling.cpp, строка 55 · function

```
uLang::CUTF8String uLang::CppMangling::Demangle(const uLang::CUTF8StringView & StringView)
```

Границы Ctags · строки 55–138

```
57 Объявляет — uLang::CUTF8StringBuilder ResultBuilder;
59 Объявляет — CUTF8StringView ResidualMangledName = StringView;
60 Цикл с условием — while(ResidualMangledName.IsFilled())
62   Объявляет — const UTF8Char Char = ResidualMangledName[0];
63   Если (Char != '_' || ResidualMangledName.ByteLen() < 2)
65     Вызывает ResultBuilder.Append(Char)
66     Записывает в ResidualMangledName значение ResidualMangledName.SubViewTrimBegin(1)
68   Иначе
71     Операция — struct FEscapeCode { UTF8Char Escaped; uLang::CUTF8String Unescaped; }
76     Объявляет — static const FEscapeCode EscapeCodes[] = { {'_', "_"}, {'K', "[]"}, {'L', "("}, {'M', ","}, {'N', ":"}, {'P', "^"}, {'Q', "?"}, {'R', ")"}, {'T', "->"}, {'U', "\'"}, };
89     Объявляет — bool bHandledEscapeCode = false;
90     Перебор — for (const FEscapeCode& EscapeCode : EscapeCodes)
92       Если (ResidualMangledName[1] == EscapeCode.Escaped)
94         Вызывает ResultBuilder.Append(EscapeCode.Unescaped)
95         Записывает в ResidualMangledName значение ResidualMangledName.SubViewTrimBegin(2)
96         Записывает в bHandledEscapeCode значение true
97         Выходит из ближайшего цикла или switch — break;
100     Если (!bHandledEscapeCode)
103       Если (ResidualMangledName.ByteLen() < 3)
105         Вызывает ResultBuilder.Append(ResidualMangledName)
106         Вызывает ResidualMangledName.Reset()
108       Иначе
110         Объявляет — auto ParseHexit = [](const UTF8Char Hexit) -> int8_t { return (Hexit >= '0' && Hexit <= '9') ? (Hexit - '0') : (Hexit >= 'a' && Hexit <= 'f') ? (Hexit - 'a' + 10) : (Hexit >= 'A' && Hexit <= 'F') ? (Hexit - 'A' + 10) : -1; };
118         Объявляет — int8_t Hexit1 = ParseHexit(ResidualMangledName[1]);
119         Объявляет — int8_t Hexit2 = ParseHexit(ResidualMangledName[2]);
120         Если (Hexit1 == -1 || Hexit2 == -1)
122           Вызывает ResultBuilder.Append(ResidualMangledName[0])
123           Вызывает ResultBuilder.Append(ResidualMangledName[1])
124           Вызывает ResultBuilder.Append(ResidualMangledName[2])
126         Иначе
128           Вызывает ResultBuilder.Append(UTF8Char(Hexit1 * 16 + Hexit2))
131         Записывает в ResidualMangledName значение ResidualMangledName.SubViewTrimBegin(3)
137 Возвращает ResultBuilder.MoveToString()
```

<a id="sym-1574784"></a>

## uLang::CppMangling::Demangle::__anona2d63bb00102

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/CppMangling.cpp, строка 111 · function

```
int8_t uLang::CppMangling::Demangle::__anona2d63bb00102(const UTF8Char Hexit)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — []
112 Возвращает (Hexit >= '0' && Hexit <= '9') ? (Hexit - '0') : (Hexit >= 'a' && Hexit <= 'f') ? (Hexit - 'a' + 10) : (Hexit >= 'A' && Hexit <= 'F') ? (Hexit - 'A' + 10) : -1
```

<a id="sym-1574785"></a>

## uLang::FilePathUtils::NormalizePath

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 12 · function

```
CUTF8String uLang::FilePathUtils::NormalizePath(const CUTF8StringView & Path)
```

AST · строки 12–37

```
14 Если (Path.IsEmpty())
16   Возвращает CUTF8String()
19 Возвращает CUTF8String(Path.ByteLen(), [&Path](UTF8Char* Memory) { memcpy(Memory, Path._Begin, Path.ByteLen()); // Normalize Windows drive letters to upper case. if (Path.ByteLen() >= 2 && CUnicode::IsLowerASCII(Memory[0]) && Memory[1] == ':') { Memory[0] = CUnicode::ToUpper_ASCII(Memory[0]); } for (UTF8Char* Ch = Memory + Path.ByteLen() - 1; Ch >= Memory; --Ch) { if (*Ch == '\\') { *Ch = '/'; } } })
```

<a id="sym-1574786"></a>

## uLang::FilePathUtils::NormalizePath::__anona4986d3e0102

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 20 · function

```
uLang::FilePathUtils::NormalizePath::__anona4986d3e0102(UTF8Char* Memory)
```

Лямбда AST · строки 20–36

```
19 Захват лямбды — [&Path]
21 Вызывает memcpy(Memory, Path._Begin, Path.ByteLen())
24 Если (Path.ByteLen() >= 2 && CUnicode::IsLowerASCII(Memory[0]) && Memory[1] == ':')
26   Записывает в Memory[0] значение CUnicode::ToUpper_ASCII(Memory[0])
29 Цикл — for (UTF8Char* Ch = Memory + Path.ByteLen() - 1; Ch >= Memory; --Ch)
31   Если (*Ch == '\\')
33     Записывает в *Ch значение '/'
```

<a id="sym-1574787"></a>

## uLang::FilePathUtils::IsPathRelative

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 39 · function

```
bool uLang::FilePathUtils::IsPathRelative(const CUTF8StringView & Path)
```

AST · строки 39–42

```
41 Возвращает (!Path.Contains(':') && Path.FirstByte() != '/' && Path.FirstByte() != '\\')
```

<a id="sym-1574788"></a>

## uLang::FilePathUtils::SplitPath

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 44 · function

```
bool uLang::FilePathUtils::SplitPath(const CUTF8StringView & FilePath,CUTF8StringView & OutDir,CUTF8StringView & OutFileName,bool bIncludeDirEndSlash)
```

AST · строки 44–66

```
46 Если (ULANG_ENSUREF(FilePath.IsFilled(), "Expected non-empty file path"))
48   Объявляет — const UTF8Char* LastDelim = FilePath._End;
49   Цикл с условием — while (--LastDelim >= FilePath._Begin)
51     Если (*LastDelim == '/' || *LastDelim == '\\')
54       Записывает в OutDir._Begin значение FilePath._Begin
55       Записывает в OutFileName._End значение FilePath._End
56       Записывает в OutDir._End значение LastDelim + (bIncludeDirEndSlash ? 1 : 0)
57       Записывает в OutFileName._Begin значение LastDelim + 1
58       Возвращает true
63 Вызывает OutDir.Reset()
64 Записывает в OutFileName значение FilePath
65 Возвращает false
```

<a id="sym-1574789"></a>

## uLang::FilePathUtils::AppendSlash

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 68 · function

```
CUTF8String uLang::FilePathUtils::AppendSlash(const CUTF8StringView & Path)
```

AST · строки 68–78

```
70 Если (Path.EndsWith("/") || Path.EndsWith("\\"))
72   Возвращает Path
75 Объявляет — CUTF8StringBuilder Result(Path);
76 Вызывает Result.Append("/")
77 Возвращает Result.MoveToString()
```

<a id="sym-1574790"></a>

## uLang::FilePathUtils::GetDirectory

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 80 · function

```
CUTF8String uLang::FilePathUtils::GetDirectory(const CUTF8StringView & Path,bool bIncludeDirEndSlash)
```

AST · строки 80–85

```
82 Объявляет — CUTF8StringView Parent, Child;
83 Вызывает SplitPath(Path, Parent, Child, bIncludeDirEndSlash)
84 Возвращает Parent
```

<a id="sym-1574791"></a>

## uLang::FilePathUtils::GetFileName

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 87 · function

```
CUTF8String uLang::FilePathUtils::GetFileName(const CUTF8StringView & Path)
```

AST · строки 87–92

```
89 Объявляет — CUTF8StringView Parent, Child;
90 Вызывает SplitPath(Path, Parent, Child)
91 Возвращает Child
```

<a id="sym-1574792"></a>

## uLang::FilePathUtils::SplitFileName

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 94 · function

```
void uLang::FilePathUtils::SplitFileName(const CUTF8StringView & FileName,CUTF8StringView & Stem,CUTF8StringView & Extension)
```

AST · строки 94–114

```
96 Если (FileName.IsFilled())
98   Объявляет — const UTF8Char* LastDelim = FileName._End;
99   Цикл с условием — while (--LastDelim >= FileName._Begin)
101     Если (*LastDelim == '.')
103       Записывает в Stem._Begin значение FileName._Begin
104       Записывает в Stem._End значение LastDelim
105       Записывает в Extension._Begin значение LastDelim
106       Записывает в Extension._End значение FileName._End
107       Завершает вызов без значения
112 Вызывает Extension.Reset()
113 Записывает в Stem значение FileName
```

<a id="sym-1574793"></a>

## uLang::FilePathUtils::CombinePaths

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 116 · function

```
CUTF8String uLang::FilePathUtils::CombinePaths(const CUTF8StringView & LhsPath,const CUTF8StringView & RhsPath)
```

AST · строки 116–148

```
118 Объявляет — CUTF8StringView TrimmedLhsPath = LhsPath;
119 Объявляет — CUTF8StringView TrimmedRhsPath = RhsPath;
121 Если (TrimmedLhsPath.LastByte() == '/' || TrimmedLhsPath.LastByte() == '\\')
123   Записывает в TrimmedLhsPath значение TrimmedLhsPath.SubViewTrimEnd(1)
126 Если (TrimmedRhsPath.FirstByte() == '/' || TrimmedRhsPath.FirstByte() == '\\')
128   Записывает в TrimmedRhsPath значение TrimmedRhsPath.SubViewTrimBegin(1)
131 Цикл с условием — while (TrimmedRhsPath.ByteLen() >= 3 && TrimmedRhsPath[0] == '.' && TrimmedRhsPath[1] == '.' && (TrimmedRhsPath[2] == '/' || TrimmedRhsPath[2] == '\\'))
133   Объявляет — CUTF8StringView Lhs1, Lhs2;
134   Если (!FilePathUtils::SplitPath(TrimmedLhsPath, Lhs1, Lhs2))
136     Выходит из ближайшего цикла или switch — break;
138   Записывает в TrimmedLhsPath значение Lhs1
139   Записывает в TrimmedRhsPath значение TrimmedRhsPath.SubViewTrimBegin(3)
142 Возвращает CUTF8String(TrimmedLhsPath.ByteLen() + TrimmedRhsPath.ByteLen() + 1, [&TrimmedLhsPath, &TrimmedRhsPath](UTF8Char* Memory) { memcpy(Memory, TrimmedLhsPath._Begin, TrimmedLhsPath.ByteLen()); memcpy(Memory + TrimmedLhsPath.ByteLen() + 1, TrimmedRhsPath._Begin, TrimmedRhsPath.ByteLen()); Memory[TrimmedLhsPath.ByteLen()] = '/'; })
```

<a id="sym-1574794"></a>

## uLang::FilePathUtils::CombinePaths::__anona4986d3e0202

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 143 · function

```
uLang::FilePathUtils::CombinePaths::__anona4986d3e0202(UTF8Char* Memory)
```

Лямбда AST · строки 143–147

```
142 Захват лямбды — [&TrimmedLhsPath, &TrimmedRhsPath]
144 Вызывает memcpy(Memory, TrimmedLhsPath._Begin, TrimmedLhsPath.ByteLen())
145 Вызывает memcpy(Memory + TrimmedLhsPath.ByteLen() + 1, TrimmedRhsPath._Begin, TrimmedRhsPath.ByteLen())
146 Записывает в Memory[TrimmedLhsPath.ByteLen()] значение '/'
```

<a id="sym-1574795"></a>

## uLang::FilePathUtils::ConvertRelativePathToFull

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 150 · function

```
CUTF8String uLang::FilePathUtils::ConvertRelativePathToFull(const CUTF8StringView & Path,const CUTF8StringView & BasePath)
```

AST · строки 150–158

```
152 Если (FilePathUtils::IsPathRelative(Path))
154   Возвращает FilePathUtils::CombinePaths(BasePath, Path)
157 Возвращает Path
```

<a id="sym-1574796"></a>

## uLang::FilePathUtils::ConvertFullPathToRelative

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 160 · function

```
CUTF8String uLang::FilePathUtils::ConvertFullPathToRelative(const CUTF8StringView & FullPath,const CUTF8StringView & BasePath)
```

AST · строки 160–220

```
162 Если (IsPathRelative(FullPath) || IsPathRelative(BasePath))
164   Возвращает CUTF8String()
167 Объявляет — const UTF8Char *ChFull, *ChBase;
168 Объявляет — const UTF8Char *CommonFull = nullptr, *CommonBase = nullptr;
171 Цикл — for (ChFull = FullPath._Begin, ChBase = BasePath._Begin; ChFull < FullPath._End && ChBase < BasePath._End; ++ChFull, ++ChBase)
173   Если ((*ChFull == '/' || *ChFull == '\\') && (*ChBase == '/' || *ChBase == '\\'))
175     Записывает в CommonFull значение ChFull
176     Записывает в CommonBase значение ChBase
178   Иначе
178     Если (CUnicode::ToUpper_ASCII(*ChFull) != CUnicode::ToUpper_ASCII(*ChBase))
180       Выходит из ближайшего цикла или switch — break;
184 Если (ChFull == FullPath._End || ChBase == BasePath._End)
186   Записывает в CommonFull значение ChFull
187   Записывает в CommonBase значение ChBase
190 Если (!CommonFull)
192   Возвращает CUTF8String()
196 Если (CommonFull < FullPath._End && (*CommonFull == '/' || *CommonFull == '\\'))
198   Операция — ++CommonFull
202 Если (CommonBase == BasePath._End)
205   Возвращает CUTF8StringView(CommonFull, FullPath._End)
209 Объявляет — CUTF8StringBuilder Result;
210 Цикл — for (ChBase = CommonBase; ChBase < BasePath._End; ++ChBase)
212   Если (*ChBase == '/' || *ChBase == '\\')
214     Вызывает Result.Append("..")
215     Вызывает Result.Append(*ChBase)
218 Вызывает Result.Append(CUTF8StringView(CommonFull, FullPath._End))
219 Возвращает Result.MoveToString()
```

<a id="sym-1574797"></a>

## uLang::FilePathUtils::GetNameFromFileOrDir

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 222 · function

```
CUTF8StringView uLang::FilePathUtils::GetNameFromFileOrDir(const CUTF8StringView & FilePath)
```

AST · строки 222–235

```
224 Объявляет — CUTF8StringView DirPath, FileName, Name, Extension;
225 Вызывает FilePathUtils::SplitPath(FilePath, DirPath, FileName)
226 Вызывает FilePathUtils::SplitFileName(FileName, Name, Extension)
227 Если (Name.IsFilled())
229   Возвращает Name
232 Объявляет — CUTF8StringView DirParent, DirName;
233 Вызывает FilePathUtils::SplitPath(DirPath, DirParent, DirName)
234 Возвращает DirName
```

<a id="sym-1574798"></a>

## uLang::FilePathUtils::IsDescendantOfDirectory

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/FilePathUtils.cpp, строка 237 · function

```
bool uLang::FilePathUtils::IsDescendantOfDirectory(const CUTF8StringView & ParentDirectory,const CUTF8StringView & PotentialDescendantDirectory)
```

AST · строки 237–249

```
240 Объявляет — bool bNextCharacterInModulePathIsSlash = false;
243 Если (PotentialDescendantDirectory.ByteLen() > ParentDirectory.ByteLen())
245   Записывает в bNextCharacterInModulePathIsSlash значение PotentialDescendantDirectory[ParentDirectory.ByteLen()] == '/' || PotentialDescendantDirectory[ParentDirectory.ByteLen()] == '\\'
248 Возвращает bNextCharacterInModulePathIsSlash && !memcmp(PotentialDescendantDirectory._Begin, ParentDirectory._Begin, ParentDirectory.ByteLen())
```

<a id="sym-1574799"></a>

## uLang::SplitString

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 12 · function

```
bool uLang::SplitString(const char * ToSplit,const char * Delim,CUTF8StringView & OutLeft,CUTF8StringView & OutRight)
```

AST · строки 12–25

```
14 Объявляет — CUTF8StringView ToSplitStrView(ToSplit);
15 Объявляет — CUTF8StringView DelimStrView(Delim);
17 Объявляет — UTF8Char* DelimStart = (UTF8Char*)std::strstr(ToSplit, Delim);
18 Если (DelimStart)
20   Записывает в OutLeft значение CUTF8StringView(ToSplitStrView._Begin, DelimStart)
21   Записывает в OutRight значение CUTF8StringView(((uint8_t*)DelimStart) + DelimStrView.ByteLen(), ToSplitStrView._End)
24 Возвращает DelimStart != nullptr
```

<a id="sym-1574800"></a>

## uLang::SplitString

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 27 · function

```
bool uLang::SplitString(const char * ToSplit,const UTF8Char Delim,CUTF8StringView & OutLeft,CUTF8StringView & OutRight,bool bReverse)
```

AST · строки 27–48

```
29 Объявляет — CUTF8StringView ToSplitStrView(ToSplit);
31 Объявляет — UTF8Char* DelimPtr = nullptr;
32 Если (bReverse)
34   Записывает в DelimPtr значение (UTF8Char*)std::strrchr(ToSplit, (char)Delim)
36 Иначе
38   Записывает в DelimPtr значение (UTF8Char*)std::strchr(ToSplit, (char)Delim)
41 Если (DelimPtr)
43   Записывает в OutLeft значение CUTF8StringView(ToSplitStrView._Begin, DelimPtr)
44   Записывает в OutRight значение CUTF8StringView(DelimPtr + 1, ToSplitStrView._End)
47 Возвращает DelimPtr != nullptr
```

<a id="sym-1574801"></a>

## uLang::ToUpper

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 50 · function

```
CUTF8String uLang::ToUpper(const CUTF8StringView & Str)
```

AST · строки 50–59

```
52 Возвращает CUTF8String(Str.ByteLen(), [&Str](UTF8Char* Memory) { for (const UTF8Char* Char = Str._Begin; Char != Str._End; ++Char, ++Memory) { *Memory = CUnicode::ToUpper_ASCII(*Char); } })
```

<a id="sym-1574802"></a>

## uLang::ToUpper::__anon94930e080102

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 53 · function

```
uLang::ToUpper::__anon94930e080102(UTF8Char* Memory)
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — [&Str]
54 Цикл — for (const UTF8Char* Char = Str._Begin; Char != Str._End; ++Char, ++Memory)
56   Записывает в *Memory значение CUnicode::ToUpper_ASCII(*Char)
```

<a id="sym-1574803"></a>

## uLang::IndexRangeToTextRange

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 61 · function

```
STextRange uLang::IndexRangeToTextRange(const SIdxRange & IndexRange,const CUTF8StringView & SourceText)
```

AST · строки 61–108

```
63 Объявляет — SIdxRange InIndexRange(IndexRange);
64 Если (!IndexRange.IsOrdered())
66   Записывает в InIndexRange значение {IndexRange._End, IndexRange._Begin}
68 Объявляет — STextRange Result = {0, 0, 0, 0};
69 Если (SourceText.IsEmpty())
71   Возвращает Result
73 Объявляет — uint32_t StartRow = 0;
74 Объявляет — uint32_t StartCol = 0;
75 Объявляет — uint32_t Counter = 0;
76 Цикл — for (auto It = SourceText.begin(); It != SourceText.end() && Counter < InIndexRange._Begin; ++It, ++Counter, ++StartCol)
79   Если (*It == '\n')
81     Операция — ++StartRow
82     Записывает в StartCol значение 0
85 Записывает в Counter значение InIndexRange._Begin
86 Объявляет — uint32_t EndRow = StartRow;
87 Объявляет — uint32_t EndCol = StartCol;
88 Объявляет — const CUTF8StringView SubView(SourceText);
89 Вызывает SubView.SubViewEnd(InIndexRange.GetLength())
90 Цикл — for (auto It = SubView.begin(); It != SubView.end() && Counter < InIndexRange._End; ++It, ++Counter, ++EndCol)
92   Если (*It == '\n')
94     Операция — ++EndRow
95     Записывает в EndCol значение 0
98 Если (IndexRange.IsOrdered())
100   Записывает в Result значение {StartRow, StartCol, EndRow, EndCol}
102 Иначе
104   Записывает в Result значение {EndRow, EndCol, StartRow, StartCol}
107 Возвращает Result
```

<a id="sym-1574804"></a>

## uLang::CountNumLeadingNewLines

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 110 · function

```
int32_t uLang::CountNumLeadingNewLines(const CUTF8StringView & Text)
```

AST · строки 110–135

```
112 Если (Text.IsEmpty())
114   Возвращает 0
116 Объявляет — int32_t NumOfNewLines = 0;
117 Цикл — for (auto ItChar = Text.begin(); ItChar != Text.end(); ++ItChar)
119   Выбор ветви — switch (*ItChar)
121     Ветка '\n'
122       Операция — ++NumOfNewLines
123       Операция — ULANG_FALLTHROUGH
124     Ветка '\r'
125       Операция — ULANG_FALLTHROUGH
126     Ветка '\t'
127       Операция — ULANG_FALLTHROUGH
128     Ветка ' '
129       Переходит к следующей итерации — continue;
130     Ветка default
131       Возвращает NumOfNewLines
134 Возвращает NumOfNewLines
```

<a id="sym-1574805"></a>

## uLang::CountNumTrailingNewLines

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 137 · function

```
int32_t uLang::CountNumTrailingNewLines(const CUTF8StringView & Text)
```

AST · строки 137–165

```
139 Если (Text.IsEmpty())
141   Возвращает 0
144 Объявляет — int32_t NumOfNewLines = 0;
146 Цикл — for (const UTF8Char* ItChar = Text._End - 1; ItChar != (Text._Begin - 1); --ItChar)
148   Выбор ветви — switch (*ItChar)
150     Ветка '\n'
151       Операция — ++NumOfNewLines
152       Операция — ULANG_FALLTHROUGH
153     Ветка '\r'
154       Операция — ULANG_FALLTHROUGH
155     Ветка '\t'
156       Операция — ULANG_FALLTHROUGH
157     Ветка ' '
158       Переходит к следующей итерации — continue;
159     Ветка default
160       Возвращает NumOfNewLines
164 Возвращает NumOfNewLines
```

<a id="sym-1574806"></a>

## uLang::HasTrailingNewLine

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 167 · function

```
bool uLang::HasTrailingNewLine(const CUTF8StringView & Text)
```

AST · строки 167–190

```
169 Если (Text.IsEmpty())
171   Возвращает false
173 Цикл — for (const UTF8Char* ItChar = Text._End - 1; ItChar != Text._Begin; --ItChar)
175   Выбор ветви — switch (*ItChar)
177     Ветка '\n'
178       Операция — ULANG_FALLTHROUGH
179     Ветка '\r'
180       Возвращает true
181     Ветка '\t'
182       Операция — ULANG_FALLTHROUGH
183     Ветка ' '
184       Переходит к следующей итерации — continue;
185     Ветка default
186       Возвращает false
189 Возвращает false
```

<a id="sym-1574807"></a>

## uLang::GetCurrentIndentationLevel

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 192 · function

```
int32_t uLang::GetCurrentIndentationLevel(const int32_t IndentSize,const CUTF8StringView & Text)
```

AST · строки 192–217

```
194 Если (Text.IsEmpty())
196   Возвращает 0
198 Объявляет — int32_t Result = 0;
199 Объявляет — int32_t SpaceCount = 0;
200 Цикл — for (int32_t Index = Text.ByteLen() - 1; Index != 0; --Index)
202   Если (Text[Index] == ' ')
204     Операция — ++SpaceCount
205     Если (SpaceCount == IndentSize)
207       Операция — ++Result
208       Записывает в SpaceCount значение 0
211   Иначе
213     Выходит из ближайшего цикла или switch — break;
216 Возвращает Result
```

<a id="sym-1574808"></a>

## uLang::FindLongestCommonPrefix

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/StringUtils.cpp, строка 219 · function

```
uLang::CUTF8String uLang::FindLongestCommonPrefix(const uLang::TArray<uLang::CUTF8String> Strings)
```

AST · строки 219–250

```
221 Объявляет — const int32_t NumStrings = Strings.Num();
222 Если (NumStrings == 0)
224   Возвращает ""
226 Иначе
226   Если (NumStrings == 1)
228     Возвращает Strings[0]
230 Объявляет — const uLang::CUTF8String FirstString = Strings[0];
231 Объявляет — const int32_t FirstStringLen = FirstString.ByteLen();
232 Цикл — for (int32_t CurrentByteIndex = 0; CurrentByteIndex < FirstStringLen; ++CurrentByteIndex)
234   Объявляет — const uLang::UTF8Char CurrentByte = FirstString.AsUTF8()[CurrentByteIndex];
235   Цикл — for (int32_t NextStringIndex = 1; NextStringIndex < NumStrings; ++NextStringIndex)
237     Объявляет — const uLang::CUTF8String NextString = Strings[NextStringIndex];
238     Если (NextString.IsEmpty())
240       Возвращает ""
242     Объявляет — const int32_t NextStringLen = NextString.ByteLen();
243     Если (CurrentByteIndex == NextStringLen || NextString.AsUTF8()[CurrentByteIndex] != CurrentByte)
245       Возвращает uLang::CUTF8StringView(FirstString.AsUTF8(), FirstString.AsUTF8() + CurrentByteIndex)
249 Возвращает FirstString
```

<a id="sym-1574809"></a>

## uLang::CSymbolTable::CSymbolTable

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 13 · function

```
uLang::CSymbolTable::CSymbolTable(uint32_t NumHashBuckets,uint32_t IdChunkShift)
```

AST · строки 13–27

```
14 Инициализирует — : _Allocator(4096) , _IdChunkShift(IdChunkShift) , _HighestUsedId(SymbolId_Null)
18 Вызывает ULANG_ASSERTF(CMath::IsPowerOf2(NumHashBuckets), "NumHashBuckets must be a power of 2!")
20 Вызывает _HashBuckets.AddZeroed(NumHashBuckets)
21 Если (_IdChunkShift)
25   Вызывает _IdLookupTable.Reserve(32)
```

<a id="sym-1574810"></a>

## uLang::CSymbolTable::~CSymbolTable

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 29 · function

```
uLang::CSymbolTable::~CSymbolTable()
```

AST · строки 29–36

```
32 Перебор — for (SEntry ** Chunk : _IdLookupTable)
34   Вызывает GetSystemParams()._HeapFree(Chunk)
```

<a id="sym-1574811"></a>

## uLang::CSymbolTable::GetBucketIndex

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 38 · function

```
uint32_t uLang::CSymbolTable::GetBucketIndex(const CUTF8StringView & Text) const
```

AST · строки 38–41

```
40 Возвращает CCRC16::Generate(Text._Begin, Text._End) & (_HashBuckets.Num() - 1)
```

<a id="sym-1574812"></a>

## uLang::CSymbolTable::AddInternal

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 43 · function

```
const CSymbolTable::SEntry * uLang::CSymbolTable::AddInternal(const CUTF8StringView & Text,uint32_t BucketIndex,bool bIsGenerated)
```

AST · строки 43–88

```
46 Объявляет — const uint32_t ByteLength = Text.ByteLen();
47 Объявляет — const size_t EntryTotalBytes = offsetof(SEntry, _Data) + ByteLength + 1;
48 Если (ByteLength > MaxSymbolLength)
50   Возвращает nullptr
52 Объявляет — SEntry * NewEntry = (SEntry *)_Allocator.Allocate(uint32_t(EntryTotalBytes));
53 Объявляет — SymbolId NewId = ++_HighestUsedId;
54 Записывает в NewEntry->_ByteLength значение ByteLength
55 Записывает в NewEntry->_bIsGenerated значение bIsGenerated
56 Записывает в NewEntry->_Id значение NewId
59 Вызывает memcpy(NewEntry->_Data, Text._Begin, ByteLength)
60 Записывает в NewEntry->_Data[ByteLength] значение 0
63 Если (_HashBuckets.Num())
65   Объявляет — SEntry *& HeadEntry = _HashBuckets[BucketIndex];
66   Записывает в NewEntry->_HashNext значение HeadEntry
67   Записывает в HeadEntry значение NewEntry
71 Если (_IdChunkShift)
73   Объявляет — uint32_t Index = NewId - 1;
74   Объявляет — uint32_t ChunkSize = 1 << _IdChunkShift;
75   Объявляет — uint32_t ChunkIndex = Index >> _IdChunkShift;
76   Объявляет — uint32_t WithinChunkIndex = Index & (ChunkSize - 1);
77   Если (WithinChunkIndex == 0)
80     Объявляет — SEntry ** NewChunk = (SEntry **)GetSystemParams()._HeapMalloc(ChunkSize * sizeof(SEntry*));
81     Вызывает _IdLookupTable.Add(NewChunk)
82     Вызывает ULANG_ASSERTF(((uint32_t)_IdLookupTable.Num()) == ChunkIndex + 1, "Must add exactly to the end of the lookup table.")
84   Записывает в _IdLookupTable[ChunkIndex][WithinChunkIndex] значение NewEntry
87 Возвращает NewEntry
```

<a id="sym-1574813"></a>

## uLang::CSymbolTable::FindOrAddInternal

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 90 · function

```
const CSymbolTable::SEntry * uLang::CSymbolTable::FindOrAddInternal(const CUTF8StringView & Text,bool bIsGenerated)
```

AST · строки 90–106

```
93 Если (Text.IsEmpty())
95   Возвращает &CSymbolTable::_EntryNull
99 Объявляет — uint32_t BucketIndex = GetBucketIndex(Text);
100 Цикл — for (SEntry * Entry = _HashBuckets[BucketIndex]; Entry; Entry = Entry->_HashNext)
102   Если (Entry->AsStringView() == Text && !!Entry->_bIsGenerated == bIsGenerated)
102     Возвращает Entry
105 Возвращает AddInternal(Text, BucketIndex, bIsGenerated)
```

<a id="sym-1574814"></a>

## uLang::CSymbolTable::Find

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 108 · function

```
TOptional<CSymbol> uLang::CSymbolTable::Find(const CUTF8StringView & Text,bool bIsGenerated) const
```

AST · строки 108–124

```
111 Если (Text.IsEmpty())
113   Возвращает CSymbol(&CSymbolTable::_EntryNull)
117 Объявляет — uint32_t BucketIndex = GetBucketIndex(Text);
118 Цикл — for (SEntry * Entry = _HashBuckets[BucketIndex]; Entry; Entry = Entry->_HashNext)
120   Если (Entry->AsStringView() == Text && !!Entry->_bIsGenerated == bIsGenerated)
120     Возвращает CSymbol(Entry)
123 Возвращает TOptional<CSymbol>()
```

<a id="sym-1574815"></a>

## uLang::CSymbolTable::Add

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 126 · function

```
TOptional<CSymbol> uLang::CSymbolTable::Add(const CUTF8StringView & Text,bool bIsGenerated)
```

AST · строки 126–133

```
128 Если (const CSymbolTable::SEntry* Symbol = FindOrAddInternal(Text, bIsGenerated))
130   Возвращает CSymbol(Symbol)
132 Возвращает TOptional<CSymbol>()
```

<a id="sym-1574816"></a>

## uLang::CSymbolTable::AddChecked

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 135 · function

```
CSymbol uLang::CSymbolTable::AddChecked(const CUTF8StringView & Text,bool bIsGenerated)
```

AST · строки 135–140

```
137 Объявляет — const CSymbolTable::SEntry* Symbol = FindOrAddInternal(Text, bIsGenerated);
138 Вызывает ULANG_ASSERTF(Symbol != nullptr, "Identifier is too long.")
139 Возвращает CSymbol(Symbol)
```

<a id="sym-1574817"></a>

## uLang::CSymbolTable::ReAdd

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Symbol.cpp, строка 142 · function

```
void uLang::CSymbolTable::ReAdd(CSymbol & Symbol)
```

AST · строки 142–148

```
144 Если (Symbol._Entry != &CSymbolTable::_EntryNull)
146   Записывает в Symbol._Entry значение FindOrAddInternal(Symbol.AsStringView(), Symbol.IsGenerated())
```

<a id="sym-1574818"></a>

## __anona96e49e70111::FindLowerBound

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Unicode.cpp, строка 10 · function

```
int32_t __anona96e49e70111::FindLowerBound(const T * SortedTable,int32_t TableSize,uint32_t Value)
```

AST · строки 10–29

```
12 Объявляет — int32_t Lo = 0;
13 Объявляет — int32_t Hi = TableSize;
14 Цикл с условием — while (true)
16   Объявляет — int32_t Mid = (Lo + Hi) / 2;
17   Если (SortedTable[Mid] <= Value)
19     Если (Mid == Lo)
19       Выходит из ближайшего цикла или switch — break;
20     Записывает в Lo значение Mid
22   Иначе
24     Записывает в Hi значение Mid
25     Если (Mid == Lo)
25       Выходит из ближайшего цикла или switch — break;
28 Возвращает Hi - 1
```

<a id="sym-1574819"></a>

## uLang::CUnicode::EncodeUTF8

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Unicode.cpp, строка 222 · function

```
SUTF8CodePoint uLang::CUnicode::EncodeUTF8(UniCodePoint CodePoint)
```

AST · строки 222–260

```
224 Объявляет — SUTF8CodePoint Result;
225 Если (CodePoint < 0x80)
228   Записывает в Result.NumUnits значение 1
229   Записывает в Result.Units[0] значение UTF8Char(CodePoint)
231 Иначе
231   Если (CodePoint < 0x800)
234     Записывает в Result.NumUnits значение 2
235     Записывает в Result.Units[0] значение UTF8Char(((CodePoint >> 6) & 0x1F) | 0xC0)
236     Записывает в Result.Units[1] значение UTF8Char(((CodePoint ) & 0x3F) | 0x80)
238   Иначе
238     Если (CodePoint < 0x10000)
241       Записывает в Result.NumUnits значение 3
242       Записывает в Result.Units[0] значение UTF8Char(((CodePoint >> 12) & 0x0F) | 0xE0)
243       Записывает в Result.Units[1] значение UTF8Char(((CodePoint >> 6) & 0x3F) | 0x80)
244       Записывает в Result.Units[2] значение UTF8Char(((CodePoint ) & 0x3F) | 0x80)
246     Иначе
246       Если (CodePoint < 0x200000)
249         Записывает в Result.NumUnits значение 4
250         Записывает в Result.Units[0] значение UTF8Char(((CodePoint >> 18) & 0x07) | 0xF0)
251         Записывает в Result.Units[1] значение UTF8Char(((CodePoint >> 12) & 0x3F) | 0x80)
252         Записывает в Result.Units[2] значение UTF8Char(((CodePoint >> 6) & 0x3F) | 0x80)
253         Записывает в Result.Units[3] значение UTF8Char(((CodePoint ) & 0x3F) | 0x80)
255       Иначе
257         Записывает в Result.NumUnits значение 0
259 Возвращает Result
```

<a id="sym-1574820"></a>

## uLang::CUnicode::DecodeUTF8NonASCII

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Unicode.cpp, строка 262 · function

```
SUniCodePointLength uLang::CUnicode::DecodeUTF8NonASCII(const UTF8Char * Text,size_t TextByteLength)
```

AST · строки 262–380

```
264 Вызывает ULANG_ASSERTF(TextByteLength > 0 && *Text >= ASCII_RANGE, "DecodeUTF8NonASCII() was called with empty string or ASCII code point.")
267 Объявляет — constexpr UniCodePoint BogusCodePoint = 0xFFFD;
268 Объявляет — constexpr UniCodePoint UTF16HighSurrogateStartCodePoint = 0xD800;
269 Объявляет — constexpr UniCodePoint UTF16HighSurrogateEndCodePoint = 0xDBFF;
270 Объявляет — constexpr UniCodePoint UTF16LowSurrogateStartCodePoint = 0xDC00;
271 Объявляет — constexpr UniCodePoint UTF16LowSurrogateEndCodePoint = 0xDFFF;
273 Объявляет — UniCodePoint Byte1 = *Text;
274 Объявляет — UniCodePoint Byte2, Byte3, Byte4;
277 Если (Byte1 >= 192 && Byte1 < 224)
280   Если (TextByteLength < 2)
282     Возвращает { BogusCodePoint, uint8_t(TextByteLength) }
285   Обновляет Byte1 операцией -= с (128 + 64)
286   Записывает в Byte2 значение *++Text
287   Если ((Byte2 & (128 + 64)) == 128)
289     Объявляет — UniCodePoint CodePoint = ((Byte1 << 6) | (Byte2 - 128));
290     Если ((CodePoint >= 0x80) && (CodePoint <= 0x7FF))
292       Возвращает { CodePoint, 2 }
296 Иначе
296   Если (Byte1 < 240)
299     Если (TextByteLength < 3)
301       Возвращает { BogusCodePoint, uint8_t(TextByteLength) }
304     Обновляет Byte1 операцией -= с (128 + 64 + 32)
305     Записывает в Byte2 значение *++Text
306     Записывает в Byte3 значение *++Text
307     Если ((Byte2 & (128 + 64)) == 128 && (Byte3 & (128 + 64)) == 128)
309       Объявляет — UniCodePoint CodePoint = (((Byte1 << 12)) | ((Byte2 - 128) << 6) | ((Byte3 - 128)));
312       Если ((CodePoint < UTF16HighSurrogateStartCodePoint || CodePoint > UTF16HighSurrogateEndCodePoint) && (CodePoint < UTF16LowSurrogateStartCodePoint || CodePoint > UTF16LowSurrogateEndCodePoint) && (CodePoint >= 0x800 && CodePoint <= 0xFFFF))
316         Возвращает { CodePoint, 3 }
320   Иначе
320     Если (Byte1 < 248)
323       Если (TextByteLength < 4)
325         Возвращает { BogusCodePoint, uint8_t(TextByteLength) }
328       Обновляет Byte1 операцией -= с (128 + 64 + 32 + 16)
329       Записывает в Byte2 значение *++Text
330       Записывает в Byte3 значение *++Text
331       Записывает в Byte4 значение *++Text
332       Если ((Byte2 & (128 + 64)) == 128 && (Byte3 & (128 + 64)) == 128 && (Byte4 & (128 + 64)) == 128)
334         Объявляет — UniCodePoint CodePoint = (((Byte1 << 18)) | ((Byte2 - 128) << 12) | ((Byte3 - 128) << 6) | ((Byte4 - 128)));
335         Если ((CodePoint >= 0x10000) && (CodePoint <= 0x10FFFF))
337           Возвращает { CodePoint, 4 }
344     Иначе
344       Если (Byte1 < 252)
347         Если (TextByteLength < 5)
349           Возвращает { BogusCodePoint, uint8_t(TextByteLength) }
352         Если ((*++Text & (128 + 64)) == 128 && (*++Text & (128 + 64)) == 128 && (*++Text & (128 + 64)) == 128 && (*++Text & (128 + 64)) == 128)
357           Возвращает { BogusCodePoint, 5 }
360       Иначе
363         Если (TextByteLength < 6)
365           Возвращает { BogusCodePoint, uint8_t(TextByteLength) }
368         Если ((*++Text & (128 + 64)) == 128 && (*++Text & (128 + 64)) == 128 && (*++Text & (128 + 64)) == 128 && (*++Text & (128 + 64)) == 128 && (*++Text & (128 + 64)) == 128)
374           Возвращает { BogusCodePoint, 6 }
379 Возвращает { BogusCodePoint, 1 }
```

<a id="sym-1574821"></a>

## uLang::CUnicode::IsIdentifierStartNonASCII

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Unicode.cpp, строка 382 · function

```
bool uLang::CUnicode::IsIdentifierStartNonASCII(UniCodePoint CodePoint)
```

AST · строки 382–390

```
384 Вызывает ULANG_ASSERTF(CodePoint >= ASCII_RANGE, "IsIdentifierStartNonASCII() was called with ASCII code point.")
387 Возвращает (CodePoint < 0x10000 ? (FindLowerBound(UnicodeIdentifierStartLookup16, ULANG_COUNTOF(UnicodeIdentifierStartLookup16), CodePoint) & 1) == 0 : (FindLowerBound(UnicodeIdentifierStartLookup32, ULANG_COUNTOF(UnicodeIdentifierStartLookup32), CodePoint) & 1) == 0)
```

<a id="sym-1574822"></a>

## uLang::CUnicode::IsIdentifierTailNonASCII

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/Unicode.cpp, строка 392 · function

```
bool uLang::CUnicode::IsIdentifierTailNonASCII(UniCodePoint CodePoint)
```

AST · строки 392–400

```
394 Вызывает ULANG_ASSERTF(CodePoint >= ASCII_RANGE, "IsIdentifierTailNonASCII() was called with ASCII code point.")
397 Возвращает (CodePoint < 0x10000 ? (FindLowerBound(UnicodeIdentifierTailLookup16, ULANG_COUNTOF(UnicodeIdentifierTailLookup16), CodePoint) & 1) == 0 : (FindLowerBound(UnicodeIdentifierTailLookup32, ULANG_COUNTOF(UnicodeIdentifierTailLookup32), CodePoint) & 1) == 0)
```

<a id="sym-1574823"></a>

## uLang::VerseStringEscaping::EscapeString

Source/Runtime/Solaris/uLangCore/Private/uLang/Common/Text/VerseStringEscaping.cpp, строка 8 · function

```
uLang::CUTF8String uLang::VerseStringEscaping::EscapeString(const uLang::CUTF8StringView & StringView)
```

Границы Ctags · строки 8–41

```
10 Объявляет — CUTF8StringBuilder EscapedText;
11 Цикл — for (const UTF8Char* Ch = StringView._Begin; Ch < StringView._End; ++Ch)
13   Выбор ветви — switch (*Ch)
15     Ветка '\t'
15       Вызывает EscapedText.Append("\\t")
15       Выходит из ближайшего цикла или switch — break;
16     Ветка '\n'
16       Вызывает EscapedText.Append("\\n")
16       Выходит из ближайшего цикла или switch — break;
17     Ветка '\r'
17       Вызывает EscapedText.Append("\\r")
17       Выходит из ближайшего цикла или switch — break;
18     Ветка '"'
18       Вызывает EscapedText.Append("\\\"")
18       Выходит из ближайшего цикла или switch — break;
19     Ветка '#'
19       Вызывает EscapedText.Append("\\#")
19       Выходит из ближайшего цикла или switch — break;
20     Ветка '&'
20       Вызывает EscapedText.Append("\\&")
20       Выходит из ближайшего цикла или switch — break;
21     Ветка '\''
21       Вызывает EscapedText.Append("\\'")
21       Выходит из ближайшего цикла или switch — break;
22     Ветка '<'
22       Вызывает EscapedText.Append("\\<")
22       Выходит из ближайшего цикла или switch — break;
23     Ветка '>'
23       Вызывает EscapedText.Append("\\>")
23       Выходит из ближайшего цикла или switch — break;
24     Ветка '\\'
24       Вызывает EscapedText.Append("\\\\")
24       Выходит из ближайшего цикла или switch — break;
25     Ветка '{'
25       Вызывает EscapedText.Append("\\{")
25       Выходит из ближайшего цикла или switch — break;
26     Ветка '}'
26       Вызывает EscapedText.Append("\\}")
26       Выходит из ближайшего цикла или switch — break;
27     Ветка '~'
27       Вызывает EscapedText.Append("\\~")
27       Выходит из ближайшего цикла или switch — break;
28     Ветка default
29       Если (*Ch < 0x20u || *Ch >= 0x7F)
31         Вызывает EscapedText.AppendFormat("{0o%02x}", *Ch)
33       Иначе
35         Вызывает EscapedText.Append(*Ch)
37       Выходит из ближайшего цикла или switch — break;
40 Возвращает EscapedText.MoveToString()
```

<a id="sym-1574824"></a>

## uLang::AllOf

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/AllOf.h, строка 10 · function

```
bool uLang::AllOf(FirstIterator First,LastIterator Last,Function F)
```

AST · строки 10–20

```
12 Цикл — for (; First != Last; ++First)
14   Если (!uLang::Invoke(F, *First))
16     Возвращает false
19 Возвращает true
```

<a id="sym-1574825"></a>

## uLang::AllOf

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/AllOf.h, строка 23 · function

```
bool uLang::AllOf(Range && R,Function && F)
```

AST · строки 23–26

```
25 Возвращает uLang::AllOf(R.begin(), R.end(), uLang::ForwardArg<Function>(F))
```

<a id="sym-1574826"></a>

## uLang::AnyOf

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/AnyOf.h, строка 10 · function

```
bool uLang::AnyOf(FirstIterator First,LastIterator Last,Function F)
```

AST · строки 10–20

```
12 Цикл — for (; First != Last; ++First)
14   Если (uLang::Invoke(F, *First))
16     Возвращает true
19 Возвращает false
```

<a id="sym-1574827"></a>

## uLang::AnyOf

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/AnyOf.h, строка 23 · function

```
bool uLang::AnyOf(Range && R,Function && F)
```

AST · строки 23–26

```
25 Возвращает uLang::AnyOf(R.begin(), R.end(), uLang::ForwardArg<Function>(F))
```

<a id="sym-1574828"></a>

## uLang::AlgoImpl::LowerBoundInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 27 · function

```
SizeType uLang::AlgoImpl::LowerBoundInternal(RangeValueType * First,const SizeType Num,const PredicateValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 27–47

```
30 Объявляет — SizeType Start = 0;
32 Объявляет — SizeType Size = Num;
35 Цикл с условием — while (Size > 0)
37   Объявляет — const SizeType LeftoverSize = Size % 2;
38   Записывает в Size значение Size / 2
40   Объявляет — const SizeType CheckIndex = Start + Size;
41   Объявляет — const SizeType StartIfLess = CheckIndex + LeftoverSize;
43   Объявляет — auto&& CheckValue = Invoke(Projection, First[CheckIndex]);
44   Записывает в Start значение SortPredicate(CheckValue, Value) ? StartIfLess : Start
46 Возвращает Start
```

<a id="sym-1574829"></a>

## uLang::AlgoImpl::UpperBoundInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 60 · function

```
SizeType uLang::AlgoImpl::UpperBoundInternal(RangeValueType * First,const SizeType Num,const PredicateValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 60–81

```
63 Объявляет — SizeType Start = 0;
65 Объявляет — SizeType Size = Num;
68 Цикл с условием — while (Size > 0)
70   Объявляет — const SizeType LeftoverSize = Size % 2;
71   Записывает в Size значение Size / 2
73   Объявляет — const SizeType CheckIndex = Start + Size;
74   Объявляет — const SizeType StartIfLess = CheckIndex + LeftoverSize;
76   Объявляет — auto&& CheckValue = Invoke(Projection, First[CheckIndex]);
77   Записывает в Start значение !SortPredicate(Value, CheckValue) ? StartIfLess : Start
80 Возвращает Start
```

<a id="sym-1574830"></a>

## uLang::Algo::LowerBound

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 96 · function

```
decltype(GetNum (Range)) uLang::Algo::LowerBound(const RangeType & Range,const ValueType & Value,SortPredicateType SortPredicate)
```

AST · строки 96–99

```
98 Возвращает AlgoImpl::LowerBoundInternal(GetData(Range), GetNum(Range), Value, FIdentityFunctor(), SortPredicate)
```

<a id="sym-1574831"></a>

## uLang::Algo::LowerBound

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 101 · function

```
decltype(GetNum (Range)) uLang::Algo::LowerBound(const RangeType & Range,const ValueType & Value)
```

AST · строки 101–104

```
103 Возвращает AlgoImpl::LowerBoundInternal(GetData(Range), GetNum(Range), Value, FIdentityFunctor(), TLess<>())
```

<a id="sym-1574832"></a>

## uLang::Algo::LowerBoundBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 117 · function

```
decltype(GetNum (Range)) uLang::Algo::LowerBoundBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 117–120

```
119 Возвращает AlgoImpl::LowerBoundInternal(GetData(Range), GetNum(Range), Value, Projection, SortPredicate)
```

<a id="sym-1574833"></a>

## uLang::Algo::LowerBoundBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 122 · function

```
decltype(GetNum (Range)) uLang::Algo::LowerBoundBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection)
```

AST · строки 122–125

```
124 Возвращает AlgoImpl::LowerBoundInternal(GetData(Range), GetNum(Range), Value, Projection, TLess<>())
```

<a id="sym-1574834"></a>

## uLang::Algo::UpperBound

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 137 · function

```
decltype(GetNum (Range)) uLang::Algo::UpperBound(const RangeType & Range,const ValueType & Value,SortPredicateType SortPredicate)
```

AST · строки 137–140

```
139 Возвращает AlgoImpl::UpperBoundInternal(GetData(Range), GetNum(Range), Value, FIdentityFunctor(), SortPredicate)
```

<a id="sym-1574835"></a>

## uLang::Algo::UpperBound

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 142 · function

```
decltype(GetNum (Range)) uLang::Algo::UpperBound(const RangeType & Range,const ValueType & Value)
```

AST · строки 142–145

```
144 Возвращает AlgoImpl::UpperBoundInternal(GetData(Range), GetNum(Range), Value, FIdentityFunctor(), TLess<>())
```

<a id="sym-1574836"></a>

## uLang::Algo::UpperBoundBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 158 · function

```
decltype(GetNum (Range)) uLang::Algo::UpperBoundBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 158–161

```
160 Возвращает AlgoImpl::UpperBoundInternal(GetData(Range), GetNum(Range), Value, Projection, SortPredicate)
```

<a id="sym-1574837"></a>

## uLang::Algo::UpperBoundBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 163 · function

```
decltype(GetNum (Range)) uLang::Algo::UpperBoundBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection)
```

AST · строки 163–166

```
165 Возвращает AlgoImpl::UpperBoundInternal(GetData(Range), GetNum(Range), Value, Projection, TLess<>())
```

<a id="sym-1574838"></a>

## uLang::Algo::BinarySearch

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 177 · function

```
decltype(GetNum (Range)) uLang::Algo::BinarySearch(const RangeType & Range,const ValueType & Value,SortPredicateType SortPredicate)
```

AST · строки 177–190

```
179 Объявляет — auto CheckIndex = LowerBound(Range, Value, SortPredicate);
180 Если (CheckIndex < GetNum(Range))
182   Объявляет — auto&& CheckValue = GetData(Range)[CheckIndex];
184   Если (!SortPredicate(Value, CheckValue))
186     Возвращает CheckIndex
189 Возвращает IndexNone
```

<a id="sym-1574839"></a>

## uLang::Algo::BinarySearch

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 192 · function

```
auto uLang::Algo::BinarySearch(const RangeType & Range,const ValueType & Value)
```

AST · строки 192–195

```
194 Возвращает BinarySearch(Range, Value, TLess<>())
```

<a id="sym-1574840"></a>

## uLang::Algo::BinarySearchBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 207 · function

```
decltype(GetNum (Range)) uLang::Algo::BinarySearchBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 207–220

```
209 Объявляет — auto CheckIndex = LowerBoundBy(Range, Value, Projection, SortPredicate);
210 Если (CheckIndex < GetNum(Range))
212   Объявляет — auto&& CheckValue = Invoke(Projection, GetData(Range)[CheckIndex]);
214   Если (!SortPredicate(Value, CheckValue))
216     Возвращает CheckIndex
219 Возвращает IndexNone
```

<a id="sym-1574841"></a>

## uLang::Algo::BinarySearchBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/BinarySearch.h, строка 222 · function

```
auto uLang::Algo::BinarySearchBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection)
```

AST · строки 222–225

```
224 Возвращает BinarySearchBy(Range, Value, Projection, TLess<>())
```

<a id="sym-1574842"></a>

## uLang::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Cases.h, строка 10 · function

```
bool uLang::operator ==(const U & Left,TCases Right)
```

AST · строки 10–13

```
12 Возвращает (... || (Left == Args))
```

<a id="sym-1574843"></a>

## uLang::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Cases.h, строка 16 · function

```
bool uLang::operator ==(TCases Left,const U & Right)
```

AST · строки 16–19

```
18 Возвращает (... || (Args == Right))
```

<a id="sym-1574844"></a>

## uLang::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Cases.h, строка 22 · function

```
bool uLang::operator !=(const U & Left,TCases Right)
```

AST · строки 22–25

```
24 Возвращает (... && (Left != Args))
```

<a id="sym-1574845"></a>

## uLang::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Cases.h, строка 28 · function

```
bool uLang::operator !=(TCases Left,const U & Right)
```

AST · строки 28–31

```
30 Возвращает (... && (Args != Right))
```

<a id="sym-1574846"></a>

## uLang::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Contains.h, строка 10 · function

```
bool uLang::Contains(TFirst First,TLast Last,T && Arg)
```

AST · строки 10–13

```
12 Возвращает Find(First, Last, uLang::ForwardArg<T>(Arg)) != Last
```

<a id="sym-1574847"></a>

## uLang::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Contains.h, строка 16 · function

```
bool uLang::Contains(TRange && Range,T && Arg)
```

AST · строки 16–19

```
18 Возвращает Contains(Range.begin(), Range.end(), uLang::ForwardArg<T>(Arg))
```

<a id="sym-1574848"></a>

## uLang::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Find.h, строка 9 · function

```
TFirst uLang::Find(TFirst First,TLast Last,T && Arg)
```

AST · строки 9–19

```
11 Цикл — for (; First != Last; ++First)
13   Если (*First == Arg)
15     Выходит из ближайшего цикла или switch — break;
18 Возвращает First
```

<a id="sym-1574849"></a>

## uLang::FindIf

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/FindIf.h, строка 9 · function

```
TFirst uLang::FindIf(TFirst First,TLast Last,TFunction Function)
```

AST · строки 9–19

```
11 Цикл — for (; First != Last; ++First)
13   Если (uLang::Invoke(Function, *First))
15     Выходит из ближайшего цикла или switch — break;
18 Возвращает First
```

<a id="sym-1574850"></a>

## uLang::AlgoImpl::HeapGetLeftChildIndex

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 22 · function

```
int32_t uLang::AlgoImpl::HeapGetLeftChildIndex(int32_t Index)
```

AST · строки 22–25

```
24 Возвращает Index * 2 + 1
```

<a id="sym-1574851"></a>

## uLang::AlgoImpl::HeapIsLeaf

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 33 · function

```
bool uLang::AlgoImpl::HeapIsLeaf(int32_t Index,int32_t Count)
```

AST · строки 33–36

```
35 Возвращает HeapGetLeftChildIndex(Index) >= Count
```

<a id="sym-1574852"></a>

## uLang::AlgoImpl::HeapGetParentIndex

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 44 · function

```
int32_t uLang::AlgoImpl::HeapGetParentIndex(int32_t Index)
```

AST · строки 44–47

```
46 Возвращает (Index - 1) / 2
```

<a id="sym-1574853"></a>

## uLang::AlgoImpl::HeapSiftDown

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 59 · function

```
void uLang::AlgoImpl::HeapSiftDown(RangeValueType * Heap,int32_t Index,const int32_t Count,const ProjectionType & Projection,const PredicateType & Predicate)
```

AST · строки 59–80

```
61 Цикл с условием — while (!HeapIsLeaf(Index, Count))
63   Объявляет — const int32_t LeftChildIndex = HeapGetLeftChildIndex(Index);
64   Объявляет — const int32_t RightChildIndex = LeftChildIndex + 1;
66   Объявляет — int32_t MinChildIndex = LeftChildIndex;
67   Если (RightChildIndex < Count)
69     Записывает в MinChildIndex значение Predicate( uLang::Invoke(Projection, Heap[LeftChildIndex]), uLang::Invoke(Projection, Heap[RightChildIndex]) ) ? LeftChildIndex : RightChildIndex
72   Если (!Predicate( uLang::Invoke(Projection, Heap[MinChildIndex]), uLang::Invoke(Projection, Heap[Index]) ))
74     Выходит из ближайшего цикла или switch — break;
77   Вызывает uLang::Swap(Heap[Index], Heap[MinChildIndex])
78   Записывает в Index значение MinChildIndex
```

<a id="sym-1574854"></a>

## uLang::AlgoImpl::HeapSiftUp

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 94 · function

```
int32_t uLang::AlgoImpl::HeapSiftUp(RangeValueType * Heap,int32_t RootIndex,int32_t NodeIndex,const ProjectionType & Projection,const PredicateType & Predicate)
```

AST · строки 94–109

```
96 Цикл с условием — while (NodeIndex > RootIndex)
98   Объявляет — int32_t ParentIndex = HeapGetParentIndex(NodeIndex);
99   Если (!Predicate( uLang::Invoke(Projection, Heap[NodeIndex]), uLang::Invoke(Projection, Heap[ParentIndex]) ))
101     Выходит из ближайшего цикла или switch — break;
104   Вызывает uLang::Swap(Heap[NodeIndex], Heap[ParentIndex])
105   Записывает в NodeIndex значение ParentIndex
108 Возвращает NodeIndex
```

<a id="sym-1574855"></a>

## uLang::AlgoImpl::HeapifyInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 121 · function

```
void uLang::AlgoImpl::HeapifyInternal(RangeValueType * First,int32_t Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 121–127

```
123 Цикл — for (int32_t Index = HeapGetParentIndex(Num - 1); Index >= 0; Index--)
125   Вызывает HeapSiftDown(First, Index, Num, Projection, Predicate)
```

<a id="sym-1574856"></a>

## uLang::AlgoImpl::HeapSortInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 138 · function

```
void uLang::AlgoImpl::HeapSortInternal(RangeValueType * First,int32_t Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 138–149

```
140 Объявляет — TReversePredicate< PredicateType > ReversePredicateWrapper(Predicate);
141 Вызывает HeapifyInternal(First, Num, Projection, ReversePredicateWrapper)
143 Цикл — for(int32_t Index = Num - 1; Index > 0; Index--)
145   Вызывает uLang::Swap(First[0], First[Index])
147   Вызывает HeapSiftDown(First, 0, Index, Projection, ReversePredicateWrapper)
```

<a id="sym-1574857"></a>

## uLang::Algo::HeapSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 160 · function

```
void uLang::Algo::HeapSort(RangeType & Range)
```

AST · строки 160–163

```
162 Вызывает AlgoImpl::HeapSortInternal(ULangGetData(Range), ULangGetNum(Range), SIdentityFunctor(), TLess<>())
```

<a id="sym-1574858"></a>

## uLang::Algo::HeapSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 172 · function

```
void uLang::Algo::HeapSort(RangeType & Range,PredicateType Predicate)
```

AST · строки 172–175

```
174 Вызывает AlgoImpl::HeapSortInternal(ULangGetData(Range), ULangGetNum(Range), SIdentityFunctor(), uLang::Move(Predicate))
```

<a id="sym-1574859"></a>

## uLang::Algo::HeapSortBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 184 · function

```
void uLang::Algo::HeapSortBy(RangeType & Range,ProjectionType Projection)
```

AST · строки 184–187

```
186 Вызывает AlgoImpl::HeapSortInternal(ULangGetData(Range), ULangGetNum(Range), uLang::Move(Projection), TLess<>())
```

<a id="sym-1574860"></a>

## uLang::Algo::HeapSortBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/HeapSort.h, строка 197 · function

```
void uLang::Algo::HeapSortBy(RangeType & Range,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 197–200

```
199 Вызывает AlgoImpl::HeapSortInternal(ULangGetData(Range), ULangGetNum(Range), uLang::Move(Projection), uLang::Move(Predicate))
```

<a id="sym-1574861"></a>

## uLang::AlgoImpl::IntroSortInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/IntroSort.h, строка 27 · function

```
void uLang::AlgoImpl::IntroSortInternal(T * First,size_t Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 27–127

```
29 Операция — struct SStack { T* Min; T* Max; uint32_t MaxDepth; }
36 Если ( Num < 2 )
38   Завершает вызов без значения
41 Объявляет — SStack RecursionStack[32]={{First, First+Num-1, (uint32_t)(CMath::Loge((float)Num) * 2.f)}}, Current, Inner;
42 Цикл — for( SStack* StackTop=RecursionStack; StackTop>=RecursionStack; --StackTop ) //-V625
44   Записывает в Current значение *StackTop
46   Операция — Loop: int32_t Count = int32_t(Current.Max - Current.Min + 1);
49   Если ( Current.MaxDepth == 0 )
52     Вызывает HeapSortInternal( Current.Min, Count, Projection, Predicate )
53     Переходит к следующей итерации — continue;
56   Если ( Count <= 8 )
59     Цикл с условием — while( Current.Max > Current.Min )
61       Объявляет — T *Max, *Item;
62       Цикл — for( Max=Current.Min, Item=Current.Min+1; Item<=Current.Max; Item++ )
64         Если ( Predicate( uLang::Invoke( Projection, *Max ), uLang::Invoke( Projection, *Item ) ) )
66           Записывает в Max значение Item
69       Вызывает uLang::Swap( *Max, *Current.Max-- )
72   Иначе
75     Вызывает uLang::Swap( Current.Min[Count/2], Current.Min[0] )
78     Записывает в Inner.Min значение Current.Min
79     Записывает в Inner.Max значение Current.Max+1
80     Цикл — for( ; ; )
82       Цикл с условием — while( ++Inner.Min<=Current.Max && !Predicate( uLang::Invoke( Projection, *Current.Min ), uLang::Invoke( Projection, *Inner.Min ) ) )
82         Операция — ;
83       Цикл с условием — while( --Inner.Max> Current.Min && !Predicate( uLang::Invoke( Projection, *Inner.Max ), uLang::Invoke( Projection, *Current.Min ) ) )
83         Операция — ;
84       Если ( Inner.Min>Inner.Max )
86         Выходит из ближайшего цикла или switch — break;
88       Вызывает uLang::Swap( *Inner.Min, *Inner.Max )
90     Вызывает uLang::Swap( *Current.Min, *Inner.Max )
92     Операция — --Current.MaxDepth
95     Если ( Inner.Max-1-Current.Min >= Current.Max-Inner.Min )
97       Если ( Current.Min+1 < Inner.Max )
99         Записывает в StackTop->Min значение Current.Min
100         Записывает в StackTop->Max значение Inner.Max - 1
101         Записывает в StackTop->MaxDepth значение Current.MaxDepth
102         Операция — StackTop++
104       Если ( Current.Max>Inner.Min )
106         Записывает в Current.Min значение Inner.Min
107         Переходит к метке — goto Loop;
110     Иначе
112       Если ( Current.Max>Inner.Min )
114         Записывает в StackTop->Min значение Inner .Min
115         Записывает в StackTop->Max значение Current.Max
116         Записывает в StackTop->MaxDepth значение Current.MaxDepth
117         Операция — StackTop++
119       Если ( Current.Min+1<Inner.Max )
121         Записывает в Current.Max значение Inner.Max - 1
122         Переходит к метке — goto Loop;
```

<a id="sym-1574862"></a>

## uLang::Algo::IntroSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/IntroSort.h, строка 138 · function

```
void uLang::Algo::IntroSort(RangeType && Range)
```

AST · строки 138–141

```
140 Вызывает AlgoImpl::IntroSortInternal(ULangGetData(Range), ULangGetNum(Range), SIdentityFunctor(), TLess<>())
```

<a id="sym-1574863"></a>

## uLang::Algo::IntroSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/IntroSort.h, строка 150 · function

```
void uLang::Algo::IntroSort(RangeType && Range,PredicateType Predicate)
```

AST · строки 150–153

```
152 Вызывает AlgoImpl::IntroSortInternal(ULangGetData(Range), ULangGetNum(Range), SIdentityFunctor(), uLang::Move(Predicate))
```

<a id="sym-1574864"></a>

## uLang::Algo::IntroSortBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/IntroSort.h, строка 162 · function

```
void uLang::Algo::IntroSortBy(RangeType && Range,ProjectionType Projection)
```

AST · строки 162–165

```
164 Вызывает AlgoImpl::IntroSortInternal(ULangGetData(Range), ULangGetNum(Range), uLang::Move(Projection), TLess<>())
```

<a id="sym-1574865"></a>

## uLang::Algo::IntroSortBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/IntroSort.h, строка 175 · function

```
void uLang::Algo::IntroSortBy(RangeType && Range,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 175–178

```
177 Вызывает AlgoImpl::IntroSortInternal(ULangGetData(Range), ULangGetNum(Range), uLang::Move(Projection), uLang::Move(Predicate))
```

<a id="sym-1574866"></a>

## uLang::AlgoImpl::RotateInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Rotate.h, строка 15 · function

```
size_t uLang::AlgoImpl::RotateInternal(T * First,size_t Num,size_t Count)
```

AST · строки 15–49

```
17 Если (Count == 0)
19   Возвращает Num
22 Если (Count >= Num)
24   Возвращает 0
27 Объявляет — T* Iter = First;
28 Объявляет — T* Mid = First + Count;
29 Объявляет — T* End = First + Num;
31 Объявляет — T* OldMid = Mid;
32 Цикл — for (;;)
34   Вызывает Swap(*Iter++, *Mid++)
35   Если (Mid == End)
37     Если (Iter == OldMid)
39       Возвращает Num - Count
42     Записывает в Mid значение OldMid
44   Иначе
44     Если (Iter == OldMid)
46       Записывает в OldMid значение Mid
```

<a id="sym-1574867"></a>

## uLang::Algo::Rotate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Rotate.h, строка 63 · function

```
size_t uLang::Algo::Rotate(RangeType && Range,size_t Count)
```

AST · строки 63–66

```
65 Возвращает AlgoImpl::RotateInternal(ULangGetData(Range), ULangGetNum(Range), Count)
```

<a id="sym-1574868"></a>

## uLang::Algo::Sort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Sort.h, строка 18 · function

```
void uLang::Algo::Sort(RangeType && Range)
```

AST · строки 18–21

```
20 Вызывает IntroSort(uLang::ForwardArg<RangeType>(Range))
```

<a id="sym-1574869"></a>

## uLang::Algo::Sort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Sort.h, строка 30 · function

```
void uLang::Algo::Sort(RangeType && Range,PredicateType Pred)
```

AST · строки 30–33

```
32 Вызывает IntroSort(uLang::ForwardArg<RangeType>(Range), uLang::Move(Pred))
```

<a id="sym-1574870"></a>

## uLang::Algo::SortBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Sort.h, строка 42 · function

```
void uLang::Algo::SortBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 42–45

```
44 Вызывает IntroSortBy(uLang::ForwardArg<RangeType>(Range), uLang::Move(Proj))
```

<a id="sym-1574871"></a>

## uLang::Algo::SortBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/Sort.h, строка 55 · function

```
void uLang::Algo::SortBy(RangeType && Range,ProjectionType Proj,PredicateType Pred)
```

AST · строки 55–58

```
57 Вызывает IntroSortBy(uLang::ForwardArg<RangeType>(Range), uLang::Move(Proj), uLang::Move(Pred))
```

<a id="sym-1574872"></a>

## uLang::AlgoImpl::Merge

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/StableSort.h, строка 16 · function

```
void uLang::AlgoImpl::Merge(T * First,size_t Mid,size_t Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 16–36

```
18 Объявляет — size_t AStart = 0;
19 Объявляет — size_t BStart = Mid;
21 Цикл с условием — while (AStart < BStart && BStart < Num)
23   Объявляет — size_t NewAOffset = AlgoImpl::UpperBoundInternal(First + AStart, BStart - AStart, Invoke(Projection, First[BStart]), Projection, Predicate);
24   Обновляет AStart операцией += с NewAOffset
26   Если (AStart >= BStart)
28     Завершает вызов без значения
31   Объявляет — size_t NewBOffset = AlgoImpl::LowerBoundInternal(First + BStart, Num - BStart, Invoke(Projection, First[AStart]), Projection, Predicate);
32   Вызывает AlgoImpl::RotateInternal(First + AStart, NewBOffset + BStart - AStart, BStart - AStart)
33   Обновляет BStart операцией += с NewBOffset
34   Обновляет AStart операцией += с NewBOffset + 1
```

<a id="sym-1574873"></a>

## uLang::AlgoImpl::StableSortInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/StableSort.h, строка 50 · function

```
void uLang::AlgoImpl::StableSortInternal(T * First,size_t Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 50–114

```
52 Объявляет — size_t SubgroupStart = 0;
54 Если (MinMergeSubgroupSize > 1)
56   Если (MinMergeSubgroupSize > 2)
59     Тело цикла — do
61       Объявляет — size_t GroupEnd = SubgroupStart + MinMergeSubgroupSize;
62       Если (Num < GroupEnd)
64         Записывает в GroupEnd значение Num
66       Тело цикла — do
68         Цикл — for (size_t It = SubgroupStart; It < GroupEnd - 1; ++It)
70           Если (Invoke(Predicate, Invoke(Projection, First[It + 1]), Invoke(Projection, First[It])))
72             Вызывает Swap(First[It], First[It + 1])
75         Операция — GroupEnd--
66       Условие продолжения — (GroupEnd - SubgroupStart > 1)
79       Обновляет SubgroupStart операцией += с MinMergeSubgroupSize
59     Условие продолжения — (SubgroupStart < Num)
83   Иначе
85     Цикл — for (size_t Subgroup = 0; Subgroup < Num; Subgroup += 2)
87       Если (Subgroup + 1 < Num && Invoke(Predicate, Invoke(Projection, First[Subgroup + 1]), Invoke(Projection, First[Subgroup])))
89         Вызывает Swap(First[Subgroup], First[Subgroup + 1])
95 Объявляет — size_t SubgroupSize = MinMergeSubgroupSize;
96 Цикл с условием — while (SubgroupSize < Num)
98   Записывает в SubgroupStart значение 0
99   Тело цикла — do
101     Объявляет — size_t MergeNum = SubgroupSize << 1;
102     Если (Num - SubgroupStart < MergeNum)
104       Записывает в MergeNum значение Num - SubgroupStart
107     Вызывает Merge(First + SubgroupStart, SubgroupSize, MergeNum, Projection, Predicate)
108     Обновляет SubgroupStart операцией += с SubgroupSize << 1
99   Условие продолжения — (SubgroupStart < Num)
112   Обновляет SubgroupSize операцией <<= с 1
```

<a id="sym-1574874"></a>

## uLang::Algo::StableSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/StableSort.h, строка 125 · function

```
void uLang::Algo::StableSort(RangeType && Range)
```

AST · строки 125–128

```
127 Вызывает AlgoImpl::StableSortInternal(ULangGetData(Range), ULangGetNum(Range), FIdentityFunctor(), TLess<>())
```

<a id="sym-1574875"></a>

## uLang::Algo::StableSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/StableSort.h, строка 137 · function

```
void uLang::Algo::StableSort(RangeType && Range,PredicateType Pred)
```

AST · строки 137–140

```
139 Вызывает AlgoImpl::StableSortInternal(ULangGetData(Range), ULangGetNum(Range), FIdentityFunctor(), Move(Pred))
```

<a id="sym-1574876"></a>

## uLang::Algo::StableSortBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/StableSort.h, строка 149 · function

```
void uLang::Algo::StableSortBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 149–152

```
151 Вызывает AlgoImpl::StableSortInternal(ULangGetData(Range), ULangGetNum(Range), MoveTemp(Proj), TLess<>())
```

<a id="sym-1574877"></a>

## uLang::Algo::StableSortBy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Algo/StableSort.h, строка 162 · function

```
void uLang::Algo::StableSortBy(RangeType && Range,ProjectionType Proj,PredicateType Pred)
```

AST · строки 162–165

```
164 Вызывает AlgoImpl::StableSortInternal(ULangGetData(Range), ULangGetNum(Range), MoveTemp(Proj), Move(Pred))
```

<a id="sym-1574878"></a>

## ULANG_CA_AssumeNoReturn

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Common.h, строка 248 · prototype

```
ULANG_CA_AssumeNoReturn()
```

Комментарий исходника

```
A fake function marked with noreturn that acts as a marker for CA_ASSUME to ensure the
static analyzer doesn't take an analysis path that is assumed not to be navigable.
```

<a id="sym-1574879"></a>

## uLang::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Common.h, строка 419 · prototype

```
bool uLang::operator ==(const SSystemParams & Lhs,const SSystemParams & Rhs)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574739)

<a id="sym-1574880"></a>

## uLang::GetSystemParams

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Common.h, строка 423 · function

```
SSystemParams & uLang::GetSystemParams()
```

Границы Ctags · строки 423–423

```
423 Возвращает GSystemParams
```

<a id="sym-1574881"></a>

## uLang::Initialize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Common.h, строка 438 · prototype

```
EResult uLang::Initialize(const SSystemParams & Params)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574740)

Комментарий исходника

```
Initialize the uLang Module

@param Params Parameters to initialize the uLang module
@return EResult indicating outcome of operation
```

<a id="sym-1574882"></a>

## uLang::IsInitialized

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Common.h, строка 443 · prototype

```
bool uLang::IsInitialized()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574741)

Комментарий исходника

```
Utility function for uLang modules to verify against.
```

<a id="sym-1574883"></a>

## uLang::DeInitialize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Common.h, строка 450 · prototype

```
EResult uLang::DeInitialize()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574742)

Комментарий исходника

```
Deinitialize the uLang Module

@return EResult indicating outcome of operation
```

<a id="sym-1574884"></a>

## uLang::SetGlobalVerbosity

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Common.h, строка 455 · prototype

```
void uLang::SetGlobalVerbosity(const uLang::ELogVerbosity GlobalVerbosity)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574743)

Комментарий исходника

```
Setter function for the global verbosity level in SSystemParams
```

<a id="sym-1574885"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 75 · function

```
uLang::TArrayG::TArrayG(RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 75–79

```
76 Инициализирует — : _ElementStorage(ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...) , _ArrayNum(0) , _ArrayMax(0)
79 Пустое тело функции.
```

<a id="sym-1574886"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 84 · function

```
uLang::TArrayG::TArrayG(const typename ElementAllocatorType::RawAllocatorType & RawAllocator)
```

AST · строки 84–88

```
85 Инициализирует — : _ElementStorage(RawAllocator) , _ArrayNum(0) , _ArrayMax(0)
88 Пустое тело функции.
```

<a id="sym-1574887"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 97 · function

```
uLang::TArrayG::TArrayG(const ElementType * Ptr,int32_t Count,RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 97–103

```
98 Инициализирует — : _ElementStorage(ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...)
100 Вызывает ULANG_ASSERTF(Ptr != nullptr || Count == 0, "Attempted to construct array from invalid source data.")
102 Вызывает CopyToEmpty(Ptr, Count, 0, 0)
```

<a id="sym-1574888"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 105 · prototype

```
uLang::TArrayG::TArrayG(bool,const ElementType &=ElementType (),RawAllocatorArgsType &&...)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1574889"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 107 · function

```
uLang::TArrayG::TArrayG(int32_t Count,const ElementType & Value=ElementType (),RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 107–116

```
108 Инициализирует — : _ElementStorage(ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...)
110 Записывает в _ArrayNum значение Count
111 Вызывает ResizeForCopy(Count, 0)
112 Цикл — for (ElementType* I = GetData(), * Last = I + Count; I != Last; ++I)
114   Операция — new (I) ElementType(Value)
```

<a id="sym-1574890"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 121 · function

```
uLang::TArrayG::TArrayG(std::initializer_list<InElementType> InitList,RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 121–128

```
122 Инициализирует — : _ElementStorage(ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...)
127 Вызывает CopyToEmpty(InitList.begin(), (int32_t)InitList.size(), 0, 0)
```

<a id="sym-1574891"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 132 · function

```
uLang::TArrayG::TArrayG(std::initializer_list<OtherElementType> InitList,RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 132–135

```
132 Инициализирует — : _ElementStorage(ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...)
134 Вызывает CopyToEmpty(InitList.begin(), (int32_t) InitList.size(), 0, 0)
```

<a id="sym-1574892"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 143 · function

```
uLang::TArrayG::TArrayG(const TArrayG<OtherElementType,OtherElementAllocatorType,OtherRawAllocatorArgsType...> & Other,RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 143–147

```
144 Инициализирует — : _ElementStorage(ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...)
146 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0, 0)
```

<a id="sym-1574893"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 154 · function

```
uLang::TArrayG::TArrayG(const TArrayG & Other)
```

AST · строки 154–158

```
155 Инициализирует — : _ElementStorage(Other._ElementStorage.GetRawAllocator())
157 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0, 0)
```

<a id="sym-1574894"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 167 · function

```
uLang::TArrayG::TArrayG(const TArrayG & Other,int32_t ExtraSlack)
```

AST · строки 167–171

```
168 Инициализирует — : _ElementStorage(Other._ElementStorage.GetRawAllocator())
170 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0, ExtraSlack)
```

<a id="sym-1574895"></a>

## uLang::TArrayG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 179 · function

```
TArrayG & uLang::TArrayG::operator =(const TArrayG & Other)
```

Границы Ctags · строки 179–188

```
181 Если (this != &Other)
183   Вызывает ULANG_ASSERTF(_ElementStorage.GetRawAllocator() == Other._ElementStorage.GetRawAllocator(), "Currently, can only assign between arrays using the same allocator.")
184   Вызывает DestructElements(GetData(), _ArrayNum)
185   Вызывает CopyToEmpty(Other.GetData(), Other.Num(), _ArrayMax, 0)
187 Возвращает *this
```

<a id="sym-1574896"></a>

## uLang::TArrayG::MoveOrCopy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 202 · function

```
requires (Private::TCanMoveTArrayPointersBetweenArrayTypes<FromArrayType,ToArrayType>::Value)void uLang::TArrayG::MoveOrCopy(ToArrayType & ToArray,FromArrayType & FromArray,int32_t PrevMax)
```

AST · строки 202–210

```
204 Вызывает ToArray._ElementStorage.MoveToEmpty(FromArray._ElementStorage)
206 Записывает в ToArray ._ArrayNum значение FromArray._ArrayNum
207 Записывает в ToArray ._ArrayMax значение FromArray._ArrayMax
208 Записывает в FromArray._ArrayNum значение 0
209 Записывает в FromArray._ArrayMax значение 0
```

<a id="sym-1574897"></a>

## uLang::TArrayG::MoveOrCopy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 224 · function

```
requires (!Private::TCanMoveTArrayPointersBetweenArrayTypes<FromArrayType,ToArrayType>::Value)void uLang::TArrayG::MoveOrCopy(ToArrayType & ToArray,FromArrayType & FromArray,int32_t PrevMax)
```

AST · строки 224–228

```
226 Вызывает ToArray._ElementStorage.SetRawAllocator(FromArray._ElementStorage.GetRawAllocator())
227 Вызывает ToArray.CopyToEmpty(FromArray.GetData(), FromArray.Num(), PrevMax, 0)
```

<a id="sym-1574898"></a>

## uLang::TArrayG::MoveOrCopyWithSlack

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 242 · function

```
requires (Private::TCanMoveTArrayPointersBetweenArrayTypes<FromArrayType,ToArrayType>::Value)void uLang::TArrayG::MoveOrCopyWithSlack(ToArrayType & ToArray,FromArrayType & FromArray,int32_t PrevMax,int32_t ExtraSlack)
```

AST · строки 242–247

```
244 Вызывает MoveOrCopy(ToArray, FromArray, PrevMax)
246 Вызывает ToArray.Reserve(ToArray._ArrayNum + ExtraSlack)
```

<a id="sym-1574899"></a>

## uLang::TArrayG::MoveOrCopyWithSlack

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 261 · function

```
requires (!Private::TCanMoveTArrayPointersBetweenArrayTypes<FromArrayType,ToArrayType>::Value)void uLang::TArrayG::MoveOrCopyWithSlack(ToArrayType & ToArray,FromArrayType & FromArray,int32_t PrevMax,int32_t ExtraSlack)
```

AST · строки 261–265

```
263 Вызывает ToArray._ElementStorage.SetRawAllocator(FromArray._ElementStorage.GetRawAllocator())
264 Вызывает ToArray.CopyToEmpty(FromArray.GetData(), FromArray.Num(), PrevMax, ExtraSlack)
```

<a id="sym-1574900"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 273 · function

```
uLang::TArrayG::TArrayG(TArrayG && Other)
```

Передаёт управление MoveOrCopy с аргументами *this, Other, 0. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает MoveOrCopy(*this, Other, 0)
```

<a id="sym-1574901"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 285 · function

```
uLang::TArrayG::TArrayG(TArrayG && Other,int32_t ExtraSlack)
```

Передаёт управление MoveOrCopyWithSlack с аргументами *this, Other, 0, ExtraSlack. Сам вызов записан как отдельная инструкция.

AST · строки 285–292

```
291 Вызывает MoveOrCopyWithSlack(*this, Other, 0, ExtraSlack)
```

<a id="sym-1574902"></a>

## uLang::TArrayG::TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 300 · function

```
uLang::TArrayG::TArrayG(TArrayG<ElementType,OtherElementAllocatorType,OtherRawAllocatorArgsType...> && Other)
```

Передаёт управление MoveOrCopy с аргументами *this, Other, 0. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает MoveOrCopy(*this, Other, 0)
```

<a id="sym-1574903"></a>

## uLang::TArrayG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 310 · function

```
TArrayG & uLang::TArrayG::operator =(TArrayG && Other)
```

Границы Ctags · строки 310–318

```
312 Если (this != &Other)
314   Вызывает DestructElements(GetData(), _ArrayNum)
315   Вызывает MoveOrCopy(*this, Other, _ArrayMax)
317 Возвращает *this
```

<a id="sym-1574904"></a>

## uLang::TArrayG::~TArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 321 · function

```
uLang::TArrayG::~TArrayG()
```

AST · строки 321–324

```
323 Вызывает DestructElements(GetData(), _ArrayNum)
```

<a id="sym-1574905"></a>

## uLang::TArrayG::GetData

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 331 · function

```
ElementType * uLang::TArrayG::GetData()
```

AST · строки 331–334

```
333 Возвращает (ElementType*)_ElementStorage.GetAllocation()
```

<a id="sym-1574906"></a>

## uLang::TArrayG::GetData

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 341 · function

```
const ElementType * uLang::TArrayG::GetData() const
```

AST · строки 341–344

```
343 Возвращает (const ElementType*)_ElementStorage.GetAllocation()
```

<a id="sym-1574907"></a>

## uLang::TArrayG::GetTypeSize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 351 · function

```
uint32_t uLang::TArrayG::GetTypeSize() const
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает sizeof(ElementType)
```

<a id="sym-1574908"></a>

## uLang::TArrayG::GetAllocatedSize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 363 · function

```
uint32_t uLang::TArrayG::GetAllocatedSize(void) const
```

AST · строки 363–366

```
365 Возвращает _ElementStorage.GetAllocatedSize(_ArrayMax, sizeof(ElementType))
```

<a id="sym-1574909"></a>

## uLang::TArrayG::GetSlack

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 373 · function

```
int32_t uLang::TArrayG::GetSlack() const
```

AST · строки 373–376

```
375 Возвращает _ArrayMax - _ArrayNum
```

<a id="sym-1574910"></a>

## uLang::TArrayG::CheckInvariants

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 382 · function

```
void uLang::TArrayG::CheckInvariants() const
```

AST · строки 382–385

```
384 Вызывает ULANG_ASSERTF((_ArrayNum >= 0) & (_ArrayMax >= _ArrayNum), "Bad array configuration detected.")
```

<a id="sym-1574911"></a>

## uLang::TArrayG::RangeCheck

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 392 · function

```
void uLang::TArrayG::RangeCheck(int32_t Index) const
```

AST · строки 392–401

```
394 Вызывает CheckInvariants()
397 Если (ElementAllocatorType::RequireRangeCheck)
399   Вызывает ULANG_ASSERTF((Index >= 0) & (Index < _ArrayNum), "Array index out of bounds: %i from an array of size %i", Index, _ArrayNum)
```

<a id="sym-1574912"></a>

## uLang::TArrayG::IsValidIndex

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 409 · function

```
bool uLang::TArrayG::IsValidIndex(int32_t Index) const
```

AST · строки 409–412

```
411 Возвращает Index >= 0 && Index < _ArrayNum
```

<a id="sym-1574913"></a>

## uLang::TArrayG::Num

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 420 · function

```
int32_t uLang::TArrayG::Num() const
```

AST · строки 420–423

```
422 Возвращает _ArrayNum
```

<a id="sym-1574914"></a>

## uLang::TArrayG::Max

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 431 · function

```
int32_t uLang::TArrayG::Max() const
```

AST · строки 431–434

```
433 Возвращает _ArrayMax
```

<a id="sym-1574915"></a>

## uLang::TArrayG::GetRawAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 437 · function

```
const typename ElementAllocatorType::RawAllocatorType & uLang::TArrayG::GetRawAllocator() const
```

Возвращает результат _ElementStorage.GetRawAllocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 437–440

```
439 Возвращает _ElementStorage.GetRawAllocator()
```

<a id="sym-1574916"></a>

## uLang::TArrayG::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 448 · function

```
bool uLang::TArrayG::IsEmpty() const
```

Результат определяет оператор == для левого операнда _ArrayNum и правого операнда 0.

AST · строки 448–451

```
450 Возвращает _ArrayNum == 0
```

<a id="sym-1574917"></a>

## uLang::TArrayG::IsFilled

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 459 · function

```
bool uLang::TArrayG::IsFilled() const
```

Результат определяет оператор != для левого операнда _ArrayNum и правого операнда 0.

AST · строки 459–462

```
461 Возвращает _ArrayNum != 0
```

<a id="sym-1574918"></a>

## uLang::TArrayG::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 469 · function

```
ElementType & uLang::TArrayG::operator [](int32_t Index)
```

Границы Ctags · строки 469–473

```
471 Вызывает RangeCheck(Index)
472 Возвращает GetData()[Index]
```

<a id="sym-1574919"></a>

## uLang::TArrayG::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 482 · function

```
const ElementType & uLang::TArrayG::operator [](int32_t Index) const
```

Границы Ctags · строки 482–486

```
484 Вызывает RangeCheck(Index)
485 Возвращает GetData()[Index]
```

<a id="sym-1574920"></a>

## uLang::TArrayG::Pop

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 494 · function

```
ElementType uLang::TArrayG::Pop(bool bAllowShrinking=true)
```

AST · строки 494–500

```
496 Вызывает RangeCheck(0)
497 Объявляет — ElementType Result = uLang::MoveIfPossible(GetData()[_ArrayNum - 1]);
498 Вызывает RemoveAt(_ArrayNum - 1, 1, bAllowShrinking)
499 Возвращает Result
```

<a id="sym-1574921"></a>

## uLang::TArrayG::Push

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 507 · function

```
void uLang::TArrayG::Push(ElementType && Item)
```

AST · строки 507–510

```
509 Вызывает Add(uLang::MoveIfPossible(Item))
```

<a id="sym-1574922"></a>

## uLang::TArrayG::Push

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 520 · function

```
void uLang::TArrayG::Push(const ElementType & Item)
```

Передаёт управление Add с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает Add(Item)
```

<a id="sym-1574923"></a>

## uLang::TArrayG::Top

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 531 · function

```
ElementType & uLang::TArrayG::Top()
```

Возвращает результат Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 531–534

```
533 Возвращает Last()
```

<a id="sym-1574924"></a>

## uLang::TArrayG::Top

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 544 · function

```
const ElementType & uLang::TArrayG::Top() const
```

Возвращает результат Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 544–547

```
546 Возвращает Last()
```

<a id="sym-1574925"></a>

## uLang::TArrayG::Last

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 555 · function

```
ElementType & uLang::TArrayG::Last(int32_t IndexFromTheEnd=0)
```

Границы Ctags · строки 555–559

```
557 Вызывает RangeCheck(_ArrayNum - IndexFromTheEnd - 1)
558 Возвращает GetData()[_ArrayNum - IndexFromTheEnd - 1]
```

<a id="sym-1574926"></a>

## uLang::TArrayG::Last

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 569 · function

```
const ElementType & uLang::TArrayG::Last(int32_t IndexFromTheEnd=0) const
```

Границы Ctags · строки 569–573

```
571 Вызывает RangeCheck(_ArrayNum - IndexFromTheEnd - 1)
572 Возвращает GetData()[_ArrayNum - IndexFromTheEnd - 1]
```

<a id="sym-1574927"></a>

## uLang::TArrayG::Shrink

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 580 · function

```
void uLang::TArrayG::Shrink()
```

AST · строки 580–587

```
582 Вызывает CheckInvariants()
583 Если (_ArrayMax != _ArrayNum)
585   Вызывает ResizeTo(_ArrayNum)
```

<a id="sym-1574928"></a>

## uLang::TArrayG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 597 · function

```
bool uLang::TArrayG::Find(const ElementType & Item,int32_t & Index) const
```

AST · строки 597–601

```
599 Записывает в Index значение this->Find(Item)
600 Возвращает Index != IndexNone
```

<a id="sym-1574929"></a>

## uLang::TArrayG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 610 · function

```
int32_t uLang::TArrayG::Find(const ElementType & Item) const
```

AST с фрагментами · строки 610–621

```
612 Объявляет — const ElementType* ULANG_RESTRICT Start = GetData();
613 Цикл — for (const ElementType* ULANG_RESTRICT Data = Start, *ULANG_RESTRICT DataEnd = Data + _ArrayNum; Data != DataEnd; ++Data)
615   Если (*Data == Item)
617     Возвращает static_cast<int32_t>(Data - Start)
620 Возвращает IndexNone
```

<a id="sym-1574930"></a>

## uLang::TArrayG::FindLast

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 631 · function

```
bool uLang::TArrayG::FindLast(const ElementType & Item,int32_t & Index) const
```

AST · строки 631–635

```
633 Записывает в Index значение this->FindLast(Item)
634 Возвращает Index != IndexNone
```

<a id="sym-1574931"></a>

## uLang::TArrayG::FindLast

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 643 · function

```
int32_t uLang::TArrayG::FindLast(const ElementType & Item) const
```

AST с фрагментами · строки 643–654

```
645 Цикл — for (const ElementType* ULANG_RESTRICT Start = GetData(), *ULANG_RESTRICT Data = Start + _ArrayNum; Data != Start; )
647   Операция — --Data
648   Если (*Data == Item)
650     Возвращает static_cast<int32_t>(Data - Start)
653 Возвращает IndexNone
```

<a id="sym-1574932"></a>

## uLang::TArrayG::FindLastByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 664 · function

```
int32_t uLang::TArrayG::FindLastByPredicate(Predicate Pred,int32_t Count) const
```

AST с фрагментами · строки 664–676

```
666 Вызывает ULANG_ASSERTF(Count >= 0 && Count <= this->Num(), "Bad range specified.")
667 Цикл — for (const ElementType* ULANG_RESTRICT Start = GetData(), *ULANG_RESTRICT Data = Start + Count; Data != Start; )
669   Операция — --Data
670   Если (Pred(*Data))
672     Возвращает static_cast<int32_t>(Data - Start)
675 Возвращает IndexNone
```

<a id="sym-1574933"></a>

## uLang::TArrayG::FindLastByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 685 · function

```
int32_t uLang::TArrayG::FindLastByPredicate(Predicate Pred) const
```

Возвращает результат FindLastByPredicate с аргументами Pred, _ArrayNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает FindLastByPredicate(Pred, _ArrayNum)
```

<a id="sym-1574934"></a>

## uLang::TArrayG::IndexOfByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 698 · function

```
int32_t uLang::TArrayG::IndexOfByKey(const KeyType & Key) const
```

AST с фрагментами · строки 698–709

```
700 Объявляет — const ElementType* ULANG_RESTRICT Start = GetData();
701 Цикл — for (const ElementType* ULANG_RESTRICT Data = Start, *ULANG_RESTRICT DataEnd = Start + _ArrayNum; Data != DataEnd; ++Data)
703   Если (*Data == Key)
705     Возвращает static_cast<int32_t>(Data - Start)
708 Возвращает IndexNone
```

<a id="sym-1574935"></a>

## uLang::TArrayG::IndexOfByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 718 · function

```
int32_t uLang::TArrayG::IndexOfByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 718–729

```
720 Объявляет — const ElementType* ULANG_RESTRICT Start = GetData();
721 Цикл — for (const ElementType* ULANG_RESTRICT Data = Start, *ULANG_RESTRICT DataEnd = Start + _ArrayNum; Data != DataEnd; ++Data)
723   Если (Pred(*Data))
725     Возвращает static_cast<int32_t>(Data - Start)
728 Возвращает IndexNone
```

<a id="sym-1574936"></a>

## uLang::TArrayG::FindByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 740 · function

```
const ElementType * uLang::TArrayG::FindByKey(const KeyType & Key) const
```

AST · строки 740–743

```
742 Возвращает const_cast<TArrayG*>(this)->FindByKey(Key)
```

<a id="sym-1574937"></a>

## uLang::TArrayG::FindByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 754 · function

```
ElementType * uLang::TArrayG::FindByKey(const KeyType & Key)
```

AST с фрагментами · строки 754–765

```
756 Цикл — for (ElementType* ULANG_RESTRICT Data = GetData(), *ULANG_RESTRICT DataEnd = Data + _ArrayNum; Data != DataEnd; ++Data)
758   Если (*Data == Key)
760     Возвращает Data
764 Возвращает nullptr
```

<a id="sym-1574938"></a>

## uLang::TArrayG::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 775 · function

```
const ElementType * uLang::TArrayG::FindByPredicate(Predicate Pred) const
```

AST · строки 775–778

```
777 Возвращает const_cast<TArrayG*>(this)->FindByPredicate(Pred)
```

<a id="sym-1574939"></a>

## uLang::TArrayG::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 787 · function

```
ElementType * uLang::TArrayG::FindByPredicate(Predicate Pred)
```

AST с фрагментами · строки 787–798

```
789 Цикл — for (ElementType* ULANG_RESTRICT Data = GetData(), *ULANG_RESTRICT DataEnd = Data + _ArrayNum; Data != DataEnd; ++Data)
791   Если (Pred(*Data))
793     Возвращает Data
797 Возвращает nullptr
```

<a id="sym-1574940"></a>

## uLang::TArrayG::FilterByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 809 · function

```
TArrayG uLang::TArrayG::FilterByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 809–820

```
811 Объявляет — TArrayG FilterResults;
812 Цикл — for (const ElementType* ULANG_RESTRICT Data = GetData(), *ULANG_RESTRICT DataEnd = Data + _ArrayNum; Data != DataEnd; ++Data)
814   Если (Pred(*Data))
816     Вызывает FilterResults.Add(*Data)
819 Возвращает FilterResults
```

<a id="sym-1574941"></a>

## uLang::TArrayG::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 829 · function

```
bool uLang::TArrayG::Contains(const ComparisonType & Item) const
```

AST с фрагментами · строки 829–839

```
831 Цикл — for (const ElementType* ULANG_RESTRICT Data = GetData(), *ULANG_RESTRICT DataEnd = Data + _ArrayNum; Data != DataEnd; ++Data)
833   Если (*Data == Item)
835     Возвращает true
838 Возвращает false
```

<a id="sym-1574942"></a>

## uLang::TArrayG::ContainsByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 849 · function

```
bool uLang::TArrayG::ContainsByPredicate(Predicate Pred) const
```

AST · строки 849–852

```
851 Возвращает FindByPredicate(Pred) != nullptr
```

<a id="sym-1574943"></a>

## uLang::TArrayG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 860 · function

```
bool uLang::TArrayG::operator ==(const TArrayG & OtherArray) const
```

AST · строки 860–865

```
862 Объявляет — int32_t Count = Num();
864 Возвращает Count == OtherArray.Num() && CompareElements(GetData(), OtherArray.GetData(), Count)
```

<a id="sym-1574944"></a>

## uLang::TArrayG::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 873 · function

```
bool uLang::TArrayG::operator !=(const TArrayG & OtherArray) const
```

AST · строки 873–876

```
875 Возвращает !(*this == OtherArray)
```

<a id="sym-1574945"></a>

## uLang::TArrayG::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 884 · function

```
bool uLang::TArrayG::operator <(const TArrayG & OtherArray) const
```

AST · строки 884–917

```
887 Объявляет — const int32_t MyNum = (*this).Num();
888 Объявляет — const int32_t OtherNum = OtherArray.Num();
890 Если (MyNum < OtherNum)
892   Возвращает true
894 Иначе
894   Если (OtherNum < MyNum)
896     Возвращает false
898   Иначе
900     Цикл — for (int32_t Index = 0; Index < MyNum; Index++)
902       Объявляет — const InElementType& MyElement = (*this)[Index];
903       Объявляет — const InElementType& OtherElement = OtherArray[Index];
905       Если (MyElement < OtherElement)
907         Возвращает true
909       Иначе
909         Если (OtherElement < MyElement)
911           Возвращает false
916 Возвращает false
```

<a id="sym-1574946"></a>

## uLang::TArrayG::AddUninitialized

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 929 · function

```
int32_t uLang::TArrayG::AddUninitialized(int32_t Count=1)
```

AST · строки 929–940

```
931 Вызывает CheckInvariants()
932 Вызывает ULANG_ASSERTF(Count >= 0, "Number of elements to add to array must not be negative.")
934 Объявляет — const int32_t OldNum = _ArrayNum;
935 Если ((_ArrayNum += Count) > _ArrayMax)
937   Вызывает ResizeGrow(OldNum)
939 Возвращает OldNum
```

<a id="sym-1574947"></a>

## uLang::TArrayG::InsertUninitialized

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 954 · function

```
void uLang::TArrayG::InsertUninitialized(int32_t Index,int32_t Count=1)
```

AST · строки 954–966

```
956 Вызывает CheckInvariants()
957 Вызывает ULANG_ASSERTF((Count >= 0) & (Index >= 0) & (Index <= _ArrayNum), "Cannot insert elements into array due to invalid parameters.")
959 Объявляет — const int32_t OldNum = _ArrayNum;
960 Если ((_ArrayNum += Count) > _ArrayMax)
962   Вызывает ResizeGrow(OldNum)
964 Объявляет — ElementType* Data = GetData() + Index;
965 Вызывает RelocateConstructElements<ElementType>(Data + Count, Data, OldNum - Index)
```

<a id="sym-1574948"></a>

## uLang::TArrayG::InsertZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 980 · function

```
void uLang::TArrayG::InsertZeroed(int32_t Index,int32_t Count=1)
```

AST · строки 980–987

```
982 Вызывает InsertUninitialized(Index, Count)
983 Если (Count)
985   Вызывает memset(GetData() + Index, 0, Count * sizeof(ElementType))
```

<a id="sym-1574949"></a>

## uLang::TArrayG::InsertZeroed_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1000 · function

```
ElementType & uLang::TArrayG::InsertZeroed_GetRef(int32_t Index)
```

Границы Ctags · строки 1000–1006

```
1002 Вызывает InsertUninitialized(Index, 1)
1003 Объявляет — ElementType* Ptr = GetData() + Index;
1004 Вызывает memset(Ptr, 0, sizeof(ElementType))
1005 Возвращает *Ptr
```

<a id="sym-1574950"></a>

## uLang::TArrayG::InsertDefaulted

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1016 · function

```
void uLang::TArrayG::InsertDefaulted(int32_t Index,int32_t Count=1)
```

AST · строки 1016–1020

```
1018 Вызывает InsertUninitialized(Index, Count)
1019 Вызывает DefaultConstructElements<ElementType>(GetData() + Index, Count)
```

<a id="sym-1574951"></a>

## uLang::TArrayG::InsertDefaulted_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1030 · function

```
ElementType & uLang::TArrayG::InsertDefaulted_GetRef(int32_t Index)
```

Границы Ctags · строки 1030–1036

```
1032 Вызывает InsertUninitialized(Index, 1)
1033 Объявляет — ElementType* Ptr = GetData() + Index;
1034 Вызывает DefaultConstructElements<ElementType>(Ptr, 1)
1035 Возвращает *Ptr
```

<a id="sym-1574952"></a>

## uLang::TArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1045 · function

```
int32_t uLang::TArrayG::Insert(std::initializer_list<ElementType> InitList,const int32_t InIndex)
```

AST · строки 1045–1053

```
1047 Объявляет — int32_t NumNewElements = (int32_t)InitList.size();
1049 Вызывает InsertUninitialized(InIndex, NumNewElements)
1050 Вызывает ConstructElements<ElementType>(GetData() + InIndex, InitList.begin(), NumNewElements)
1052 Возвращает InIndex
```

<a id="sym-1574953"></a>

## uLang::TArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1063 · function

```
int32_t uLang::TArrayG::Insert(const TArrayG<ElementType,OtherElementAllocatorType,OtherRawAllocatorArgsType...> & Items,const int32_t InIndex)
```

AST · строки 1063–1073

```
1065 Вызывает ULANG_ASSERTF((const void*)this != (const void*)&Items, "Attempted to insert array into itself.")
1067 Объявляет — int32_t NumNewElements = Items.Num();
1069 Вызывает InsertUninitialized(InIndex, NumNewElements)
1070 Вызывает ConstructElements<ElementType>(GetData() + InIndex, Items.GetData(), NumNewElements)
1072 Возвращает InIndex
```

<a id="sym-1574954"></a>

## uLang::TArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1083 · function

```
int32_t uLang::TArrayG::Insert(TArrayG<ElementType,OtherElementAllocatorType,OtherRawAllocatorArgsType...> && Items,const int32_t InIndex)
```

AST · строки 1083–1094

```
1085 Вызывает ULANG_ASSERTF((const void*)this != (const void*)&Items, "Attempted to insert array into itself.")
1087 Объявляет — int32_t NumNewElements = Items.Num();
1089 Вызывает InsertUninitialized(InIndex, NumNewElements)
1090 Вызывает RelocateConstructElements<ElementType>(GetData() + InIndex, Items.GetData(), NumNewElements)
1091 Записывает в Items._ArrayNum значение 0
1093 Возвращает InIndex
```

<a id="sym-1574955"></a>

## uLang::TArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1105 · function

```
int32_t uLang::TArrayG::Insert(const ElementType * Ptr,int32_t Count,int32_t Index)
```

AST · строки 1105–1113

```
1107 Вызывает ULANG_ASSERTF(Ptr != nullptr, "Elements to insert must not be null.")
1109 Вызывает InsertUninitialized(Index, Count)
1110 Вызывает ConstructElements<ElementType>(GetData() + Index, Ptr, Count)
1112 Возвращает Index
```

<a id="sym-1574956"></a>

## uLang::TArrayG::CheckAddress

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1123 · function

```
void uLang::TArrayG::CheckAddress(void const * Addr) const
```

AST · строки 1123–1126

```
1125 Вызывает ULANG_ASSERTF(Addr < GetData() || Addr >= (GetData() + _ArrayMax), "Attempting to use a container element (%p) which already comes from the container being modified (%p, ArrayMax: %d, ArrayNum: %d, SizeofElement: %d)!", Addr, GetData(), _ArrayMax, _ArrayNum, sizeof(ElementType))
```

<a id="sym-1574957"></a>

## uLang::TArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1137 · function

```
int32_t uLang::TArrayG::Insert(ElementType && Item,int32_t Index)
```

AST · строки 1137–1146

```
1139 Вызывает CheckAddress(&Item)
1143 Вызывает InsertUninitialized(Index, 1)
1144 Операция — new(GetData() + Index) ElementType(uLang::MoveIfPossible(Item))
1145 Возвращает Index
```

<a id="sym-1574958"></a>

## uLang::TArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1156 · function

```
int32_t uLang::TArrayG::Insert(const ElementType & Item,int32_t Index)
```

AST · строки 1156–1165

```
1158 Вызывает CheckAddress(&Item)
1162 Вызывает InsertUninitialized(Index, 1)
1163 Операция — new(GetData() + Index) ElementType(Item)
1164 Возвращает Index
```

<a id="sym-1574959"></a>

## uLang::TArrayG::Insert_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1176 · function

```
ElementType & uLang::TArrayG::Insert_GetRef(ElementType && Item,int32_t Index)
```

Границы Ctags · строки 1176–1186

```
1178 Вызывает CheckAddress(&Item)
1182 Вызывает InsertUninitialized(Index, 1)
1183 Объявляет — ElementType* Ptr = GetData() + Index;
1184 Операция — new(Ptr) ElementType(uLang::MoveIfPossible(Item))
1185 Возвращает *Ptr
```

<a id="sym-1574960"></a>

## uLang::TArrayG::Insert_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1196 · function

```
ElementType & uLang::TArrayG::Insert_GetRef(const ElementType & Item,int32_t Index)
```

Границы Ctags · строки 1196–1206

```
1198 Вызывает CheckAddress(&Item)
1202 Вызывает InsertUninitialized(Index, 1)
1203 Объявляет — ElementType* Ptr = GetData() + Index;
1204 Операция — new(Ptr) ElementType(Item)
1205 Возвращает *Ptr
```

<a id="sym-1574961"></a>

## uLang::TArrayG::RemoveAtImpl

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1209 · function

```
void uLang::TArrayG::RemoveAtImpl(int32_t Index,int32_t Count,bool bAllowShrinking)
```

AST · строки 1209–1236

```
1211 Если (Count)
1213   Вызывает CheckInvariants()
1214   Вызывает ULANG_ASSERTF((Count >= 0) & (Index >= 0) & (Index + Count <= _ArrayNum), "Cannot remove elements from array due to invalid parameters.")
1216   Вызывает DestructElements(GetData() + Index, Count)
1219   Объявляет — int32_t NumToMove = _ArrayNum - Index - Count;
1220   Если (NumToMove)
1222     Вызывает memmove ( (uint8_t*)_ElementStorage.GetAllocation() + (Index)* sizeof(ElementType), (uint8_t*)_ElementStorage.GetAllocation() + (Index + Count) * sizeof(ElementType), NumToMove * sizeof(ElementType) )
1229   Обновляет _ArrayNum операцией -= с Count
1231   Если (bAllowShrinking)
1233     Вызывает ResizeShrink()
```

<a id="sym-1574962"></a>

## uLang::TArrayG::RemoveAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1247 · function

```
void uLang::TArrayG::RemoveAt(int32_t Index)
```

Передаёт управление RemoveAtImpl с аргументами Index, 1, true. Сам вызов записан как отдельная инструкция.

AST · строки 1247–1250

```
1249 Вызывает RemoveAtImpl(Index, 1, true)
```

<a id="sym-1574963"></a>

## uLang::TArrayG::RemoveAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1261 · function

```
void uLang::TArrayG::RemoveAt(int32_t Index,CountType Count,bool bAllowShrinking=true)
```

AST · строки 1261–1265

```
1263 Операция — static_assert(!std::is_same_v<CountType, bool>, "TArrayG::RemoveAt: unexpected bool passed as the Count argument");
1264 Вызывает RemoveAtImpl(Index, Count, bAllowShrinking)
```

<a id="sym-1574964"></a>

## uLang::TArrayG::RemoveAtSwapImpl

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1268 · function

```
void uLang::TArrayG::RemoveAtSwapImpl(int32_t Index,int32_t Count=1,bool bAllowShrinking=true)
```

AST · строки 1268–1296

```
1270 Если (Count)
1272   Вызывает CheckInvariants()
1273   Вызывает ULANG_ASSERTF((Count >= 0) & (Index >= 0) & (Index + Count <= _ArrayNum), "Cannot remove elements from array due to invalid parameters.")
1275   Вызывает DestructElements(GetData() + Index, Count)
1278   Объявляет — const int32_t NumElementsInHole = Count;
1279   Объявляет — const int32_t NumElementsAfterHole = _ArrayNum - (Index + Count);
1280   Объявляет — const int32_t NumElementsToMoveIntoHole = CMath::Min(NumElementsInHole, NumElementsAfterHole);
1281   Если (NumElementsToMoveIntoHole)
1283     Вызывает memcpy( (uint8_t*)_ElementStorage.GetAllocation() + (Index)* sizeof(ElementType), (uint8_t*)_ElementStorage.GetAllocation() + (_ArrayNum - NumElementsToMoveIntoHole) * sizeof(ElementType), NumElementsToMoveIntoHole * sizeof(ElementType) )
1289   Обновляет _ArrayNum операцией -= с Count
1291   Если (bAllowShrinking)
1293     Вызывает ResizeShrink()
```

<a id="sym-1574965"></a>

## uLang::TArrayG::RemoveAtSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1311 · function

```
void uLang::TArrayG::RemoveAtSwap(int32_t Index)
```

Передаёт управление RemoveAtSwapImpl с аргументами Index, 1, true. Сам вызов записан как отдельная инструкция.

AST · строки 1311–1314

```
1313 Вызывает RemoveAtSwapImpl(Index, 1, true)
```

<a id="sym-1574966"></a>

## uLang::TArrayG::RemoveAtSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1329 · function

```
void uLang::TArrayG::RemoveAtSwap(int32_t Index,CountType Count,bool bAllowShrinking=true)
```

AST · строки 1329–1333

```
1331 Операция — static_assert(!std::is_same_v<CountType, bool>, "TArrayG::RemoveAtSwap: unexpected bool passed as the Count argument");
1332 Вызывает RemoveAtSwapImpl(Index, Count, bAllowShrinking)
```

<a id="sym-1574967"></a>

## uLang::TArrayG::Replace

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1343 · function

```
int32_t uLang::TArrayG::Replace(const ElementType & OldItem,const ElementType & NewItem)
```

AST · строки 1343–1354

```
1345 Объявляет — int32_t Index = Find(OldItem);
1347 Если (Index != IndexNone)
1349   Вызывает CheckAddress(&NewItem)
1350   Записывает в GetData()[Index] значение NewItem
1353 Возвращает Index
```

<a id="sym-1574968"></a>

## uLang::TArrayG::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1362 · function

```
void uLang::TArrayG::Reset(int32_t NewSize=0)
```

AST · строки 1362–1374

```
1365 Если (NewSize <= _ArrayMax)
1367   Вызывает DestructElements(GetData(), _ArrayNum)
1368   Записывает в _ArrayNum значение 0
1370 Иначе
1372   Вызывает Empty(NewSize)
```

<a id="sym-1574969"></a>

## uLang::TArrayG::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1381 · function

```
void uLang::TArrayG::Empty(int32_t Slack=0)
```

AST · строки 1381–1392

```
1383 Вызывает DestructElements(GetData(), _ArrayNum)
1385 Вызывает ULANG_ASSERTF(Slack >= 0, "Array slack must be positive.")
1386 Записывает в _ArrayNum значение 0
1388 Если (_ArrayMax != Slack)
1390   Вызывает ResizeTo(Slack)
```

<a id="sym-1574970"></a>

## uLang::TArrayG::SetNum

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1400 · function

```
void uLang::TArrayG::SetNum(int32_t NewNum,bool bAllowShrinking=true)
```

AST · строки 1400–1412

```
1402 Если (NewNum > Num())
1404   Объявляет — const int32_t Diff = NewNum - _ArrayNum;
1405   Объявляет — const int32_t Index = AddUninitialized(Diff);
1406   Вызывает DefaultConstructElements<ElementType>((uint8_t*)_ElementStorage.GetAllocation() + Index * sizeof(ElementType), Diff)
1408 Иначе
1408   Если (NewNum < Num())
1410     Вызывает RemoveAt(NewNum, Num() - NewNum, bAllowShrinking)
```

<a id="sym-1574971"></a>

## uLang::TArrayG::SetNumZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1419 · function

```
void uLang::TArrayG::SetNumZeroed(int32_t NewNum,bool bAllowShrinking=true)
```

AST · строки 1419–1429

```
1421 Если (NewNum > Num())
1423   Вызывает AddZeroed(NewNum - Num())
1425 Иначе
1425   Если (NewNum < Num())
1427     Вызывает RemoveAt(NewNum, Num() - NewNum, bAllowShrinking)
```

<a id="sym-1574972"></a>

## uLang::TArrayG::SetNumUninitialized

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1436 · function

```
void uLang::TArrayG::SetNumUninitialized(int32_t NewNum,bool bAllowShrinking=true)
```

AST · строки 1436–1446

```
1438 Если (NewNum > Num())
1440   Вызывает AddUninitialized(NewNum - Num())
1442 Иначе
1442   Если (NewNum < Num())
1444     Вызывает RemoveAt(NewNum, Num() - NewNum, bAllowShrinking)
```

<a id="sym-1574973"></a>

## uLang::TArrayG::SetNumUnsafeInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1452 · function

```
void uLang::TArrayG::SetNumUnsafeInternal(int32_t NewNum)
```

AST · строки 1452–1456

```
1454 Вызывает ULANG_ASSERTF(NewNum <= Num() && NewNum >= 0, "Incorrect new array size.")
1455 Записывает в _ArrayNum значение NewNum
```

<a id="sym-1574974"></a>

## uLang::TArrayG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1467 · function

```
void uLang::TArrayG::Append(const TArrayG<ElementType,OtherElementAllocatorType,OtherRawAllocatorArgsType...> & Source)
```

AST · строки 1467–1484

```
1469 Вызывает ULANG_ASSERTF((void*)this != (void*)&Source, "Attempted to append array to itself.")
1471 Объявляет — int32_t SourceCount = Source.Num();
1474 Если (!SourceCount)
1476   Завершает вызов без значения
1480 Вызывает Reserve(_ArrayNum + SourceCount)
1481 Вызывает ConstructElements<ElementType>(GetData() + _ArrayNum, Source.GetData(), SourceCount)
1483 Обновляет _ArrayNum операцией += с SourceCount
```

<a id="sym-1574975"></a>

## uLang::TArrayG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1493 · function

```
void uLang::TArrayG::Append(TArrayG<ElementType,OtherElementAllocatorType,OtherRawAllocatorArgsType...> && Source)
```

AST · строки 1493–1511

```
1495 Вызывает ULANG_ASSERTF((void*)this != (void*)&Source, "Attempted to append array to itself.")
1497 Объявляет — int32_t SourceCount = Source.Num();
1500 Если (!SourceCount)
1502   Завершает вызов без значения
1506 Вызывает Reserve(_ArrayNum + SourceCount)
1507 Вызывает RelocateConstructElements<ElementType>(GetData() + _ArrayNum, Source.GetData(), SourceCount)
1508 Записывает в Source._ArrayNum значение 0
1510 Обновляет _ArrayNum операцией += с SourceCount
```

<a id="sym-1574976"></a>

## uLang::TArrayG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1520 · function

```
void uLang::TArrayG::Append(const ElementType * Ptr,int32_t Count)
```

AST · строки 1520–1526

```
1522 Вызывает ULANG_ASSERTF(Ptr != nullptr || Count == 0, "Attempted to append invalid array.")
1524 Объявляет — int32_t Pos = AddUninitialized(Count);
1525 Вызывает ConstructElements<ElementType>(GetData() + Pos, Ptr, Count)
```

<a id="sym-1574977"></a>

## uLang::TArrayG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1534 · function

```
void uLang::TArrayG::Append(std::initializer_list<ElementType> InitList)
```

AST · строки 1534–1540

```
1536 Объявляет — int32_t Count = (int32_t)InitList.size();
1538 Объявляет — int32_t Pos = AddUninitialized(Count);
1539 Вызывает ConstructElements<ElementType>(GetData() + Pos, InitList.begin(), Count)
```

<a id="sym-1574978"></a>

## uLang::TArrayG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1550 · function

```
TArrayG & uLang::TArrayG::operator +=(TArrayG && Other)
```

Границы Ctags · строки 1550–1554

```
1552 Вызывает Append(Move(Other))
1553 Возвращает *this
```

<a id="sym-1574979"></a>

## uLang::TArrayG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1562 · function

```
TArrayG & uLang::TArrayG::operator +=(const TArrayG & Other)
```

Границы Ctags · строки 1562–1566

```
1564 Вызывает Append(Other)
1565 Возвращает *this
```

<a id="sym-1574980"></a>

## uLang::TArrayG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1573 · function

```
TArrayG & uLang::TArrayG::operator +=(std::initializer_list<ElementType> InitList)
```

Границы Ctags · строки 1573–1577

```
1575 Вызывает Append(InitList)
1576 Возвращает *this
```

<a id="sym-1574981"></a>

## uLang::TArrayG::Emplace

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1586 · function

```
int32_t uLang::TArrayG::Emplace(ArgsType &&...Args)
```

AST · строки 1586–1591

```
1588 Объявляет — const int32_t Index = AddUninitialized(1);
1589 Операция — new(GetData() + Index) ElementType(ForwardArg<ArgsType>(Args)...)
1590 Возвращает Index
```

<a id="sym-1574982"></a>

## uLang::TArrayG::Emplace_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1600 · function

```
ElementType & uLang::TArrayG::Emplace_GetRef(ArgsType &&...Args)
```

Границы Ctags · строки 1600–1606

```
1602 Объявляет — const int32_t Index = AddUninitialized(1);
1603 Объявляет — ElementType* Ptr = GetData() + Index;
1604 Операция — new(Ptr) ElementType(ForwardArg<ArgsType>(Args)...)
1605 Возвращает *Ptr
```

<a id="sym-1574983"></a>

## uLang::TArrayG::EmplaceAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1615 · function

```
void uLang::TArrayG::EmplaceAt(int32_t Index,ArgsType &&...Args)
```

AST · строки 1615–1619

```
1617 Вызывает InsertUninitialized(Index, 1)
1618 Операция — new(GetData() + Index) ElementType(ForwardArg<ArgsType>(Args)...)
```

<a id="sym-1574984"></a>

## uLang::TArrayG::EmplaceAt_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1629 · function

```
ElementType & uLang::TArrayG::EmplaceAt_GetRef(int32_t Index,ArgsType &&...Args)
```

Границы Ctags · строки 1629–1635

```
1631 Вызывает InsertUninitialized(Index, 1)
1632 Объявляет — ElementType* Ptr = GetData() + Index;
1633 Операция — new(Ptr) ElementType(ForwardArg<ArgsType>(Args)...)
1634 Возвращает *Ptr
```

<a id="sym-1574985"></a>

## uLang::TArrayG::Add

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1646 · function

```
int32_t uLang::TArrayG::Add(ElementType && Item)
```

AST · строки 1646–1650

```
1648 Вызывает CheckAddress(&Item)
1649 Возвращает Emplace(uLang::MoveIfPossible(Item))
```

<a id="sym-1574986"></a>

## uLang::TArrayG::Add

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1659 · function

```
int32_t uLang::TArrayG::Add(const ElementType & Item)
```

AST · строки 1659–1663

```
1661 Вызывает CheckAddress(&Item)
1662 Возвращает Emplace(Item)
```

<a id="sym-1574987"></a>

## uLang::TArrayG::Add_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1674 · function

```
ElementType & uLang::TArrayG::Add_GetRef(ElementType && Item)
```

Границы Ctags · строки 1674–1678

```
1676 Вызывает CheckAddress(&Item)
1677 Возвращает Emplace_GetRef(uLang::MoveIfPossible(Item))
```

<a id="sym-1574988"></a>

## uLang::TArrayG::Add_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1687 · function

```
ElementType & uLang::TArrayG::Add_GetRef(const ElementType & Item)
```

Границы Ctags · строки 1687–1691

```
1689 Вызывает CheckAddress(&Item)
1690 Возвращает Emplace_GetRef(Item)
```

<a id="sym-1574989"></a>

## uLang::TArrayG::AddZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1705 · function

```
int32_t uLang::TArrayG::AddZeroed(int32_t Count=1)
```

AST · строки 1705–1713

```
1707 Объявляет — const int32_t Index = AddUninitialized(Count);
1708 Если (Count)
1710   Вызывает memset((uint8_t*)_ElementStorage.GetAllocation() + Index*sizeof(ElementType), 0, Count*sizeof(ElementType))
1712 Возвращает Index
```

<a id="sym-1574990"></a>

## uLang::TArrayG::AddZeroed_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1726 · function

```
ElementType & uLang::TArrayG::AddZeroed_GetRef()
```

Границы Ctags · строки 1726–1732

```
1728 Объявляет — const int32_t Index = AddUninitialized(1);
1729 Объявляет — ElementType* Ptr = GetData() + Index;
1730 Вызывает memset(Ptr, 0, sizeof(ElementType))
1731 Возвращает *Ptr
```

<a id="sym-1574991"></a>

## uLang::TArrayG::AddDefaulted

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1742 · function

```
int32_t uLang::TArrayG::AddDefaulted(int32_t Count=1)
```

AST · строки 1742–1747

```
1744 Объявляет — const int32_t Index = AddUninitialized(Count);
1745 Вызывает DefaultConstructElements<ElementType>((uint8_t*)_ElementStorage.GetAllocation() + Index * sizeof(ElementType), Count)
1746 Возвращает Index
```

<a id="sym-1574992"></a>

## uLang::TArrayG::AddDefaulted_GetRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1756 · function

```
ElementType & uLang::TArrayG::AddDefaulted_GetRef()
```

Границы Ctags · строки 1756–1762

```
1758 Объявляет — const int32_t Index = AddUninitialized(1);
1759 Объявляет — ElementType* Ptr = GetData() + Index;
1760 Вызывает DefaultConstructElements<ElementType>(Ptr, 1)
1761 Возвращает *Ptr
```

<a id="sym-1574993"></a>

## uLang::TArrayG::AddUniqueImpl

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1773 · function

```
int32_t uLang::TArrayG::AddUniqueImpl(ArgsType && Args)
```

AST · строки 1773–1782

```
1775 Объявляет — int32_t Index;
1776 Если (Find(Args, Index))
1778   Возвращает Index
1781 Возвращает Add(ForwardArg<ArgsType>(Args))
```

<a id="sym-1574994"></a>

## uLang::TArrayG::AddUnique

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1795 · function

```
int32_t uLang::TArrayG::AddUnique(ElementType && Item)
```

AST · строки 1795–1795

```
1795 Возвращает AddUniqueImpl(uLang::MoveIfPossible(Item))
```

<a id="sym-1574995"></a>

## uLang::TArrayG::AddUnique

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1804 · function

```
int32_t uLang::TArrayG::AddUnique(const ElementType & Item)
```

Возвращает результат AddUniqueImpl с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1804–1804

```
1804 Возвращает AddUniqueImpl(Item)
```

<a id="sym-1574996"></a>

## uLang::TArrayG::Reserve

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1812 · function

```
void uLang::TArrayG::Reserve(int32_t Number)
```

AST · строки 1812–1818

```
1814 Если (Number > _ArrayMax)
1816   Вызывает ResizeTo(Number)
```

<a id="sym-1574997"></a>

## uLang::TArrayG::Init

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1826 · function

```
void uLang::TArrayG::Init(const ElementType & Element,int32_t Number)
```

AST · строки 1826–1833

```
1828 Вызывает Empty(Number)
1829 Цикл — for (int32_t Index = 0; Index < Number; ++Index)
1831   Операция — new(*this) ElementType(Element)
```

<a id="sym-1574998"></a>

## uLang::TArrayG::RemoveSingle

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1843 · function

```
int32_t uLang::TArrayG::RemoveSingle(const ElementType & Item)
```

AST · строки 1843–1862

```
1845 Объявляет — int32_t Index = Find(Item);
1846 Если (Index == IndexNone)
1848   Возвращает 0
1851 Объявляет — auto* RemovePtr = GetData() + Index;
1854 Вызывает DestructElements(RemovePtr, 1)
1855 Вызывает RelocateConstructElements<ElementType>(RemovePtr, RemovePtr + 1, _ArrayNum - (Index + 1))
1858 Операция — --_ArrayNum
1861 Возвращает 1
```

<a id="sym-1574999"></a>

## uLang::TArrayG::Remove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1873 · function

```
int32_t uLang::TArrayG::Remove(const OtherElementType & Item)
```

AST · строки 1873–1879

```
1875 Вызывает CheckAddress(&Item)
1878 Возвращает RemoveAll([&Item](ElementType& Element) { return Element == Item; })
```

<a id="sym-1575000"></a>

## uLang::TArrayG::Remove::__anonaaed67790102

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1878 · function

```
uLang::TArrayG::Remove::__anonaaed67790102(ElementType& Element)
```

Лямбда AST · строки 1878–1878

```
1878 Захват лямбды — [&Item]
1878 Возвращает Element == Item
```

