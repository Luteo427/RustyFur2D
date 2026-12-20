# Записи 128001–129000

[По модулям](README.md) · [Предыдущий том](symbols-0128.md) · [Следующий том](symbols-0130.md)

<a id="sym-128001"></a>

## ACompositingElement::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 383 · prototype

```
void ACompositingElement::PostInitProperties()
```

[Разбор связанной реализации](symbols-0129.md#sym-128243)

<a id="sym-128002"></a>

## ACompositingElement::Serialize

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 384 · prototype

```
void ACompositingElement::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0129.md#sym-128244)

<a id="sym-128003"></a>

## ACompositingElement::PostLoad

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 385 · prototype

```
void ACompositingElement::PostLoad()
```

[Разбор связанной реализации](symbols-0129.md#sym-128245)

<a id="sym-128004"></a>

## ACompositingElement::BeginDestroy

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 386 · prototype

```
void ACompositingElement::BeginDestroy()
```

[Разбор связанной реализации](symbols-0129.md#sym-128241)

<a id="sym-128005"></a>

## ACompositingElement::PostEditChangeChainProperty

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 388 · prototype

```
void ACompositingElement::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0129.md#sym-128611)

<a id="sym-128006"></a>

## ACompositingElement::PostEditUndo

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 389 · prototype

```
void ACompositingElement::PostEditUndo()
```

[Разбор связанной реализации](symbols-0129.md#sym-128612)

<a id="sym-128007"></a>

## ACompositingElement::PostDuplicate

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 390 · prototype

```
void ACompositingElement::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0129.md#sym-128613)

<a id="sym-128008"></a>

## ACompositingElement::RerunConstructionScripts

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 396 · prototype

```
void ACompositingElement::RerunConstructionScripts()
```

[Разбор связанной реализации](symbols-0129.md#sym-128242)

<a id="sym-128009"></a>

## ACompositingElement::OnConstruction

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 397 · prototype

```
void ACompositingElement::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0129.md#sym-128614)

<a id="sym-128010"></a>

## ACompositingElement::SetAutoRun

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 402 · prototype

```
void ACompositingElement::SetAutoRun(bool bNewAutoRunVal)
```

[Разбор связанной реализации](symbols-0129.md#sym-128247)

Комментарий исходника

```
~ Begin AComposurePipelineBaseActor interface
```

<a id="sym-128011"></a>

## ACompositingElement::EnqueueRendering_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 404 · prototype

```
void ACompositingElement::EnqueueRendering_Implementation(bool bCameraCutThisFrame)
```

[Разбор связанной реализации](symbols-0129.md#sym-128248)

<a id="sym-128012"></a>

## ACompositingElement::IsActivelyRunning_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 405 · prototype

```
bool ACompositingElement::IsActivelyRunning_Implementation() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128249)

<a id="sym-128013"></a>

## ACompositingElement::GetRenderPriority

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 408 · prototype

```
int32 ACompositingElement::GetRenderPriority() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128250)

<a id="sym-128014"></a>

## ACompositingElement::FrameReset

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 412 · prototype

```
void ACompositingElement::FrameReset()
```

[Разбор связанной реализации](symbols-0129.md#sym-128251)

<a id="sym-128015"></a>

## ACompositingElement::PostSerializeCompatUpgrade

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 414 · prototype

```
void ACompositingElement::PostSerializeCompatUpgrade(const int32 ComposureVersion)
```

[Разбор связанной реализации](symbols-0129.md#sym-128598)

<a id="sym-128016"></a>

## ACompositingElement::PostLoadCompatUpgrade

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 415 · prototype

```
void ACompositingElement::PostLoadCompatUpgrade(const int32 ComposureVersion)
```

[Разбор связанной реализации](symbols-0129.md#sym-128599)

<a id="sym-128017"></a>

## ACompositingElement::GetPreviewPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 418 · prototype

```
UCompositingElementTransform * ACompositingElement::GetPreviewPass() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128615)

<a id="sym-128018"></a>

## ACompositingElement::IsPreviewing

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 419 · prototype

```
bool ACompositingElement::IsPreviewing() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128616)

<a id="sym-128019"></a>

## ACompositingElement::OnPIEStarted

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 421 · prototype

```
void ACompositingElement::OnPIEStarted(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0129.md#sym-128617)

<a id="sym-128020"></a>

## ACompositingElement::SetDebugDisplayImage

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 422 · prototype

```
void ACompositingElement::SetDebugDisplayImage(UTexture * DebugDisplayImg)
```

[Разбор связанной реализации](symbols-0129.md#sym-128618)

<a id="sym-128021"></a>

## ACompositingElement::OnDisabled

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 424 · prototype

```
void ACompositingElement::OnDisabled()
```

[Разбор связанной реализации](symbols-0129.md#sym-128252)

<a id="sym-128022"></a>

## ACompositingElement::RefreshAllInternalPassLists

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 426 · prototype

```
void ACompositingElement::RefreshAllInternalPassLists()
```

[Разбор связанной реализации](symbols-0129.md#sym-128253)

<a id="sym-128023"></a>

## ACompositingElement::RefreshInternalInputsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 427 · prototype

```
void ACompositingElement::RefreshInternalInputsList()
```

[Разбор связанной реализации](symbols-0129.md#sym-128254)

<a id="sym-128024"></a>

## ACompositingElement::RefreshInternalTransformsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 428 · prototype

```
void ACompositingElement::RefreshInternalTransformsList()
```

[Разбор связанной реализации](symbols-0129.md#sym-128255)

<a id="sym-128025"></a>

## ACompositingElement::RefreshInternalOutputsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 429 · prototype

```
void ACompositingElement::RefreshInternalOutputsList()
```

[Разбор связанной реализации](symbols-0129.md#sym-128256)

<a id="sym-128026"></a>

## ACompositingElement::GetInternalInputsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 431 · prototype

```
const decltype(Inputs) & ACompositingElement::GetInternalInputsList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-128027"></a>

## ACompositingElement::GetInternalTransformsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 432 · prototype

```
const decltype(TransformPasses) & ACompositingElement::GetInternalTransformsList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-128028"></a>

## ACompositingElement::GetInternalOutputsList

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 433 · prototype

```
const decltype(Outputs) & ACompositingElement::GetInternalOutputsList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-128029"></a>

## ACompositingElement::BeginFrameForAllPasses

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 435 · prototype

```
void ACompositingElement::BeginFrameForAllPasses(bool bCameraCutThisFrame)
```

[Разбор связанной реализации](symbols-0129.md#sym-128260)

<a id="sym-128030"></a>

## ACompositingElement::GenerateInputs

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 436 · prototype

```
void ACompositingElement::GenerateInputs()
```

[Разбор связанной реализации](symbols-0129.md#sym-128261)

<a id="sym-128031"></a>

## ACompositingElement::ApplyTransforms

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 437 · prototype

```
void ACompositingElement::ApplyTransforms(FInheritedTargetPool & RenderTargetPool)
```

[Разбор связанной реализации](symbols-0129.md#sym-128262)

<a id="sym-128032"></a>

## ACompositingElement::RelayOutputs

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 438 · prototype

```
void ACompositingElement::RelayOutputs(const FInheritedTargetPool & RenderTargetPool)
```

[Разбор связанной реализации](symbols-0129.md#sym-128263)

<a id="sym-128033"></a>

## ACompositingElement::EndFrameForAllPasses

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 439 · prototype

```
void ACompositingElement::EndFrameForAllPasses()
```

[Разбор связанной реализации](symbols-0129.md#sym-128264)

<a id="sym-128034"></a>

## ACompositingElement::UpdateFinalRenderResult

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 441 · prototype

```
void ACompositingElement::UpdateFinalRenderResult(UTexture * RenderResult)
```

[Разбор связанной реализации](symbols-0129.md#sym-128265)

<a id="sym-128035"></a>

## ACompositingElement::GetRenderTargetPool

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 444 · prototype

```
const FSharedTargetPoolPtr & ACompositingElement::GetRenderTargetPool()
```

[Разбор связанной реализации](symbols-0129.md#sym-128266)

<a id="sym-128036"></a>

## ACompositingElement::RegisterTaggedPassResult

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 446 · prototype

```
void ACompositingElement::RegisterTaggedPassResult(FName ReferenceName,UTexture * PassResult,ETargetUsageFlags UsageFlags=ETargetUsageFlags::USAGE_None)
```

[Разбор связанной реализации](symbols-0129.md#sym-128267)

<a id="sym-128037"></a>

## ACompositingElement::ResetResultsLookupTable

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 447 · prototype

```
void ACompositingElement::ResetResultsLookupTable(bool bKeepPassResults=false)
```

[Разбор связанной реализации](symbols-0129.md#sym-128268)

<a id="sym-128038"></a>

## ACompositingElement::IncIntermediateTrackingTag

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElement.h, строка 449 · prototype

```
void ACompositingElement::IncIntermediateTrackingTag()
```

[Разбор связанной реализации](symbols-0129.md#sym-128269)

<a id="sym-128039"></a>

## UCompositingMediaInput::UCompositingMediaInput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 21 · prototype

```
UCompositingMediaInput::UCompositingMediaInput()
```

[Разбор связанной реализации](symbols-0129.md#sym-128323)

<a id="sym-128040"></a>

## UCompositingMediaInput::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 32 · prototype

```
void UCompositingMediaInput::PostInitProperties()
```

[Разбор связанной реализации](symbols-0129.md#sym-128324)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-128041"></a>

## UCompositingMediaInput::GenerateInput_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 36 · prototype

```
UTexture * UCompositingMediaInput::GenerateInput_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128325)

Комментарий исходника

```
~ Begin UCompositingElementInput interface
```

<a id="sym-128042"></a>

## UCompositingMediaInput::GetMediaTexture

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 40 · prototype

```
UTexture * UCompositingMediaInput::GetMediaTexture() const
```

Явное объявление · строки 40–40

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-128043"></a>

## UMediaTextureCompositingInput::UMediaTextureCompositingInput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 80 · prototype

```
UMediaTextureCompositingInput::UMediaTextureCompositingInput()
```

[Разбор связанной реализации](symbols-0129.md#sym-128326)

<a id="sym-128044"></a>

## UMediaTextureCompositingInput::GetMediaTexture

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 87 · prototype

```
UTexture * UMediaTextureCompositingInput::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128327)

Комментарий исходника

```
~ UCompositingMediaInput interface
```

<a id="sym-128045"></a>

## ICompositingInputInterface::OnFrameBegin

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 105 · prototype

```
void ICompositingInputInterface::OnFrameBegin(class UCompositingInputInterfaceProxy * Proxy,bool bCameraCutThisFrame)
```

Явное объявление · строки 105–105

```
105 Событие ICompositingInputInterface::OnFrameBegin допускает переопределение в Blueprint. Нативная точка реализации — OnFrameBegin_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-128046"></a>

## ICompositingInputInterface::GenerateInput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 108 · prototype

```
UTexture * ICompositingInputInterface::GenerateInput(class UCompositingInputInterfaceProxy * Proxy)
```

Явное объявление · строки 108–108

```
108 Событие ICompositingInputInterface::GenerateInput допускает переопределение в Blueprint. Нативная точка реализации — GenerateInput_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-128047"></a>

## ICompositingInputInterface::OnFrameEnd

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 111 · prototype

```
void ICompositingInputInterface::OnFrameEnd(class UCompositingInputInterfaceProxy * Proxy)
```

Явное объявление · строки 111–111

```
111 Событие ICompositingInputInterface::OnFrameEnd допускает переопределение в Blueprint. Нативная точка реализации — OnFrameEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-128048"></a>

## UCompositingInputInterfaceProxy::OnFrameBegin_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 125 · prototype

```
void UCompositingInputInterfaceProxy::OnFrameBegin_Implementation(bool bCameraCutThisFrame)
```

[Разбор связанной реализации](symbols-0129.md#sym-128329)

Комментарий исходника

```
~ UCompositingElementInput interface
```

<a id="sym-128049"></a>

## UCompositingInputInterfaceProxy::GenerateInput_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 126 · prototype

```
UTexture * UCompositingInputInterfaceProxy::GenerateInput_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128330)

<a id="sym-128050"></a>

## UCompositingInputInterfaceProxy::OnFrameEnd_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementInputs.h, строка 127 · prototype

```
void UCompositingInputInterfaceProxy::OnFrameEnd_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128331)

<a id="sym-128051"></a>

## UColorConverterOutputPass::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 30 · prototype

```
void UColorConverterOutputPass::PostInitProperties()
```

[Разбор связанной реализации](symbols-0129.md#sym-128332)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-128052"></a>

## UColorConverterOutputPass::OnFrameBegin_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 34 · prototype

```
void UColorConverterOutputPass::OnFrameBegin_Implementation(bool bCameraCutThisFrame)
```

[Разбор связанной реализации](symbols-0129.md#sym-128333)

Комментарий исходника

```
~ Begin UCompositingElementOutput interface
```

<a id="sym-128053"></a>

## UColorConverterOutputPass::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 35 · prototype

```
void UColorConverterOutputPass::Reset_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128334)

<a id="sym-128054"></a>

## UColorConverterOutputPass::OnDisabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 36 · prototype

```
void UColorConverterOutputPass::OnDisabled_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128335)

<a id="sym-128055"></a>

## UColorConverterOutputPass::GetEditorPreviewImage

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 41 · function

```
UTexture * UColorConverterOutputPass::GetEditorPreviewImage()
```

AST · строки 41–41

```
41 Возвращает PreviewResult
```

<a id="sym-128056"></a>

## UColorConverterOutputPass::UseImplicitGammaForPreview

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 42 · function

```
bool UColorConverterOutputPass::UseImplicitGammaForPreview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-128057"></a>

## UColorConverterOutputPass::ApplyColorTransform

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 47 · prototype

```
UTexture * UColorConverterOutputPass::ApplyColorTransform(UTexture * RenderResult,UComposurePostProcessingPassProxy * PostProcessProxy,FInheritedTargetPool & TargetPool)
```

[Разбор связанной реализации](symbols-0129.md#sym-128336)

<a id="sym-128058"></a>

## UColorConverterOutputPass::ApplyColorTransform

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 48 · prototype

```
UTexture * UColorConverterOutputPass::ApplyColorTransform(UTexture * RenderResult,UComposurePostProcessingPassProxy * PostProcessProxy,FIntPoint TargetResolution,ETextureRenderTargetFormat TargetFormat)
```

[Разбор связанной реализации](symbols-0129.md#sym-128337)

<a id="sym-128059"></a>

## UColorConverterOutputPass::ApplyColorTransform

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 49 · prototype

```
UTexture * UColorConverterOutputPass::ApplyColorTransform(UTexture * RenderResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

[Разбор связанной реализации](symbols-0129.md#sym-128338)

<a id="sym-128060"></a>

## UColorConverterOutputPass::InternalReset

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 60 · prototype

```
void UColorConverterOutputPass::InternalReset()
```

[Разбор связанной реализации](symbols-0129.md#sym-128339)

<a id="sym-128061"></a>

## UCompositingMediaCaptureOutput::UCompositingMediaCaptureOutput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 77 · prototype

```
UCompositingMediaCaptureOutput::UCompositingMediaCaptureOutput()
```

[Разбор связанной реализации](symbols-0129.md#sym-128346)

<a id="sym-128062"></a>

## UCompositingMediaCaptureOutput::IsCapturing

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 83 · prototype

```
bool UCompositingMediaCaptureOutput::IsCapturing() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128347)

<a id="sym-128063"></a>

## UCompositingMediaCaptureOutput::PostEditChangeProperty

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 88 · prototype

```
void UCompositingMediaCaptureOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0129.md#sym-128348)

<a id="sym-128064"></a>

## UCompositingMediaCaptureOutput::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 93 · prototype

```
void UCompositingMediaCaptureOutput::Reset_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128349)

Комментарий исходника

```
~ Begin UCompositingElementOutput interface
```

<a id="sym-128065"></a>

## UCompositingMediaCaptureOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 94 · prototype

```
void UCompositingMediaCaptureOutput::RelayOutput_Implementation(UTexture * FinalResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

[Разбор связанной реализации](symbols-0129.md#sym-128350)

<a id="sym-128066"></a>

## UCompositingMediaCaptureOutput::OnDisabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 95 · prototype

```
void UCompositingMediaCaptureOutput::OnDisabled_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128351)

<a id="sym-128067"></a>

## UCompositingMediaCaptureOutput::OnEnabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 96 · prototype

```
void UCompositingMediaCaptureOutput::OnEnabled_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128352)

<a id="sym-128068"></a>

## UCompositingMediaCaptureOutput::StartCapture

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 100 · prototype

```
bool UCompositingMediaCaptureOutput::StartCapture(UTextureRenderTarget2D * RenderTarget)
```

[Разбор связанной реализации](symbols-0129.md#sym-128353)

<a id="sym-128069"></a>

## UCompositingMediaCaptureOutput::StopCapture

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 101 · prototype

```
void UCompositingMediaCaptureOutput::StopCapture()
```

[Разбор связанной реализации](symbols-0129.md#sym-128354)

<a id="sym-128070"></a>

## URenderTargetCompositingOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 124 · prototype

```
void URenderTargetCompositingOutput::RelayOutput_Implementation(UTexture * FinalResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

[Разбор связанной реализации](symbols-0129.md#sym-128355)

Комментарий исходника

```
~ UCompositingElementOutput interface
```

<a id="sym-128071"></a>

## UEXRFileCompositingOutput::UEXRFileCompositingOutput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 143 · prototype

```
UEXRFileCompositingOutput::UEXRFileCompositingOutput()
```

[Разбор связанной реализации](symbols-0129.md#sym-128356)

<a id="sym-128072"></a>

## UEXRFileCompositingOutput::PostEditChangeProperty

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 164 · prototype

```
void UEXRFileCompositingOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0129.md#sym-128357)

<a id="sym-128073"></a>

## UEXRFileCompositingOutput::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 169 · prototype

```
void UEXRFileCompositingOutput::Reset_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128358)

Комментарий исходника

```
~ Begin UCompositingElementOutput interface
```

<a id="sym-128074"></a>

## UEXRFileCompositingOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 170 · prototype

```
void UEXRFileCompositingOutput::RelayOutput_Implementation(UTexture * FinalResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

[Разбор связанной реализации](symbols-0129.md#sym-128360)

<a id="sym-128075"></a>

## UEXRFileCompositingOutput::OnDisabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 171 · prototype

```
void UEXRFileCompositingOutput::OnDisabled_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128359)

<a id="sym-128076"></a>

## UEXRFileCompositingOutput::InternalReset

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementOutputs.h, строка 175 · prototype

```
void UEXRFileCompositingOutput::InternalReset()
```

[Разбор связанной реализации](symbols-0129.md#sym-128361)

<a id="sym-128077"></a>

## UCompositingElementPass::UCompositingElementPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 28 · prototype

```
UCompositingElementPass::UCompositingElementPass()
```

[Разбор связанной реализации](symbols-0129.md#sym-128382)

<a id="sym-128078"></a>

## UCompositingElementPass::OnFrameBegin

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 39 · prototype

```
void UCompositingElementPass::OnFrameBegin(bool bCameraCutThisFrame)
```

Явное объявление · строки 39–39

```
39 Событие UCompositingElementPass::OnFrameBegin допускает переопределение в Blueprint. Нативная точка реализации — OnFrameBegin_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128383)

<a id="sym-128079"></a>

## UCompositingElementPass::OnFrameEnd

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 42 · prototype

```
void UCompositingElementPass::OnFrameEnd()
```

Явное объявление · строки 42–42

```
42 Событие UCompositingElementPass::OnFrameEnd допускает переопределение в Blueprint. Нативная точка реализации — OnFrameEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128384)

<a id="sym-128080"></a>

## UCompositingElementPass::Reset

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 45 · prototype

```
void UCompositingElementPass::Reset()
```

Явное объявление · строки 45–45

```
45 Событие UCompositingElementPass::Reset допускает переопределение в Blueprint. Нативная точка реализации — Reset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128385)

<a id="sym-128081"></a>

## UCompositingElementPass::IsPassEnabled

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 48 · function

```
bool UCompositingElementPass::IsPassEnabled() const
```

AST · строки 48–48

```
48 Возвращает bEnabled
```

<a id="sym-128082"></a>

## UCompositingElementPass::SetPassEnabled

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 51 · prototype

```
void UCompositingElementPass::SetPassEnabled(bool bSetEnabledTo=true)
```

[Разбор связанной реализации](symbols-0129.md#sym-128386)

<a id="sym-128083"></a>

## UCompositingElementPass::PostEditChangeProperty

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 56 · prototype

```
void UCompositingElementPass::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0129.md#sym-128387)

<a id="sym-128084"></a>

## UCompositingElementPass::SetRenderTargetPool

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 61 · prototype

```
void UCompositingElementPass::SetRenderTargetPool(const FInheritedTargetPool & TargetPool)
```

[Разбор связанной реализации](symbols-0129.md#sym-128388)

<a id="sym-128085"></a>

## UCompositingElementPass::OnDisabled

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 64 · prototype

```
void UCompositingElementPass::OnDisabled()
```

Явное объявление · строки 64–64

```
64 Событие UCompositingElementPass::OnDisabled допускает переопределение в Blueprint. Нативная точка реализации — OnDisabled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128389)

<a id="sym-128086"></a>

## UCompositingElementPass::OnEnabled

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 66 · prototype

```
void UCompositingElementPass::OnEnabled()
```

Явное объявление · строки 66–66

```
66 Событие UCompositingElementPass::OnEnabled допускает переопределение в Blueprint. Нативная точка реализации — OnEnabled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128390)

<a id="sym-128087"></a>

## UCompositingElementPass::RequestRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 69 · prototype

```
UTextureRenderTarget2D * UCompositingElementPass::RequestRenderTarget(FIntPoint Dimensions,ETextureRenderTargetFormat Format)
```

[Разбор связанной реализации](symbols-0129.md#sym-128391)

<a id="sym-128088"></a>

## UCompositingElementPass::RequestRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 70 · prototype

```
UTextureRenderTarget2D * UCompositingElementPass::RequestRenderTarget(FIntPoint Dimensions,EPixelFormat Format)
```

[Разбор связанной реализации](symbols-0129.md#sym-128393)

<a id="sym-128089"></a>

## UCompositingElementPass::RequestNativelyFormattedTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 73 · prototype

```
UTextureRenderTarget2D * UCompositingElementPass::RequestNativelyFormattedTarget(float RenderScale=1.f)
```

[Разбор связанной реализации](symbols-0129.md#sym-128392)

<a id="sym-128090"></a>

## UCompositingElementPass::ReleaseRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 76 · prototype

```
bool UCompositingElementPass::ReleaseRenderTarget(UTextureRenderTarget2D * AssignedTarget)
```

[Разбор связанной реализации](symbols-0129.md#sym-128394)

<a id="sym-128091"></a>

## UCompositingElementInput::GenerateInput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 101 · prototype

```
UTexture * UCompositingElementInput::GenerateInput(const FInheritedTargetPool & InheritedPool)
```

[Разбор связанной реализации](symbols-0129.md#sym-128395)

<a id="sym-128092"></a>

## UCompositingElementInput::GenerateInput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 104 · prototype

```
UTexture * UCompositingElementInput::GenerateInput()
```

Явное объявление · строки 104–104

```
104 Событие UCompositingElementInput::GenerateInput допускает переопределение в Blueprint. Нативная точка реализации — GenerateInput_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128396)

<a id="sym-128093"></a>

## UCompositingElementTransform::ApplyTransform

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 129 · prototype

```
UTexture * UCompositingElementTransform::ApplyTransform(UTexture * Input,ICompositingTextureLookupTable * PrePassLookupTable,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera,const FInheritedTargetPool & InheritedPool)
```

[Разбор связанной реализации](symbols-0129.md#sym-128397)

<a id="sym-128094"></a>

## UCompositingElementTransform::ApplyTransform

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 132 · prototype

```
UTexture * UCompositingElementTransform::ApplyTransform(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera)
```

Явное объявление · строки 132–132

```
132 Событие UCompositingElementTransform::ApplyTransform допускает переопределение в Blueprint. Нативная точка реализации — ApplyTransform_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128398)

<a id="sym-128095"></a>

## UCompositingElementTransform::FindNamedPrePassResult

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 136 · prototype

```
UTexture * UCompositingElementTransform::FindNamedPrePassResult(FName PassLookupName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128399)

<a id="sym-128096"></a>

## UCompositingElementOutput::RelayOutput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 153 · prototype

```
void UCompositingElementOutput::RelayOutput(UTexture * FinalResult,UComposurePostProcessingPassProxy * PostProcessProxy,const FInheritedTargetPool & InheritedPool)
```

[Разбор связанной реализации](symbols-0129.md#sym-128400)

<a id="sym-128097"></a>

## UCompositingElementOutput::RelayOutput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementPasses.h, строка 156 · prototype

```
void UCompositingElementOutput::RelayOutput(UTexture * FinalResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

Явное объявление · строки 156–156

```
156 Событие UCompositingElementOutput::RelayOutput допускает переопределение в Blueprint. Нативная точка реализации — RelayOutput_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128401)

<a id="sym-128098"></a>

## UCompositingPostProcessPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 32 · prototype

```
UTexture * UCompositingPostProcessPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera)
```

[Разбор связанной реализации](symbols-0129.md#sym-128413)

Комментарий исходника

```
~ Begin UCompositingElementTransform interface
```

<a id="sym-128099"></a>

## UCompositingPostProcessPass::RenderPostPassesToSwapChain

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 35 · prototype

```
void UCompositingPostProcessPass::RenderPostPassesToSwapChain(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,FCompositingTargetSwapChain & TargetSwapChain)
```

[Разбор связанной реализации](symbols-0129.md#sym-128414)

<a id="sym-128100"></a>

## UCompositingElementMaterialPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 52 · prototype

```
UTexture * UCompositingElementMaterialPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera)
```

[Разбор связанной реализации](symbols-0129.md#sym-128415)

Комментарий исходника

```
~ Begin UCompositingElementTransform interface
```

<a id="sym-128101"></a>

## UCompositingElementMaterialPass::SetMaterialInterface

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 60 · prototype

```
void UCompositingElementMaterialPass::SetMaterialInterface(UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-0129.md#sym-128416)

Комментарий исходника

```
Set the material interface used by current material pass. 
@param NewMaterial            The new material interface users want to set.
```

<a id="sym-128102"></a>

## UCompositingElementMaterialPass::SetParameterMapping

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 70 · prototype

```
bool UCompositingElementMaterialPass::SetParameterMapping(FName TextureParamName,FName ComposureLayerName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128417)

Комментарий исходника

```
Set the parameter mappings between texture parameters and composure layers. Users can not create new entries into the map as the keys are read only.
Invalid Texture parameter names will result in a failed setting operation. 
@param TextureParamName       The name of the texture parameter inside the material interface. Used as key.
@param ComposureLayerName     The name of the composure layer the texture parameter is mapped to. Used as value.
@return bool                  True if set operation is successful.
```

<a id="sym-128103"></a>

## UCompositingElementMaterialPass::ApplyMaterialParams

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 74 · prototype

```
void UCompositingElementMaterialPass::ApplyMaterialParams(UMaterialInstanceDynamic * MID)
```

Явное объявление · строки 74–74

```
74 Объявляет событие UCompositingElementMaterialPass::ApplyMaterialParams для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-128104"></a>

## UCompositingTonemapPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 102 · prototype

```
UTexture * UCompositingTonemapPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera)
```

[Разбор связанной реализации](symbols-0129.md#sym-128418)

Комментарий исходника

```
~ Begin UCompositingElementTransform interface
```

<a id="sym-128105"></a>

## UMultiPassChromaKeyer::UMultiPassChromaKeyer

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 122 · prototype

```
UMultiPassChromaKeyer::UMultiPassChromaKeyer()
```

[Разбор связанной реализации](symbols-0129.md#sym-128419)

<a id="sym-128106"></a>

## UMultiPassChromaKeyer::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 132 · prototype

```
UTexture * UMultiPassChromaKeyer::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera)
```

[Разбор связанной реализации](symbols-0129.md#sym-128420)

Комментарий исходника

```
~ Begin UCompositingElementTransform interface
```

<a id="sym-128107"></a>

## UMultiPassDespill::UMultiPassDespill

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 153 · prototype

```
UMultiPassDespill::UMultiPassDespill()
```

[Разбор связанной реализации](symbols-0129.md#sym-128422)

<a id="sym-128108"></a>

## UMultiPassDespill::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 163 · prototype

```
UTexture * UMultiPassDespill::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera)
```

[Разбор связанной реализации](symbols-0129.md#sym-128423)

Комментарий исходника

```
~ Begin UCompositingElementTransform interface
```

<a id="sym-128109"></a>

## UAlphaTransformPass::UAlphaTransformPass

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 181 · prototype

```
UAlphaTransformPass::UAlphaTransformPass()
```

[Разбор связанной реализации](symbols-0129.md#sym-128424)

<a id="sym-128110"></a>

## UAlphaTransformPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 188 · prototype

```
UTexture * UAlphaTransformPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera)
```

[Разбор связанной реализации](symbols-0129.md#sym-128425)

Комментарий исходника

```
~ Begin UCompositingElementTransform interface
```

<a id="sym-128111"></a>

## UCompositingOpenColorIOPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/CompositingElementTransforms.h, строка 214 · prototype

```
UTexture * UCompositingOpenColorIOPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera)
```

[Разбор связанной реализации](symbols-0129.md#sym-128426)

Комментарий исходника

```
~ Begin UCompositingElementTransform interface
```

<a id="sym-128112"></a>

## ICompositingTextureLookupTable::FindNamedPassResult

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/ICompositingTextureLookupTable.h, строка 24 · prototype

```
bool ICompositingTextureLookupTable::FindNamedPassResult(FName LookupName,UTexture * & OutTexture) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128113"></a>

## UPlayerViewportCompositingOutput::UPlayerViewportCompositingOutput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 26 · prototype

```
UPlayerViewportCompositingOutput::UPlayerViewportCompositingOutput()
```

[Разбор связанной реализации](symbols-0129.md#sym-128468)

<a id="sym-128114"></a>

## UPlayerViewportCompositingOutput::~UPlayerViewportCompositingOutput

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 27 · prototype

```
UPlayerViewportCompositingOutput::~UPlayerViewportCompositingOutput()
```

[Разбор связанной реализации](symbols-0129.md#sym-128469)

<a id="sym-128115"></a>

## UPlayerViewportCompositingOutput::OnFrameBegin_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 38 · prototype

```
void UPlayerViewportCompositingOutput::OnFrameBegin_Implementation(bool bCameraCutThisFrame)
```

[Разбор связанной реализации](symbols-0129.md#sym-128470)

Комментарий исходника

```
~ Begin UCompositingElementOutput interface
```

<a id="sym-128116"></a>

## UPlayerViewportCompositingOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 39 · prototype

```
void UPlayerViewportCompositingOutput::RelayOutput_Implementation(UTexture * RenderResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

[Разбор связанной реализации](symbols-0129.md#sym-128471)

<a id="sym-128117"></a>

## UPlayerViewportCompositingOutput::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 40 · prototype

```
void UPlayerViewportCompositingOutput::Reset_Implementation()
```

[Разбор связанной реализации](symbols-0129.md#sym-128472)

<a id="sym-128118"></a>

## UPlayerViewportCompositingOutput::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 44 · prototype

```
void UPlayerViewportCompositingOutput::OverrideBlendableSettings(FSceneView & View,float Weight) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128473)

Комментарий исходника

```
~ Begin IBlendableInterface interface
```

<a id="sym-128119"></a>

## UPlayerViewportCompositingOutput::CanEditChange

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 49 · prototype

```
bool UPlayerViewportCompositingOutput::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128474)

<a id="sym-128120"></a>

## UPlayerViewportCompositingOutput::OverridePlayerCamera

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 52 · prototype

```
bool UPlayerViewportCompositingOutput::OverridePlayerCamera(int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0129.md#sym-128475)

<a id="sym-128121"></a>

## UPlayerViewportCompositingOutput::ClearViewportOverride

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 53 · prototype

```
void UPlayerViewportCompositingOutput::ClearViewportOverride()
```

[Разбор связанной реализации](symbols-0129.md#sym-128476)

<a id="sym-128122"></a>

## UPlayerViewportCompositingOutput::GetBlendableMID

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 54 · prototype

```
UMaterialInstanceDynamic * UPlayerViewportCompositingOutput::GetBlendableMID()
```

[Разбор связанной реализации](symbols-0129.md#sym-128477)

<a id="sym-128123"></a>

## UPlayerViewportCompositingOutput::UseBuiltInColorConversion

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 57 · prototype

```
bool UPlayerViewportCompositingOutput::UseBuiltInColorConversion() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128478)

<a id="sym-128124"></a>

## UPlayerCompOutputCameraModifier::SetOwner

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 85 · prototype

```
void UPlayerCompOutputCameraModifier::SetOwner(UPlayerViewportCompositingOutput * Owner)
```

[Разбор связанной реализации](symbols-0129.md#sym-128479)

<a id="sym-128125"></a>

## UPlayerCompOutputCameraModifier::ModifyCamera

Plugins/Compositing/Composure/Source/Composure/Classes/CompositingElements/PlayerViewportCompositingOutput.h, строка 89 · prototype

```
bool UPlayerCompOutputCameraModifier::ModifyCamera(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-0129.md#sym-128480)

Комментарий исходника

```
~ UCameraModifier interface
```

<a id="sym-128126"></a>

## UComposureBlueprintLibrary::CreatePlayerCompositingTarget

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 24 · prototype

```
class:UComposurePlayerCompositingTarget * UComposureBlueprintLibrary::CreatePlayerCompositingTarget(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0129.md#sym-128487)

Комментарий исходника

```
Creates a Player Compositing Target which you can modify during gameplay.
```

<a id="sym-128127"></a>

## UComposureBlueprintLibrary::GetProjectionMatrixFromPostMoveSettings

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 32 · prototype

```
void UComposureBlueprintLibrary::GetProjectionMatrixFromPostMoveSettings(const FComposurePostMoveSettings & PostMoveSettings,float HorizontalFOVAngle,float AspectRatio,FMatrix & ProjectionMatrix)
```

[Разбор связанной реализации](symbols-0129.md#sym-128488)

Комментарий исходника

```
Returns a non-centered projection matrix.
@param HorizontalFOVAngle The desired horizontal FOV in degrees.
@param AspectRatio The desired aspect ratio.
```

<a id="sym-128128"></a>

## UComposureBlueprintLibrary::GetCroppingUVTransformationMatrixFromPostMoveSettings

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 40 · prototype

```
void UComposureBlueprintLibrary::GetCroppingUVTransformationMatrixFromPostMoveSettings(const FComposurePostMoveSettings & PostMoveSettings,float AspectRatio,FMatrix & CropingUVTransformationMatrix,FMatrix & UncropingUVTransformationMatrix)
```

[Разбор связанной реализации](symbols-0129.md#sym-128489)

Комментарий исходника

```
Returns UV transformation matrix and its inversed to crop.
@param AspectRatio The desired aspect ratio.
```

<a id="sym-128129"></a>

## UComposureBlueprintLibrary::SetUVMapSettingsToMaterialParameters

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 46 · function

```
void UComposureBlueprintLibrary::SetUVMapSettingsToMaterialParameters(const FComposureUVMapSettings & UVMapSettings,class UMaterialInstanceDynamic * Material)
```

Передаёт управление UVMapSettings.SetMaterialParameters с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 46–50

```
49 Вызывает UVMapSettings.SetMaterialParameters(Material)
```

<a id="sym-128130"></a>

## UComposureBlueprintLibrary::InvertUVDisplacementMapEncodingParameters

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 57 · function

```
void UComposureBlueprintLibrary::InvertUVDisplacementMapEncodingParameters(const FVector2D & In,FVector2D & Out)
```

AST · строки 57–61

```
60 Записывает в Out значение FComposureUVMapSettings::InvertEncodingParameters(In)
```

<a id="sym-128131"></a>

## UComposureBlueprintLibrary::GetRedGreenUVFactorsFromChromaticAberration

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 65 · prototype

```
void UComposureBlueprintLibrary::GetRedGreenUVFactorsFromChromaticAberration(float ChromaticAberrationAmount,FVector2D & RedGreenUVFactors)
```

[Разбор связанной реализации](symbols-0129.md#sym-128490)

Комментарий исходника

```
Returns the red and green channel factors from percentage of chromatic aberration.
```

<a id="sym-128132"></a>

## UComposureBlueprintLibrary::GetPlayerDisplayGamma

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 69 · prototype

```
void UComposureBlueprintLibrary::GetPlayerDisplayGamma(const APlayerCameraManager * PlayerCameraManager,float & DisplayGamma)
```

[Разбор связанной реализации](symbols-0129.md#sym-128491)

Комментарий исходника

```
Returns display gamma of a given player camera manager, or 0 if no scene viewport attached.
```

<a id="sym-128133"></a>

## UComposureBlueprintLibrary::CopyCameraSettingsToSceneCapture

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 72 · prototype

```
void UComposureBlueprintLibrary::CopyCameraSettingsToSceneCapture(UCameraComponent * SrcCamera,USceneCaptureComponent2D * DstCaptureComponent,float OriginalFocalLength,float OverscanFactor=1.0f)
```

[Разбор связанной реализации](symbols-0129.md#sym-128492)

<a id="sym-128134"></a>

## UComposureBlueprintLibrary::CreateComposureElement

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 82 · prototype

```
ACompositingElement * UComposureBlueprintLibrary::CreateComposureElement(const FName ElementName,TSubclassOf<ACompositingElement> ClassType,AActor * LevelContext=nullptr)
```

[Разбор связанной реализации](symbols-0129.md#sym-128493)

Комментарий исходника

```
Create a new Composure in the level without any parenting relationship.
@param ElementName              The name for the newly created composure element
@param ClassType                The type for the new composure element
@param LevelContext             The level context of current level. Default value is nullptr.
@return CompositingElement      The created composure element.
```

<a id="sym-128135"></a>

## UComposureBlueprintLibrary::GetComposureElement

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 90 · prototype

```
ACompositingElement * UComposureBlueprintLibrary::GetComposureElement(const FName ElementName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128494)

Комментарий исходника

```
Get a specific composure element 
@param ElementName              The name of the composure element that we want to get.
@return CompositingElement      The composure element found. It can be nullptr if there is no composure element matches the input name.
```

<a id="sym-128136"></a>

## UComposureBlueprintLibrary::DeleteComposureElementAndChildren

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 97 · prototype

```
void UComposureBlueprintLibrary::DeleteComposureElementAndChildren(const FName ElementToDelete)
```

[Разбор связанной реализации](symbols-0129.md#sym-128495)

Комментарий исходника

```
Delete a specific composure element without evoking prompt window. Will delete all of its children as well.
@param ElementToDelete           The name of the composure element that we want to delete.
```

<a id="sym-128137"></a>

## UComposureBlueprintLibrary::RenameComposureElement

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 106 · prototype

```
bool UComposureBlueprintLibrary::RenameComposureElement(const FName OriginalElementName,const FName NewElementName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128496)

Комментарий исходника

```
Rename a specific composure element
@param OriginalElementName       The name of the composure element that we want to rename.
@param NewElementName            The new name for the composure element.
@return bool                     Whether the renaming operation is successful or not.
```

<a id="sym-128138"></a>

## UComposureBlueprintLibrary::AttachComposureElement

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 115 · prototype

```
bool UComposureBlueprintLibrary::AttachComposureElement(const FName ParentName,const FName ChildName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128497)

Комментарий исходника

```
Attach one composure element as the child to another composure element in the scene.
@param ParentName                The name of the parent composure element.
@param ChildName                 The name of the child composure element.
@return bool                     Whether the attaching process is successful or not.
```

<a id="sym-128139"></a>

## UComposureBlueprintLibrary::IsComposureElementDrawing

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 123 · prototype

```
bool UComposureBlueprintLibrary::IsComposureElementDrawing(ACompositingElement * CompElement)
```

[Разбор связанной реализации](symbols-0129.md#sym-128498)

Комментарий исходника

```
Determines if the specified element is being rendered by the hidden compositing viewport.
@param  CompElement	The element actor you're querying for
@return True if the game-thread is in the middle of queuing the specified element.
```

<a id="sym-128140"></a>

## UComposureBlueprintLibrary::RequestRedrawComposureViewport

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 130 · prototype

```
void UComposureBlueprintLibrary::RequestRedrawComposureViewport()
```

[Разбор связанной реализации](symbols-0129.md#sym-128499)

Комментарий исходника

```
Request redrawing the compositing editor viewport  if it is valid.
If it is invalid, this function will create a new view port client.
```

<a id="sym-128141"></a>

## UComposureBlueprintLibrary::RefreshComposureElementList

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureBlueprintLibrary.h, строка 136 · prototype

```
void UComposureBlueprintLibrary::RefreshComposureElementList()
```

[Разбор связанной реализации](symbols-0129.md#sym-128500)

Комментарий исходника

```
Re-queries the scene for element actors and rebuilds the authoritative list used by the editor.
```

<a id="sym-128142"></a>

## UComposureLensBloomPass::SetTonemapperReplacingMaterial

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureLensBloomPass.h, строка 31 · prototype

```
void UComposureLensBloomPass::SetTonemapperReplacingMaterial(UMaterialInstanceDynamic * Material)
```

[Разбор связанной реализации](symbols-0129.md#sym-128509)

Комментарий исходника

```
Sets a custom tonemapper replacing material instance.
```

<a id="sym-128143"></a>

## UComposureLensBloomPass::BloomToRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureLensBloomPass.h, строка 38 · prototype

```
void UComposureLensBloomPass::BloomToRenderTarget()
```

[Разбор связанной реализации](symbols-0129.md#sym-128510)

Комментарий исходника

```
Blurs the input into the output.
```

<a id="sym-128144"></a>

## UComposureLensBloomPassPolicy::UComposureLensBloomPassPolicy

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureLensBloomPass.h, строка 52 · prototype

```
UComposureLensBloomPassPolicy::UComposureLensBloomPassPolicy()
```

[Разбор связанной реализации](symbols-0129.md#sym-128511)

<a id="sym-128145"></a>

## UComposureLensBloomPassPolicy::SetupPostProcess_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureLensBloomPass.h, строка 67 · prototype

```
void UComposureLensBloomPassPolicy::SetupPostProcess_Implementation(USceneCaptureComponent2D * SceneCapture,UMaterialInterface * & OutTonemapperOverride)
```

[Разбор связанной реализации](symbols-0129.md#sym-128512)

Комментарий исходника

```
~ UComposurePostProcessPassPolicy interface
```

<a id="sym-128146"></a>

## AComposurePipelineBaseActor::SetAutoRun

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePipelineBaseActor.h, строка 35 · function

```
void AComposurePipelineBaseActor::SetAutoRun(bool bNewAutoRunVal)
```

Выполняет присваивание bAutoRun из bNewAutoRunVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bAutoRun значение bNewAutoRunVal
```

<a id="sym-128147"></a>

## AComposurePipelineBaseActor::AreChildrenAndSelfAutoRun

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePipelineBaseActor.h, строка 38 · function

```
bool AComposurePipelineBaseActor::AreChildrenAndSelfAutoRun() const
```

AST · строки 38–38

```
38 Возвращает bAutoRunChildElementsAndSelf
```

<a id="sym-128148"></a>

## AComposurePipelineBaseActor::IsActivelyRunning

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePipelineBaseActor.h, строка 45 · prototype

```
bool AComposurePipelineBaseActor::IsActivelyRunning() const
```

Явное объявление · строки 45–45

```
45 Событие AComposurePipelineBaseActor::IsActivelyRunning допускает переопределение в Blueprint. Нативная точка реализации — IsActivelyRunning_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128515)

<a id="sym-128149"></a>

## AComposurePipelineBaseActor::IsAutoRunSuspended

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePipelineBaseActor.h, строка 47 · prototype

```
bool AComposurePipelineBaseActor::IsAutoRunSuspended() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128516)

<a id="sym-128150"></a>

## AComposurePipelineBaseActor::EnqueueRendering

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePipelineBaseActor.h, строка 54 · prototype

```
void AComposurePipelineBaseActor::EnqueueRendering(bool bCameraCutThisFrame)
```

Явное объявление · строки 54–54

```
54 Событие AComposurePipelineBaseActor::EnqueueRendering допускает переопределение в Blueprint. Нативная точка реализации — EnqueueRendering_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128517)

<a id="sym-128151"></a>

## AComposurePipelineBaseActor::GetRenderPriority

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePipelineBaseActor.h, строка 56 · function

```
int32 AComposurePipelineBaseActor::GetRenderPriority() const
```

AST · строки 56–56

```
56 Возвращает 0
```

<a id="sym-128152"></a>

## AComposurePipelineBaseActor::SetAutoRunChildrenAndSelf

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePipelineBaseActor.h, строка 59 · function

```
void AComposurePipelineBaseActor::SetAutoRunChildrenAndSelf(bool bAutoRunChildAndSelf)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-128153"></a>

## AComposurePipelineBaseActor::RerunConstructionScripts

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePipelineBaseActor.h, строка 64 · prototype

```
void AComposurePipelineBaseActor::RerunConstructionScripts()
```

[Разбор связанной реализации](symbols-0129.md#sym-128514)

Комментарий исходника

```
~ AActor interface
```

<a id="sym-128154"></a>

## UComposurePlayerCompositingTarget::~UComposurePlayerCompositingTarget

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 40 · prototype

```
UComposurePlayerCompositingTarget::~UComposurePlayerCompositingTarget()
```

[Разбор связанной реализации](symbols-0129.md#sym-128525)

<a id="sym-128155"></a>

## UComposurePlayerCompositingTarget::GetPlayerCameraManager

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 46 · function

```
APlayerCameraManager * UComposurePlayerCompositingTarget::GetPlayerCameraManager() const
```

AST · строки 46–49

```
48 Возвращает PlayerCameraManager
```

<a id="sym-128156"></a>

## UComposurePlayerCompositingTarget::SetPlayerCameraManager

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 53 · prototype

```
APlayerCameraManager * UComposurePlayerCompositingTarget::SetPlayerCameraManager(APlayerCameraManager * PlayerCameraManager)
```

[Разбор связанной реализации](symbols-0129.md#sym-128526)

Комментарий исходника

```
Set player camera manager to bind the render target to.
```

<a id="sym-128157"></a>

## UComposurePlayerCompositingTarget::SetRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 57 · prototype

```
void UComposurePlayerCompositingTarget::SetRenderTarget(UTextureRenderTarget2D * RenderTarget)
```

[Разбор связанной реализации](symbols-0129.md#sym-128527)

Комментарий исходника

```
Set the render target of the player.
```

<a id="sym-128158"></a>

## UComposurePlayerCompositingTarget::FinishDestroy

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 61 · prototype

```
void UComposurePlayerCompositingTarget::FinishDestroy()
```

[Разбор связанной реализации](symbols-0129.md#sym-128528)

Комментарий исходника

```
Begins UObject
```

<a id="sym-128159"></a>

## UComposurePlayerCompositingTarget::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 83 · prototype

```
void UComposurePlayerCompositingTarget::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128529)

Комментарий исходника

```
Entries called by PlayerCameraModifier.
```

<a id="sym-128160"></a>

## UComposureCompositingTargetComponent::SetDisplayTexture

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 106 · prototype

```
void UComposureCompositingTargetComponent::SetDisplayTexture(UTexture * DisplayTexture)
```

[Разбор связанной реализации](symbols-0129.md#sym-128531)

<a id="sym-128161"></a>

## UComposureCompositingTargetComponent::GetDisplayTexture

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 109 · function

```
UTexture * UComposureCompositingTargetComponent::GetDisplayTexture() const
```

AST · строки 109–109

```
109 Возвращает DisplayTexture
```

<a id="sym-128162"></a>

## UComposureCompositingTargetComponent::IsPreviewing

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 112 · prototype

```
bool UComposureCompositingTargetComponent::IsPreviewing() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128532)

<a id="sym-128163"></a>

## UComposureCompositingTargetComponent::SetUseImplicitGammaForPreview

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 113 · function

```
void UComposureCompositingTargetComponent::SetUseImplicitGammaForPreview(const bool bInUseImplicitGammaOnPreview)
```

Выполняет присваивание bUseImplicitGammaOnPreview из bInUseImplicitGammaOnPreview. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в bUseImplicitGammaOnPreview значение bInUseImplicitGammaOnPreview
```

<a id="sym-128164"></a>

## UComposureCompositingTargetComponent::GetEditorPreviewInfo

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 119 · prototype

```
bool UComposureCompositingTargetComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

[Разбор связанной реализации](symbols-0129.md#sym-128533)

<a id="sym-128165"></a>

## UComposureCompositingTargetComponent::GetCustomEditorPreviewWidget

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 120 · prototype

```
TSharedPtr<SWidget> UComposureCompositingTargetComponent::GetCustomEditorPreviewWidget()
```

[Разбор связанной реализации](symbols-0129.md#sym-128534)

<a id="sym-128166"></a>

## UComposureCompositingTargetComponent::OnBeginPreview

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 126 · prototype

```
void UComposureCompositingTargetComponent::OnBeginPreview()
```

[Разбор связанной реализации](symbols-0129.md#sym-128535)

<a id="sym-128167"></a>

## UComposureCompositingTargetComponent::GetEditorPreviewImage

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 127 · prototype

```
UTexture * UComposureCompositingTargetComponent::GetEditorPreviewImage()
```

[Разбор связанной реализации](symbols-0129.md#sym-128536)

<a id="sym-128168"></a>

## UComposureCompositingTargetComponent::OnEndPreview

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 128 · prototype

```
void UComposureCompositingTargetComponent::OnEndPreview()
```

[Разбор связанной реализации](symbols-0129.md#sym-128537)

<a id="sym-128169"></a>

## UComposureCompositingTargetComponent::UseImplicitGammaForPreview

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePlayerCompositingTarget.h, строка 129 · function

```
bool UComposureCompositingTargetComponent::UseImplicitGammaForPreview() const
```

AST · строки 129–129

```
129 Возвращает bUseImplicitGammaOnPreview
```

<a id="sym-128170"></a>

## UComposurePostProcessPass::SetSetupMaterial

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessPass.h, строка 35 · prototype

```
void UComposurePostProcessPass::SetSetupMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0129.md#sym-128544)

Комментарий исходника

```
Sets a custom setup post process material. The material location must be set at BeforeTranslucency.
```

<a id="sym-128171"></a>

## UComposurePostProcessPass::GetSetupMaterial

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessPass.h, строка 39 · function

```
UMaterialInterface * UComposurePostProcessPass::GetSetupMaterial() const
```

AST · строки 39–42

```
41 Возвращает SetupMaterial
```

<a id="sym-128172"></a>

## UComposurePostProcessPass::GetOutputRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessPass.h, строка 48 · prototype

```
UTextureRenderTarget2D * UComposurePostProcessPass::GetOutputRenderTarget() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128545)

Комментарий исходника

```
Gets current output render target.
```

<a id="sym-128173"></a>

## UComposurePostProcessPass::SetOutputRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessPass.h, строка 54 · prototype

```
void UComposurePostProcessPass::SetOutputRenderTarget(UTextureRenderTarget2D * RenderTarget)
```

[Разбор связанной реализации](symbols-0129.md#sym-128546)

Комментарий исходника

```
Sets current output render target.
```

<a id="sym-128174"></a>

## UComposurePostProcessPass::Activate

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessPass.h, строка 59 · prototype

```
void UComposurePostProcessPass::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0129.md#sym-128547)

Комментарий исходника

```
~ UActorComponent interface
```

<a id="sym-128175"></a>

## UComposurePostProcessPass::Deactivate

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessPass.h, строка 60 · prototype

```
void UComposurePostProcessPass::Deactivate()
```

[Разбор связанной реализации](symbols-0129.md#sym-128548)

<a id="sym-128176"></a>

## UComposurePostProcessPass::OnComponentDestroyed

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessPass.h, строка 61 · prototype

```
void UComposurePostProcessPass::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0129.md#sym-128549)

<a id="sym-128177"></a>

## UComposurePostProcessPass::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessPass.h, строка 82 · prototype

```
void UComposurePostProcessPass::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128550)

Комментарий исходника

```
Called by UComposurePostProcessBlendable::OverrideBlendableSettings.
```

<a id="sym-128178"></a>

## UComposurePostProcessPassPolicy::UComposurePostProcessPassPolicy

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessingPassProxy.h, строка 23 · function

```
UComposurePostProcessPassPolicy::UComposurePostProcessPassPolicy()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-128179"></a>

## UComposurePostProcessPassPolicy::SetupPostProcess

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessingPassProxy.h, строка 27 · prototype

```
void UComposurePostProcessPassPolicy::SetupPostProcess(USceneCaptureComponent2D * SceneCapture,UMaterialInterface * & TonemapperOverride)
```

Явное объявление · строки 27–27

```
27 Событие UComposurePostProcessPassPolicy::SetupPostProcess допускает переопределение в Blueprint. Нативная точка реализации — SetupPostProcess_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0129.md#sym-128551)

<a id="sym-128180"></a>

## UComposurePostProcessingPassProxy::Execute

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessingPassProxy.h, строка 42 · prototype

```
void UComposurePostProcessingPassProxy::Execute(UTexture * PrePassInput,UComposurePostProcessPassPolicy * PostProcessPass)
```

[Разбор связанной реализации](symbols-0129.md#sym-128555)

<a id="sym-128181"></a>

## UComposurePostProcessingPassProxy::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessingPassProxy.h, строка 45 · prototype

```
void UComposurePostProcessingPassProxy::PostInitProperties()
```

[Разбор связанной реализации](symbols-0129.md#sym-128553)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-128182"></a>

## UComposurePostProcessingPassProxy::PostLoad

Plugins/Compositing/Composure/Source/Composure/Classes/ComposurePostProcessingPassProxy.h, строка 46 · prototype

```
void UComposurePostProcessingPassProxy::PostLoad()
```

[Разбор связанной реализации](symbols-0129.md#sym-128554)

<a id="sym-128183"></a>

## FComposureTonemapperUtils::ApplyTonemapperSettings

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureTonemapperPass.h, строка 18 · prototype

```
void FComposureTonemapperUtils::ApplyTonemapperSettings(const FColorGradingSettings & ColorGradingSettings,const FFilmStockSettings & FilmStockSettings,const float ChromaticAberration,FPostProcessSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0129.md#sym-128556)

<a id="sym-128184"></a>

## UComposureTonemapperPass::TonemapToRenderTarget

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureTonemapperPass.h, строка 48 · prototype

```
void UComposureTonemapperPass::TonemapToRenderTarget()
```

[Разбор связанной реализации](symbols-0129.md#sym-128558)

Комментарий исходника

```
Tone map the input into the output.
```

<a id="sym-128185"></a>

## UComposureTonemapperPassPolicy::UComposureTonemapperPassPolicy

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureTonemapperPass.h, строка 58 · function

```
UComposureTonemapperPassPolicy::UComposureTonemapperPassPolicy()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-128186"></a>

## UComposureTonemapperPassPolicy::SetupPostProcess_Implementation

Plugins/Compositing/Composure/Source/Composure/Classes/ComposureTonemapperPass.h, строка 75 · prototype

```
void UComposureTonemapperPassPolicy::SetupPostProcess_Implementation(USceneCaptureComponent2D * SceneCapture,UMaterialInterface * & OutTonemapperOverride)
```

[Разбор связанной реализации](symbols-0129.md#sym-128559)

Комментарий исходника

```
~ UComposurePostProcessPassPolicy interface
```

<a id="sym-128187"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Compositing/Composure/Source/Composure/Private/CompositingCaptureBase.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCompositingCaptureBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-128188"></a>

## ACompositingCaptureBase::ACompositingCaptureBase

Plugins/Compositing/Composure/Source/Composure/Private/CompositingCaptureBase.cpp, строка 12 · function

```
ACompositingCaptureBase::ACompositingCaptureBase()
```

AST · строки 12–20

```
15 Записывает в SceneCaptureComponent2D значение CreateDefaultSubobject<USceneCaptureComponent2D>(TEXT("SceneCaptureComponent"))
16 Вызывает SceneCaptureComponent2D->SetupAttachment(RootComponent)
19 Записывает в SceneCaptureComponent2D->ShowFlags.TemporalAA значение true
```

<a id="sym-128189"></a>

## ACompositingCaptureBase::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Private/CompositingCaptureBase.cpp, строка 22 · function

```
void ACompositingCaptureBase::PostInitProperties()
```

AST · строки 22–45

```
24 Вызывает Super::PostInitProperties()
25 Объявляет — EObjectFlags ExcludeFlags = RF_ArchetypeObject | RF_ClassDefaultObject | RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects | RF_WasLoaded;
26 Если (!HasAnyFlags(ExcludeFlags))
28   Объявляет — ACameraActor* TargetCamera = FindTargetCamera();
30   Если (TargetCamera)
32     Объявляет — ULensComponent* CurrentLensComponent = Cast<ULensComponent>(LensComponentPicker.GetComponent(TargetCamera));
33     Если (!CurrentLensComponent)
35       Объявляет — TInlineComponentArray<ULensComponent*> LensComponents;
36       Вызывает TargetCamera->GetComponents(LensComponents)
38       Если (LensComponents.Num() > 0)
40         Вызывает SetLens(LensComponents[0])
```

<a id="sym-128190"></a>

## ACompositingCaptureBase::UpdateDistortion

Plugins/Compositing/Composure/Source/Composure/Private/CompositingCaptureBase.cpp, строка 47 · function

```
void ACompositingCaptureBase::UpdateDistortion()
```

AST · строки 47–113

```
50 Объявляет — ACameraActor* TargetCamera = FindTargetCamera();
51 Если (TargetCamera == nullptr)
53   Завершает вызов без значения
56 Если (UCineCameraComponent* const CineCameraComponent = Cast<UCineCameraComponent>(TargetCamera->GetCameraComponent()))
59   Объявляет — ULensDistortionModelHandlerBase* LensDistortionHandler = nullptr;
61   Объявляет — ULensComponent* LensComponent = Cast<ULensComponent>(LensComponentPicker.GetComponent(TargetCamera));
62   Если (LensComponent && LensComponent->GetOwner() == TargetCamera)
64     Записывает в OriginalFocalLength значение LensComponent->GetOriginalFocalLength()
65     Записывает в LensDistortionHandler значение LensComponent->GetLensDistortionHandler()
67   Иначе
69     Записывает в OriginalFocalLength значение CineCameraComponent->CurrentFocalLength
72   Если (LensDistortionHandler)
75     Объявляет — UMaterialInstanceDynamic* NewDistortionMID = LensDistortionHandler->GetDistortionMID();
76     Если (LastDistortionMID != NewDistortionMID)
78       Если (SceneCaptureComponent2D)
80         Вызывает SceneCaptureComponent2D->RemoveBlendable(LastDistortionMID)
85     Записывает в LastDistortionMID значение NewDistortionMID
88     Если (SceneCaptureComponent2D)
90       Если (bApplyDistortion && LensComponent->WasDistortionEvaluated())
92         Записывает в OverscanFactor значение LensDistortionHandler->GetOverscanFactor()
93         Вызывает SceneCaptureComponent2D->AddOrUpdateBlendable(NewDistortionMID)
95       Иначе
97         Записывает в OverscanFactor значение 1.0f
98         Вызывает SceneCaptureComponent2D->RemoveBlendable(NewDistortionMID)
102   Иначе
104     Записывает в OverscanFactor значение 1.0f
106     Если (SceneCaptureComponent2D)
108       Вызывает SceneCaptureComponent2D->RemoveBlendable(LastDistortionMID)
110     Записывает в LastDistortionMID значение nullptr
```

<a id="sym-128191"></a>

## ACompositingCaptureBase::PostEditChangeProperty

Plugins/Compositing/Composure/Source/Composure/Private/CompositingCaptureBase.cpp, строка 116 · function

```
void ACompositingCaptureBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 116–151

```
118 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
120 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingCaptureBase, TargetCameraActorPtr))
123   Если (TargetCameraActorPtr == nullptr)
125     Если (SceneCaptureComponent2D)
127       Вызывает SceneCaptureComponent2D->RemoveBlendable(LastDistortionMID)
130     Записывает в LastDistortionMID значение nullptr
132     Завершает вызов без значения
135 Иначе
135   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingCaptureBase, LensComponentPicker))
137     Если (ACameraActor* TargetCamera = FindTargetCamera())
139       Объявляет — ULensComponent* LensComponent = Cast<ULensComponent>(LensComponentPicker.GetComponent(TargetCamera));
140       Если (LensComponent && LensComponent->GetOwner() != TargetCamera)
142         Вызывает UE_LOGF(LogCompositingCaptureBase, Warning, "Lens Component '%ls' is not attached to the target Camera Actor '%ls' for the CG layer '%ls'." , *LensComponent->GetReadableName() , *TargetCamera->GetActorLabel(false) , *this->GetActorLabel(false))
150 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-128192"></a>

## ACompositingCaptureBase::SetApplyDistortion

Plugins/Compositing/Composure/Source/Composure/Private/CompositingCaptureBase.cpp, строка 154 · function

```
void ACompositingCaptureBase::SetApplyDistortion(bool bInApplyDistortion)
```

AST · строки 154–158

```
156 Записывает в bApplyDistortion значение bInApplyDistortion
157 Вызывает UpdateDistortion()
```

<a id="sym-128193"></a>

## ACompositingCaptureBase::SetLens

Plugins/Compositing/Composure/Source/Composure/Private/CompositingCaptureBase.cpp, строка 160 · function

```
void ACompositingCaptureBase::SetLens(ULensComponent * InLens)
```

AST · строки 160–167

```
162 Если (InLens)
164   Записывает в LensComponentPicker.OtherActor значение InLens->GetOwner()
165   Записывает в LensComponentPicker.PathToComponent значение InLens->GetPathName(InLens->GetOwner())
```

<a id="sym-128194"></a>

## CompositingElement_Impl::RefreshInternalPassList

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 55 · prototype

```
void CompositingElement_Impl::RefreshInternalPassList(const TArray<T> & PublicList,const TMap<T,U> & ConstructedList,TArray<T> & InternalList)
```

[Разбор связанной реализации](symbols-0129.md#sym-128200)

<a id="sym-128195"></a>

## CompositingElement_Impl::ClearBlueprintConstructedPasses

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 58 · prototype

```
int32 CompositingElement_Impl::ClearBlueprintConstructedPasses(TMap<T,ECompPassConstructionType> & ConstructedList)
```

[Разбор связанной реализации](symbols-0129.md#sym-128202)

<a id="sym-128196"></a>

## CompositingElement_Impl::RemovePassesOfType

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 61 · prototype

```
int32 CompositingElement_Impl::RemovePassesOfType(TArray<T> & PublicList,TMap<T,U> & ConstructedList,TSubclassOf<UCompositingElementPass> PassType)
```

[Разбор связанной реализации](symbols-0129.md#sym-128203)

<a id="sym-128197"></a>

## CompositingElement_Impl::BeginFrameForPasses

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 64 · prototype

```
void CompositingElement_Impl::BeginFrameForPasses(const TArray<T> & PassList,bool bCameraCutThisFrame)
```

[Разбор связанной реализации](symbols-0129.md#sym-128204)

<a id="sym-128198"></a>

## CompositingElement_Impl::EndFrameForPasses

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 66 · prototype

```
void CompositingElement_Impl::EndFrameForPasses(const TArray<T> & PassList)
```

[Разбор связанной реализации](symbols-0129.md#sym-128205)

<a id="sym-128199"></a>

## CompositingElement_Impl::FindLastRenderResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 69 · prototype

```
UTexture * CompositingElement_Impl::FindLastRenderResult(const TArray<T> & PassList,const FCompositingTextureLookupTable & ResultLookupTable)
```

[Разбор связанной реализации](symbols-0129.md#sym-128206)

<a id="sym-128200"></a>

## CompositingElement_Impl::RefreshInternalPassList

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 73 · function

```
void CompositingElement_Impl::RefreshInternalPassList(const TArray<T> & PublicList,const TMap<T,U> & ConstructedList,TArray<T> & InternalList)
```

AST · строки 73–110

```
75 Объявляет — TArray<T> NewInternalPassList;
76 Вызывает NewInternalPassList.Reserve(PublicList.Num() + ConstructedList.Num())
78 Объявляет — auto ParsePassList = [&NewInternalPassList, &InternalList](const TArray<T>& PassList) { for (const T& CompositingPass : PassList) { const int32 InternalIndex = InternalList.Find(CompositingPass); if (InternalIndex != INDEX_NONE) { // maintaining order doesn't matter anymore, as we're about to replace the list InternalList.RemoveAtSwap(InternalIndex); } if (CompositingPass) { NewInternalPassList.Add(CompositingPass); } } };
95 Вызывает ParsePassList(PublicList)
97 Объявляет — TArray<T> ConstructedPasses;
98 Вызывает ConstructedList.GenerateKeyArray(ConstructedPasses)
99 Вызывает ParsePassList(ConstructedPasses)
101 Перебор — for (const T& RemovedPass : InternalList)
103   Если (RemovedPass)
105     Вызывает RemovedPass->Reset()
109 Записывает в InternalList значение NewInternalPassList
```

<a id="sym-128201"></a>

## CompositingElement_Impl::RefreshInternalPassList::__anon46e96fda0102

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 79 · function

```
CompositingElement_Impl::RefreshInternalPassList::__anon46e96fda0102(const TArray<T>& PassList)
```

Лямбда AST · строки 79–94

```
78 Захват лямбды — [&NewInternalPassList, &InternalList]
80 Перебор — for (const T& CompositingPass : PassList)
82   Объявляет — const int32 InternalIndex = InternalList.Find(CompositingPass);
83   Если (InternalIndex != INDEX_NONE)
86     Вызывает InternalList.RemoveAtSwap(InternalIndex)
89   Если (CompositingPass)
91     Вызывает NewInternalPassList.Add(CompositingPass)
```

<a id="sym-128202"></a>

## CompositingElement_Impl::ClearBlueprintConstructedPasses

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 113 · function

```
int32 CompositingElement_Impl::ClearBlueprintConstructedPasses(TMap<T,ECompPassConstructionType> & ConstructedList)
```

AST · строки 113–125

```
115 Объявляет — int32 RemoveCount = 0;
116 Цикл — for (auto It = ConstructedList.CreateIterator(); It; ++It)
118   Если (It->Value == ECompPassConstructionType::BlueprintConstructed)
120     Вызывает It.RemoveCurrent()
121     Операция — ++RemoveCount
124 Возвращает RemoveCount
```

<a id="sym-128203"></a>

## CompositingElement_Impl::RemovePassesOfType

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 128 · function

```
int32 CompositingElement_Impl::RemovePassesOfType(TArray<T> & PublicList,TMap<T,U> & ConstructedList,TSubclassOf<UCompositingElementPass> PassType)
```

AST · строки 128–152

```
130 Объявляет — int32 RemovedCount = 0;
132 Цикл — for (auto It = ConstructedList.CreateIterator(); It; ++It)
134   Если (It.Key() && It.Key()->IsA(PassType))
136     Вызывает It.RemoveCurrent()
137     Операция — ++RemovedCount
141 Цикл — for (int32 PassIndex = PublicList.Num()-1; PassIndex >= 0; --PassIndex)
143   Объявляет — const T& Pass = PublicList[PassIndex];
144   Если (Pass && Pass->IsA(PassType))
146     Вызывает PublicList.RemoveAt(PassIndex)
147     Операция — ++RemovedCount
151 Возвращает RemovedCount
```

<a id="sym-128204"></a>

## CompositingElement_Impl::BeginFrameForPasses

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 155 · function

```
void CompositingElement_Impl::BeginFrameForPasses(const TArray<T> & PassList,bool bCameraCutThisFrame)
```

AST · строки 155–164

```
157 Перебор — for (const T& Pass : PassList)
159   Если (Pass)
161     Вызывает Pass->OnFrameBegin(bCameraCutThisFrame)
```

<a id="sym-128205"></a>

## CompositingElement_Impl::EndFrameForPasses

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 167 · function

```
void CompositingElement_Impl::EndFrameForPasses(const TArray<T> & PassList)
```

AST · строки 167–176

```
169 Перебор — for (const T& Pass : PassList)
171   Если (Pass)
173     Вызывает Pass->OnFrameEnd()
```

<a id="sym-128206"></a>

## CompositingElement_Impl::FindLastRenderResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 179 · function

```
UTexture * CompositingElement_Impl::FindLastRenderResult(const TArray<T> & PassList,const FCompositingTextureLookupTable & ResultLookupTable)
```

AST · строки 179–197

```
181 Цикл — for (int32 PassIndex = PassList.Num() - 1; PassIndex >= 0; --PassIndex)
183   Объявляет — const T& Pass = PassList[PassIndex];
184   Если (Pass && Pass->IsPassEnabled())
186     Объявляет — UTexture* OldResult = nullptr;
187     Объявляет — const bool bFound = ResultLookupTable.FindNamedPassResult(Pass->PassName, /*bSearchLinkedTables =*/false, OldResult);
189     Если (OldResult)
191       Возвращает OldResult
196 Возвращает nullptr
```

<a id="sym-128207"></a>

## ACompositingElement::ACompositingElement

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 202 · function

```
ACompositingElement::ACompositingElement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 202–235

```
203 Инициализирует — : Super(ObjectInitializer) , RenderResolution(1920, 1080) , RenderFormat(RTF_RGBA16f) , bUseSharedTargetPool(true) , FreezeFrameMask(0x00) #if WITH_EDITORONLY_DATA , FreezeFrameController(FreezeFrameMask)
212 Записывает в CompShotIdName значение GetFName()
214 Записывает в CompositingTarget значение CreateDefaultSubobject<UComposureCompositingTargetComponent>(TEXT("CompositingTarget"))
215 Записывает в PostProcessProxy значение CreateDefaultSubobject<UComposurePostProcessingPassProxy>(TEXT("PostProcessProxy"))
216 Записывает в RootComponent значение PostProcessProxy
218 Ветка препроцессора — #if WITH_EDITOR
219   Записывает в PostProcessProxy->bVisualizeComponent значение true
221   Вызывает COMPOSURE_GET_TEXTURE(Texture, DisabledMsgImage, "Debug/", "T_DisabledElement")
222   Вызывает COMPOSURE_GET_TEXTURE(Texture, EmptyWarnImage, "Debug/", "T_EmptyElement")
223   Вызывает COMPOSURE_GET_TEXTURE(Texture, SuspendedDbgImage, "Debug/", "T_SuspendedElement")
224   Вызывает COMPOSURE_GET_TEXTURE(Texture, CompilerErrImage, "Debug/", "T_CompilerError")
226   Если (!HasAnyFlags(RF_ClassDefaultObject))
228     Вызывает FEditorDelegates::PostPIEStarted.AddUObject(this, &ACompositingElement::OnPIEStarted)
231   Записывает в DefaultInputType значение UMediaTextureCompositingInput::StaticClass()
232   Записывает в DefaultTransformType значение UCompositingElementMaterialPass::StaticClass()
233   Записывает в DefaultOutputType значение UCompositingMediaCaptureOutput::StaticClass()
```

<a id="sym-128208"></a>

## ACompositingElement::SetElementName

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 237 · function

```
void ACompositingElement::SetElementName(const FName NewName)
```

AST · строки 237–243

```
239 Записывает в CompShotIdName значение NewName
240 Ветка препроцессора — #if WITH_EDITOR
241   Вызывает FActorLabelUtilities::RenameExistingActor(this, NewName.ToString())
```

<a id="sym-128209"></a>

## ACompositingElement::AttachAsChildLayer

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 245 · function

```
bool ACompositingElement::AttachAsChildLayer(ACompositingElement * Child)
```

AST · строки 245–269

```
247 Объявляет — bool bModified = false;
248 Если (Child && Child->Parent != this)
251   Если (Child->Parent)
253     Вызывает Child->Parent->Modify()
254     Вызывает Child->Parent->DetatchAsChildLayer(Child)
257   Вызывает ChildLayers.Add(Child)
258   Записывает в Child->Parent значение this
260   Записывает в bModified значение true
262 Иначе
262   Если (!ChildLayers.Contains(Child))
264     Вызывает ChildLayers.Add(Child)
265     Записывает в bModified значение true
268 Возвращает bModified
```

<a id="sym-128210"></a>

## ACompositingElement::DetatchAsChildLayer

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 271 · function

```
bool ACompositingElement::DetatchAsChildLayer(ACompositingElement * Child)
```

AST · строки 271–281

```
273 Объявляет — const bool bModified = ChildLayers.Remove(Child) > 0;
275 Если (ensure(Child->Parent == this))
277   Записывает в Child->Parent значение nullptr
280 Возвращает bModified
```

<a id="sym-128211"></a>

## ACompositingElement::IsSubElement

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 283 · function

```
bool ACompositingElement::IsSubElement() const
```

AST · строки 283–286

```
285 Возвращает (GetElementParent() != nullptr)
```

<a id="sym-128212"></a>

## ACompositingElement::GetElementParent

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 288 · function

```
ACompositingElement * ACompositingElement::GetElementParent() const
```

AST · строки 288–319

```
290 Если (Parent != nullptr)
292   Возвращает Parent
294 Иначе
294   Если (UChildActorComponent* ChildActorComp = GetParentComponent())
296     Объявляет — TArray<USceneComponent*> Parents;
297     Вызывает ChildActorComp->GetParentComponents(Parents)
299     Объявляет — AActor* ParentOwner = ChildActorComp->GetOwner();
300     Перебор — for (USceneComponent* ParentComp : Parents)
302       Если (UChildActorComponent* ChildActorParent = Cast<UChildActorComponent>(ParentComp))
304         Если (ACompositingElement* CompElementParent = Cast<ACompositingElement>(ChildActorParent->GetChildActor()))
306           Возвращает CompElementParent
309       Записывает в ParentOwner значение ParentComp->GetOwner()
312     Если (ACompositingElement* ParentAsElement = Cast<ACompositingElement>(ParentOwner))
314       Возвращает ParentAsElement
318 Возвращает nullptr
```

<a id="sym-128213"></a>

## ACompositingElement::GetChildElements

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 321 · function

```
const TArray<ACompositingElement * > ACompositingElement::GetChildElements() const
```

AST · строки 321–377

```
323 Объявляет — TArray<ACompositingElement*> OutChildElements;
325 Операция — struct GetChildElements_Impl { static void FindFirstLevelOfChildActors(USceneComponent* Root, TArray<ACompositingElement*>& ChildrenOut) { auto SearchChildren = [](USceneComponent* SceneComp, TArray<ACompositingElement*>& InnerChildrenOut) { TArray<USceneComponent*> Children; SceneComp->GetChildrenComponents(/*bIncludeAllDescendants =*/false, Children); for (USceneComponent* ChildComp : Children) { GetChildElements_Impl::FindFirstLevelOfChildActors(ChildComp, InnerChildrenOut); } }; if (UChildActorComponent* ChildActorComp = Cast<UChildActorComponent>(Root)) { AActor* ChildActor = ChildActorComp->GetChildActor(); if (ACompositingElement* AsElement = Cast<ACompositingElement>(ChildActor)) { if (ensure(!ChildrenOut.Contains(AsElement))) { ChildrenOut.Add(AsElement); } } else { SearchChildren(ChildActorComp, ChildrenOut); } } else if (Root) { SearchChildren(Root, ChildrenOut); } } }
362 Вызывает GetChildElements_Impl::FindFirstLevelOfChildActors(GetRootComponent(), OutChildElements)
364 Если (UChildActorComponent* ChildActorComp = GetParentComponent())
366   Перебор — for (USceneComponent* ChildActorChild : ChildActorComp->GetAttachChildren())
368     Если (ChildActorChild->GetOwner() != this)
370       Вызывает GetChildElements_Impl::FindFirstLevelOfChildActors(ChildActorChild, OutChildElements)
375 Вызывает OutChildElements.Append(ChildLayers)
376 Возвращает OutChildElements
```

<a id="sym-128214"></a>

## ACompositingElement::GetChildElements::GetChildElements_Impl::FindFirstLevelOfChildActors

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 327 · function

```
void ACompositingElement::GetChildElements::GetChildElements_Impl::FindFirstLevelOfChildActors(USceneComponent * Root,TArray<ACompositingElement * > & ChildrenOut)
```

AST · строки 327–359

```
329 Объявляет — auto SearchChildren = [](USceneComponent* SceneComp, TArray<ACompositingElement*>& InnerChildrenOut) { TArray<USceneComponent*> Children; SceneComp->GetChildrenComponents(/*bIncludeAllDescendants =*/false, Children); for (USceneComponent* ChildComp : Children) { GetChildElements_Impl::FindFirstLevelOfChildActors(ChildComp, InnerChildrenOut); } };
340 Если (UChildActorComponent* ChildActorComp = Cast<UChildActorComponent>(Root))
342   Объявляет — AActor* ChildActor = ChildActorComp->GetChildActor();
343   Если (ACompositingElement* AsElement = Cast<ACompositingElement>(ChildActor))
345     Если (ensure(!ChildrenOut.Contains(AsElement)))
347       Вызывает ChildrenOut.Add(AsElement)
350   Иначе
352     Вызывает SearchChildren(ChildActorComp, ChildrenOut)
355 Иначе
355   Если (Root)
357     Вызывает SearchChildren(Root, ChildrenOut)
```

<a id="sym-128215"></a>

## ACompositingElement::GetChildElements::GetChildElements_Impl::FindFirstLevelOfChildActors::__anon46e96fda0202

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 330 · function

```
ACompositingElement::GetChildElements::GetChildElements_Impl::FindFirstLevelOfChildActors::__anon46e96fda0202(USceneComponent* SceneComp, TArray<ACompositingElement*>& InnerChildrenOut)
```

Лямбда AST · строки 330–338

```
329 Захват лямбды — []
331 Объявляет — TArray<USceneComponent*> Children;
332 Вызывает SceneComp->GetChildrenComponents(/*bIncludeAllDescendants =*/false, Children)
334 Перебор — for (USceneComponent* ChildComp : Children)
336   Вызывает GetChildElements_Impl::FindFirstLevelOfChildActors(ChildComp, InnerChildrenOut)
```

<a id="sym-128216"></a>

## ACompositingElement::AddNewPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 379 · function

```
UCompositingElementPass * ACompositingElement::AddNewPass(FName PassName,TSubclassOf<UCompositingElementPass> PassType,ECompPassConstructionType ConstructedBy)
```

AST · строки 379–409

```
381 Объявляет — UCompositingElementPass* NewPass = nullptr;
382 Если (PassType)
384   Записывает в NewPass значение FCompositingElementPassUtils::NewInstancedSubObj<UCompositingElementPass>(/*Outer =*/this, PassType)
385   Если (NewPass)
387     Записывает в NewPass->PassName значение PassName
388     Ветка препроцессора — #if WITH_EDITOR
389       Записывает в NewPass->ConstructionMethod значение ConstructedBy
391     Если (UCompositingElementInput* InputPass = Cast<UCompositingElementInput>(NewPass))
393       Вызывает UserConstructedInputs.Add(InputPass, ConstructedBy)
394       Вызывает RefreshInternalInputsList()
396     Иначе
396       Если (UCompositingElementTransform* TransformPass = Cast<UCompositingElementTransform>(NewPass))
398         Вызывает UserConstructedTransforms.Add(TransformPass, ConstructedBy)
399         Вызывает RefreshInternalTransformsList()
401       Иначе
401         Если (UCompositingElementOutput* OutputPass = Cast<UCompositingElementOutput>(NewPass))
403           Вызывает UserConstructedOutputs.Add(OutputPass, ConstructedBy)
404           Вызывает RefreshInternalOutputsList()
408 Возвращает NewPass
```

<a id="sym-128217"></a>

## ACompositingElement::CreateNewInputPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 411 · function

```
UCompositingElementInput * ACompositingElement::CreateNewInputPass(FName PassName,TSubclassOf<UCompositingElementInput> InputType)
```

AST · строки 411–425

```
413 Объявляет — UCompositingElementInput* NewPass = nullptr;
414 Если (InputType)
416   Записывает в NewPass значение FCompositingElementPassUtils::NewInstancedSubObj<UCompositingElementInput>(this, InputType)
417   Если (NewPass)
419     Записывает в NewPass->PassName значение PassName
420     Вызывает Inputs.Add(NewPass)
421     Вызывает RefreshInternalInputsList()
424 Возвращает NewPass
```

<a id="sym-128218"></a>

## ACompositingElement::CreateNewTransformPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 428 · function

```
UCompositingElementTransform * ACompositingElement::CreateNewTransformPass(FName PassName,TSubclassOf<UCompositingElementTransform> TransformType)
```

AST · строки 428–442

```
430 Объявляет — UCompositingElementTransform* NewPass = nullptr;
431 Если (TransformType)
433   Записывает в NewPass значение FCompositingElementPassUtils::NewInstancedSubObj<UCompositingElementTransform>(this, TransformType)
434   Если (NewPass)
436     Записывает в NewPass->PassName значение PassName
437     Вызывает TransformPasses.Add(NewPass)
438     Вызывает RefreshInternalTransformsList()
441 Возвращает NewPass
```

<a id="sym-128219"></a>

## ACompositingElement::CreateNewOutputPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 444 · function

```
UCompositingElementOutput * ACompositingElement::CreateNewOutputPass(FName PassName,TSubclassOf<UCompositingElementOutput> OutputType)
```

AST · строки 444–458

```
446 Объявляет — UCompositingElementOutput* NewPass = nullptr;
447 Если (OutputType)
449   Записывает в NewPass значение FCompositingElementPassUtils::NewInstancedSubObj<UCompositingElementOutput>(this, OutputType)
450   Если (NewPass)
452     Записывает в NewPass->PassName значение PassName
453     Вызывает Outputs.Add(NewPass)
454     Вызывает RefreshInternalOutputsList()
457 Возвращает NewPass
```

<a id="sym-128220"></a>

## ACompositingElement::DeletePass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 461 · function

```
bool ACompositingElement::DeletePass(UCompositingElementPass * PassToDelete)
```

AST · строки 461–504

```
463 Объявляет — bool Output = false;
464 Если (UCompositingElementInput* InputPass = Cast<UCompositingElementInput>(PassToDelete))
466   Перебор — for (UCompositingElementInput* Pass : Inputs)
468     Если (Pass && Pass->PassName.IsEqual(PassToDelete->PassName))
470       Вызывает Inputs.RemoveSingle(Pass)
471       Записывает в Output значение true
472       Вызывает RefreshInternalInputsList()
473       Выходит из ближайшего цикла или switch — break;
477 Иначе
477   Если (UCompositingElementOutput* OutputPass = Cast<UCompositingElementOutput>(PassToDelete))
479     Перебор — for (UCompositingElementOutput* Pass : Outputs)
481       Если (Pass && Pass->PassName.IsEqual(PassToDelete->PassName))
483         Вызывает Outputs.RemoveSingle(Pass)
484         Записывает в Output значение true
485         Вызывает RefreshInternalOutputsList()
486         Выходит из ближайшего цикла или switch — break;
490   Иначе
490     Если (UCompositingElementTransform* TransPass = Cast<UCompositingElementTransform>(PassToDelete))
492       Перебор — for (UCompositingElementTransform* Pass : TransformPasses)
494         Если (Pass && Pass->PassName.IsEqual(PassToDelete->PassName))
496           Вызывает TransformPasses.RemoveSingle(Pass)
497           Записывает в Output значение true
498           Вызывает RefreshInternalTransformsList()
499           Выходит из ближайшего цикла или switch — break;
503 Возвращает Output
```

<a id="sym-128221"></a>

## ACompositingElement::RemovePass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 507 · function

```
bool ACompositingElement::RemovePass(UCompositingElementPass * ElementPass)
```

AST · строки 507–537

```
509 Если (UCompositingElementInput* InputPass = Cast<UCompositingElementInput>(ElementPass))
511   Объявляет — bool bSuccess = UserConstructedInputs.Remove(InputPass) > 0;
512   Если (bSuccess)
514     Вызывает RefreshInternalInputsList()
516   Возвращает bSuccess
518 Иначе
518   Если (UCompositingElementTransform* TransformPass = Cast<UCompositingElementTransform>(ElementPass))
520     Объявляет — bool bSuccess = UserConstructedTransforms.Remove(TransformPass) > 0;
521     Если (bSuccess)
523       Вызывает RefreshInternalTransformsList()
525     Возвращает bSuccess
527   Иначе
527     Если (UCompositingElementOutput* OutputPass = Cast<UCompositingElementOutput>(ElementPass))
529       Объявляет — bool bSuccess = UserConstructedOutputs.Remove(OutputPass) > 0;
530       Если (bSuccess)
532         Вызывает RefreshInternalOutputsList()
534       Возвращает bSuccess
536 Возвращает false
```

<a id="sym-128222"></a>

## ACompositingElement::RemovePassesOfType

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 539 · function

```
int32 ACompositingElement::RemovePassesOfType(TSubclassOf<UCompositingElementPass> PassType)
```

AST · строки 539–574

```
541 Если (!PassType)
543   Возвращает 0
546 Объявляет — int32 RemoveCount = 0;
548 Если (PassType->IsChildOf<UCompositingElementInput>())
550   Записывает в RemoveCount значение CompositingElement_Impl::RemovePassesOfType(Inputs, UserConstructedInputs, PassType)
551   Если (RemoveCount > 0)
553     Вызывает RefreshInternalInputsList()
556 Иначе
556   Если (PassType->IsChildOf<UCompositingElementTransform>())
558     Записывает в RemoveCount значение CompositingElement_Impl::RemovePassesOfType(TransformPasses, UserConstructedTransforms, PassType)
559     Если (RemoveCount > 0)
561       Вызывает RefreshInternalTransformsList()
564   Иначе
564     Если (PassType->IsChildOf<UCompositingElementOutput>())
566       Записывает в RemoveCount значение CompositingElement_Impl::RemovePassesOfType(Outputs, UserConstructedOutputs, PassType)
567       Если (RemoveCount > 0)
569         Вызывает RefreshInternalOutputsList()
573 Возвращает RemoveCount
```

<a id="sym-128223"></a>

## ACompositingElement::SetOpacity

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 576 · function

```
void ACompositingElement::SetOpacity(const float NewOpacity)
```

AST · строки 576–586

```
578 Если (OutputOpacity != NewOpacity)
580   Если (NewOpacity <= 0.f && OutputOpacity > 0.f && !!CVarDisableWhenOpacityIsZero.GetValueOnAnyThread())
582     Вызывает OnDisabled()
584   Записывает в OutputOpacity значение NewOpacity
```

<a id="sym-128224"></a>

## ACompositingElement::RequestNamedRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 588 · function

```
UTextureRenderTarget2D * ACompositingElement::RequestNamedRenderTarget(const FName ReferenceName,const float RenderPercentage,ETargetUsageFlags UsageTag)
```

AST · строки 588–618

```
590 Если (!ensure((FreezeFrameMask & (int32)UsageTag) == 0x00))
592   Вызывает UE_LOGF(Composure, Warning, "Requesting a render target for usage that is currently freeze-framed - everything should be static while 'frozen'.")
595 Объявляет — const FSharedTargetPoolPtr& RenderTargetPoolPtr = GetRenderTargetPool();
597 Объявляет — UTexture* PreExistingResult = nullptr;
598 Объявляет — const bool bPreExists = PassResultsTable.FindNamedPassResult(ReferenceName, PreExistingResult);
599 Объявляет — UTextureRenderTarget2D* PreExistingTarget = Cast<UTextureRenderTarget2D>(PreExistingResult);
600 Если (bPreExists && PreExistingTarget)
602   Объявляет — const int32 PreExistingUsageTags = RenderTargetPoolPtr->FindAssignedUsageTags(PreExistingTarget);
603   Если ((PreExistingUsageTags & (int32)ETargetUsageFlags::USAGE_Persistent) != 0x00)
605     Вызывает UE_LOGF(Composure, Warning, "Requesting a new render target using the name of one that is already in use - and persistent! Returning that to you instead.")
606     Возвращает PreExistingTarget
610 Объявляет — const FIntPoint TargetResolution = GetRenderResolution() * RenderPercentage;
611 Объявляет — UTextureRenderTarget2D* NewTarget = RenderTargetPoolPtr->AssignTarget(this, TargetResolution, RenderFormat, (int32)UsageTag);
613 Если (NewTarget && !ReferenceName.IsNone())
615   Вызывает PassResultsTable.RegisterPassResult(ReferenceName, NewTarget, (int32)UsageTag)
617 Возвращает NewTarget
```

<a id="sym-128225"></a>

## ACompositingElement::ReleaseOwnedTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 620 · function

```
bool ACompositingElement::ReleaseOwnedTarget(UTextureRenderTarget2D * OwnedTarget)
```

AST · строки 620–640

```
622 Если (OwnedTarget && RenderTargetPool.IsValid())
624   Объявляет — const int32 UsageTags = RenderTargetPool->FindAssignedUsageTags(OwnedTarget);
625   Если (ensure((UsageTags & FreezeFrameMask) == 0x00))
627     Объявляет — bool bSuccess = RenderTargetPool->ReleaseTarget(OwnedTarget);
628     Если (bSuccess && (UsageTags & (int32)ETargetUsageFlags::USAGE_Persistent) != 0)
630       Вызывает PassResultsTable.Remove(OwnedTarget)
632     Возвращает bSuccess
634   Иначе
636     Вызывает UE_LOGF(Composure, Error, "Blocked an attempt to release a render target that is currently freeze-framed - everything should be static while 'frozen'.")
639 Возвращает false
```

<a id="sym-128226"></a>

## ACompositingElement::RenderCompositingMaterial

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 642 · function

```
UTexture * ACompositingElement::RenderCompositingMaterial(FCompositingMaterial & CompMaterial,float RenderScale,FName ResultLookupName,ETargetUsageFlags UsageTag)
```

AST · строки 642–654

```
644 Объявляет — const bool bFreezeRender = (FreezeFrameMask & (int32)UsageTag) != 0x00;
645 Если (bFreezeRender)
647   Возвращает FindNamedRenderResult(ResultLookupName, /*bSearchSubElements =*/false)
649 Иначе
651   Объявляет — UTextureRenderTarget2D* RenderTarget = RequestNamedRenderTarget(ResultLookupName, RenderScale, UsageTag);
652   Возвращает RenderCompositingMaterialToTarget(CompMaterial, RenderTarget, ResultLookupName)
```

<a id="sym-128227"></a>

## ACompositingElement::RenderCompositingMaterialToTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 656 · function

```
UTextureRenderTarget2D * ACompositingElement::RenderCompositingMaterialToTarget(FCompositingMaterial & CompMaterial,UTextureRenderTarget2D * RenderTarget,FName ResultLookupName)
```

AST · строки 656–674

```
658 Объявляет — UTextureRenderTarget2D* Result = RenderTarget;
660 Объявляет — const bool bFreezeRender = RenderTargetPool.IsValid() && ((RenderTargetPool->FindAssignedUsageTags(RenderTarget) & (int32)FreezeFrameMask) != 0x00);
661 Если (bFreezeRender)
663   Записывает в Result значение Cast<UTextureRenderTarget2D>(FindNamedRenderResult(ResultLookupName, /*bSearchSubElements =*/false))
665 Иначе
665   Если (CompMaterial.ApplyParamOverrides(&PassResultsTable) && RenderTarget)
667     Вызывает CompMaterial.RenderToRenderTarget(/*WorldContext =*/this, RenderTarget)
668     Если (!ResultLookupName.IsNone())
670       Вызывает RegisterPassResult(ResultLookupName, RenderTarget, /*bSetAsLatestRenderResult =*/true)
673 Возвращает Result
```

<a id="sym-128228"></a>

## ACompositingElement::RegisterPassResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 676 · function

```
void ACompositingElement::RegisterPassResult(FName ReferenceName,UTexture * PassResult,bool bSetAsLatestRenderResult)
```

AST · строки 676–683

```
678 Вызывает RegisterTaggedPassResult(ReferenceName, PassResult)
679 Если (bSetAsLatestRenderResult)
681   Вызывает UpdateFinalRenderResult(PassResult)
```

<a id="sym-128229"></a>

## ACompositingElement::FindTargetCamera

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 685 · function

```
ACameraActor * ACompositingElement::FindTargetCamera() const
```

AST · строки 685–716

```
687 Если (CameraSource == ESceneCameraLinkType::Override)
689   Возвращает TargetCameraActorPtr.Get()
691 Иначе
691   Если (Parent)
693     Возвращает Parent->FindTargetCamera()
695   Иначе
695     Если (!TargetCameraActorPtr.IsValid())
697       Цикл — for (TActorIterator<ACineCameraActor> CamActorIt(GetWorld()); CamActorIt; ++CamActorIt)
699         Объявляет — ACineCameraActor* FoundActor = *CamActorIt;
700         Если (IsValid(FoundActor))
702           Возвращает FoundActor
706       Цикл — for (TActorIterator<ACameraActor> CamActorIt(GetWorld()); CamActorIt; ++CamActorIt)
708         Объявляет — ACameraActor* FoundActor = *CamActorIt;
709         Если (IsValid(FoundActor))
711           Возвращает FoundActor
715 Возвращает TargetCameraActorPtr.Get()
```

<a id="sym-128230"></a>

## ACompositingElement::SetTargetCamera

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 718 · function

```
void ACompositingElement::SetTargetCamera(ACameraActor * NewCameraActor)
```

AST · строки 718–734

```
720 Если (CameraSource == ESceneCameraLinkType::Override)
723   Записывает в TargetCameraActorPtr значение NewCameraActor
725 Иначе
725   Если (Parent)
727     Вызывает Parent->SetTargetCamera(NewCameraActor)
729   Иначе
732     Записывает в TargetCameraActorPtr значение NewCameraActor
```

<a id="sym-128231"></a>

## ACompositingElement::FindInputPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 737 · function

```
UCompositingElementInput * ACompositingElement::FindInputPass(TSubclassOf<UCompositingElementInput> InputType,UTexture * & PassResult,FName OptionalPassName)
```

AST · строки 737–754

```
739 Объявляет — UCompositingElementInput* FoundInput = nullptr;
740 Перебор — for (UCompositingElementInput* Input : GetInternalInputsList())
742   Если (Input && Input->IsA(InputType))
744     Если (OptionalPassName.IsNone() || Input->PassName == OptionalPassName)
746       Записывает в FoundInput значение Input
747       Записывает в PassResult значение FindNamedRenderResult(Input->PassName)
748       Выходит из ближайшего цикла или switch — break;
753 Возвращает FoundInput
```

<a id="sym-128232"></a>

## ACompositingElement::FindTransformPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 756 · function

```
UCompositingElementTransform * ACompositingElement::FindTransformPass(TSubclassOf<UCompositingElementTransform> TransformType,UTexture * & PassResult,FName OptionalPassName)
```

AST · строки 756–773

```
758 Объявляет — UCompositingElementTransform* FoundTransform = nullptr;
759 Перебор — for (UCompositingElementTransform* Transform : GetInternalTransformsList())
761   Если (Transform && Transform->IsA(TransformType))
763     Если (OptionalPassName.IsNone() || Transform->PassName == OptionalPassName)
765       Записывает в FoundTransform значение Transform
766       Записывает в PassResult значение FindNamedRenderResult(Transform->PassName)
767       Выходит из ближайшего цикла или switch — break;
772 Возвращает FoundTransform
```

<a id="sym-128233"></a>

## ACompositingElement::FindOutputPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 775 · function

```
UCompositingElementOutput * ACompositingElement::FindOutputPass(TSubclassOf<UCompositingElementOutput> OutputType,FName OptionalPassName)
```

AST · строки 775–791

```
777 Объявляет — UCompositingElementOutput* FoundOutput = nullptr;
778 Перебор — for (UCompositingElementOutput* Output : GetInternalOutputsList())
780   Если (Output && Output->IsA(OutputType))
782     Если (OptionalPassName.IsNone() || Output->PassName == OptionalPassName)
784       Записывает в FoundOutput значение Output
785       Выходит из ближайшего цикла или switch — break;
790 Возвращает FoundOutput
```

<a id="sym-128234"></a>

## ACompositingElement::AddNewInputPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 793 · function

```
UCompositingElementInput * ACompositingElement::AddNewInputPass(FName PassName,TSubclassOf<UCompositingElementInput> InputType)
```

AST · строки 793–796

```
795 Возвращает Cast<UCompositingElementInput>(AddNewPass(PassName, InputType, ECompPassConstructionType::BlueprintConstructed))
```

<a id="sym-128235"></a>

## ACompositingElement::AddNewTransformPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 798 · function

```
UCompositingElementTransform * ACompositingElement::AddNewTransformPass(FName PassName,TSubclassOf<UCompositingElementTransform> TransformType)
```

AST · строки 798–801

```
800 Возвращает Cast<UCompositingElementTransform>(AddNewPass(PassName, TransformType, ECompPassConstructionType::BlueprintConstructed))
```

<a id="sym-128236"></a>

## ACompositingElement::AddNewOutputPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 803 · function

```
UCompositingElementOutput * ACompositingElement::AddNewOutputPass(FName PassName,TSubclassOf<UCompositingElementOutput> OutputType)
```

AST · строки 803–806

```
805 Возвращает Cast<UCompositingElementOutput>(AddNewPass(PassName, OutputType, ECompPassConstructionType::BlueprintConstructed))
```

<a id="sym-128237"></a>

## ACompositingElement::GetLatestRenderResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 808 · function

```
UTexture * ACompositingElement::GetLatestRenderResult() const
```

AST · строки 808–815

```
810 Если (CompositingTarget)
812   Возвращает CompositingTarget->GetDisplayTexture()
814 Возвращает nullptr
```

<a id="sym-128238"></a>

## ACompositingElement::GetRenderResolution

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 817 · function

```
FIntPoint ACompositingElement::GetRenderResolution() const
```

AST · строки 817–824

```
819 Если (ResolutionSource == EInheritedSourceType::Override || !Parent)
821   Возвращает RenderResolution
823 Возвращает Parent->GetRenderResolution()
```

<a id="sym-128239"></a>

## ACompositingElement::FindNamedRenderResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 826 · function

```
UTexture * ACompositingElement::FindNamedRenderResult(FName PassName,bool bSearchSubElements)
```

AST · строки 826–832

```
828 Объявляет — UTexture* FoundResult = nullptr;
829 Вызывает PassResultsTable.FindNamedPassResult(PassName, bSearchSubElements, FoundResult)
831 Возвращает FoundResult
```

<a id="sym-128240"></a>

## ACompositingElement::RenderCompElement_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 834 · function

```
UTexture * ACompositingElement::RenderCompElement_Implementation(bool)
```

AST · строки 834–840

```
836 Объявляет — FInheritedTargetPool PassTargetPool(/*Owner =*/this, GetRenderResolution(), RenderFormat, GetRenderTargetPool(), (int32)ETargetUsageFlags::USAGE_Transform);
837 Вызывает ApplyTransforms(PassTargetPool)
839 Возвращает GetLatestRenderResult()
```

<a id="sym-128241"></a>

## ACompositingElement::BeginDestroy

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 842 · function

```
void ACompositingElement::BeginDestroy()
```

AST · строки 842–857

```
844 Вызывает Super::BeginDestroy()
847 Если (RenderTargetPool.IsValid())
849   Вызывает RenderTargetPool->ReleaseAssignedTargets(this)
850   Вызывает RenderTargetPool.Reset()
852 Вызывает FrameReset()
854 Ветка препроцессора — #if WITH_EDITOR
855   Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
```

<a id="sym-128242"></a>

## ACompositingElement::RerunConstructionScripts

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 860 · function

```
void ACompositingElement::RerunConstructionScripts()
```

AST · строки 860–877

```
862 Объявляет — int32 ClearCount = CompositingElement_Impl::ClearBlueprintConstructedPasses(UserConstructedInputs);
863 Обновляет ClearCount операцией += с CompositingElement_Impl::ClearBlueprintConstructedPasses(UserConstructedTransforms)
864 Обновляет ClearCount операцией += с CompositingElement_Impl::ClearBlueprintConstructedPasses(UserConstructedOutputs)
866 Вызывает Super::RerunConstructionScripts()
870 Вызывает RefreshAllInternalPassLists()
873 Если (ICompositingEditor* CompositingEditor = ICompositingEditor::Get())
875   Вызывает CompositingEditor->RequestRedraw()
```

<a id="sym-128243"></a>

## ACompositingElement::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 880 · function

```
void ACompositingElement::PostInitProperties()
```

AST · строки 880–884

```
882 Вызывает Super::PostInitProperties()
883 Вызывает RefreshAllInternalPassLists()
```

<a id="sym-128244"></a>

## ACompositingElement::Serialize

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 886 · function

```
void ACompositingElement::Serialize(FArchive & Ar)
```

AST · строки 886–893

```
888 Вызывает Super::Serialize(Ar)
889 Вызывает Ar.UsingCustomVersion(FComposureCustomVersion::GUID)
891 Объявляет — const int32 ComposureVer = Ar.CustomVer(FComposureCustomVersion::GUID);
892 Вызывает PostSerializeCompatUpgrade(ComposureVer)
```

<a id="sym-128245"></a>

## ACompositingElement::PostLoad

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 895 · function

```
void ACompositingElement::PostLoad()
```

AST с фрагментами · строки 895–915

```
897 Вызывает Super::PostLoad()
899 Объявляет — const int32 ComposureVer = GetLinkerCustomVersion(FComposureCustomVersion::GUID);
900 Вызывает PostLoadCompatUpgrade(ComposureVer)
902 Ветка препроцессора — #if WITH_EDITORONLY_DATA
905   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (TargetCameraActor_DEPRECATED.IsValid())
908   Записывает в TargetCameraActorPtr значение TargetCameraActor_DEPRECATED.Get()
909   Записывает в TargetCameraActor_DEPRECATED значение nullptr
911   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-128246"></a>

## ACompositingElement::BeginPlay

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 917 · function

```
void ACompositingElement::BeginPlay()
```

AST · строки 917–921

```
919 Вызывает Super::BeginPlay()
920 Вызывает RefreshAllInternalPassLists()
```

<a id="sym-128247"></a>

## ACompositingElement::SetAutoRun

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 923 · function

```
void ACompositingElement::SetAutoRun(bool bNewAutoRunVal)
```

AST · строки 923–933

```
925 Если (bAutoRun != bNewAutoRunVal)
927   Записывает в bAutoRun значение bNewAutoRunVal
928   Если (!bAutoRun && !IsActivelyRunning())
930     Вызывает OnDisabled()
```

<a id="sym-128248"></a>

## ACompositingElement::EnqueueRendering_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 935 · function

```
void ACompositingElement::EnqueueRendering_Implementation(bool bCameraCutThisFrame)
```

AST с фрагментами · строки 935–1014

```
937 Ветка препроцессора — #if WITH_EDITOR
938   Если (ICompositingEditor* CompositingEditor = ICompositingEditor::Get())
940     Если (CompositingEditor->DeferCompositingDraw(this))
942       Завершает вызов без значения
947 Вызывает FrameReset()
948 Вызывает BeginFrameForAllPasses(bCameraCutThisFrame)
950 Объявляет — UTexture* RenderResult = GetLatestRenderResult();
952 Вызывает GenerateInputs()
954 Объявляет — const bool bFreezeBlueprintCall = (FreezeFrameMask & (int32)ETargetUsageFlags::USAGE_Transform) != 0x00;
955 Если (!bFreezeBlueprintCall)
957   Записывает в RenderResult значение RenderCompElement(bCameraCutThisFrame)
959 Иначе
961   Записывает в RenderResult значение CompositingElement_Impl::FindLastRenderResult(GetInternalTransformsList(), PassResultsTable)
962   Если (!RenderResult)
964     Записывает в RenderResult значение GetLatestRenderResult()
969 Если (OutputOpacity < 1.0f && RenderResult)
971   Если (InternalAlphaPass == nullptr)
973     Записывает в InternalAlphaPass значение FCompositingElementPassUtils::NewInstancedSubObj<UAlphaTransformPass>(/*Outer =*/this)
975   Записывает в InternalAlphaPass->AlphaScale значение OutputOpacity
977   Объявляет — FInheritedTargetPool AlphaPassTargetPool(/*Owner =*/this, GetRenderResolution(), RenderFormat, GetRenderTargetPool(), (int32)ETargetUsageFlags::USAGE_Transform);
979   Объявляет — UTexture* Result = InternalAlphaPass->ApplyTransform(RenderResult, &PassResultsTable, PostProcessProxy, FindTargetCamera(), AlphaPassTargetPool);
980   Если (Result && Result != RenderResult)
982     Записывает в RenderResult значение Result
983     Вызывает UpdateFinalRenderResult(Result)
984     Вызывает IncIntermediateTrackingTag()
987 Иначе
987   Если (InternalAlphaPass)
989     Вызывает InternalAlphaPass->Reset()
990     Записывает в InternalAlphaPass значение nullptr
993 Ветка препроцессора — #if WITH_EDITOR
994   Если (RenderResult == nullptr)
996     Вызывает SetDebugDisplayImage(EmptyWarnImage)
998   Фрагмент с неоднозначным синтаксисом — else
1001 Вызывает UpdateFinalRenderResult(RenderResult)
1004 Вызывает OnFinalPassRendered.Broadcast(this, RenderResult)
1005 Вызывает OnFinalPassRendered_BP.Broadcast(this, RenderResult)
1009 Объявляет — FInheritedTargetPool OutputTargetPool(/*Owner =*/this, GetRenderResolution(), RenderFormat, GetRenderTargetPool(), (int32)ETargetUsageFlags::USAGE_Output);
1010 Вызывает RelayOutputs(OutputTargetPool)
1013 Вызывает EndFrameForAllPasses()
```

<a id="sym-128249"></a>

## ACompositingElement::IsActivelyRunning_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1016 · function

```
bool ACompositingElement::IsActivelyRunning_Implementation() const
```

AST · строки 1016–1020

```
1018 Возвращает AComposurePipelineBaseActor::IsActivelyRunning_Implementation() && !CVarDisableActiveRendering.GetValueOnGameThread() && (!CVarDisableWhenOpacityIsZero.GetValueOnGameThread() || OutputOpacity > 0.f)
```

<a id="sym-128250"></a>

## ACompositingElement::GetRenderPriority

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1022 · function

```
int32 ACompositingElement::GetRenderPriority() const
```

AST · строки 1022–1029

```
1024 Если (Parent)
1026   Возвращает Parent->GetRenderPriority() + 1
1028 Возвращает FCompElementRenderTargetPool::ExtensionPriority + 1
```

<a id="sym-128251"></a>

## ACompositingElement::FrameReset

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1031 · function

```
void ACompositingElement::FrameReset()
```

AST · строки 1031–1052

```
1033 Если (RenderTargetPool.IsValid())
1035   Вызывает RenderTargetPool->ReleaseAssignedTargets(this, FreezeFrameMask | (int32)ETargetUsageFlags::USAGE_Persistent)
1038 Вызывает ResetResultsLookupTable()
1040 Ветка препроцессора — #if WITH_EDITOR
1041   Записывает в bUsingDebugDisplayImage значение false
1043   Записывает в EditorPreviewImage значение nullptr
1044   Записывает в ColorPickerDisplayImage значение nullptr
1045   Записывает в ColorPickerTarget значение nullptr
1048 Если (CompositingTarget)
1050   Вызывает CompositingTarget->SetDisplayTexture(nullptr)
```

<a id="sym-128252"></a>

## ACompositingElement::OnDisabled

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1054 · function

```
void ACompositingElement::OnDisabled()
```

AST · строки 1054–1075

```
1056 Перебор — for (auto ResultIt : PassResultsTable)
1058   Записывает в ResultIt.Value.Texture значение nullptr
1061 Ветка препроцессора — #if WITH_EDITOR
1062   Вызывает SetDebugDisplayImage(DisabledMsgImage)
1064   Если (ICompositingEditor* CompositingEditor = ICompositingEditor::Get())
1066     Вызывает CompositingEditor->RequestRedraw()
1070 Записывает в FreezeFrameMask значение 0x00
1071 Если (RenderTargetPool.IsValid())
1073   Вызывает RenderTargetPool->ReleaseAssignedTargets(this, (int32)ETargetUsageFlags::USAGE_Persistent)
```

<a id="sym-128253"></a>

## ACompositingElement::RefreshAllInternalPassLists

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1077 · function

```
void ACompositingElement::RefreshAllInternalPassLists()
```

AST · строки 1077–1085

```
1079 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1081   Вызывает RefreshInternalInputsList()
1082   Вызывает RefreshInternalTransformsList()
1083   Вызывает RefreshInternalOutputsList()
```

<a id="sym-128254"></a>

## ACompositingElement::RefreshInternalInputsList

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1087 · function

```
void ACompositingElement::RefreshInternalInputsList()
```

AST · строки 1087–1093

```
1089 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1091   Вызывает CompositingElement_Impl::RefreshInternalPassList(Inputs, UserConstructedInputs, InternalInputs)
```

<a id="sym-128255"></a>

## ACompositingElement::RefreshInternalTransformsList

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1095 · function

```
void ACompositingElement::RefreshInternalTransformsList()
```

AST · строки 1095–1101

```
1097 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1099   Вызывает CompositingElement_Impl::RefreshInternalPassList(TransformPasses, UserConstructedTransforms, InternalTransformPasses)
```

<a id="sym-128256"></a>

## ACompositingElement::RefreshInternalOutputsList

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1103 · function

```
void ACompositingElement::RefreshInternalOutputsList()
```

AST · строки 1103–1109

```
1105 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1107   Вызывает CompositingElement_Impl::RefreshInternalPassList(Outputs, UserConstructedOutputs, InternalOutputs)
```

<a id="sym-128257"></a>

## ACompositingElement::GetInternalInputsList

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1111 · function

```
const decltype(ACompositingElement::Inputs) & ACompositingElement::GetInternalInputsList() const
```

Границы Ctags · строки 1111–1121

```
1113 Если (CVarUseInternalPassLists.GetValueOnGameThread() && !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1115   Возвращает InternalInputs
1117 Иначе
1119   Возвращает Inputs
```

<a id="sym-128258"></a>

## ACompositingElement::GetInternalTransformsList

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1123 · function

```
const decltype(ACompositingElement::TransformPasses) & ACompositingElement::GetInternalTransformsList() const
```

Границы Ctags · строки 1123–1133

```
1125 Если (CVarUseInternalPassLists.GetValueOnGameThread() && !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1127   Возвращает InternalTransformPasses
1129 Иначе
1131   Возвращает TransformPasses
```

<a id="sym-128259"></a>

## ACompositingElement::GetInternalOutputsList

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1135 · function

```
const decltype(ACompositingElement::Outputs) & ACompositingElement::GetInternalOutputsList() const
```

Границы Ctags · строки 1135–1145

```
1137 Если (CVarUseInternalPassLists.GetValueOnGameThread() && !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1139   Возвращает InternalOutputs
1141 Иначе
1143   Возвращает Outputs
```

<a id="sym-128260"></a>

## ACompositingElement::BeginFrameForAllPasses

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1147 · function

```
void ACompositingElement::BeginFrameForAllPasses(bool bCameraCutThisFrame)
```

AST · строки 1147–1152

```
1149 Вызывает CompositingElement_Impl::BeginFrameForPasses(GetInternalInputsList(), bCameraCutThisFrame)
1150 Вызывает CompositingElement_Impl::BeginFrameForPasses(GetInternalTransformsList(), bCameraCutThisFrame)
1151 Вызывает CompositingElement_Impl::BeginFrameForPasses(GetInternalOutputsList(), bCameraCutThisFrame)
```

<a id="sym-128261"></a>

## ACompositingElement::GenerateInputs

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1154 · function

```
void ACompositingElement::GenerateInputs()
```

AST · строки 1154–1193

```
1156 Если ((FreezeFrameMask & (int32)ETargetUsageFlags::USAGE_Input) == 0)
1158   Объявляет — FInheritedTargetPool SharedTargetPool(/*Owner =*/this, GetRenderResolution(), RenderFormat, GetRenderTargetPool(), (int32)ETargetUsageFlags::USAGE_Input);
1160   Перебор — for (UCompositingElementInput* Input : GetInternalInputsList())
1162     Если (Input)
1164       Объявляет — const bool bIsIntermediate = (Input->bIntermediate || Input->PassName.IsNone()) && !!CVarReuseIntermediatePassTargets.GetValueOnGameThread();
1165       Объявляет — const ETargetUsageFlags UsageTags = bIsIntermediate ? (ETargetUsageFlags::USAGE_Input | NextIntermediateTrackingTag) : ETargetUsageFlags::USAGE_Input;
1167       Объявляет — UTexture* Result = nullptr;
1168       Если (Input->IsPassEnabled())
1170         Объявляет — FScopedTargetPoolTagAddendum IntermediateTagger((int32)UsageTags, SharedTargetPool);
1171         Записывает в Result значение Input->GenerateInput(SharedTargetPool)
1174       Вызывает RegisterTaggedPassResult(Input->PassName, Result, UsageTags)
1175       Вызывает UpdateFinalRenderResult(Result)
1182   Вызывает IncIntermediateTrackingTag()
1185 Иначе
1187   Объявляет — UTexture* OldResult = CompositingElement_Impl::FindLastRenderResult(GetInternalInputsList(), PassResultsTable);
1188   Если (OldResult)
1190     Вызывает UpdateFinalRenderResult(OldResult)
```

<a id="sym-128262"></a>

## ACompositingElement::ApplyTransforms

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1195 · function

```
void ACompositingElement::ApplyTransforms(FInheritedTargetPool & SharedTargetPool)
```

AST · строки 1195–1236

```
1197 Если ((FreezeFrameMask & (int32)ETargetUsageFlags::USAGE_Transform) == 0)
1199   Объявляет — ACameraActor* TargetCam = FindTargetCamera();
1201   Объявляет — UTexture* PreviousPass = GetLatestRenderResult();
1202   Перебор — for (UCompositingElementTransform* TransformPass : GetInternalTransformsList())
1204     Если (TransformPass)
1206       Объявляет — const bool bIsIntermediate = (TransformPass->bIntermediate || TransformPass->PassName.IsNone()) && !!CVarReuseIntermediatePassTargets.GetValueOnGameThread();
1207       Объявляет — const ETargetUsageFlags UsageTags = bIsIntermediate ? (ETargetUsageFlags::USAGE_Transform | NextIntermediateTrackingTag) : ETargetUsageFlags::USAGE_Transform;
1209       Объявляет — UTexture* Result = nullptr;
1210       Если (TransformPass->IsPassEnabled())
1212         Объявляет — FScopedTargetPoolTagAddendum IntermediateTagger((int32)UsageTags, SharedTargetPool);
1213         Записывает в Result значение TransformPass->ApplyTransform(PreviousPass, &PassResultsTable, PostProcessProxy, TargetCam, SharedTargetPool)
1216       Вызывает RegisterTaggedPassResult(TransformPass->PassName, Result, UsageTags)
1218       Если (Result && Result != PreviousPass)
1220         Записывает в PreviousPass значение Result
1221         Вызывает UpdateFinalRenderResult(Result)
1223         Вызывает IncIntermediateTrackingTag()
1228 Иначе
1230   Объявляет — UTexture* OldResult = CompositingElement_Impl::FindLastRenderResult(GetInternalTransformsList(), PassResultsTable);
1231   Если (OldResult)
1233     Вызывает UpdateFinalRenderResult(OldResult)
```

<a id="sym-128263"></a>

## ACompositingElement::RelayOutputs

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1238 · function

```
void ACompositingElement::RelayOutputs(const FInheritedTargetPool & SharedTargetPool)
```

AST · строки 1238–1281

```
1240 Объявляет — UTexture* ElementRenderResult = GetLatestRenderResult();
1242 Ветка препроцессора — #if WITH_EDITOR
1243   Записывает в EditorPreviewImage значение ElementRenderResult
1245   Если (CompositingTarget)
1247     Вызывает CompositingTarget->SetUseImplicitGammaForPreview(true)
1250   Объявляет — UCompositingElementTransform* PreviewTransforPass = GetPreviewPass();
1251   Если (PreviewTransforPass && PreviewTransforPass->IsPassEnabled() && IsPreviewing())
1253     Объявляет — ACameraActor* TargetCamera = FindTargetCamera();
1254     Если (ColorPickerDisplayImage)
1256       Записывает в ColorPickerDisplayImage значение PreviewTransforPass->ApplyTransform(ColorPickerDisplayImage, &PassResultsTable, PostProcessProxy, TargetCamera, SharedTargetPool)
1259     Если (EditorPreviewImage && !bUsingDebugDisplayImage)
1261       Записывает в EditorPreviewImage значение PreviewTransforPass->ApplyTransform(EditorPreviewImage, &PassResultsTable, PostProcessProxy, TargetCamera, SharedTargetPool)
1262       Если (CompositingTarget)
1264         Вызывает CompositingTarget->SetDisplayTexture(EditorPreviewImage)
1265         Вызывает CompositingTarget->SetUseImplicitGammaForPreview(false)
1271 Если ((FreezeFrameMask & (int32)ETargetUsageFlags::USAGE_Output) == 0)
1273   Перебор — for (UCompositingElementOutput* Output : GetInternalOutputsList())
1275     Если (Output && Output->IsPassEnabled())
1277       Вызывает Output->RelayOutput(ElementRenderResult, PostProcessProxy, SharedTargetPool)
```

<a id="sym-128264"></a>

## ACompositingElement::EndFrameForAllPasses

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1283 · function

```
void ACompositingElement::EndFrameForAllPasses()
```

AST · строки 1283–1288

```
1285 Вызывает CompositingElement_Impl::EndFrameForPasses(GetInternalInputsList())
1286 Вызывает CompositingElement_Impl::EndFrameForPasses(GetInternalTransformsList())
1287 Вызывает CompositingElement_Impl::EndFrameForPasses(GetInternalOutputsList())
```

<a id="sym-128265"></a>

## ACompositingElement::UpdateFinalRenderResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1290 · function

```
void ACompositingElement::UpdateFinalRenderResult(UTexture * RenderResult)
```

AST · строки 1290–1300

```
1292 Если (RenderResult != nullptr)
1294   Если (CompositingTarget)
1296     Вызывает CompositingTarget->SetDisplayTexture(RenderResult)
1298   Вызывает PassResultsTable.SetMostRecentResult(RenderResult)
```

<a id="sym-128266"></a>

## ACompositingElement::GetRenderTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1302 · function

```
const FSharedTargetPoolPtr & ACompositingElement::GetRenderTargetPool()
```

Границы Ctags · строки 1302–1316

```
1304 Если (!RenderTargetPool.IsValid())
1306   Если (bUseSharedTargetPool)
1308     Записывает в RenderTargetPool значение FCompElementRenderTargetPool::GetSharedInstance()
1310   Иначе
1312     Записывает в RenderTargetPool значение MakeShareable(new FCompElementRenderTargetPool(this))
1315 Возвращает RenderTargetPool
```

<a id="sym-128267"></a>

## ACompositingElement::RegisterTaggedPassResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1318 · function

```
void ACompositingElement::RegisterTaggedPassResult(FName ReferenceName,UTexture * PassResult,ETargetUsageFlags UsageFlags)
```

AST · строки 1318–1342

```
1320 Если (!ReferenceName.IsNone())
1322   Объявляет — int32 UsageMask = (int32)UsageFlags;
1323   Если (UsageFlags == ETargetUsageFlags::USAGE_None && RenderTargetPool.IsValid())
1325     Записывает в UsageMask значение RenderTargetPool->FindAssignedUsageTags(Cast<UTextureRenderTarget2D>(PassResult))
1328   Если (!!(PassResultsTable.FindUsageTags(ReferenceName) & (int32)ETargetUsageFlags::USAGE_Persistent))
1330     Объявляет — UTexture* PreExistingResult = nullptr;
1331     Вызывает PassResultsTable.FindNamedPassResult(ReferenceName, /*bSearchLinkedTables =*/false, PreExistingResult)
1332     Вызывает UE_CLOGF(PreExistingResult != PassResult, Composure, Error, "Attempting to register a pass result over a pre-existing persistent one. Blocking this action (release the persistent target first).")
1334   Иначе
1336     Вызывает PassResultsTable.RegisterPassResult(ReferenceName, PassResult, UsageMask)
1340 Вызывает OnTransformPassRendered.Broadcast(this, PassResult, ReferenceName)
1341 Вызывает OnTransformPassRendered_BP.Broadcast(this, PassResult, ReferenceName)
```

<a id="sym-128268"></a>

## ACompositingElement::ResetResultsLookupTable

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1344 · function

```
void ACompositingElement::ResetResultsLookupTable(bool bKeepPassResults)
```

AST · строки 1344–1360

```
1346 Если (!bKeepPassResults)
1348   Вызывает PassResultsTable.Empty(FreezeFrameMask | (int32)ETargetUsageFlags::USAGE_Persistent)
1351 Вызывает PassResultsTable.ClearLinkedSearchTables()
1353 Перебор — for (ACompositingElement* Child : ChildLayers)
1355   Если (Child)
1357     Вызывает PassResultsTable.LinkNestedSearchTable(Child->GetCompElementName(), &Child->PassResultsTable)
```

<a id="sym-128269"></a>

## ACompositingElement::IncIntermediateTrackingTag

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1362 · function

```
void ACompositingElement::IncIntermediateTrackingTag()
```

AST · строки 1362–1373

```
1364 Объявляет — static const ETargetUsageFlags IntermediateTagMask = ETargetUsageFlags::USAGE_Intermediate0 | ETargetUsageFlags::USAGE_Intermediate1;
1365 Записывает в NextIntermediateTrackingTag значение (~NextIntermediateTrackingTag) & IntermediateTagMask
1367 Вызывает PassResultsTable.ClearTaggedEntries((int32)NextIntermediateTrackingTag)
1369 Если (RenderTargetPool.IsValid())
1371   Вызывает RenderTargetPool->ReleaseTaggedTargets((int32)NextIntermediateTrackingTag, this)
```

<a id="sym-128270"></a>

## ACompositingElement::SetAutoRunChildrenAndSelf

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElement.cpp, строка 1376 · function

```
void ACompositingElement::SetAutoRunChildrenAndSelf(bool bAutoRunChildAndSelf)
```

AST · строки 1376–1390

```
1378 Объявляет — TArray<ACompositingElement*> FoundChildren = GetChildElements();
1379 Перебор — for (ACompositingElement* Child : FoundChildren)
1381   Если (Child)
1383     Вызывает Child->SetAutoRunChildrenAndSelf(bAutoRunChildAndSelf)
1388 Вызывает SetAutoRun(bAutoRunChildAndSelf)
1389 Записывает в bAutoRunChildElementsAndSelf значение bAutoRunChildAndSelf
```

<a id="sym-128271"></a>

## ElementRenderTargetPool_Impl::LogSharedTargetCount

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 10 · function

```
void ElementRenderTargetPool_Impl::LogSharedTargetCount(FOutputDevice & OutputDevice)
```

AST · строки 10–14

```
12 Объявляет — FSharedTargetPoolRef SharedTargetPool = FCompElementRenderTargetPool::GetSharedInstance();
13 Вызывает OutputDevice.Logf(TEXT("Number of compositing render targets currently in use: %d"), SharedTargetPool->GetTargetCount())
```

<a id="sym-128272"></a>

## FCompElementRenderTargetPool::GetSharedInstance

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 54 · function

```
FSharedTargetPoolRef FCompElementRenderTargetPool::GetSharedInstance()
```

AST · строки 54–66

```
56 Если (SharedInstance.IsValid())
58   Возвращает SharedInstance.Pin().ToSharedRef()
60 Иначе
62   Объявляет — FSharedTargetPoolRef NewPool = MakeShareable(new FCompElementRenderTargetPool(/*Outer =*/GetTransientPackage()));
63   Записывает в SharedInstance значение NewPool
64   Возвращает NewPool
```

<a id="sym-128273"></a>

## FCompElementRenderTargetPool::FCompElementRenderTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 69 · function

```
FCompElementRenderTargetPool::FCompElementRenderTargetPool(UObject * Outer)
```

AST · строки 69–71

```
70 Инициализирует — : PoolOwner(Outer)
71 Пустое тело функции.
```

<a id="sym-128274"></a>

## FCompElementRenderTargetPool::~FCompElementRenderTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 74 · function

```
FCompElementRenderTargetPool::~FCompElementRenderTargetPool()
```

Передаёт управление FlushAllTargets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FlushAllTargets()
```

<a id="sym-128275"></a>

## FCompElementRenderTargetPool::AssignTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 80 · function

```
UTextureRenderTarget2D * FCompElementRenderTargetPool::AssignTarget(UObject * Owner,FIntPoint Dimensions,ETextureRenderTargetFormat Format,const int32 UsageTags)
```

AST · строки 80–146

```
82 Объявляет — UTextureRenderTarget2D* AssignedTarget = nullptr;
84 Объявляет — int32 MaxResolution = static_cast<int32>(GetMax2DTextureDimension());
86 Объявляет — bool bMaxSizeExceededWarning = false;
89 Если (Dimensions.GetMax() > MaxResolution)
91   Объявляет — float Scale = 1.0f;
92   Если (Dimensions.X >= Dimensions.Y)
94     Записывает в Scale значение MaxResolution / static_cast<float>(Dimensions.X)
96   Иначе
98     Записывает в Scale значение MaxResolution / static_cast<float>(Dimensions.Y)
100   Записывает в Dimensions.X значение static_cast<int32>(Scale * Dimensions.X)
101   Записывает в Dimensions.Y значение static_cast<int32>(Scale * Dimensions.Y)
103   Записывает в bMaxSizeExceededWarning значение true
106 Объявляет — FRenderTargetDesc TargetDesc = { Dimensions, Format };
107 Объявляет — FPooledTarget* PooledTargetPtr = RenderTargetPool.Find(TargetDesc);
109 Если (PooledTargetPtr)
111   Если (ensure(CVarRenderTargetLimit.GetValueOnGameThread() <= 0 || AssignedTargets.Num() < CVarRenderTargetLimit.GetValueOnGameThread()))
113     Записывает в AssignedTarget значение *PooledTargetPtr
114     Вызывает RenderTargetPool.RemoveSingle(TargetDesc, AssignedTarget)
117 Иначе
117   Если (Dimensions.X > 0 && Dimensions.Y > 0)
119     Если (ensure(CVarRenderTargetLimit.GetValueOnGameThread() <= 0 || GetTargetCount() < CVarRenderTargetLimit.GetValueOnGameThread()))
121       Вызывает ensureAlways(!CVarBreakOnTargetAlloc.GetValueOnGameThread())
123       Если (bMaxSizeExceededWarning)
125         Вызывает UE_LOGF(Composure, Warning, "Requested texture exceeds the maximum allowed dimensions, resized to: %dx%d", Dimensions.X, Dimensions.Y)
129       Объявляет — UObject* Outer = ensure(PoolOwner.IsValid()) ? PoolOwner.Get() : GetTransientPackage();
131       Объявляет — UTextureRenderTarget2D* NewRenderTarget2D = NewObject<UTextureRenderTarget2D>(Outer);
133       Записывает в NewRenderTarget2D->RenderTargetFormat значение Format
134       Вызывает NewRenderTarget2D->InitAutoFormat(Dimensions.X, Dimensions.Y)
135       Вызывает NewRenderTarget2D->UpdateResourceImmediate(true)
137       Записывает в AssignedTarget значение NewRenderTarget2D
141 Если (AssignedTarget)
143   Вызывает AssignedTargets.Add(AssignedTarget, FTargetAssignee(Owner, UsageTags))
145 Возвращает AssignedTarget
```

<a id="sym-128276"></a>

## FCompElementRenderTargetPool::ReleaseTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 149 · function

```
bool FCompElementRenderTargetPool::ReleaseTarget(UTextureRenderTarget2D * RenderTarget)
```

AST · строки 149–164

```
151 Объявляет — bool bSuccess = false;
152 Если (AssignedTargets.Remove(RenderTarget) > 0)
154   Объявляет — FRenderTargetDesc TargetDesc = { FIntPoint(RenderTarget->SizeX, RenderTarget->SizeY), RenderTarget->RenderTargetFormat };
155   Вызывает RenderTargetPool.Add(TargetDesc, RenderTarget)
157   Записывает в bSuccess значение true
159 Иначе
161   Вызывает UE_LOGF(Composure, Warning, "Attempting to release a render target that doesn't belong to this pool - possible leak?")
163 Возвращает bSuccess
```

<a id="sym-128277"></a>

## FCompElementRenderTargetPool::ReleaseAssignedTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 167 · function

```
void FCompElementRenderTargetPool::ReleaseAssignedTargets(UObject * Owner,const int32 KeepTags)
```

AST · строки 167–188

```
169 Объявляет — TArray<UTextureRenderTarget2D*> TargetsToRelease;
170 Вызывает TargetsToRelease.Reserve(AssignedTargets.Num())
172 Перебор — for (auto& AssignedTarget : AssignedTargets)
174   Если ((AssignedTarget.Value.UsageTags & KeepTags) != 0x00)
176     Переходит к следующей итерации — continue;
178   Иначе
178     Если (!AssignedTarget.Value.Assignee.IsValid() || AssignedTarget.Value.Assignee == Owner)
180       Вызывает TargetsToRelease.Add(AssignedTarget.Key)
184 Перебор — for (UTextureRenderTarget2D* Target : TargetsToRelease)
186   Вызывает ReleaseTarget(Target)
```

<a id="sym-128278"></a>

## FCompElementRenderTargetPool::ReleaseTaggedTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 191 · function

```
void FCompElementRenderTargetPool::ReleaseTaggedTargets(const int32 TargetTags,UObject * Owner)
```

AST · строки 191–209

```
193 Объявляет — TArray<UTextureRenderTarget2D*> TargetsToRelease;
194 Вызывает TargetsToRelease.Reserve(AssignedTargets.Num())
196 Цикл — for (auto TargetIt = AssignedTargets.CreateIterator(); TargetIt; ++TargetIt)
198   Если ((!Owner || Owner == TargetIt.Value().Assignee) && (TargetIt.Value().UsageTags & TargetTags) != 0x00)
201     Вызывает TargetsToRelease.Add(TargetIt.Key())
205 Перебор — for (UTextureRenderTarget2D* Target : TargetsToRelease)
207   Вызывает ReleaseTarget(Target)
```

<a id="sym-128279"></a>

## FCompElementRenderTargetPool::FindAssignedUsageTags

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 212 · function

```
int32 FCompElementRenderTargetPool::FindAssignedUsageTags(UTextureRenderTarget2D * Target)
```

AST · строки 212–220

```
214 Объявляет — int32 AssignedUsageTags = 0x00;
215 Если (FTargetAssignee* Asignee = AssignedTargets.Find(Target))
217   Записывает в AssignedUsageTags значение Asignee->UsageTags
219 Возвращает AssignedUsageTags
```

<a id="sym-128280"></a>

## FCompElementRenderTargetPool::GetTargetCount

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 223 · function

```
int32 FCompElementRenderTargetPool::GetTargetCount() const
```

AST · строки 223–226

```
225 Возвращает AssignedTargets.Num() + RenderTargetPool.Num()
```

<a id="sym-128281"></a>

## FCompElementRenderTargetPool::AddReferencedObjects

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 229 · function

```
void FCompElementRenderTargetPool::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 229–237

```
231 Вызывает Collector.AddReferencedObjects(AssignedTargets)
233 Перебор — for (auto& PooledTarget : RenderTargetPool)
235   Вызывает Collector.AddReferencedObject(PooledTarget.Value.TextureTarget)
```

<a id="sym-128282"></a>

## FCompElementRenderTargetPool::Tick

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 241 · function

```
void FCompElementRenderTargetPool::Tick(float)
```

AST · строки 241–259

```
243 Вызывает ReleaseAssignedTargets(/*Owner =*/nullptr)
248 Если (CVarAutoFlushUnusedTargets.GetValueOnGameThread() > 0)
250   Вызывает FlushStaleTargets()
253 Цикл — for (auto TargetIt = RenderTargetPool.CreateIterator(); TargetIt; ++TargetIt)
255   Операция — ++TargetIt->Value.StaleFrameCount
258 Вызывает ensure(CVarRenderTargetLimit.GetValueOnGameThread() <= 0 || CVarRenderTargetLimit.GetValueOnGameThread() >= GetTargetCount())
```

<a id="sym-128283"></a>

## FCompElementRenderTargetPool::IsTickable

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 262 · function

```
bool FCompElementRenderTargetPool::IsTickable() const
```

AST · строки 262–265

```
264 Возвращает RenderTargetPool.Num() > 0
```

<a id="sym-128284"></a>

## FCompElementRenderTargetPool::GetStatId

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 268 · function

```
TStatId FCompElementRenderTargetPool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCompElementRenderTargetPool, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCompElementRenderTargetPool, STATGROUP_Tickables)
```

<a id="sym-128285"></a>

## FCompElementRenderTargetPool::FlushUnusedTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 275 · function

```
void FCompElementRenderTargetPool::FlushUnusedTargetPool()
```

AST · строки 275–285

```
277 Вызывает ReleaseAssignedTargets(/*Owner =*/nullptr)
279 Перебор — for (auto& PooledTarget : RenderTargetPool)
281   Вызывает ensureAlways(CVarBreakOnTargetFlush.GetValueOnGameThread() == 0)
282   Вызывает UKismetRenderingLibrary::ReleaseRenderTarget2D(PooledTarget.Value)
284 Вызывает RenderTargetPool.Empty()
```

<a id="sym-128286"></a>

## FCompElementRenderTargetPool::ForceRePoolAllTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 288 · function

```
void FCompElementRenderTargetPool::ForceRePoolAllTargets()
```

AST · строки 288–296

```
290 Перебор — for (auto& Target : AssignedTargets)
292   Объявляет — FRenderTargetDesc TargetDesc = { FIntPoint(Target.Key->SizeX, Target.Key->SizeY), Target.Key->RenderTargetFormat };
293   Вызывает RenderTargetPool.Add(TargetDesc, Target.Key.Get())
295 Вызывает AssignedTargets.Empty()
```

<a id="sym-128287"></a>

## FCompElementRenderTargetPool::FlushAllTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 299 · function

```
void FCompElementRenderTargetPool::FlushAllTargets()
```

AST · строки 299–303

```
301 Вызывает ForceRePoolAllTargets()
302 Вызывает FlushUnusedTargetPool()
```

<a id="sym-128288"></a>

## FCompElementRenderTargetPool::FlushStaleTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 307 · function

```
void FCompElementRenderTargetPool::FlushStaleTargets()
```

AST · строки 307–318

```
309 Цикл — for (auto TargetIt = RenderTargetPool.CreateIterator(); TargetIt; ++TargetIt)
311   Если (TargetIt->Value.StaleFrameCount >= CVarAutoFlushUnusedTargets.GetValueOnGameThread())
313     Вызывает ensureAlways(CVarBreakOnTargetFlush.GetValueOnGameThread() == 0)
314     Вызывает UKismetRenderingLibrary::ReleaseRenderTarget2D(TargetIt->Value)
315     Вызывает TargetIt.RemoveCurrent()
```

<a id="sym-128289"></a>

## FInheritedTargetPool::FInheritedTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 327 · function

```
FInheritedTargetPool::FInheritedTargetPool(UObject * InOwner,FIntPoint InNativeResolution,ETextureRenderTargetFormat InNativeFormat,const FSharedTargetPoolPtr & InInheritedPool,int32 InUsageTags)
```

AST · строки 327–333

```
328 Инициализирует — : InheritedPool(InInheritedPool) , Owner(InOwner) , UsageTags(InUsageTags) , NativeTargetResolution(InNativeResolution) , NativeTargetFormat(InNativeFormat)
333 Пустое тело функции.
```

<a id="sym-128290"></a>

## FInheritedTargetPool::FInheritedTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 336 · function

```
FInheritedTargetPool::FInheritedTargetPool(FInheritedTargetPool & Other,FIntPoint NewTargetResolution,ETextureRenderTargetFormat NewTargetFormat)
```

AST · строки 336–342

```
337 Инициализирует — : InheritedPool(Other.InheritedPool) , Owner(Other.Owner) , UsageTags(Other.UsageTags) , NativeTargetResolution(NewTargetResolution) , NativeTargetFormat(NewTargetFormat)
342 Пустое тело функции.
```

<a id="sym-128291"></a>

## FInheritedTargetPool::IsValid

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 345 · function

```
bool FInheritedTargetPool::IsValid() const
```

AST · строки 345–348

```
347 Возвращает Owner.IsValid() && InheritedPool.IsValid()
```

<a id="sym-128292"></a>

## FInheritedTargetPool::Reset

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 351 · function

```
void FInheritedTargetPool::Reset()
```

AST · строки 351–355

```
353 Вызывает Owner.Reset()
354 Вызывает InheritedPool.Reset()
```

<a id="sym-128293"></a>

## FInheritedTargetPool::RequestRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 358 · function

```
UTextureRenderTarget2D * FInheritedTargetPool::RequestRenderTarget(float RenderScale)
```

AST · строки 358–362

```
360 Объявляет — FVector2D ScaledDimensions = FVector2D(NativeTargetResolution) * RenderScale;
361 Возвращает RequestRenderTarget(FIntPoint(ScaledDimensions.X, ScaledDimensions.Y), NativeTargetFormat)
```

<a id="sym-128294"></a>

## FInheritedTargetPool::RequestRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 365 · function

```
UTextureRenderTarget2D * FInheritedTargetPool::RequestRenderTarget(FIntPoint Dimensions,ETextureRenderTargetFormat Format)
```

AST · строки 365–372

```
367 Если (IsValid())
369   Возвращает InheritedPool.Pin()->AssignTarget(Owner.Get(), Dimensions, Format, UsageTags)
371 Возвращает nullptr
```

<a id="sym-128295"></a>

## FInheritedTargetPool::ReleaseRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 375 · function

```
bool FInheritedTargetPool::ReleaseRenderTarget(UTextureRenderTarget2D * UsedTarget)
```

AST · строки 375–382

```
377 Если (InheritedPool.IsValid())
379   Возвращает InheritedPool.Pin()->ReleaseTarget(UsedTarget)
381 Возвращает false
```

<a id="sym-128296"></a>

## FScopedTargetPoolTagAddendum::FScopedTargetPoolTagAddendum

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 385 · function

```
FScopedTargetPoolTagAddendum::FScopedTargetPoolTagAddendum(int32 NewTags,FInheritedTargetPool & InTargetPool)
```

AST · строки 385–390

```
386 Инициализирует — : TargetPool(InTargetPool) , TagsToRestore(InTargetPool.UsageTags)
389 Обновляет InTargetPool.UsageTags операцией |= с NewTags
```

<a id="sym-128297"></a>

## FScopedTargetPoolTagAddendum::~FScopedTargetPoolTagAddendum

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.cpp, строка 393 · function

```
FScopedTargetPoolTagAddendum::~FScopedTargetPoolTagAddendum()
```

Выполняет присваивание TargetPool.UsageTags из TagsToRestore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 393–396

```
395 Записывает в TargetPool.UsageTags значение TagsToRestore
```

<a id="sym-128298"></a>

## FCompElementRenderTargetPool::GetSharedInstance

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 29 · prototype

```
FSharedTargetPoolRef FCompElementRenderTargetPool::GetSharedInstance()
```

[Разбор связанной реализации](symbols-0129.md#sym-128272)

<a id="sym-128299"></a>

## FCompElementRenderTargetPool::FCompElementRenderTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 32 · prototype

```
FCompElementRenderTargetPool::FCompElementRenderTargetPool(UObject * Outer)
```

[Разбор связанной реализации](symbols-0129.md#sym-128273)

<a id="sym-128300"></a>

## FCompElementRenderTargetPool::~FCompElementRenderTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 33 · prototype

```
FCompElementRenderTargetPool::~FCompElementRenderTargetPool()
```

[Разбор связанной реализации](symbols-0129.md#sym-128274)

<a id="sym-128301"></a>

## FCompElementRenderTargetPool::AssignTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 37 · prototype

```
UTextureRenderTarget2D * FCompElementRenderTargetPool::AssignTarget(UObject * Owner,FIntPoint Dimensions,ETextureRenderTargetFormat Format,const int32 UsageTags=0x00)
```

[Разбор связанной реализации](symbols-0129.md#sym-128275)

Комментарий исходника

```
Finds a matching render target from the pool, allocates a new one if one doesn't exist. Persists for the Owner object, until released.
```

<a id="sym-128302"></a>

## FCompElementRenderTargetPool::ReleaseTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 40 · prototype

```
bool FCompElementRenderTargetPool::ReleaseTarget(UTextureRenderTarget2D * Target)
```

[Разбор связанной реализации](symbols-0129.md#sym-128276)

Комментарий исходника

```
Returns a specified target to the pool. Assumes the assigned Owner is the one releasing (and taking care of any dangling refs).
```

<a id="sym-128303"></a>

## FCompElementRenderTargetPool::ReleaseAssignedTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 43 · prototype

```
void FCompElementRenderTargetPool::ReleaseAssignedTargets(UObject * Owner,const int32 KeepTags=0x00)
```

[Разбор связанной реализации](symbols-0129.md#sym-128277)

Комментарий исходника

```
Returns all targets assigned to the specified Owner, back to the pool. Items in the optional RetainList will be kept.
```

<a id="sym-128304"></a>

## FCompElementRenderTargetPool::ReleaseTaggedTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 44 · prototype

```
void FCompElementRenderTargetPool::ReleaseTaggedTargets(const int32 TargetTags,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0129.md#sym-128278)

<a id="sym-128305"></a>

## FCompElementRenderTargetPool::FindAssignedUsageTags

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 47 · prototype

```
int32 FCompElementRenderTargetPool::FindAssignedUsageTags(UTextureRenderTarget2D * Target)
```

[Разбор связанной реализации](symbols-0129.md#sym-128279)

<a id="sym-128306"></a>

## FCompElementRenderTargetPool::GetTargetCount

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 50 · prototype

```
int32 FCompElementRenderTargetPool::GetTargetCount() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128280)

<a id="sym-128307"></a>

## FCompElementRenderTargetPool::AddReferencedObjects

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 54 · prototype

```
void FCompElementRenderTargetPool::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0129.md#sym-128281)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-128308"></a>

## FCompElementRenderTargetPool::GetReferencerName

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 55 · function

```
FString FCompElementRenderTargetPool::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCompElementRenderTargetPool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает TEXT("FCompElementRenderTargetPool")
```

<a id="sym-128309"></a>

## FCompElementRenderTargetPool::Tick

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 63 · prototype

```
void FCompElementRenderTargetPool::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0129.md#sym-128282)

<a id="sym-128310"></a>

## FCompElementRenderTargetPool::IsTickable

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 64 · prototype

```
bool FCompElementRenderTargetPool::IsTickable() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128283)

<a id="sym-128311"></a>

## FCompElementRenderTargetPool::GetStatId

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 65 · prototype

```
TStatId FCompElementRenderTargetPool::GetStatId() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128284)

<a id="sym-128312"></a>

## FCompElementRenderTargetPool::FlushUnusedTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 70 · prototype

```
void FCompElementRenderTargetPool::FlushUnusedTargetPool()
```

[Разбор связанной реализации](symbols-0129.md#sym-128285)

<a id="sym-128313"></a>

## FCompElementRenderTargetPool::ForceRePoolAllTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 71 · prototype

```
void FCompElementRenderTargetPool::ForceRePoolAllTargets()
```

[Разбор связанной реализации](symbols-0129.md#sym-128286)

<a id="sym-128314"></a>

## FCompElementRenderTargetPool::FlushAllTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 72 · prototype

```
void FCompElementRenderTargetPool::FlushAllTargets()
```

[Разбор связанной реализации](symbols-0129.md#sym-128287)

<a id="sym-128315"></a>

## FCompElementRenderTargetPool::FlushStaleTargets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 75 · prototype

```
void FCompElementRenderTargetPool::FlushStaleTargets()
```

[Разбор связанной реализации](symbols-0129.md#sym-128288)

<a id="sym-128316"></a>

## FCompElementRenderTargetPool::FRenderTargetDesc::operator ==

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 88 · function

```
bool FCompElementRenderTargetPool::FRenderTargetDesc::operator ==(const FRenderTargetDesc & Rhs) const
```

AST · строки 88–88

```
88 Возвращает Dimensions == Rhs.Dimensions && Format == Rhs.Format
```

<a id="sym-128317"></a>

## FCompElementRenderTargetPool::GetTypeHash

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 89 · function

```
uint32 FCompElementRenderTargetPool::GetTypeHash(const FRenderTargetDesc & InTargetDesc)
```

AST · строки 89–89

```
89 Возвращает HashCombine(GetTypeHash(InTargetDesc.Dimensions), GetTypeHash(InTargetDesc.Format))
```

<a id="sym-128318"></a>

## FCompElementRenderTargetPool::FPooledTarget::FPooledTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 93 · function

```
FCompElementRenderTargetPool::FPooledTarget::FPooledTarget(UTextureRenderTarget2D * InTextureTarget)
```

AST · строки 93–95

```
94 Инициализирует — : TextureTarget(InTextureTarget)
95 Пустое тело функции.
```

<a id="sym-128319"></a>

## FCompElementRenderTargetPool::FPooledTarget::operator UTextureRenderTarget2D*

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 97 · function

```
FCompElementRenderTargetPool::FPooledTarget::operator UTextureRenderTarget2D*()
```

Границы Ctags · строки 97–97

```
97 Возвращает TextureTarget
```

<a id="sym-128320"></a>

## FCompElementRenderTargetPool::FPooledTarget::operator ==

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 98 · function

```
bool FCompElementRenderTargetPool::FPooledTarget::operator ==(UTextureRenderTarget2D * Rhs) const
```

Результат определяет оператор == для левого операнда TextureTarget и правого операнда Rhs.

AST · строки 98–98

```
98 Возвращает TextureTarget == Rhs
```

<a id="sym-128321"></a>

## FCompElementRenderTargetPool::operator ==

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 99 · function

```
bool FCompElementRenderTargetPool::operator ==(UTextureRenderTarget2D * Lhs,const FPooledTarget & Rhs)
```

Результат определяет оператор == для левого операнда Lhs и правого операнда Rhs.TextureTarget.

AST · строки 99–99

```
99 Возвращает Lhs == Rhs.TextureTarget
```

<a id="sym-128322"></a>

## FCompElementRenderTargetPool::FTargetAssignee::FTargetAssignee

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompElementRenderTargetPool.h, строка 110 · function

```
FCompElementRenderTargetPool::FTargetAssignee::FTargetAssignee(UObject * AssigneeObj,int32 InUsageTags)
```

AST · строки 110–111

```
111 Инициализирует — : Assignee(AssigneeObj), UsageTags(InUsageTags)
111 Пустое тело функции.
```

<a id="sym-128323"></a>

## UCompositingMediaInput::UCompositingMediaInput

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 21 · function

```
UCompositingMediaInput::UCompositingMediaInput()
```

AST · строки 21–32

```
23 Вызывает COMPOSURE_GET_MATERIAL(MaterialInterface, DefaultMaterial, "Media/", "M_VideoPlateDefault")
24 Вызывает COMPOSURE_GET_MATERIAL(MaterialInterface, DefaultTestPlateMaterial, "Media/", "M_StaticVideoPlateDebug")
26 Записывает в MediaTransformMaterial.Material значение DefaultMaterial
28 Объявляет — FNamedCompMaterialParam& AddedParamMapping = MediaTransformMaterial.RequiredMaterialParams.Add(CompositingMediaInput_Impl::MediaInputKeyName, CompositingMediaInput_Impl::DefaultInputParamName);
29 Ветка препроцессора — #if WITH_EDITOR
30   Записывает в AddedParamMapping.ParamType значение EParamType::MediaTextureParam
```

<a id="sym-128324"></a>

## UCompositingMediaInput::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 34 · function

```
void UCompositingMediaInput::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–49

```
36 Вызывает Super::PostInitProperties()
```

<a id="sym-128325"></a>

## UCompositingMediaInput::GenerateInput_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 51 · function

```
UTexture * UCompositingMediaInput::GenerateInput_Implementation()
```

AST · строки 51–115

```
53 Объявляет — UTexture* MediaTexture = GetMediaTexture();
54 Объявляет — UTexture* Result = MediaTexture;
55 Объявляет — UMaterialInterface* FallbackMaterial = DefaultMaterial;
57 Объявляет — const bool bUseDebugImage = (!MediaTexture && MediaTransformMaterial.Material == DefaultMaterial);
58 Если (bUseDebugImage)
60   Объявляет — const UComposureGameSettings* ConfigSettings = GetDefault<UComposureGameSettings>();
61   Записывает в Result значение Cast<UTexture>(ConfigSettings->StaticVideoPlateDebugImage.TryLoad())
63   Записывает в FallbackMaterial значение DefaultTestPlateMaterial
66 Объявляет — const bool bUseFallbackMat = bUseDebugImage || MediaTransformMaterial.Material == nullptr;
67 Если (bUseFallbackMat)
69   Если (!FallbackMID || FallbackMID->Parent != FallbackMaterial)
71     Записывает в FallbackMID значение UMaterialInstanceDynamic::Create(FallbackMaterial, this)
73   Вызывает FallbackMID->SetTextureParameterValue(CompositingMediaInput_Impl::DefaultInputParamName, Result)
76   Объявляет — UTextureRenderTarget2D* TransformTarget = RequestNativelyFormattedTarget();
77   Вызывает FCompositingElementPassUtils::RenderMaterialToRenderTarget(/*WorldContext =*/this, FallbackMID, TransformTarget)
78   Записывает в Result значение TransformTarget
80 Иначе
80   Если (MediaTransformMaterial.ApplyParamOverrides(/*TextureLookupTable =*/nullptr))
82     Объявляет — const FName InputParamName = MediaTransformMaterial.RequiredMaterialParams.FindChecked(CompositingMediaInput_Impl::MediaInputKeyName);
83     Вызывает MediaTransformMaterial.SetMaterialParam(InputParamName, Result)
85     Объявляет — UTextureRenderTarget2D* TransformTarget = RequestNativelyFormattedTarget();
86     Вызывает MediaTransformMaterial.RenderToRenderTarget(/*WorldContext =*/this, TransformTarget)
88     Записывает в Result значение TransformTarget
114 Возвращает Result
```

<a id="sym-128326"></a>

## UMediaTextureCompositingInput::UMediaTextureCompositingInput

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 137 · function

```
UMediaTextureCompositingInput::UMediaTextureCompositingInput()
```

Выполняет присваивание bIntermediate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–141

```
140 Записывает в bIntermediate значение false
```

<a id="sym-128327"></a>

## UMediaTextureCompositingInput::GetMediaTexture

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 143 · function

```
UTexture * UMediaTextureCompositingInput::GetMediaTexture() const
```

AST · строки 143–146

```
145 Возвращает MediaSource
```

<a id="sym-128328"></a>

## UCompositingInputInterface::UCompositingInputInterface

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 153 · function

```
UCompositingInputInterface::UCompositingInputInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 153–155

```
154 Инициализирует — : Super(ObjectInitializer)
155 Пустое тело функции.
```

<a id="sym-128329"></a>

## UCompositingInputInterfaceProxy::OnFrameBegin_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 157 · function

```
void UCompositingInputInterfaceProxy::OnFrameBegin_Implementation(bool bCameraCutThisFrame)
```

AST · строки 157–164

```
159 Объявляет — UObject* BoundObject = CompositingInput.GetObject();
160 Если (BoundObject && BoundObject->GetClass()->ImplementsInterface(UCompositingInputInterface::StaticClass()))
162   Вызывает ICompositingInputInterface::Execute_OnFrameBegin(BoundObject, this, bCameraCutThisFrame)
```

<a id="sym-128330"></a>

## UCompositingInputInterfaceProxy::GenerateInput_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 166 · function

```
UTexture * UCompositingInputInterfaceProxy::GenerateInput_Implementation()
```

AST · строки 166–179

```
168 Объявляет — UObject* BoundObject = CompositingInput.GetObject();
169 Если (BoundObject && BoundObject->GetClass()->ImplementsInterface(UCompositingInputInterface::StaticClass()))
171   Объявляет — UTexture* RenderResult = ICompositingInputInterface::Execute_GenerateInput(BoundObject, this);
172   Возвращает RenderResult
174 Иначе
176   Вызывает UE_LOGF(Composure, Warning, "Missing composure proxy interface object - inoperable input.")
178 Возвращает nullptr
```

<a id="sym-128331"></a>

## UCompositingInputInterfaceProxy::OnFrameEnd_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementInputs.cpp, строка 181 · function

```
void UCompositingInputInterfaceProxy::OnFrameEnd_Implementation()
```

AST · строки 181–188

```
183 Объявляет — UObject* BoundObject = CompositingInput.GetObject();
184 Если (BoundObject && BoundObject->GetClass()->ImplementsInterface(UCompositingInputInterface::StaticClass()))
186   Вызывает ICompositingInputInterface::Execute_OnFrameEnd(BoundObject, this)
```

<a id="sym-128332"></a>

## UColorConverterOutputPass::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 10 · function

```
void UColorConverterOutputPass::PostInitProperties()
```

AST · строки 10–18

```
12 Вызывает Super::PostInitProperties()
14 Если (ColorConverter == nullptr && !HasAnyFlags(RF_ClassDefaultObject) && DefaultConverterClass)
16   Записывает в ColorConverter значение FCompositingElementPassUtils::NewInstancedSubObj<UCompositingElementTransform>(/*Outer =*/this, DefaultConverterClass)
```

<a id="sym-128333"></a>

## UColorConverterOutputPass::OnFrameBegin_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 20 · function

```
void UColorConverterOutputPass::OnFrameBegin_Implementation(bool bCameraCutThisFrame)
```

AST · строки 20–24

```
22 Вызывает Super::OnFrameBegin_Implementation(bCameraCutThisFrame)
23 Вызывает InternalReset()
```

<a id="sym-128334"></a>

## UColorConverterOutputPass::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 26 · function

```
void UColorConverterOutputPass::Reset_Implementation()
```

AST · строки 26–30

```
28 Вызывает Super::Reset_Implementation()
29 Вызывает InternalReset()
```

<a id="sym-128335"></a>

## UColorConverterOutputPass::OnDisabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 32 · function

```
void UColorConverterOutputPass::OnDisabled_Implementation()
```

AST · строки 32–36

```
34 Вызывает Super::OnDisabled_Implementation()
35 Вызывает InternalReset()
```

<a id="sym-128336"></a>

## UColorConverterOutputPass::ApplyColorTransform

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 38 · function

```
UTexture * UColorConverterOutputPass::ApplyColorTransform(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,FInheritedTargetPool & TargetPool)
```

AST · строки 38–51

```
40 Объявляет — UTexture* Result = Input;
41 Если (ColorConverter && ColorConverter->IsPassEnabled())
44   Записывает в Result значение ColorConverter->ApplyTransform(Input, /*PrePassLookupTable =*/nullptr, PostProcessProxy, /*TargetCamera =*/nullptr, TargetPool)
47 Ветка препроцессора — #if WITH_EDITOR
48   Записывает в PreviewResult значение Result
50 Возвращает Result
```

<a id="sym-128337"></a>

## UColorConverterOutputPass::ApplyColorTransform

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 53 · function

```
UTexture * UColorConverterOutputPass::ApplyColorTransform(UTexture * RenderResult,UComposurePostProcessingPassProxy * PostProcessProxy,FIntPoint TargetResolution,ETextureRenderTargetFormat TargetFormat)
```

AST · строки 53–57

```
55 Объявляет — FInheritedTargetPool OverriddenTargetPool(SharedTargetPool, TargetResolution, TargetFormat);
56 Возвращает ApplyColorTransform(RenderResult, PostProcessProxy, OverriddenTargetPool)
```

<a id="sym-128338"></a>

## UColorConverterOutputPass::ApplyColorTransform

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 59 · function

```
UTexture * UColorConverterOutputPass::ApplyColorTransform(UTexture * RenderResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

Возвращает результат ApplyColorTransform с аргументами RenderResult, PostProcessProxy, SharedTargetPool. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает ApplyColorTransform(RenderResult, PostProcessProxy, SharedTargetPool)
```

<a id="sym-128339"></a>

## UColorConverterOutputPass::InternalReset

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 64 · function

```
void UColorConverterOutputPass::InternalReset()
```

AST · строки 64–69

```
66 Ветка препроцессора — #if WITH_EDITOR
67   Записывает в PreviewResult значение nullptr
```

<a id="sym-128340"></a>

## CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::Get

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 95 · function

```
FMediaCapturePIEEventHandler * CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::Get()
```

AST · строки 95–99

```
97 Объявляет — static FMediaCapturePIEEventHandler Instance;
98 Возвращает &Instance
```

<a id="sym-128341"></a>

## CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::UE_NONCOPYABLE

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 102 · prototype

```
CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::UE_NONCOPYABLE(FMediaCapturePIEEventHandler)
```

[Одноимённые определения макроса](macros.md#macro-1969)

Комментарий исходника

```
Disallow Copying / Moving
```

<a id="sym-128342"></a>

## CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::~FMediaCapturePIEEventHandler

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 104 · function

```
CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::~FMediaCapturePIEEventHandler()
```

AST · строки 104–108

```
106 Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
107 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-128343"></a>

## CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::FMediaCapturePIEEventHandler

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 112 · function

```
CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::FMediaCapturePIEEventHandler()
```

AST · строки 112–116

```
114 Вызывает FEditorDelegates::PreBeginPIE.AddRaw(this, &FMediaCapturePIEEventHandler::OnPreBeginPIE)
115 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FMediaCapturePIEEventHandler::OnPIEEnded)
```

<a id="sym-128344"></a>

## CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::OnPreBeginPIE

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 118 · function

```
void CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::OnPreBeginPIE(const bool bIsSimulatingInEditor)
```

AST · строки 118–132

```
120 Цикл — for (TObjectIterator<UCompositingMediaCaptureOutput> MediaOutIt; MediaOutIt; ++MediaOutIt)
122   Объявляет — UCompositingMediaCaptureOutput* CompositingMediaCapture = *MediaOutIt;
123   Если (CompositingMediaCapture)
126     Если (CompositingMediaCapture->IsCapturing())
128       Вызывает CompositingOutputToEnable.Add(CompositingMediaCapture)
```

<a id="sym-128345"></a>

## CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::OnPIEEnded

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 134 · function

```
void CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::OnPIEEnded(const bool bIsSimulatingInEditor)
```

AST · строки 134–145

```
136 Перебор — for (const TWeakObjectPtr<UCompositingMediaCaptureOutput>& CachedOutput : CompositingOutputToEnable)
139   Если (UCompositingMediaCaptureOutput* Output = CachedOutput.Get())
141     Вызывает Output->SetPassEnabled(true)
144 Вызывает CompositingOutputToEnable.Empty()
```

<a id="sym-128346"></a>

## UCompositingMediaCaptureOutput::UCompositingMediaCaptureOutput

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 155 · function

```
UCompositingMediaCaptureOutput::UCompositingMediaCaptureOutput()
```

AST · строки 155–166

```
157 Записывает в DefaultConverterClass значение UCompositingTonemapPass::StaticClass()
159 Ветка препроцессора — #if WITH_EDITOR
160   Если (IsTemplate() == false)
163     Вызывает CompositingMediaCaptureOutputUtil::FMediaCapturePIEEventHandler::Get()
```

<a id="sym-128347"></a>

## UCompositingMediaCaptureOutput::IsCapturing

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 168 · function

```
bool UCompositingMediaCaptureOutput::IsCapturing() const
```

AST · строки 168–171

```
170 Возвращает bEnabled && ActiveCapture != nullptr
```

<a id="sym-128348"></a>

## UCompositingMediaCaptureOutput::PostEditChangeProperty

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 174 · function

```
void UCompositingMediaCaptureOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 174–183

```
176 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
178 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
179 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCompositingMediaCaptureOutput, CaptureOutput))
181   Вызывает StopCapture()
```

<a id="sym-128349"></a>

## UCompositingMediaCaptureOutput::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 186 · function

```
void UCompositingMediaCaptureOutput::Reset_Implementation()
```

AST · строки 186–190

```
188 Вызывает StopCapture()
189 Вызывает Super::Reset_Implementation()
```

<a id="sym-128350"></a>

## UCompositingMediaCaptureOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 192 · function

```
void UCompositingMediaCaptureOutput::RelayOutput_Implementation(UTexture * RenderResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

AST · строки 192–254

```
194 Объявляет — bool bAppliedColorConversion = false;
196 Если (RenderResult == nullptr || CaptureOutput == nullptr)
198   Вызывает StopCapture()
200 Иначе
200   Если (CaptureOutput)
202     Объявляет — ETextureRenderTargetFormat OutputFormat = ETextureRenderTargetFormat::RTF_RGB10A2;
203     Если (FCompositingElementPassUtils::GetTargetFormatFromPixelFormat(CaptureOutput->GetRequestedPixelFormat(), OutputFormat))
205       Объявляет — FIntPoint TargetSize = CaptureOutput->GetRequestedSize();
206       Если ((uint32)TargetSize.GetMax() <= GetMax2DTextureDimension() && TargetSize.GetMin() > 0)
208         Объявляет — UTextureRenderTarget2D* OutputTarget = nullptr;
209         Если (ColorConverter != nullptr)
211           Объявляет — UTexture* ColorConversionResult = ApplyColorTransform(RenderResult, PostProcessProxy, TargetSize, OutputFormat);
212           Записывает в bAppliedColorConversion значение true
214           Записывает в OutputTarget значение Cast<UTextureRenderTarget2D>(ColorConversionResult)
215           Если (OutputTarget == nullptr)
217             Записывает в OutputTarget значение RequestRenderTarget(TargetSize, OutputFormat)
218             Вызывает FCompositingElementPassUtils::CopyToTarget(/*WorldContext =*/this, RenderResult, OutputTarget)
221         Иначе
223           Записывает в OutputTarget значение RequestRenderTarget(TargetSize, OutputFormat)
224           Вызывает FCompositingElementPassUtils::CopyToTarget(/*WorldContext =*/this, RenderResult, OutputTarget)
227         Если (StartCapture(OutputTarget) && ensure(ActiveCapture))
229           Объявляет — EMediaCaptureState CaptureState = ActiveCapture->GetState();
230           Если (CaptureState == EMediaCaptureState::Capturing || CaptureState == EMediaCaptureState::Preparing)
232             Вызывает ActiveCapture->UpdateTextureRenderTarget2D(OutputTarget)
236       Иначе
238         Вызывает UE_LOGF(Composure, Warning, "Desired media capture size is too big - unable to convert the render result. Invalid Media Output?")
241     Иначе
243       Вызывает UE_LOGF(Composure, Warning, "Requested media capture format is unsupported - unable to convert the render result. Invalid Media Output?")
247 Ветка препроцессора — #if WITH_EDITOR
248   Если (!bAppliedColorConversion)
251     Записывает в PreviewResult значение ApplyColorTransform(RenderResult, PostProcessProxy)
```

<a id="sym-128351"></a>

## UCompositingMediaCaptureOutput::OnDisabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 256 · function

```
void UCompositingMediaCaptureOutput::OnDisabled_Implementation()
```

AST · строки 256–260

```
258 Вызывает StopCapture()
259 Вызывает Super::OnDisabled_Implementation()
```

<a id="sym-128352"></a>

## UCompositingMediaCaptureOutput::OnEnabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 262 · function

```
void UCompositingMediaCaptureOutput::OnEnabled_Implementation()
```

Передаёт управление Super::OnEnabled_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает Super::OnEnabled_Implementation()
```

<a id="sym-128353"></a>

## UCompositingMediaCaptureOutput::StartCapture

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 267 · function

```
bool UCompositingMediaCaptureOutput::StartCapture(UTextureRenderTarget2D * RenderTarget)
```

AST · строки 267–294

```
269 Если (ActiveCapture == nullptr && RenderTarget)
271   Если (CaptureOutput)
273     Цикл — for (TObjectIterator<UCompositingMediaCaptureOutput> MediaOutIt; MediaOutIt; ++MediaOutIt)
275       Объявляет — UCompositingMediaCaptureOutput* OtherMediaOut = *MediaOutIt;
276       Если (OtherMediaOut && !OtherMediaOut->IsTemplate() && OtherMediaOut != this)
278         Если (OtherMediaOut->CaptureOutput == CaptureOutput)
281           Вызывает OtherMediaOut->SetPassEnabled(false)
286     Записывает в ActiveCapture значение CaptureOutput->CreateMediaCapture()
287     Если (ActiveCapture)
289       Вызывает ActiveCapture->CaptureTextureRenderTarget2D(RenderTarget, FMediaCaptureOptions())
293 Возвращает (ActiveCapture != nullptr)
```

<a id="sym-128354"></a>

## UCompositingMediaCaptureOutput::StopCapture

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 296 · function

```
void UCompositingMediaCaptureOutput::StopCapture()
```

AST · строки 296–303

```
298 Если (ActiveCapture != nullptr)
300   Вызывает ActiveCapture->StopCapture(/*bAllowPendingFrameToBeProcess =*/false)
302 Записывает в ActiveCapture значение nullptr
```

<a id="sym-128355"></a>

## URenderTargetCompositingOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 310 · function

```
void URenderTargetCompositingOutput::RelayOutput_Implementation(UTexture * FinalResult,UComposurePostProcessingPassProxy *)
```

AST · строки 310–316

```
312 Если (FinalResult && RenderTarget)
314   Вызывает FCompositingElementPassUtils::CopyToTarget(/*WorldContext =*/this, FinalResult, RenderTarget)
```

<a id="sym-128356"></a>

## UEXRFileCompositingOutput::UEXRFileCompositingOutput

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 323 · function

```
UEXRFileCompositingOutput::UEXRFileCompositingOutput()
```

AST · строки 323–326

```
324 Инициализирует — : FilenameFormat(TEXT("{frame}")) , OutputFrameRate(24, 1)
326 Пустое тело функции.
```

<a id="sym-128357"></a>

## UEXRFileCompositingOutput::PostEditChangeProperty

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 329 · function

```
void UEXRFileCompositingOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 329–338

```
331 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
332 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UEXRFileCompositingOutput, OutputFrameRate))
337 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-128358"></a>

## UEXRFileCompositingOutput::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 341 · function

```
void UEXRFileCompositingOutput::Reset_Implementation()
```

AST · строки 341–345

```
343 Вызывает InternalReset()
344 Вызывает Super::Reset_Implementation()
```

<a id="sym-128359"></a>

## UEXRFileCompositingOutput::OnDisabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 347 · function

```
void UEXRFileCompositingOutput::OnDisabled_Implementation()
```

AST · строки 347–351

```
349 Вызывает InternalReset()
350 Вызывает Super::OnDisabled_Implementation()
```

<a id="sym-128360"></a>

## UEXRFileCompositingOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 353 · function

```
void UEXRFileCompositingOutput::RelayOutput_Implementation(UTexture * FinalResult,UComposurePostProcessingPassProxy *)
```

AST · строки 353–389

```
355 Если (FinalResult && !OutputDirectiory.Path.IsEmpty() && !FilenameFormat.IsEmpty())
357   Объявляет — bool bShouldCapture = false;
358   Если (FrameNumber == 0)
360     Записывает в bShouldCapture значение true
362   Иначе
364     Обновляет SecondsSinceLastCapture операцией += с FApp::GetDeltaTime()
365     Записывает в bShouldCapture значение SecondsSinceLastCapture >= OutputFrameRate.AsInterval()
368   Если (bShouldCapture)
370     Объявляет — FImageWriteOptions WriteOptions;
371     Записывает в WriteOptions.Format значение EDesiredImageFormat::EXR
372     Записывает в WriteOptions.bOverwriteFile значение true
373     Записывает в WriteOptions.bAsync значение true
374     Записывает в WriteOptions.CompressionQuality значение (int32)Compression
376     Объявляет — const FString FrameIdString = FString::Printf(TEXT("%04d"), FrameNumber);
377     Объявляет — FString Filename = FilenameFormat.Replace(TEXT("{frame}"), *FrameIdString);
379     Вызывает UImageWriteBlueprintLibrary::ExportToDisk(FinalResult, OutputDirectiory.Path / Filename, WriteOptions)
381     Операция — ++FrameNumber
382     Записывает в SecondsSinceLastCapture значение 0.0
385 Иначе
387   Вызывает InternalReset()
```

<a id="sym-128361"></a>

## UEXRFileCompositingOutput::InternalReset

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementOutputs.cpp, строка 391 · function

```
void UEXRFileCompositingOutput::InternalReset()
```

Выполняет присваивание FrameNumber из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 391–394

```
393 Записывает в FrameNumber значение 0
```

<a id="sym-128362"></a>

## FCompositingElementAssets::Get

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 14 · function

```
FCompositingElementAssets & FCompositingElementAssets::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FCompositingElementAssets Singleton;
17 Возвращает Singleton
```

<a id="sym-128363"></a>

## FCompositingElementAssets::GetCopyMID

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 20 · function

```
UMaterialInstanceDynamic * FCompositingElementAssets::GetCopyMID()
```

AST · строки 20–31

```
22 Объявляет — FCompositingElementAssets& Inst = Get();
23 Если (Inst.CopyMID == nullptr)
25   Если (UMaterialInterface* BaseMat = Cast<UMaterialInterface>(Inst.CopyMatPath.TryLoad()))
27     Записывает в Inst.CopyMID значение UMaterialInstanceDynamic::Create(BaseMat, GetTransientPackage())
30 Возвращает Inst.CopyMID
```

<a id="sym-128364"></a>

## FCompositingElementAssets::AddReferencedObjects

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 34 · function

```
void FCompositingElementAssets::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 34–40

```
36 Если (CopyMID)
38   Вызывает Collector.AddReferencedObject(CopyMID)
```

<a id="sym-128365"></a>

## FCompositingElementAssets::GetReferencerName

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 41 · function

```
FString FCompositingElementAssets::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCompositingElementAssets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("FCompositingElementAssets")
```

<a id="sym-128366"></a>

## FCompositingElementAssets::FCompositingElementAssets

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 47 · function

```
FCompositingElementAssets::FCompositingElementAssets()
```

AST · строки 47–49

```
48 Инициализирует — : CopyMatPath(TEXT("/Composure/Materials/Output/M_TextureCopy.M_TextureCopy"))
49 Пустое тело функции.
```

<a id="sym-128367"></a>

## FillOutMID_Internal

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 55 · function

```
void FillOutMID_Internal(UMaterialInterface * SrcMaterial,T & TargetMID,UObject * InOuter)
```

AST · строки 55–76

```
57 Если (SrcMaterial)
59   Если (!TargetMID || (TargetMID->Parent != SrcMaterial && SrcMaterial && TargetMID))
61     Если (UMaterialInstanceDynamic* SrcMID = Cast<UMaterialInstanceDynamic>(SrcMaterial))
63       Записывает в TargetMID значение SrcMID
65     Иначе
67       Объявляет — UObject* MIDOuter = (InOuter == nullptr) ? (TargetMID ? TargetMID->GetOuter() : SrcMaterial->GetOuter()) : InOuter;
68       Записывает в TargetMID значение UMaterialInstanceDynamic::Create(SrcMaterial, MIDOuter)
72 Иначе
74   Записывает в TargetMID значение nullptr
```

<a id="sym-128368"></a>

## FCompositingElementPassUtils::FillOutMID

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 78 · function

```
void FCompositingElementPassUtils::FillOutMID(UMaterialInterface * SrcMaterial,UMaterialInstanceDynamic * & TargetMID,UObject * InOuter)
```

Передаёт управление FillOutMID_Internal с аргументами SrcMaterial, TargetMID, InOuter. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает FillOutMID_Internal(SrcMaterial, TargetMID, InOuter)
```

<a id="sym-128369"></a>

## FCompositingElementPassUtils::FillOutMID

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 83 · function

```
void FCompositingElementPassUtils::FillOutMID(UMaterialInterface * SrcMaterial,TObjectPtr<UMaterialInstanceDynamic> & TargetMID,UObject * InOuter)
```

Передаёт управление FillOutMID_Internal с аргументами SrcMaterial, TargetMID, InOuter. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает FillOutMID_Internal(SrcMaterial, TargetMID, InOuter)
```

<a id="sym-128370"></a>

## FCompositingElementPassUtils::RenderMaterialToRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 88 · function

```
void FCompositingElementPassUtils::RenderMaterialToRenderTarget(UObject * WorldContextObj,UMaterialInterface * Material,UTextureRenderTarget2D * RenderTarget)
```

Передаёт управление UKismetRenderingLibrary::DrawMaterialToRenderTarget с аргументами WorldContextObj, RenderTarget, Material. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(WorldContextObj, RenderTarget, Material)
```

<a id="sym-128371"></a>

## FCompositingElementPassUtils::CopyToTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 93 · function

```
bool FCompositingElementPassUtils::CopyToTarget(UObject * WorldContext,UTexture * Src,UTextureRenderTarget2D * Dst)
```

AST · строки 93–103

```
95 Если (UMaterialInstanceDynamic* CopyMID = FCompositingElementAssets::GetCopyMID())
97   Вызывает CopyMID->SetTextureParameterValue(TEXT("Input"), Src)
98   Вызывает RenderMaterialToRenderTarget(WorldContext, CopyMID, Dst)
100   Возвращает true
102 Возвращает false
```

<a id="sym-128372"></a>

## FCompositingElementPassUtils::GetTargetFormatFromPixelFormat

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.cpp, строка 105 · function

```
bool FCompositingElementPassUtils::GetTargetFormatFromPixelFormat(const EPixelFormat PixelFormat,ETextureRenderTargetFormat & OutRTFormat)
```

AST · строки 105–123

```
107 Выбор ветви — switch (PixelFormat)
109   Ветка PF_G8
109     Записывает в OutRTFormat значение RTF_R8
109     Возвращает true
110   Ветка PF_R8G8
110     Записывает в OutRTFormat значение RTF_RG8
110     Возвращает true
111   Ветка PF_B8G8R8A8
111     Записывает в OutRTFormat значение RTF_RGBA8
111     Возвращает true
113   Ветка PF_R16F
113     Записывает в OutRTFormat значение RTF_R16f
113     Возвращает true
114   Ветка PF_G16R16F
114     Записывает в OutRTFormat значение RTF_RG16f
114     Возвращает true
115   Ветка PF_FloatRGBA
115     Записывает в OutRTFormat значение RTF_RGBA16f
115     Возвращает true
117   Ветка PF_R32_FLOAT
117     Записывает в OutRTFormat значение RTF_R32f
117     Возвращает true
118   Ветка PF_G32R32F
118     Записывает в OutRTFormat значение RTF_RG32f
118     Возвращает true
119   Ветка PF_A32B32G32R32F
119     Записывает в OutRTFormat значение RTF_RGBA32f
119     Возвращает true
120   Ветка PF_A2B10G10R10
120     Записывает в OutRTFormat значение RTF_RGB10A2
120     Возвращает true
122 Возвращает false
```

<a id="sym-128373"></a>

## FCompositingElementPassUtils::FillOutMID

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.h, строка 21 · prototype

```
void FCompositingElementPassUtils::FillOutMID(UMaterialInterface * SrcMaterial,UMaterialInstanceDynamic * & TargetMID,UObject * MIDOuter=nullptr)
```

[Разбор связанной реализации](symbols-0129.md#sym-128368)

<a id="sym-128374"></a>

## FCompositingElementPassUtils::FillOutMID

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.h, строка 24 · prototype

```
void FCompositingElementPassUtils::FillOutMID(UMaterialInterface * SrcMaterial,TObjectPtr<UMaterialInstanceDynamic> & TargetMID,UObject * MIDOuter=nullptr)
```

[Разбор связанной реализации](symbols-0129.md#sym-128369)

<a id="sym-128375"></a>

## FCompositingElementPassUtils::RenderMaterialToRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.h, строка 27 · prototype

```
void FCompositingElementPassUtils::RenderMaterialToRenderTarget(UObject * WorldContextObj,UMaterialInterface * Material,UTextureRenderTarget2D * RenderTarget)
```

[Разбор связанной реализации](symbols-0129.md#sym-128370)

<a id="sym-128376"></a>

## FCompositingElementPassUtils::NewInstancedSubObj

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.h, строка 31 · prototype

```
T * FCompositingElementPassUtils::NewInstancedSubObj(UObject * Outer,UClass * Class=nullptr)
```

[Разбор связанной реализации](symbols-0129.md#sym-128379)

<a id="sym-128377"></a>

## FCompositingElementPassUtils::CopyToTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.h, строка 34 · prototype

```
bool FCompositingElementPassUtils::CopyToTarget(UObject * WorldContext,UTexture * Src,UTextureRenderTarget2D * Dst)
```

[Разбор связанной реализации](symbols-0129.md#sym-128371)

<a id="sym-128378"></a>

## FCompositingElementPassUtils::GetTargetFormatFromPixelFormat

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.h, строка 37 · prototype

```
bool FCompositingElementPassUtils::GetTargetFormatFromPixelFormat(const EPixelFormat PixelFormat,ETextureRenderTargetFormat & OutRTFormat)
```

[Разбор связанной реализации](symbols-0129.md#sym-128372)

<a id="sym-128379"></a>

## FCompositingElementPassUtils::NewInstancedSubObj

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPassUtils.h, строка 46 · function

```
T * FCompositingElementPassUtils::NewInstancedSubObj(UObject * Outer,UClass * Class)
```

AST · строки 46–60

```
48 Объявляет — EObjectFlags PassObjFlags = Outer->GetMaskedFlags(RF_PropagateToSubObjects);
49 Если (Outer->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
51   Обновляет PassObjFlags операцией |= с RF_ArchetypeObject
54 Если (Class == nullptr)
56   Записывает в Class значение T::StaticClass()
59 Возвращает NewObject<T>(Outer, Class, NAME_None, PassObjFlags, /*Template =*/nullptr)
```

<a id="sym-128380"></a>

## CompositingElementPasses_Impl::GetTargetFormatFromPixelFormat

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 12 · prototype

```
bool CompositingElementPasses_Impl::GetTargetFormatFromPixelFormat(const EPixelFormat PixelFormat,ETextureRenderTargetFormat & OutRTFormat)
```

[Разбор связанной реализации](symbols-0129.md#sym-128381)

<a id="sym-128381"></a>

## CompositingElementPasses_Impl::GetTargetFormatFromPixelFormat

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 15 · function

```
bool CompositingElementPasses_Impl::GetTargetFormatFromPixelFormat(const EPixelFormat PixelFormat,ETextureRenderTargetFormat & OutRTFormat)
```

AST · строки 15–33

```
17 Выбор ветви — switch (PixelFormat)
19   Ветка PF_G8
19     Записывает в OutRTFormat значение RTF_R8
19     Возвращает true
20   Ветка PF_R8G8
20     Записывает в OutRTFormat значение RTF_RG8
20     Возвращает true
21   Ветка PF_B8G8R8A8
21     Записывает в OutRTFormat значение RTF_RGBA8
21     Возвращает true
23   Ветка PF_R16F
23     Записывает в OutRTFormat значение RTF_R16f
23     Возвращает true
24   Ветка PF_G16R16F
24     Записывает в OutRTFormat значение RTF_RG16f
24     Возвращает true
25   Ветка PF_FloatRGBA
25     Записывает в OutRTFormat значение RTF_RGBA16f
25     Возвращает true
27   Ветка PF_R32_FLOAT
27     Записывает в OutRTFormat значение RTF_R32f
27     Возвращает true
28   Ветка PF_G32R32F
28     Записывает в OutRTFormat значение RTF_RG32f
28     Возвращает true
29   Ветка PF_A32B32G32R32F
29     Записывает в OutRTFormat значение RTF_RGBA32f
29     Возвращает true
30   Ветка PF_A2B10G10R10
30     Записывает в OutRTFormat значение RTF_RGB10A2
30     Возвращает true
32 Возвращает false
```

<a id="sym-128382"></a>

## UCompositingElementPass::UCompositingElementPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 38 · function

```
UCompositingElementPass::UCompositingElementPass()
```

AST · строки 38–43

```
39 Инициализирует — : bEnabled(true) #if WITH_EDITOR , ConstructionMethod(ECompPassConstructionType::EditorConstructed)
43 Пустое тело функции.
```

<a id="sym-128383"></a>

## UCompositingElementPass::OnFrameBegin_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 45 · function

```
void UCompositingElementPass::OnFrameBegin_Implementation(bool)
```

AST · строки 45–48

```
46 Пустое тело функции.
```

<a id="sym-128384"></a>

## UCompositingElementPass::OnFrameEnd_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 50 · function

```
void UCompositingElementPass::OnFrameEnd_Implementation()
```

Передаёт управление SharedTargetPool.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает SharedTargetPool.Reset()
```

<a id="sym-128385"></a>

## UCompositingElementPass::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 55 · function

```
void UCompositingElementPass::Reset_Implementation()
```

Передаёт управление SharedTargetPool.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает SharedTargetPool.Reset()
```

<a id="sym-128386"></a>

## UCompositingElementPass::SetPassEnabled

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 60 · function

```
void UCompositingElementPass::SetPassEnabled(bool bEnabledIn)
```

AST · строки 60–74

```
62 Если (bEnabled != bEnabledIn)
64   Записывает в bEnabled значение bEnabledIn
65   Если (!bEnabled)
67     Вызывает OnDisabled()
69   Иначе
71     Вызывает OnEnabled()
```

<a id="sym-128387"></a>

## UCompositingElementPass::PostEditChangeProperty

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 77 · function

```
void UCompositingElementPass::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 77–93

```
79 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
80 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCompositingElementPass, bEnabled))
82   Если (!bEnabled)
84     Вызывает OnDisabled()
86   Иначе
88     Вызывает OnEnabled()
92 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-128388"></a>

## UCompositingElementPass::SetRenderTargetPool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 96 · function

```
void UCompositingElementPass::SetRenderTargetPool(const FInheritedTargetPool & TargetPool)
```

Выполняет присваивание SharedTargetPool из TargetPool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в SharedTargetPool значение TargetPool
```

<a id="sym-128389"></a>

## UCompositingElementPass::OnDisabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 101 · function

```
void UCompositingElementPass::OnDisabled_Implementation()
```

AST · строки 101–104

```
102 Пустое тело функции.
```

<a id="sym-128390"></a>

## UCompositingElementPass::OnEnabled_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 106 · function

```
void UCompositingElementPass::OnEnabled_Implementation()
```

AST · строки 106–109

```
107 Пустое тело функции.
```

<a id="sym-128391"></a>

## UCompositingElementPass::RequestRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 111 · function

```
UTextureRenderTarget2D * UCompositingElementPass::RequestRenderTarget(FIntPoint Dimensions,ETextureRenderTargetFormat Format)
```

AST · строки 111–122

```
113 Если (ensureMsgf(SharedTargetPool.IsValid(), TEXT("Attempting to allocate a render target without a valid pool - are you doing so outside of OnBegin/EndFrame?")))
115   Возвращает SharedTargetPool.RequestRenderTarget(Dimensions, Format)
117 Иначе
119   Вызывает UE_LOGF(Composure, Warning, "Unable to allocate render target without a target pool. Are you calling this outside of Begin/EndFrame?")
121 Возвращает nullptr
```

<a id="sym-128392"></a>

## UCompositingElementPass::RequestNativelyFormattedTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 124 · function

```
UTextureRenderTarget2D * UCompositingElementPass::RequestNativelyFormattedTarget(float RenderScale)
```

AST · строки 124–135

```
126 Если (ensureMsgf(SharedTargetPool.IsValid(), TEXT("Attempting to allocate a render target without a valid pool - are you doing so outside of OnBegin/EndFrame?")))
128   Возвращает SharedTargetPool.RequestRenderTarget(RenderScale)
130 Иначе
132   Вызывает UE_LOGF(Composure, Warning, "Unable to allocate render target without a target pool. Are you calling this outside of Begin/EndFrame?")
134 Возвращает nullptr
```

<a id="sym-128393"></a>

## UCompositingElementPass::RequestRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 137 · function

```
UTextureRenderTarget2D * UCompositingElementPass::RequestRenderTarget(FIntPoint Dimensions,EPixelFormat Format)
```

AST · строки 137–149

```
139 Объявляет — ETextureRenderTargetFormat TargetFormat = ETextureRenderTargetFormat::RTF_RGBA16f;
140 Если (CompositingElementPasses_Impl::GetTargetFormatFromPixelFormat(Format, TargetFormat))
142   Возвращает RequestRenderTarget(Dimensions, TargetFormat)
144 Иначе
146   Вызывает UE_LOGF(Composure, Warning, "Unable to allocate render target - unsupported pixl format: %d", (uint32)Format)
148 Возвращает nullptr
```

<a id="sym-128394"></a>

## UCompositingElementPass::ReleaseRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 151 · function

```
bool UCompositingElementPass::ReleaseRenderTarget(UTextureRenderTarget2D * AssignedTarget)
```

Возвращает результат SharedTargetPool.ReleaseRenderTarget с аргументами AssignedTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает SharedTargetPool.ReleaseRenderTarget(AssignedTarget)
```

<a id="sym-128395"></a>

## UCompositingElementInput::GenerateInput

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 159 · function

```
UTexture * UCompositingElementInput::GenerateInput(const FInheritedTargetPool & InheritedPool)
```

AST · строки 159–168

```
161 Вызывает SetRenderTargetPool(InheritedPool)
162 Объявляет — UTexture* Result = GenerateInput();
165 Вызывает SetRenderTargetPool(FInheritedTargetPool())
167 Возвращает Result
```

<a id="sym-128396"></a>

## UCompositingElementInput::GenerateInput_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 170 · function

```
UTexture * UCompositingElementInput::GenerateInput_Implementation()
```

AST · строки 170–176

```
173 Вызывает ensureMsgf(false, TEXT("PURE VIRTUAL - Did you forget to override GenerateInput() for this CompositingElementInput?"))
174 Вызывает UE_LOGF(Composure, Error, "GenerateInput() not overriden for %ls.", *GetClass()->GetName())
175 Возвращает nullptr
```

<a id="sym-128397"></a>

## UCompositingElementTransform::ApplyTransform

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 182 · function

```
UTexture * UCompositingElementTransform::ApplyTransform(UTexture * Input,ICompositingTextureLookupTable * InPrePassLookupTable,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor * TargetCamera,const FInheritedTargetPool & InheritedPool)
```

AST · строки 182–194

```
184 Записывает в PrePassLookupTable значение InPrePassLookupTable
186 Вызывает SetRenderTargetPool(InheritedPool)
187 Объявляет — UTexture* Result = ApplyTransform(Input, PostProcessProxy, TargetCamera);
190 Вызывает SetRenderTargetPool(FInheritedTargetPool())
192 Записывает в PrePassLookupTable значение nullptr
193 Возвращает Result
```

<a id="sym-128398"></a>

## UCompositingElementTransform::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 196 · function

```
UTexture * UCompositingElementTransform::ApplyTransform_Implementation(UTexture *,UComposurePostProcessingPassProxy *,ACameraActor *)
```

AST · строки 196–201

```
198 Вызывает ensureMsgf(false, TEXT("PURE VIRTUAL - Did you forget to override TransformTarget() for this CompositingElementTransform?"))
199 Вызывает UE_LOGF(Composure, Error, "TransformTarget() not overriden for %ls.", *GetClass()->GetName())
200 Возвращает nullptr
```

<a id="sym-128399"></a>

## UCompositingElementTransform::FindNamedPrePassResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 203 · function

```
UTexture * UCompositingElementTransform::FindNamedPrePassResult(FName LookupName)
```

AST · строки 203–217

```
205 Если ( ensureMsgf(PrePassLookupTable, TEXT("Calling FindNamePrePassResult() outside the scope of UCompositingElementTransform::ApplyTransform().")) )
207   Объявляет — UTexture* FoundResult = nullptr;
208   Вызывает PrePassLookupTable->FindNamedPassResult(LookupName, FoundResult)
210   Возвращает FoundResult
212 Иначе
214   Вызывает UE_LOGF(Composure, Warning, "Calling FindNamePrePassResult() outside the scope of UCompositingElementTransform::ApplyTransform() - this will always fail.")
216 Возвращает nullptr
```

<a id="sym-128400"></a>

## UCompositingElementOutput::RelayOutput

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 222 · function

```
void UCompositingElementOutput::RelayOutput(UTexture * FinalResult,UComposurePostProcessingPassProxy * PostProcessProxy,const FInheritedTargetPool & InheritedPool)
```

AST · строки 222–229

```
224 Вызывает SetRenderTargetPool(InheritedPool)
225 Вызывает RelayOutput(FinalResult, PostProcessProxy)
228 Вызывает SetRenderTargetPool(FInheritedTargetPool())
```

<a id="sym-128401"></a>

## UCompositingElementOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementPasses.cpp, строка 231 · function

```
void UCompositingElementOutput::RelayOutput_Implementation(UTexture *,UComposurePostProcessingPassProxy *)
```

AST · строки 231–235

```
233 Вызывает ensureMsgf(false, TEXT("PURE VIRTUAL - Did you forget to override RelayOutput() for this CompositingElementOutput?"))
234 Вызывает UE_LOGF(Composure, Error, "RelayOutput() not overriden for %ls.", *GetClass()->GetName())
```

<a id="sym-128402"></a>

## TCompositingTargetSwapChain::TCompositingTargetSwapChain

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 14 · function

```
TCompositingTargetSwapChain::TCompositingTargetSwapChain(const AllocatorType & InAllocator)
```

AST · строки 14–16

```
15 Инициализирует — : Allocator(InAllocator)
16 Пустое тело функции.
```

<a id="sym-128403"></a>

## TCompositingTargetSwapChain::Get

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 18 · function

```
UTextureRenderTarget2D * & TCompositingTargetSwapChain::Get()
```

Возвращает результат GetTarget с аргументами InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–21

```
20 Возвращает GetTarget(InternalIndex)
```

<a id="sym-128404"></a>

## TCompositingTargetSwapChain::GetTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 23 · function

```
UTextureRenderTarget2D * & TCompositingTargetSwapChain::GetTarget(uint32 Index)
```

Границы Ctags · строки 23–34

```
25 Записывает в Index значение Index % 2
27 Объявляет — UTextureRenderTarget2D* Target = Buffers[Index];
28 Если (Target == nullptr)
30   Записывает в Buffers[Index] значение Allocator.AllocateTarget()
33 Возвращает Buffers[Index]
```

<a id="sym-128405"></a>

## TCompositingTargetSwapChain::operator UTextureRenderTarget2D*

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 36 · function

```
TCompositingTargetSwapChain::operator UTextureRenderTarget2D*()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–39

```
38 Возвращает Get()
```

<a id="sym-128406"></a>

## TCompositingTargetSwapChain::operator ++

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 41 · function

```
void TCompositingTargetSwapChain::operator ++()
```

AST · строки 41–44

```
43 Записывает в InternalIndex значение (InternalIndex + 1) % 2
```

<a id="sym-128407"></a>

## TCompositingTargetSwapChain::operator bool

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 46 · function

```
TCompositingTargetSwapChain::operator bool()
```

Границы Ctags · строки 46–49

```
48 Возвращает Buffers[InternalIndex] != nullptr
```

<a id="sym-128408"></a>

## TCompositingTargetSwapChain::Release

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 51 · function

```
UTextureRenderTarget2D * TCompositingTargetSwapChain::Release()
```

AST · строки 51–66

```
53 Объявляет — const int32 LastRenderIndex = (InternalIndex + 1) % 2;
55 Объявляет — UTextureRenderTarget2D* FinalTarget = Buffers[LastRenderIndex];
57 Записывает в Buffers[LastRenderIndex] значение nullptr
59 Если (UTextureRenderTarget2D* IntermediateTarget = Buffers[InternalIndex])
61   Вызывает Allocator.ReleaseTarget(IntermediateTarget)
62   Записывает в Buffers[InternalIndex] значение nullptr
65 Возвращает FinalTarget
```

<a id="sym-128409"></a>

## FScaledTargetAllocator::FScaledTargetAllocator

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 78 · function

```
FScaledTargetAllocator::FScaledTargetAllocator(FInheritedTargetPool & InTargetPool,float InTargetScale)
```

AST · строки 78–81

```
79 Инициализирует — : TargetPoolRef(InTargetPool) , TargetScale(InTargetScale)
81 Пустое тело функции.
```

<a id="sym-128410"></a>

## FScaledTargetAllocator::AllocateTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 83 · function

```
UTextureRenderTarget2D * FScaledTargetAllocator::AllocateTarget()
```

Возвращает результат TargetPoolRef.RequestRenderTarget с аргументами TargetScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TargetPoolRef.RequestRenderTarget(TargetScale)
```

<a id="sym-128411"></a>

## FScaledTargetAllocator::ReleaseTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 88 · function

```
void FScaledTargetAllocator::ReleaseTarget(UTextureRenderTarget2D * Target)
```

Передаёт управление TargetPoolRef.ReleaseRenderTarget с аргументами Target. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает TargetPoolRef.ReleaseRenderTarget(Target)
```

<a id="sym-128412"></a>

## FCompositingTargetSwapChain::FCompositingTargetSwapChain

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 101 · function

```
FCompositingTargetSwapChain::FCompositingTargetSwapChain(FInheritedTargetPool & InTargetPool,float InTargetScale=1.f)
```

AST · строки 101–103

```
102 Инициализирует — : TCompositingTargetSwapChain<FScaledTargetAllocator>(FScaledTargetAllocator(InTargetPool, InTargetScale))
103 Пустое тело функции.
```

<a id="sym-128413"></a>

## UCompositingPostProcessPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 111 · function

```
UTexture * UCompositingPostProcessPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor *)
```

AST · строки 111–122

```
113 Объявляет — FCompositingTargetSwapChain SwapChain = FCompositingTargetSwapChain(SharedTargetPool, RenderScale);
114 Вызывает RenderPostPassesToSwapChain(Input, PostProcessProxy, SwapChain)
116 Объявляет — UTexture* FinalResult = Input;
117 Если (UTextureRenderTarget2D* PostPassesResult = SwapChain.Release())
119   Записывает в FinalResult значение PostPassesResult
121 Возвращает FinalResult
```

<a id="sym-128414"></a>

## UCompositingPostProcessPass::RenderPostPassesToSwapChain

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 124 · function

```
void UCompositingPostProcessPass::RenderPostPassesToSwapChain(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,FCompositingTargetSwapChain & TargetSwapChain)
```

AST с фрагментами · строки 124–146

```
126 Если (PostProcessProxy)
128   Объявляет — UTexture* PassInput = Input;
129   Перебор — for (UComposurePostProcessPassPolicy* PostPass : PostProcessPasses)
131     Если (PostPass)
133       Вызывает PostProcessProxy->SetOutputRenderTarget(TargetSwapChain)
134       Вызывает PostProcessProxy->Execute(PassInput, PostPass)
136       Записывает в PassInput значение TargetSwapChain
137       Операция — ++TargetSwapChain
140   Вызывает PostProcessProxy->SetOutputRenderTarget(nullptr)
142 Иначе
142   Если (PostProcessPasses.Num() > 0)
144     Вызывает UE_LOGF(Composure, Error, "Missing PostProcessProxy - unable to apply post-process.")
```

<a id="sym-128415"></a>

## UCompositingElementMaterialPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 151 · function

```
UTexture * UCompositingElementMaterialPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor *)
```

AST · строки 151–173

```
153 Объявляет — FCompositingTargetSwapChain SwapChain = FCompositingTargetSwapChain(SharedTargetPool, RenderScale);
155 Объявляет — UTexture* Result = Input;
156 Если (Material.ApplyParamOverrides(PrePassLookupTable))
158   Вызывает ApplyMaterialParams(Material.GetMID())
160   Вызывает Material.RenderToRenderTarget(/*WorldContext =*/this, SwapChain)
161   Записывает в Result значение SwapChain.Get()
163   Операция — ++SwapChain
166 Вызывает RenderPostPassesToSwapChain(Result, PostProcessProxy, SwapChain)
168 Если (UTextureRenderTarget2D* PostPassesResult = SwapChain.Release())
170   Записывает в Result значение PostPassesResult
172 Возвращает Result
```

<a id="sym-128416"></a>

## UCompositingElementMaterialPass::SetMaterialInterface

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 175 · function

```
void UCompositingElementMaterialPass::SetMaterialInterface(UMaterialInterface * NewMaterial)
```

AST · строки 175–184

```
177 Если (NewMaterial)
179   Записывает в Material.Material значение Cast<UMaterialInterface>(NewMaterial->GetMaterial())
180   Ветка препроцессора — #if WITH_EDITORONLY_DATA
181     Вызывает Material.UpdateProxyMap()
```

<a id="sym-128417"></a>

## UCompositingElementMaterialPass::SetParameterMapping

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 186 · function

```
bool UCompositingElementMaterialPass::SetParameterMapping(FName TextureParamName,FName ComposureLayerName)
```

AST · строки 186–195

```
188 Объявляет — bool bIsSetSuccess = false;
189 Если (Material.ParamPassMappings.Num() > 0 && Material.ParamPassMappings.Contains(TextureParamName))
191   Записывает в Material.ParamPassMappings[TextureParamName] значение ComposureLayerName
192   Записывает в bIsSetSuccess значение true
194 Возвращает bIsSetSuccess
```

<a id="sym-128418"></a>

## UCompositingTonemapPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 205 · function

```
UTexture * UCompositingTonemapPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor *)
```

AST с фрагментами · строки 205–231

```
207 Объявляет — UTexture* Result = Input;
208 Если (PostProcessProxy)
210   Если (TonemapPolicy == nullptr)
212     Записывает в TonemapPolicy значение FCompositingElementPassUtils::NewInstancedSubObj<UComposureTonemapperPassPolicy>(this)
215   Записывает в TonemapPolicy->ColorGradingSettings значение ColorGradingSettings
216   Записывает в TonemapPolicy->FilmStockSettings значение FilmStockSettings
217   Записывает в TonemapPolicy->ChromaticAberration значение ChromaticAberration
219   Объявляет — UTextureRenderTarget2D* TonemapperTarget = RequestNativelyFormattedTarget();
220   Вызывает PostProcessProxy->SetOutputRenderTarget(TonemapperTarget)
221   Вызывает PostProcessProxy->Execute(Input, TonemapPolicy)
222   Вызывает PostProcessProxy->SetOutputRenderTarget(nullptr)
224   Записывает в Result значение TonemapperTarget
226 Иначе
228   Вызывает UE_LOGF(Composure, Error, "Missing PostProcessProxy - unable to apply tonemapping.")
230 Возвращает Result
```

<a id="sym-128419"></a>

## UMultiPassChromaKeyer::UMultiPassChromaKeyer

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 245 · function

```
UMultiPassChromaKeyer::UMultiPassChromaKeyer()
```

AST · строки 245–262

```
247 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> GKeyerMaterial(TEXT("/ComposureShared/Materials/ChromaKeying/M_SinglePassChromaKeyer"));
248 Записывает в KeyerMaterial.Material значение Cast<UMaterialInterface>(GKeyerMaterial.Object)
250 Вызывает KeyerMaterial.RequiredMaterialParams.Add(MultiPassChromaKeyer_Impl::ColorPlateKeyName, TEXT("LinearColorPlate"))
251 Вызывает KeyerMaterial.RequiredMaterialParams.Add(MultiPassChromaKeyer_Impl::KeyColorKeyName, TEXT("KeyColor"))
252 Вызывает KeyerMaterial.RequiredMaterialParams.Add(MultiPassChromaKeyer_Impl::KeyedResultInputName, TEXT("PrevKeyerResult"))
254 Ветка препроцессора — #if WITH_EDITOR
255   Записывает в KeyerMaterial.RequiredMaterialParams[MultiPassChromaKeyer_Impl::ColorPlateKeyName].ParamType значение EParamType::TextureParam
256   Записывает в KeyerMaterial.RequiredMaterialParams[MultiPassChromaKeyer_Impl::KeyColorKeyName].ParamType значение EParamType::VectorParam
257   Записывает в KeyerMaterial.RequiredMaterialParams[MultiPassChromaKeyer_Impl::KeyedResultInputName].ParamType значение EParamType::TextureParam
260 Объявляет — static ConstructorHelpers::FObjectFinder<UTexture> GDefaultResultTexture(TEXT("/Engine/EngineResources/WhiteSquareTexture.WhiteSquareTexture"));
261 Записывает в DefaultWhiteTexture значение Cast<UTexture>(GDefaultResultTexture.Object)
```

<a id="sym-128420"></a>

## UMultiPassChromaKeyer::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 264 · function

```
UTexture * UMultiPassChromaKeyer::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor *)
```

AST · строки 264–295

```
266 Объявляет — FCompositingTargetSwapChain SwapChain = FCompositingTargetSwapChain(SharedTargetPool, /*RenderScale =*/1.f);
268 Объявляет — UTexture* Result = Input;
269 Если (KeyerMaterial.ApplyParamOverrides(PrePassLookupTable))
271   Объявляет — const FName InputParamName = KeyerMaterial.RequiredMaterialParams.FindChecked(MultiPassChromaKeyer_Impl::ColorPlateKeyName);
272   Вызывает KeyerMaterial.SetMaterialParam(InputParamName, Input)
274   Объявляет — const FName ResultParamName = KeyerMaterial.RequiredMaterialParams.FindChecked(MultiPassChromaKeyer_Impl::KeyedResultInputName);
275   Вызывает KeyerMaterial.SetMaterialParam(ResultParamName, DefaultWhiteTexture)
277   Перебор — for (const FLinearColor& Key : KeyColors)
279     Объявляет — const FName ColorParamName = KeyerMaterial.RequiredMaterialParams.FindChecked(MultiPassChromaKeyer_Impl::KeyColorKeyName);
280     Вызывает KeyerMaterial.SetMaterialParam(ColorParamName, Key)
282     Вызывает KeyerMaterial.RenderToRenderTarget(/*WorldContext =*/this, SwapChain)
283     Записывает в Result значение SwapChain.Get()
284     Вызывает KeyerMaterial.SetMaterialParam(ResultParamName, Result)
286     Операция — ++SwapChain
290 Если (UTextureRenderTarget2D* ChromaKeyingResult = SwapChain.Release())
292   Записывает в Result значение ChromaKeyingResult
294 Возвращает Result
```

<a id="sym-128421"></a>

## LLM_DEFINE_TAG

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 303 · prototype

```
LLM_DEFINE_TAG(Composure_MultiPassDespill)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-128422"></a>

## UMultiPassDespill::UMultiPassDespill

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 312 · function

```
UMultiPassDespill::UMultiPassDespill()
```

AST · строки 312–331

```
314 Вызывает LLM_SCOPE_BYTAG(Composure_MultiPassDespill)
316 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> GKeyerMaterial(TEXT("/ComposureShared/Materials/ChromaKeying/M_SinglePassDespill"));
317 Записывает в KeyerMaterial.Material значение Cast<UMaterialInterface>(GKeyerMaterial.Object)
319 Вызывает KeyerMaterial.RequiredMaterialParams.Add(MultiPassDespill_Impl::ColorPlateKeyName, TEXT("LinearColorPlate"))
320 Вызывает KeyerMaterial.RequiredMaterialParams.Add(MultiPassDespill_Impl::KeyColorKeyName, TEXT("KeyColor"))
321 Вызывает KeyerMaterial.RequiredMaterialParams.Add(MultiPassDespill_Impl::KeyedResultInputName, TEXT("PrevKeyerResult"))
323 Ветка препроцессора — #if WITH_EDITOR
324   Записывает в KeyerMaterial.RequiredMaterialParams[MultiPassDespill_Impl::ColorPlateKeyName].ParamType значение EParamType::TextureParam
325   Записывает в KeyerMaterial.RequiredMaterialParams[MultiPassDespill_Impl::KeyColorKeyName].ParamType значение EParamType::VectorParam
326   Записывает в KeyerMaterial.RequiredMaterialParams[MultiPassDespill_Impl::KeyedResultInputName].ParamType значение EParamType::TextureParam
329 Объявляет — static ConstructorHelpers::FObjectFinder<UTexture> GDefaultResultTexture(TEXT("/Engine/Functions/Engine_MaterialFunctions02/PivotPainter2/Black_1x1_EXR_Texture.Black_1x1_EXR_Texture"));
330 Записывает в DefaultWhiteTexture значение Cast<UTexture>(GDefaultResultTexture.Object)
```

<a id="sym-128423"></a>

## UMultiPassDespill::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 333 · function

```
UTexture * UMultiPassDespill::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor *)
```

AST · строки 333–366

```
335 Вызывает LLM_SCOPE_BYTAG(Composure_MultiPassDespill)
337 Объявляет — FCompositingTargetSwapChain SwapChain = FCompositingTargetSwapChain(SharedTargetPool, /*RenderScale =*/1.f);
339 Объявляет — UTexture* Result = Input;
340 Если (KeyerMaterial.ApplyParamOverrides(PrePassLookupTable))
342   Объявляет — const FName InputParamName = KeyerMaterial.RequiredMaterialParams.FindChecked(MultiPassDespill_Impl::ColorPlateKeyName);
343   Вызывает KeyerMaterial.SetMaterialParam(InputParamName, Input)
345   Объявляет — const FName ResultParamName = KeyerMaterial.RequiredMaterialParams.FindChecked(MultiPassDespill_Impl::KeyedResultInputName);
346   Вызывает KeyerMaterial.SetMaterialParam(ResultParamName, DefaultWhiteTexture)
348   Перебор — for (const FLinearColor& Key : KeyColors)
350     Объявляет — const FName ColorParamName = KeyerMaterial.RequiredMaterialParams.FindChecked(MultiPassDespill_Impl::KeyColorKeyName);
351     Вызывает KeyerMaterial.SetMaterialParam(ColorParamName, Key)
353     Вызывает KeyerMaterial.RenderToRenderTarget(/*WorldContext =*/this, SwapChain)
354     Записывает в Result значение SwapChain.Get()
355     Вызывает KeyerMaterial.SetMaterialParam(ResultParamName, Result)
357     Операция — ++SwapChain
361 Если (UTextureRenderTarget2D* DespillResult = SwapChain.Release())
363   Записывает в Result значение DespillResult
365 Возвращает Result
```

<a id="sym-128424"></a>

## UAlphaTransformPass::UAlphaTransformPass

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 377 · function

```
UAlphaTransformPass::UAlphaTransformPass()
```

Передаёт управление COMPOSURE_GET_MATERIAL с аргументами MaterialInterface, DefaultMaterial, "Compositing/", "M_AlphaScale". Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает COMPOSURE_GET_MATERIAL(MaterialInterface, DefaultMaterial, "Compositing/", "M_AlphaScale")
```

<a id="sym-128425"></a>

## UAlphaTransformPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 382 · function

```
UTexture * UAlphaTransformPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy *,ACameraActor *)
```

AST · строки 382–401

```
384 Если (!AlphaTransformMID && DefaultMaterial)
386   Записывает в AlphaTransformMID значение UMaterialInstanceDynamic::Create(DefaultMaterial, /*Outer =*/this)
389 Объявляет — UTexture* Result = Input;
390 Если (AlphaTransformMID)
392   Вызывает AlphaTransformMID->SetTextureParameterValue(TEXT("Input"), Input)
393   Вызывает AlphaTransformMID->SetScalarParameterValue(TEXT("AlphaScale"), AlphaScale)
395   Объявляет — UTextureRenderTarget2D* TransformTarget = RequestNativelyFormattedTarget();
396   Вызывает FCompositingElementPassUtils::RenderMaterialToRenderTarget(/*WorldContext =*/this, AlphaTransformMID, TransformTarget)
397   Записывает в Result значение TransformTarget
400 Возвращает Result
```

<a id="sym-128426"></a>

## UCompositingOpenColorIOPass::ApplyTransform_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingElementTransforms.cpp, строка 408 · function

```
UTexture * UCompositingOpenColorIOPass::ApplyTransform_Implementation(UTexture * Input,UComposurePostProcessingPassProxy * PostProcessProxy,ACameraActor *)
```

AST · строки 408–415

```
410 Объявляет — UTextureRenderTarget2D* OutputTarget = RequestNativelyFormattedTarget();
412 Вызывает FOpenColorIORendering::ApplyColorTransform(GetWorld(), ColorConversionSettings, Input, OutputTarget)
414 Возвращает OutputTarget
```

<a id="sym-128427"></a>

## FCompositingMaterial::FCompositingMaterial

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 21 · function

```
FCompositingMaterial::FCompositingMaterial()
```

AST · строки 21–25

```
22 Инициализирует — : Material(nullptr) , CachedMID(nullptr)
24 Пустое тело функции.
```

<a id="sym-128428"></a>

## FCompositingMaterial::ApplyParamOverrides

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 27 · function

```
bool FCompositingMaterial::ApplyParamOverrides(const ICompositingTextureLookupTable * TextureLookupTable)
```

AST · строки 27–100

```
29 Объявляет — UMaterialInstanceDynamic* MatInstance = GetMID();
30 Если (MatInstance)
34   Вызывает ResetMaterial()
36   Если (bParamsModified)
38     Перебор — for (auto& ScalarOverride : ScalarParamOverrides)
40       Вызывает MatInstance->SetScalarParameterValue(ScalarOverride.Key, ScalarOverride.Value)
43     Перебор — for (auto& VecOverride : VectorParamOverrides)
45       Вызывает MatInstance->SetVectorParameterValue(VecOverride.Key, VecOverride.Value)
48     Перебор — for (TPair<FName, TObjectPtr<UTexture>>& TextureOverride : TextureParamOverrides)
50       Вызывает MatInstance->SetTextureParameterValue(TextureOverride.Key, TextureOverride.Value.Get())
53     Записывает в bParamsModified значение false
56   Объявляет — auto GetLookupName = [this](FName ParamName)->FName { FName* MappingPtr = ParamPassMappings.Find(ParamName); if (MappingPtr && !MappingPtr->IsNone()) { return *MappingPtr; } return ParamName; };
66   Объявляет — TArray<FMaterialParameterInfo> TexParamInfos;
67   Объявляет — TArray<FGuid> TexParamIds;
68   Вызывает MatInstance->GetAllTextureParameterInfo(TexParamInfos, TexParamIds)
70   Объявляет — const bool bUseFallbackBlackTexture = CVarUseBlackForDisabledPasses.GetValueOnGameThread() != 0;
71   Объявляет — UTexture* FallbackTexture = nullptr;
72   Если (bUseFallbackBlackTexture)
74     Записывает в FallbackTexture значение UComposureGameSettings::GetFallbackCompositingTexture()
77   Перебор — for (const FMaterialParameterInfo& ParamInfo : TexParamInfos)
79     Объявляет — UTexture* TextureValue = nullptr;
80     Объявляет — const bool bFound = TextureLookupTable ? TextureLookupTable->FindNamedPassResult(GetLookupName(ParamInfo.Name), TextureValue) : false;
82     Если (bFound)
84       Если (!TextureValue)
86         Если (FallbackTexture)
88           Записывает в TextureValue значение FallbackTexture
90         Иначе
92           Вызывает MatInstance->GetTextureParameterDefaultValue(ParamInfo, TextureValue)
95       Вызывает MatInstance->SetTextureParameterValue(ParamInfo.Name, TextureValue)
99 Возвращает (MatInstance != nullptr)
```

<a id="sym-128429"></a>

## FCompositingMaterial::ApplyParamOverrides::__anon9011d52e0102

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 57 · function

```
FName FCompositingMaterial::ApplyParamOverrides::__anon9011d52e0102(FName ParamName)
```

Лямбда AST · строки 57–64

```
56 Захват лямбды — [this]
58 Объявляет — FName* MappingPtr = ParamPassMappings.Find(ParamName);
59 Если (MappingPtr && !MappingPtr->IsNone())
61   Возвращает *MappingPtr
63 Возвращает ParamName
```

<a id="sym-128430"></a>

## FCompositingMaterial::ResetMaterial

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 102 · function

```
void FCompositingMaterial::ResetMaterial()
```

AST · строки 102–110

```
104 Объявляет — UMaterialInstanceDynamic* MatInstance = GetMID();
105 Если (MatInstance)
107   Вызывает MatInstance->ClearParameterValues()
108   Записывает в bParamsModified значение true
```

<a id="sym-128431"></a>

## FCompositingMaterial::RenderToRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 112 · function

```
void FCompositingMaterial::RenderToRenderTarget(UObject * WorldContext,UTextureRenderTarget2D * Target)
```

AST · строки 112–123

```
114 Объявляет — UMaterialInstanceDynamic* MatInstance = GetMID();
115 Если (MatInstance)
117   Вызывает FCompositingElementPassUtils::RenderMaterialToRenderTarget(WorldContext, MatInstance, Target)
119 Иначе
119   Если (Material)
121     Вызывает FCompositingElementPassUtils::RenderMaterialToRenderTarget(WorldContext, Material, Target)
```

<a id="sym-128432"></a>

## FCompositingMaterial::SetMaterialParam

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 125 · function

```
bool FCompositingMaterial::SetMaterialParam(const FName ParamName,float ScalarValue)
```

AST · строки 125–134

```
127 Объявляет — UMaterialInstanceDynamic* MatInstance = GetMID();
128 Если (MatInstance)
130   Вызывает MatInstance->SetScalarParameterValue(ParamName, ScalarValue)
131   Возвращает true
133 Возвращает false
```

<a id="sym-128433"></a>

## FCompositingMaterial::SetMaterialParam

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 136 · function

```
bool FCompositingMaterial::SetMaterialParam(const FName ParamName,FLinearColor VectorValue)
```

AST · строки 136–145

```
138 Объявляет — UMaterialInstanceDynamic* MatInstance = GetMID();
139 Если (MatInstance)
141   Вызывает MatInstance->SetVectorParameterValue(ParamName, VectorValue)
142   Возвращает true
144 Возвращает false
```

<a id="sym-128434"></a>

## FCompositingMaterial::SetMaterialParam

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 147 · function

```
bool FCompositingMaterial::SetMaterialParam(const FName ParamName,UTexture * TextureValue)
```

AST · строки 147–156

```
149 Объявляет — UMaterialInstanceDynamic* MatInstance = GetMID();
150 Если (MatInstance)
152   Вызывает MatInstance->SetTextureParameterValue(ParamName, TextureValue)
153   Возвращает true
155 Возвращает false
```

<a id="sym-128435"></a>

## FCompositingMaterial::SetScalarOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 158 · function

```
void FCompositingMaterial::SetScalarOverride(const FName ParamName,const float ParamVal)
```

AST · строки 158–169

```
160 Вызывает ScalarParamOverrides.Add(ParamName, ParamVal)
161 Если (CachedMID)
163   Вызывает CachedMID->SetScalarParameterValue(ParamName, ParamVal)
165 Иначе
167   Записывает в bParamsModified значение true
```

<a id="sym-128436"></a>

## FCompositingMaterial::GetScalarOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 171 · function

```
bool FCompositingMaterial::GetScalarOverride(const FName ParamName,float & OutParamVal)
```

AST · строки 171–179

```
173 Если (float* ExistingOverride = ScalarParamOverrides.Find(ParamName))
175   Записывает в OutParamVal значение *ExistingOverride
176   Возвращает true
178 Возвращает false
```

<a id="sym-128437"></a>

## FCompositingMaterial::ResetScalarOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 181 · function

```
void FCompositingMaterial::ResetScalarOverride(const FName ParamName)
```

AST · строки 181–190

```
183 Вызывает ScalarParamOverrides.Remove(ParamName)
185 Объявляет — float DefaultVal = 0.f;
186 Если (CachedMID && CachedMID->GetScalarParameterDefaultValue(ParamName, DefaultVal))
188   Вызывает CachedMID->SetScalarParameterValue(ParamName, DefaultVal)
```

<a id="sym-128438"></a>

## FCompositingMaterial::SetVectorOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 192 · function

```
void FCompositingMaterial::SetVectorOverride(const FName ParamName,const FLinearColor ParamVal)
```

AST · строки 192–203

```
194 Вызывает VectorParamOverrides.Add(ParamName, ParamVal)
195 Если (CachedMID)
197   Вызывает CachedMID->SetVectorParameterValue(ParamName, ParamVal)
199 Иначе
201   Записывает в bParamsModified значение true
```

<a id="sym-128439"></a>

## FCompositingMaterial::GetVectorOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 205 · function

```
bool FCompositingMaterial::GetVectorOverride(const FName ParamName,FLinearColor & OutParamVal)
```

AST · строки 205–213

```
207 Если (FLinearColor* ExistingOverride = VectorParamOverrides.Find(ParamName))
209   Записывает в OutParamVal значение *ExistingOverride
210   Возвращает true
212 Возвращает false
```

<a id="sym-128440"></a>

## FCompositingMaterial::ResetVectorOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 215 · function

```
void FCompositingMaterial::ResetVectorOverride(const FName ParamName)
```

AST · строки 215–224

```
217 Вызывает VectorParamOverrides.Remove(ParamName)
219 Объявляет — FLinearColor DefaultVal;
220 Если (CachedMID && CachedMID->GetVectorParameterDefaultValue(ParamName, DefaultVal))
222   Вызывает CachedMID->SetVectorParameterValue(ParamName, DefaultVal)
```

<a id="sym-128441"></a>

## FCompositingMaterial::SetTextureOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 226 · function

```
void FCompositingMaterial::SetTextureOverride(const FName ParamName,UTexture * ParamVal)
```

AST · строки 226–237

```
228 Вызывает TextureParamOverrides.Add(ParamName, ParamVal)
229 Если (CachedMID)
231   Вызывает CachedMID->SetTextureParameterValue(ParamName, ParamVal)
233 Иначе
235   Записывает в bParamsModified значение true
```

<a id="sym-128442"></a>

## FCompositingMaterial::GetTextureOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 239 · function

```
bool FCompositingMaterial::GetTextureOverride(const FName ParamName,UTexture * & OutParamVal)
```

AST · строки 239–247

```
241 Если (TObjectPtr<UTexture>* ExistingOverride = TextureParamOverrides.Find(ParamName))
243   Записывает в OutParamVal значение *ExistingOverride
244   Возвращает true
246 Возвращает false
```

<a id="sym-128443"></a>

## FCompositingMaterial::ResetTextureOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 249 · function

```
void FCompositingMaterial::ResetTextureOverride(const FName ParamName)
```

AST · строки 249–258

```
251 Вызывает TextureParamOverrides.Remove(ParamName)
253 Объявляет — UTexture* DefaultVal;
254 Если (CachedMID && CachedMID->GetTextureParameterDefaultValue(ParamName, DefaultVal))
256   Вызывает CachedMID->SetTextureParameterValue(ParamName, DefaultVal)
```

<a id="sym-128444"></a>

## FCompositingMaterial::ResetAllParamOverrides

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 260 · function

```
void FCompositingMaterial::ResetAllParamOverrides()
```

AST · строки 260–275

```
262 Цикл с условием — while (ScalarParamOverrides.Num() > 0)
264   Объявляет — auto ParamIt = ScalarParamOverrides.CreateIterator();
265   Вызывает ResetScalarOverride(ParamIt.Key())
268 Цикл с условием — while (VectorParamOverrides.Num() > 0)
270   Объявляет — auto ParamIt = VectorParamOverrides.CreateIterator();
271   Вызывает ResetVectorOverride(ParamIt.Key())
274 Записывает в bParamsModified значение true
```

<a id="sym-128445"></a>

## FCompositingMaterial::GetMID

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 277 · function

```
UMaterialInstanceDynamic * FCompositingMaterial::GetMID()
```

AST · строки 277–285

```
279 Объявляет — UMaterialInstanceDynamic* OldMid = CachedMID;
280 Вызывает FCompositingElementPassUtils::FillOutMID(Material, CachedMID)
282 Обновляет bParamsModified операцией |= с (OldMid != CachedMID)
284 Возвращает CachedMID
```

<a id="sym-128446"></a>

## FCompositingMaterial::UpdateProxyMap

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingMaterialPass.cpp, строка 288 · function

```
void FCompositingMaterial::UpdateProxyMap()
```

AST · строки 288–346

```
290 Вызывает VectorOverrideProxies.Empty()
292 Если (Material)
294   Объявляет — TArray<FMaterialParameterInfo> OutVectorParameterInfo;
295   Объявляет — TArray<FGuid> VectorGuids;
296   Вызывает Material->GetAllVectorParameterInfo(OutVectorParameterInfo, VectorGuids)
298   Вызывает VectorOverrideProxies.Empty(OutVectorParameterInfo.Num())
300   Перебор — for (FMaterialParameterInfo VectorParam : OutVectorParameterInfo)
302     Если (EditorHiddenParams.Contains(VectorParam.Name))
304       Переходит к следующей итерации — continue;
307     Объявляет — FLinearColor OutVal;
308     Если (!GetVectorOverride(VectorParam.Name, OutVal))
311       Вызывает Material->GetVectorParameterDefaultValue(VectorParam, OutVal)
313     Вызывает VectorOverrideProxies.Add(VectorParam.Name, OutVal)
316   Объявляет — TArray<FMaterialParameterInfo> OutTextureParameterInfo;
317   Объявляет — TArray<FGuid> TextureGuids;
318   Вызывает Material->GetAllTextureParameterInfo(OutTextureParameterInfo, TextureGuids)
320   Объявляет — TArray<FName> KeysToRemove;
323   Перебор — for (TPair<FName, FName> MaterialOverride : ParamPassMappings)
325     Объявляет — bool Found = false;
326     Перебор — for (FMaterialParameterInfo info : OutTextureParameterInfo)
328       Если (info.Name == MaterialOverride.Key)
328         Записывает в Found значение true
330     Если (!Found)
330       Вызывает KeysToRemove.Add(MaterialOverride.Key)
332   Перебор — for (FName Key : KeysToRemove)
334     Вызывает ParamPassMappings.Remove(Key)
338   Перебор — for (FMaterialParameterInfo info : OutTextureParameterInfo)
340     Если (!RequiredMaterialParams.Contains(info.Name))
342       Вызывает ParamPassMappings.FindOrAdd(info.Name)
```

<a id="sym-128447"></a>

## UCompositingTextureLookupTable::UCompositingTextureLookupTable

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 11 · function

```
UCompositingTextureLookupTable::UCompositingTextureLookupTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–13

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-128448"></a>

## CompositingTextureLookupTable_Impl::IsLookupNameAPrePassAlias

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 26 · prototype

```
bool CompositingTextureLookupTable_Impl::IsLookupNameAPrePassAlias(FName LookupName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128450)

<a id="sym-128449"></a>

## CompositingTextureLookupTable_Impl::GetAuthoratativePrePassLookupName

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 27 · prototype

```
FName CompositingTextureLookupTable_Impl::GetAuthoratativePrePassLookupName()
```

[Разбор связанной реализации](symbols-0129.md#sym-128451)

<a id="sym-128450"></a>

## CompositingTextureLookupTable_Impl::IsLookupNameAPrePassAlias

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 30 · function

```
bool CompositingTextureLookupTable_Impl::IsLookupNameAPrePassAlias(FName LookupName)
```

AST · строки 30–40

```
32 Цикл — for (int32 AliasIndex = 0; AliasIndex < UE_ARRAY_COUNT(PrePassAliases); ++AliasIndex)
34   Если (LookupName == PrePassAliases[AliasIndex])
36     Возвращает true
39 Возвращает LookupName == GetAuthoratativePrePassLookupName()
```

<a id="sym-128451"></a>

## CompositingTextureLookupTable_Impl::GetAuthoratativePrePassLookupName

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 42 · function

```
FName CompositingTextureLookupTable_Impl::GetAuthoratativePrePassLookupName()
```

AST · строки 42–45

```
44 Возвращает *CVarUserPrePassParamName->GetString()
```

<a id="sym-128452"></a>

## FCompositingTextureLookupTable::RegisterPassResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 50 · function

```
void FCompositingTextureLookupTable::RegisterPassResult(FName KeyName,UTexture * Result,const int32 InUsageTags)
```

AST · строки 50–65

```
52 Объявляет — FTaggedTexture* ExistingResult = LookupTable.Find(KeyName);
53 Если (ExistingResult && (ExistingResult->Texture == Result))
55   Обновляет ExistingResult->UsageTags операцией |= с InUsageTags
57 Иначе
59   Объявляет — FTaggedTexture TaggedTexture;
60   Записывает в TaggedTexture.UsageTags значение InUsageTags
61   Записывает в TaggedTexture.Texture значение Result
63   Вызывает LookupTable.Add(KeyName, TaggedTexture)
```

<a id="sym-128453"></a>

## FCompositingTextureLookupTable::SetMostRecentResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 67 · function

```
void FCompositingTextureLookupTable::SetMostRecentResult(UTexture * Result)
```

AST · строки 67–71

```
69 Объявляет — using namespace CompositingTextureLookupTable_Impl;
70 Вызывает RegisterPassResult(GetAuthoratativePrePassLookupName(), Result)
```

<a id="sym-128454"></a>

## FCompositingTextureLookupTable::ResetAll

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 73 · function

```
void FCompositingTextureLookupTable::ResetAll()
```

AST · строки 73–77

```
75 Вызывает Empty()
76 Вызывает ClearLinkedSearchTables()
```

<a id="sym-128455"></a>

## FCompositingTextureLookupTable::Empty

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 79 · function

```
void FCompositingTextureLookupTable::Empty(const int32 KeepTags)
```

AST · строки 79–95

```
81 Если (KeepTags == 0x00)
83   Вызывает LookupTable.Empty()
85 Иначе
87   Цикл — for (auto It = LookupTable.CreateIterator(); It; ++It)
89     Если ((It.Value().UsageTags & KeepTags) == 0x00)
91       Вызывает It.RemoveCurrent()
```

<a id="sym-128456"></a>

## FCompositingTextureLookupTable::ClearTaggedEntries

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 97 · function

```
void FCompositingTextureLookupTable::ClearTaggedEntries(const int32 UsageTags,const bool bRemove)
```

AST · строки 97–110

```
99 Цикл — for (auto It = LookupTable.CreateIterator(); It; ++It)
101   Если ((It.Value().UsageTags & UsageTags) != 0x00)
103     Записывает в It.Value().Texture значение nullptr
104     Если (bRemove)
106       Вызывает It.RemoveCurrent()
```

<a id="sym-128457"></a>

## FCompositingTextureLookupTable::Remove

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 112 · function

```
void FCompositingTextureLookupTable::Remove(UTexture * Texture)
```

AST · строки 112–121

```
114 Цикл — for (auto It = LookupTable.CreateIterator(); It; ++It)
116   Если (It.Value().Texture == Texture)
118     Вызывает It.RemoveCurrent()
```

<a id="sym-128458"></a>

## FCompositingTextureLookupTable::LinkNestedSearchTable

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 123 · function

```
void FCompositingTextureLookupTable::LinkNestedSearchTable(FName KeyName,ICompositingTextureLookupTable * NestedLookupTable)
```

Передаёт управление LinkedSearchTables.Add с аргументами KeyName, NestedLookupTable. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает LinkedSearchTables.Add(KeyName, NestedLookupTable)
```

<a id="sym-128459"></a>

## FCompositingTextureLookupTable::ClearLinkedSearchTables

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 128 · function

```
void FCompositingTextureLookupTable::ClearLinkedSearchTables()
```

Передаёт управление LinkedSearchTables.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает LinkedSearchTables.Empty()
```

<a id="sym-128460"></a>

## FCompositingTextureLookupTable::FindUsageTags

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 133 · function

```
int32 FCompositingTextureLookupTable::FindUsageTags(FName LookupName)
```

AST · строки 133–141

```
135 Объявляет — int32 UsageFlags = 0x00;
136 Если (const FTaggedTexture* TableItem = LookupTable.Find(LookupName))
138   Записывает в UsageFlags значение TableItem->UsageTags
140 Возвращает UsageFlags
```

<a id="sym-128461"></a>

## FCompositingTextureLookupTable::FindNamedPassResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 143 · function

```
bool FCompositingTextureLookupTable::FindNamedPassResult(FName LookupName,UTexture * & OutTexture) const
```

Возвращает результат FindNamedPassResult с аргументами LookupName, /*bSearchLinkedTables =*/true, OutTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FindNamedPassResult(LookupName, /*bSearchLinkedTables =*/true, OutTexture)
```

<a id="sym-128462"></a>

## FCompositingTextureLookupTable::FindNamedPassResult

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/CompositingTextureLookupTable.cpp, строка 148 · function

```
bool FCompositingTextureLookupTable::FindNamedPassResult(FName LookupName,bool bSearchLinkedTables,UTexture * & OutTexture) const
```

AST · строки 148–192

```
150 Объявляет — using namespace CompositingTextureLookupTable_Impl;
152 Объявляет — const bool bIsAskingForPrePass = IsLookupNameAPrePassAlias(LookupName);
153 Если (bIsAskingForPrePass)
155   Записывает в LookupName значение GetAuthoratativePrePassLookupName()
158 Объявляет — bool bFound = false;
159 Если (const FTaggedTexture* TableItem = LookupTable.Find(LookupName))
161   Записывает в bFound значение true
162   Записывает в OutTexture значение TableItem->Texture
164 Иначе
164   Если (bIsAskingForPrePass)
166     Записывает в bFound значение true
167     Записывает в OutTexture значение nullptr
169   Иначе
169     Если (bSearchLinkedTables)
171       Объявляет — FString SearchStr = LookupName.ToString();
173       Перебор — for (auto& SubTable : LinkedSearchTables)
175         Если (LookupName == SubTable.Key)
177           Записывает в bFound значение SubTable.Value->FindNamedPassResult(GetAuthoratativePrePassLookupName(), OutTexture)
178           Выходит из ближайшего цикла или switch — break;
180         Иначе
182           Объявляет — FString SubTablePrefix = SubTable.Key.ToString() + TEXT('.');
183           Если (SearchStr.RemoveFromStart(SubTablePrefix))
185             Записывает в bFound значение SubTable.Value->FindNamedPassResult(*SearchStr, OutTexture)
186             Выходит из ближайшего цикла или switch — break;
191 Возвращает bFound
```

<a id="sym-128463"></a>

## FPlayerViewportOverrideStack::Push

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 25 · prototype

```
void FPlayerViewportOverrideStack::Push(APlayerController * TargetController)
```

[Разбор связанной реализации](symbols-0129.md#sym-128466)

<a id="sym-128464"></a>

## FPlayerViewportOverrideStack::Pop

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 26 · prototype

```
void FPlayerViewportOverrideStack::Pop(APlayerController * TargetController)
```

[Разбор связанной реализации](symbols-0129.md#sym-128467)

<a id="sym-128465"></a>

## FPlayerViewportOverrideStack::FPlayerViewportOverride::FPlayerViewportOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 36 · function

```
FPlayerViewportOverrideStack::FPlayerViewportOverride::FPlayerViewportOverride()
```

AST · строки 36–38

```
37 Инициализирует — : PreOverrideShowFlags(ESFIM_Game), bOverridingShowFlags(false), OverrideCount(0), bPreOverrideRenderPrimitives(true)
38 Пустое тело функции.
```

<a id="sym-128466"></a>

## FPlayerViewportOverrideStack::Push

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 44 · function

```
void FPlayerViewportOverrideStack::Push(APlayerController * TargetController)
```

AST · строки 44–67

```
46 Объявляет — FPlayerViewportOverride& ActiveOverride = ActiveOverrides.FindOrAdd(TargetController);
47 Если (ActiveOverride.OverrideCount == 0)
49   Записывает в ActiveOverride.bPreOverrideRenderPrimitives значение TargetController->bRenderPrimitiveComponents
50   Записывает в TargetController->bRenderPrimitiveComponents значение false
52   Объявляет — ULocalPlayer* Player = TargetController->GetLocalPlayer();
53   Если (Player && Player->ViewportClient)
55     Объявляет — FEngineShowFlags& PlayerShowFlags = Player->ViewportClient->EngineShowFlags;
56     Записывает в ActiveOverride.PreOverrideShowFlags значение PlayerShowFlags
57     Вызывает FComposureUtils::SetEngineShowFlagsForPostprocessingOnly(PlayerShowFlags)
59     Записывает в ActiveOverride.bOverridingShowFlags значение true
61   Операция — ++ActiveOverride.OverrideCount
63 Иначе
65   Операция — ++ActiveOverride.OverrideCount
```

<a id="sym-128467"></a>

## FPlayerViewportOverrideStack::Pop

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 69 · function

```
void FPlayerViewportOverrideStack::Pop(APlayerController * TargetController)
```

AST · строки 69–90

```
71 Если (FPlayerViewportOverride* Override = ActiveOverrides.Find(TargetController))
73   Если (--Override->OverrideCount <= 0)
75     Вызывает ensure(Override->OverrideCount == 0)
76     Записывает в TargetController->bRenderPrimitiveComponents значение Override->bPreOverrideRenderPrimitives
78     Если (Override->bOverridingShowFlags)
80       Объявляет — ULocalPlayer* Player = TargetController->GetLocalPlayer();
81       Если (Player && Player->ViewportClient)
83         Записывает в Player->ViewportClient->EngineShowFlags значение Override->PreOverrideShowFlags
87     Вызывает ActiveOverrides.Remove(TargetController)
```

<a id="sym-128468"></a>

## UPlayerViewportCompositingOutput::UPlayerViewportCompositingOutput

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 101 · function

```
UPlayerViewportCompositingOutput::UPlayerViewportCompositingOutput()
```

AST · строки 101–107

```
103 Вызывает COMPOSURE_GET_MATERIAL(MaterialInterface, TonemapperBaseMat, "ReplaceTonemapper/", "ComposureReplaceTonemapperByTexture")
104 Вызывает COMPOSURE_GET_MATERIAL(MaterialInterface, PreTonemapBaseMat, "PassSetup/", "ComposureSimpleSetupMaterial")
106 Записывает в DefaultConverterClass значение UCompositingTonemapPass::StaticClass()
```

<a id="sym-128469"></a>

## UPlayerViewportCompositingOutput::~UPlayerViewportCompositingOutput

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 109 · function

```
UPlayerViewportCompositingOutput::~UPlayerViewportCompositingOutput()
```

Передаёт управление ClearViewportOverride без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает ClearViewportOverride()
```

<a id="sym-128470"></a>

## UPlayerViewportCompositingOutput::OnFrameBegin_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 114 · function

```
void UPlayerViewportCompositingOutput::OnFrameBegin_Implementation(bool bCameraCutThisFrame)
```

AST · строки 114–125

```
116 Вызывает Super::OnFrameBegin_Implementation(bCameraCutThisFrame)
118 Если (ActiveOverrideIndex != PlayerIndex || !TargetedPlayerController.IsValid())
120   Если (OverridePlayerCamera(PlayerIndex))
122     Записывает в ViewportOverrideMID значение GetBlendableMID()
```

<a id="sym-128471"></a>

## UPlayerViewportCompositingOutput::RelayOutput_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 127 · function

```
void UPlayerViewportCompositingOutput::RelayOutput_Implementation(UTexture * RenderResult,UComposurePostProcessingPassProxy * PostProcessProxy)
```

AST · строки 127–170

```
129 Ветка препроцессора — #if WITH_EDITOR
130   Записывает в PreviewResult значение RenderResult
133 Если (ViewportOverrideMID)
135   Объявляет — UTexture* OutputImage = RenderResult;
136   Если (ColorConverter && !UseBuiltInColorConversion())
138     Объявляет — const FIntPoint RenderSize(RenderResult->GetSurfaceWidth(), RenderResult->GetSurfaceWidth());
140     Объявляет — UTexture* ColorConvertResult = nullptr;
141     Если (UTextureRenderTarget2D* AsRenderTarget = Cast<UTextureRenderTarget2D>(RenderResult))
143       Записывает в ColorConvertResult значение ApplyColorTransform(RenderResult, PostProcessProxy, RenderSize, AsRenderTarget->RenderTargetFormat)
145     Иначе
147       Объявляет — ETextureRenderTargetFormat RenderFormat = RTF_RGBA16f;
148       Если (UTexture2D* AsTex2D = Cast<UTexture2D>(RenderResult))
150         Вызывает FCompositingElementPassUtils::GetTargetFormatFromPixelFormat(AsTex2D->GetPixelFormat(), RenderFormat)
152       Записывает в ColorConvertResult значение ApplyColorTransform(RenderResult, PostProcessProxy, RenderSize, RenderFormat)
155     Если (ColorConvertResult)
157       Записывает в OutputImage значение ColorConvertResult
161   Вызывает ViewportOverrideMID->SetTextureParameterValue(PlayerViewportCompDispatcher_Impl::PlayerViewportMatInputName, OutputImage)
163 Иначе
165   Ветка препроцессора — #if WITH_EDITOR
167     Записывает в PreviewResult значение ApplyColorTransform(RenderResult, PostProcessProxy)
```

<a id="sym-128472"></a>

## UPlayerViewportCompositingOutput::Reset_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 172 · function

```
void UPlayerViewportCompositingOutput::Reset_Implementation()
```

AST · строки 172–176

```
174 Вызывает ClearViewportOverride()
175 Вызывает Super::Reset_Implementation()
```

<a id="sym-128473"></a>

## UPlayerViewportCompositingOutput::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 178 · function

```
void UPlayerViewportCompositingOutput::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

AST · строки 178–188

```
181 Записывает в View.FinalPostProcessSettings.BlendableManager значение FBlendableManager()
183 Если (ViewportOverrideMID)
186   Вызывает ViewportOverrideMID->OverrideBlendableSettings(View, Weight)
```

<a id="sym-128474"></a>

## UPlayerViewportCompositingOutput::CanEditChange

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 191 · function

```
bool UPlayerViewportCompositingOutput::CanEditChange(const FProperty * InProperty) const
```

AST · строки 191–205

```
193 Если (!Super::CanEditChange(InProperty))
195   Возвращает false
198 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPlayerViewportCompositingOutput, ApplyToneCurve))
201   Возвращает ColorConverter == nullptr || ColorConverter->GetClass() == UCompositingTonemapPass::StaticClass()
204 Возвращает true
```

<a id="sym-128475"></a>

## UPlayerViewportCompositingOutput::OverridePlayerCamera

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 208 · function

```
bool UPlayerViewportCompositingOutput::OverridePlayerCamera(int32 InPlayerIndex)
```

AST · строки 208–228

```
210 Вызывает ClearViewportOverride()
212 Записывает в TargetedPlayerController значение UGameplayStatics::GetPlayerController(/*WorldContextObject =*/this, InPlayerIndex)
213 Если (TargetedPlayerController.IsValid())
215   Вызывает PlayerViewportCompDispatcher_Impl::OverrideStack.Push(TargetedPlayerController.Get())
217   Объявляет — APlayerCameraManager* PlayerCamManager = TargetedPlayerController->PlayerCameraManager;
218   Если (PlayerCamManager)
220     Объявляет — UCameraModifier* NewModifier = PlayerCamManager->AddNewCameraModifier(UPlayerCompOutputCameraModifier::StaticClass());
221     Записывает в ActiveCamModifier значение CastChecked<UPlayerCompOutputCameraModifier>(NewModifier)
222     Вызывает ActiveCamModifier->SetOwner(this)
225   Записывает в ActiveOverrideIndex значение InPlayerIndex
227 Возвращает TargetedPlayerController.IsValid()
```

<a id="sym-128476"></a>

## UPlayerViewportCompositingOutput::ClearViewportOverride

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 230 · function

```
void UPlayerViewportCompositingOutput::ClearViewportOverride()
```

AST · строки 230–246

```
232 Если (TargetedPlayerController.IsValid())
234   Объявляет — APlayerCameraManager* PlayerCamManager = TargetedPlayerController->PlayerCameraManager;
235   Если (PlayerCamManager)
237     Вызывает PlayerCamManager->RemoveCameraModifier(ActiveCamModifier)
240   Вызывает PlayerViewportCompDispatcher_Impl::OverrideStack.Pop(TargetedPlayerController.Get())
243 Записывает в ActiveCamModifier значение nullptr
244 Вызывает TargetedPlayerController.Reset()
245 Записывает в ActiveOverrideIndex значение INDEX_NONE
```

<a id="sym-128477"></a>

## UPlayerViewportCompositingOutput::GetBlendableMID

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 248 · function

```
UMaterialInstanceDynamic * UPlayerViewportCompositingOutput::GetBlendableMID()
```

AST · строки 248–261

```
250 Объявляет — UMaterialInterface* BaseMat = PreTonemapBaseMat;
251 Если (!UseBuiltInColorConversion())
253   Записывает в BaseMat значение TonemapperBaseMat
256 Если (ViewportOverrideMID == nullptr || ViewportOverrideMID->GetBaseMaterial() != BaseMat)
258   Записывает в ViewportOverrideMID значение UMaterialInstanceDynamic::Create(BaseMat, /*Outer =*/this)
260 Возвращает ViewportOverrideMID
```

<a id="sym-128478"></a>

## UPlayerViewportCompositingOutput::UseBuiltInColorConversion

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 263 · function

```
bool UPlayerViewportCompositingOutput::UseBuiltInColorConversion() const
```

AST · строки 263–269

```
268 Возвращает ColorConverter && ColorConverter->GetClass() == UCompositingTonemapPass::StaticClass()
```

<a id="sym-128479"></a>

## UPlayerCompOutputCameraModifier::SetOwner

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 274 · function

```
void UPlayerCompOutputCameraModifier::SetOwner(UPlayerViewportCompositingOutput * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–278

```
276 Записывает в Owner значение InOwner
```

<a id="sym-128480"></a>

## UPlayerCompOutputCameraModifier::ModifyCamera

Plugins/Compositing/Composure/Source/Composure/Private/CompositingElements/PlayerViewportCompositingOutput.cpp, строка 280 · function

```
bool UPlayerCompOutputCameraModifier::ModifyCamera(float,FMinimalViewInfo & InOutPOV)
```

AST · строки 280–310

```
282 Если (Owner)
284   Если (Owner->UseBuiltInColorConversion())
286     Объявляет — UCompositingTonemapPass* Tonemapper = CastChecked<UCompositingTonemapPass>(Owner->ColorConverter);
288     Вызывает FComposureTonemapperUtils::ApplyTonemapperSettings( Tonemapper->ColorGradingSettings, Tonemapper->FilmStockSettings, Tonemapper->ChromaticAberration, InOutPOV.PostProcessSettings )
296   Если (!Owner->ApplyToneCurve)
298     Записывает в InOutPOV.PostProcessSettings.bOverride_ToneCurveAmount значение true
299     Записывает в InOutPOV.PostProcessSettings.ToneCurveAmount значение 0
301     Записывает в InOutPOV.PostProcessSettings.bOverride_ExpandGamut значение true
302     Записывает в InOutPOV.PostProcessSettings.ExpandGamut значение 0
305   Вызывает InOutPOV.PostProcessSettings.AddBlendable(Owner, /*Weight =*/1.0f)
307   Возвращает true
309 Возвращает false
```

<a id="sym-128481"></a>

## DEFINE_LOG_CATEGORY

Plugins/Compositing/Composure/Source/Composure/Private/Composure.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(Composure)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-128482"></a>

## FComposure::StartupModule

Plugins/Compositing/Composure/Source/Composure/Private/Composure.cpp, строка 14 · prototype

```
void FComposure::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-128483"></a>

## FComposure::ShutdownModule

Plugins/Compositing/Composure/Source/Composure/Private/Composure.cpp, строка 15 · prototype

```
void FComposure::ShutdownModule()
```

[Разбор связанной реализации](symbols-0129.md#sym-128485)

<a id="sym-128484"></a>

## IMPLEMENT_MODULE

Plugins/Compositing/Composure/Source/Composure/Private/Composure.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FComposure,Composure)
```

Границы Ctags · строки 18–24

```
22 Пустое тело функции.
```

<a id="sym-128485"></a>

## FComposure::ShutdownModule

Plugins/Compositing/Composure/Source/Composure/Private/Composure.cpp, строка 27 · function

```
void FComposure::ShutdownModule()
```

AST · строки 27–31

```
28 Пустое тело функции.
```

<a id="sym-128486"></a>

## UComposureBlueprintLibrary::UComposureBlueprintLibrary

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 20 · function

```
UComposureBlueprintLibrary::UComposureBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–22

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-128487"></a>

## UComposureBlueprintLibrary::CreatePlayerCompositingTarget

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 26 · function

```
UComposurePlayerCompositingTarget * UComposureBlueprintLibrary::CreatePlayerCompositingTarget(UObject * WorldContextObject)
```

AST · строки 26–30

```
28 Объявляет — UObject* Outer = WorldContextObject ? WorldContextObject : GetTransientPackage();
29 Возвращает NewObject< UComposurePlayerCompositingTarget>(Outer)
```

<a id="sym-128488"></a>

## UComposureBlueprintLibrary::GetProjectionMatrixFromPostMoveSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 33 · function

```
void UComposureBlueprintLibrary::GetProjectionMatrixFromPostMoveSettings(const FComposurePostMoveSettings & PostMoveSettings,float HorizontalFOVAngle,float AspectRatio,FMatrix & ProjectionMatrix)
```

AST · строки 33–37

```
36 Записывает в ProjectionMatrix значение PostMoveSettings.GetProjectionMatrix(HorizontalFOVAngle, AspectRatio)
```

<a id="sym-128489"></a>

## UComposureBlueprintLibrary::GetCroppingUVTransformationMatrixFromPostMoveSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 40 · function

```
void UComposureBlueprintLibrary::GetCroppingUVTransformationMatrixFromPostMoveSettings(const FComposurePostMoveSettings & PostMoveSettings,float AspectRatio,FMatrix & CropingUVTransformationMatrix,FMatrix & UncropingUVTransformationMatrix)
```

Передаёт управление PostMoveSettings.GetCroppingUVTransformationMatrix с аргументами AspectRatio, &CropingUVTransformationMatrix, &UncropingUVTransformationMatrix. Сам вызов записан как отдельная инструкция.

AST · строки 40–45

```
44 Вызывает PostMoveSettings.GetCroppingUVTransformationMatrix(AspectRatio, &CropingUVTransformationMatrix, &UncropingUVTransformationMatrix)
```

<a id="sym-128490"></a>

## UComposureBlueprintLibrary::GetRedGreenUVFactorsFromChromaticAberration

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 48 · function

```
void UComposureBlueprintLibrary::GetRedGreenUVFactorsFromChromaticAberration(float ChromaticAberrationAmount,FVector2D & RedGreenUVFactors)
```

AST · строки 48–53

```
51 Записывает в RedGreenUVFactors значение FComposureUtils::GetRedGreenUVFactorsFromChromaticAberration( FMath::Clamp(ChromaticAberrationAmount, 0.f, 1.f))
```

<a id="sym-128491"></a>

## UComposureBlueprintLibrary::GetPlayerDisplayGamma

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 56 · function

```
void UComposureBlueprintLibrary::GetPlayerDisplayGamma(const APlayerCameraManager * PlayerCameraManager,float & DisplayGamma)
```

AST · строки 56–73

```
58 Записывает в DisplayGamma значение 0
59 Если (!PlayerCameraManager)
61   Завершает вызов без значения
64 Объявляет — UGameViewportClient* ViewportClient = PlayerCameraManager->PCOwner->GetLocalPlayer()->ViewportClient;
65 Если (!ViewportClient)
67   Завершает вызов без значения
70 Объявляет — FSceneViewport* SceneViewport = ViewportClient->GetGameViewport();
72 Записывает в DisplayGamma значение SceneViewport ? SceneViewport->GetDisplayGamma() : 0.0
```

<a id="sym-128492"></a>

## UComposureBlueprintLibrary::CopyCameraSettingsToSceneCapture

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 75 · function

```
void UComposureBlueprintLibrary::CopyCameraSettingsToSceneCapture(UCameraComponent * Src,USceneCaptureComponent2D * Dst,float OriginalFocalLength,float OverscanFactor)
```

AST · строки 75–115

```
77 Если (Src && Dst)
79   Вызывает Dst->SetWorldLocationAndRotation(Src->GetComponentLocation(), Src->GetComponentRotation())
81   Объявляет — FMinimalViewInfo CameraViewInfo;
82   Вызывает Src->GetCameraView(/*DeltaTime =*/0.0f, CameraViewInfo)
86   Если (UCineCameraComponent* SrcCineCameraComponent = Cast<UCineCameraComponent>(Src))
89     Если (SrcCineCameraComponent->CurrentFocalLength <= 0.0f)
91       Записывает в Dst->FOVAngle значение 0.0f
93     Иначе
95       Объявляет — const float OverscanSensorWidth = SrcCineCameraComponent->Filmback.SensorWidth * SrcCineCameraComponent->LensSettings.SqueezeFactor * OverscanFactor;
96       Записывает в Dst->FOVAngle значение FMath::RadiansToDegrees(2.0f * FMath::Atan(OverscanSensorWidth / (2.0f * OriginalFocalLength)))
99   Иначе
101     Записывает в Dst->FOVAngle значение Src->FieldOfView
104   Объявляет — const FPostProcessSettings& SrcPPSettings = CameraViewInfo.PostProcessSettings;
105   Объявляет — FPostProcessSettings& DstPPSettings = Dst->PostProcessSettings;
107   Объявляет — FWeightedBlendables DstWeightedBlendables = DstPPSettings.WeightedBlendables;
110   Записывает в DstPPSettings значение SrcPPSettings
113   Записывает в DstPPSettings.WeightedBlendables значение DstWeightedBlendables
```

<a id="sym-128493"></a>

## UComposureBlueprintLibrary::CreateComposureElement

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 117 · function

```
ACompositingElement * UComposureBlueprintLibrary::CreateComposureElement(const FName CompName,TSubclassOf<ACompositingElement> ClassType,AActor * LevelContext)
```

AST · строки 117–131

```
119 Если (ClassType)
121   Объявляет — ICompElementEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ICompElementEditorModule>("ComposureLayersEditor");
122   Объявляет — TSharedPtr<ICompElementManager> CompElementManager;
123   Если (EditorModule && (CompElementManager = EditorModule->GetCompElementManager()).IsValid())
125     Объявляет — TWeakObjectPtr<ACompositingElement> CreatedElement = CompElementManager->CreateElement(CompName, ClassType, LevelContext);
126     Вызывает CompElementManager->OnCreateNewElement(CreatedElement.Get())
127     Возвращает CreatedElement.Get()
130 Возвращает nullptr
```

<a id="sym-128494"></a>

## UComposureBlueprintLibrary::GetComposureElement

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 133 · function

```
ACompositingElement * UComposureBlueprintLibrary::GetComposureElement(const FName ElementName)
```

AST · строки 133–142

```
135 Объявляет — ICompElementEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ICompElementEditorModule>("ComposureLayersEditor");
136 Объявляет — TSharedPtr<ICompElementManager> CompElementManager;
137 Если (EditorModule && (CompElementManager = EditorModule->GetCompElementManager()).IsValid())
139   Возвращает CompElementManager->GetElement(ElementName).Get()
141 Возвращает nullptr
```

<a id="sym-128495"></a>

## UComposureBlueprintLibrary::DeleteComposureElementAndChildren

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 145 · function

```
void UComposureBlueprintLibrary::DeleteComposureElementAndChildren(const FName ElementToDelete)
```

AST · строки 145–153

```
147 Объявляет — ICompElementEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ICompElementEditorModule>("ComposureLayersEditor");
148 Объявляет — TSharedPtr<ICompElementManager> CompElementManager;
149 Если (EditorModule && (CompElementManager = EditorModule->GetCompElementManager()).IsValid())
151   Вызывает CompElementManager->DeleteElementAndChildren(ElementToDelete,false)
```

<a id="sym-128496"></a>

## UComposureBlueprintLibrary::RenameComposureElement

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 155 · function

```
bool UComposureBlueprintLibrary::RenameComposureElement(const FName OriginalName,const FName NewCompName)
```

AST · строки 155–164

```
157 Объявляет — ICompElementEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ICompElementEditorModule>("ComposureLayersEditor");
158 Объявляет — TSharedPtr<ICompElementManager> CompElementManager;
159 Если (EditorModule && (CompElementManager = EditorModule->GetCompElementManager()).IsValid())
161   Возвращает CompElementManager->RenameElement(OriginalName, NewCompName)
163 Возвращает false
```

<a id="sym-128497"></a>

## UComposureBlueprintLibrary::AttachComposureElement

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 166 · function

```
bool UComposureBlueprintLibrary::AttachComposureElement(const FName ParentName,const FName ChildName)
```

AST · строки 166–175

```
168 Объявляет — ICompElementEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ICompElementEditorModule>("ComposureLayersEditor");
169 Объявляет — TSharedPtr<ICompElementManager> CompElementManager;
170 Если (EditorModule && (CompElementManager = EditorModule->GetCompElementManager()).IsValid())
172   Возвращает CompElementManager->AttachCompElement(ParentName, ChildName)
174 Возвращает false
```

<a id="sym-128498"></a>

## UComposureBlueprintLibrary::IsComposureElementDrawing

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 177 · function

```
bool UComposureBlueprintLibrary::IsComposureElementDrawing(ACompositingElement * CompElement)
```

AST · строки 177–190

```
179 Объявляет — bool bIsDrawing = false;
180 Если (CompElement)
182   Объявляет — ICompElementEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ICompElementEditorModule>("ComposureLayersEditor");
183   Объявляет — TSharedPtr<ICompElementManager> CompElementManager;
184   Если (EditorModule && (CompElementManager = EditorModule->GetCompElementManager()).IsValid())
186     Записывает в bIsDrawing значение CompElementManager->IsDrawing(CompElement)
189 Возвращает bIsDrawing
```

<a id="sym-128499"></a>

## UComposureBlueprintLibrary::RequestRedrawComposureViewport

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 192 · function

```
void UComposureBlueprintLibrary::RequestRedrawComposureViewport()
```

AST · строки 192–200

```
194 Объявляет — ICompElementEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ICompElementEditorModule>("ComposureLayersEditor");
195 Объявляет — TSharedPtr<ICompElementManager> CompElementManager;
196 Если (EditorModule && (CompElementManager = EditorModule->GetCompElementManager()).IsValid())
198   Вызывает CompElementManager->RequestRedraw()
```

<a id="sym-128500"></a>

## UComposureBlueprintLibrary::RefreshComposureElementList

Plugins/Compositing/Composure/Source/Composure/Private/ComposureBlueprintLibrary.cpp, строка 202 · function

```
void UComposureBlueprintLibrary::RefreshComposureElementList()
```

AST · строки 202–210

```
204 Объявляет — ICompElementEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ICompElementEditorModule>("ComposureLayersEditor");
205 Объявляет — TSharedPtr<ICompElementManager> CompElementManager;
206 Если (EditorModule && (CompElementManager = EditorModule->GetCompElementManager()).IsValid())
208   Вызывает CompElementManager->RefreshElementsList()
```

<a id="sym-128501"></a>

## UComposureGameSettings::UComposureGameSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposureConfigSettings.cpp, строка 6 · function

```
UComposureGameSettings::UComposureGameSettings(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 6–20

```
7 Инициализирует — : Super(ObjectInitializer) , bSceneCapWarnOfMissingCam(true) , FallbackCompositingTexture(TEXT("/Engine/Functions/Engine_MaterialFunctions02/PivotPainter2/Black_1x1_EXR_Texture.Black_1x1_EXR_Texture"))
11 Объявляет — IConsoleManager& CVarManager = IConsoleManager::Get();
13 Вызывает CVarManager.RegisterConsoleVariableRef( TEXT("r.Composure.CompositingElements.Editor.WarnWhenSceneCaptureIsMissingCamera"), bSceneCapWarnOfMissingCam, TEXT("By default, scene capture (CG) elements rely on a camera to position themselves.\n") TEXT("To catch when one isn't set up, the editor displays a warning image.\n") TEXT("Disable this CVar to allow the capture from the element's position & orientation."), ECVF_Default)
```

<a id="sym-128502"></a>

## UComposureGameSettings::GetFallbackCompositingTexture

Plugins/Compositing/Composure/Source/Composure/Private/ComposureConfigSettings.cpp, строка 22 · function

```
UTexture * UComposureGameSettings::GetFallbackCompositingTexture()
```

AST · строки 22–30

```
24 Объявляет — UComposureGameSettings* Settings = GetMutableDefault<UComposureGameSettings>();
25 Если (!Settings->FallbackCompositingTextureObj)
27   Записывает в Settings->FallbackCompositingTextureObj значение Cast<UTexture>(Settings->FallbackCompositingTexture.TryLoad())
29 Возвращает Settings->FallbackCompositingTextureObj
```

<a id="sym-128503"></a>

## UComposureGameSettings::GetFallbackCompositingTexture

Plugins/Compositing/Composure/Source/Composure/Private/ComposureConfigSettings.h, строка 23 · prototype

```
UTexture * UComposureGameSettings::GetFallbackCompositingTexture()
```

[Разбор связанной реализации](symbols-0129.md#sym-128502)

<a id="sym-128504"></a>

## FComposureCustomVersion::FComposureCustomVersion

Plugins/Compositing/Composure/Source/Composure/Private/ComposureCustomVersion.h, строка 27 · function

```
FComposureCustomVersion::FComposureCustomVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-128505"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Compositing/Composure/Source/Composure/Private/ComposureInternals.h, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(Composure,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-128506"></a>

## ComposureLensBloomPass_Impl::ApplyBloomSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposureLensBloomPass.cpp, строка 19 · prototype

```
void ComposureLensBloomPass_Impl::ApplyBloomSettings(const FLensBloomSettings & BloomSettings,USceneCaptureComponent2D * SceneCapture,UMaterialInstanceDynamic * TonemapperMID,FName IntensityParamName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128507)

<a id="sym-128507"></a>

## ComposureLensBloomPass_Impl::ApplyBloomSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposureLensBloomPass.cpp, строка 22 · function

```
void ComposureLensBloomPass_Impl::ApplyBloomSettings(const FLensBloomSettings & BloomSettings,USceneCaptureComponent2D * SceneCapture,UMaterialInstanceDynamic * TonemapperMID,FName IntensityParamName)
```

AST · строки 22–34

```
25 Вызывает BloomSettings.ExportToPostProcessSettings(&SceneCapture->PostProcessSettings)
27 Если (TonemapperMID)
29   Вызывает TonemapperMID->SetScalarParameterValue(IntensityParamName, SceneCapture->PostProcessSettings.BloomIntensity)
33 Записывает в SceneCapture->ShowFlags.Bloom значение true
```

<a id="sym-128508"></a>

## UComposureLensBloomPass::UComposureLensBloomPass

Plugins/Compositing/Composure/Source/Composure/Private/ComposureLensBloomPass.cpp, строка 39 · function

```
UComposureLensBloomPass::UComposureLensBloomPass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–45

```
40 Инициализирует — : Super(ObjectInitializer)
43 Вызывает COMPOSURE_CREATE_DYMAMIC_MATERIAL(Material, TonemapperReplacingMID, "ReplaceTonemapper/", "ComposureReplaceTonemapperComposeBloom")
44 Записывает в TonemapperReplacement значение TonemapperReplacingMID
```

<a id="sym-128509"></a>

## UComposureLensBloomPass::SetTonemapperReplacingMaterial

Plugins/Compositing/Composure/Source/Composure/Private/ComposureLensBloomPass.cpp, строка 47 · function

```
void UComposureLensBloomPass::SetTonemapperReplacingMaterial(UMaterialInstanceDynamic * Material)
```

AST · строки 47–56

```
49 Объявляет — UMaterial* Base = Material->GetBaseMaterial();
51 Если (Base->MaterialDomain == MD_PostProcess && Base->BlendableLocation == BL_ReplacingTonemapper)
54   Записывает в TonemapperReplacement значение TonemapperReplacingMID = Material
```

<a id="sym-128510"></a>

## UComposureLensBloomPass::BloomToRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/ComposureLensBloomPass.cpp, строка 58 · function

```
void UComposureLensBloomPass::BloomToRenderTarget()
```

AST · строки 58–77

```
61 Вызывает FComposureUtils::SetEngineShowFlagsForPostprocessingOnly(SceneCapture->ShowFlags)
63 Вызывает ComposureLensBloomPass_Impl::ApplyBloomSettings(Settings, SceneCapture, TonemapperReplacingMID, TEXT("BloomIntensity"))
67 Вызывает SceneCapture->PostProcessSettings.AddBlendable(BlendableInterface, 1.0)
69 Записывает в SceneCapture->ProfilingEventName значение TEXT("ComposureLensBloomPass")
73 Объявляет — TGuardValue<bool> ViewStateGuard(SceneCapture->bAlwaysPersistRenderingState, true);
76 Вызывает SceneCapture->CaptureScene()
```

<a id="sym-128511"></a>

## UComposureLensBloomPassPolicy::UComposureLensBloomPassPolicy

Plugins/Compositing/Composure/Source/Composure/Private/ComposureLensBloomPass.cpp, строка 82 · function

```
UComposureLensBloomPassPolicy::UComposureLensBloomPassPolicy()
```

AST · строки 82–86

```
83 Инициализирует — : BloomIntensityParamName(TEXT("BloomIntensity"))
85 Вызывает COMPOSURE_GET_MATERIAL(Material, ReplacementMaterial, "ReplaceTonemapper/", "ComposureReplaceTonemapperComposeBloom")
```

<a id="sym-128512"></a>

## UComposureLensBloomPassPolicy::SetupPostProcess_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/ComposureLensBloomPass.cpp, строка 88 · function

```
void UComposureLensBloomPassPolicy::SetupPostProcess_Implementation(USceneCaptureComponent2D * SceneCapture,UMaterialInterface * & OutTonemapperOverride)
```

AST · строки 88–104

```
90 Если (ReplacementMaterial)
92   Если (!TonemapperReplacmentMID || TonemapperReplacmentMID->GetBaseMaterial() != ReplacementMaterial)
94     Записывает в TonemapperReplacmentMID значение UMaterialInstanceDynamic::Create(ReplacementMaterial, this)
97 Иначе
99   Записывает в TonemapperReplacmentMID значение nullptr
101 Записывает в OutTonemapperOverride значение TonemapperReplacmentMID
103 Вызывает ComposureLensBloomPass_Impl::ApplyBloomSettings(Settings, SceneCapture, TonemapperReplacmentMID, BloomIntensityParamName)
```

<a id="sym-128513"></a>

## AComposurePipelineBaseActor::AComposurePipelineBaseActor

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePipelineBaseActor.cpp, строка 18 · function

```
AComposurePipelineBaseActor::AComposurePipelineBaseActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–31

```
19 Инициализирует — : Super(ObjectInitializer) , bAutoRun(true) #if WITH_EDITOR , bRunInEditor(true)
25 Записывает в PrimaryActorTick.bCanEverTick значение true
27 Если (!HasAnyFlags(RF_ClassDefaultObject))
29   Записывает в ViewExtension значение FSceneViewExtensions::NewExtension<FComposureViewExtension>(this)
```

<a id="sym-128514"></a>

## AComposurePipelineBaseActor::RerunConstructionScripts

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePipelineBaseActor.cpp, строка 34 · function

```
void AComposurePipelineBaseActor::RerunConstructionScripts()
```

AST · строки 34–44

```
36 Если (GEditor && GEditor->bIsSimulatingInEditor)
40   Завершает вызов без значения
43 Вызывает Super::RerunConstructionScripts()
```

<a id="sym-128515"></a>

## AComposurePipelineBaseActor::IsActivelyRunning_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePipelineBaseActor.cpp, строка 47 · function

```
bool AComposurePipelineBaseActor::IsActivelyRunning_Implementation() const
```

AST с фрагментами · строки 47–72

```
49 Объявляет — UWorld* MyWorld = GetWorld();
50 Ветка препроцессора — #if !WITH_EDITOR
51   Объявляет — bool bActive = true;
52   Ветка препроцессора — #else
53     Объявляет — bool bActive = !IsAutoRunSuspended();
55     Если (MyWorld && MyWorld->WorldType == EWorldType::Editor)
57       Обновляет bActive операцией &= с bRunInEditor
59   Фрагмент с неоднозначным синтаксисом — else
62 Обновляет bActive операцией &= с MyWorld && MyWorld->IsGameWorld()
64 Обновляет bActive операцией &= с bAutoRun && !HasAnyFlags(RF_ClassDefaultObject)
66 Если (ULevel* MyLevel = GetLevel())
68   Обновляет bActive операцией &= с FLevelUtils::IsLevelVisible(MyLevel) && FLevelUtils::IsLevelLoaded(MyLevel)
71 Возвращает bActive
```

<a id="sym-128516"></a>

## AComposurePipelineBaseActor::IsAutoRunSuspended

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePipelineBaseActor.cpp, строка 75 · function

```
bool AComposurePipelineBaseActor::IsAutoRunSuspended() const
```

AST · строки 75–82

```
77 Объявляет — UWorld* MyWorld = GetWorld();
78 Объявляет — const bool bIsEditorInstance = (MyWorld && MyWorld->WorldType == EWorldType::Editor);
80 Объявляет — const bool bIsPIEing = GEditor && (GEditor->PlayWorld != nullptr);
81 Возвращает bIsEditorInstance && bIsPIEing && CVarSuspendEditorInstancesWithPIE.GetValueOnGameThread()
```

<a id="sym-128517"></a>

## AComposurePipelineBaseActor::EnqueueRendering_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePipelineBaseActor.cpp, строка 86 · function

```
void AComposurePipelineBaseActor::EnqueueRendering_Implementation(bool)
```

AST · строки 86–89

```
87 Пустое тело функции.
```

<a id="sym-128518"></a>

## UComposurePlayerCompositingCameraModifier::ModifyCamera

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingCameraModifier.h, строка 26 · prototype

```
bool UComposurePlayerCompositingCameraModifier::ModifyCamera(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-0129.md#sym-128522)

Комментарий исходника

```
Begins UCameraModifier
```

<a id="sym-128519"></a>

## UComposurePlayerCompositingCameraModifier::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingCameraModifier.h, строка 30 · prototype

```
void UComposurePlayerCompositingCameraModifier::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128523)

Комментарий исходника

```
Begins IBlendableInterface
```

<a id="sym-128520"></a>

## UComposurePlayerCompositingInterface::UComposurePlayerCompositingInterface

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingInterface.cpp, строка 5 · function

```
UComposurePlayerCompositingInterface::UComposurePlayerCompositingInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–7

```
6 Инициализирует — : Super(ObjectInitializer)
7 Пустое тело функции.
```

<a id="sym-128521"></a>

## UComposurePlayerCompositingCameraModifier::UComposurePlayerCompositingCameraModifier

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 19 · function

```
UComposurePlayerCompositingCameraModifier::UComposurePlayerCompositingCameraModifier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer) , Target(nullptr)
22 Пустое тело функции.
```

<a id="sym-128522"></a>

## UComposurePlayerCompositingCameraModifier::ModifyCamera

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 24 · function

```
bool UComposurePlayerCompositingCameraModifier::ModifyCamera(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

AST · строки 24–32

```
26 Вызывает check(Target)
30 Вызывает InOutPOV.PostProcessSettings.AddBlendable(this, /* Weight = */ 1.0f)
31 Возвращает true
```

<a id="sym-128523"></a>

## UComposurePlayerCompositingCameraModifier::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 34 · function

```
void UComposurePlayerCompositingCameraModifier::OverrideBlendableSettings(FSceneView & View,float Weight) const
```

AST · строки 34–40

```
36 Вызывает check(Target)
39 Вызывает Target->OverrideBlendableSettings(View, Weight)
```

<a id="sym-128524"></a>

## UComposurePlayerCompositingTarget::UComposurePlayerCompositingTarget

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 44 · function

```
UComposurePlayerCompositingTarget::UComposurePlayerCompositingTarget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–51

```
45 Инициализирует — : Super( ObjectInitializer ) , PlayerCameraManager(nullptr) , PlayerCameraModifier(nullptr) , EngineShowFlagsBackup(ESFIM_Game)
50 Вызывает COMPOSURE_CREATE_DYMAMIC_MATERIAL(Material, ReplaceTonemapperMID, "ReplaceTonemapper/", "ComposureReplaceTonemapperByTexture")
```

<a id="sym-128525"></a>

## UComposurePlayerCompositingTarget::~UComposurePlayerCompositingTarget

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 53 · function

```
UComposurePlayerCompositingTarget::~UComposurePlayerCompositingTarget()
```

Передаёт управление check с аргументами !PlayerCameraManager. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает check(!PlayerCameraManager)
```

<a id="sym-128526"></a>

## UComposurePlayerCompositingTarget::SetPlayerCameraManager

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 58 · function

```
APlayerCameraManager * UComposurePlayerCompositingTarget::SetPlayerCameraManager(APlayerCameraManager * InPlayerCameraManager)
```

AST · строки 58–103

```
60 Если (InPlayerCameraManager == PlayerCameraManager)
62   Возвращает InPlayerCameraManager
64 Иначе
64   Если (PlayerCameraManager)
67     Вызывает check(PlayerCameraModifier)
68     Вызывает PlayerCameraManager->RemoveCameraModifier(PlayerCameraModifier)
69     Записывает в PlayerCameraModifier значение nullptr
72     Записывает в PlayerCameraManager->PCOwner->bRenderPrimitiveComponents значение true
75     Объявляет — UGameViewportClient* ViewportClient = PlayerCameraManager->PCOwner->GetLocalPlayer()->ViewportClient;
76     Если (ViewportClient)
78       Записывает в ViewportClient->EngineShowFlags значение EngineShowFlagsBackup
82 Записывает в PlayerCameraManager значение InPlayerCameraManager
84 Если (PlayerCameraManager)
87   Вызывает check(PlayerCameraManager->PCOwner)
88   Записывает в PlayerCameraManager->PCOwner->bRenderPrimitiveComponents значение false
91   Вызывает check(!PlayerCameraModifier)
92   Записывает в PlayerCameraModifier значение Cast<UComposurePlayerCompositingCameraModifier>( PlayerCameraManager->AddNewCameraModifier(UComposurePlayerCompositingCameraModifier::StaticClass()))
94   Записывает в PlayerCameraModifier->Target значение this
97   Объявляет — FEngineShowFlags& EngineShowFlags = PlayerCameraManager->PCOwner->GetLocalPlayer()->ViewportClient->EngineShowFlags;
98   Записывает в EngineShowFlagsBackup значение EngineShowFlags
99   Вызывает FComposureUtils::SetEngineShowFlagsForPostprocessingOnly(EngineShowFlags)
102 Возвращает InPlayerCameraManager
```

<a id="sym-128527"></a>

## UComposurePlayerCompositingTarget::SetRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 105 · function

```
void UComposurePlayerCompositingTarget::SetRenderTarget(UTextureRenderTarget2D * RenderTarget)
```

AST · строки 105–108

```
107 Вызывает ReplaceTonemapperMID->SetTextureParameterValue(TEXT("Input"), RenderTarget)
```

<a id="sym-128528"></a>

## UComposurePlayerCompositingTarget::FinishDestroy

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 110 · function

```
void UComposurePlayerCompositingTarget::FinishDestroy()
```

AST · строки 110–115

```
112 Вызывает SetPlayerCameraManager(nullptr)
114 Вызывает Super::FinishDestroy()
```

<a id="sym-128529"></a>

## UComposurePlayerCompositingTarget::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 117 · function

```
void UComposurePlayerCompositingTarget::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

AST · строки 117–124

```
120 Записывает в View.FinalPostProcessSettings.BlendableManager значение FBlendableManager()
123 Вызывает ReplaceTonemapperMID->OverrideBlendableSettings(View, Weight)
```

<a id="sym-128530"></a>

## UComposureCompositingTargetComponent::UComposureCompositingTargetComponent

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 134 · function

```
UComposureCompositingTargetComponent::UComposureCompositingTargetComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 134–142

```
135 Инициализирует — : Super(ObjectInitializer)
137 Записывает в bAutoActivate значение true
139 Ветка препроцессора — #if WITH_EDITOR
140   Вызывает COMPOSURE_GET_TEXTURE(Texture, CompilerErrImage, "Debug/", "T_CompilerError")
```

<a id="sym-128531"></a>

## UComposureCompositingTargetComponent::SetDisplayTexture

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 144 · function

```
void UComposureCompositingTargetComponent::SetDisplayTexture(UTexture * InDisplayTexture)
```

Выполняет присваивание DisplayTexture из InDisplayTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в DisplayTexture значение InDisplayTexture
```

<a id="sym-128532"></a>

## UComposureCompositingTargetComponent::IsPreviewing

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 150 · function

```
bool UComposureCompositingTargetComponent::IsPreviewing() const
```

AST · строки 150–154

```
152 Вызывает ensure(PreviewCount >= 0)
153 Возвращает PreviewCount > 0
```

<a id="sym-128533"></a>

## UComposureCompositingTargetComponent::GetEditorPreviewInfo

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 156 · function

```
bool UComposureCompositingTargetComponent::GetEditorPreviewInfo(float,FMinimalViewInfo & ViewOut)
```

AST · строки 156–165

```
158 Если (DisplayTexture != nullptr)
160   Записывает в ViewOut.AspectRatio значение DisplayTexture->GetSurfaceWidth() / DisplayTexture->GetSurfaceHeight()
162 Записывает в ViewOut.bConstrainAspectRatio значение true
164 Возвращает true
```

<a id="sym-128534"></a>

## UComposureCompositingTargetComponent::GetCustomEditorPreviewWidget

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 167 · function

```
TSharedPtr<SWidget> UComposureCompositingTargetComponent::GetCustomEditorPreviewWidget()
```

AST · строки 167–175

```
169 Объявляет — TSharedPtr<SWidget> PreviewWidget;
170 Если (ICompositingEditor* CompositingEditor = ICompositingEditor::Get())
172   Записывает в PreviewWidget значение CompositingEditor->ConstructCompositingPreviewPane(TWeakUIntrfacePtr<ICompEditorImagePreviewInterface>(this))
174 Возвращает PreviewWidget
```

<a id="sym-128535"></a>

## UComposureCompositingTargetComponent::OnBeginPreview

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 177 · function

```
void UComposureCompositingTargetComponent::OnBeginPreview()
```

AST · строки 177–180

```
179 Операция — ++PreviewCount
```

<a id="sym-128536"></a>

## UComposureCompositingTargetComponent::GetEditorPreviewImage

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 182 · function

```
UTexture * UComposureCompositingTargetComponent::GetEditorPreviewImage()
```

AST · строки 182–206

```
184 Объявляет — UTexture* PreviewImage = DisplayTexture;
186 Объявляет — bool bActorHasCompileError = false;
187 Если (AActor* MyOwner = GetOwner())
189   Объявляет — UClass* ActorClass = MyOwner->GetClass();
190   Если (ActorClass && ActorClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
192     Если (UBlueprint* Blueprint = Cast<UBlueprint>(ActorClass->ClassGeneratedBy))
194       Если ((bHasCompilerError && Blueprint->Status == EBlueprintStatus::BS_Dirty) || (Blueprint->Status == EBlueprintStatus::BS_Error || Blueprint->Status == EBlueprintStatus::BS_Unknown))
197         Записывает в PreviewImage значение CompilerErrImage
198         Записывает в bActorHasCompileError значение true
203 Записывает в bHasCompilerError значение bActorHasCompileError
205 Возвращает PreviewImage
```

<a id="sym-128537"></a>

## UComposureCompositingTargetComponent::OnEndPreview

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePlayerCompositingTarget.cpp, строка 208 · function

```
void UComposureCompositingTargetComponent::OnEndPreview()
```

AST · строки 208–211

```
210 Операция — --PreviewCount
```

<a id="sym-128538"></a>

## FComposurePostMoveSettings::GetProjectionMatrix

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostMoves.cpp, строка 7 · function

```
FMatrix FComposurePostMoveSettings::GetProjectionMatrix(float HorizontalFOVAngle,float AspectRatio) const
```

AST · строки 7–61

```
9 Объявляет — float HalfFOV = 0.5 * FMath::DegreesToRadians(HorizontalFOVAngle);
11 Объявляет — FMatrix OriginalProjectionMatrix = FReversedZPerspectiveMatrix( HalfFOV, HalfFOV, /* XAxisMultiplier = */ 1.0, /* YAxisMultiplier = */ AspectRatio, GNearClippingPlane, GNearClippingPlane);
19 Объявляет — FVector2D NormalizedViewRect = FMath::Tan(HalfFOV) * FVector2D(1, 1 / AspectRatio);
20 Объявляет — FVector2D NormalizedPostMoveTranslation = 2.0 * NormalizedViewRect * Translation;
21 Объявляет — FVector2D NormalizedPivot = NormalizedViewRect * (Pivot - 0.5) * FVector2D(2, 2);
23 Объявляет — FMatrix ScaleMatrix( FPlane(Scale, 0, 0, 0), FPlane(0, Scale, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1));
29 Объявляет — FMatrix PreRotationMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(-NormalizedPivot.X, -NormalizedPivot.Y, 1, 0), FPlane(0, 0, 0, 1));
35 Объявляет — float Rotation = FMath::DegreesToRadians(RotationAngle);
36 Объявляет — FMatrix RotationMatrix( FPlane(FMath::Cos(Rotation), FMath::Sin(Rotation), 0, 0), FPlane(-FMath::Sin(Rotation), FMath::Cos(Rotation), 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1));
42 Объявляет — FMatrix PostRotationMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(NormalizedPivot.X, NormalizedPivot.Y, 1, 0), FPlane(0, 0, 0, 1));
48 Объявляет — FMatrix TranslateMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(NormalizedPostMoveTranslation.X, NormalizedPostMoveTranslation.Y, 1, 0), FPlane(0, 0, 0, 1));
54 Возвращает PreRotationMatrix * ScaleMatrix * RotationMatrix * PostRotationMatrix * TranslateMatrix * OriginalProjectionMatrix
```

<a id="sym-128539"></a>

## FComposurePostMoveSettings::GetCroppingUVTransformationMatrix

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostMoves.cpp, строка 63 · function

```
void FComposurePostMoveSettings::GetCroppingUVTransformationMatrix(float AspectRatio,FMatrix * OutCropingUVTransformationMatrix,FMatrix * OutUncropingUVTransformationMatrix) const
```

AST · строки 63–139

```
68 Объявляет — FVector2D UVSpacePivot = FVector2D(Pivot.X, 1.0 - Pivot.Y);
69 Объявляет — FMatrix ScaleMatrix( FPlane(1 / Scale, 0, 0, 0), FPlane(0, 1 / Scale, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1));
75 Объявляет — FMatrix PreRotationMatrix( FPlane(1, 0, 0, 0), FPlane(0, AspectRatio, 0, 0), FPlane(0, 0, 1, 0), FPlane(UVSpacePivot.X, UVSpacePivot.Y, 0, 1));
81 Объявляет — float Rotation = FMath::DegreesToRadians(RotationAngle);
82 Объявляет — FMatrix RotationMatrix( FPlane(FMath::Cos(Rotation), FMath::Sin(Rotation), 0, 0), FPlane(-FMath::Sin(Rotation), FMath::Cos(Rotation), 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1));
88 Объявляет — FMatrix PostRotationMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1 / AspectRatio, 0, 0), FPlane(0, 0, 1, 0), FPlane(-UVSpacePivot.X, -UVSpacePivot.Y / AspectRatio, 0, 1));
94 Объявляет — FMatrix TranslateMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 1, 0), FPlane(-Translation.X, Translation.Y, 0, 1));
100 Объявляет — FMatrix InverseScaleMatrix( FPlane(Scale, 0, 0, 0), FPlane(0, Scale, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1));
106 Объявляет — FMatrix InverseRotationMatrix( FPlane(FMath::Cos(Rotation), -FMath::Sin(Rotation), 0, 0), FPlane(FMath::Sin(Rotation), FMath::Cos(Rotation), 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1));
112 Объявляет — FMatrix CropingUVTransformationMatrix = TranslateMatrix * PostRotationMatrix * RotationMatrix * ScaleMatrix * PreRotationMatrix;
119 Если (OutCropingUVTransformationMatrix)
121   Записывает в *OutCropingUVTransformationMatrix значение CropingUVTransformationMatrix
124 Если (OutUncropingUVTransformationMatrix)
126   Записывает в *OutUncropingUVTransformationMatrix значение PostRotationMatrix * InverseRotationMatrix * InverseScaleMatrix * PreRotationMatrix
132   Записывает в OutUncropingUVTransformationMatrix->M[3][0] значение -( OutUncropingUVTransformationMatrix->M[0][0] * CropingUVTransformationMatrix.M[3][0] + OutUncropingUVTransformationMatrix->M[1][0] * CropingUVTransformationMatrix.M[3][1])
135   Записывает в OutUncropingUVTransformationMatrix->M[3][1] значение -( OutUncropingUVTransformationMatrix->M[0][1] * CropingUVTransformationMatrix.M[3][0] + OutUncropingUVTransformationMatrix->M[1][1] * CropingUVTransformationMatrix.M[3][1])
```

<a id="sym-128540"></a>

## UComposurePostProcessBlendable::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessBlendable.h, строка 22 · prototype

```
void UComposurePostProcessBlendable::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128542)

Комментарий исходника

```
Begins IBlendableInterface
```

<a id="sym-128541"></a>

## UComposurePostProcessBlendable::UComposurePostProcessBlendable

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 14 · function

```
UComposurePostProcessBlendable::UComposurePostProcessBlendable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer) , Target(nullptr)
17 Пустое тело функции.
```

<a id="sym-128542"></a>

## UComposurePostProcessBlendable::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 19 · function

```
void UComposurePostProcessBlendable::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

AST · строки 19–23

```
21 Вызывает check(Target)
22 Вызывает Target->OverrideBlendableSettings(View, Weight)
```

<a id="sym-128543"></a>

## UComposurePostProcessPass::UComposurePostProcessPass

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 26 · function

```
UComposurePostProcessPass::UComposurePostProcessPass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–38

```
27 Инициализирует — : Super( ObjectInitializer ) , SceneCapture(nullptr) , BlendableInterface(nullptr)
31 Записывает в bWantsInitializeComponent значение true
34 Вызывает COMPOSURE_GET_MATERIAL(Material, SetupMaterial, "PassSetup/", "ComposureBeforeTranslucencySetBlack")
35 Вызывает SetSetupMaterial(SetupMaterial)
37 Записывает в bAutoActivate значение true
```

<a id="sym-128544"></a>

## UComposurePostProcessPass::SetSetupMaterial

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 40 · function

```
void UComposurePostProcessPass::SetSetupMaterial(UMaterialInterface * Material)
```

AST · строки 40–64

```
42 Если (!Material)
44   Вызывает UE_LOGF(Composure, Error, "Can't set setup a null material to a UComposurePostProcessPass.")
45   Завершает вызов без значения
47 Объявляет — UMaterial* BaseMaterial = Material->GetMaterial();
48 Если (BaseMaterial->MaterialDomain != MD_PostProcess)
50   Вызывает UE_LOGF(Composure, Error, "Can't set setup material %ls: is not in the post process domain.", *BaseMaterial->GetName())
53   Завершает вызов без значения
55 Иначе
55   Если (Material->GetBlendableLocation(BaseMaterial) != BL_SceneColorBeforeDOF)
57     Вызывает UE_LOGF(Composure, Error, "Can't set setup material %ls: is not at the before translucency post process location.", *BaseMaterial->GetName())
60     Завершает вызов без значения
63 Записывает в SetupMaterial значение Material
```

<a id="sym-128545"></a>

## UComposurePostProcessPass::GetOutputRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 66 · function

```
UTextureRenderTarget2D * UComposurePostProcessPass::GetOutputRenderTarget() const
```

AST · строки 66–69

```
68 Возвращает SceneCapture->TextureTarget
```

<a id="sym-128546"></a>

## UComposurePostProcessPass::SetOutputRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 71 · function

```
void UComposurePostProcessPass::SetOutputRenderTarget(UTextureRenderTarget2D * RenderTarget)
```

AST · строки 71–77

```
73 Если (SceneCapture)
75   Записывает в SceneCapture->TextureTarget значение RenderTarget
```

<a id="sym-128547"></a>

## UComposurePostProcessPass::Activate

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 79 · function

```
void UComposurePostProcessPass::Activate(bool bReset)
```

AST · строки 79–109

```
81 Вызывает Super::Activate(bReset)
83 Если (IsActive())
85   Если (SceneCapture == nullptr)
87     Записывает в SceneCapture значение NewObject<USceneCaptureComponent2D>(this, TEXT("SceneCapture"))
89     Вызывает SceneCapture->AttachToComponent(this, FAttachmentTransformRules::KeepRelativeTransform)
91     Записывает в SceneCapture->PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
93     Записывает в SceneCapture->bCaptureEveryFrame значение false
94     Записывает в SceneCapture->bCaptureOnMovement значение false
95     Записывает в SceneCapture->bUseRayTracingIfEnabled значение true
97     Записывает в SceneCapture->CaptureSource значение SCS_FinalColorLDR
99     Вызывает SceneCapture->RegisterComponent()
102   Если (BlendableInterface == nullptr)
105     Записывает в BlendableInterface значение NewObject<UComposurePostProcessBlendable>(this, TEXT("PostProcessBlendable"))
106     Записывает в BlendableInterface->Target значение this
```

<a id="sym-128548"></a>

## UComposurePostProcessPass::Deactivate

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 111 · function

```
void UComposurePostProcessPass::Deactivate()
```

AST · строки 111–126

```
113 Вызывает Super::Deactivate()
115 Если (BlendableInterface)
117   Записывает в BlendableInterface->Target значение nullptr
118   Записывает в BlendableInterface значение nullptr
121 Если (SceneCapture)
123   Вызывает SceneCapture->DestroyComponent()
124   Записывает в SceneCapture значение nullptr
```

<a id="sym-128549"></a>

## UComposurePostProcessPass::OnComponentDestroyed

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 128 · function

```
void UComposurePostProcessPass::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 128–143

```
130 Если (BlendableInterface)
132   Записывает в BlendableInterface->Target значение nullptr
133   Записывает в BlendableInterface значение nullptr
136 Если (SceneCapture)
138   Вызывает SceneCapture->DestroyComponent()
139   Записывает в SceneCapture значение nullptr
142 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-128550"></a>

## UComposurePostProcessPass::OverrideBlendableSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessPass.cpp, строка 145 · function

```
void UComposurePostProcessPass::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

AST · строки 145–160

```
148 Записывает в View.FinalPostProcessSettings.BlendableManager значение FBlendableManager()
151 Если (ensure(SetupMaterial))
153   Вызывает SetupMaterial->OverrideBlendableSettings(View, Weight)
156 Если (TonemapperReplacement)
158   Вызывает TonemapperReplacement->OverrideBlendableSettings(View, Weight)
```

<a id="sym-128551"></a>

## UComposurePostProcessPassPolicy::SetupPostProcess_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessingPassProxy.cpp, строка 16 · function

```
void UComposurePostProcessPassPolicy::SetupPostProcess_Implementation(USceneCaptureComponent2D *,UMaterialInterface * & OutTonemapperOverride)
```

AST · строки 16–20

```
18 Вызывает ensureMsgf(false, TEXT("'%s' is not properly overriding/implementing SetupPostProcess()."), *GetClass()->GetName())
19 Записывает в OutTonemapperOverride значение nullptr
```

<a id="sym-128552"></a>

## UComposurePostProcessingPassProxy::UComposurePostProcessingPassProxy

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessingPassProxy.cpp, строка 25 · function

```
UComposurePostProcessingPassProxy::UComposurePostProcessingPassProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–29

```
26 Инициализирует — : Super(ObjectInitializer)
28 Вызывает COMPOSURE_CREATE_DYMAMIC_MATERIAL(Material, SetupMID, "PassSetup/", "ComposureSimpleSetupMaterial")
```

<a id="sym-128553"></a>

## UComposurePostProcessingPassProxy::PostInitProperties

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessingPassProxy.cpp, строка 31 · function

```
void UComposurePostProcessingPassProxy::PostInitProperties()
```

AST · строки 31–35

```
33 Вызывает Super::PostInitProperties()
34 Записывает в SetupMaterial значение SetupMID
```

<a id="sym-128554"></a>

## UComposurePostProcessingPassProxy::PostLoad

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessingPassProxy.cpp, строка 37 · function

```
void UComposurePostProcessingPassProxy::PostLoad()
```

AST · строки 37–44

```
39 Вызывает Super::PostLoad()
43 Записывает в SetupMaterial значение SetupMID
```

<a id="sym-128555"></a>

## UComposurePostProcessingPassProxy::Execute

Plugins/Compositing/Composure/Source/Composure/Private/ComposurePostProcessingPassProxy.cpp, строка 46 · function

```
void UComposurePostProcessingPassProxy::Execute(UTexture * PrePassInput,UComposurePostProcessPassPolicy * PostProcessPass)
```

AST · строки 46–99

```
48 Если (SetupMaterial)
50   Если (!SetupMID || SetupMID->GetBaseMaterial() != SetupMaterial->GetBaseMaterial())
52     Записывает в SetupMID значение UMaterialInstanceDynamic::Create(SetupMaterial, this)
54   Вызывает SetupMID->SetTextureParameterValue(TEXT("Input"), PrePassInput)
56 Иначе
58   Записывает в SetupMID значение nullptr
60 Объявляет — TGuardValue<decltype(SetupMaterial)> SetupMatGuard(SetupMaterial, SetupMID);
62 Если (PostProcessPass && SceneCapture)
65   Вызывает FComposureUtils::SetEngineShowFlagsForPostprocessingOnly(SceneCapture->ShowFlags)
67   Объявляет — UMaterialInterface* TonemapperOverride = nullptr;
68   Вызывает PostProcessPass->SetupPostProcess(SceneCapture, TonemapperOverride)
70   Объявляет — bool bUseTonemapperOverride = true;
71   Если (TonemapperOverride)
73     Объявляет — UMaterial* OverrideMat = TonemapperOverride->GetBaseMaterial();
74     Если (OverrideMat->MaterialDomain != MD_PostProcess || OverrideMat->BlendableLocation != BL_ReplacingTonemapper)
76       Записывает в bUseTonemapperOverride значение false
77       Вызывает UE_CLOGF(OverrideMat != nullptr, Composure, Warning, "Invalid tonemapper override supplied from: '%ls'", *PostProcessPass->GetClass()->GetName())
80   Объявляет — TGuardValue<decltype(TonemapperReplacement)> TonemapperReplacementGuard(TonemapperReplacement, bUseTonemapperOverride ? TonemapperOverride : nullptr);
83   Вызывает SceneCapture->ClearShowOnlyComponents()
84   Записывает в SceneCapture->PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
88   Вызывает SceneCapture->PostProcessSettings.AddBlendable(BlendableInterface, 1.0)
90   Записывает в SceneCapture->ProfilingEventName значение PostProcessPass->GetClass()->GetName()
94   Объявляет — TGuardValue<bool> ViewStateGuard(SceneCapture->bAlwaysPersistRenderingState, true);
97   Вызывает SceneCapture->CaptureScene()
```

<a id="sym-128556"></a>

## FComposureTonemapperUtils::ApplyTonemapperSettings

Plugins/Compositing/Composure/Source/Composure/Private/ComposureTonemapperPass.cpp, строка 12 · function

```
void FComposureTonemapperUtils::ApplyTonemapperSettings(const FColorGradingSettings & ColorGradingSettings,const FFilmStockSettings & FilmStockSettings,const float ChromaticAberration,FPostProcessSettings & OutSettings)
```

AST · строки 12–37

```
15 Вызывает ColorGradingSettings.ExportToPostProcessSettings(&OutSettings)
16 Вызывает FilmStockSettings.ExportToPostProcessSettings(&OutSettings)
20 Записывает в OutSettings.bOverride_SceneColorTint значение true
21 Записывает в OutSettings.SceneColorTint значение FLinearColor::White
23 Записывает в OutSettings.bOverride_VignetteIntensity значение true
24 Записывает в OutSettings.VignetteIntensity значение 0
26 Записывает в OutSettings.bOverride_FilmGrainIntensity значение true
27 Записывает в OutSettings.FilmGrainIntensity значение 0
29 Записывает в OutSettings.bOverride_BloomDirtMask значение true
30 Записывает в OutSettings.BloomDirtMask значение nullptr
31 Записывает в OutSettings.bOverride_BloomDirtMaskIntensity значение true
32 Записывает в OutSettings.BloomDirtMaskIntensity значение 0
35 Записывает в OutSettings.bOverride_SceneFringeIntensity значение true
36 Записывает в OutSettings.SceneFringeIntensity значение ChromaticAberration
```

<a id="sym-128557"></a>

## UComposureTonemapperPass::UComposureTonemapperPass

Plugins/Compositing/Composure/Source/Composure/Private/ComposureTonemapperPass.cpp, строка 42 · function

```
UComposureTonemapperPass::UComposureTonemapperPass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–49

```
43 Инициализирует — : Super(ObjectInitializer)
46 Записывает в TonemapperReplacement значение nullptr
48 Записывает в ChromaticAberration значение 0.0
```

<a id="sym-128558"></a>

## UComposureTonemapperPass::TonemapToRenderTarget

Plugins/Compositing/Composure/Source/Composure/Private/ComposureTonemapperPass.cpp, строка 51 · function

```
void UComposureTonemapperPass::TonemapToRenderTarget()
```

AST · строки 51–71

```
54 Вызывает FComposureUtils::SetEngineShowFlagsForPostprocessingOnly(SceneCapture->ShowFlags)
56 Вызывает FComposureTonemapperUtils::ApplyTonemapperSettings(ColorGradingSettings, FilmStockSettings, ChromaticAberration, SceneCapture->PostProcessSettings)
61 Вызывает SceneCapture->PostProcessSettings.AddBlendable(BlendableInterface, 1.0)
63 Записывает в SceneCapture->ProfilingEventName значение TEXT("ComposureTonemapperPass")
67 Объявляет — TGuardValue<bool> ViewStateGuard(SceneCapture->bAlwaysPersistRenderingState, true);
70 Вызывает SceneCapture->CaptureScene()
```

<a id="sym-128559"></a>

## UComposureTonemapperPassPolicy::SetupPostProcess_Implementation

Plugins/Compositing/Composure/Source/Composure/Private/ComposureTonemapperPass.cpp, строка 76 · function

```
void UComposureTonemapperPassPolicy::SetupPostProcess_Implementation(USceneCaptureComponent2D * SceneCapture,UMaterialInterface * & OutTonemapperOverride)
```

AST · строки 76–83

```
79 Записывает в OutTonemapperOverride значение nullptr
81 Вызывает FComposureTonemapperUtils::ApplyTonemapperSettings(ColorGradingSettings, FilmStockSettings, ChromaticAberration, SceneCapture->PostProcessSettings)
```

<a id="sym-128560"></a>

## SetUVMatrix

Plugins/Compositing/Composure/Source/Composure/Private/ComposureUVMap.cpp, строка 9 · function

```
void SetUVMatrix(class UMaterialInstanceDynamic * MID,const FName & Matrix2x2ParameterName,const FName & Translate2x2ParameterName,const FMatrix & UVMatrix)
```

AST · строки 9–30

```
15 Объявляет — FLinearColor Matrix2x2;
16 Объявляет — FLinearColor Translate;
18 Записывает в Matrix2x2.R значение UVMatrix.M[0][0]
19 Записывает в Matrix2x2.G значение UVMatrix.M[0][1]
20 Записывает в Matrix2x2.B значение UVMatrix.M[1][0]
21 Записывает в Matrix2x2.A значение UVMatrix.M[1][1]
23 Записывает в Translate.R значение UVMatrix.M[3][0]
24 Записывает в Translate.G значение UVMatrix.M[3][1]
25 Записывает в Translate.B значение 0.0
26 Записывает в Translate.A значение 0.0
28 Вызывает MID->SetVectorParameterValue(Matrix2x2ParameterName, Matrix2x2)
29 Вызывает MID->SetVectorParameterValue(Translate2x2ParameterName, Translate)
```

<a id="sym-128561"></a>

## FComposureUVMapSettings::SetMaterialParameters

Plugins/Compositing/Composure/Source/Composure/Private/ComposureUVMap.cpp, строка 33 · function

```
void FComposureUVMapSettings::SetMaterialParameters(class UMaterialInstanceDynamic * MID) const
```

AST · строки 33–41

```
35 Вызывает SetUVMatrix(MID, TEXT("PreUVMapMatrix"), TEXT("PreUVMapTranslate"), PreUVDisplacementMatrix)
36 Вызывает SetUVMatrix(MID, TEXT("PostUVMapMatrix"), TEXT("PostUVMapTranslate"), PostUVDisplacementMatrix)
37 Вызывает MID->SetVectorParameterValue(TEXT("UVMapTextureDecoding"), FLinearColor(DisplacementDecodeParameters.X, DisplacementDecodeParameters.Y, 0, 0))
39 Вызывает MID->SetTextureParameterValue(TEXT("UVDisplacementMapTexture"), DisplacementTexture)
40 Вызывает MID->SetScalarParameterValue(TEXT("bUseBlueAndAlphaChannels"), bUseDisplacementBlueAndAlphaChannels ? 1.f : 0.f)
```

<a id="sym-128562"></a>

## FComposureUtils::SetEngineShowFlagsForPostprocessingOnly

Plugins/Compositing/Composure/Source/Composure/Private/ComposureUtils.cpp, строка 9 · function

```
void FComposureUtils::SetEngineShowFlagsForPostprocessingOnly(FEngineShowFlags & EngineShowFlags)
```

AST · строки 9–38

```
11 Записывает в EngineShowFlags.DynamicShadows значение false
12 Записывает в EngineShowFlags.ReflectionEnvironment значение false
13 Записывает в EngineShowFlags.ScreenSpaceReflections значение false
14 Записывает в EngineShowFlags.ScreenSpaceAO значение false
15 Записывает в EngineShowFlags.LightShafts значение false
16 Записывает в EngineShowFlags.Lighting значение false
17 Записывает в EngineShowFlags.SkyLighting значение false
18 Записывает в EngineShowFlags.DeferredLighting значение false
19 Записывает в EngineShowFlags.Decals значение false
20 Записывает в EngineShowFlags.Translucency значение false
21 Записывает в EngineShowFlags.AntiAliasing значение false
22 Записывает в EngineShowFlags.TemporalAA значение false
23 Записывает в EngineShowFlags.MotionBlur значение false
24 Записывает в EngineShowFlags.Bloom значение false
25 Записывает в EngineShowFlags.EyeAdaptation значение false
26 Записывает в EngineShowFlags.VolumetricFog значение false
27 Записывает в EngineShowFlags.Atmosphere значение false
28 Записывает в EngineShowFlags.Fog значение false
29 Записывает в EngineShowFlags.LocalExposure значение false
30 Записывает в EngineShowFlags.GlobalIllumination значение false
31 Записывает в EngineShowFlags.LumenReflections значение false
33 Ветка препроцессора — #if !UE_BUILD_OPTIMIZED_SHOWFLAGS
35   Записывает в EngineShowFlags.ReflectionOverride значение false
36   Записывает в EngineShowFlags.DepthOfField значение false
```

<a id="sym-128563"></a>

## FComposureUtils::GetRedGreenUVFactorsFromChromaticAberration

Plugins/Compositing/Composure/Source/Composure/Private/ComposureUtils.cpp, строка 41 · function

```
FVector2D FComposureUtils::GetRedGreenUVFactorsFromChromaticAberration(float ChromaticAberrationAmount)
```

AST · строки 41–52

```
44 Объявляет — const float PrimaryR = 611.3f;
45 Объявляет — const float PrimaryG = 549.1f;
46 Объявляет — const float PrimaryB = 464.3f;
49 Объявляет — float ScaleR = 0.007f * (PrimaryR - PrimaryB);
50 Объявляет — float ScaleG = 0.007f * (PrimaryG - PrimaryB);
51 Возвращает FVector2D(1.0f / (1.0f + ChromaticAberrationAmount * ScaleR), 1.0f / (1.0f + ChromaticAberrationAmount * ScaleG))
```

<a id="sym-128564"></a>

## FComposureViewExtension::FComposureViewExtension

Plugins/Compositing/Composure/Source/Composure/Private/ComposureViewExtension.cpp, строка 8 · function

```
FComposureViewExtension::FComposureViewExtension(const FAutoRegister & AutoRegister,AComposurePipelineBaseActor * Owner)
```

AST · строки 8–11

```
9 Инициализирует — : FSceneViewExtensionBase(AutoRegister) , AssociatedPipelineObj(Owner)
11 Пустое тело функции.
```

<a id="sym-128565"></a>

## FComposureViewExtension::BeginRenderViewFamily

Plugins/Compositing/Composure/Source/Composure/Private/ComposureViewExtension.cpp, строка 14 · function

```
void FComposureViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 14–45

```
16 Если (AssociatedPipelineObj.IsValid())
18   Объявляет — bool bHasSceneCaptureView = false;
19   Объявляет — bool bCameraCutThisFrame = false;
20   Перебор — for (const FSceneView* SceneView : InViewFamily.Views)
22     Если (SceneView)
24       Если (SceneView->bCameraCut)
26         Записывает в bCameraCutThisFrame значение true
29       Если (SceneView->bIsSceneCapture)
31         Записывает в bHasSceneCaptureView значение true
39   Если (!bHasSceneCaptureView)
41     Объявляет — AComposurePipelineBaseActor* Owner = AssociatedPipelineObj.Get();
42     Вызывает Owner->EnqueueRendering(bCameraCutThisFrame)
```

<a id="sym-128566"></a>

## FComposureViewExtension::GetPriority

Plugins/Compositing/Composure/Source/Composure/Private/ComposureViewExtension.cpp, строка 48 · function

```
int32 FComposureViewExtension::GetPriority() const
```

AST · строки 48–55

```
50 Если (AssociatedPipelineObj.IsValid())
52   Возвращает AssociatedPipelineObj->GetRenderPriority()
54 Возвращает FSceneViewExtensionBase::GetPriority()
```

<a id="sym-128567"></a>

## FComposureViewExtension::IsActiveThisFrame_Internal

Plugins/Compositing/Composure/Source/Composure/Private/ComposureViewExtension.cpp, строка 58 · function

```
bool FComposureViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext &) const
```

AST · строки 58–67

```
60 Объявляет — bool bActive = false;
61 Если (AssociatedPipelineObj.IsValid())
63   Объявляет — AComposurePipelineBaseActor* Owner = AssociatedPipelineObj.Get();
64   Записывает в bActive значение Owner->IsActivelyRunning()
66 Возвращает bActive
```

<a id="sym-128568"></a>

## FComposureViewExtension::FComposureViewExtension

Plugins/Compositing/Composure/Source/Composure/Private/ComposureViewExtension.h, строка 16 · prototype

```
FComposureViewExtension::FComposureViewExtension(const FAutoRegister & AutoRegister,AComposurePipelineBaseActor * Owner)
```

[Разбор связанной реализации](symbols-0129.md#sym-128564)

<a id="sym-128569"></a>

## FComposureViewExtension::BeginRenderViewFamily

Plugins/Compositing/Composure/Source/Composure/Private/ComposureViewExtension.h, строка 20 · prototype

```
void FComposureViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0129.md#sym-128565)

Комментарий исходника

```
~ ISceneViewExtension interface
```

<a id="sym-128570"></a>

## FComposureViewExtension::GetPriority

Plugins/Compositing/Composure/Source/Composure/Private/ComposureViewExtension.h, строка 21 · prototype

```
int32 FComposureViewExtension::GetPriority() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128566)

<a id="sym-128571"></a>

## FComposureViewExtension::IsActiveThisFrame_Internal

Plugins/Compositing/Composure/Source/Composure/Private/ComposureViewExtension.h, строка 22 · prototype

```
bool FComposureViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128567)

<a id="sym-128572"></a>

## UCompEditorImagePreviewInterface::UCompEditorImagePreviewInterface

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompEditorImageInterfaces.cpp, строка 5 · function

```
UCompEditorImagePreviewInterface::UCompEditorImagePreviewInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–7

```
6 Инициализирует — : Super(ObjectInitializer)
7 Пустое тело функции.
```

<a id="sym-128573"></a>

## UCompImageColorPickerInterface::UCompImageColorPickerInterface

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompEditorImageInterfaces.cpp, строка 9 · function

```
UCompImageColorPickerInterface::UCompImageColorPickerInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-128574"></a>

## FCompFreezeFrameController::FCompFreezeFrameController

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompFreezeFrameController.cpp, строка 10 · function

```
FCompFreezeFrameController::FCompFreezeFrameController(EForceInit DefaultInit)
```

AST · строки 10–17

```
11 Инициализирует — : FreezeFlags(CompFreezeFrameController_Impl::DummyMaskRef)
13 Если (DefaultInit != ForceInitToZero)
15   Вызывает Lock()
```

<a id="sym-128575"></a>

## FCompFreezeFrameController::SetFreezeFlags

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompFreezeFrameController.cpp, строка 19 · function

```
bool FCompFreezeFrameController::SetFreezeFlags(ETargetUsageFlags InFreezeFlags,bool bClearOthers,const FFreezeFrameControlHandle & InLockKey)
```

AST · строки 19–34

```
21 Если (!IsLocked() || InLockKey == LockKey)
23   Если (bClearOthers)
25     Записывает в FreezeFlags значение (int32)InFreezeFlags
27   Иначе
29     Обновляет FreezeFlags операцией |= с (int32)InFreezeFlags
31   Возвращает true
33 Возвращает false
```

<a id="sym-128576"></a>

## FCompFreezeFrameController::ClearFreezeFlags

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompFreezeFrameController.cpp, строка 36 · function

```
bool FCompFreezeFrameController::ClearFreezeFlags(ETargetUsageFlags InFreezeFlags,const FFreezeFrameControlHandle & InLockKey)
```

AST · строки 36–44

```
38 Если (!IsLocked() || InLockKey == LockKey)
40   Обновляет FreezeFlags операцией &= с ~(int32)InFreezeFlags
41   Возвращает true
43 Возвращает false
```

<a id="sym-128577"></a>

## FCompFreezeFrameController::ClearFreezeFlags

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompFreezeFrameController.cpp, строка 46 · function

```
bool FCompFreezeFrameController::ClearFreezeFlags(const FFreezeFrameControlHandle & InLockKey)
```

AST · строки 46–49

```
48 Возвращает ClearFreezeFlags((ETargetUsageFlags)0xff, InLockKey)
```

<a id="sym-128578"></a>

## FCompFreezeFrameController::HasAnyFlags

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompFreezeFrameController.cpp, строка 51 · function

```
bool FCompFreezeFrameController::HasAnyFlags(ETargetUsageFlags InFreezeFlags)
```

AST · строки 51–54

```
53 Возвращает (FreezeFlags & (int32)InFreezeFlags) != 0
```

<a id="sym-128579"></a>

## FCompFreezeFrameController::HasAllFlags

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompFreezeFrameController.cpp, строка 56 · function

```
bool FCompFreezeFrameController::HasAllFlags(ETargetUsageFlags InFreezeFlags)
```

AST · строки 56–59

```
58 Возвращает (FreezeFlags & (int32)InFreezeFlags) == (int32)InFreezeFlags
```

<a id="sym-128580"></a>

## UCompositingPickerAsyncTask::OpenCompositingPicker

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.cpp, строка 11 · function

```
UCompositingPickerAsyncTask * UCompositingPickerAsyncTask::OpenCompositingPicker(UTextureRenderTarget2D * PickerTarget,UTexture * DisplayImage,FText WindowTitle,const bool bAverageColorOnDrag,const bool bUseImplicitGamma)
```

AST · строки 11–19

```
13 Объявляет — UCompositingPickerAsyncTask* PickerTask = NewObject<UCompositingPickerAsyncTask>();
14 Записывает в PickerTask->bUseImplicitGamma значение bUseImplicitGamma
16 Вызывает PickerTask->Open(PickerTarget, DisplayImage, bAverageColorOnDrag, WindowTitle)
18 Возвращает PickerTask
```

<a id="sym-128581"></a>

## UCompositingPickerAsyncTask::GetEditorPreviewImage

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.cpp, строка 22 · function

```
UTexture * UCompositingPickerAsyncTask::GetEditorPreviewImage()
```

AST · строки 22–25

```
24 Возвращает PickerDisplayImage
```

<a id="sym-128582"></a>

## UCompositingPickerAsyncTask::GetColorPickerDisplayImage

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.cpp, строка 27 · function

```
UTexture * UCompositingPickerAsyncTask::GetColorPickerDisplayImage()
```

AST · строки 27–30

```
29 Возвращает PickerDisplayImage
```

<a id="sym-128583"></a>

## UCompositingPickerAsyncTask::GetColorPickerTarget

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.cpp, строка 32 · function

```
UTextureRenderTarget2D * UCompositingPickerAsyncTask::GetColorPickerTarget()
```

AST · строки 32–35

```
34 Возвращает PickerTarget
```

<a id="sym-128584"></a>

## UCompositingPickerAsyncTask::GetFreezeFrameController

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.cpp, строка 37 · function

```
FCompFreezeFrameController * UCompositingPickerAsyncTask::GetFreezeFrameController()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–40

```
39 Возвращает nullptr
```

<a id="sym-128585"></a>

## UCompositingPickerAsyncTask::Open

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.cpp, строка 43 · function

```
void UCompositingPickerAsyncTask::Open(UTextureRenderTarget2D * InPickerTarget,UTexture * InDisplayImage,const bool bAverageColorOnDrag,const FText & WindowTitle)
```

AST · строки 43–66

```
45 Записывает в PickerTarget значение InPickerTarget
46 Записывает в PickerDisplayImage значение InDisplayImage
48 Объявляет — bool bOpenSuccess = false;
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (ICompositingEditor* CompositingEditor = ICompositingEditor::Get())
52     Объявляет — TWeakUIntrfacePtr<ICompImageColorPickerInterface> PickerInterfaceObj = this;
54     Объявляет — TSharedPtr<SWindow> NewWindow = CompositingEditor->RequestCompositingPickerWindow(PickerInterfaceObj, bAverageColorOnDrag, ICompositingEditor::FPickerResultHandler::CreateUObject(this, &UCompositingPickerAsyncTask::InternalOnPick), FSimpleDelegate::CreateUObject(this, &UCompositingPickerAsyncTask::InternalOnCancel), WindowTitle);
58     Записывает в bOpenSuccess значение NewWindow.IsValid()
62 Если (!bOpenSuccess)
64   Вызывает InternalOnCancel()
```

<a id="sym-128586"></a>

## UCompositingPickerAsyncTask::InternalOnPick

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.cpp, строка 68 · function

```
void UCompositingPickerAsyncTask::InternalOnPick(const FVector2D & PickedUV,const FLinearColor & PickedColor,bool bInteractive)
```

AST · строки 68–81

```
70 Объявляет — FEditorScriptExecutionGuard EdScriptGuard;
72 Если (bInteractive)
74   Вызывает OnPick.Broadcast(PickedUV, PickedColor)
76 Иначе
78   Вызывает OnAccept.Broadcast(PickedUV, PickedColor)
79   Вызывает SetReadyToDestroy()
```

<a id="sym-128587"></a>

## UCompositingPickerAsyncTask::InternalOnCancel

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.cpp, строка 83 · function

```
void UCompositingPickerAsyncTask::InternalOnCancel()
```

AST · строки 83–89

```
85 Объявляет — FEditorScriptExecutionGuard EdScriptGuard;
87 Вызывает OnCancel.Broadcast(FVector2D(-1.f, -1.f), FLinearColor::Black)
88 Вызывает SetReadyToDestroy()
```

<a id="sym-128588"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPixelPicked,const FVector2D &,PickedUV,const FLinearColor &,SampledColor)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPixelPicked,const FVector2D &,PickedUV,const FLinearColor &,SampledColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-128589"></a>

## UCompositingPickerAsyncTask::OpenCompositingPicker

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 21 · prototype

```
UCompositingPickerAsyncTask * UCompositingPickerAsyncTask::OpenCompositingPicker(UTextureRenderTarget2D * PickerTarget,UTexture * DisplayImage,FText WindowTitle,const bool bAverageColorOnDrag=true,const bool bUseImplicitGamma=true)
```

[Разбор связанной реализации](symbols-0129.md#sym-128580)

<a id="sym-128590"></a>

## UCompositingPickerAsyncTask::GetEditorPreviewImage

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 25 · prototype

```
UTexture * UCompositingPickerAsyncTask::GetEditorPreviewImage()
```

[Разбор связанной реализации](symbols-0129.md#sym-128581)

<a id="sym-128591"></a>

## UCompositingPickerAsyncTask::GetColorPickerDisplayImage

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 26 · prototype

```
UTexture * UCompositingPickerAsyncTask::GetColorPickerDisplayImage()
```

[Разбор связанной реализации](symbols-0129.md#sym-128582)

<a id="sym-128592"></a>

## UCompositingPickerAsyncTask::GetColorPickerTarget

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 27 · prototype

```
UTextureRenderTarget2D * UCompositingPickerAsyncTask::GetColorPickerTarget()
```

[Разбор связанной реализации](symbols-0129.md#sym-128583)

<a id="sym-128593"></a>

## UCompositingPickerAsyncTask::GetFreezeFrameController

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 28 · prototype

```
FCompFreezeFrameController * UCompositingPickerAsyncTask::GetFreezeFrameController()
```

[Разбор связанной реализации](symbols-0129.md#sym-128584)

<a id="sym-128594"></a>

## UCompositingPickerAsyncTask::UseImplicitGammaForPreview

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 29 · function

```
bool UCompositingPickerAsyncTask::UseImplicitGammaForPreview() const
```

AST · строки 29–29

```
29 Возвращает bUseImplicitGamma
```

<a id="sym-128595"></a>

## UCompositingPickerAsyncTask::Open

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 44 · prototype

```
void UCompositingPickerAsyncTask::Open(UTextureRenderTarget2D * PickerTarget,UTexture * DisplayImage,const bool bAverageColorOnDrag,const FText & WindowTitle)
```

[Разбор связанной реализации](symbols-0129.md#sym-128585)

<a id="sym-128596"></a>

## UCompositingPickerAsyncTask::InternalOnPick

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 46 · prototype

```
void UCompositingPickerAsyncTask::InternalOnPick(const FVector2D & PickedUV,const FLinearColor & PickedColor,bool bInteractive)
```

[Разбор связанной реализации](symbols-0129.md#sym-128586)

<a id="sym-128597"></a>

## UCompositingPickerAsyncTask::InternalOnCancel

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingEditorSupportLibrary.h, строка 47 · prototype

```
void UCompositingPickerAsyncTask::InternalOnCancel()
```

[Разбор связанной реализации](symbols-0129.md#sym-128587)

<a id="sym-128598"></a>

## ACompositingElement::PostSerializeCompatUpgrade

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementBackCompat.cpp, строка 9 · function

```
void ACompositingElement::PostSerializeCompatUpgrade(const int32 ComposureVersion)
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-128599"></a>

## ACompositingElement::PostLoadCompatUpgrade

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementBackCompat.cpp, строка 13 · function

```
void ACompositingElement::PostLoadCompatUpgrade(const int32 ComposureVersion)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-128600"></a>

## CompositingElementEditorSupport_Impl::FindReplacedPass

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 15 · prototype

```
T CompositingElementEditorSupport_Impl::FindReplacedPass(const TArray<T> & PublicList,const TArray<T> & InternalList,const int32 ReplacedIndex)
```

[Разбор связанной реализации](symbols-0129.md#sym-128601)

<a id="sym-128601"></a>

## CompositingElementEditorSupport_Impl::FindReplacedPass

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 19 · function

```
T CompositingElementEditorSupport_Impl::FindReplacedPass(const TArray<T> & PublicList,const TArray<T> & InternalList,const int32 ReplacedIndex)
```

AST · строки 19–46

```
21 Объявляет — T FoundPass = nullptr;
23 Если (PublicList.IsValidIndex(ReplacedIndex))
25   Если (T AlteredPass = PublicList[ReplacedIndex])
27     Если (!InternalList.Contains(AlteredPass))
29       Цикл — for (int32 PublicPassIndex = 0, InternalPassIndex = 0; PublicPassIndex <= ReplacedIndex && InternalPassIndex < InternalList.Num(); ++InternalPassIndex, ++PublicPassIndex)
31         Цикл с условием — while (PublicList[PublicPassIndex] == nullptr)
33           Операция — ++PublicPassIndex
36         Если (PublicList[PublicPassIndex] != InternalList[InternalPassIndex])
38           Записывает в FoundPass значение InternalList[InternalPassIndex]
45 Возвращает FoundPass
```

<a id="sym-128602"></a>

## ACompositingElement::SetEditorColorPickingTarget

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 48 · function

```
void ACompositingElement::SetEditorColorPickingTarget(UTextureRenderTarget2D * PickingTarget)
```

AST · строки 48–53

```
50 Ветка препроцессора — #if WITH_EDITOR
51   Записывает в ColorPickerTarget значение PickingTarget
```

<a id="sym-128603"></a>

## ACompositingElement::SetEditorColorPickerDisplayImage

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 55 · function

```
void ACompositingElement::SetEditorColorPickerDisplayImage(UTexture * PickerDisplayImage)
```

AST · строки 55–60

```
57 Ветка препроцессора — #if WITH_EDITOR
58   Записывает в ColorPickerDisplayImage значение PickerDisplayImage
```

<a id="sym-128604"></a>

## ACompositingElement::OnBeginPreview

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 63 · function

```
void ACompositingElement::OnBeginPreview()
```

AST · строки 63–66

```
65 Операция — ++PreviewCount
```

<a id="sym-128605"></a>

## ACompositingElement::GetEditorPreviewImage

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 68 · function

```
UTexture * ACompositingElement::GetEditorPreviewImage()
```

AST · строки 68–89

```
70 Объявляет — UTexture* PreviewImage = EditorPreviewImage;
71 Если (EditorPreviewImage == nullptr || bUsingDebugDisplayImage)
73   Записывает в PreviewImage значение CompositingTarget->GetDisplayTexture()
76 Объявляет — UClass* MyClass = GetClass();
77 Если (MyClass && MyClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
79   Если (UBlueprint* Blueprint = Cast<UBlueprint>(MyClass->ClassGeneratedBy))
81     Если ((Blueprint->Status == EBlueprintStatus::BS_Error || Blueprint->Status == EBlueprintStatus::BS_Unknown))
83       Записывает в PreviewImage значение CompilerErrImage
88 Возвращает PreviewImage
```

<a id="sym-128606"></a>

## ACompositingElement::OnEndPreview

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 91 · function

```
void ACompositingElement::OnEndPreview()
```

AST · строки 91–94

```
93 Операция — --PreviewCount
```

<a id="sym-128607"></a>

## ACompositingElement::UseImplicitGammaForPreview

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 96 · function

```
bool ACompositingElement::UseImplicitGammaForPreview() const
```

AST · строки 96–100

```
98 Объявляет — UCompositingElementTransform* PreviewPass = GetPreviewPass();
99 Возвращает (PreviewPass == nullptr) || !PreviewPass->IsPassEnabled()
```

<a id="sym-128608"></a>

## ACompositingElement::GetColorPickerDisplayImage

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 102 · function

```
UTexture * ACompositingElement::GetColorPickerDisplayImage()
```

AST · строки 102–105

```
104 Возвращает (ColorPickerDisplayImage) ? ToRawPtr(ColorPickerDisplayImage) : (ColorPickerTarget ? ToRawPtr(ColorPickerTarget) : GetEditorPreviewImage())
```

<a id="sym-128609"></a>

## ACompositingElement::GetColorPickerTarget

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 106 · function

```
UTextureRenderTarget2D * ACompositingElement::GetColorPickerTarget()
```

AST · строки 106–109

```
108 Возвращает (ColorPickerTarget) ? ToRawPtr(ColorPickerTarget) : Cast<UTextureRenderTarget2D>(GetColorPickerDisplayImage())
```

<a id="sym-128610"></a>

## ACompositingElement::GetFreezeFrameController

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 111 · function

```
FCompFreezeFrameController * ACompositingElement::GetFreezeFrameController()
```

Применяет унарный оператор & к FreezeFrameController и возвращает результат.

AST · строки 111–114

```
113 Возвращает &FreezeFrameController
```

<a id="sym-128611"></a>

## ACompositingElement::PostEditChangeChainProperty

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 116 · function

```
void ACompositingElement::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 116–241

```
118 Объявляет — const FName PropertyName = PropertyChangedChainEvent.PropertyChain.GetActiveNode()->GetValue()->GetFName();
120 Если (PropertyName == TEXT("ActorLabel"))
122   Записывает в CompShotIdName значение *GetActorLabel()
124 Иначе
124   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingElement, bUseSharedTargetPool))
126     Если (RenderTargetPool.IsValid())
128       Вызывает RenderTargetPool->ReleaseAssignedTargets(this)
129       Вызывает RenderTargetPool.Reset()
132   Иначе
132     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingElement, bAutoRun) || PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingElement, bRunInEditor))
135       Если (!IsActivelyRunning())
137         Вызывает OnDisabled()
140     Иначе
140       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingElement, bAutoRunChildElementsAndSelf))
142         Вызывает SetAutoRunChildrenAndSelf(bAutoRunChildElementsAndSelf)
144       Иначе
144         Если (!HasAnyFlags(RF_ClassDefaultObject))
146           Объявляет — const bool bEditedInputsArray = PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingElement, Inputs);
147           Объявляет — const bool bEditedTransformPassesArray = PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingElement, TransformPasses);
148           Объявляет — const bool bEditedOutputsArray = PropertyName == GET_MEMBER_NAME_CHECKED(ACompositingElement, Outputs);
149           Если ((bEditedInputsArray || bEditedTransformPassesArray || bEditedOutputsArray))
151             Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::ValueSet || (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::ArrayAdd && ((bEditedInputsArray && DefaultInputType) || (bEditedTransformPassesArray && DefaultTransformType) || (bEditedOutputsArray && DefaultOutputType))))
156               Объявляет — bool bWasNestedContainerChanged = false;
157               Объявляет — FEditPropertyChain::TDoubleLinkedListNode* Node = PropertyChangedChainEvent.PropertyChain.GetActiveNode()->GetNextNode();
158               Цикл с условием — while (!bWasNestedContainerChanged && Node && Node->GetValue())
160                 Записывает в bWasNestedContainerChanged значение Node->GetValue()->IsA<FArrayProperty>() || Node->GetValue()->IsA<FSetProperty>() || Node->GetValue()->IsA<FMapProperty>()
161                 Записывает в Node значение Node->GetNextNode()
164               Если (!bWasNestedContainerChanged)
166                 Объявляет — const int32 ArrayIndex = PropertyChangedChainEvent.GetArrayIndex(PropertyName.ToString());
167                 Если (bEditedInputsArray && Inputs.IsValidIndex(ArrayIndex))
169                   Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::ArrayAdd)
171                     Записывает в Inputs[ArrayIndex] значение FCompositingElementPassUtils::NewInstancedSubObj<UCompositingElementInput>(/*Outer =*/this, DefaultInputType)
172                     Записывает в Inputs[ArrayIndex]->PassName значение MakeUniqueObjectName(this, UCompositingElementInput::StaticClass(), TEXT("InputPass"))
174                   Иначе
174                     Если (Inputs[ArrayIndex] && Inputs[ArrayIndex]->PassName.IsNone())
176                       Если (UCompositingElementInput* ReplacedInput = CompositingElementEditorSupport_Impl::FindReplacedPass(Inputs, GetInternalInputsList(), ArrayIndex))
178                         Записывает в Inputs[ArrayIndex]->PassName значение ReplacedInput->PassName
180                       Иначе
180                         Если (!GetInternalInputsList().Contains(Inputs[ArrayIndex]))
182                           Записывает в Inputs[ArrayIndex]->PassName значение MakeUniqueObjectName(this, UCompositingElementInput::StaticClass(), TEXT("InputPass"))
186                   Вызывает RefreshInternalInputsList()
188                 Иначе
188                   Если (bEditedTransformPassesArray && TransformPasses.IsValidIndex(ArrayIndex))
190                     Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::ArrayAdd)
192                       Записывает в TransformPasses[ArrayIndex] значение FCompositingElementPassUtils::NewInstancedSubObj<UCompositingElementTransform>(/*Outer =*/this, DefaultTransformType)
193                       Записывает в TransformPasses[ArrayIndex]->PassName значение MakeUniqueObjectName(this, UCompositingElementTransform::StaticClass(), TEXT("TransformPass"))
195                     Иначе
195                       Если (TransformPasses[ArrayIndex] && TransformPasses[ArrayIndex]->PassName.IsNone())
197                         Если (UCompositingElementTransform* ReplacedInput = CompositingElementEditorSupport_Impl::FindReplacedPass(TransformPasses, GetInternalTransformsList(), ArrayIndex))
199                           Записывает в TransformPasses[ArrayIndex]->PassName значение ReplacedInput->PassName
201                         Иначе
201                           Если (!GetInternalTransformsList().Contains(TransformPasses[ArrayIndex]))
203                             Записывает в TransformPasses[ArrayIndex]->PassName значение MakeUniqueObjectName(this, UCompositingElementTransform::StaticClass(), TEXT("TransformPass"))
207                     Вызывает RefreshInternalTransformsList()
209                   Иначе
209                     Если (bEditedOutputsArray && Outputs.IsValidIndex(ArrayIndex))
211                       Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::ArrayAdd)
213                         Записывает в Outputs[ArrayIndex] значение FCompositingElementPassUtils::NewInstancedSubObj<UCompositingElementOutput>(/*Outer =*/this, DefaultOutputType)
214                         Записывает в Outputs[ArrayIndex]->PassName значение MakeUniqueObjectName(this, UCompositingElementOutput::StaticClass(), TEXT("OutputPass"))
216                       Иначе
216                         Если (Outputs[ArrayIndex] && Outputs[ArrayIndex]->PassName.IsNone())
218                           Если (UCompositingElementOutput* ReplacedInput = CompositingElementEditorSupport_Impl::FindReplacedPass(Outputs, GetInternalOutputsList(), ArrayIndex))
220                             Записывает в Outputs[ArrayIndex]->PassName значение ReplacedInput->PassName
222                           Иначе
222                             Если (!GetInternalOutputsList().Contains(Outputs[ArrayIndex]))
224                               Записывает в Outputs[ArrayIndex]->PassName значение MakeUniqueObjectName(this, UCompositingElementOutput::StaticClass(), TEXT("OutputPass"))
228                       Вызывает RefreshInternalOutputsList()
235 Если (ICompositingEditor* CompositingEditor = ICompositingEditor::Get())
237   Вызывает CompositingEditor->RequestRedraw()
240 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
```

<a id="sym-128612"></a>

## ACompositingElement::PostEditUndo

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 243 · function

```
void ACompositingElement::PostEditUndo()
```

AST · строки 243–253

```
245 Вызывает Super::PostEditUndo()
247 Если (!IsActivelyRunning())
249   Вызывает SetDebugDisplayImage(DisabledMsgImage)
252 Вызывает RefreshAllInternalPassLists()
```

<a id="sym-128613"></a>

## ACompositingElement::PostDuplicate

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 255 · function

```
void ACompositingElement::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 255–265

```
257 Вызывает Super::PostDuplicate(bDuplicateForPIE)
259 Если (Parent)
261   Вызывает Parent->AttachAsChildLayer(this)
264 Вызывает RefreshAllInternalPassLists()
```

<a id="sym-128614"></a>

## ACompositingElement::OnConstruction

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 267 · function

```
void ACompositingElement::OnConstruction(const FTransform & Transform)
```

AST · строки 267–271

```
269 Вызывает OnConstructed.Broadcast(this)
270 Вызывает Super::OnConstruction(Transform)
```

<a id="sym-128615"></a>

## ACompositingElement::GetPreviewPass

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 273 · function

```
UCompositingElementTransform * ACompositingElement::GetPreviewPass() const
```

AST · строки 273–280

```
275 Если (Parent && PreviewTransformSource == EInheritedSourceType::Inherited)
277   Возвращает Parent->GetPreviewPass()
279 Возвращает PreviewTransform
```

<a id="sym-128616"></a>

## ACompositingElement::IsPreviewing

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 282 · function

```
bool ACompositingElement::IsPreviewing() const
```

AST · строки 282–286

```
284 Вызывает ensure(PreviewCount >= 0)
285 Возвращает PreviewCount > 0 || CompositingTarget->IsPreviewing()
```

<a id="sym-128617"></a>

## ACompositingElement::OnPIEStarted

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 288 · function

```
void ACompositingElement::OnPIEStarted(bool)
```

AST · строки 288–298

```
290 Если (IsAutoRunSuspended())
292   Если (RenderTargetPool.IsValid())
294     Вызывает RenderTargetPool->ReleaseAssignedTargets(this)
296   Вызывает SetDebugDisplayImage(SuspendedDbgImage)
```

<a id="sym-128618"></a>

## ACompositingElement::SetDebugDisplayImage

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/CompositingElementEditorSupport.cpp, строка 300 · function

```
void ACompositingElement::SetDebugDisplayImage(UTexture * DebugDisplayImg)
```

AST · строки 300–313

```
302 Записывает в bUsingDebugDisplayImage значение (DebugDisplayImg != nullptr)
303 Если (bUsingDebugDisplayImage)
305   Вызывает PassResultsTable.SetMostRecentResult(nullptr)
307   Если (CompositingTarget)
309     Вызывает CompositingTarget->SetDisplayTexture(DebugDisplayImg)
310     Вызывает CompositingTarget->SetUseImplicitGammaForPreview(true)
```

<a id="sym-128619"></a>

## ICompositingEditor::Get

Plugins/Compositing/Composure/Source/Composure/Private/EditorSupport/ICompositingEditor.cpp, строка 6 · function

```
ICompositingEditor * ICompositingEditor::Get()
```

AST · строки 6–14

```
8 Объявляет — IModularFeatures& ModularFeatureManager = IModularFeatures::Get();
9 Если (ModularFeatureManager.GetModularFeatureImplementationCount(ICompositingEditor::GetModularFeatureName()) > 0)
11   Возвращает &ModularFeatureManager.GetModularFeature<ICompositingEditor>(ICompositingEditor::GetModularFeatureName())
13 Возвращает nullptr
```

<a id="sym-128620"></a>

## ComposureExportSharedKey

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 25 · prototype

```
FSharedPersistentDataKey ComposureExportSharedKey(FMovieSceneSharedDataId::Allocate (),FMovieSceneEvaluationOperand ())
```

Комментарий исходника

```
Shared persistent data key that pertains to all capture tracks for a sequence
```

<a id="sym-128621"></a>

## FBufferVisualizationIterator::ProcessValue

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 35 · function

```
void FBufferVisualizationIterator::ProcessValue(const FString & InName,UMaterialInterface * Material,const FText & InText)
```

AST · строки 35–41

```
37 Если (BuffersToCapture.Contains(InName) || BuffersToCapture.Contains(InText.ToString()))
39   Вызывает FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Add(Material)
```

<a id="sym-128622"></a>

## FExportIntermediateBuffersViewExtension::Create

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 56 · prototype

```
TSharedRef<FExportIntermediateBuffersViewExtension,ESPMode::ThreadSafe> FExportIntermediateBuffersViewExtension::Create(ACompositingElement * InCompShotElement,USceneCaptureComponent2D * InSceneCapture,const TArray<FString> & InBuffersToCapture)
```

[Разбор связанной реализации](symbols-0129.md#sym-128647)

Комментарий исходника

```
Create a new scene view extension with the specified parameters
```

<a id="sym-128623"></a>

## FExportIntermediateBuffersViewExtension::~FExportIntermediateBuffersViewExtension

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 58 · prototype

```
FExportIntermediateBuffersViewExtension::~FExportIntermediateBuffersViewExtension()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-128624"></a>

## FExportIntermediateBuffersViewExtension::SetupViewFamily

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 62 · prototype

```
void FExportIntermediateBuffersViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0129.md#sym-128648)

<a id="sym-128625"></a>

## FExportIntermediateBuffersViewExtension::SetupView

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 63 · prototype

```
void FExportIntermediateBuffersViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0129.md#sym-128649)

<a id="sym-128626"></a>

## FExportIntermediateBuffersViewExtension::IsActiveThisFrame_Internal

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 64 · prototype

```
bool FExportIntermediateBuffersViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128650)

<a id="sym-128627"></a>

## FExportIntermediateBuffersViewExtension::MakeForwardingEndpoint

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 67 · prototype

```
TFunction<void (TUniquePtr<FImagePixelData> &&)> FExportIntermediateBuffersViewExtension::MakeForwardingEndpoint(const FCapturedPixelsID & BufferID,const FFrameMetrics & CurrentFrameMetrics)
```

[Разбор связанной реализации](symbols-0129.md#sym-128651)

Комментарий исходника

```
Makes a new endpoint for an image pixel pipe that just forwards the pixels onto the capture protocol
```

<a id="sym-128628"></a>

## FMovieSceneComposureExportPasses::AddPass

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 85 · function

```
void FMovieSceneComposureExportPasses::AddPass(const FMovieSceneComposureExportPass & InPass,ACompositingElement * CompShotElement)
```

AST · строки 85–101

```
88 Объявляет — const FMovieSceneComposureExportPass* ExistingOptions = PassesToExport.Find(InPass.TransformPassName);
90 Если (ExistingOptions)
92   Если (InPass.bRenamePass != ExistingOptions->bRenamePass || (InPass.bRenamePass == true && InPass.ExportedAs != ExistingOptions->ExportedAs) )
94     Вызывает UE_LOGF(LogMovieScene, Error, "Encountered conflicting entries for exporting composure pass %ls from element %ls.", *InPass.TransformPassName.ToString(), *CompShotElement->GetName())
97 Иначе
99   Вызывает PassesToExport.Add(InPass.TransformPassName, InPass)
```

<a id="sym-128629"></a>

## FComposureShotElementCaptureManager::FComposureShotElementCaptureManager

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 112 · prototype

```
FComposureShotElementCaptureManager::FComposureShotElementCaptureManager()
```

[Разбор связанной реализации](symbols-0129.md#sym-128654)

<a id="sym-128630"></a>

## FComposureShotElementCaptureManager::~FComposureShotElementCaptureManager

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 113 · prototype

```
FComposureShotElementCaptureManager::~FComposureShotElementCaptureManager()
```

[Разбор связанной реализации](symbols-0129.md#sym-128655)

<a id="sym-128631"></a>

## FComposureShotElementCaptureManager::CaptureShotElementPass

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 118 · prototype

```
void FComposureShotElementCaptureManager::CaptureShotElementPass(ACompositingElement * CompShotElement,const FMovieSceneComposureExportPass & InPass)
```

[Разбор связанной реализации](symbols-0129.md#sym-128656)

Комментарий исходника

```
Called to capture the specified pass from a composure element.
```

<a id="sym-128632"></a>

## FComposureShotElementCaptureManager::StopCapturingShotElementPass

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 123 · prototype

```
void FComposureShotElementCaptureManager::StopCapturingShotElementPass(ACompositingElement * CompShotElement,FName PassName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128657)

Комментарий исходника

```
Called when a section stops evaluating, to prevent it from being exported any more
```

<a id="sym-128633"></a>

## FComposureShotElementCaptureManager::StartFrameReset

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 128 · prototype

```
void FComposureShotElementCaptureManager::StartFrameReset()
```

Комментарий исходника

```
Called at the end of the frame to reset the bound passes ready for the next frame
```

<a id="sym-128634"></a>

## FComposureShotElementCaptureManager::HandleOnFinalPassRendered

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 135 · prototype

```
void FComposureShotElementCaptureManager::HandleOnFinalPassRendered(ACompositingElement * CompShotElement,UTexture * Texture)
```

[Разбор связанной реализации](symbols-0129.md#sym-128659)

Комментарий исходника

```
Called whenever any pass from a composure element that we are exporting is rendered
```

<a id="sym-128635"></a>

## FComposureShotElementCaptureManager::HandleOnTransformPassRendered

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 136 · prototype

```
void FComposureShotElementCaptureManager::HandleOnTransformPassRendered(ACompositingElement * CompShotElement,UTexture * Texture,FName PassName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128658)

<a id="sym-128636"></a>

## FComposureShotElementCaptureManager::ExportPass

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 138 · prototype

```
void FComposureShotElementCaptureManager::ExportPass(ACompositingElement * CompShotElement,UTexture * Texture,FName PassName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128660)

<a id="sym-128637"></a>

## FStopCapturingShotElementPassToken::FStopCapturingShotElementPassToken

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 159 · function

```
FStopCapturingShotElementPassToken::FStopCapturingShotElementPassToken(FName InPassName)
```

AST · строки 159–161

```
160 Инициализирует — : PassName(InPassName)
161 Пустое тело функции.
```

<a id="sym-128638"></a>

## FStopCapturingShotElementPassToken::RestoreState

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 163 · function

```
void FStopCapturingShotElementPassToken::RestoreState(UObject & Object,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 163–178

```
165 Объявляет — IMovieScenePlayer* Player = Params.GetTerminalPlayer();
166 Если (!ensure(Player))
168   Завершает вызов без значения
171 Объявляет — FPersistentEvaluationData PersistentData(*Player);
173 Объявляет — FComposureShotElementCaptureManager* CaptureManager = PersistentData.Find<FComposureShotElementCaptureManager>(ComposureExportSharedKey);
174 Если (CaptureManager)
176   Вызывает CaptureManager->StopCapturingShotElementPass(CastChecked<ACompositingElement>(&Object), PassName)
```

<a id="sym-128639"></a>

## FStopCapturingShotElementPassTokenProducer::FStopCapturingShotElementPassTokenProducer

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 184 · function

```
FStopCapturingShotElementPassTokenProducer::FStopCapturingShotElementPassTokenProducer(FName InPassName)
```

AST · строки 184–186

```
185 Инициализирует — : PassName(InPassName)
186 Пустое тело функции.
```

<a id="sym-128640"></a>

## FStopCapturingShotElementPassTokenProducer::CacheExistingState

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 188 · function

```
IMovieScenePreAnimatedTokenPtr FStopCapturingShotElementPassTokenProducer::CacheExistingState(UObject & Object) const
```

Возвращает результат FStopCapturingShotElementPassToken с аргументами PassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает FStopCapturingShotElementPassToken(PassName)
```

<a id="sym-128641"></a>

## FCaptureShotElementPassToken::FCaptureShotElementPassToken

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 198 · function

```
FCaptureShotElementPassToken::FCaptureShotElementPassToken(const FMovieSceneComposureExportPass & InCapturePass)
```

AST · строки 198–200

```
199 Инициализирует — : CapturePass(InCapturePass)
200 Пустое тело функции.
```

<a id="sym-128642"></a>

## FCaptureShotElementPassToken::Execute

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 202 · function

```
void FCaptureShotElementPassToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 202–217

```
204 Объявляет — FComposureShotElementCaptureManager& CaptureManager = PersistentData.GetOrAdd<FComposureShotElementCaptureManager>(ComposureExportSharedKey);
206 Перебор — for (TWeakObjectPtr<> WeakObject : Player.FindBoundObjects(Operand))
208   Объявляет — ACompositingElement* CompShotElement = Cast<ACompositingElement>(WeakObject.Get());
209   Если (CompShotElement)
211     Объявляет — static TMovieSceneAnimTypeIDContainer<FName> AnimTypeIDs;
213     Вызывает Player.SavePreAnimatedState(*CompShotElement, AnimTypeIDs.GetAnimTypeID(CapturePass.TransformPassName), FStopCapturingShotElementPassTokenProducer(CapturePass.TransformPassName))
214     Вызывает CaptureManager.CaptureShotElementPass(CompShotElement, CapturePass)
```

<a id="sym-128643"></a>

## FMovieSceneComposureExportSectionTemplate::FMovieSceneComposureExportSectionTemplate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 220 · function

```
FMovieSceneComposureExportSectionTemplate::FMovieSceneComposureExportSectionTemplate(const UMovieSceneComposureExportTrack & Track)
```

AST · строки 220–222

```
221 Инициализирует — : Pass(Track.Pass)
222 Пустое тело функции.
```

<a id="sym-128644"></a>

## FMovieSceneComposureExportSectionTemplate::Evaluate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 224 · function

```
void FMovieSceneComposureExportSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 224–231

```
226 Объявляет — UUserDefinedCaptureProtocol* CaptureProtocol = Cast<UUserDefinedCaptureProtocol>(UMovieSceneCaptureEnvironment::FindImageCaptureProtocol());
227 Если (CaptureProtocol && CaptureProtocol->IsCapturing())
229   Вызывает ExecutionTokens.Add(FCaptureShotElementPassToken(Pass))
```

<a id="sym-128645"></a>

## UMovieSceneComposureExportInitializer::InitializeCompShotElement

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 234 · function

```
TArray<TSharedPtr<FExportIntermediateBuffersViewExtension,ESPMode::ThreadSafe>> UMovieSceneComposureExportInitializer::InitializeCompShotElement(ACompositingElement * CompShotElement)
```

AST · строки 234–245

```
236 Вызывает check(CompShotElement)
237 Вызывает TmpExtensions.Reset()
239 Если (CompShotElement->GetClass()->ImplementsInterface(UMovieSceneComposureExportClient::StaticClass()))
241   Вызывает IMovieSceneComposureExportClient::Execute_InitializeForExport(CompShotElement, this)
244 Возвращает MoveTemp(TmpExtensions)
```

<a id="sym-128646"></a>

## UMovieSceneComposureExportInitializer::ExportSceneCaptureBuffers

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 247 · function

```
void UMovieSceneComposureExportInitializer::ExportSceneCaptureBuffers(ACompositingElement * CompShotElement,USceneCaptureComponent2D * SceneCapture,const TArray<FString> & BuffersToExport)
```

AST · строки 247–250

```
249 Вызывает TmpExtensions.Add(FExportIntermediateBuffersViewExtension::Create(CompShotElement, SceneCapture, BuffersToExport))
```

<a id="sym-128647"></a>

## FExportIntermediateBuffersViewExtension::Create

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 252 · function

```
TSharedRef<FExportIntermediateBuffersViewExtension,ESPMode::ThreadSafe> FExportIntermediateBuffersViewExtension::Create(ACompositingElement * InCompShotElement,USceneCaptureComponent2D * InSceneCapture,const TArray<FString> & InBuffersToCapture)
```

AST · строки 252–263

```
254 Объявляет — TSharedRef<FExportIntermediateBuffersViewExtension, ESPMode::ThreadSafe> NewExtension = MakeShareable(new FExportIntermediateBuffersViewExtension);
255 Вызывает check(InCompShotElement)
257 Записывает в NewExtension->NumOutstandingFrames значение 0
258 Записывает в NewExtension->BuffersToCapture значение InBuffersToCapture
259 Записывает в NewExtension->BaseBufferName значение InCompShotElement->GetFName()
261 Вызывает InSceneCapture->SceneViewExtensions.Add(NewExtension)
262 Возвращает NewExtension
```

<a id="sym-128648"></a>

## FExportIntermediateBuffersViewExtension::SetupViewFamily

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 265 · function

```
void FExportIntermediateBuffersViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 265–271

```
267 Если (NumOutstandingFrames > 0)
269   Операция — --NumOutstandingFrames
```

<a id="sym-128649"></a>

## FExportIntermediateBuffersViewExtension::SetupView

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 273 · function

```
void FExportIntermediateBuffersViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 273–307

```
275 Вызывает InView.FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Empty()
276 Вызывает InView.FinalPostProcessSettings.BufferVisualizationPipes.Empty()
278 Объявляет — UUserDefinedCaptureProtocol* CaptureProtocol = Cast<UUserDefinedCaptureProtocol>(UMovieSceneCaptureEnvironment::FindImageCaptureProtocol());
279 Вызывает check(CaptureProtocol)
281 Объявляет — FFrameMetrics CurrentFrameMetrics = CaptureProtocol->GetCurrentFrameMetrics();
283 Объявляет — FBufferVisualizationIterator Iterator{BuffersToCapture, InView.FinalPostProcessSettings};
284 Вызывает GetBufferVisualizationData().IterateOverAvailableMaterials(Iterator)
286 Объявляет — FCapturedPixelsID BufferID;
287 Вызывает BufferID.Identifiers.Add("Element", BaseBufferName)
290 Перебор — for (UMaterialInterface* VisMaterial : Iterator.FinalPostProcessSettings.BufferVisualizationOverviewMaterials)
292   Вызывает BufferID.Identifiers.Add("Pass", VisMaterial->GetFName())
294   Объявляет — auto BufferPipe = MakeShared<FImagePixelPipe, ESPMode::ThreadSafe>();
295   Вызывает BufferPipe->AddEndpoint(MakeForwardingEndpoint(BufferID, CurrentFrameMetrics))
297   Вызывает InView.FinalPostProcessSettings.BufferVisualizationPipes.Add(VisMaterial->GetFName(), BufferPipe)
301 Объявляет — int32 NumValidMaterials = InView.FinalPostProcessSettings.BufferVisualizationPipes.Num();
302 Если (NumValidMaterials > 0)
304   Вызывает CaptureProtocol->ReportOutstandingWork(NumValidMaterials)
305   Записывает в InView.FinalPostProcessSettings.bBufferVisualizationDumpRequired значение true
```

<a id="sym-128650"></a>

## FExportIntermediateBuffersViewExtension::IsActiveThisFrame_Internal

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 309 · function

```
bool FExportIntermediateBuffersViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext &) const
```

Результат определяет оператор > для левого операнда NumOutstandingFrames и правого операнда 0.

AST · строки 309–312

```
311 Возвращает NumOutstandingFrames > 0
```

<a id="sym-128651"></a>

## FExportIntermediateBuffersViewExtension::MakeForwardingEndpoint

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 314 · function

```
TFunction<void (TUniquePtr<FImagePixelData> &&)> FExportIntermediateBuffersViewExtension::MakeForwardingEndpoint(const FCapturedPixelsID & BufferID,const FFrameMetrics & CurrentFrameMetrics)
```

AST · строки 314–333

```
316 Объявляет — auto OnImageReceived = [BufferID, CurrentFrameMetrics](TUniquePtr<FImagePixelData>&& InOwnedImage) { TSharedPtr<FImagePixelData, ESPMode::ThreadSafe> SharedPixels = MakeShareable(InOwnedImage.Release()); AsyncTask(ENamedThreads::GameThread, [SharedPixels, BufferID, CurrentFrameMetrics] { UUserDefinedCaptureProtocol* CaptureProtocol = Cast<UUserDefinedCaptureProtocol>(UMovieSceneCaptureEnvironment::FindImageCaptureProtocol()); if (CaptureProtocol) { FCapturedPixels CapturedPixels{SharedPixels}; CaptureProtocol->OnPixelsReceivedImpl(CapturedPixels, BufferID, CurrentFrameMetrics); } } ); };
332 Возвращает OnImageReceived
```

<a id="sym-128652"></a>

## FExportIntermediateBuffersViewExtension::MakeForwardingEndpoint::__anon48b44bff0102

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 317 · function

```
FExportIntermediateBuffersViewExtension::MakeForwardingEndpoint::__anon48b44bff0102(TUniquePtr<FImagePixelData>&& InOwnedImage)
```

Лямбда AST · строки 317–330

```
316 Захват лямбды — [BufferID, CurrentFrameMetrics]
318 Объявляет — TSharedPtr<FImagePixelData, ESPMode::ThreadSafe> SharedPixels = MakeShareable(InOwnedImage.Release());
320 Вызывает AsyncTask(ENamedThreads::GameThread, [SharedPixels, BufferID, CurrentFrameMetrics] { UUserDefinedCaptureProtocol* CaptureProtocol = Cast<UUserDefinedCaptureProtocol>(UMovieSceneCaptureEnvironment::FindImageCaptureProtocol()); if (CaptureProtocol) { FCapturedPixels CapturedPixels{SharedPixels}; CaptureProtocol->OnPixelsReceivedImpl(CapturedPixels, BufferID, CurrentFrameMetrics); } } )
```

<a id="sym-128653"></a>

## FExportIntermediateBuffersViewExtension::MakeForwardingEndpoint::__anon48b44bff0102::__anon48b44bff0202

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 321 · function

```
FExportIntermediateBuffersViewExtension::MakeForwardingEndpoint::__anon48b44bff0102::__anon48b44bff0202
```

Лямбда AST · строки 321–328

```
320 Захват лямбды — [SharedPixels, BufferID, CurrentFrameMetrics]
322 Объявляет — UUserDefinedCaptureProtocol* CaptureProtocol = Cast<UUserDefinedCaptureProtocol>(UMovieSceneCaptureEnvironment::FindImageCaptureProtocol());
323 Если (CaptureProtocol)
325   Объявляет — FCapturedPixels CapturedPixels{SharedPixels};
326   Вызывает CaptureProtocol->OnPixelsReceivedImpl(CapturedPixels, BufferID, CurrentFrameMetrics)
```

<a id="sym-128654"></a>

## FComposureShotElementCaptureManager::FComposureShotElementCaptureManager

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 336 · function

```
FComposureShotElementCaptureManager::FComposureShotElementCaptureManager()
```

AST · строки 336–339

```
338 Записывает в ExportInitializerObject значение TStrongObjectPtr<UMovieSceneComposureExportInitializer>(NewObject<UMovieSceneComposureExportInitializer>(GetTransientPackage()))
```

<a id="sym-128655"></a>

## FComposureShotElementCaptureManager::~FComposureShotElementCaptureManager

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 341 · function

```
FComposureShotElementCaptureManager::~FComposureShotElementCaptureManager()
```

AST · строки 341–359

```
343 Перебор — for (TTuple<FObjectKey, FBoundPasses>& Pair : CompElementToPasses)
345   Объявляет — ACompositingElement* CompShotElement = Cast<ACompositingElement>(Pair.Key.ResolveObjectPtr());
346   Если (CompShotElement)
348     Если (Pair.Value.OnFinalPassRenderedHandle.IsValid())
350       Вызывает CompShotElement->OnFinalPassRendered.Remove(Pair.Value.OnFinalPassRenderedHandle)
353     Если (Pair.Value.OnTransformPassRenderedHandle.IsValid())
355       Вызывает CompShotElement->OnTransformPassRendered.Remove(Pair.Value.OnTransformPassRenderedHandle)
```

<a id="sym-128656"></a>

## FComposureShotElementCaptureManager::CaptureShotElementPass

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 361 · function

```
void FComposureShotElementCaptureManager::CaptureShotElementPass(ACompositingElement * CompShotElement,const FMovieSceneComposureExportPass & InPass)
```

AST · строки 361–388

```
363 Вызывает check(CompShotElement)
365 Объявляет — FObjectKey ShotElementKey(CompShotElement);
367 Объявляет — FBoundPasses* BoundPasses = CompElementToPasses.Find(ShotElementKey);
369 Если (!BoundPasses)
371   Записывает в BoundPasses значение &CompElementToPasses.Add(ShotElementKey)
373   Записывает в BoundPasses->OnFinalPassRenderedHandle значение CompShotElement->OnFinalPassRendered.AddRaw(this, &FComposureShotElementCaptureManager::HandleOnFinalPassRendered)
374   Записывает в BoundPasses->OnTransformPassRenderedHandle значение CompShotElement->OnTransformPassRendered.AddRaw(this, &FComposureShotElementCaptureManager::HandleOnTransformPassRendered)
375   Записывает в BoundPasses->SceneCaptureExtensions значение ExportInitializerObject->InitializeCompShotElement(CompShotElement)
378 Вызывает BoundPasses->Passes.AddPass(InPass, CompShotElement)
381 Если (InPass.TransformPassName == NAME_None)
383   Перебор — for (TSharedPtr<FExportIntermediateBuffersViewExtension, ESPMode::ThreadSafe> Extension : BoundPasses->SceneCaptureExtensions)
385     Операция — ++Extension->NumOutstandingFrames
```

<a id="sym-128657"></a>

## FComposureShotElementCaptureManager::StopCapturingShotElementPass

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 390 · function

```
void FComposureShotElementCaptureManager::StopCapturingShotElementPass(ACompositingElement * CompShotElement,FName PassName)
```

AST · строки 390–405

```
392 Вызывает check(CompShotElement)
393 Если (FBoundPasses* BoundPasses = CompElementToPasses.Find(CompShotElement))
395   Вызывает BoundPasses->Passes.PassesToExport.Remove(PassName)
396   Если (BoundPasses->Passes.PassesToExport.Num() == 0)
398     Вызывает CompShotElement->OnFinalPassRendered.Remove(BoundPasses->OnFinalPassRenderedHandle)
399     Вызывает CompShotElement->OnTransformPassRendered.Remove(BoundPasses->OnTransformPassRenderedHandle)
401     Вызывает CompElementToPasses.Remove(CompShotElement)
```

<a id="sym-128658"></a>

## FComposureShotElementCaptureManager::HandleOnTransformPassRendered

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 407 · function

```
void FComposureShotElementCaptureManager::HandleOnTransformPassRendered(ACompositingElement * CompShotElement,UTexture * Texture,FName PassName)
```

AST · строки 407–414

```
409 Объявляет — UUserDefinedCaptureProtocol* CaptureProtocol = Cast<UUserDefinedCaptureProtocol>(UMovieSceneCaptureEnvironment::FindImageCaptureProtocol());
410 Если (CaptureProtocol && CaptureProtocol->IsCapturing() && PassName != NAME_None)
412   Вызывает ExportPass(CompShotElement, Texture, PassName)
```

<a id="sym-128659"></a>

## FComposureShotElementCaptureManager::HandleOnFinalPassRendered

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 416 · function

```
void FComposureShotElementCaptureManager::HandleOnFinalPassRendered(ACompositingElement * CompShotElement,UTexture * Texture)
```

AST · строки 416–423

```
418 Объявляет — UUserDefinedCaptureProtocol* CaptureProtocol = Cast<UUserDefinedCaptureProtocol>(UMovieSceneCaptureEnvironment::FindImageCaptureProtocol());
419 Если (CaptureProtocol && CaptureProtocol->IsCapturing())
421   Вызывает ExportPass(CompShotElement, Texture, NAME_None)
```

<a id="sym-128660"></a>

## FComposureShotElementCaptureManager::ExportPass

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.cpp, строка 425 · function

```
void FComposureShotElementCaptureManager::ExportPass(ACompositingElement * CompShotElement,UTexture * Texture,FName PassName)
```

AST · строки 425–446

```
427 Объявляет — UUserDefinedCaptureProtocol* CaptureProtocol = Cast<UUserDefinedCaptureProtocol>(UMovieSceneCaptureEnvironment::FindImageCaptureProtocol());
429 Вызывает check(CompShotElement && CaptureProtocol)
431 Объявляет — FObjectKey ShotElementKey(CompShotElement);
432 Объявляет — const FBoundPasses* BoundPasses = CompElementToPasses.Find(ShotElementKey);
433 Если (BoundPasses)
435   Объявляет — const FMovieSceneComposureExportPass* PassOptions = BoundPasses->Passes.PassesToExport.Find(PassName);
436   Если (PassOptions)
438     Объявляет — FCapturedPixelsID BufferID;
440     Вызывает BufferID.Identifiers.Add("Element", CompShotElement->GetFName())
441     Вызывает BufferID.Identifiers.Add("Pass", PassOptions->bRenamePass ? PassOptions->ExportedAs : PassName)
443     Вызывает CaptureProtocol->ResolveBuffer(Texture, BufferID)
```

<a id="sym-128661"></a>

## UMovieSceneComposureExportInitializer::ExportSceneCaptureBuffers

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.h, строка 32 · prototype

```
void UMovieSceneComposureExportInitializer::ExportSceneCaptureBuffers(ACompositingElement * CompShotElement,USceneCaptureComponent2D * SceneCapture,const TArray<FString> & BuffersToExport)
```

[Разбор связанной реализации](symbols-0129.md#sym-128646)

Комментарий исходника

```
Initialize the export to capture the specified named buffer visualization targets from a scene capture
```

<a id="sym-128662"></a>

## UMovieSceneComposureExportInitializer::InitializeCompShotElement

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.h, строка 35 · prototype

```
TArray<TSharedPtr<FExportIntermediateBuffersViewExtension,ESPMode::ThreadSafe>> UMovieSceneComposureExportInitializer::InitializeCompShotElement(ACompositingElement * CompShotElement)
```

[Разбор связанной реализации](symbols-0129.md#sym-128645)

Комментарий исходника

```
Implementation function
```

<a id="sym-128663"></a>

## FMovieSceneComposureExportSectionTemplate::FMovieSceneComposureExportSectionTemplate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.h, строка 49 · function

```
FMovieSceneComposureExportSectionTemplate::FMovieSceneComposureExportSectionTemplate()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-128664"></a>

## FMovieSceneComposureExportSectionTemplate::FMovieSceneComposureExportSectionTemplate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.h, строка 50 · prototype

```
FMovieSceneComposureExportSectionTemplate::FMovieSceneComposureExportSectionTemplate(const UMovieSceneComposureExportTrack & Track)
```

[Разбор связанной реализации](symbols-0129.md#sym-128643)

<a id="sym-128665"></a>

## FMovieSceneComposureExportSectionTemplate::GetScriptStructImpl

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.h, строка 53 · function

```
UScriptStruct & FMovieSceneComposureExportSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 53–53

```
53 Возвращает *StaticStruct()
```

<a id="sym-128666"></a>

## FMovieSceneComposureExportSectionTemplate::Evaluate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportSectionTemplate.h, строка 54 · prototype

```
void FMovieSceneComposureExportSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128644)

<a id="sym-128667"></a>

## UMovieSceneComposureExportTrack::UMovieSceneComposureExportTrack

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportTrack.cpp, строка 8 · function

```
UMovieSceneComposureExportTrack::UMovieSceneComposureExportTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12   Записывает в TrackTint значение FColor(0, 95, 133, 255)
```

<a id="sym-128668"></a>

## UMovieSceneComposureExportTrack::SupportsType

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportTrack.cpp, строка 16 · function

```
bool UMovieSceneComposureExportTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 16–19

```
18 Возвращает SectionClass == UMovieSceneComposureExportSection::StaticClass()
```

<a id="sym-128669"></a>

## UMovieSceneComposureExportTrack::CreateTemplateForSection

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportTrack.cpp, строка 22 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneComposureExportTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

Возвращает результат FMovieSceneComposureExportSectionTemplate с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FMovieSceneComposureExportSectionTemplate(*this)
```

<a id="sym-128670"></a>

## UMovieSceneComposureExportTrack::GetDisplayName

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportTrack.cpp, строка 28 · function

```
FText UMovieSceneComposureExportTrack::GetDisplayName() const
```

AST · строки 28–45

```
30 Если (Pass.TransformPassName != NAME_None)
32   Если (Pass.bRenamePass)
34     Возвращает FText::Format(LOCTEXT("RenamedPass_Format", "Export {0} [Internal - Source: {1}]"), FText::FromName(Pass.ExportedAs), FText::FromName(Pass.TransformPassName))
36   Иначе
38     Возвращает FText::Format(LOCTEXT("InternalPass_Format", "Export {0} [Internal]"), FText::FromName(Pass.TransformPassName))
41 Иначе
43   Возвращает LOCTEXT("DefaultName", "Export Output")
```

<a id="sym-128671"></a>

## UMovieSceneComposureExportTrack::CreateNewSection

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportTrack.cpp, строка 48 · function

```
UMovieSceneSection * UMovieSceneComposureExportTrack::CreateNewSection()
```

AST · строки 48–51

```
50 Возвращает NewObject<UMovieSceneComposureExportSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-128672"></a>

## UMovieSceneComposureExportSection::UMovieSceneComposureExportSection

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposureExportTrack.cpp, строка 53 · function

```
UMovieSceneComposureExportSection::UMovieSceneComposureExportSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 53–59

```
54 Инициализирует — : Super(ObjectInitializer)
56 Записывает в EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
57 Записывает в bSupportsInfiniteRange значение true
58 Вызывает SetRange(TRange<FFrameNumber>::All())
```

<a id="sym-128673"></a>

## LLM_DEFINE_TAG

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 9 · prototype

```
LLM_DEFINE_TAG(Composure_MovieSceneComposurePostMoveSettingsSection)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-128674"></a>

## FPostMoveSettingsChannelEditorData::FPostMoveSettingsChannelEditorData

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 15 · function

```
FPostMoveSettingsChannelEditorData::FPostMoveSettingsChannelEditorData()
```

AST · строки 15–60

```
17 Объявляет — FText PivotGroup = NSLOCTEXT("PostMoves", "Pivot", "Pivot");
18 Объявляет — FText TranslationGroup = NSLOCTEXT("PostMoves", "Translation", "Translation");
20 Вызывает MetaData[0].SetIdentifiers("Pivot.X", FCommonChannelData::ChannelX, PivotGroup)
21 Записывает в MetaData[0].SubPropertyPath значение MetaData[0].Name
22 Записывает в MetaData[0].SortOrder значение 0
23 Записывает в MetaData[0].Color значение FCommonChannelData::RedChannelColor
24 Записывает в MetaData[0].bCanCollapseToTrack значение false
26 Вызывает MetaData[1].SetIdentifiers("Pivot.Y", FCommonChannelData::ChannelY, PivotGroup)
27 Записывает в MetaData[1].SubPropertyPath значение MetaData[1].Name
28 Записывает в MetaData[1].SortOrder значение 1
29 Записывает в MetaData[1].Color значение FCommonChannelData::GreenChannelColor
30 Записывает в MetaData[1].bCanCollapseToTrack значение false
32 Вызывает MetaData[2].SetIdentifiers("Translation.X", FCommonChannelData::ChannelX, TranslationGroup)
33 Записывает в MetaData[2].SubPropertyPath значение MetaData[2].Name
34 Записывает в MetaData[2].SortOrder значение 2
35 Записывает в MetaData[2].Color значение FCommonChannelData::RedChannelColor
36 Записывает в MetaData[2].bCanCollapseToTrack значение false
38 Вызывает MetaData[3].SetIdentifiers("Translation.Y", FCommonChannelData::ChannelY, TranslationGroup)
39 Записывает в MetaData[3].SubPropertyPath значение MetaData[3].Name
40 Записывает в MetaData[3].SortOrder значение 3
41 Записывает в MetaData[3].Color значение FCommonChannelData::GreenChannelColor
42 Записывает в MetaData[3].bCanCollapseToTrack значение false
44 Вызывает MetaData[4].SetIdentifiers("Rotation", NSLOCTEXT("PostMoves", "Rotation", "Rotation"))
45 Записывает в MetaData[4].SubPropertyPath значение TEXT("RotationAngle")
46 Записывает в MetaData[4].SortOrder значение 4
47 Записывает в MetaData[4].bCanCollapseToTrack значение false
49 Вызывает MetaData[5].SetIdentifiers("Scale", NSLOCTEXT("PostMoves", "Scale", "Scale"))
50 Записывает в MetaData[5].SubPropertyPath значение MetaData[5].Name
51 Записывает в MetaData[5].SortOrder значение 5
52 Записывает в MetaData[5].bCanCollapseToTrack значение false
54 Записывает в ExternalValues[0].OnGetExternalValue значение ExtractPivotX
55 Записывает в ExternalValues[1].OnGetExternalValue значение ExtractPivotY
56 Записывает в ExternalValues[2].OnGetExternalValue значение ExtractTranslationX
57 Записывает в ExternalValues[3].OnGetExternalValue значение ExtractTranslationY
58 Записывает в ExternalValues[4].OnGetExternalValue значение ExtractRotation
59 Записывает в ExternalValues[5].OnGetExternalValue значение ExtractScale
```

<a id="sym-128675"></a>

## FPostMoveSettingsChannelEditorData::ExtractPivotX

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 62 · function

```
TOptional<float> FPostMoveSettingsChannelEditorData::ExtractPivotX(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 62–65

```
64 Возвращает Bindings ? Bindings->GetCurrentValue<FComposurePostMoveSettings>(InObject).Pivot.X : TOptional<float>()
```

<a id="sym-128676"></a>

## FPostMoveSettingsChannelEditorData::ExtractPivotY

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 66 · function

```
TOptional<float> FPostMoveSettingsChannelEditorData::ExtractPivotY(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 66–69

```
68 Возвращает Bindings ? Bindings->GetCurrentValue<FComposurePostMoveSettings>(InObject).Pivot.Y : TOptional<float>()
```

<a id="sym-128677"></a>

## FPostMoveSettingsChannelEditorData::ExtractTranslationX

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 71 · function

```
TOptional<float> FPostMoveSettingsChannelEditorData::ExtractTranslationX(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 71–74

```
73 Возвращает Bindings ? Bindings->GetCurrentValue<FComposurePostMoveSettings>(InObject).Translation.X : TOptional<float>()
```

<a id="sym-128678"></a>

## FPostMoveSettingsChannelEditorData::ExtractTranslationY

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 75 · function

```
TOptional<float> FPostMoveSettingsChannelEditorData::ExtractTranslationY(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 75–78

```
77 Возвращает Bindings ? Bindings->GetCurrentValue<FComposurePostMoveSettings>(InObject).Translation.Y : TOptional<float>()
```

<a id="sym-128679"></a>

## FPostMoveSettingsChannelEditorData::ExtractRotation

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 80 · function

```
TOptional<float> FPostMoveSettingsChannelEditorData::ExtractRotation(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 80–83

```
82 Возвращает Bindings ? Bindings->GetCurrentValue<FComposurePostMoveSettings>(InObject).RotationAngle : TOptional<float>()
```

<a id="sym-128680"></a>

## FPostMoveSettingsChannelEditorData::ExtractScale

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 85 · function

```
TOptional<float> FPostMoveSettingsChannelEditorData::ExtractScale(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 85–88

```
87 Возвращает Bindings ? Bindings->GetCurrentValue<FComposurePostMoveSettings>(InObject).Scale : TOptional<float>()
```

<a id="sym-128681"></a>

## UMovieSceneComposurePostMoveSettingsSection::UMovieSceneComposurePostMoveSettingsSection

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSection.cpp, строка 97 · function

```
UMovieSceneComposurePostMoveSettingsSection::UMovieSceneComposurePostMoveSettingsSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 97–134

```
98 Инициализирует — : Super( ObjectInitializer )
100 Вызывает LLM_SCOPE_BYTAG(Composure_MovieSceneComposurePostMoveSettingsSection)
102 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
106 Записывает в BlendType значение EMovieSceneBlendType::Absolute
109 Объявляет — FMovieSceneChannelProxyData Channels;
111 Ветка препроцессора — #if WITH_EDITOR
113   Объявляет — static const FPostMoveSettingsChannelEditorData EditorData;
115   Вызывает Channels.Add(Pivot[0], EditorData.MetaData[0], EditorData.ExternalValues[0])
116   Вызывает Channels.Add(Pivot[1], EditorData.MetaData[1], EditorData.ExternalValues[1])
117   Вызывает Channels.Add(Translation[0], EditorData.MetaData[2], EditorData.ExternalValues[2])
118   Вызывает Channels.Add(Translation[1], EditorData.MetaData[3], EditorData.ExternalValues[3])
119   Вызывает Channels.Add(RotationAngle, EditorData.MetaData[4], EditorData.ExternalValues[4])
120   Вызывает Channels.Add(Scale, EditorData.MetaData[5], EditorData.ExternalValues[5])
122   Ветка препроцессора — #else
124     Вызывает Channels.Add(Pivot[0])
125     Вызывает Channels.Add(Pivot[1])
126     Вызывает Channels.Add(Translation[0])
127     Вызывает Channels.Add(Translation[1])
128     Вызывает Channels.Add(RotationAngle)
129     Вызывает Channels.Add(Scale)
133 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-128682"></a>

## GetBlendingDataType

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.cpp, строка 10 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 10–14

```
12 Объявляет — static FMovieSceneAnimTypeID TypeId = FMovieSceneAnimTypeID::Unique();
13 Возвращает TypeId
```

<a id="sym-128683"></a>

## FMovieSceneComposurePostMoveSettingsSectionTemplate::FMovieSceneComposurePostMoveSettingsSectionTemplate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.cpp, строка 16 · function

```
FMovieSceneComposurePostMoveSettingsSectionTemplate::FMovieSceneComposurePostMoveSettingsSectionTemplate(const UMovieSceneComposurePostMoveSettingsSection & Section,const UMovieScenePropertyTrack & Track)
```

AST · строки 16–29

```
17 Инициализирует — : FMovieScenePropertySectionTemplate(Track.GetPropertyName(), Track.GetPropertyPath().ToString()) , BlendType(Section.GetBlendType().Get())
20 Записывает в Pivot[0] значение Section.Pivot[0]
21 Записывает в Pivot[1] значение Section.Pivot[1]
23 Записывает в Translation[0] значение Section.Translation[0]
24 Записывает в Translation[1] значение Section.Translation[1]
26 Записывает в RotationAngle значение Section.RotationAngle
28 Записывает в Scale значение Section.Scale
```

<a id="sym-128684"></a>

## FMovieSceneComposurePostMoveSettingsSectionTemplate::Evaluate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.cpp, строка 31 · function

```
void FMovieSceneComposurePostMoveSettingsSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 31–64

```
33 Объявляет — const FFrameTime Time = Context.GetTime();
34 Объявляет — UE::MovieScene::TMultiChannelValue<float, 6> AnimatedData;
37 Объявляет — auto EvalChannel = [&AnimatedData, Time](uint8 ChanneIndex, const FMovieSceneFloatChannel& Channel) { float Value = 0.f; if (Channel.Evaluate(Time, Value)) { AnimatedData.Set(ChanneIndex, Value); } };
46 Вызывает EvalChannel(0, Pivot[0])
47 Вызывает EvalChannel(1, Pivot[1])
49 Вызывает EvalChannel(2, Translation[0])
50 Вызывает EvalChannel(3, Translation[1])
52 Вызывает EvalChannel(4, RotationAngle)
54 Вызывает EvalChannel(5, Scale)
56 Если (!AnimatedData.IsEmpty())
58   Объявляет — FMovieSceneBlendingActuatorID ActuatorTypeID = EnsureActuator<FComposurePostMoveSettings>(ExecutionTokens.GetBlendingAccumulator());
61   Объявляет — float Weight = EvaluateEasing(Context.GetTime());
62   Вызывает ExecutionTokens.BlendToken(ActuatorTypeID, TBlendableToken<FComposurePostMoveSettings>(AnimatedData, BlendType, Weight))
```

<a id="sym-128685"></a>

## FMovieSceneComposurePostMoveSettingsSectionTemplate::Evaluate::__anon06dfe94b0102

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.cpp, строка 38 · function

```
FMovieSceneComposurePostMoveSettingsSectionTemplate::Evaluate::__anon06dfe94b0102(uint8 ChanneIndex, const FMovieSceneFloatChannel& Channel)
```

Лямбда AST · строки 38–44

```
37 Захват лямбды — [&AnimatedData, Time]
39 Объявляет — float Value = 0.f;
40 Если (Channel.Evaluate(Time, Value))
42   Вызывает AnimatedData.Set(ChanneIndex, Value)
```

<a id="sym-128686"></a>

## FMovieSceneComposurePostMoveSettingsSectionTemplate::FMovieSceneComposurePostMoveSettingsSectionTemplate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.h, строка 21 · function

```
FMovieSceneComposurePostMoveSettingsSectionTemplate::FMovieSceneComposurePostMoveSettingsSectionTemplate()
```

AST · строки 21–21

```
21 Инициализирует — : BlendType(EMovieSceneBlendType::Absolute)
21 Пустое тело функции.
```

<a id="sym-128687"></a>

## FMovieSceneComposurePostMoveSettingsSectionTemplate::FMovieSceneComposurePostMoveSettingsSectionTemplate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.h, строка 22 · prototype

```
FMovieSceneComposurePostMoveSettingsSectionTemplate::FMovieSceneComposurePostMoveSettingsSectionTemplate(const UMovieSceneComposurePostMoveSettingsSection & Section,const UMovieScenePropertyTrack & Track)
```

[Разбор связанной реализации](symbols-0129.md#sym-128683)

<a id="sym-128688"></a>

## FMovieSceneComposurePostMoveSettingsSectionTemplate::GetScriptStructImpl

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.h, строка 25 · function

```
UScriptStruct & FMovieSceneComposurePostMoveSettingsSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 25–25

```
25 Возвращает *StaticStruct()
```

<a id="sym-128689"></a>

## FMovieSceneComposurePostMoveSettingsSectionTemplate::Evaluate

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.h, строка 27 · prototype

```
void FMovieSceneComposurePostMoveSettingsSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128684)

<a id="sym-128690"></a>

## GetBlendingDataType

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.h, строка 45 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

[Разбор связанной реализации](symbols-0129.md#sym-128682)

<a id="sym-128691"></a>

## UE::MovieScene::MultiChannelFromData

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.h, строка 56 · function

```
void UE::MovieScene::MultiChannelFromData(const FComposurePostMoveSettings & In,TMultiChannelValue<float,6> & Out)
```

AST · строки 56–59

```
58 Записывает в Out значение { (float)In.Pivot.X, (float)In.Pivot.Y, (float)In.Translation.X, (float)In.Translation.Y, In.RotationAngle, In.Scale }
```

<a id="sym-128692"></a>

## UE::MovieScene::ResolveChannelsToData

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsSectionTemplate.h, строка 61 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<float,6> & In,FComposurePostMoveSettings & Out)
```

AST · строки 61–67

```
63 Записывает в Out.Pivot значение FVector2D(In[0], In[1])
64 Записывает в Out.Translation значение FVector2D(In[2], In[3])
65 Записывает в Out.RotationAngle значение In[4]
66 Записывает в Out.Scale значение In[5]
```

<a id="sym-128693"></a>

## UMovieSceneComposurePostMoveSettingsTrack::UMovieSceneComposurePostMoveSettingsTrack

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsTrack.cpp, строка 8 · function

```
UMovieSceneComposurePostMoveSettingsTrack::UMovieSceneComposurePostMoveSettingsTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–15

```
9 Инициализирует — : Super(ObjectInitializer)
11 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12   Записывает в TrackTint значение FColor(48, 227, 255, 65)
14 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-128694"></a>

## UMovieSceneComposurePostMoveSettingsTrack::SupportsType

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsTrack.cpp, строка 17 · function

```
bool UMovieSceneComposurePostMoveSettingsTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 17–20

```
19 Возвращает SectionClass == UMovieSceneComposurePostMoveSettingsSection::StaticClass()
```

<a id="sym-128695"></a>

## UMovieSceneComposurePostMoveSettingsTrack::CreateNewSection

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsTrack.cpp, строка 22 · function

```
UMovieSceneSection * UMovieSceneComposurePostMoveSettingsTrack::CreateNewSection()
```

AST · строки 22–25

```
24 Возвращает NewObject<UMovieSceneComposurePostMoveSettingsSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-128696"></a>

## UMovieSceneComposurePostMoveSettingsTrack::CreateTemplateForSection

Plugins/Compositing/Composure/Source/Composure/Private/MovieScene/MovieSceneComposurePostMoveSettingsTrack.cpp, строка 28 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneComposurePostMoveSettingsTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 28–31

```
30 Возвращает FMovieSceneComposurePostMoveSettingsSectionTemplate(*CastChecked<const UMovieSceneComposurePostMoveSettingsSection>(&InSection), *this)
```

<a id="sym-128697"></a>

## FCompositingParamPayload::GENERATED_USTRUCT_BODY

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 21 · prototype

```
FCompositingParamPayload::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-128698"></a>

## FNamedCompMaterialParam::GENERATED_USTRUCT_BODY

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 52 · prototype

```
FNamedCompMaterialParam::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-128699"></a>

## FNamedCompMaterialParam::FNamedCompMaterialParam

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 54 · function

```
FNamedCompMaterialParam::FNamedCompMaterialParam(const FName InParamName=NAME_None)
```

AST · строки 54–56

```
55 Инициализирует — : ParamName(InParamName)
56 Пустое тело функции.
```

<a id="sym-128700"></a>

## FNamedCompMaterialParam::FNamedCompMaterialParam

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 57 · function

```
FNamedCompMaterialParam::FNamedCompMaterialParam(const TCHAR * InParamName)
```

AST · строки 57–59

```
58 Инициализирует — : ParamName(InParamName)
59 Пустое тело функции.
```

<a id="sym-128701"></a>

## FNamedCompMaterialParam::operator FName

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 70 · function

```
FNamedCompMaterialParam::operator FName()
```

Границы Ctags · строки 70–73

```
72 Возвращает ParamName
```

<a id="sym-128702"></a>

## FNamedCompMaterialParam::operator ==

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 75 · function

```
bool FNamedCompMaterialParam::operator ==(const FNamedCompMaterialParam & Rhs) const
```

Результат определяет оператор == для левого операнда ParamName и правого операнда Rhs.ParamName.

AST · строки 75–78

```
77 Возвращает ParamName == Rhs.ParamName
```

<a id="sym-128703"></a>

## GetTypeHash

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 80 · function

```
uint32 GetTypeHash(const FNamedCompMaterialParam & InNamedParam)
```

Возвращает результат GetTypeHash с аргументами InNamedParam.ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает GetTypeHash(InNamedParam.ParamName)
```

<a id="sym-128704"></a>

## FCompositingMaterial::GENERATED_USTRUCT_BODY

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 95 · prototype

```
FCompositingMaterial::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-128705"></a>

## FCompositingMaterial::FCompositingMaterial

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 98 · prototype

```
FCompositingMaterial::FCompositingMaterial()
```

[Разбор связанной реализации](symbols-0129.md#sym-128427)

<a id="sym-128706"></a>

## FCompositingMaterial::ApplyParamOverrides

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 112 · prototype

```
bool FCompositingMaterial::ApplyParamOverrides(const ICompositingTextureLookupTable * TextureLookupTable)
```

[Разбор связанной реализации](symbols-0129.md#sym-128428)

<a id="sym-128707"></a>

## FCompositingMaterial::ResetMaterial

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 114 · prototype

```
void FCompositingMaterial::ResetMaterial()
```

[Разбор связанной реализации](symbols-0129.md#sym-128430)

<a id="sym-128708"></a>

## FCompositingMaterial::RenderToRenderTarget

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 116 · prototype

```
void FCompositingMaterial::RenderToRenderTarget(UObject * WorldContext,UTextureRenderTarget2D * Target)
```

[Разбор связанной реализации](symbols-0129.md#sym-128431)

<a id="sym-128709"></a>

## FCompositingMaterial::SetMaterialParam

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 119 · prototype

```
bool FCompositingMaterial::SetMaterialParam(const FName ParamName,float ScalarValue)
```

[Разбор связанной реализации](symbols-0129.md#sym-128432)

<a id="sym-128710"></a>

## FCompositingMaterial::SetMaterialParam

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 120 · prototype

```
bool FCompositingMaterial::SetMaterialParam(const FName ParamName,FLinearColor VectorValue)
```

[Разбор связанной реализации](symbols-0129.md#sym-128433)

<a id="sym-128711"></a>

## FCompositingMaterial::SetMaterialParam

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 121 · prototype

```
bool FCompositingMaterial::SetMaterialParam(const FName ParamName,UTexture * TextureValue)
```

[Разбор связанной реализации](symbols-0129.md#sym-128434)

<a id="sym-128712"></a>

## FCompositingMaterial::SetScalarOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 124 · prototype

```
void FCompositingMaterial::SetScalarOverride(const FName ParamName,const float ParamVal)
```

[Разбор связанной реализации](symbols-0129.md#sym-128435)

<a id="sym-128713"></a>

## FCompositingMaterial::GetScalarOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 125 · prototype

```
bool FCompositingMaterial::GetScalarOverride(const FName ParamName,float & OutParamVal)
```

[Разбор связанной реализации](symbols-0129.md#sym-128436)

<a id="sym-128714"></a>

## FCompositingMaterial::ResetScalarOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 126 · prototype

```
void FCompositingMaterial::ResetScalarOverride(const FName ParamName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128437)

<a id="sym-128715"></a>

## FCompositingMaterial::SetVectorOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 128 · prototype

```
void FCompositingMaterial::SetVectorOverride(const FName ParamName,const FLinearColor ParamVal)
```

[Разбор связанной реализации](symbols-0129.md#sym-128438)

<a id="sym-128716"></a>

## FCompositingMaterial::GetVectorOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 129 · prototype

```
bool FCompositingMaterial::GetVectorOverride(const FName ParamName,FLinearColor & OutParamVal)
```

[Разбор связанной реализации](symbols-0129.md#sym-128439)

<a id="sym-128717"></a>

## FCompositingMaterial::ResetVectorOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 130 · prototype

```
void FCompositingMaterial::ResetVectorOverride(const FName ParamName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128440)

<a id="sym-128718"></a>

## FCompositingMaterial::SetTextureOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 133 · prototype

```
void FCompositingMaterial::SetTextureOverride(const FName ParamName,UTexture * ParamVal)
```

[Разбор связанной реализации](symbols-0129.md#sym-128441)

Комментарий исходника

```
Set the override UTexture value for the named input material parameter
```

<a id="sym-128719"></a>

## FCompositingMaterial::GetTextureOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 136 · prototype

```
bool FCompositingMaterial::GetTextureOverride(const FName ParamName,UTexture * & OutParamVal)
```

[Разбор связанной реализации](symbols-0129.md#sym-128442)

Комментарий исходника

```
Get the override UTexture value for the named input material parameter
```

<a id="sym-128720"></a>

## FCompositingMaterial::ResetTextureOverride

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 139 · prototype

```
void FCompositingMaterial::ResetTextureOverride(const FName ParamName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128443)

Комментарий исходника

```
Remove the override for the named input material parameter and reset its value to the default
```

<a id="sym-128721"></a>

## FCompositingMaterial::ResetAllParamOverrides

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 141 · prototype

```
void FCompositingMaterial::ResetAllParamOverrides()
```

[Разбор связанной реализации](symbols-0129.md#sym-128444)

<a id="sym-128722"></a>

## FCompositingMaterial::MarkDirty

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 143 · function

```
void FCompositingMaterial::MarkDirty()
```

Выполняет присваивание bParamsModified из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в bParamsModified значение true
```

<a id="sym-128723"></a>

## FCompositingMaterial::GetMID

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 146 · prototype

```
UMaterialInstanceDynamic * FCompositingMaterial::GetMID()
```

[Разбор связанной реализации](symbols-0129.md#sym-128445)

<a id="sym-128724"></a>

## FCompositingMaterial::UpdateProxyMap

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingMaterialPass.h, строка 155 · prototype

```
void FCompositingMaterial::UpdateProxyMap()
```

[Разбор связанной реализации](symbols-0129.md#sym-128446)

<a id="sym-128725"></a>

## FCompositingTextureLookupTable::~FCompositingTextureLookupTable

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 14 · function

```
FCompositingTextureLookupTable::~FCompositingTextureLookupTable()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-128726"></a>

## FCompositingTextureLookupTable::RegisterPassResult

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 16 · prototype

```
void FCompositingTextureLookupTable::RegisterPassResult(FName KeyName,UTexture * Result,const int32 UsageTags=0x00)
```

[Разбор связанной реализации](symbols-0129.md#sym-128452)

<a id="sym-128727"></a>

## FCompositingTextureLookupTable::SetMostRecentResult

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 17 · prototype

```
void FCompositingTextureLookupTable::SetMostRecentResult(UTexture * Result)
```

[Разбор связанной реализации](symbols-0129.md#sym-128453)

<a id="sym-128728"></a>

## FCompositingTextureLookupTable::ResetAll

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 19 · prototype

```
void FCompositingTextureLookupTable::ResetAll()
```

[Разбор связанной реализации](symbols-0129.md#sym-128454)

<a id="sym-128729"></a>

## FCompositingTextureLookupTable::Empty

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 20 · prototype

```
void FCompositingTextureLookupTable::Empty(const int32 KeepTags=0x00)
```

[Разбор связанной реализации](symbols-0129.md#sym-128455)

<a id="sym-128730"></a>

## FCompositingTextureLookupTable::ClearTaggedEntries

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 21 · prototype

```
void FCompositingTextureLookupTable::ClearTaggedEntries(const int32 UsageTags,const bool bRemove=false)
```

[Разбор связанной реализации](symbols-0129.md#sym-128456)

<a id="sym-128731"></a>

## FCompositingTextureLookupTable::Remove

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 22 · prototype

```
void FCompositingTextureLookupTable::Remove(UTexture * Texture)
```

[Разбор связанной реализации](symbols-0129.md#sym-128457)

<a id="sym-128732"></a>

## FCompositingTextureLookupTable::LinkNestedSearchTable

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 24 · prototype

```
void FCompositingTextureLookupTable::LinkNestedSearchTable(FName KeyName,ICompositingTextureLookupTable * NestedLookupTable)
```

[Разбор связанной реализации](symbols-0129.md#sym-128458)

<a id="sym-128733"></a>

## FCompositingTextureLookupTable::ClearLinkedSearchTables

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 25 · prototype

```
void FCompositingTextureLookupTable::ClearLinkedSearchTables()
```

[Разбор связанной реализации](symbols-0129.md#sym-128459)

<a id="sym-128734"></a>

## FCompositingTextureLookupTable::FindUsageTags

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 27 · prototype

```
int32 FCompositingTextureLookupTable::FindUsageTags(FName LookupName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128460)

<a id="sym-128735"></a>

## FCompositingTextureLookupTable::FindNamedPassResult

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 31 · prototype

```
bool FCompositingTextureLookupTable::FindNamedPassResult(FName LookupName,UTexture * & OutTexture) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128461)

Комментарий исходника

```
~ Begin ICompositingTextureLookupTable interface
```

<a id="sym-128736"></a>

## FCompositingTextureLookupTable::FindNamedPassResult

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 32 · prototype

```
bool FCompositingTextureLookupTable::FindNamedPassResult(FName LookupName,bool bSearchLinkedTables,UTexture * & OutTexture) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128462)

<a id="sym-128737"></a>

## FCompositingTextureLookupTable::begin

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 52 · function

```
FInternalLookupTable::TRangedForIterator FCompositingTextureLookupTable::begin()
```

Возвращает результат LookupTable.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–52

```
52 Возвращает LookupTable.begin()
```

<a id="sym-128738"></a>

## FCompositingTextureLookupTable::begin

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 53 · function

```
FInternalLookupTable::TRangedForConstIterator FCompositingTextureLookupTable::begin() const
```

Возвращает результат LookupTable.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–53

```
53 Возвращает LookupTable.begin()
```

<a id="sym-128739"></a>

## FCompositingTextureLookupTable::end

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 54 · function

```
FInternalLookupTable::TRangedForIterator FCompositingTextureLookupTable::end()
```

Возвращает результат LookupTable.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–54

```
54 Возвращает LookupTable.end()
```

<a id="sym-128740"></a>

## FCompositingTextureLookupTable::end

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/CompositingTextureLookupTable.h, строка 55 · function

```
FInternalLookupTable::TRangedForConstIterator FCompositingTextureLookupTable::end() const
```

Возвращает результат LookupTable.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–55

```
55 Возвращает LookupTable.end()
```

<a id="sym-128741"></a>

## FInheritedTargetPool::FInheritedTargetPool

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 22 · prototype

```
FInheritedTargetPool::FInheritedTargetPool(UObject * Owner,FIntPoint NativeTargetResolution,ETextureRenderTargetFormat NativeTargetFormat,const FSharedTargetPoolPtr & InheritedPool,int32 UsageTags=0x00)
```

[Разбор связанной реализации](symbols-0129.md#sym-128289)

<a id="sym-128742"></a>

## FInheritedTargetPool::FInheritedTargetPool

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 23 · function

```
FInheritedTargetPool::FInheritedTargetPool()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-128743"></a>

## FInheritedTargetPool::FInheritedTargetPool

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 24 · prototype

```
FInheritedTargetPool::FInheritedTargetPool(FInheritedTargetPool & Other,FIntPoint NewTargetResolution,ETextureRenderTargetFormat NewTargetFormat)
```

[Разбор связанной реализации](symbols-0129.md#sym-128290)

<a id="sym-128744"></a>

## FInheritedTargetPool::IsValid

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 26 · prototype

```
bool FInheritedTargetPool::IsValid() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128291)

<a id="sym-128745"></a>

## FInheritedTargetPool::Reset

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 27 · prototype

```
void FInheritedTargetPool::Reset()
```

[Разбор связанной реализации](symbols-0129.md#sym-128292)

<a id="sym-128746"></a>

## FInheritedTargetPool::RequestRenderTarget

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 29 · prototype

```
UTextureRenderTarget2D * FInheritedTargetPool::RequestRenderTarget(float RenderScale=1.f)
```

[Разбор связанной реализации](symbols-0129.md#sym-128293)

<a id="sym-128747"></a>

## FInheritedTargetPool::RequestRenderTarget

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 30 · prototype

```
UTextureRenderTarget2D * FInheritedTargetPool::RequestRenderTarget(FIntPoint Dimensions,ETextureRenderTargetFormat Format)
```

[Разбор связанной реализации](symbols-0129.md#sym-128294)

<a id="sym-128748"></a>

## FInheritedTargetPool::ReleaseRenderTarget

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 31 · prototype

```
bool FInheritedTargetPool::ReleaseRenderTarget(UTextureRenderTarget2D * UsedTarget)
```

[Разбор связанной реализации](symbols-0129.md#sym-128295)

<a id="sym-128749"></a>

## FScopedTargetPoolTagAddendum::FScopedTargetPoolTagAddendum

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 50 · prototype

```
FScopedTargetPoolTagAddendum::FScopedTargetPoolTagAddendum(int32 NewTags,FInheritedTargetPool & TargetPool)
```

[Разбор связанной реализации](symbols-0129.md#sym-128296)

<a id="sym-128750"></a>

## FScopedTargetPoolTagAddendum::~FScopedTargetPoolTagAddendum

Plugins/Compositing/Composure/Source/Composure/Public/CompositingElements/InheritedCompositingTargetPool.h, строка 51 · prototype

```
FScopedTargetPoolTagAddendum::~FScopedTargetPoolTagAddendum()
```

[Разбор связанной реализации](symbols-0129.md#sym-128297)

<a id="sym-128751"></a>

## IComposurePlayerCompositingInterface::GENERATED_IINTERFACE_BODY

Plugins/Compositing/Composure/Source/Composure/Public/ComposurePlayerCompositingInterface.h, строка 18 · function

```
IComposurePlayerCompositingInterface::GENERATED_IINTERFACE_BODY()
```

Границы Ctags · строки 18–21

```
21 Пустое тело функции.
```

<a id="sym-128752"></a>

## FComposurePostMoveSettings::FComposurePostMoveSettings

Plugins/Compositing/Composure/Source/Composure/Public/ComposurePostMoves.h, строка 13 · function

```
GENERATED_USTRUCT_BODY () FComposurePostMoveSettings::FComposurePostMoveSettings()
```

AST · строки 13–19

```
15 Записывает в Pivot значение FVector2D(0.5, 0.5)
16 Записывает в Translation значение FVector2D(0, 0)
17 Записывает в RotationAngle значение 0
18 Записывает в Scale значение 1
```

<a id="sym-128753"></a>

## FComposurePostMoveSettings::GetProjectionMatrix

Plugins/Compositing/Composure/Source/Composure/Public/ComposurePostMoves.h, строка 43 · prototype

```
FMatrix FComposurePostMoveSettings::GetProjectionMatrix(float HorizontalFOVAngle,float AspectRatio) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128538)

Комментарий исходника

```
Returns a non-centered projection matrix.
@param HorizontalFOVAngle The desired horizontal FOV in degrees.
@param AspectRatio The desired aspect ratio.
```

<a id="sym-128754"></a>

## FComposurePostMoveSettings::GetCroppingUVTransformationMatrix

Plugins/Compositing/Composure/Source/Composure/Public/ComposurePostMoves.h, строка 48 · prototype

```
void FComposurePostMoveSettings::GetCroppingUVTransformationMatrix(float AspectRatio,FMatrix * OutCropingUVTransformationMatrix,FMatrix * OutUncropingUVTransformationMatrix) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128539)

Комментарий исходника

```
Returns UV transformation matrix and its inversed to crop.
@param AspectRatio The desired aspect ratio.
```

<a id="sym-128755"></a>

## FComposureUVMapSettings::FComposureUVMapSettings

Plugins/Compositing/Composure/Source/Composure/Public/ComposureUVMap.h, строка 13 · function

```
GENERATED_USTRUCT_BODY () FComposureUVMapSettings::FComposureUVMapSettings()
```

AST · строки 13–19

```
14 Инициализирует — : PreUVDisplacementMatrix(FMatrix::Identity) , PostUVDisplacementMatrix(FMatrix::Identity) , DisplacementDecodeParameters(FVector2D(1, 0)) , DisplacementTexture(nullptr) , bUseDisplacementBlueAndAlphaChannels(false)
19 Пустое тело функции.
```

<a id="sym-128756"></a>

## FComposureUVMapSettings::SetMaterialParameters

Plugins/Compositing/Composure/Source/Composure/Public/ComposureUVMap.h, строка 44 · prototype

```
void FComposureUVMapSettings::SetMaterialParameters(class UMaterialInstanceDynamic * MID) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128561)

Комментарий исходника

```
Sets parameters of a material that uses MF_UVMap_SampleLocation material function.
```

<a id="sym-128757"></a>

## FComposureUVMapSettings::InvertEncodingParameters

Plugins/Compositing/Composure/Source/Composure/Public/ComposureUVMap.h, строка 51 · function

```
FVector2D FComposureUVMapSettings::InvertEncodingParameters(FVector2D EncodingParameters)
```

Возвращает результат FVector2D с аргументами 1.f / EncodingParameters.X, EncodingParameters.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FVector2D(1.f / EncodingParameters.X, EncodingParameters.Y)
```

<a id="sym-128758"></a>

## FComposureUtils::SetEngineShowFlagsForPostprocessingOnly

Plugins/Compositing/Composure/Source/Composure/Public/ComposureUtils.h, строка 12 · prototype

```
void FComposureUtils::SetEngineShowFlagsForPostprocessingOnly(struct FEngineShowFlags & InOutEngineShowflags)
```

[Разбор связанной реализации](symbols-0129.md#sym-128562)

Комментарий исходника

```
Disables the showflags to a scene capture post processing only.
```

<a id="sym-128759"></a>

## FComposureUtils::GetRedGreenUVFactorsFromChromaticAberration

Plugins/Compositing/Composure/Source/Composure/Public/ComposureUtils.h, строка 16 · prototype

```
FVector2D FComposureUtils::GetRedGreenUVFactorsFromChromaticAberration(float ChromaticAberrationAmount)
```

[Разбор связанной реализации](symbols-0129.md#sym-128563)

Комментарий исходника

```
Returns the red and green channel fringe factors from percentage of chromatic aberration.
```

<a id="sym-128760"></a>

## ICompEditorImagePreviewInterface::OnBeginPreview

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompEditorImagePreviewInterface.h, строка 24 · function

```
void ICompEditorImagePreviewInterface::OnBeginPreview()
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-128761"></a>

## ICompEditorImagePreviewInterface::GetEditorPreviewImage

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompEditorImagePreviewInterface.h, строка 25 · prototype

```
UTexture * ICompEditorImagePreviewInterface::GetEditorPreviewImage()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128762"></a>

## ICompEditorImagePreviewInterface::OnEndPreview

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompEditorImagePreviewInterface.h, строка 26 · function

```
void ICompEditorImagePreviewInterface::OnEndPreview()
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-128763"></a>

## ICompEditorImagePreviewInterface::UseImplicitGammaForPreview

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompEditorImagePreviewInterface.h, строка 27 · prototype

```
bool ICompEditorImagePreviewInterface::UseImplicitGammaForPreview() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128764"></a>

## FCompFreezeFrameController::FCompFreezeFrameController

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 15 · function

```
FCompFreezeFrameController::FCompFreezeFrameController(int32 & FreezeFlagsRef)
```

AST · строки 15–17

```
16 Инициализирует — : FreezeFlags(FreezeFlagsRef)
17 Пустое тело функции.
```

<a id="sym-128765"></a>

## FCompFreezeFrameController::IsLocked

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 19 · function

```
bool FCompFreezeFrameController::IsLocked() const
```

Возвращает результат LockKey.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LockKey.IsValid()
```

<a id="sym-128766"></a>

## FCompFreezeFrameController::Lock

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 24 · function

```
FFreezeFrameControlHandle FCompFreezeFrameController::Lock()
```

AST · строки 24–32

```
26 Если (ensure(!IsLocked()))
28   Записывает в LockKey значение FGuid::NewGuid()
29   Возвращает LockKey
31 Возвращает FGuid()
```

<a id="sym-128767"></a>

## FCompFreezeFrameController::Unlock

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 34 · function

```
bool FCompFreezeFrameController::Unlock(const FFreezeFrameControlHandle & InLockKey)
```

AST · строки 34–41

```
36 Если (InLockKey == LockKey)
38   Вызывает LockKey.Invalidate()
40 Возвращает !IsLocked()
```

<a id="sym-128768"></a>

## FCompFreezeFrameController::GetFreezeFlags

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 43 · function

```
ETargetUsageFlags FCompFreezeFrameController::GetFreezeFlags() const
```

AST · строки 43–43

```
43 Возвращает (ETargetUsageFlags)FreezeFlags
```

<a id="sym-128769"></a>

## FCompFreezeFrameController::SetFreezeFlags

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 45 · prototype

```
bool FCompFreezeFrameController::SetFreezeFlags(ETargetUsageFlags InFreezeFlags,bool bClearOthers=false,const FFreezeFrameControlHandle & LockKey=FFreezeFrameControlHandle ())
```

[Разбор связанной реализации](symbols-0129.md#sym-128575)

<a id="sym-128770"></a>

## FCompFreezeFrameController::ClearFreezeFlags

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 46 · prototype

```
bool FCompFreezeFrameController::ClearFreezeFlags(ETargetUsageFlags InFreezeFlags,const FFreezeFrameControlHandle & LockKey=FFreezeFrameControlHandle ())
```

[Разбор связанной реализации](symbols-0129.md#sym-128576)

<a id="sym-128771"></a>

## FCompFreezeFrameController::ClearFreezeFlags

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 47 · prototype

```
bool FCompFreezeFrameController::ClearFreezeFlags(const FFreezeFrameControlHandle & LockKey=FFreezeFrameControlHandle ())
```

[Разбор связанной реализации](symbols-0129.md#sym-128577)

<a id="sym-128772"></a>

## FCompFreezeFrameController::operator ETargetUsageFlags

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 49 · function

```
FCompFreezeFrameController::operator ETargetUsageFlags() const
```

Возвращает результат GetFreezeFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–49

```
49 Возвращает GetFreezeFlags()
```

<a id="sym-128773"></a>

## FCompFreezeFrameController::operator int32

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 50 · function

```
FCompFreezeFrameController::operator int32()
```

Границы Ctags · строки 50–50

```
50 Возвращает (int32)GetFreezeFlags()
```

<a id="sym-128774"></a>

## FCompFreezeFrameController::HasAnyFlags

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 52 · prototype

```
bool FCompFreezeFrameController::HasAnyFlags(ETargetUsageFlags InFreezeFlags)
```

[Разбор связанной реализации](symbols-0129.md#sym-128578)

<a id="sym-128775"></a>

## FCompFreezeFrameController::HasAllFlags

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 53 · prototype

```
bool FCompFreezeFrameController::HasAllFlags(ETargetUsageFlags InFreezeFlags)
```

[Разбор связанной реализации](symbols-0129.md#sym-128579)

<a id="sym-128776"></a>

## FCompFreezeFrameController::FCompFreezeFrameController

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompFreezeFrameController.h, строка 62 · prototype

```
FCompFreezeFrameController::FCompFreezeFrameController(EForceInit Default=ForceInit)
```

[Разбор связанной реализации](symbols-0129.md#sym-128574)

Комментарий исходника

```
DO NOT USE - For UObject construction only
```

<a id="sym-128777"></a>

## ICompImageColorPickerInterface::GetColorPickerDisplayImage

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompImageColorPickerInterface.h, строка 26 · prototype

```
UTexture * ICompImageColorPickerInterface::GetColorPickerDisplayImage()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128778"></a>

## ICompImageColorPickerInterface::GetColorPickerTarget

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompImageColorPickerInterface.h, строка 27 · prototype

```
UTextureRenderTarget2D * ICompImageColorPickerInterface::GetColorPickerTarget()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128779"></a>

## ICompImageColorPickerInterface::GetFreezeFrameController

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/CompImageColorPickerInterface.h, строка 28 · prototype

```
FCompFreezeFrameController * ICompImageColorPickerInterface::GetFreezeFrameController()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128780"></a>

## ICompositingEditor::GetModularFeatureName

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/ICompositingEditor.h, строка 21 · function

```
FName ICompositingEditor::GetModularFeatureName()
```

AST · строки 21–25

```
23 Объявляет — static FName FeatureName = FName(TEXT("ComposureCompositingEditor"));
24 Возвращает FeatureName
```

<a id="sym-128781"></a>

## ICompositingEditor::Get

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/ICompositingEditor.h, строка 26 · prototype

```
ICompositingEditor * ICompositingEditor::Get()
```

[Разбор связанной реализации](symbols-0129.md#sym-128619)

<a id="sym-128782"></a>

## ICompositingEditor::DECLARE_DELEGATE_RetVal

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/ICompositingEditor.h, строка 29 · prototype

```
ICompositingEditor::DECLARE_DELEGATE_RetVal(UTexture *,FGetPreviewTexture)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (UTexture *,FGetPreviewTexture). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-128783"></a>

## ICompositingEditor::ConstructCompositingPreviewPane

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/ICompositingEditor.h, строка 30 · prototype

```
TSharedPtr<SWidget> ICompositingEditor::ConstructCompositingPreviewPane(TWeakUIntrfacePtr<ICompEditorImagePreviewInterface> PreviewTarget)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128784"></a>

## ICompositingEditor::DECLARE_DELEGATE_ThreeParams

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/ICompositingEditor.h, строка 33 · prototype

```
ICompositingEditor::DECLARE_DELEGATE_ThreeParams(FPickerResultHandler,const FVector2D &,const FLinearColor &,bool)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FPickerResultHandler,const FVector2D &,const FLinearColor &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-128785"></a>

## ICompositingEditor::RequestCompositingPickerWindow

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/ICompositingEditor.h, строка 34 · prototype

```
TSharedPtr<SWindow> ICompositingEditor::RequestCompositingPickerWindow(TWeakUIntrfacePtr<ICompImageColorPickerInterface> PickerTarget,const bool bAverageColorOnDrag,const FPickerResultHandler & OnPick,const FSimpleDelegate & OnCancel,const FText & WindowTitle)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128786"></a>

## ICompositingEditor::DeferCompositingDraw

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/ICompositingEditor.h, строка 37 · prototype

```
bool ICompositingEditor::DeferCompositingDraw(ACompositingElement * CompElement)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128787"></a>

## ICompositingEditor::RequestRedraw

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/ICompositingEditor.h, строка 38 · prototype

```
void ICompositingEditor::RequestRedraw()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-128788"></a>

## TWeakUIntrfacePtr::TWeakUIntrfacePtr

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/WeakUInterfacePtr.h, строка 15 · function

```
TWeakUIntrfacePtr::TWeakUIntrfacePtr(UObject * InObject=nullptr)
```

AST · строки 15–19

```
16 Инициализирует — : Object(InObject)
18 Записывает в IntrefacePtr значение Cast<T>(Object)
```

<a id="sym-128789"></a>

## TWeakUIntrfacePtr::TWeakUIntrfacePtr

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/WeakUInterfacePtr.h, строка 22 · function

```
TWeakUIntrfacePtr::TWeakUIntrfacePtr(const TWeakUIntrfacePtr<U> & Rhs)
```

AST · строки 22–26

```
24 Записывает в IntrefacePtr значение Cast<T>(Rhs.Get())
25 Записывает в Object значение Rhs.GetObject()
```

<a id="sym-128790"></a>

## TWeakUIntrfacePtr::IsValid

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/WeakUInterfacePtr.h, строка 28 · function

```
bool TWeakUIntrfacePtr::IsValid() const
```

AST · строки 28–31

```
30 Возвращает Object.IsValid() && IntrefacePtr
```

<a id="sym-128791"></a>

## TWeakUIntrfacePtr::Get

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/WeakUInterfacePtr.h, строка 33 · function

```
T * TWeakUIntrfacePtr::Get() const
```

AST · строки 33–36

```
35 Возвращает IsValid() ? IntrefacePtr : nullptr
```

<a id="sym-128792"></a>

## TWeakUIntrfacePtr::operator *

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/WeakUInterfacePtr.h, строка 38 · function

```
T & TWeakUIntrfacePtr::operator *() const
```

Границы Ctags · строки 38–42

```
40 Вызывает check(IsValid())
41 Возвращает *Get()
```

<a id="sym-128793"></a>

## TWeakUIntrfacePtr::operator ->

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/WeakUInterfacePtr.h, строка 44 · function

```
T * TWeakUIntrfacePtr::operator ->() const
```

AST · строки 44–48

```
46 Вызывает check(IsValid())
47 Возвращает Get()
```

<a id="sym-128794"></a>

## TWeakUIntrfacePtr::Reset

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/WeakUInterfacePtr.h, строка 50 · function

```
void TWeakUIntrfacePtr::Reset()
```

AST · строки 50–54

```
52 Записывает в IntrefacePtr значение nullptr
53 Вызывает Object.Reset()
```

<a id="sym-128795"></a>

## TWeakUIntrfacePtr::GetObject

Plugins/Compositing/Composure/Source/Composure/Public/EditorSupport/WeakUInterfacePtr.h, строка 56 · function

```
TWeakObjectPtr<UObject> TWeakUIntrfacePtr::GetObject() const
```

AST · строки 56–59

```
58 Возвращает Object
```

<a id="sym-128796"></a>

## IComposure::Get

Plugins/Compositing/Composure/Source/Composure/Public/IComposure.h, строка 24 · function

```
IComposure & IComposure::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IComposure >( "Composure" )
```

<a id="sym-128797"></a>

## IComposure::IsAvailable

Plugins/Compositing/Composure/Source/Composure/Public/IComposure.h, строка 34 · function

```
bool IComposure::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "Composure" )
```

<a id="sym-128798"></a>

## IMovieSceneComposureExportClient::InitializeForExport

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/IMovieSceneComposureExportClient.h, строка 34 · prototype

```
void IMovieSceneComposureExportClient::InitializeForExport(UMovieSceneComposureExportInitializer * ExportInitializer)
```

Явное объявление · строки 34–34

```
34 Объявляет событие IMovieSceneComposureExportClient::InitializeForExport для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-128799"></a>

## UMovieSceneComposureExportTrack::UMovieSceneComposureExportTrack

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 49 · prototype

```
UMovieSceneComposureExportTrack::UMovieSceneComposureExportTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0129.md#sym-128667)

<a id="sym-128800"></a>

## UMovieSceneComposureExportTrack::CreateNewSection

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 52 · prototype

```
UMovieSceneSection * UMovieSceneComposureExportTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0129.md#sym-128671)

<a id="sym-128801"></a>

## UMovieSceneComposureExportTrack::IsEmpty

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 54 · function

```
bool UMovieSceneComposureExportTrack::IsEmpty() const
```

AST · строки 54–54

```
54 Возвращает Sections.Num() == 0
```

<a id="sym-128802"></a>

## UMovieSceneComposureExportTrack::SupportsType

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 55 · prototype

```
bool UMovieSceneComposureExportTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128668)

<a id="sym-128803"></a>

## UMovieSceneComposureExportTrack::AddSection

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 56 · function

```
void UMovieSceneComposureExportTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.AddUnique с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает Sections.AddUnique(&Section)
```

<a id="sym-128804"></a>

## UMovieSceneComposureExportTrack::GetAllSections

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 57 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneComposureExportTrack::GetAllSections() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Sections
```

<a id="sym-128805"></a>

## UMovieSceneComposureExportTrack::HasSection

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 58 · function

```
bool UMovieSceneComposureExportTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает Sections.Contains(&Section)
```

<a id="sym-128806"></a>

## UMovieSceneComposureExportTrack::RemoveSection

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 59 · function

```
void UMovieSceneComposureExportTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает Sections.Remove(&Section)
```

<a id="sym-128807"></a>

## UMovieSceneComposureExportTrack::RemoveSectionAt

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 60 · function

```
void UMovieSceneComposureExportTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-128808"></a>

## UMovieSceneComposureExportTrack::SupportsMultipleRows

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 61 · function

```
bool UMovieSceneComposureExportTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-128809"></a>

## UMovieSceneComposureExportTrack::CreateTemplateForSection

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 62 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneComposureExportTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128669)

<a id="sym-128810"></a>

## UMovieSceneComposureExportTrack::GetDisplayName

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 65 · prototype

```
FText UMovieSceneComposureExportTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128670)

<a id="sym-128811"></a>

## UMovieSceneComposureExportSection::UMovieSceneComposureExportSection

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposureExportTrack.h, строка 80 · prototype

```
UMovieSceneComposureExportSection::UMovieSceneComposureExportSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0129.md#sym-128672)

<a id="sym-128812"></a>

## UMovieSceneComposurePostMoveSettingsTrack::UMovieSceneComposurePostMoveSettingsTrack

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposurePostMoveSettingsTrack.h, строка 19 · prototype

```
UMovieSceneComposurePostMoveSettingsTrack::UMovieSceneComposurePostMoveSettingsTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0129.md#sym-128693)

<a id="sym-128813"></a>

## UMovieSceneComposurePostMoveSettingsTrack::SupportsType

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposurePostMoveSettingsTrack.h, строка 23 · prototype

```
bool UMovieSceneComposurePostMoveSettingsTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128694)

<a id="sym-128814"></a>

## UMovieSceneComposurePostMoveSettingsTrack::CreateNewSection

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposurePostMoveSettingsTrack.h, строка 24 · prototype

```
UMovieSceneSection * UMovieSceneComposurePostMoveSettingsTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0129.md#sym-128695)

<a id="sym-128815"></a>

## UMovieSceneComposurePostMoveSettingsTrack::CreateTemplateForSection

Plugins/Compositing/Composure/Source/Composure/Public/MovieScene/MovieSceneComposurePostMoveSettingsTrack.h, строка 25 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneComposurePostMoveSettingsTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128696)

<a id="sym-128816"></a>

## LLM_DEFINE_TAG

Plugins/Compositing/Composure/Source/ComposureEditor/Private/ComposureEditorModule.cpp, строка 10 · prototype

```
LLM_DEFINE_TAG(Composure_ComposureEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-128817"></a>

## DEFINE_LOG_CATEGORY

Plugins/Compositing/Composure/Source/ComposureEditor/Private/ComposureEditorModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogComposureEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-128818"></a>

## FComposureEditorModule::StartupModule

Plugins/Compositing/Composure/Source/ComposureEditor/Private/ComposureEditorModule.cpp, строка 15 · function

```
void FComposureEditorModule::StartupModule()
```

AST · строки 15–22

```
17 Вызывает LLM_SCOPE_BYTAG(Composure_ComposureEditor)
19 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
20 Записывает в CreatePostMoveSettingsPropertyTrackEditorHandle значение SequencerModule.RegisterPropertyTrackEditor<FComposurePostMoveSettingsPropertyTrackEditor>()
21 Записывает в ComposureExportTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateLambda([](TSharedRef<ISequencer> In){ return MakeShared<FComposureExportTrackEditor>(In); }))
```

<a id="sym-128819"></a>

## FComposureEditorModule::StartupModule::__anone62694550102

Plugins/Compositing/Composure/Source/ComposureEditor/Private/ComposureEditorModule.cpp, строка 21 · function

```
FComposureEditorModule::StartupModule::__anone62694550102(TSharedRef<ISequencer> In)
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — []
21 Возвращает MakeShared<FComposureExportTrackEditor>(In)
```

<a id="sym-128820"></a>

## FComposureEditorModule::ShutdownModule

Plugins/Compositing/Composure/Source/ComposureEditor/Private/ComposureEditorModule.cpp, строка 24 · function

```
void FComposureEditorModule::ShutdownModule()
```

AST · строки 24–34

```
26 Вызывает LLM_SCOPE_BYTAG(Composure_ComposureEditor)
28 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
29 Если (SequencerModule != nullptr)
31   Вызывает SequencerModule->UnRegisterTrackEditor(CreatePostMoveSettingsPropertyTrackEditorHandle)
32   Вызывает SequencerModule->UnRegisterTrackEditor(ComposureExportTrackEditorHandle)
```

<a id="sym-128821"></a>

## FComposureExportTrackEditor::FComposureExportTrackEditor

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 19 · function

```
FComposureExportTrackEditor::FComposureExportTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 19–23

```
20 Инициализирует — : FKeyframeTrackEditor(InSequencer)
22 Записывает в OnActorAddedToSequencerHandle значение InSequencer->OnActorAddedToSequencer().AddRaw(this, &FComposureExportTrackEditor::HandleActorAdded)
```

<a id="sym-128822"></a>

## FComposureExportTrackEditor::~FComposureExportTrackEditor

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 25 · function

```
FComposureExportTrackEditor::~FComposureExportTrackEditor()
```

AST · строки 25–32

```
27 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
28 Если (SequencerPtr.IsValid())
30   Вызывает SequencerPtr->OnActorAddedToSequencer().Remove(OnActorAddedToSequencerHandle)
```

<a id="sym-128823"></a>

## FComposureExportTrackEditor::BuildTrackContextMenu

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 34 · function

```
void FComposureExportTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 34–73

```
36 Объявляет — UMovieSceneComposureExportTrack* ExportTrack = Cast<UMovieSceneComposureExportTrack>(Track);
38 Объявляет — auto PopulateSubMenu = [this, ExportTrack](FMenuBuilder& SubMenuBuilder) { FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor"); // Create a details view for the track FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bAllowSearch = false; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; DetailsViewArgs.bHideSelectionTip = true; DetailsViewArgs.DefaultsOnlyVisibility = EEditDefaultsOnlyNodeVisibility::Automatic; DetailsViewArgs.bShowOptions = false; DetailsViewArgs.ColumnWidth = 0.55f; TSharedRef<IDetailsView> DetailsView = PropertyEditor.CreateDetailView(DetailsViewArgs); // Assign the object DetailsView->SetObject(ExportTrack, true); TSharedPtr<ISequencer> SequencerPtr = GetSequencer(); const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f; const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f; // Add it to the menu TSharedRef< SWidget > DetailsViewWidget = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ DetailsView ]; SubMenuBuilder.AddWidget(DetailsViewWidget, FText(), true, false); };
72 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("Properties_MenuText", "Properties"), FText(), FNewMenuDelegate::CreateLambda(PopulateSubMenu))
```

<a id="sym-128824"></a>

## FComposureExportTrackEditor::BuildTrackContextMenu::__anona07ed4c00102

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 39 · function

```
FComposureExportTrackEditor::BuildTrackContextMenu::__anona07ed4c00102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 39–70

```
38 Захват лямбды — [this, ExportTrack]
40 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
43 Объявляет — FDetailsViewArgs DetailsViewArgs;
44 Записывает в DetailsViewArgs.bAllowSearch значение false
45 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
46 Записывает в DetailsViewArgs.bHideSelectionTip значение true
47 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
48 Записывает в DetailsViewArgs.bShowOptions значение false
49 Записывает в DetailsViewArgs.ColumnWidth значение 0.55f
51 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditor.CreateDetailView(DetailsViewArgs);
54 Вызывает DetailsView->SetObject(ExportTrack, true)
56 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
57 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
58 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
61 Объявляет — TSharedRef< SWidget > DetailsViewWidget = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ DetailsView ];
69 Вызывает SubMenuBuilder.AddWidget(DetailsViewWidget, FText(), true, false)
```

<a id="sym-128825"></a>

## FComposureExportTrackEditor::GetDisplayName

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 75 · function

```
FText FComposureExportTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ComposureExportTrackEditor_DisplayName", "Composure Export". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("ComposureExportTrackEditor_DisplayName", "Composure Export")
```

<a id="sym-128826"></a>

## FComposureExportTrackEditor::BuildObjectBindingTrackMenu

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 80 · function

```
void FComposureExportTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 80–140

```
82 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
83 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
85 Объявляет — TSet<FName> ExistingPasses;
87 Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBindings[0]);
88 Если (Binding)
90   Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
92     Объявляет — UMovieSceneComposureExportTrack* ExportTrack = Cast<UMovieSceneComposureExportTrack>(Track);
93     Если (ExportTrack)
95       Вызывает ExistingPasses.Add(ExportTrack->Pass.TransformPassName)
101 Перебор — for (TWeakObjectPtr<> WeakObject : SequencerPtr->FindObjectsInCurrentSequence(ObjectBindings[0]))
103   Объявляет — ACompositingElement* CompShotElement = Cast<ACompositingElement>(WeakObject.Get());
104   Если (CompShotElement)
106     Если (!ExistingPasses.Contains(NAME_None))
108       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddOutputTrack_Label", "Export Output"), LOCTEXT("AddOutputTrack_Tooltip", "Adds a new track that controls whether this composure element's output should be captured as part of a Sequencer capture."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FComposureExportTrackEditor::AddNewTrack, ObjectBindings, FName(), true, FName("Output")) ) )
119     Объявляет — TArray<UCompositingElementTransform*> TransformPasses = CompShotElement->GetTransformsList();
120     Цикл — for (int32 Index = 0; Index < TransformPasses.Num(); ++Index)
122       Объявляет — UCompositingElementTransform* TransformPass = TransformPasses[Index];
124       Если (TransformPass && !ExistingPasses.Contains(TransformPass->PassName))
126         Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("AddTrack_Label", "Export Transform Pass '{0}'"), FText::FromName(TransformPass->PassName)), LOCTEXT("AddTrack_Tooltip", "Adds a new track that controls whether this composure element pass should be captured as part of a Sequencer capture."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FComposureExportTrackEditor::AddNewTrack, ObjectBindings, TransformPass->PassName, false, FName()) ) )
137     Вызывает MenuBuilder.AddMenuSeparator()
```

<a id="sym-128827"></a>

## FComposureExportTrackEditor::AddNewTrack

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 142 · function

```
void FComposureExportTrackEditor::AddNewTrack(TArray<FGuid> ObjectBindings,FName InPassName,bool bRenamePass,FName InExportAs)
```

AST · строки 142–164

```
144 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
145 Если (SequencerPtr.IsValid())
147   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewTrack_Transaction", "Add Composure Export Track"));
149   Перебор — for (FGuid ObjectBinding : ObjectBindings)
151     Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
152     Объявляет — UMovieSceneComposureExportTrack* NewTrack = MovieScene->AddTrack<UMovieSceneComposureExportTrack>(ObjectBinding);
153     Объявляет — UMovieSceneComposureExportSection* NewSection = Cast<UMovieSceneComposureExportSection>(NewTrack->CreateNewSection());
155     Записывает в NewTrack->Pass.TransformPassName значение InPassName
156     Записывает в NewTrack->Pass.bRenamePass значение bRenamePass
157     Записывает в NewTrack->Pass.ExportedAs значение InExportAs
159     Вызывает NewTrack->AddSection(*NewSection)
162   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-128828"></a>

## FComposureExportTrackEditor::HandleActorAdded

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 166 · function

```
void FComposureExportTrackEditor::HandleActorAdded(AActor * Actor,FGuid TargetObjectGuid)
```

AST · строки 166–184

```
168 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
170 Объявляет — ACompositingElement* CompShotElement = Cast<ACompositingElement>(Actor);
171 Если (CompShotElement && SequencerPtr.IsValid())
173   Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
176   Объявляет — UMovieSceneComposureExportTrack* NewTrack = MovieScene->AddTrack<UMovieSceneComposureExportTrack>(TargetObjectGuid);
177   Объявляет — UMovieSceneComposureExportSection* NewSection = Cast<UMovieSceneComposureExportSection>(NewTrack->CreateNewSection());
179   Записывает в NewTrack->Pass.bRenamePass значение true
180   Записывает в NewTrack->Pass.ExportedAs значение "Output"
182   Вызывает NewTrack->AddSection(*NewSection)
```

<a id="sym-128829"></a>

## FComposureExportTrackEditor::SupportsSequence

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 186 · function

```
bool FComposureExportTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 186–189

```
188 Возвращает true
```

<a id="sym-128830"></a>

## FComposureExportTrackEditor::SupportsType

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.cpp, строка 191 · function

```
bool FComposureExportTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 191–194

```
193 Возвращает Type == UMovieSceneComposureExportTrack::StaticClass()
```

<a id="sym-128831"></a>

## FComposureExportTrackEditor::FComposureExportTrackEditor

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 12 · prototype

```
FComposureExportTrackEditor::FComposureExportTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0129.md#sym-128821)

<a id="sym-128832"></a>

## FComposureExportTrackEditor::~FComposureExportTrackEditor

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 13 · prototype

```
FComposureExportTrackEditor::~FComposureExportTrackEditor()
```

[Разбор связанной реализации](symbols-0129.md#sym-128822)

<a id="sym-128833"></a>

## FComposureExportTrackEditor::GetDisplayName

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 17 · prototype

```
FText FComposureExportTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128825)

<a id="sym-128834"></a>

## FComposureExportTrackEditor::BuildObjectBindingTrackMenu

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 18 · prototype

```
void FComposureExportTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0129.md#sym-128826)

<a id="sym-128835"></a>

## FComposureExportTrackEditor::BuildTrackContextMenu

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 19 · prototype

```
void FComposureExportTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0129.md#sym-128823)

<a id="sym-128836"></a>

## FComposureExportTrackEditor::SupportsType

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 20 · prototype

```
bool FComposureExportTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128830)

<a id="sym-128837"></a>

## FComposureExportTrackEditor::SupportsSequence

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 21 · prototype

```
bool FComposureExportTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128829)

<a id="sym-128838"></a>

## FComposureExportTrackEditor::HandleActorAdded

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 23 · prototype

```
void FComposureExportTrackEditor::HandleActorAdded(AActor * Actor,FGuid TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0129.md#sym-128828)

<a id="sym-128839"></a>

## FComposureExportTrackEditor::AddNewTrack

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposureExportTrackEditor.h, строка 24 · prototype

```
void FComposureExportTrackEditor::AddNewTrack(TArray<FGuid> ObjectBindings,FName InPassName,bool bRenamePass,FName ExportAs)
```

[Разбор связанной реализации](symbols-0129.md#sym-128827)

<a id="sym-128840"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::CreateTrackEditor

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.cpp, строка 15 · function

```
TSharedRef<ISequencerTrackEditor> FComposurePostMoveSettingsPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FComposurePostMoveSettingsPropertyTrackEditor(InSequencer))
```

<a id="sym-128841"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::GetDisplayName

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.cpp, строка 20 · function

```
FText FComposurePostMoveSettingsPropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ComposurePostMoveSettingsPropertyTrackEditor_DisplayName", "Composure Post Move Settings Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("ComposurePostMoveSettingsPropertyTrackEditor_DisplayName", "Composure Post Move Settings Property")
```

<a id="sym-128842"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::BuildTrackContextMenu

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.cpp, строка 25 · function

```
void FComposurePostMoveSettingsPropertyTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 25–41

```
27 Вызывает MenuBuilder.BeginSection("PostMoveSettings", NSLOCTEXT("PostMoveSettingsTrackEditor", "PostMoveSettingsMenuSection", "Post Move Settings"))
29 Объявляет — UMovieSceneComposurePostMoveSettingsTrack* PostMoveSettingsTrack = CastChecked<UMovieSceneComposurePostMoveSettingsTrack>(Track);
30 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PostMoveSettingsTrackEditor", "ImportPostMoveSettings", "Import from file..."), NSLOCTEXT("PostMoveSettingsTrackEditor", "ImportPostMoveSettingsToolTip", "Shows a dialog used to import post move track data from an external file."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FComposurePostMoveSettingsPropertyTrackEditor::ShowImportPostMoveSettingsDialog, PostMoveSettingsTrack)))
37 Вызывает MenuBuilder.EndSection()
39 Вызывает MenuBuilder.AddMenuSeparator()
40 Вызывает FPropertyTrackEditor::BuildTrackContextMenu(MenuBuilder, Track)
```

<a id="sym-128843"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::ShowImportPostMoveSettingsDialog

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.cpp, строка 44 · function

```
void FComposurePostMoveSettingsPropertyTrackEditor::ShowImportPostMoveSettingsDialog(UMovieSceneComposurePostMoveSettingsTrack * PostMoveSettingsTrack)
```

AST · строки 44–63

```
46 Объявляет — UMovieScene* ParentMovieScene = PostMoveSettingsTrack->GetTypedOuter<UMovieScene>();
47 Если (ParentMovieScene != nullptr)
49   Объявляет — TRange<FFrameNumber> PlaybackRange = ParentMovieScene->GetPlaybackRange();
50   Объявляет — const FFrameNumber StartFrame = PlaybackRange.GetLowerBound().IsInclusive() ? PlaybackRange.GetLowerBoundValue() : PlaybackRange.GetLowerBoundValue() + 1;
52   Объявляет — TSharedPtr<SWindow> TopLevelWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
53   Если (TopLevelWindow.IsValid())
55     Объявляет — TSharedRef<SWindow> Dialog = SNew(SComposurePostMoveSettingsImportDialog, ParentMovieScene->GetDisplayRate(), StartFrame) .OnImportSelected(this, &FComposurePostMoveSettingsPropertyTrackEditor::ImportPostMoveSettings, PostMoveSettingsTrack) .OnImportCanceled(this, &FComposurePostMoveSettingsPropertyTrackEditor::ImportCanceled);
59     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Dialog, TopLevelWindow.ToSharedRef())
60     Записывает в ImportDialog значение Dialog
```

<a id="sym-128844"></a>

## NotifyImportFailed

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.cpp, строка 66 · function

```
void NotifyImportFailed(FString Path,FText Message)
```

AST · строки 66–82

```
68 Объявляет — FText FormattedMessage = FText::Format( LOCTEXT("NotifyImportFailedFormat", "Failed to import {0}.  Message: {1}"), FText::FromString(Path), Message);
74 Вызывает UE_LOGF(LogComposureEditor, Warning, "%ls", *FormattedMessage.ToString())
77 Объявляет — FNotificationInfo Info(FormattedMessage);
78 Записывает в Info.ExpireDuration значение 5.0f
79 Записывает в Info.bFireAndForget значение true
80 Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
81 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-128845"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::ImportPostMoveSettings

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.cpp, строка 85 · function

```
void FComposurePostMoveSettingsPropertyTrackEditor::ImportPostMoveSettings(FString ImportFilePath,FFrameRate ImportFrameRate,FFrameNumber StartFrame,UMovieSceneComposurePostMoveSettingsTrack * PostMoveSettingsTrack)
```

AST · строки 85–169

```
87 Объявляет — TSharedPtr<SWindow> DialogPinned = ImportDialog.Pin();
88 Если (DialogPinned.IsValid())
90   Вызывает FSlateApplication::Get().RequestDestroyWindow(DialogPinned.ToSharedRef())
93 Объявляет — FString ImportFileContents;
94 Вызывает FFileHelper::LoadFileToString(ImportFileContents, *ImportFilePath)
95 Если (ImportFileContents.Len() == 0)
97   Вызывает NotifyImportFailed(ImportFilePath, LOCTEXT("EmptyImportFileMessgae", "File was empty."))
98   Завершает вызов без значения
101 Объявляет — UMovieSceneComposurePostMoveSettingsSection* PostMoveSettingsSection = CastChecked<UMovieSceneComposurePostMoveSettingsSection>(PostMoveSettingsTrack->CreateNewSection());
102 Вызывает PostMoveSettingsSection->SetRange(TRange<FFrameNumber>::All())
104 Объявляет — TArrayView<FMovieSceneFloatChannel*> Channels = PostMoveSettingsSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
106 Объявляет — FMovieSceneFloatChannel* PivotXCurve = Channels[0];
107 Объявляет — FMovieSceneFloatChannel* PivotYCurve = Channels[1];
108 Объявляет — FMovieSceneFloatChannel* TranslationXCurve = Channels[2];
109 Объявляет — FMovieSceneFloatChannel* TranslationYCurve = Channels[3];
110 Объявляет — FMovieSceneFloatChannel* RotationAngleCurve = Channels[4];
111 Объявляет — FMovieSceneFloatChannel* ScaleCurve = Channels[5];
113 Объявляет — TArray<FString> ImportFileLines;
114 Вызывает ImportFileContents.ParseIntoArray(ImportFileLines, TEXT("\n"), true)
116 Объявляет — FFrameRate TickResolution = PostMoveSettingsSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
118 Объявляет — FQualifiedFrameTime ImportTime(StartFrame, ImportFrameRate);
120 Объявляет — TRange<FFrameNumber> SectionRange(ImportTime.ConvertTo(TickResolution).FloorToFrame());
122 Объявляет — int32 LineNumber = 1;
123 Перебор — for (const FString& ImportFileLine : ImportFileLines)
125   Объявляет — FString ImportFileLineClean = ImportFileLine.Replace(TEXT("\r"), TEXT(""));
127   Объявляет — TArray<FString> ImportFileLineValues;
128   Вызывает ImportFileLineClean.ParseIntoArray(ImportFileLineValues, TEXT(" "), true)
130   Если (ImportFileLineValues.Num() > 0)
132     Если (ImportFileLineValues.Num() != 6)
134       Вызывает NotifyImportFailed(ImportFilePath, FText::Format(LOCTEXT("ParseFailedFormat", "Parse failed on line {0}."), LineNumber))
135       Завершает вызов без значения
138     Объявляет — const FFrameNumber Time = ImportTime.ConvertTo(TickResolution).FloorToFrame();
140     Объявляет — float PivotX = FCString::Atof(*ImportFileLineValues[0]);
141     Объявляет — float PivotY = FCString::Atof(*ImportFileLineValues[1]);
142     Вызывает PivotXCurve->AddCubicKey(Time, PivotX)
143     Вызывает PivotYCurve->AddCubicKey(Time, PivotY)
145     Объявляет — float TranslationX = FCString::Atof(*ImportFileLineValues[2]);
146     Объявляет — float TranslationY = FCString::Atof(*ImportFileLineValues[3]);
147     Вызывает TranslationXCurve->AddCubicKey(Time, TranslationX)
148     Вызывает TranslationYCurve->AddCubicKey(Time, TranslationY)
150     Объявляет — float Rotation = FCString::Atof(*ImportFileLineValues[4]);
151     Вызывает RotationAngleCurve->AddCubicKey(Time, Rotation)
153     Объявляет — float Scale = FCString::Atof(*ImportFileLineValues[5]);
154     Вызывает ScaleCurve->AddCubicKey(Time, Scale)
156     Вызывает SectionRange.SetUpperBound(TRangeBound<FFrameNumber>::Inclusive(Time))
158     Операция — ++ImportTime.Time.FrameNumber
160   Операция — LineNumber++
162 Вызывает PostMoveSettingsSection->SetRange(SectionRange)
164 Объявляет — FScopedTransaction ImportPostMoveSettingsTransaction(NSLOCTEXT("PostMoveSettingsPropertyTrackEditor", "ImportTransaction", "Import post move settings from file"));
165 Вызывает PostMoveSettingsTrack->Modify()
166 Вызывает PostMoveSettingsTrack->RemoveAllAnimationData()
167 Вызывает PostMoveSettingsTrack->AddSection(*PostMoveSettingsSection)
168 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-128846"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::ImportCanceled

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.cpp, строка 172 · function

```
void FComposurePostMoveSettingsPropertyTrackEditor::ImportCanceled()
```

AST · строки 172–179

```
174 Объявляет — TSharedPtr<SWindow> DialogPinned = ImportDialog.Pin();
175 Если (DialogPinned.IsValid())
177   Вызывает FSlateApplication::Get().RequestDestroyWindow(DialogPinned.ToSharedRef())
```

<a id="sym-128847"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::GenerateKeysFromPropertyChanged

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.cpp, строка 182 · function

```
void FComposurePostMoveSettingsPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 182–200

```
184 Объявляет — FPropertyPath StructPath = PropertyChangedParams.StructPathToKey;
185 Объявляет — FName ChannelName = StructPath.GetNumProperties() != 0 ? StructPath.GetLeafMostProperty().Property->GetFName() : NAME_None;
187 Объявляет — FComposurePostMoveSettings PostMoveSettings = PropertyChangedParams.GetPropertyValue<FComposurePostMoveSettings>();
189 Объявляет — const bool bKeyPivot = ChannelName == NAME_None || ChannelName == GET_MEMBER_NAME_CHECKED(FComposurePostMoveSettings, Pivot);
190 Объявляет — const bool bKeyTranslation = ChannelName == NAME_None || ChannelName == GET_MEMBER_NAME_CHECKED(FComposurePostMoveSettings, Translation);
191 Объявляет — const bool bKeyRotation = ChannelName == NAME_None || ChannelName == GET_MEMBER_NAME_CHECKED(FComposurePostMoveSettings, RotationAngle);
192 Объявляет — const bool bKeyScale = ChannelName == NAME_None || ChannelName == GET_MEMBER_NAME_CHECKED(FComposurePostMoveSettings, Scale);
194 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(0, PostMoveSettings.Pivot.X, bKeyPivot))
195 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(1, PostMoveSettings.Pivot.Y, bKeyPivot))
196 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(2, PostMoveSettings.Translation.X, bKeyTranslation))
197 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(3, PostMoveSettings.Translation.Y, bKeyTranslation))
198 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel>(4, PostMoveSettings.RotationAngle, bKeyRotation))
199 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel>(5, PostMoveSettings.Scale, bKeyScale))
```

<a id="sym-128848"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::FComposurePostMoveSettingsPropertyTrackEditor

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 14 · function

```
FComposurePostMoveSettingsPropertyTrackEditor::FComposurePostMoveSettingsPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 14–17

```
15 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
16 Пустое тело функции.
```

<a id="sym-128849"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::CreateTrackEditor

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 25 · prototype

```
TSharedRef<ISequencerTrackEditor> FComposurePostMoveSettingsPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0129.md#sym-128840)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-128850"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::GetDisplayName

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 29 · prototype

```
FText FComposurePostMoveSettingsPropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128841)

<a id="sym-128851"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::BuildTrackContextMenu

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 30 · prototype

```
void FComposurePostMoveSettingsPropertyTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0129.md#sym-128842)

<a id="sym-128852"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::GetAnimatedPropertyTypes

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 35 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FComposurePostMoveSettingsPropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 35–38

```
37 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromStructType("ComposurePostMoveSettings") })
```

<a id="sym-128853"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::GenerateKeysFromPropertyChanged

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 44 · prototype

```
void FComposurePostMoveSettingsPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-0129.md#sym-128847)

<a id="sym-128854"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::ShowImportPostMoveSettingsDialog

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 49 · prototype

```
void FComposurePostMoveSettingsPropertyTrackEditor::ShowImportPostMoveSettingsDialog(UMovieSceneComposurePostMoveSettingsTrack * PostMoveSettingsTrack)
```

[Разбор связанной реализации](symbols-0129.md#sym-128843)

Комментарий исходника

```
Shows a dialog for importing post move animation from an external file.
```

<a id="sym-128855"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::ImportPostMoveSettings

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 52 · prototype

```
void FComposurePostMoveSettingsPropertyTrackEditor::ImportPostMoveSettings(FString ImportFilePath,FFrameRate FrameRate,FFrameNumber StartFrame,UMovieSceneComposurePostMoveSettingsTrack * PostMoveSettingsTrack)
```

[Разбор связанной реализации](symbols-0129.md#sym-128845)

Комментарий исходника

```
Imports post move settings from an external file to the specified track with the specified settings.
```

<a id="sym-128856"></a>

## FComposurePostMoveSettingsPropertyTrackEditor::ImportCanceled

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/ComposurePostMoveSettingsPropertyTrackEditor.h, строка 55 · prototype

```
void FComposurePostMoveSettingsPropertyTrackEditor::ImportCanceled()
```

[Разбор связанной реализации](symbols-0129.md#sym-128846)

Комментарий исходника

```
Handles closing the import settings dialog when the import it canceled.
```

<a id="sym-128857"></a>

## SComposurePostMoveSettingsImportDialog::Construct

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 13 · function

```
void SComposurePostMoveSettingsImportDialog::Construct(const FArguments & InArgs,FFrameRate InFrameRate,FFrameNumber InStartFrame)
```

AST · строки 13–145

```
15 Записывает в FrameRate значение InFrameRate
16 Записывает в StartFrame значение InStartFrame
17 Записывает в OnImportSelected значение InArgs._OnImportSelected
18 Записывает в OnImportCanceled значение InArgs._OnImportCanceled
20 Объявляет — const FButtonStyle& ButtonStyle = FCoreStyle::Get().GetWidgetStyle< FButtonStyle >("Button");
22 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("PostMoveSettingsImportDialogTitle", "Import external post moves data")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(350, 170)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(10) [ SNew(SGridPanel) .FillColumn(1, 0.5f) .FillColumn(2, 0.5f) // File Path + SGridPanel::Slot(0, 0) .Padding(0, 0, 10, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FileLabel", "File name")) ] + SGridPanel::Slot(1, 0) .ColumnSpan(2) .Padding(0, 0, 0, 0) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a post moves text file...")) .BrowseDirectory(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)) .BrowseTitle(LOCTEXT("BrowseButtonTitle", "Choose a post moves text file")) .FileTypeFilter(TEXT("Text File (*.txt)|*.txt")) .FilePath(this, &SComposurePostMoveSettingsImportDialog::GetFilePath) .OnPathPicked(this, &SComposurePostMoveSettingsImportDialog::FilePathPicked) ] // Frame Rate + SGridPanel::Slot(0, 2) .Padding(0, 10, 10, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FrameRateLabel", "Frame Rate")) ] + SGridPanel::Slot(1, 2) .Padding(0, 10, 0, 0) [ SNew(SFrameRatePicker) .Value(this, &SComposurePostMoveSettingsImportDialog::GetFrameRate) .OnValueChanged(this, &SComposurePostMoveSettingsImportDialog::FrameRateChanged) ] // Start Frame + SGridPanel::Slot(0, 3) .Padding(0, 10, 10, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("StartFrameLabel", "Start Frame")) ] + SGridPanel::Slot(1, 3) .Padding(0, 10, 0, 0) [ SNew(SSpinBox<int32>) .MinValue(TOptional<int32>()) .MaxValue(TOptional<int32>()) .MaxSliderValue(TOptional<int32>()) .MinSliderValue(TOptional<int32>()) .Delta(1) .Value(this, &SComposurePostMoveSettingsImportDialog::GetStartFrame) .OnValueChanged(this, &SComposurePostMoveSettingsImportDialog::StartFrameChanged) ] ] ] // Buttons + SVerticalBox::Slot() .Padding(10) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ // Import button SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) .VAlign(VAlign_Bottom) [ SNew(SButton) .OnClicked(this, &SComposurePostMoveSettingsImportDialog::OnImportPressed) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ImportButtonLabel", "Import")) .Justification(ETextJustify::Center) .MinDesiredWidth(90) ] ] // Cancel button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(SButton) .OnClicked(this, &SComposurePostMoveSettingsImportDialog::OnCancelPressed) .Content() [ SNew(STextBlock) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .Justification(ETextJustify::Center) .MinDesiredWidth(90) ] ] ] ])
```

<a id="sym-128858"></a>

## SComposurePostMoveSettingsImportDialog::GetFilePath

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 147 · function

```
FString SComposurePostMoveSettingsImportDialog::GetFilePath() const
```

AST · строки 147–150

```
149 Возвращает FilePath
```

<a id="sym-128859"></a>

## SComposurePostMoveSettingsImportDialog::FilePathPicked

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 152 · function

```
void SComposurePostMoveSettingsImportDialog::FilePathPicked(const FString & PickedPath)
```

Выполняет присваивание FilePath из PickedPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в FilePath значение PickedPath
```

<a id="sym-128860"></a>

## SComposurePostMoveSettingsImportDialog::GetFrameRate

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 157 · function

```
FFrameRate SComposurePostMoveSettingsImportDialog::GetFrameRate() const
```

AST · строки 157–160

```
159 Возвращает FrameRate
```

<a id="sym-128861"></a>

## SComposurePostMoveSettingsImportDialog::GetStartFrame

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 162 · function

```
int32 SComposurePostMoveSettingsImportDialog::GetStartFrame() const
```

AST · строки 162–165

```
164 Возвращает StartFrame.Value
```

<a id="sym-128862"></a>

## SComposurePostMoveSettingsImportDialog::StartFrameChanged

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 167 · function

```
void SComposurePostMoveSettingsImportDialog::StartFrameChanged(int32 Value)
```

Выполняет присваивание StartFrame.Value из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в StartFrame.Value значение Value
```

<a id="sym-128863"></a>

## SComposurePostMoveSettingsImportDialog::FrameRateChanged

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 172 · function

```
void SComposurePostMoveSettingsImportDialog::FrameRateChanged(FFrameRate Value)
```

Выполняет присваивание FrameRate из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в FrameRate значение Value
```

<a id="sym-128864"></a>

## SComposurePostMoveSettingsImportDialog::OnCancelPressed

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 177 · function

```
FReply SComposurePostMoveSettingsImportDialog::OnCancelPressed()
```

AST · строки 177–181

```
179 Вызывает OnImportCanceled.ExecuteIfBound()
180 Возвращает FReply::Handled()
```

<a id="sym-128865"></a>

## SComposurePostMoveSettingsImportDialog::OnImportPressed

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.cpp, строка 183 · function

```
FReply SComposurePostMoveSettingsImportDialog::OnImportPressed()
```

AST · строки 183–187

```
185 Вызывает OnImportSelected.ExecuteIfBound(FilePath, FrameRate, StartFrame)
186 Возвращает FReply::Handled()
```

<a id="sym-128866"></a>

## SComposurePostMoveSettingsImportDialog::DECLARE_DELEGATE_ThreeParams

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 12 · prototype

```
SComposurePostMoveSettingsImportDialog::DECLARE_DELEGATE_ThreeParams(FOnImportSelected,FString,FFrameRate,FFrameNumber)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImportSelected,FString,FFrameRate,FFrameNumber). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-128867"></a>

## SComposurePostMoveSettingsImportDialog::DECLARE_DELEGATE

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 13 · prototype

```
SComposurePostMoveSettingsImportDialog::DECLARE_DELEGATE(FOnImportCanceled)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImportCanceled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-128868"></a>

## SComposurePostMoveSettingsImportDialog::SLATE_BEGIN_ARGS

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 16 · function

```
SComposurePostMoveSettingsImportDialog::SLATE_BEGIN_ARGS(SComposurePostMoveSettingsImportDialog)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-128869"></a>

## SComposurePostMoveSettingsImportDialog::SLATE_EVENT

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 18 · prototype

```
SComposurePostMoveSettingsImportDialog::SLATE_EVENT(FOnImportSelected,OnImportSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Event which is executed when the user selects import.
```

<a id="sym-128870"></a>

## SComposurePostMoveSettingsImportDialog::GetFilePath

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 34 · prototype

```
FString SComposurePostMoveSettingsImportDialog::GetFilePath() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128858)

<a id="sym-128871"></a>

## SComposurePostMoveSettingsImportDialog::FilePathPicked

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 35 · prototype

```
void SComposurePostMoveSettingsImportDialog::FilePathPicked(const FString & PickedPath)
```

[Разбор связанной реализации](symbols-0129.md#sym-128859)

<a id="sym-128872"></a>

## SComposurePostMoveSettingsImportDialog::GetFrameRate

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 37 · prototype

```
FFrameRate SComposurePostMoveSettingsImportDialog::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128860)

<a id="sym-128873"></a>

## SComposurePostMoveSettingsImportDialog::FrameRateChanged

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 38 · prototype

```
void SComposurePostMoveSettingsImportDialog::FrameRateChanged(FFrameRate Value)
```

[Разбор связанной реализации](symbols-0129.md#sym-128863)

<a id="sym-128874"></a>

## SComposurePostMoveSettingsImportDialog::GetStartFrame

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 40 · prototype

```
int32 SComposurePostMoveSettingsImportDialog::GetStartFrame() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128861)

<a id="sym-128875"></a>

## SComposurePostMoveSettingsImportDialog::StartFrameChanged

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 41 · prototype

```
void SComposurePostMoveSettingsImportDialog::StartFrameChanged(int32 Value)
```

[Разбор связанной реализации](symbols-0129.md#sym-128862)

<a id="sym-128876"></a>

## SComposurePostMoveSettingsImportDialog::OnCancelPressed

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 43 · prototype

```
FReply SComposurePostMoveSettingsImportDialog::OnCancelPressed()
```

[Разбор связанной реализации](symbols-0129.md#sym-128864)

<a id="sym-128877"></a>

## SComposurePostMoveSettingsImportDialog::OnImportPressed

Plugins/Compositing/Composure/Source/ComposureEditor/Private/Sequencer/SComposurePostMoveSettingsImportDialog.h, строка 44 · prototype

```
FReply SComposurePostMoveSettingsImportDialog::OnImportPressed()
```

[Разбор связанной реализации](symbols-0129.md#sym-128865)

<a id="sym-128878"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Compositing/Composure/Source/ComposureEditor/Public/ComposureEditorModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogComposureEditor,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-128879"></a>

## CompElementCollectionViewModel_Impl::PromptForElementClass

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 29 · prototype

```
UClass * CompElementCollectionViewModel_Impl::PromptForElementClass(const FText & PromptTitle,const TArray<TSubclassOf<ACompositingElement>> & ChoiceClasses)
```

[Разбор связанной реализации](symbols-0129.md#sym-128884)

Комментарий исходника

```
Opens a modal class picker dialog for selecting the type of element the user wishes to add.
```

<a id="sym-128880"></a>

## CompElementCollectionViewModel_Impl::GetChildElementNamesRecursive

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 31 · prototype

```
TArray<FName> CompElementCollectionViewModel_Impl::GetChildElementNamesRecursive(TWeakObjectPtr<ACompositingElement> RootElement)
```

[Разбор связанной реализации](symbols-0129.md#sym-128885)

<a id="sym-128881"></a>

## CompElementCollectionViewModel_Impl::SendAnalyticsElementAdded

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 34 · function

```
void CompElementCollectionViewModel_Impl::SendAnalyticsElementAdded(const FString & AddedElementClassName)
```

AST · строки 34–45

```
36 Если (!FEngineAnalytics::IsAvailable())
38   Завершает вызов без значения
41 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
42 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ClassName"), AddedElementClassName))
44 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Usage.Composure.AddedElement"), EventAttributes)
```

<a id="sym-128882"></a>

## FCompElementClassFilter::IsClassAllowed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 58 · function

```
bool FCompElementClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 58–62

```
60 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-128883"></a>

## FCompElementClassFilter::IsUnloadedClassAllowed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 64 · function

```
bool FCompElementClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 64–68

```
66 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-128884"></a>

## CompElementCollectionViewModel_Impl::PromptForElementClass

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 72 · function

```
UClass * CompElementCollectionViewModel_Impl::PromptForElementClass(const FText & PromptTitle,const TArray<TSubclassOf<ACompositingElement>> & ChoiceClasses)
```

AST · строки 72–92

```
74 Объявляет — FClassViewerInitializationOptions Options;
75 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
76 Объявляет — TSharedPtr<FCompElementClassFilter> Filter = MakeShareable(new FCompElementClassFilter);
77 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
79 Вызывает Options.ExtraPickerCommonClasses.Reserve(ChoiceClasses.Num())
80 Перебор — for (TSubclassOf<ACompositingElement> Class : ChoiceClasses)
82   Вызывает Options.ExtraPickerCommonClasses.Add(Class)
85 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_HideDropDown
86 Вызывает Filter->AllowedChildrenOfClasses.Add(ACompositingElement::StaticClass())
88 Объявляет — UClass* ChosenClass = nullptr;
89 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(PromptTitle, Options, ChosenClass, ACompositingElement::StaticClass());
91 Возвращает bPressedOk ? ChosenClass : nullptr
```

<a id="sym-128885"></a>

## CompElementCollectionViewModel_Impl::GetChildElementNamesRecursive

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 94 · function

```
TArray<FName> CompElementCollectionViewModel_Impl::GetChildElementNamesRecursive(TWeakObjectPtr<ACompositingElement> RootElement)
```

AST · строки 94–111

```
96 Объявляет — TArray<FName> ElementsToSelect;
98 Если (RootElement.IsValid())
100   Перебор — for (ACompositingElement* Child : RootElement->GetChildElements())
102     Если (Child)
104       Вызывает ElementsToSelect.Append(GetChildElementNamesRecursive(Child))
105       Вызывает ElementsToSelect.Add(Child->GetCompElementName())
110 Возвращает ElementsToSelect
```

<a id="sym-128886"></a>

## FCompElementCollectionViewModel::FCompElementCollectionViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 116 · function

```
FCompElementCollectionViewModel::FCompElementCollectionViewModel(const TSharedRef<ICompElementManager> & InElementsManager,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 116–121

```
117 Инициализирует — : CompElementManager(InElementsManager) , Editor(InEditor) , CommandList(MakeShareable(new FUICommandList)) , Filters(MakeShareable(new FCompElementFilterCollection))
121 Пустое тело функции.
```

<a id="sym-128887"></a>

## FCompElementCollectionViewModel::~FCompElementCollectionViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 123 · function

```
FCompElementCollectionViewModel::~FCompElementCollectionViewModel()
```

AST · строки 123–135

```
125 Если (Editor.IsValid())
127   Вызывает Editor->UnregisterForUndo(this)
130 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(CompElementCollectionViewModel_Impl::LvlEditorModuleName);
131 Вызывает LevelEditor.OnActorSelectionChanged().RemoveAll(this)
133 Вызывает Filters->OnChanged().RemoveAll(this)
134 Вызывает CompElementManager->OnElementsChanged().RemoveAll(this)
```

<a id="sym-128888"></a>

## FCompElementCollectionViewModel::Initialize

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 137 · function

```
void FCompElementCollectionViewModel::Initialize()
```

AST · строки 137–154

```
139 Вызывает BindCommands()
141 Вызывает CompElementManager->OnElementsChanged().AddSP(this, &FCompElementCollectionViewModel::OnElementsChanged)
142 Вызывает Filters->OnChanged().AddSP(this, &FCompElementCollectionViewModel::OnFilterChanged)
144 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(CompElementCollectionViewModel_Impl::LvlEditorModuleName);
146 Вызывает LevelEditor.OnActorSelectionChanged().AddRaw(this, &FCompElementCollectionViewModel::OnActorSelectionChanged)
148 Если (Editor.IsValid())
150   Вызывает Editor->RegisterForUndo(this)
153 Вызывает Refresh()
```

<a id="sym-128889"></a>

## FCompElementCollectionViewModel::AddFilter

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 156 · function

```
void FCompElementCollectionViewModel::AddFilter(const TSharedRef<FCompElementFilter> & InFilter)
```

AST · строки 156–160

```
158 Вызывает Filters->Add(InFilter)
159 Вызывает OnFilterChanged()
```

<a id="sym-128890"></a>

## FCompElementCollectionViewModel::RemoveFilter

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 162 · function

```
void FCompElementCollectionViewModel::RemoveFilter(const TSharedRef<FCompElementFilter> & InFilter)
```

AST · строки 162–166

```
164 Вызывает Filters->Remove(InFilter)
165 Вызывает OnFilterChanged()
```

<a id="sym-128891"></a>

## FCompElementCollectionViewModel::GetRootCompElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 168 · function

```
TArray<TSharedPtr<FCompElementViewModel>> & FCompElementCollectionViewModel::GetRootCompElements()
```

Границы Ctags · строки 168–171

```
170 Возвращает FilteredRootItems
```

<a id="sym-128892"></a>

## FCompElementCollectionViewModel::GetChildElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 173 · function

```
void FCompElementCollectionViewModel::GetChildElements(TSharedPtr<FCompElementViewModel> ParentPtr,TArray<TSharedPtr<FCompElementViewModel>> & OutChildElements)
```

Передаёт управление FilteredChildren.MultiFind с аргументами ParentPtr, OutChildElements, /*bMaintainOrder =*/true. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает FilteredChildren.MultiFind(ParentPtr, OutChildElements, /*bMaintainOrder =*/true)
```

<a id="sym-128893"></a>

## FCompElementCollectionViewModel::GetSelectionProxy

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 178 · function

```
TSharedPtr<FCompElementViewModel> FCompElementCollectionViewModel::GetSelectionProxy(const TSharedPtr<FCompElementViewModel> & SelectedItem) const
```

AST · строки 178–213

```
180 Если (SelectedItem->IsEditable())
182   Возвращает SelectedItem
185 Операция — struct GetSelectionProxy_Impl { static TSharedPtr<FCompElementViewModel> FindEditableParent(const TSharedPtr<FCompElementViewModel>& Target, const TArray< TSharedPtr<FCompElementViewModel> >& SearchList) { for (const TSharedPtr<FCompElementViewModel>& Element : SearchList) { if (Element == Target) { return Element; } else { TSharedPtr<FCompElementViewModel> SearchResult = FindEditableParent(Target, Element->Children); if (SearchResult.IsValid()) { if (!SearchResult->IsEditable()) { return Element; } return SearchResult; } } } return nullptr; } }
212 Возвращает GetSelectionProxy_Impl::FindEditableParent(SelectedItem, RootViewModels)
```

<a id="sym-128894"></a>

## FCompElementCollectionViewModel::GetSelectionProxy::GetSelectionProxy_Impl::FindEditableParent

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 187 · function

```
TSharedPtr<FCompElementViewModel> FCompElementCollectionViewModel::GetSelectionProxy::GetSelectionProxy_Impl::FindEditableParent(const TSharedPtr<FCompElementViewModel> & Target,const TArray<TSharedPtr<FCompElementViewModel>> & SearchList)
```

AST · строки 187–209

```
189 Перебор — for (const TSharedPtr<FCompElementViewModel>& Element : SearchList)
191   Если (Element == Target)
193     Возвращает Element
195   Иначе
197     Объявляет — TSharedPtr<FCompElementViewModel> SearchResult = FindEditableParent(Target, Element->Children);
198     Если (SearchResult.IsValid())
200       Если (!SearchResult->IsEditable())
202         Возвращает Element
204       Возвращает SearchResult
208 Возвращает nullptr
```

<a id="sym-128895"></a>

## FCompElementCollectionViewModel::GetSelectedElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 215 · function

```
const TArray<TSharedPtr<FCompElementViewModel>> & FCompElementCollectionViewModel::GetSelectedElements() const
```

Границы Ctags · строки 215–218

```
217 Возвращает SelectedElements
```

<a id="sym-128896"></a>

## FCompElementCollectionViewModel::GetSelectedElementNames

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 220 · function

```
void FCompElementCollectionViewModel::GetSelectedElementNames(OUT TArray<FName> & OutSelectedElementNames) const
```

Передаёт управление AppendSelectedElementNames с аргументами OutSelectedElementNames. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает AppendSelectedElementNames(OutSelectedElementNames)
```

<a id="sym-128897"></a>

## FCompElementCollectionViewModel::SetSelectedElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 225 · function

```
void FCompElementCollectionViewModel::SetSelectedElements(const TArray<TSharedPtr<FCompElementViewModel>> & InSelectedElements)
```

AST · строки 225–232

```
227 Вызывает SelectedElements.Empty()
228 Вызывает SelectedElements.Append(InSelectedElements)
230 Вызывает RefreshActorSelections()
231 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-128898"></a>

## FCompElementCollectionViewModel::SetSelectedElement

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 234 · function

```
void FCompElementCollectionViewModel::SetSelectedElement(const FName & ElementName)
```

AST · строки 234–260

```
236 Вызывает SelectedElements.Empty()
238 Перебор — for (TSharedPtr<FCompElementViewModel> ViewModel : FilteredRootItems)
240   Если (ElementName == ViewModel->GetFName())
242     Вызывает SelectedElements.Add(ViewModel)
243     Выходит из ближайшего цикла или switch — break;
246   Объявляет — TArray< TSharedPtr<FCompElementViewModel> > ChildElements;
247   Вызывает FilteredChildren.MultiFind(ViewModel, ChildElements)
249   Перебор — for (TSharedPtr<FCompElementViewModel> Element : ChildElements)
251     Если (ElementName == Element->GetFName())
253       Вызывает SelectedElements.Add(Element)
258 Вызывает RefreshActorSelections()
259 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-128899"></a>

## FCompElementCollectionViewModel::GetCommandList

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 262 · function

```
const TSharedRef<FUICommandList> FCompElementCollectionViewModel::GetCommandList() const
```

AST · строки 262–265

```
264 Возвращает CommandList
```

<a id="sym-128900"></a>

## FCompElementCollectionViewModel::BindCommands

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 267 · function

```
void FCompElementCollectionViewModel::BindCommands()
```

AST · строки 267–313

```
269 Объявляет — const FCompElementEditorCommands& Commands = FCompElementEditorCommands::Get();
270 Объявляет — FUICommandList& ActionList = *CommandList;
272 Вызывает ActionList.MapAction(Commands.CreateEmptyComp, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::CreateTopLevelElement_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::CreateTopLevelElement_CanExecute))
276 Вызывает ActionList.MapAction(Commands.CreateNewElement, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::CreateChildElement_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::CreateChildElement_CanExecute))
280 Вызывает ActionList.MapAction(Commands.RefreshCompList, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::RefreshList_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::RefreshList_CanExecute))
284 Вызывает ActionList.MapAction(Commands.OpenElementPreview, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::OpenPreview_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::OpenPreview_CanExecute))
288 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
290 Вызывает ActionList.MapAction(GenericCommands.Cut, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::CutElements_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::CutElements_CanExecute))
294 Вызывает ActionList.MapAction(GenericCommands.Copy, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::CopyElements_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::CopyElements_CanExecute))
298 Вызывает ActionList.MapAction(GenericCommands.Paste, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::PasteElements_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::PasteElements_CanExecute))
302 Вызывает ActionList.MapAction(GenericCommands.Duplicate, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::DuplicateElements_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::DuplicateElements_CanExecute))
306 Вызывает ActionList.MapAction(GenericCommands.Delete, FExecuteAction::CreateSP( this, &FCompElementCollectionViewModel::DeleteElements_Executed ), FCanExecuteAction::CreateSP( this, &FCompElementCollectionViewModel::DeleteElements_CanExecute ) )
310 Вызывает ActionList.MapAction(GenericCommands.Rename, FExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::RequestRenameElement_Executed), FCanExecuteAction::CreateSP(this, &FCompElementCollectionViewModel::RequestRenameElement_CanExecute))
```

<a id="sym-128901"></a>

## FCompElementCollectionViewModel::Refresh

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 315 · function

```
void FCompElementCollectionViewModel::Refresh()
```

Передаёт управление CompElementManager->RefreshElementsList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает CompElementManager->RefreshElementsList()
```

<a id="sym-128902"></a>

## FCompElementCollectionViewModel::OnFilterChanged

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 320 · function

```
void FCompElementCollectionViewModel::OnFilterChanged()
```

AST · строки 320–324

```
322 Вызывает RefreshFilteredElements()
323 Вызывает ElementsChanged.Broadcast(ECompElementEdActions::Reset, nullptr, NAME_None)
```

<a id="sym-128903"></a>

## FCompElementCollectionViewModel::OnElementsChanged

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 326 · function

```
void FCompElementCollectionViewModel::OnElementsChanged(const ECompElementEdActions Action,const TWeakObjectPtr<ACompositingElement> & ChangedComp,const FName & ChangedProperty)
```

AST · строки 326–354

```
328 Выбор ветви — switch (Action)
330   Ветка ECompElementEdActions::Add
331     Вызывает OnElementAdded(ChangedComp)
332     Выходит из ближайшего цикла или switch — break;
334   Ветка ECompElementEdActions::Rename
336     Вызывает SortFilteredElements()
337     Выходит из ближайшего цикла или switch — break;
339   Ветка ECompElementEdActions::Modify
340     Вызывает RefreshFilteredElements()
341     Выходит из ближайшего цикла или switch — break;
343   Ветка ECompElementEdActions::Delete
344     Вызывает OnElementDelete()
345     Выходит из ближайшего цикла или switch — break;
347   Ветка ECompElementEdActions::Reset
348   Ветка default
350     Выходит из ближайшего цикла или switch — break;
352 Вызывает OnResetElements()
353 Вызывает ElementsChanged.Broadcast(Action, ChangedComp, ChangedProperty)
```

<a id="sym-128904"></a>

## FCompElementCollectionViewModel::OnElementAdded

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 356 · function

```
void FCompElementCollectionViewModel::OnElementAdded(const TWeakObjectPtr<ACompositingElement> & AddedElementPtr)
```

AST · строки 356–401

```
358 Если (!AddedElementPtr.IsValid())
360   Вызывает OnResetElements()
361   Завершает вызов без значения
363 Объявляет — ACompositingElement* AddedElementObj = AddedElementPtr.Get();
365 Объявляет — TSharedPtr<FCompElementViewModel> ParentPtr;
366 Если (AddedElementObj->IsSubElement() && !TryGetViewModel(AddedElementObj->GetElementParent(), ParentPtr))
368   Вызывает OnResetElements()
369   Завершает вызов без значения
372 Вызывает CompElementCollectionViewModel_Impl::SendAnalyticsElementAdded(AddedElementObj->GetClass()->GetName())
374 Объявляет — const TSharedRef<FCompElementViewModel> NewElementModel = FCompElementViewModel::Create(AddedElementObj, CompElementManager);
375 Если (ParentPtr)
377   Вызывает ParentPtr->Children.Add(NewElementModel)
379   Вызывает ensureMsgf(FilteredRootItems.Remove(NewElementModel) == 0, TEXT("Catching an issue when the comp elements list already contains an entry for this item - please notify the dev team with a repro."))
381   Объявляет — TArray< TSharedPtr<FCompElementViewModel> > ExistingChildren;
382   Вызывает FilteredChildren.GenerateValueArray(ExistingChildren)
385   Если (ensureMsgf(!ExistingChildren.Contains(NewElementModel), TEXT("Catching an issue when the comp elements list already contains an entry for this item - please notify the dev team with a repro.")))
387     Вызывает FilteredChildren.Add(ParentPtr, NewElementModel)
390 Иначе
392   Вызывает RootViewModels.Add(NewElementModel)
394   Если (ensureMsgf(!FilteredRootItems.Contains(NewElementModel), TEXT("Catching an issue when the comp elements list already contains an entry for this item - please notify the dev team with a repro.")))
396     Вызывает FilteredRootItems.Add(NewElementModel)
400 Вызывает SortFilteredElements()
```

<a id="sym-128905"></a>

## FCompElementCollectionViewModel::OnElementDelete

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 403 · function

```
void FCompElementCollectionViewModel::OnElementDelete()
```

AST · строки 403–409

```
405 Объявляет — TArray< TWeakObjectPtr<ACompositingElement> > AuthoratativeElementList;
406 Вызывает CompElementManager->AddAllCompElementsTo(AuthoratativeElementList)
408 Вызывает DestructivelyPurgeInvalidViewModels(AuthoratativeElementList)
```

<a id="sym-128906"></a>

## FCompElementCollectionViewModel::OnElementAttached

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 411 · function

```
void FCompElementCollectionViewModel::OnElementAttached(const TWeakObjectPtr<ACompositingElement> & AttachedElement)
```

AST · строки 411–432

```
413 Если (!AttachedElement.IsValid() || !AttachedElement->IsSubElement())
415   Вызывает OnResetElements()
416   Завершает вызов без значения
419 Объявляет — TSharedPtr<FCompElementViewModel> ElementModel;
420 Объявляет — TSharedPtr<FCompElementViewModel> ParentModel;
422 Если (!TryGetViewModel(AttachedElement, ElementModel) || !TryGetViewModel(AttachedElement->GetElementParent(), ParentModel))
424   Вызывает OnResetElements()
425   Завершает вызов без значения
428 Вызывает RootViewModels.Remove(ElementModel)
429 Вызывает ParentModel->Children.Add(ElementModel)
431 Вызывает RefreshFilteredElements()
```

<a id="sym-128907"></a>

## FCompElementCollectionViewModel::OnResetElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 434 · function

```
void FCompElementCollectionViewModel::OnResetElements()
```

AST · строки 434–454

```
436 Объявляет — TArray< TWeakObjectPtr<ACompositingElement> > AuthoratativeElementList;
438 Вызывает CompElementManager->AddAllCompElementsTo(AuthoratativeElementList)
440 Вызывает FilteredRootItems.Empty()
441 Вызывает FilteredChildren.Empty()
445 Вызывает DestructivelyPurgeInvalidViewModels(AuthoratativeElementList)
447 Вызывает RebuildViewModelHierarchy()
450 Вызывает CreateViewModels(AuthoratativeElementList)
453 Вызывает RefreshFilteredElements()
```

<a id="sym-128908"></a>

## FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 456 · function

```
void FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels(TArray<TWeakObjectPtr<ACompositingElement>> & InElements)
```

AST · строки 456–504

```
458 Операция — struct PurgeInvalidViewModels_Impl { typedef TFunction<void(const TSharedPtr<FCompElementViewModel>&, const TSharedPtr<FCompElementViewModel>&)> FOnRemovalCallback; void RemoveInvalidViewModels(TArray< TSharedPtr<FCompElementViewModel> >& ViewModelList, FOnRemovalCallback& OnRemoval, TSharedPtr<FCompElementViewModel> Parent = nullptr) { for (int32 ElementIndex = ViewModelList.Num() - 1; ElementIndex >= 0; --ElementIndex) { const TSharedPtr<FCompElementViewModel> ElementViewModel = ViewModelList[ElementIndex]; TWeakObjectPtr<ACompositingElement> ElementObj = ElementViewModel->GetDataSource(); if (!ElementObj.IsValid() || ElementsSrcList.Remove(ElementObj) == 0) { ViewModelList.RemoveAtSwap(ElementIndex); OnRemoval(ElementViewModel, Parent); } else { RemoveInvalidViewModels(ElementViewModel->Children, OnRemoval, ElementViewModel); } } } PurgeInvalidViewModels_Impl(TArray< TWeakObjectPtr<ACompositingElement> >& InElementsSrcList) : ElementsSrcList(InElementsSrcList) {} TArray< TWeakObjectPtr<ACompositingElement> >& ElementsSrcList; }
488 Объявляет — PurgeInvalidViewModels_Impl::FOnRemovalCallback OnInvalidViewModelFound([this](const TSharedPtr<FCompElementViewModel>& InvalidViewModel, const TSharedPtr<FCompElementViewModel>& Parent) { SelectedElements.Remove(InvalidViewModel); if (!Parent.IsValid()) { FilteredRootItems.Remove(InvalidViewModel); FilteredChildren.Remove(InvalidViewModel); } else { FilteredChildren.RemoveSingle(Parent, InvalidViewModel); } });
503 Вызывает PurgeInvalidViewModels_Impl(InElements).RemoveInvalidViewModels(RootViewModels, OnInvalidViewModelFound)
```

<a id="sym-128909"></a>

## FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels::PurgeInvalidViewModels_Impl::RemoveInvalidViewModels

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 462 · function

```
void FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels::PurgeInvalidViewModels_Impl::RemoveInvalidViewModels(TArray<TSharedPtr<FCompElementViewModel>> & ViewModelList,FOnRemovalCallback & OnRemoval,TSharedPtr<FCompElementViewModel> Parent=nullptr)
```

AST · строки 462–479

```
464 Цикл — for (int32 ElementIndex = ViewModelList.Num() - 1; ElementIndex >= 0; --ElementIndex)
466   Объявляет — const TSharedPtr<FCompElementViewModel> ElementViewModel = ViewModelList[ElementIndex];
467   Объявляет — TWeakObjectPtr<ACompositingElement> ElementObj = ElementViewModel->GetDataSource();
469   Если (!ElementObj.IsValid() || ElementsSrcList.Remove(ElementObj) == 0)
471     Вызывает ViewModelList.RemoveAtSwap(ElementIndex)
472     Вызывает OnRemoval(ElementViewModel, Parent)
474   Иначе
476     Вызывает RemoveInvalidViewModels(ElementViewModel->Children, OnRemoval, ElementViewModel)
```

<a id="sym-128910"></a>

## FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels::PurgeInvalidViewModels_Impl::PurgeInvalidViewModels_Impl

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 481 · function

```
FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels::PurgeInvalidViewModels_Impl::PurgeInvalidViewModels_Impl(TArray<TWeakObjectPtr<ACompositingElement>> & InElementsSrcList)
```

AST · строки 481–483

```
482 Инициализирует — : ElementsSrcList(InElementsSrcList)
483 Пустое тело функции.
```

<a id="sym-128911"></a>

## FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels::__anona1dd254c0102

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 489 · function

```
FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels::__anona1dd254c0102(const TSharedPtr<FCompElementViewModel>& InvalidViewModel, const TSharedPtr<FCompElementViewModel>& Parent)
```

Лямбда AST · строки 489–501

```
488 Захват лямбды — [this]
490 Вызывает SelectedElements.Remove(InvalidViewModel)
492 Если (!Parent.IsValid())
494   Вызывает FilteredRootItems.Remove(InvalidViewModel)
495   Вызывает FilteredChildren.Remove(InvalidViewModel)
497 Иначе
499   Вызывает FilteredChildren.RemoveSingle(Parent, InvalidViewModel)
```

<a id="sym-128912"></a>

## FCompElementCollectionViewModel::CreateViewModels

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 506 · function

```
void FCompElementCollectionViewModel::CreateViewModels(TArray<TWeakObjectPtr<ACompositingElement>> & InElements)
```

AST · строки 506–579

```
508 Операция — struct CreateViewModels_Impl { const TSharedRef<FCompElementViewModel> CreateViewModel(const TWeakObjectPtr<ACompositingElement>& ElementPtr) { const TSharedRef<FCompElementViewModel> NewViewModel = FCompElementViewModel::Create(ElementPtr, This->CompElementManager); //ViewModelRefTable.Add(ElementPtr, NewViewModel); if (!ElementPtr.IsValid()) { UE_LOGF(LogTemp, Warning, "FCompElementCollectionViewModel::CreateViewModels - Invalid element"); return NewViewModel; } if (ElementPtr->IsSubElement()) { TSharedPtr<FCompElementViewModel> ParentViewModel; TWeakObjectPtr<ACompositingElement> ParentObj = ElementPtr->GetElementParent(); const int32 ParentIndex = Elements.Find(ParentObj); if (ParentIndex != INDEX_NONE && Visited[ParentIndex] == false) { Visited[ParentIndex] = true; ParentViewModel = CreateViewModel(Elements[ParentIndex]); } else { This->TryGetViewModel(ParentObj, ParentViewModel); } if (ParentViewModel.IsValid()) { ParentViewModel->Children.Add(NewViewModel); } else { UE_LOGF(LogTemp, Warning, "FCompElementCollectionViewModel::CreateViewModels - Invalid parent view model %d", ParentIndex); // fallback to adding it to RootViews This->RootViewModels.Add(NewViewModel); } } else { This->RootViewModels.Add(NewViewModel); } return NewViewModel; } CreateViewModels_Impl(FCompElementCollectionViewModel* InThis, TArray< TWeakObjectPtr<ACompositingElement> >& ElementList) : This(InThis) , Elements(ElementList) { Visited.SetNumZeroed(Elements.Num()); } FCompElementCollectionViewModel* This; TArray< TWeakObjectPtr<ACompositingElement> >& Elements; TArray<bool> Visited; }
569 Объявляет — CreateViewModels_Impl CreateHelper(this, InElements);
571 Цикл — for (int32 i = 0; i < InElements.Num(); ++i)
573   Если (CreateHelper.Visited[i] == false)
575     Записывает в CreateHelper.Visited[i] значение true
576     Вызывает CreateHelper.CreateViewModel(InElements[i])
```

<a id="sym-128913"></a>

## FCompElementCollectionViewModel::CreateViewModels::CreateViewModels_Impl::CreateViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 510 · function

```
const TSharedRef<FCompElementViewModel> FCompElementCollectionViewModel::CreateViewModels::CreateViewModels_Impl::CreateViewModel(const TWeakObjectPtr<ACompositingElement> & ElementPtr)
```

AST · строки 510–556

```
512 Объявляет — const TSharedRef<FCompElementViewModel> NewViewModel = FCompElementViewModel::Create(ElementPtr, This->CompElementManager);
515 Если (!ElementPtr.IsValid())
517   Вызывает UE_LOGF(LogTemp, Warning, "FCompElementCollectionViewModel::CreateViewModels - Invalid element")
518   Возвращает NewViewModel
521 Если (ElementPtr->IsSubElement())
523   Объявляет — TSharedPtr<FCompElementViewModel> ParentViewModel;
525   Объявляет — TWeakObjectPtr<ACompositingElement> ParentObj = ElementPtr->GetElementParent();
526   Объявляет — const int32 ParentIndex = Elements.Find(ParentObj);
528   Если (ParentIndex != INDEX_NONE && Visited[ParentIndex] == false)
530     Записывает в Visited[ParentIndex] значение true
531     Записывает в ParentViewModel значение CreateViewModel(Elements[ParentIndex])
533   Иначе
535     Вызывает This->TryGetViewModel(ParentObj, ParentViewModel)
538   Если (ParentViewModel.IsValid())
540     Вызывает ParentViewModel->Children.Add(NewViewModel)
542   Иначе
544     Вызывает UE_LOGF(LogTemp, Warning, "FCompElementCollectionViewModel::CreateViewModels - Invalid parent view model %d", ParentIndex)
547     Вызывает This->RootViewModels.Add(NewViewModel)
550 Иначе
552   Вызывает This->RootViewModels.Add(NewViewModel)
555 Возвращает NewViewModel
```

<a id="sym-128914"></a>

## FCompElementCollectionViewModel::CreateViewModels::CreateViewModels_Impl::CreateViewModels_Impl

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 558 · function

```
FCompElementCollectionViewModel::CreateViewModels::CreateViewModels_Impl::CreateViewModels_Impl(FCompElementCollectionViewModel * InThis,TArray<TWeakObjectPtr<ACompositingElement>> & ElementList)
```

AST · строки 558–563

```
559 Инициализирует — : This(InThis) , Elements(ElementList)
562 Вызывает Visited.SetNumZeroed(Elements.Num())
```

<a id="sym-128915"></a>

## FCompElementCollectionViewModel::RebuildViewModelHierarchy

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 582 · function

```
void FCompElementCollectionViewModel::RebuildViewModelHierarchy()
```

AST · строки 582–631

```
584 Объявляет — TArray< TSharedPtr<FCompElementViewModel> > AllViewModels;
585 Вызывает GetAllViewModels(AllViewModels)
589 Объявляет — auto FindViewModel = [&AllViewModels](ACompositingElement* ElementObj)->TSharedPtr<FCompElementViewModel> { for (const TSharedPtr<FCompElementViewModel>& ViewModel : AllViewModels) { if (ElementObj == ViewModel->GetDataSource()) { return ViewModel; } } return nullptr; };
601 Вызывает RootViewModels.Empty(RootViewModels.Num())
603 Перебор — for (const TSharedPtr<FCompElementViewModel>& ViewModel : AllViewModels)
605   Объявляет — TWeakObjectPtr<ACompositingElement> ElementPtr = ViewModel->GetDataSource();
606   Если (ElementPtr.IsValid())
608     Объявляет — ACompositingElement* ElementObj = ElementPtr.Get();
609     Если (!ElementObj->IsSubElement())
611       Вызывает RootViewModels.Add(ViewModel)
614     Объявляет — const TArray<ACompositingElement*> Children = ElementObj->GetChildElements();
615     Вызывает ViewModel->Children.Empty(Children.Num())
617     Перебор — for (ACompositingElement* Child : Children)
619       Объявляет — TSharedPtr<FCompElementViewModel> ChildViewModel = FindViewModel(Child);
620       Если (ChildViewModel.IsValid())
622         Вызывает ViewModel->Children.Add(ChildViewModel)
626   Иначе
628     Вызывает ViewModel->Children.Empty()
```

<a id="sym-128916"></a>

## FCompElementCollectionViewModel::RebuildViewModelHierarchy::__anona1dd254c0202

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 590 · function

```
TSharedPtr<FCompElementViewModel> FCompElementCollectionViewModel::RebuildViewModelHierarchy::__anona1dd254c0202(ACompositingElement* ElementObj)
```

Лямбда AST · строки 590–599

```
589 Захват лямбды — [&AllViewModels]
591 Перебор — for (const TSharedPtr<FCompElementViewModel>& ViewModel : AllViewModels)
593   Если (ElementObj == ViewModel->GetDataSource())
595     Возвращает ViewModel
598 Возвращает nullptr
```

<a id="sym-128917"></a>

## FCompElementCollectionViewModel::RefreshFilteredElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 633 · function

```
void FCompElementCollectionViewModel::RefreshFilteredElements()
```

AST · строки 633–682

```
635 Вызывает FilteredRootItems.Empty()
636 Вызывает FilteredChildren.Empty()
638 Операция — struct RefreshFilteredElements_Impl { bool FilterChildren(const TSharedPtr<FCompElementViewModel>& ViewModel, FFilteredChildList& OutFilteredChildren) { bool bChildIncluded = false; for (const TSharedPtr<FCompElementViewModel>& Child : ViewModel->Children) { if (FilterChildren(Child, OutFilteredChildren) || FilterRef->PassesAllFilters(Child)) { TArray< TSharedPtr<FCompElementViewModel> > ExistingChildren; OutFilteredChildren.GenerateValueArray(ExistingChildren); if (ensureMsgf(!ExistingChildren.Contains(Child), TEXT("Catching an issue when the comp elements list already contains an entry for this item - please notify the dev team with a repro."))) { OutFilteredChildren.Add(ViewModel, Child); } bChildIncluded = true; } } return bChildIncluded; } RefreshFilteredElements_Impl(const TSharedRef<FCompElementFilterCollection>& InFilterRef) : FilterRef(InFilterRef) {} const TSharedRef<FCompElementFilterCollection> FilterRef; }
667 Объявляет — RefreshFilteredElements_Impl FilterHelper(Filters);
670 Перебор — for (const TSharedPtr<FCompElementViewModel>& ViewModel : RootViewModels)
672   Если (FilterHelper.FilterChildren(ViewModel, FilteredChildren) || Filters->PassesAllFilters(ViewModel))
674     Если (ensureMsgf(!FilteredRootItems.Contains(ViewModel), TEXT("Catching an issue when the comp elements list already contains an entry for this item - please notify the dev team with a repro.")))
676       Вызывает FilteredRootItems.Add(ViewModel)
681 Вызывает SortFilteredElements()
```

<a id="sym-128918"></a>

## FCompElementCollectionViewModel::RefreshFilteredElements::RefreshFilteredElements_Impl::FilterChildren

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 640 · function

```
bool FCompElementCollectionViewModel::RefreshFilteredElements::RefreshFilteredElements_Impl::FilterChildren(const TSharedPtr<FCompElementViewModel> & ViewModel,FFilteredChildList & OutFilteredChildren)
```

AST · строки 640–659

```
642 Объявляет — bool bChildIncluded = false;
643 Перебор — for (const TSharedPtr<FCompElementViewModel>& Child : ViewModel->Children)
645   Если (FilterChildren(Child, OutFilteredChildren) || FilterRef->PassesAllFilters(Child))
647     Объявляет — TArray< TSharedPtr<FCompElementViewModel> > ExistingChildren;
648     Вызывает OutFilteredChildren.GenerateValueArray(ExistingChildren)
650     Если (ensureMsgf(!ExistingChildren.Contains(Child), TEXT("Catching an issue when the comp elements list already contains an entry for this item - please notify the dev team with a repro.")))
652       Вызывает OutFilteredChildren.Add(ViewModel, Child)
654     Записывает в bChildIncluded значение true
658 Возвращает bChildIncluded
```

<a id="sym-128919"></a>

## FCompElementCollectionViewModel::RefreshFilteredElements::RefreshFilteredElements_Impl::RefreshFilteredElements_Impl

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 661 · function

```
FCompElementCollectionViewModel::RefreshFilteredElements::RefreshFilteredElements_Impl::RefreshFilteredElements_Impl(const TSharedRef<FCompElementFilterCollection> & InFilterRef)
```

AST · строки 661–663

```
662 Инициализирует — : FilterRef(InFilterRef)
663 Пустое тело функции.
```

<a id="sym-128920"></a>

## FCompElementCollectionViewModel::SortFilteredElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 684 · function

```
void FCompElementCollectionViewModel::SortFilteredElements()
```

AST с фрагментами · строки 684–733

```
686 Операция — struct FCompareRootElements { FORCEINLINE bool operator()(const TSharedPtr<FCompElementViewModel>& Lhs, const TSharedPtr<FCompElementViewModel>& Rhs) const { return Lhs->GetFName().Compare(Rhs->GetFName()) < 0; } }
693 Вызывает FilteredRootItems.Sort(FCompareRootElements())
695 Операция — struct FCompareChildElements { FORCEINLINE bool operator()(const TSharedPtr<FCompElementViewModel>& Lhs, const TSharedPtr<FCompElementViewModel>& Rhs) const { TWeakObjectPtr<ACompositingElement> LhsDataSrc = Lhs->GetDataSource(); TWeakObjectPtr<ACompositingElement> RhsDataSrc = Rhs->GetDataSource(); if (!LhsDataSrc.IsValid() || !RhsDataSrc.IsValid()) { return LhsDataSrc.IsValid(); } else { ACompositingElement* LhsParent = LhsDataSrc->GetElementParent(); ACompositingElement* RhsParent = RhsDataSrc->GetElementParent(); if (LhsParent && LhsParent == RhsParent) { const TArray<ACompositingElement*> Children = LhsParent->GetChildElements(); const int32 LhsIndex = Children.Find(LhsDataSrc.Get()); const int32 RhsIndex = Children.Find(RhsDataSrc.Get()); return LhsIndex < RhsIndex; } else if (LhsParent && RhsParent) { return LhsParent->GetCompElementName().Compare(RhsParent->GetCompElementName()) < 0; } else if (LhsParent != RhsParent) { return LhsParent != nullptr; } } return Lhs->GetFName().Compare(Rhs->GetFName()) < 0; } }
732 Вызывает FilteredChildren.ValueSort(FCompareChildElements())
```

<a id="sym-128921"></a>

## FCompElementCollectionViewModel::SortFilteredElements::FCompareRootElements::operator ()

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 688 · function

```
bool FCompElementCollectionViewModel::SortFilteredElements::FCompareRootElements::operator ()(const TSharedPtr<FCompElementViewModel> & Lhs,const TSharedPtr<FCompElementViewModel> & Rhs) const
```

AST · строки 688–691

```
690 Возвращает Lhs->GetFName().Compare(Rhs->GetFName()) < 0
```

<a id="sym-128922"></a>

## FCompElementCollectionViewModel::SortFilteredElements::FCompareChildElements::operator ()

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 697 · function

```
bool FCompElementCollectionViewModel::SortFilteredElements::FCompareChildElements::operator ()(const TSharedPtr<FCompElementViewModel> & Lhs,const TSharedPtr<FCompElementViewModel> & Rhs) const
```

AST · строки 697–730

```
699 Объявляет — TWeakObjectPtr<ACompositingElement> LhsDataSrc = Lhs->GetDataSource();
700 Объявляет — TWeakObjectPtr<ACompositingElement> RhsDataSrc = Rhs->GetDataSource();
702 Если (!LhsDataSrc.IsValid() || !RhsDataSrc.IsValid())
704   Возвращает LhsDataSrc.IsValid()
706 Иначе
708   Объявляет — ACompositingElement* LhsParent = LhsDataSrc->GetElementParent();
709   Объявляет — ACompositingElement* RhsParent = RhsDataSrc->GetElementParent();
711   Если (LhsParent && LhsParent == RhsParent)
713     Объявляет — const TArray<ACompositingElement*> Children = LhsParent->GetChildElements();
714     Объявляет — const int32 LhsIndex = Children.Find(LhsDataSrc.Get());
715     Объявляет — const int32 RhsIndex = Children.Find(RhsDataSrc.Get());
717     Возвращает LhsIndex < RhsIndex
719   Иначе
719     Если (LhsParent && RhsParent)
721       Возвращает LhsParent->GetCompElementName().Compare(RhsParent->GetCompElementName()) < 0
723     Иначе
723       Если (LhsParent != RhsParent)
725         Возвращает LhsParent != nullptr
729 Возвращает Lhs->GetFName().Compare(Rhs->GetFName()) < 0
```

<a id="sym-128923"></a>

## FCompElementCollectionViewModel::GetViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 737 · function

```
TSharedPtr<FCompElementViewModel> FCompElementCollectionViewModel::GetViewModel(TWeakObjectPtr<ACompositingElement> CompObjPtr)
```

AST · строки 737–774

```
739 Операция — struct GetViewModel_Impl { TSharedPtr<FCompElementViewModel> RecursiveSearch(const TArray< TSharedPtr<FCompElementViewModel> >& RootModels) { TSharedPtr<FCompElementViewModel> FoundViewModel; for (const TSharedPtr<FCompElementViewModel>& ViewModel : RootModels) { if (ViewModel.IsValid()) { if (ViewModel->GetDataSource() == DataSrcToMatch) { FoundViewModel = ViewModel; } else { FoundViewModel = RecursiveSearch(ViewModel->Children); } } if (FoundViewModel.IsValid()) { break; } } return FoundViewModel; } GetViewModel_Impl(TWeakObjectPtr<ACompositingElement> InCompObjPtr) : DataSrcToMatch(InCompObjPtr) {} TWeakObjectPtr<ACompositingElement> DataSrcToMatch; }
773 Возвращает GetViewModel_Impl(CompObjPtr).RecursiveSearch(RootViewModels)
```

<a id="sym-128924"></a>

## FCompElementCollectionViewModel::GetViewModel::GetViewModel_Impl::RecursiveSearch

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 741 · function

```
TSharedPtr<FCompElementViewModel> FCompElementCollectionViewModel::GetViewModel::GetViewModel_Impl::RecursiveSearch(const TArray<TSharedPtr<FCompElementViewModel>> & RootModels)
```

AST · строки 741–764

```
743 Объявляет — TSharedPtr<FCompElementViewModel> FoundViewModel;
744 Перебор — for (const TSharedPtr<FCompElementViewModel>& ViewModel : RootModels)
746   Если (ViewModel.IsValid())
748     Если (ViewModel->GetDataSource() == DataSrcToMatch)
750       Записывает в FoundViewModel значение ViewModel
752     Иначе
754       Записывает в FoundViewModel значение RecursiveSearch(ViewModel->Children)
758   Если (FoundViewModel.IsValid())
760     Выходит из ближайшего цикла или switch — break;
763 Возвращает FoundViewModel
```

<a id="sym-128925"></a>

## FCompElementCollectionViewModel::GetViewModel::GetViewModel_Impl::GetViewModel_Impl

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 766 · function

```
FCompElementCollectionViewModel::GetViewModel::GetViewModel_Impl::GetViewModel_Impl(TWeakObjectPtr<ACompositingElement> InCompObjPtr)
```

AST · строки 766–768

```
767 Инициализирует — : DataSrcToMatch(InCompObjPtr)
768 Пустое тело функции.
```

<a id="sym-128926"></a>

## FCompElementCollectionViewModel::TryGetViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 776 · function

```
bool FCompElementCollectionViewModel::TryGetViewModel(TWeakObjectPtr<ACompositingElement> CompObjPtr,TSharedPtr<FCompElementViewModel> & OutViewModel)
```

AST · строки 776–780

```
778 Записывает в OutViewModel значение GetViewModel(CompObjPtr)
779 Возвращает OutViewModel.IsValid()
```

<a id="sym-128927"></a>

## FCompElementCollectionViewModel::GetAllViewModels

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 782 · function

```
void FCompElementCollectionViewModel::GetAllViewModels(TArray<TSharedPtr<FCompElementViewModel>> & OutAllViewModels)
```

AST · строки 782–804

```
784 Операция — struct GetAllViewModels_Impl { void RecursiveAppend(const TArray< TSharedPtr<FCompElementViewModel> >& RootModels) { ViewModelsOut.Append(RootModels); for (const TSharedPtr<FCompElementViewModel>& ViewModel : RootModels) { RecursiveAppend(ViewModel->Children); } } GetAllViewModels_Impl(TArray< TSharedPtr<FCompElementViewModel> >& InViewModelsOut) : ViewModelsOut(InViewModelsOut) {} TArray< TSharedPtr<FCompElementViewModel> >& ViewModelsOut; }
803 Вызывает GetAllViewModels_Impl(OutAllViewModels).RecursiveAppend(RootViewModels)
```

<a id="sym-128928"></a>

## FCompElementCollectionViewModel::GetAllViewModels::GetAllViewModels_Impl::RecursiveAppend

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 786 · function

```
void FCompElementCollectionViewModel::GetAllViewModels::GetAllViewModels_Impl::RecursiveAppend(const TArray<TSharedPtr<FCompElementViewModel>> & RootModels)
```

AST · строки 786–794

```
788 Вызывает ViewModelsOut.Append(RootModels)
790 Перебор — for (const TSharedPtr<FCompElementViewModel>& ViewModel : RootModels)
792   Вызывает RecursiveAppend(ViewModel->Children)
```

<a id="sym-128929"></a>

## FCompElementCollectionViewModel::GetAllViewModels::GetAllViewModels_Impl::GetAllViewModels_Impl

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 796 · function

```
FCompElementCollectionViewModel::GetAllViewModels::GetAllViewModels_Impl::GetAllViewModels_Impl(TArray<TSharedPtr<FCompElementViewModel>> & InViewModelsOut)
```

AST · строки 796–798

```
797 Инициализирует — : ViewModelsOut(InViewModelsOut)
798 Пустое тело функции.
```

<a id="sym-128930"></a>

## FCompElementCollectionViewModel::AppendSelectedElementNames

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 806 · function

```
void FCompElementCollectionViewModel::AppendSelectedElementNames(TArray<FName> & OutElementNames) const
```

AST · строки 806–812

```
808 Перебор — for (TSharedPtr<FCompElementViewModel> SelectedItem : SelectedElements)
810   Вызывает OutElementNames.Add(SelectedItem->GetFName())
```

<a id="sym-128931"></a>

## FCompElementCollectionViewModel::OnActorSelectionChanged

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 814 · function

```
void FCompElementCollectionViewModel::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

AST · строки 814–833

```
816 Вызывает SelectedElements.Empty()
817 Перебор — for (UObject* SelectedObj : NewSelection)
819   Объявляет — ACompositingElement* CompActor = Cast<ACompositingElement>(SelectedObj);
821   Объявляет — TSharedPtr<FCompElementViewModel> FoundViewModel;
822   Если (TryGetViewModel(CompActor, FoundViewModel))
824     Вызывает SelectedElements.Add(FoundViewModel)
826   Иначе
828     Вызывает SelectedElements.Empty()
829     Выходит из ближайшего цикла или switch — break;
832 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-128932"></a>

## FCompElementCollectionViewModel::RefreshActorSelections

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 835 · function

```
void FCompElementCollectionViewModel::RefreshActorSelections() const
```

AST · строки 835–842

```
837 Объявляет — TArray<FName> SelectedElementNames;
838 Вызывает AppendSelectedElementNames(SelectedElementNames)
840 Вызывает Editor->SelectNone(/*bNotifySelectNone =*/SelectedElementNames.Num() == 0, /*bDeselectBSPSurfs =*/true)
841 Вызывает CompElementManager->SelectElementActors(SelectedElementNames, /*bSelectActors =*/true, /*bNotifySelectActors =*/true, /*bSelectEvenIfHidden =*/true)
```

<a id="sym-128933"></a>

## FCompElementCollectionViewModel::CreateTopLevelElement_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 844 · function

```
void FCompElementCollectionViewModel::CreateTopLevelElement_Executed()
```

AST · строки 844–878

```
846 Объявляет — TArray< TSubclassOf<ACompositingElement> > HighlightedClasses;
848 Объявляет — const UComposureEditorSettings* CompEditorSettings = GetDefault<UComposureEditorSettings>();
849 Перебор — for (FSoftObjectPath FeaturedClass : CompEditorSettings->GetFeaturedCompShotClasses())
851   Объявляет — TSubclassOf<ACompositingElement> ClassObj = Cast<UClass>(FeaturedClass.TryLoad());
852   Если (ClassObj != nullptr)
854     Вызывает HighlightedClasses.Add(ClassObj)
858 Если (HighlightedClasses.Num() == 0)
860   Вызывает HighlightedClasses.Add(ACompositingElement::StaticClass())
863 Объявляет — UClass* ChosenClass = CompElementCollectionViewModel_Impl::PromptForElementClass(LOCTEXT("PickCompClass", "Pick an Comp Class"), HighlightedClasses);
865 Если (ChosenClass)
867   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateEmptyComp", "Create Comp"));
868   Объявляет — const FName NewCompName = GenerateUniqueCompName();
869   Вызывает CompElementManager->CreateElement(NewCompName, ChosenClass)
871   Вызывает SetSelectedElement(NewCompName)
873   Если (RequestRenameElement_CanExecute())
875     Вызывает RequestRenameElement_Executed()
```

<a id="sym-128934"></a>

## FCompElementCollectionViewModel::GenerateUniqueCompName

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 880 · function

```
FName FCompElementCollectionViewModel::GenerateUniqueCompName() const
```

AST · строки 880–894

```
882 Объявляет — FName ShotName;
884 Объявляет — int32 CompIndex = 0;
885 Объявляет — TWeakObjectPtr<ACompositingElement> ExistingComp;
886 Тело цикла — do
888   Операция — ++CompIndex
889   Записывает в ShotName значение FName(*FString::Printf(TEXT("%03d0_comp"), CompIndex))
886 Условие продолжения — (CompElementManager->TryGetElement(ShotName, ExistingComp))
893 Возвращает ShotName
```

<a id="sym-128935"></a>

## FCompElementCollectionViewModel::CreateTopLevelElement_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 896 · function

```
bool FCompElementCollectionViewModel::CreateTopLevelElement_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 896–899

```
898 Возвращает true
```

<a id="sym-128936"></a>

## FCompElementCollectionViewModel::CreateChildElement_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 901 · function

```
void FCompElementCollectionViewModel::CreateChildElement_Executed()
```

AST · строки 901–949

```
903 Объявляет — const UComposureEditorSettings* CompEditorSettings = GetDefault<UComposureEditorSettings>();
905 Объявляет — TArray< TSubclassOf<ACompositingElement> > HighlightedClasses;
906 Перебор — for (FSoftObjectPath FeaturedClass : CompEditorSettings->GetFeaturedElementClasses())
908   Объявляет — TSubclassOf<ACompositingElement> ClassObj = Cast<UClass>(FeaturedClass.TryLoad());
909   Если (ClassObj != nullptr)
911     Вызывает HighlightedClasses.Add(ClassObj)
915 Объявляет — UClass* ChosenClass = CompElementCollectionViewModel_Impl::PromptForElementClass(LOCTEXT("PickElementClass", "Pick an Element Type"), HighlightedClasses);
917 Если (ChosenClass)
919   Объявляет — TSharedPtr<FCompElementViewModel> SelectedParent;
920   Объявляет — AActor* LevelContext = nullptr;
922   Если (SelectedElements.Num() > 0)
924     Записывает в SelectedParent значение SelectedElements[0]
926     Объявляет — TWeakObjectPtr<ACompositingElement> ParentObj = SelectedParent->GetDataSource();
927     Если (ParentObj.IsValid())
929       Записывает в LevelContext значение ParentObj.Get()
933   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewElement", "New Comp Element"));
934   Объявляет — const FName NewCompName = GenerateUniqueElementName(ChosenClass);
935   Вызывает CompElementManager->CreateElement(NewCompName, ChosenClass, LevelContext)
937   Если (SelectedParent.IsValid())
939     Вызывает CompElementManager->AttachCompElement(SelectedParent->GetFName(), NewCompName)
942   Вызывает SetSelectedElement(NewCompName)
944   Если (RequestRenameElement_CanExecute())
946     Вызывает RequestRenameElement_Executed()
```

<a id="sym-128937"></a>

## FCompElementCollectionViewModel::GenerateUniqueElementName

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 951 · function

```
FName FCompElementCollectionViewModel::GenerateUniqueElementName(TSubclassOf<ACompositingElement> ElementClass) const
```

AST · строки 951–976

```
953 Объявляет — FName ElementName;
954 Объявляет — FString BaseName = LOCTEXT("DefaultElementName", "layer_element").ToString();
956 Объявляет — const UDefaultComposureEditorSettings* CompEdSettings = GetDefault<UDefaultComposureEditorSettings>();
957 Если (ElementClass)
959   Объявляет — const FString* DefaultNamePtr = CompEdSettings->DefaultElementNames.Find(ElementClass->GetFName());
960   Если (DefaultNamePtr)
962     Записывает в BaseName значение *DefaultNamePtr
966 Объявляет — int32 ElementIndex = 0;
967 Объявляет — TWeakObjectPtr<ACompositingElement> ExistingElement;
968 Тело цикла — do
970   Операция — ++ElementIndex
971   Записывает в ElementName значение FName(*FString::Printf(TEXT("%s%d"), *BaseName, ElementIndex))
968 Условие продолжения — (CompElementManager->TryGetElement(ElementName, ExistingElement))
975 Возвращает ElementName
```

<a id="sym-128938"></a>

## FCompElementCollectionViewModel::CreateChildElement_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 978 · function

```
bool FCompElementCollectionViewModel::CreateChildElement_CanExecute() const
```

AST · строки 978–981

```
980 Возвращает SelectedElements.Num() == 1 && SelectedElements[0]->GetDataSource().IsValid()
```

<a id="sym-128939"></a>

## FCompElementCollectionViewModel::CutElements_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 983 · function

```
void FCompElementCollectionViewModel::CutElements_Executed()
```

AST · строки 983–987

```
985 Вызывает CopyElements_Executed()
986 Вызывает DeleteElements_Executed()
```

<a id="sym-128940"></a>

## FCompElementCollectionViewModel::CutElements_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 989 · function

```
bool FCompElementCollectionViewModel::CutElements_CanExecute() const
```

Возвращает результат CopyElements_CanExecute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–992

```
991 Возвращает CopyElements_CanExecute()
```

<a id="sym-128941"></a>

## FCompElementCollectionViewModel::CopyElements_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 994 · function

```
void FCompElementCollectionViewModel::CopyElements_Executed()
```

AST · строки 994–1011

```
996 Объявляет — TArray<FName> CachedElementNames;
998 Объявляет — TArray<FName> ChildElementsToCopy;
999 Перебор — for (TSharedPtr<FCompElementViewModel> Element : SelectedElements)
1001   Вызывает CachedElementNames.Add(Element->GetFName())
1002   Вызывает ChildElementsToCopy.Append(CompElementCollectionViewModel_Impl::GetChildElementNamesRecursive(Element->GetDataSource()))
1005 Вызывает CompElementManager->SelectElementActors(ChildElementsToCopy, /*bSelectActors =*/true, /*bNotifySelectActors =*/true, /*bSelectEvenIfHidden =*/true)
1007 Вызывает Editor->CopySelectedActorsToClipboard(GEditor->GetEditorWorldContext().World(), false)
1009 Вызывает Editor->SelectNone(/*bNotifySelectNone =*/false, /*bDeselectBSPSurfs =*/true)
1010 Вызывает CompElementManager->SelectElementActors(CachedElementNames, /*bSelectActors =*/true, /*bNotifySelectActors =*/true, /*bSelectEvenIfHidden =*/true)
```

<a id="sym-128942"></a>

## FCompElementCollectionViewModel::CopyElements_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1013 · function

```
bool FCompElementCollectionViewModel::CopyElements_CanExecute() const
```

AST · строки 1013–1016

```
1015 Возвращает SelectedElements.Num() > 0
```

<a id="sym-128943"></a>

## FCompElementCollectionViewModel::PasteElements_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1018 · function

```
void FCompElementCollectionViewModel::PasteElements_Executed()
```

AST · строки 1018–1089

```
1020 Объявляет — TSharedPtr<FCompElementViewModel> PrevSelection;
1021 Объявляет — ULevel* LevelContext = nullptr;
1022 Объявляет — TWeakObjectPtr<ACompositingElement> PrevSelectionObj;
1024 Если (SelectedElements.Num() > 0)
1026   Записывает в PrevSelection значение SelectedElements[0]
1028   Записывает в PrevSelectionObj значение PrevSelection->GetDataSource()
1029   Если (PrevSelectionObj.IsValid())
1031     Записывает в LevelContext значение PrevSelectionObj->GetLevel()
1034 Если (LevelContext == nullptr)
1036   Перебор — for (TSharedPtr<FCompElementViewModel> Model : RootViewModels)
1038     Объявляет — TWeakObjectPtr<ACompositingElement> ModelObj = Model->GetDataSource();
1039     Если (ModelObj.IsValid())
1041       Записывает в LevelContext значение ModelObj->GetLevel()
1042       Если (LevelContext)
1044         Выходит из ближайшего цикла или switch — break;
1050 Объявляет — UWorld* TargetWorld = GEditor->GetEditorWorldContext().World();
1051 Если (LevelContext)
1053   Записывает в TargetWorld значение LevelContext->GetWorld()
1055 Иначе
1057   Записывает в LevelContext значение TargetWorld->GetCurrentLevel()
1061 Объявляет — FScopedWorldLevelContext ScopedLevelContext(TargetWorld, LevelContext);
1062 Вызывает Editor->PasteSelectedActorsFromClipboard(TargetWorld, FText::FromString("Comp Element Paste"), EPasteTo::PT_Here)
1065 Если (SelectedElements.Num() > 0)
1067   Объявляет — TSharedPtr<FCompElementViewModel> NewPastedElement = SelectedElements[0];
1069   Если (PrevSelectionObj.IsValid())
1071     Если (ACompositingElement* PrevSelectionParent = PrevSelectionObj->GetElementParent())
1074       Вызывает CompElementManager->AttachCompElement(PrevSelectionParent->GetFName(), NewPastedElement->GetFName())
1076     Иначе
1079       Вызывает CompElementManager->AttachCompElement(PrevSelection->GetFName(), NewPastedElement->GetFName())
1082   Иначе
1082     Если (ACompositingElement* Parent = NewPastedElement->GetDataSource()->GetElementParent())
1084       Вызывает Parent->DetatchAsChildLayer(NewPastedElement->GetDataSource().Get())
1088 Вызывает Refresh()
```

<a id="sym-128944"></a>

## FCompElementCollectionViewModel::PasteElements_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1091 · function

```
bool FCompElementCollectionViewModel::PasteElements_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1091–1095

```
1094 Возвращает true
```

<a id="sym-128945"></a>

## FCompElementCollectionViewModel::DuplicateElements_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1097 · function

```
void FCompElementCollectionViewModel::DuplicateElements_Executed()
```

AST · строки 1097–1101

```
1099 Вызывает CopyElements_Executed()
1100 Вызывает PasteElements_Executed()
```

<a id="sym-128946"></a>

## FCompElementCollectionViewModel::DuplicateElements_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1103 · function

```
bool FCompElementCollectionViewModel::DuplicateElements_CanExecute() const
```

Возвращает результат CopyElements_CanExecute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1103–1106

```
1105 Возвращает CopyElements_CanExecute()
```

<a id="sym-128947"></a>

## FCompElementCollectionViewModel::DeleteElements_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1108 · function

```
void FCompElementCollectionViewModel::DeleteElements_Executed()
```

AST · строки 1108–1127

```
1110 Если ( SelectedElements.Num() == 0 )
1112   Завершает вызов без значения
1115 Объявляет — TArray<FName> SelectedElementNames;
1116 Перебор — for (TSharedPtr<FCompElementViewModel> Element : SelectedElements)
1118   Вызывает SelectedElementNames.Append(CompElementCollectionViewModel_Impl::GetChildElementNamesRecursive(Element->GetDataSource()))
1120 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteComp", "Delete Comp Elements"));
1122 Вызывает CompElementManager->SelectElementActors(SelectedElementNames, /*bSelectActors =*/true, /*bNotifySelectActors =*/true, /*bSelectEvenIfHidden =*/true)
1124 Объявляет — TArray<FName> ElementsToDelete;
1125 Вызывает AppendSelectedElementNames(ElementsToDelete)
1126 Вызывает CompElementManager->DeleteElements(ElementsToDelete)
```

<a id="sym-128948"></a>

## FCompElementCollectionViewModel::DeleteElements_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1129 · function

```
bool FCompElementCollectionViewModel::DeleteElements_CanExecute() const
```

AST · строки 1129–1132

```
1131 Возвращает SelectedElements.Num() > 0
```

<a id="sym-128949"></a>

## FCompElementCollectionViewModel::RequestRenameElement_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1134 · function

```
void FCompElementCollectionViewModel::RequestRenameElement_Executed()
```

AST · строки 1134–1140

```
1136 Если (SelectedElements.Num() == 1)
1138   Вызывает OnRenameRequested().Broadcast()
```

<a id="sym-128950"></a>

## FCompElementCollectionViewModel::RequestRenameElement_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1142 · function

```
bool FCompElementCollectionViewModel::RequestRenameElement_CanExecute() const
```

AST · строки 1142–1145

```
1144 Возвращает SelectedElements.Num() == 1 && SelectedElements[0]->IsEditable()
```

<a id="sym-128951"></a>

## FCompElementCollectionViewModel::OpenPreview_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1147 · function

```
void FCompElementCollectionViewModel::OpenPreview_Executed()
```

AST · строки 1147–1153

```
1149 Если (SelectedElements.Num() > 0)
1151   Вызывает SelectedElements[0]->BroadcastPreviewRequest()
```

<a id="sym-128952"></a>

## FCompElementCollectionViewModel::OpenPreview_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1155 · function

```
bool FCompElementCollectionViewModel::OpenPreview_CanExecute() const
```

AST · строки 1155–1158

```
1157 Возвращает SelectedElements.Num() == 1 && SelectedElements[0]->GetDataSource().IsValid()
```

<a id="sym-128953"></a>

## FCompElementCollectionViewModel::RefreshList_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1160 · function

```
void FCompElementCollectionViewModel::RefreshList_Executed()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1160–1163

```
1162 Вызывает Refresh()
```

<a id="sym-128954"></a>

## FCompElementCollectionViewModel::RefreshList_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.cpp, строка 1165 · function

```
bool FCompElementCollectionViewModel::RefreshList_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1165–1168

```
1167 Возвращает true
```

<a id="sym-128955"></a>

## FCompElementCollectionViewModel::Create

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 31 · function

```
TSharedRef<FCompElementCollectionViewModel> FCompElementCollectionViewModel::Create(const TSharedRef<ICompElementManager> & InElementsManager,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 31–37

```
33 Объявляет — TSharedRef<FCompElementCollectionViewModel> ElementsView(new FCompElementCollectionViewModel(InElementsManager, InEditor));
34 Вызывает ElementsView->Initialize()
36 Возвращает ElementsView
```

<a id="sym-128956"></a>

## FCompElementCollectionViewModel::~FCompElementCollectionViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 39 · prototype

```
FCompElementCollectionViewModel::~FCompElementCollectionViewModel()
```

[Разбор связанной реализации](symbols-0129.md#sym-128887)

<a id="sym-128957"></a>

## FCompElementCollectionViewModel::PostUndo

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 43 · function

```
void FCompElementCollectionViewModel::PostUndo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает Refresh()
```

<a id="sym-128958"></a>

## FCompElementCollectionViewModel::PostRedo

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 44 · function

```
void FCompElementCollectionViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает PostUndo(bSuccess)
```

<a id="sym-128959"></a>

## FCompElementCollectionViewModel::AddFilter

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 50 · prototype

```
void FCompElementCollectionViewModel::AddFilter(const TSharedRef<FCompElementFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0129.md#sym-128889)

Комментарий исходника

```
Hook for the UI search box (and others) to filter the model's element list.
```

<a id="sym-128960"></a>

## FCompElementCollectionViewModel::RemoveFilter

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 55 · prototype

```
void FCompElementCollectionViewModel::RemoveFilter(const TSharedRef<FCompElementFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0129.md#sym-128890)

Комментарий исходника

```
Clears an existing filter from the elements list (refreshes the lists returned by GetCompShots() and GetElementsForComp()
```

<a id="sym-128961"></a>

## FCompElementCollectionViewModel::GetRootCompElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 60 · prototype

```
TArray<TSharedPtr<FCompElementViewModel>> & FCompElementCollectionViewModel::GetRootCompElements()
```

[Разбор связанной реализации](symbols-0129.md#sym-128891)

Комментарий исходника

```
Returns the (filtered) list of top-level compositing elements (for the UI to display).
```

<a id="sym-128962"></a>

## FCompElementCollectionViewModel::GetChildElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 65 · prototype

```
void FCompElementCollectionViewModel::GetChildElements(TSharedPtr<FCompElementViewModel> ParentPtr,TArray<TSharedPtr<FCompElementViewModel>> & OutChildElements)
```

[Разбор связанной реализации](symbols-0129.md#sym-128892)

Комментарий исходника

```
Returns a (filtered) list of child elements, nested directly under the specified CompItem.
```

<a id="sym-128963"></a>

## FCompElementCollectionViewModel::GetSelectionProxy

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 72 · prototype

```
TSharedPtr<FCompElementViewModel> FCompElementCollectionViewModel::GetSelectionProxy(const TSharedPtr<FCompElementViewModel> & SelectedItem) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128893)

Комментарий исходника

```
Some elements are not selectable (like child actors). This determines that and returns the 
(parent) element that should be selected instead.
If the specified element is selectable, then this just returns that element.
```

<a id="sym-128964"></a>

## FCompElementCollectionViewModel::GetSelectedElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 75 · prototype

```
const TArray<TSharedPtr<FCompElementViewModel>> & FCompElementCollectionViewModel::GetSelectedElements() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128895)

Комментарий исходника

```
Returns the a list of element model that are currently tracked as selected (should be reflected in the UI).
```

<a id="sym-128965"></a>

## FCompElementCollectionViewModel::GetSelectedElementNames

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 78 · prototype

```
void FCompElementCollectionViewModel::GetSelectedElementNames(OUT TArray<FName> & OutSelectedElementNames) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128896)

Комментарий исходника

```
Appends the names of the currently selected elements to the provided array.
```

<a id="sym-128966"></a>

## FCompElementCollectionViewModel::SetSelectedElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 81 · prototype

```
void FCompElementCollectionViewModel::SetSelectedElements(const TArray<TSharedPtr<FCompElementViewModel>> & InSelectedElements)
```

[Разбор связанной реализации](symbols-0129.md#sym-128897)

Комментарий исходника

```
Sets the specified array of element objects as the currently selected elements (provides a way to sync with the UI).
```

<a id="sym-128967"></a>

## FCompElementCollectionViewModel::SetSelectedElement

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 84 · prototype

```
void FCompElementCollectionViewModel::SetSelectedElement(const FName & ElementName)
```

[Разбор связанной реализации](symbols-0129.md#sym-128898)

Комментарий исходника

```
Sets the current selection to the specified element.
```

<a id="sym-128968"></a>

## FCompElementCollectionViewModel::GetCommandList

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 87 · prototype

```
const TSharedRef<FUICommandList> FCompElementCollectionViewModel::GetCommandList() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128899)

Комментарий исходника

```
Returns the bound UICommandList for the comp element view.
```

<a id="sym-128969"></a>

## FCompElementCollectionViewModel::DECLARE_DERIVED_EVENT

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 94 · prototype

```
FCompElementCollectionViewModel::DECLARE_DERIVED_EVENT(FCompElementCollectionViewModel,ICompElementManager::FOnElementsChanged,FOnElementsChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Broadcasts whenever one or more elements change.
```

<a id="sym-128970"></a>

## FCompElementCollectionViewModel::OnElementsChanged

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 95 · function

```
FOnElementsChanged & FCompElementCollectionViewModel::OnElementsChanged()
```

Границы Ctags · строки 95–95

```
95 Возвращает ElementsChanged
```

<a id="sym-128971"></a>

## FCompElementCollectionViewModel::DECLARE_EVENT

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 98 · prototype

```
FCompElementCollectionViewModel::DECLARE_EVENT(FCompElementCollectionViewModel,FOnSelectionChanged)
```

Явное объявление · строки 98–98

```
Объявляет событие. Аргументы объявления — (FCompElementCollectionViewModel,FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-128972"></a>

## FCompElementCollectionViewModel::OnSelectionChanged

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 99 · function

```
FOnSelectionChanged & FCompElementCollectionViewModel::OnSelectionChanged()
```

Границы Ctags · строки 99–99

```
99 Возвращает SelectionChanged
```

<a id="sym-128973"></a>

## FCompElementCollectionViewModel::DECLARE_EVENT

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 102 · prototype

```
FCompElementCollectionViewModel::DECLARE_EVENT(FCompElementCollectionViewModel,FOnRenameRequested)
```

Явное объявление · строки 102–102

```
Объявляет событие. Аргументы объявления — (FCompElementCollectionViewModel,FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-128974"></a>

## FCompElementCollectionViewModel::OnRenameRequested

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 103 · function

```
FOnRenameRequested & FCompElementCollectionViewModel::OnRenameRequested()
```

Границы Ctags · строки 103–103

```
103 Возвращает RenameRequested
```

<a id="sym-128975"></a>

## FCompElementCollectionViewModel::FCompElementCollectionViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 112 · prototype

```
FCompElementCollectionViewModel::FCompElementCollectionViewModel(const TSharedRef<ICompElementManager> & InElementsManager,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

[Разбор связанной реализации](symbols-0129.md#sym-128886)

Комментарий исходника

```
Private constructor to force users to go through Create(), which properly initializes the model.

@param	InElementsManager	The element management logic object
@param	InEditor			The UEditorEngine to register with (for undo/redo, etc.)
```

<a id="sym-128976"></a>

## FCompElementCollectionViewModel::Initialize

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 115 · prototype

```
void FCompElementCollectionViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0129.md#sym-128888)

Комментарий исходника

```
Initializes the elements view for use.
```

<a id="sym-128977"></a>

## FCompElementCollectionViewModel::BindCommands

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 117 · prototype

```
void FCompElementCollectionViewModel::BindCommands()
```

[Разбор связанной реализации](symbols-0129.md#sym-128900)

Комментарий исходника

```
Binds all element browser commands to delegates.
```

<a id="sym-128978"></a>

## FCompElementCollectionViewModel::Refresh

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 120 · prototype

```
void FCompElementCollectionViewModel::Refresh()
```

[Разбор связанной реализации](symbols-0129.md#sym-128901)

Комментарий исходника

```
Refreshes any cached information.
```

<a id="sym-128979"></a>

## FCompElementCollectionViewModel::OnFilterChanged

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 123 · prototype

```
void FCompElementCollectionViewModel::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0129.md#sym-128902)

Комментарий исходника

```
Handles updating the view-model when one of its filters changes.
```

<a id="sym-128980"></a>

## FCompElementCollectionViewModel::OnElementsChanged

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 125 · prototype

```
void FCompElementCollectionViewModel::OnElementsChanged(const ECompElementEdActions Action,const TWeakObjectPtr<ACompositingElement> & ChangedComp,const FName & ChangedProperty)
```

[Разбор связанной реализации](symbols-0129.md#sym-128903)

<a id="sym-128981"></a>

## FCompElementCollectionViewModel::OnElementAdded

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 127 · prototype

```
void FCompElementCollectionViewModel::OnElementAdded(const TWeakObjectPtr<ACompositingElement> & AddedElement)
```

[Разбор связанной реализации](symbols-0129.md#sym-128904)

<a id="sym-128982"></a>

## FCompElementCollectionViewModel::OnElementDelete

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 129 · prototype

```
void FCompElementCollectionViewModel::OnElementDelete()
```

[Разбор связанной реализации](symbols-0129.md#sym-128905)

Комментарий исходника

```
Handles updating the internal view-models when elements are deleted
```

<a id="sym-128983"></a>

## FCompElementCollectionViewModel::OnElementAttached

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 131 · prototype

```
void FCompElementCollectionViewModel::OnElementAttached(const TWeakObjectPtr<ACompositingElement> & AttachedElement)
```

[Разбор связанной реализации](symbols-0129.md#sym-128906)

<a id="sym-128984"></a>

## FCompElementCollectionViewModel::OnResetElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 133 · prototype

```
void FCompElementCollectionViewModel::OnResetElements()
```

[Разбор связанной реализации](symbols-0129.md#sym-128907)

Комментарий исходника

```
Refreshes the elements list
```

<a id="sym-128985"></a>

## FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 136 · prototype

```
void FCompElementCollectionViewModel::DestructivelyPurgeInvalidViewModels(TArray<TWeakObjectPtr<ACompositingElement>> & InElements)
```

[Разбор связанной реализации](symbols-0129.md#sym-128908)

Комментарий исходника

```
Discards any element view-models which are invalid
```

<a id="sym-128986"></a>

## FCompElementCollectionViewModel::CreateViewModels

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 138 · prototype

```
void FCompElementCollectionViewModel::CreateViewModels(TArray<TWeakObjectPtr<ACompositingElement>> & ActualElements)
```

[Разбор связанной реализации](symbols-0129.md#sym-128912)

Комментарий исходника

```
Creates view-models for all elements in the specified list
```

<a id="sym-128987"></a>

## FCompElementCollectionViewModel::RebuildViewModelHierarchy

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 140 · prototype

```
void FCompElementCollectionViewModel::RebuildViewModelHierarchy()
```

[Разбор связанной реализации](symbols-0129.md#sym-128915)

Комментарий исходника

```
Updates the view-model hierarchy of known elements.
```

<a id="sym-128988"></a>

## FCompElementCollectionViewModel::RefreshFilteredElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 142 · prototype

```
void FCompElementCollectionViewModel::RefreshFilteredElements()
```

[Разбор связанной реализации](symbols-0129.md#sym-128917)

Комментарий исходника

```
Rebuilds the list of filtered elements.
```

<a id="sym-128989"></a>

## FCompElementCollectionViewModel::SortFilteredElements

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 144 · prototype

```
void FCompElementCollectionViewModel::SortFilteredElements()
```

[Разбор связанной реализации](symbols-0129.md#sym-128920)

Комментарий исходника

```
Sorts the filtered elements list
```

<a id="sym-128990"></a>

## FCompElementCollectionViewModel::GetViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 147 · prototype

```
TSharedPtr<FCompElementViewModel> FCompElementCollectionViewModel::GetViewModel(TWeakObjectPtr<ACompositingElement> ElementObj)
```

[Разбор связанной реализации](symbols-0129.md#sym-128923)

Комментарий исходника

```
Looks up the view-model associated with the specified element object.
```

<a id="sym-128991"></a>

## FCompElementCollectionViewModel::TryGetViewModel

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 149 · prototype

```
bool FCompElementCollectionViewModel::TryGetViewModel(TWeakObjectPtr<ACompositingElement> CompObjPtr,TSharedPtr<FCompElementViewModel> & OutViewModel)
```

[Разбор связанной реализации](symbols-0129.md#sym-128926)

Комментарий исходника

```
Looks up the view-model associated with the specified element object. Returns false if it couldn't find one.
```

<a id="sym-128992"></a>

## FCompElementCollectionViewModel::GetAllViewModels

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 151 · prototype

```
void FCompElementCollectionViewModel::GetAllViewModels(TArray<TSharedPtr<FCompElementViewModel>> & OutAllViewModels)
```

[Разбор связанной реализации](symbols-0129.md#sym-128927)

Комментарий исходника

```
Returns a flat list of all element view-models (parents and children).
```

<a id="sym-128993"></a>

## FCompElementCollectionViewModel::AppendSelectedElementNames

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 154 · prototype

```
void FCompElementCollectionViewModel::AppendSelectedElementNames(TArray<FName> & OutElementNames) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128930)

Комментарий исходника

```
Appends the selected element names to the specified array
```

<a id="sym-128994"></a>

## FCompElementCollectionViewModel::OnActorSelectionChanged

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 156 · prototype

```
void FCompElementCollectionViewModel::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0129.md#sym-128931)

Комментарий исходника

```
Updates the element selection from a selection made in the level editor.
```

<a id="sym-128995"></a>

## FCompElementCollectionViewModel::RefreshActorSelections

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 158 · prototype

```
void FCompElementCollectionViewModel::RefreshActorSelections() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128932)

Комментарий исходника

```
Updates actor selections from the internal selection state.
```

<a id="sym-128996"></a>

## FCompElementCollectionViewModel::CreateTopLevelElement_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 162 · prototype

```
void FCompElementCollectionViewModel::CreateTopLevelElement_Executed()
```

[Разбор связанной реализации](symbols-0129.md#sym-128933)

Комментарий исходника

```
Creates a new top-level element, prompting the user to pick the class type first.
```

<a id="sym-128997"></a>

## FCompElementCollectionViewModel::GenerateUniqueCompName

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 163 · prototype

```
FName FCompElementCollectionViewModel::GenerateUniqueCompName() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128934)

<a id="sym-128998"></a>

## FCompElementCollectionViewModel::CreateTopLevelElement_CanExecute

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 164 · prototype

```
bool FCompElementCollectionViewModel::CreateTopLevelElement_CanExecute() const
```

[Разбор связанной реализации](symbols-0129.md#sym-128935)

<a id="sym-128999"></a>

## FCompElementCollectionViewModel::CreateChildElement_Executed

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 167 · prototype

```
void FCompElementCollectionViewModel::CreateChildElement_Executed()
```

[Разбор связанной реализации](symbols-0129.md#sym-128936)

Комментарий исходника

```
Creates a new child element, nesting it under the currently selected element.
```

<a id="sym-129000"></a>

## FCompElementCollectionViewModel::GenerateUniqueElementName

Plugins/Compositing/Composure/Source/ComposureLayersEditor/Private/CompElementCollectionViewModel.h, строка 168 · prototype

```
FName FCompElementCollectionViewModel::GenerateUniqueElementName(TSubclassOf<ACompositingElement> ElementClass) const
```

[Разбор связанной реализации](symbols-0129.md#sym-128937)

